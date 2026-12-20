# Записи 1589001–1590000

[По модулям](README.md) · [Предыдущий том](symbols-1589.md) · [Следующий том](symbols-1591.md)

<a id="sym-1589001"></a>

## UNamedSlot::PostLoad

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 51 · prototype

```
void UNamedSlot::PostLoad()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585435)

<a id="sym-1589002"></a>

## UNamedSlot::RebuildWidget

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 55 · prototype

```
TSharedRef<SWidget> UNamedSlot::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585429)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589003"></a>

## INamedSlotInterface::GetSlotNames

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 29 · prototype

```
void INamedSlotInterface::GetSlotNames(TArray<FName> & SlotNames) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1589004"></a>

## INamedSlotInterface::GetContentForSlot

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 32 · prototype

```
UWidget * INamedSlotInterface::GetContentForSlot(FName SlotName) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1589005"></a>

## INamedSlotInterface::SetContentForSlot

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 35 · prototype

```
void INamedSlotInterface::SetContentForSlot(FName SlotName,UWidget * Content)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1589006"></a>

## INamedSlotInterface::ContainsContent

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 38 · prototype

```
bool INamedSlotInterface::ContainsContent(UWidget * Content) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585437)

Комментарий исходника

```
Determines if any slot holds the given widget.
```

<a id="sym-1589007"></a>

## INamedSlotInterface::FindSlotForContent

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 41 · prototype

```
FName INamedSlotInterface::FindSlotForContent(UWidget * Content) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585438)

Комментарий исходника

```
Determines if any slot holds the given widget and the name of that slot.
```

<a id="sym-1589008"></a>

## INamedSlotInterface::ReleaseNamedSlotSlateResources

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 44 · prototype

```
void INamedSlotInterface::ReleaseNamedSlotSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585439)

Комментарий исходника

```
Releases named slot related resources.
```

<a id="sym-1589009"></a>

## INamedSlotInterface::SetNamedSlotDesignerFlags

Source/Runtime/UMG/Public/Components/NamedSlotInterface.h, строка 48 · prototype

```
void INamedSlotInterface::SetNamedSlotDesignerFlags(EWidgetDesignFlags NewFlags)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585440)

Комментарий исходника

```
Applies the designer flags to the all of the content in all the slots.
```

<a id="sym-1589010"></a>

## UNativeWidgetHost::SetContent

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 20 · prototype

```
void UNativeWidgetHost::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585442)

<a id="sym-1589011"></a>

## UNativeWidgetHost::GetContent

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 21 · function

```
TSharedPtr<SWidget> UNativeWidgetHost::GetContent() const
```

AST · строки 21–21

```
21 Возвращает NativeWidget
```

<a id="sym-1589012"></a>

## UNativeWidgetHost::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 23 · prototype

```
void UNativeWidgetHost::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585443)

<a id="sym-1589013"></a>

## UNativeWidgetHost::GetPaletteCategory

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 26 · prototype

```
const FText UNativeWidgetHost::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585446)

<a id="sym-1589014"></a>

## UNativeWidgetHost::RebuildWidget

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 31 · prototype

```
TSharedRef<SWidget> UNativeWidgetHost::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585444)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589015"></a>

## UNativeWidgetHost::GetDefaultContent

Source/Runtime/UMG/Public/Components/NativeWidgetHost.h, строка 34 · prototype

```
TSharedRef<SWidget> UNativeWidgetHost::GetDefaultContent()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585445)

<a id="sym-1589016"></a>

## UOverlay::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Overlay.h, строка 22 · prototype

```
void UOverlay::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585448)

<a id="sym-1589017"></a>

## UOverlay::AddChildToOverlay

Source/Runtime/UMG/Public/Components/Overlay.h, строка 26 · prototype

```
UOverlaySlot * UOverlay::AddChildToOverlay(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585449)

<a id="sym-1589018"></a>

## UOverlay::ReplaceOverlayChildAt

Source/Runtime/UMG/Public/Components/Overlay.h, строка 30 · prototype

```
bool UOverlay::ReplaceOverlayChildAt(int32 Index,UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585453)

Комментарий исходника

```
Replace the widget at the given index it with a different widget.
```

<a id="sym-1589019"></a>

## UOverlay::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Overlay.h, строка 33 · prototype

```
const FText UOverlay::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585455)

<a id="sym-1589020"></a>

## UOverlay::GetSlotClass

Source/Runtime/UMG/Public/Components/Overlay.h, строка 39 · prototype

```
UClass * UOverlay::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585450)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589021"></a>

## UOverlay::OnSlotAdded

Source/Runtime/UMG/Public/Components/Overlay.h, строка 40 · prototype

```
void UOverlay::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585451)

<a id="sym-1589022"></a>

## UOverlay::OnSlotRemoved

Source/Runtime/UMG/Public/Components/Overlay.h, строка 41 · prototype

```
void UOverlay::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585452)

<a id="sym-1589023"></a>

## UOverlay::RebuildWidget

Source/Runtime/UMG/Public/Components/Overlay.h, строка 50 · prototype

```
TSharedRef<SWidget> UOverlay::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585454)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589024"></a>

## UOverlaySlot::SetPadding

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 48 · prototype

```
void UOverlaySlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585460)

Комментарий исходника

```
Set padding area between the slot and the content it contains.
```

<a id="sym-1589025"></a>

## UOverlaySlot::GetPadding

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 51 · prototype

```
FMargin UOverlaySlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585461)

Комментарий исходника

```
Get padding area between the slot and the content it contains.
```

<a id="sym-1589026"></a>

## UOverlaySlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 55 · prototype

```
void UOverlaySlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585462)

Комментарий исходника

```
Set the alignment of the object horizontally.
```

<a id="sym-1589027"></a>

## UOverlaySlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 58 · prototype

```
EHorizontalAlignment UOverlaySlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585463)

Комментарий исходника

```
Get the alignment of the object horizontally.
```

<a id="sym-1589028"></a>

## UOverlaySlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 62 · prototype

```
void UOverlaySlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585464)

Комментарий исходника

```
Set the alignment of the object vertically.
```

<a id="sym-1589029"></a>

## UOverlaySlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 65 · prototype

```
EVerticalAlignment UOverlaySlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585465)

Комментарий исходника

```
Get the alignment of the object vertically.
```

<a id="sym-1589030"></a>

## UOverlaySlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 70 · prototype

```
void UOverlaySlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585466)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1589031"></a>

## UOverlaySlot::BuildSlot

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 74 · prototype

```
void UOverlaySlot::BuildSlot(TSharedRef<SOverlay> InOverlay)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585458)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1589032"></a>

## UOverlaySlot::ReplaceContent

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 77 · prototype

```
void UOverlaySlot::ReplaceContent(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585459)

Комментарий исходника

```
Replace the slot content.
```

<a id="sym-1589033"></a>

## UOverlaySlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/OverlaySlot.h, строка 79 · prototype

```
void UOverlaySlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585457)

<a id="sym-1589034"></a>

## UPanelSlot::GetContent

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 25 · prototype

```
UWidget * UPanelSlot::GetContent() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585468)

<a id="sym-1589035"></a>

## UPanelSlot::IsDesignTime

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 28 · prototype

```
bool UPanelSlot::IsDesignTime() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585469)

<a id="sym-1589036"></a>

## UPanelSlot::IsDesignTime

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 30 · function

```
bool UPanelSlot::IsDesignTime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1589037"></a>

## UPanelSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 33 · prototype

```
void UPanelSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585470)

<a id="sym-1589038"></a>

## UPanelSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 36 · function

```
void UPanelSlot::SynchronizeProperties()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1589039"></a>

## UPanelSlot::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 41 · function

```
void UPanelSlot::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–46

```
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
45 Вызывает SynchronizeProperties()
```

<a id="sym-1589040"></a>

## UPanelSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 51 · function

```
bool UPanelSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1589041"></a>

## UPanelSlot::DragDropPreviewByDesigner

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 56 · function

```
bool UPanelSlot::DragDropPreviewByDesigner(const FVector2D & LocalCursorPosition,const TOptional<int32> & XGridSnapSize,const TOptional<int32> & YGridSnapSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1589042"></a>

## UPanelSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/PanelSlot.h, строка 61 · function

```
void UPanelSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1589043"></a>

## UPanelWidget::GetChildrenCount

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 28 · prototype

```
int32 UPanelWidget::GetChildrenCount() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585473)

Комментарий исходника

```
Gets number of child widgets in the container.
```

<a id="sym-1589044"></a>

## UPanelWidget::GetChildAt

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 36 · prototype

```
UWidget * UPanelWidget::GetChildAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585474)

Комментарий исходника

```
Gets the widget at an index.
@param Index The index of the widget.
@return The widget at the given index, or nothing if there is no widget there.
```

<a id="sym-1589045"></a>

## UPanelWidget::GetAllChildren

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 40 · prototype

```
TArray<UWidget * > UPanelWidget::GetAllChildren() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585475)

Комментарий исходника

```
Gets all widgets in the container
```

<a id="sym-1589046"></a>

## UPanelWidget::GetChildIndex

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 44 · prototype

```
int32 UPanelWidget::GetChildIndex(const UWidget * Content) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585476)

Комментарий исходника

```
Gets the index of a specific child widget
```

<a id="sym-1589047"></a>

## UPanelWidget::HasChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 48 · prototype

```
bool UPanelWidget::HasChild(UWidget * Content) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585477)

Комментарий исходника

```
Returns true if panel contains this widget
```

<a id="sym-1589048"></a>

## UPanelWidget::RemoveChildAt

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 52 · prototype

```
bool UPanelWidget::RemoveChildAt(int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585478)

Комментарий исходника

```
Removes a child by it's index.
```

<a id="sym-1589049"></a>

## UPanelWidget::AddChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 59 · prototype

```
UPanelSlot * UPanelWidget::AddChild(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585479)

Комментарий исходника

```
Adds a new child widget to the container.  Returns the base slot type, 
requires casting to turn it into the type specific to the container.
```

<a id="sym-1589050"></a>

## UPanelWidget::AddChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 66 · prototype

```
UPanelSlot * UPanelWidget::AddChild(UWidget * Content,UPanelSlot * SlotTemplate)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585480)

Комментарий исходника

```
Adds a new child widget to the container. Creates the slot using the
template passed to it. Note that a new UPanelSlot object is created
and the SlotTemplate is only used as a template.
```

<a id="sym-1589051"></a>

## UPanelWidget::InsertChildAt

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 72 · prototype

```
UPanelSlot * UPanelWidget::InsertChildAt(int32 Index,UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585481)

Комментарий исходника

```
Inserts a widget at a specific index.  This does not update the live slate version, it requires
a rebuild of the whole UI to see a change.
```

<a id="sym-1589052"></a>

## UPanelWidget::InsertChildAt

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 79 · prototype

```
UPanelSlot * UPanelWidget::InsertChildAt(int32 Index,UWidget * Content,UPanelSlot * SlotTemplate)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585482)

Комментарий исходника

```
Inserts a widget at a specific index. Creates the slot using the
template passed to it. Note that a new UPanelSlot object is created
and the SlotTemplate is only used as a template.
```

<a id="sym-1589053"></a>

## UPanelWidget::ShiftChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 84 · prototype

```
void UPanelWidget::ShiftChild(int32 Index,UWidget * Child)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585483)

Комментарий исходника

```
Moves the child widget from its current index to the new index provided.
```

<a id="sym-1589054"></a>

## UPanelWidget::ReplaceChildAt

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 95 · prototype

```
bool UPanelWidget::ReplaceChildAt(int32 Index,UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585484)

Комментарий исходника

```
Swaps the widget out of the slot at the given index, replacing it with a different widget.

@param Index the index at which to replace the child content with this new Content.
@param Content The content to replace the child with.
@return true if the index existed and the child could be replaced.
```

<a id="sym-1589055"></a>

## UPanelWidget::ReplaceChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 103 · prototype

```
bool UPanelWidget::ReplaceChild(UWidget * CurrentChild,UWidget * NewChild)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585485)

Комментарий исходника

```
Swaps the child widget out of the slot, and replaces it with the new child widget.
@param CurrentChild The existing child widget being removed.
@param NewChild The new child widget being inserted.
@return true if the CurrentChild was found and the swap occurred, otherwise false.
```

<a id="sym-1589056"></a>

## UPanelWidget::SetDesignerFlags

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 105 · prototype

```
void UPanelWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585486)

<a id="sym-1589057"></a>

## UPanelWidget::RemoveChild

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 114 · prototype

```
bool UPanelWidget::RemoveChild(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585487)

Комментарий исходника

```
Removes a specific widget from the container.
@return true if the widget was found and removed.
```

<a id="sym-1589058"></a>

## UPanelWidget::HasAnyChildren

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 118 · prototype

```
bool UPanelWidget::HasAnyChildren() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585488)

Комментарий исходника

```
Returns true if there are any child widgets in the panel
```

<a id="sym-1589059"></a>

## UPanelWidget::ClearChildren

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 122 · prototype

```
void UPanelWidget::ClearChildren()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585489)

Комментарий исходника

```
Remove all child widgets from the panel widget.
```

<a id="sym-1589060"></a>

## UPanelWidget::GetSlots

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 125 · prototype

```
const TArray<UPanelSlot * > & UPanelWidget::GetSlots() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585492)

Комментарий исходника

```
The slots in the widget holding the child widgets of this panel.
```

<a id="sym-1589061"></a>

## UPanelWidget::CanHaveMultipleChildren

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 128 · function

```
bool UPanelWidget::CanHaveMultipleChildren() const
```

AST · строки 128–131

```
130 Возвращает bCanHaveMultipleChildren
```

<a id="sym-1589062"></a>

## UPanelWidget::CanAddMoreChildren

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 134 · function

```
bool UPanelWidget::CanAddMoreChildren() const
```

AST · строки 134–137

```
136 Возвращает CanHaveMultipleChildren() || GetChildrenCount() == 0
```

<a id="sym-1589063"></a>

## UPanelWidget::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 139 · prototype

```
void UPanelWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585472)

<a id="sym-1589064"></a>

## UPanelWidget::LockToPanelOnDrag

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 142 · function

```
bool UPanelWidget::LockToPanelOnDrag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–145

```
144 Возвращает false
```

<a id="sym-1589065"></a>

## UPanelWidget::ConnectEditorData

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 147 · function

```
void UPanelWidget::ConnectEditorData()
```

AST · строки 147–160

```
149 Перебор — for (UPanelSlot* PanelSlot : Slots)
151   Если (PanelSlot)
153     Записывает в PanelSlot->Parent значение this
154     Если (PanelSlot->Content)
156       Записывает в PanelSlot->Content->Slot значение PanelSlot
```

<a id="sym-1589066"></a>

## UPanelWidget::PostLoad

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 164 · prototype

```
void UPanelWidget::PostLoad()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585491)

Комментарий исходника

```
Begin UObject
```

<a id="sym-1589067"></a>

## UPanelWidget::GetSlotClass

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 167 · function

```
UClass * UPanelWidget::GetSlotClass() const
```

Возвращает результат UPanelSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает UPanelSlot::StaticClass()
```

<a id="sym-1589068"></a>

## UPanelWidget::RebuildDesignWidget

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 175 · prototype

```
TSharedRef<SWidget> UPanelWidget::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585490)

<a id="sym-1589069"></a>

## UPanelWidget::OnSlotAdded

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 178 · function

```
void UPanelWidget::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 178–181

```
179 Пустое тело функции.
```

<a id="sym-1589070"></a>

## UPanelWidget::OnSlotRemoved

Source/Runtime/UMG/Public/Components/PanelWidget.h, строка 183 · function

```
void UPanelWidget::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 183–186

```
184 Пустое тело функции.
```

<a id="sym-1589071"></a>

## UPostBufferBlurUpdater::GetRenderThreadProxy

Source/Runtime/UMG/Public/Components/PostBufferBlurUpdater.h, строка 29 · prototype

```
TSharedPtr<FSlatePostProcessorUpdaterProxy> UPostBufferBlurUpdater::GetRenderThreadProxy() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585493)

<a id="sym-1589072"></a>

## FPostBufferBlurUpdaterProxy::UpdateProcessor_RenderThread

Source/Runtime/UMG/Public/Components/PostBufferBlurUpdater.h, строка 42 · prototype

```
void FPostBufferBlurUpdaterProxy::UpdateProcessor_RenderThread(TSharedPtr<FSlateRHIPostBufferProcessorProxy>) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585494)

<a id="sym-1589073"></a>

## UPostBufferUpdate::UPostBufferUpdate

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 49 · prototype

```
UPostBufferUpdate::UPostBufferUpdate()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585495)

<a id="sym-1589074"></a>

## UPostBufferUpdate::GetUpdateOnlyPaintArea

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 80 · function

```
bool UPostBufferUpdate::GetUpdateOnlyPaintArea() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-1589075"></a>

## UPostBufferUpdate::DoesUpdateSlatePostRT

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 83 · prototype

```
bool UPostBufferUpdate::DoesUpdateSlatePostRT(ESlatePostRT SlateBufferBits) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585499)

Комментарий исходника

```
True if this widget updates any buffer indicated in SlateBufferBits
```

<a id="sym-1589076"></a>

## UPostBufferUpdate::RebuildWidget

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 88 · prototype

```
TSharedRef<SWidget> UPostBufferUpdate::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585496)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589077"></a>

## UPostBufferUpdate::SynchronizeProperties

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 89 · prototype

```
void UPostBufferUpdate::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585497)

<a id="sym-1589078"></a>

## UPostBufferUpdate::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 90 · prototype

```
void UPostBufferUpdate::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585498)

<a id="sym-1589079"></a>

## USlatePostBufferProcessorUpdater::GetRenderThreadProxy

Source/Runtime/UMG/Public/Components/PostBufferUpdate.h, строка 121 · function

```
TSharedPtr<FSlatePostProcessorUpdaterProxy> USlatePostBufferProcessorUpdater::GetRenderThreadProxy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–124

```
123 Возвращает nullptr
```

<a id="sym-1589080"></a>

## UProgressBar::GetWidgetStyle

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 72 · prototype

```
const FProgressBarStyle & UProgressBar::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585504)

<a id="sym-1589081"></a>

## UProgressBar::SetWidgetStyle

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 75 · prototype

```
void UProgressBar::SetWidgetStyle(const FProgressBarStyle & InStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585505)

<a id="sym-1589082"></a>

## UProgressBar::GetPercent

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 78 · prototype

```
float UProgressBar::GetPercent() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585506)

<a id="sym-1589083"></a>

## UProgressBar::SetPercent

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 82 · prototype

```
void UProgressBar::SetPercent(float InPercent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585507)

Комментарий исходника

```
Sets the current value of the ProgressBar.
```

<a id="sym-1589084"></a>

## UProgressBar::GetBarFillType

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 85 · prototype

```
EProgressBarFillType::Type UProgressBar::GetBarFillType() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585508)

<a id="sym-1589085"></a>

## UProgressBar::SetBarFillType

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 88 · prototype

```
void UProgressBar::SetBarFillType(EProgressBarFillType::Type InBarFillType)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585509)

<a id="sym-1589086"></a>

## UProgressBar::GetBarFillStyle

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 91 · prototype

```
EProgressBarFillStyle::Type UProgressBar::GetBarFillStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585510)

<a id="sym-1589087"></a>

## UProgressBar::SetBarFillStyle

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 94 · prototype

```
void UProgressBar::SetBarFillStyle(EProgressBarFillStyle::Type InBarFillStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585511)

<a id="sym-1589088"></a>

## UProgressBar::UseMarquee

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 97 · prototype

```
bool UProgressBar::UseMarquee() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585512)

<a id="sym-1589089"></a>

## UProgressBar::SetIsMarquee

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 101 · prototype

```
void UProgressBar::SetIsMarquee(bool InbIsMarquee)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585513)

Комментарий исходника

```
Sets the progress bar to show as a marquee.
```

<a id="sym-1589090"></a>

## UProgressBar::GetBorderPadding

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 104 · prototype

```
FVector2D UProgressBar::GetBorderPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585514)

<a id="sym-1589091"></a>

## UProgressBar::SetBorderPadding

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 107 · prototype

```
void UProgressBar::SetBorderPadding(FVector2D InBorderPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585515)

<a id="sym-1589092"></a>

## UProgressBar::GetFillColorAndOpacity

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 110 · prototype

```
FLinearColor UProgressBar::GetFillColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585516)

<a id="sym-1589093"></a>

## UProgressBar::SetFillColorAndOpacity

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 114 · prototype

```
void UProgressBar::SetFillColorAndOpacity(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585517)

Комментарий исходника

```
Sets the fill color of the progress bar.
```

<a id="sym-1589094"></a>

## UProgressBar::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 119 · prototype

```
void UProgressBar::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585503)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589095"></a>

## UProgressBar::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 123 · prototype

```
void UProgressBar::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585501)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589096"></a>

## UProgressBar::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 128 · prototype

```
const FText UProgressBar::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585518)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589097"></a>

## UProgressBar::OnCreationFromPalette

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 129 · prototype

```
void UProgressBar::OnCreationFromPalette()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585519)

<a id="sym-1589098"></a>

## UProgressBar::RebuildWidget

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 138 · prototype

```
TSharedRef<SWidget> UProgressBar::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585502)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589099"></a>

## UProgressBar::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/ProgressBar.h, строка 141 · prototype

```
UProgressBar::PROPERTY_BINDING_IMPLEMENTATION(FSlateColor,FillColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589100"></a>

## FRadialBoxSettings::FRadialBoxSettings

Source/Runtime/UMG/Public/Components/RadialBoxSettings.h, строка 38 · function

```
FRadialBoxSettings::FRadialBoxSettings()
```

AST · строки 38–46

```
39 Инициализирует — : StartingAngle(0.f) , bDistributeItemsEvenly(true) , bClockwiseOrder(false) , AngleBetweenItems(0.f) , SectorCentralAngle(360.f) , MarginSize(0.f)
45 Пустое тело функции.
```

<a id="sym-1589101"></a>

## URetainerBox::SetRenderingPhase

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 80 · prototype

```
void URetainerBox::SetRenderingPhase(int32 RenderPhase,int32 TotalPhases)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585521)

Комментарий исходника

```
Requests the retainer redrawn the contents it has.
```

<a id="sym-1589102"></a>

## URetainerBox::RequestRender

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 86 · prototype

```
void URetainerBox::RequestRender()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585522)

Комментарий исходника

```
Requests the retainer redrawn the contents it has.
```

<a id="sym-1589103"></a>

## URetainerBox::GetEffectMaterial

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 92 · prototype

```
UMaterialInstanceDynamic * URetainerBox::GetEffectMaterial() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585524)

Комментарий исходника

```
Get the current dynamic effect material applied to the retainer box.
```

<a id="sym-1589104"></a>

## URetainerBox::SetEffectMaterial

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 98 · prototype

```
void URetainerBox::SetEffectMaterial(UMaterialInterface * EffectMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585525)

Комментарий исходника

```
Set a new effect material to the retainer widget.
```

<a id="sym-1589105"></a>

## URetainerBox::SetTextureParameter

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 104 · prototype

```
void URetainerBox::SetTextureParameter(FName TextureParameter)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585526)

Комментарий исходника

```
Sets the name of the texture parameter to set the render target to on the material.
```

<a id="sym-1589106"></a>

## URetainerBox::SetRetainRendering

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 110 · prototype

```
void URetainerBox::SetRetainRendering(bool bInRetainRendering)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585528)

Комментарий исходника

```
Set the flag for if we retain the render or pass-through
```

<a id="sym-1589107"></a>

## URetainerBox::IsRetainRendering

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 115 · prototype

```
bool URetainerBox::IsRetainRendering() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585529)

Комментарий исходника

```
Get the flag for if we retain the render or pass-through.
```

<a id="sym-1589108"></a>

## URetainerBox::GetPhase

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 120 · prototype

```
int32 URetainerBox::GetPhase() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585530)

Комментарий исходника

```
Get the phase to render on.
```

<a id="sym-1589109"></a>

## URetainerBox::GetPhaseCount

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 125 · prototype

```
int32 URetainerBox::GetPhaseCount() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585531)

Комментарий исходника

```
Get the total number of phases.
```

<a id="sym-1589110"></a>

## URetainerBox::IsRenderOnInvalidation

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 130 · prototype

```
bool URetainerBox::IsRenderOnInvalidation() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585532)

Комментарий исходника

```
Get whether this widget should redraw the contents it has every time it receives an invalidation request.
```

<a id="sym-1589111"></a>

## URetainerBox::IsRenderOnPhase

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 135 · prototype

```
bool URetainerBox::IsRenderOnPhase() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585533)

Комментарий исходника

```
Get whether this widget should redraw the contents it has every time the phase occurs.
```

<a id="sym-1589112"></a>

## URetainerBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 137 · prototype

```
void URetainerBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585534)

<a id="sym-1589113"></a>

## URetainerBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 140 · prototype

```
const FText URetainerBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585539)

<a id="sym-1589114"></a>

## URetainerBox::GetCachedAllottedGeometry

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 143 · prototype

```
FGeometry URetainerBox::GetCachedAllottedGeometry() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585540)

<a id="sym-1589115"></a>

## URetainerBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 175 · prototype

```
void URetainerBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585537)

Комментарий исходника

```
~ Begin UPanelWidget interface
```

<a id="sym-1589116"></a>

## URetainerBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 176 · prototype

```
void URetainerBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585538)

<a id="sym-1589117"></a>

## URetainerBox::RebuildWidget

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 180 · prototype

```
TSharedRef<SWidget> URetainerBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585535)

Комментарий исходника

```
~ Begin UWidget interface
```

<a id="sym-1589118"></a>

## URetainerBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 181 · prototype

```
void URetainerBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585536)

<a id="sym-1589119"></a>

## URetainerBox::CanEditChange

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 186 · prototype

```
bool URetainerBox::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585545)

<a id="sym-1589120"></a>

## URetainerBox::InitRenderOnInvalidation

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 191 · prototype

```
void URetainerBox::InitRenderOnInvalidation(bool InRenderOnInvalidation)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585541)

Комментарий исходника

```
Initialize RenderOnInvalidation in the constructor before the SWidget is constructed.
```

<a id="sym-1589121"></a>

## URetainerBox::InitRenderOnPhase

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 194 · prototype

```
void URetainerBox::InitRenderOnPhase(bool InRenderOnPhase)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585542)

Комментарий исходника

```
Initialize RenderOnPhase in the constructor before the SWidget is constructed.
```

<a id="sym-1589122"></a>

## URetainerBox::InitPhase

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 197 · prototype

```
void URetainerBox::InitPhase(int32 InPhase)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585543)

Комментарий исходника

```
Initialize Phase in the constructor before the SWidget is constructed.
```

<a id="sym-1589123"></a>

## URetainerBox::InitPhaseCount

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 200 · prototype

```
void URetainerBox::InitPhaseCount(int32 InPhaseCount)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585544)

Комментарий исходника

```
Initialize PhaseCount in the constructor before the SWidget is constructed.
```

<a id="sym-1589124"></a>

## URetainerBox::GetTextureParameter

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 205 · prototype

```
const FName & URetainerBox::GetTextureParameter() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585527)

Комментарий исходника

```
Gets the name of the texture parameter to set the render target to on the material.
```

<a id="sym-1589125"></a>

## URetainerBox::GetEffectMaterialInterface

Source/Runtime/UMG/Public/Components/RetainerBox.h, строка 210 · prototype

```
const UMaterialInterface * URetainerBox::GetEffectMaterialInterface() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585523)

Комментарий исходника

```
Gets the current dynamic effect material applied to the retainer box.
```

<a id="sym-1589126"></a>

## FRichTextStyleRow::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 24 · prototype

```
FRichTextStyleRow::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1589127"></a>

## URichTextBlock::SetDefaultColorAndOpacity

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 87 · prototype

```
void URichTextBlock::SetDefaultColorAndOpacity(FSlateColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585575)

Комментарий исходника

```
Sets the color and opacity of the default text in this rich text block
@param InColorAndOpacity		The new text color and opacity
```

<a id="sym-1589128"></a>

## URichTextBlock::SetDefaultShadowColorAndOpacity

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 95 · prototype

```
void URichTextBlock::SetDefaultShadowColorAndOpacity(FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585576)

Комментарий исходника

```
Sets the color and opacity of the default text drop shadow
Note: if opacity is zero no shadow will be drawn
@param InShadowColorAndOpacity		The new drop shadow color and opacity
```

<a id="sym-1589129"></a>

## URichTextBlock::SetDefaultShadowOffset

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 102 · prototype

```
void URichTextBlock::SetDefaultShadowOffset(FVector2D InShadowOffset)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585577)

Комментарий исходника

```
Sets the offset that the default text drop shadow should be drawn at
@param InShadowOffset		The new offset
```

<a id="sym-1589130"></a>

## URichTextBlock::SetDefaultFont

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 109 · prototype

```
void URichTextBlock::SetDefaultFont(FSlateFontInfo InFontInfo)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585578)

Комментарий исходника

```
Dynamically set the default font info for this rich text block
@param InFontInfo The new font info
```

<a id="sym-1589131"></a>

## URichTextBlock::SetDefaultStrikeBrush

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 116 · prototype

```
void URichTextBlock::SetDefaultStrikeBrush(const FSlateBrush & InStrikeBrush)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585579)

Комментарий исходника

```
Dynamically set the default strike brush for this rich text block
@param InStrikeBrush The new brush to use to strike through text
```

<a id="sym-1589132"></a>

## URichTextBlock::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 123 · prototype

```
void URichTextBlock::SetMinDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585588)

Комментарий исходника

```
Set the minimum desired width for this rich text block
 @param InMinDesiredWidth new minimum desired width
```

<a id="sym-1589133"></a>

## URichTextBlock::SetAutoWrapText

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 130 · prototype

```
void URichTextBlock::SetAutoWrapText(bool InAutoTextWrap)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585589)

Комментарий исходника

```
Set the auto wrap for this rich text block
@param InAutoTextWrap to turn wrap on or off
```

<a id="sym-1589134"></a>

## URichTextBlock::SetTextTransformPolicy

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 137 · prototype

```
void URichTextBlock::SetTextTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585590)

Комментарий исходника

```
Set the text transformation policy for this text block.
@param InTransformPolicy the new text transformation policy.
```

<a id="sym-1589135"></a>

## URichTextBlock::SetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 144 · prototype

```
void URichTextBlock::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585591)

Комментарий исходника

```
Set the text overflow policy for this text block.
@param InOverflowPolicy the new text overflow policy.
```

<a id="sym-1589136"></a>

## URichTextBlock::SetDefaultTextStyle

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 151 · prototype

```
void URichTextBlock::SetDefaultTextStyle(const FTextBlockStyle & InDefaultTextStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585570)

Комментарий исходника

```
Wholesale override of the currently established default text style
@param InDefaultTextStyle The new text style to apply to all default (i.e. undecorated) text in the block
```

<a id="sym-1589137"></a>

## URichTextBlock::SetDefaultMaterial

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 154 · prototype

```
void URichTextBlock::SetDefaultMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585571)

<a id="sym-1589138"></a>

## URichTextBlock::ClearAllDefaultStyleOverrides

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 158 · prototype

```
void URichTextBlock::ClearAllDefaultStyleOverrides()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585572)

Комментарий исходника

```
Remove all overrides made to the default text style and return to the style specified in the style set data table
```

<a id="sym-1589139"></a>

## URichTextBlock::GetDefaultDynamicMaterial

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 165 · prototype

```
UMaterialInstanceDynamic * URichTextBlock::GetDefaultDynamicMaterial()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585573)

Комментарий исходника

```
Creates a dynamic material for the default font or returns it if it already
exists
```

<a id="sym-1589140"></a>

## URichTextBlock::SetDecorators

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 171 · prototype

```
void URichTextBlock::SetDecorators(const TArray<TSubclassOf<URichTextBlockDecorator>> & InDecoratorClasses)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585574)

Комментарий исходника

```
Replaces the existing decorators with the list provided
```

<a id="sym-1589141"></a>

## URichTextBlock::URichTextBlock

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 174 · prototype

```
URichTextBlock::URichTextBlock(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585550)

<a id="sym-1589142"></a>

## URichTextBlock::SynchronizeProperties

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 177 · prototype

```
void URichTextBlock::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585553)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589143"></a>

## URichTextBlock::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 181 · prototype

```
void URichTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585551)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1589144"></a>

## URichTextBlock::GetPaletteCategory

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 186 · prototype

```
const FText URichTextBlock::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585567)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589145"></a>

## URichTextBlock::OnCreationFromPalette

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 187 · prototype

```
void URichTextBlock::OnCreationFromPalette()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585568)

<a id="sym-1589146"></a>

## URichTextBlock::ValidateCompiledDefaults

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 188 · prototype

```
void URichTextBlock::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585569)

<a id="sym-1589147"></a>

## URichTextBlock::GetText

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 196 · prototype

```
FText URichTextBlock::GetText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585555)

Комментарий исходника

```
Returns widgets text.
```

<a id="sym-1589148"></a>

## URichTextBlock::SetText

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 204 · prototype

```
void URichTextBlock::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585556)

Комментарий исходника

```
Directly sets the widget text.
Warning: This will wipe any binding created for the Text property!
@param InText The text to assign to the widget
```

<a id="sym-1589149"></a>

## URichTextBlock::GetTextStyleSet

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 207 · prototype

```
UDataTable * URichTextBlock::GetTextStyleSet() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585558)

<a id="sym-1589150"></a>

## URichTextBlock::SetTextStyleSet

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 210 · prototype

```
void URichTextBlock::SetTextStyleSet(UDataTable * NewTextStyleSet)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585559)

<a id="sym-1589151"></a>

## URichTextBlock::GetDefaultTextStyle

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 212 · prototype

```
const FTextBlockStyle & URichTextBlock::GetDefaultTextStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585560)

<a id="sym-1589152"></a>

## URichTextBlock::GetCurrentDefaultTextStyle

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 213 · prototype

```
const FTextBlockStyle & URichTextBlock::GetCurrentDefaultTextStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585561)

<a id="sym-1589153"></a>

## URichTextBlock::GetDecoratorByClass

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 217 · prototype

```
URichTextBlockDecorator * URichTextBlock::GetDecoratorByClass(TSubclassOf<URichTextBlockDecorator> DecoratorClass)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585562)

<a id="sym-1589154"></a>

## URichTextBlock::RefreshTextLayout

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 223 · prototype

```
void URichTextBlock::RefreshTextLayout()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585597)

Комментарий исходника

```
Causes the text to reflow it's layout and re-evaluate any decorators
```

<a id="sym-1589155"></a>

## URichTextBlock::OnShapedTextOptionsChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 227 · prototype

```
void URichTextBlock::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585580)

Комментарий исходника

```
~ Begin UTextLayoutWidget Interface
```

<a id="sym-1589156"></a>

## URichTextBlock::OnJustificationChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 228 · prototype

```
void URichTextBlock::OnJustificationChanged(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585581)

<a id="sym-1589157"></a>

## URichTextBlock::OnWrappingPolicyChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 229 · prototype

```
void URichTextBlock::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585582)

<a id="sym-1589158"></a>

## URichTextBlock::OnAutoWrapTextChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 230 · prototype

```
void URichTextBlock::OnAutoWrapTextChanged(bool InAutoWrapText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585583)

<a id="sym-1589159"></a>

## URichTextBlock::OnWrapTextAtChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 231 · prototype

```
void URichTextBlock::OnWrapTextAtChanged(float InWrapTextAt)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585584)

<a id="sym-1589160"></a>

## URichTextBlock::OnLineHeightPercentageChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 232 · prototype

```
void URichTextBlock::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585585)

<a id="sym-1589161"></a>

## URichTextBlock::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 233 · prototype

```
void URichTextBlock::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585586)

<a id="sym-1589162"></a>

## URichTextBlock::OnMarginChanged

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 234 · prototype

```
void URichTextBlock::OnMarginChanged(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585587)

<a id="sym-1589163"></a>

## URichTextBlock::RebuildWidget

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 237 · prototype

```
TSharedRef<SWidget> URichTextBlock::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585552)

<a id="sym-1589164"></a>

## URichTextBlock::UpdateStyleData

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 239 · prototype

```
void URichTextBlock::UpdateStyleData()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585554)

<a id="sym-1589165"></a>

## URichTextBlock::RebuildStyleInstance

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 240 · prototype

```
void URichTextBlock::RebuildStyleInstance()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585557)

<a id="sym-1589166"></a>

## URichTextBlock::CreateDecorators

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 241 · prototype

```
void URichTextBlock::CreateDecorators(TArray<TSharedRef<class ITextDecorator>> & OutDecorators)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585563)

<a id="sym-1589167"></a>

## URichTextBlock::CreateMarkupParser

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 242 · prototype

```
TSharedPtr<class IRichTextMarkupParser> URichTextBlock::CreateMarkupParser()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585564)

<a id="sym-1589168"></a>

## URichTextBlock::CreateMarkupWriter

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 243 · prototype

```
TSharedPtr<class IRichTextMarkupWriter> URichTextBlock::CreateMarkupWriter()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585565)

<a id="sym-1589169"></a>

## URichTextBlock::BeginDefaultStyleOverride

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 245 · prototype

```
void URichTextBlock::BeginDefaultStyleOverride()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585566)

<a id="sym-1589170"></a>

## URichTextBlock::ApplyUpdatedDefaultTextStyle

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 246 · prototype

```
void URichTextBlock::ApplyUpdatedDefaultTextStyle()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585596)

<a id="sym-1589171"></a>

## URichTextBlock::GetDefaultTextStyleOverride

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 248 · prototype

```
const FTextBlockStyle & URichTextBlock::GetDefaultTextStyleOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585592)

<a id="sym-1589172"></a>

## URichTextBlock::GetMinDesiredWidth

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 249 · prototype

```
float URichTextBlock::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585593)

<a id="sym-1589173"></a>

## URichTextBlock::GetTransformPolicy

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 250 · prototype

```
ETextTransformPolicy URichTextBlock::GetTransformPolicy() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585594)

<a id="sym-1589174"></a>

## URichTextBlock::GetOverflowPolicy

Source/Runtime/UMG/Public/Components/RichTextBlock.h, строка 251 · prototype

```
ETextOverflowPolicy URichTextBlock::GetOverflowPolicy() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585595)

<a id="sym-1589175"></a>

## FRichTextDecorator::FRichTextDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 22 · prototype

```
FRichTextDecorator::FRichTextDecorator(URichTextBlock * InOwner)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585598)

<a id="sym-1589176"></a>

## FRichTextDecorator::~FRichTextDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 24 · prototype

```
FRichTextDecorator::~FRichTextDecorator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1589177"></a>

## FRichTextDecorator::Supports

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 27 · function

```
bool FRichTextDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1589178"></a>

## FRichTextDecorator::Create

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 32 · prototype

```
TSharedRef<ISlateRun> FRichTextDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585599)

<a id="sym-1589179"></a>

## FRichTextDecorator::CreateDecoratorWidget

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 36 · prototype

```
TSharedPtr<SWidget> FRichTextDecorator::CreateDecoratorWidget(const FTextRunInfo & RunInfo,const FTextBlockStyle & DefaultTextStyle) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585601)

Комментарий исходника

```
Override this function if you want to create a unique widget like an image
```

<a id="sym-1589180"></a>

## FRichTextDecorator::CreateDecoratorText

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 39 · prototype

```
void FRichTextDecorator::CreateDecoratorText(const FTextRunInfo & RunInfo,FTextBlockStyle & InOutTextStyle,FString & InOutString) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585602)

Комментарий исходника

```
Override this function if you want to dynamically generate text, optionally changing the style. InOutString will start as the content between tags
```

<a id="sym-1589181"></a>

## URichTextBlockDecorator::URichTextBlockDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 50 · prototype

```
URichTextBlockDecorator::URichTextBlockDecorator(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585603)

<a id="sym-1589182"></a>

## URichTextBlockDecorator::CreateDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockDecorator.h, строка 52 · prototype

```
TSharedPtr<ITextDecorator> URichTextBlockDecorator::CreateDecorator(URichTextBlock * InOwner)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585604)

<a id="sym-1589183"></a>

## FRichImageRow::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Components/RichTextBlockImageDecorator.h, строка 23 · prototype

```
FRichImageRow::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1589184"></a>

## URichTextBlockImageDecorator::URichTextBlockImageDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockImageDecorator.h, строка 44 · prototype

```
URichTextBlockImageDecorator::URichTextBlockImageDecorator(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585610)

<a id="sym-1589185"></a>

## URichTextBlockImageDecorator::CreateDecorator

Source/Runtime/UMG/Public/Components/RichTextBlockImageDecorator.h, строка 46 · prototype

```
TSharedPtr<ITextDecorator> URichTextBlockImageDecorator::CreateDecorator(URichTextBlock * InOwner)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585613)

<a id="sym-1589186"></a>

## URichTextBlockImageDecorator::FindImageBrush

Source/Runtime/UMG/Public/Components/RichTextBlockImageDecorator.h, строка 48 · prototype

```
const FSlateBrush * URichTextBlockImageDecorator::FindImageBrush(FName TagOrId,bool bWarnIfMissing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585611)

<a id="sym-1589187"></a>

## URichTextBlockImageDecorator::FindImageRow

Source/Runtime/UMG/Public/Components/RichTextBlockImageDecorator.h, строка 52 · prototype

```
FRichImageRow * URichTextBlockImageDecorator::FindImageRow(FName TagOrId,bool bWarnIfMissing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585612)

<a id="sym-1589188"></a>

## USafeZone::USafeZone

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 32 · prototype

```
USafeZone::USafeZone()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585614)

<a id="sym-1589189"></a>

## USafeZone::GetPaletteCategory

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 35 · prototype

```
const FText USafeZone::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585615)

<a id="sym-1589190"></a>

## USafeZone::OnDesignerChanged

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 37 · prototype

```
void USafeZone::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585616)

<a id="sym-1589191"></a>

## USafeZone::OnSlotAdded

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 40 · prototype

```
void USafeZone::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585617)

<a id="sym-1589192"></a>

## USafeZone::OnSlotRemoved

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 41 · prototype

```
void USafeZone::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585618)

<a id="sym-1589193"></a>

## USafeZone::GetSlotClass

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 42 · prototype

```
UClass * USafeZone::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585619)

<a id="sym-1589194"></a>

## USafeZone::UpdateWidgetProperties

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 44 · prototype

```
void USafeZone::UpdateWidgetProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585620)

<a id="sym-1589195"></a>

## USafeZone::SetSidesToPad

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 47 · prototype

```
void USafeZone::SetSidesToPad(bool InPadLeft,bool InPadRight,bool InPadTop,bool InPadBottom)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585621)

<a id="sym-1589196"></a>

## USafeZone::RebuildWidget

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 73 · prototype

```
TSharedRef<SWidget> USafeZone::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585622)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589197"></a>

## USafeZone::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 76 · prototype

```
void USafeZone::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585623)

<a id="sym-1589198"></a>

## USafeZone::SetPadLeft

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 78 · prototype

```
void USafeZone::SetPadLeft(bool InPadLeft)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585624)

<a id="sym-1589199"></a>

## USafeZone::GetPadLeft

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 79 · prototype

```
bool USafeZone::GetPadLeft() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585625)

<a id="sym-1589200"></a>

## USafeZone::SetPadRight

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 81 · prototype

```
void USafeZone::SetPadRight(bool InPadRight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585626)

<a id="sym-1589201"></a>

## USafeZone::GetPadRight

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 82 · prototype

```
bool USafeZone::GetPadRight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585627)

<a id="sym-1589202"></a>

## USafeZone::SetPadTop

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 84 · prototype

```
void USafeZone::SetPadTop(bool InPadTop)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585628)

<a id="sym-1589203"></a>

## USafeZone::GetPadTop

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 85 · prototype

```
bool USafeZone::GetPadTop() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585629)

<a id="sym-1589204"></a>

## USafeZone::SetPadBottom

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 87 · prototype

```
void USafeZone::SetPadBottom(bool InPadBottom)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585630)

<a id="sym-1589205"></a>

## USafeZone::GetPadBottom

Source/Runtime/UMG/Public/Components/SafeZone.h, строка 88 · prototype

```
bool USafeZone::GetPadBottom() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585631)

<a id="sym-1589206"></a>

## USafeZoneSlot::USafeZoneSlot

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 40 · prototype

```
USafeZoneSlot::USafeZoneSlot()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585632)

<a id="sym-1589207"></a>

## USafeZoneSlot::SetIsTitleSafe

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 42 · prototype

```
void USafeZoneSlot::SetIsTitleSafe(bool InIsTitleSafe)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585636)

<a id="sym-1589208"></a>

## USafeZoneSlot::IsTitleSafe

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 43 · prototype

```
bool USafeZoneSlot::IsTitleSafe() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585637)

<a id="sym-1589209"></a>

## USafeZoneSlot::SetSafeAreaScale

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 45 · prototype

```
void USafeZoneSlot::SetSafeAreaScale(const FMargin & InSafeAreaScale)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585638)

<a id="sym-1589210"></a>

## USafeZoneSlot::GetSafeAreaScale

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 46 · prototype

```
const FMargin & USafeZoneSlot::GetSafeAreaScale() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585639)

<a id="sym-1589211"></a>

## USafeZoneSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 48 · prototype

```
void USafeZoneSlot::SetHorizontalAlignment(EHorizontalAlignment InHAlign)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585640)

<a id="sym-1589212"></a>

## USafeZoneSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 49 · prototype

```
const EHorizontalAlignment USafeZoneSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585641)

<a id="sym-1589213"></a>

## USafeZoneSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 51 · prototype

```
void USafeZoneSlot::SetVerticalAlignment(EVerticalAlignment InVAlign)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585642)

<a id="sym-1589214"></a>

## USafeZoneSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 52 · prototype

```
const EVerticalAlignment USafeZoneSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585643)

<a id="sym-1589215"></a>

## USafeZoneSlot::SetPadding

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 54 · prototype

```
void USafeZoneSlot::SetPadding(const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585644)

<a id="sym-1589216"></a>

## USafeZoneSlot::GetPadding

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 55 · prototype

```
const FMargin & USafeZoneSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585645)

<a id="sym-1589217"></a>

## USafeZoneSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 58 · prototype

```
void USafeZoneSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585635)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589218"></a>

## USafeZoneSlot::BuildSlot

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 62 · prototype

```
void USafeZoneSlot::BuildSlot(TSharedRef<SSafeZone> InSafeZone)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585634)

Комментарий исходника

```
Builds the underlying slot for the slate button.
```

<a id="sym-1589219"></a>

## USafeZoneSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/SafeZoneSlot.h, строка 64 · prototype

```
void USafeZoneSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585633)

<a id="sym-1589220"></a>

## UScaleBox::SetStretch

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 49 · prototype

```
void UScaleBox::SetStretch(EStretch::Type InStretch)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585649)

<a id="sym-1589221"></a>

## UScaleBox::GetStretch

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 51 · prototype

```
EStretch::Type UScaleBox::GetStretch() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585650)

<a id="sym-1589222"></a>

## UScaleBox::SetStretchDirection

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 54 · prototype

```
void UScaleBox::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585651)

<a id="sym-1589223"></a>

## UScaleBox::GetStretchDirection

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 56 · prototype

```
EStretchDirection::Type UScaleBox::GetStretchDirection() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585652)

<a id="sym-1589224"></a>

## UScaleBox::SetUserSpecifiedScale

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 59 · prototype

```
void UScaleBox::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585653)

<a id="sym-1589225"></a>

## UScaleBox::GetUserSpecifiedScale

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 61 · prototype

```
float UScaleBox::GetUserSpecifiedScale() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585654)

<a id="sym-1589226"></a>

## UScaleBox::SetIgnoreInheritedScale

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 64 · prototype

```
void UScaleBox::SetIgnoreInheritedScale(bool bInIgnoreInheritedScale)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585655)

<a id="sym-1589227"></a>

## UScaleBox::IsIgnoreInheritedScale

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 66 · prototype

```
bool UScaleBox::IsIgnoreInheritedScale() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585656)

<a id="sym-1589228"></a>

## UScaleBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 71 · prototype

```
void UScaleBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585657)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589229"></a>

## UScaleBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 74 · prototype

```
void UScaleBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585647)

<a id="sym-1589230"></a>

## UScaleBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 77 · prototype

```
const FText UScaleBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585662)

<a id="sym-1589231"></a>

## UScaleBox::CanEditChange

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 78 · prototype

```
bool UScaleBox::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585663)

<a id="sym-1589232"></a>

## UScaleBox::OnDesignerChanged

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 79 · prototype

```
void UScaleBox::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585664)

<a id="sym-1589233"></a>

## UScaleBox::Serialize

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 82 · prototype

```
void UScaleBox::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585661)

<a id="sym-1589234"></a>

## UScaleBox::GetSlotClass

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 87 · prototype

```
UClass * UScaleBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585658)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589235"></a>

## UScaleBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 88 · prototype

```
void UScaleBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585659)

<a id="sym-1589236"></a>

## UScaleBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 89 · prototype

```
void UScaleBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585660)

<a id="sym-1589237"></a>

## UScaleBox::RebuildWidget

Source/Runtime/UMG/Public/Components/ScaleBox.h, строка 101 · prototype

```
TSharedRef<SWidget> UScaleBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585648)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589238"></a>

## UScaleBoxComponent::SetStretch

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 23 · prototype

```
void UScaleBoxComponent::SetStretch(EStretch::Type InStretch)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585665)

<a id="sym-1589239"></a>

## UScaleBoxComponent::GetStretch

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 25 · prototype

```
EStretch::Type UScaleBoxComponent::GetStretch() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585666)

<a id="sym-1589240"></a>

## UScaleBoxComponent::SetStretchDirection

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 27 · prototype

```
void UScaleBoxComponent::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585667)

<a id="sym-1589241"></a>

## UScaleBoxComponent::GetStretchDirection

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 29 · prototype

```
EStretchDirection::Type UScaleBoxComponent::GetStretchDirection() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585668)

<a id="sym-1589242"></a>

## UScaleBoxComponent::SetUserSpecifiedScale

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 31 · prototype

```
void UScaleBoxComponent::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585669)

<a id="sym-1589243"></a>

## UScaleBoxComponent::GetUserSpecifiedScale

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 33 · prototype

```
float UScaleBoxComponent::GetUserSpecifiedScale() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585670)

<a id="sym-1589244"></a>

## UScaleBoxComponent::SetIgnoreInheritedScale

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 35 · prototype

```
void UScaleBoxComponent::SetIgnoreInheritedScale(bool bInIgnoreInheritedScale)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585671)

<a id="sym-1589245"></a>

## UScaleBoxComponent::IsIgnoreInheritedScale

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 37 · prototype

```
bool UScaleBoxComponent::IsIgnoreInheritedScale() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585672)

<a id="sym-1589246"></a>

## UScaleBoxComponent::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 41 · prototype

```
EHorizontalAlignment UScaleBoxComponent::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585673)

<a id="sym-1589247"></a>

## UScaleBoxComponent::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 43 · prototype

```
void UScaleBoxComponent::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585674)

<a id="sym-1589248"></a>

## UScaleBoxComponent::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 45 · prototype

```
EVerticalAlignment UScaleBoxComponent::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585675)

<a id="sym-1589249"></a>

## UScaleBoxComponent::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 47 · prototype

```
void UScaleBoxComponent::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585676)

<a id="sym-1589250"></a>

## UScaleBoxComponent::CanEditChange

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 50 · prototype

```
bool UScaleBoxComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585677)

<a id="sym-1589251"></a>

## UScaleBoxComponent::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 55 · prototype

```
void UScaleBoxComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585678)

Комментарий исходника

```
UObject interface
```

<a id="sym-1589252"></a>

## UScaleBoxComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 59 · prototype

```
TSharedRef<SWidget> UScaleBoxComponent::RebuildWidgetWithContent(const TSharedRef<SWidget> OwnerContent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585680)

<a id="sym-1589253"></a>

## UScaleBoxComponent::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScaleBoxComponent.h, строка 68 · prototype

```
void UScaleBoxComponent::SynchronizeProperties(TSharedRef<SScaleBox> ScaleBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585679)

<a id="sym-1589254"></a>

## UScaleBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 42 · prototype

```
void UScaleBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585684)

<a id="sym-1589255"></a>

## UScaleBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 44 · prototype

```
EHorizontalAlignment UScaleBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585685)

<a id="sym-1589256"></a>

## UScaleBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 47 · prototype

```
void UScaleBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585686)

<a id="sym-1589257"></a>

## UScaleBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 50 · prototype

```
EVerticalAlignment UScaleBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585687)

<a id="sym-1589258"></a>

## UScaleBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 53 · prototype

```
void UScaleBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585688)

<a id="sym-1589259"></a>

## UScaleBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 56 · prototype

```
void UScaleBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585689)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589260"></a>

## UScaleBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 60 · prototype

```
void UScaleBoxSlot::BuildSlot(TSharedRef<SScaleBox> InScaleBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585683)

Комментарий исходника

```
Builds the underlying slot for the slate ScaleBox.
```

<a id="sym-1589261"></a>

## UScaleBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ScaleBoxSlot.h, строка 62 · prototype

```
void UScaleBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585682)

<a id="sym-1589262"></a>

## UScrollBar::SetState

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 62 · prototype

```
void UScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585694)

Комментарий исходника

```
Set the offset and size of the track's thumb.
Note that the maximum offset is 1.0-ThumbSizeFraction.
If the user can view 1/3 of the items in a single page, the maximum offset will be ~0.667f

@param InOffsetFraction     Offset of the thumbnail from the top as a fraction of the total available scroll space.
@param InThumbSizeFraction  Size of thumbnail as a fraction of the total available scroll space.
```

<a id="sym-1589263"></a>

## UScrollBar::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 65 · prototype

```
void UScrollBar::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585693)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589264"></a>

## UScrollBar::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 69 · prototype

```
void UScrollBar::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585691)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589265"></a>

## UScrollBar::Serialize

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 74 · prototype

```
void UScrollBar::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585695)

<a id="sym-1589266"></a>

## UScrollBar::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 80 · prototype

```
const FText UScrollBar::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585708)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589267"></a>

## UScrollBar::GetWidgetStyle

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 85 · prototype

```
const FScrollBarStyle & UScrollBar::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585696)

Комментарий исходника

```
@return the style of scrollbar.
```

<a id="sym-1589268"></a>

## UScrollBar::SetWidgetStyle

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 87 · prototype

```
void UScrollBar::SetWidgetStyle(const FScrollBarStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585697)

Комментарий исходника

```
Sets the style of scrollbar.
```

<a id="sym-1589269"></a>

## UScrollBar::IsAlwaysShowScrollbar

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 90 · prototype

```
bool UScrollBar::IsAlwaysShowScrollbar() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585698)

Комментарий исходника

```
@return True if the scrollbar should always show.
```

<a id="sym-1589270"></a>

## UScrollBar::SetAlwaysShowScrollbar

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 92 · prototype

```
void UScrollBar::SetAlwaysShowScrollbar(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585699)

Комментарий исходника

```
Sets whether the scrollbar should always show.
```

<a id="sym-1589271"></a>

## UScrollBar::IsAlwaysShowScrollbarTrack

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 95 · prototype

```
bool UScrollBar::IsAlwaysShowScrollbarTrack() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585700)

Комментарий исходника

```
@return True if the scrollbar track should always show.
```

<a id="sym-1589272"></a>

## UScrollBar::SetAlwaysShowScrollbarTrack

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 97 · prototype

```
void UScrollBar::SetAlwaysShowScrollbarTrack(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585701)

Комментарий исходника

```
Sets whether the scrollbar track should always show
```

<a id="sym-1589273"></a>

## UScrollBar::GetOrientation

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 100 · prototype

```
EOrientation UScrollBar::GetOrientation() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585702)

Комментарий исходника

```
@return the orientation of the scrollbar.
```

<a id="sym-1589274"></a>

## UScrollBar::GetThickness

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 103 · prototype

```
FVector2D UScrollBar::GetThickness() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585703)

Комментарий исходника

```
@return the thickness of the scrollbar.
```

<a id="sym-1589275"></a>

## UScrollBar::SetThickness

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 105 · prototype

```
void UScrollBar::SetThickness(const FVector2D & InThickness)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585704)

Комментарий исходника

```
Sets the thickness of the scrollbar.
```

<a id="sym-1589276"></a>

## UScrollBar::GetPadding

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 108 · prototype

```
FMargin UScrollBar::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585705)

Комментарий исходника

```
Sets the padding of the scrollbar.
```

<a id="sym-1589277"></a>

## UScrollBar::SetPadding

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 110 · prototype

```
void UScrollBar::SetPadding(const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585706)

Комментарий исходника

```
@return the padding of the scrollbar.
```

<a id="sym-1589278"></a>

## UScrollBar::RebuildWidget

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 118 · prototype

```
TSharedRef<SWidget> UScrollBar::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585692)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589279"></a>

## UScrollBar::InitOrientation

Source/Runtime/UMG/Public/Components/ScrollBar.h, строка 122 · prototype

```
void UScrollBar::InitOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585707)

Комментарий исходника

```
Initialize the orientation of the scrollbar in the constructor before the SWidget is constructed.
```

<a id="sym-1589280"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnScrollBoxFocusReceivedEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScrollBoxFocusReceivedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589281"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnScrollBoxFocusLostEvent)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScrollBoxFocusLostEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589282"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnScrollBoxFocusUpdatedEvent,const UWidget *,ScrollBox,const bool,bFocused)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScrollBoxFocusUpdatedEvent,const UWidget *,ScrollBox,const bool,bFocused). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1589283"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnUserScrolledEvent,float,CurrentOffset)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserScrolledEvent,float,CurrentOffset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1589284"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnScrollBarVisibilityChangedEvent,ESlateVisibility,NewVisibility)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScrollBarVisibilityChangedEvent,ESlateVisibility,NewVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1589285"></a>

## UScrollBox::SetWidgetStyle

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 145 · prototype

```
void UScrollBox::SetWidgetStyle(const FScrollBoxStyle & NewWidgetStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585728)

<a id="sym-1589286"></a>

## UScrollBox::GetWidgetStyle

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 147 · prototype

```
const FScrollBoxStyle & UScrollBox::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585729)

<a id="sym-1589287"></a>

## UScrollBox::SetWidgetBarStyle

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 149 · prototype

```
void UScrollBox::SetWidgetBarStyle(const FScrollBarStyle & NewWidgetBarStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585730)

<a id="sym-1589288"></a>

## UScrollBox::GetWidgetBarStyle

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 151 · prototype

```
const FScrollBarStyle & UScrollBox::GetWidgetBarStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585731)

<a id="sym-1589289"></a>

## UScrollBox::SetConsumeMouseWheel

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 154 · prototype

```
void UScrollBox::SetConsumeMouseWheel(EConsumeMouseWheel NewConsumeMouseWheel)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585734)

<a id="sym-1589290"></a>

## UScrollBox::GetConsumeMouseWheel

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 156 · prototype

```
EConsumeMouseWheel UScrollBox::GetConsumeMouseWheel() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585735)

<a id="sym-1589291"></a>

## UScrollBox::SetOrientation

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 159 · prototype

```
void UScrollBox::SetOrientation(EOrientation NewOrientation)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585736)

<a id="sym-1589292"></a>

## UScrollBox::GetOrientation

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 161 · prototype

```
EOrientation UScrollBox::GetOrientation() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585737)

<a id="sym-1589293"></a>

## UScrollBox::SetScrollBarVisibility

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 164 · prototype

```
void UScrollBox::SetScrollBarVisibility(ESlateVisibility NewScrollBarVisibility)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585738)

<a id="sym-1589294"></a>

## UScrollBox::GetScrollBarVisibility

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 166 · prototype

```
ESlateVisibility UScrollBox::GetScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585739)

<a id="sym-1589295"></a>

## UScrollBox::SetScrollbarThickness

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 169 · prototype

```
void UScrollBox::SetScrollbarThickness(const FVector2D & NewScrollbarThickness)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585740)

<a id="sym-1589296"></a>

## UScrollBox::GetScrollbarThickness

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 171 · prototype

```
FVector2D UScrollBox::GetScrollbarThickness() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585741)

<a id="sym-1589297"></a>

## UScrollBox::SetScrollbarPadding

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 174 · prototype

```
void UScrollBox::SetScrollbarPadding(const FMargin & NewScrollbarPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585742)

<a id="sym-1589298"></a>

## UScrollBox::GetScrollbarPadding

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 176 · prototype

```
FMargin UScrollBox::GetScrollbarPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585743)

<a id="sym-1589299"></a>

## UScrollBox::SetAlwaysShowScrollbar

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 179 · prototype

```
void UScrollBox::SetAlwaysShowScrollbar(bool NewAlwaysShowScrollbar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585744)

<a id="sym-1589300"></a>

## UScrollBox::IsAlwaysShowScrollbar

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 181 · prototype

```
bool UScrollBox::IsAlwaysShowScrollbar() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585745)

<a id="sym-1589301"></a>

## UScrollBox::SetAllowOverscroll

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 184 · prototype

```
void UScrollBox::SetAllowOverscroll(bool NewAllowOverscroll)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585746)

<a id="sym-1589302"></a>

## UScrollBox::IsAllowOverscroll

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 186 · prototype

```
bool UScrollBox::IsAllowOverscroll() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585747)

<a id="sym-1589303"></a>

## UScrollBox::SetAnimateWheelScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 189 · prototype

```
void UScrollBox::SetAnimateWheelScrolling(bool bShouldAnimateWheelScrolling)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585748)

<a id="sym-1589304"></a>

## UScrollBox::IsAnimateWheelScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 191 · prototype

```
bool UScrollBox::IsAnimateWheelScrolling() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585749)

<a id="sym-1589305"></a>

## UScrollBox::SetScrollAnimationInterpolationSpeed

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 194 · prototype

```
void UScrollBox::SetScrollAnimationInterpolationSpeed(float NewScrollAnimationInterpolationSpeed)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585750)

<a id="sym-1589306"></a>

## UScrollBox::GetScrollAnimationInterpolationSpeed

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 196 · prototype

```
float UScrollBox::GetScrollAnimationInterpolationSpeed() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585751)

<a id="sym-1589307"></a>

## UScrollBox::SetWheelScrollMultiplier

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 199 · prototype

```
void UScrollBox::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585752)

<a id="sym-1589308"></a>

## UScrollBox::GetWheelScrollMultiplier

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 201 · prototype

```
float UScrollBox::GetWheelScrollMultiplier() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585753)

<a id="sym-1589309"></a>

## UScrollBox::SetIsTouchScrollingEnabled

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 204 · prototype

```
void UScrollBox::SetIsTouchScrollingEnabled(bool bInEnableTouchScrolling)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585754)

<a id="sym-1589310"></a>

## UScrollBox::GetIsTouchScrollingEnabled

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 206 · prototype

```
bool UScrollBox::GetIsTouchScrollingEnabled() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585755)

<a id="sym-1589311"></a>

## UScrollBox::GetConsumePointerInput

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 209 · prototype

```
bool UScrollBox::GetConsumePointerInput() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585757)

<a id="sym-1589312"></a>

## UScrollBox::SetConsumePointerInput

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 212 · prototype

```
void UScrollBox::SetConsumePointerInput(bool bInConsumePointerInput)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585756)

<a id="sym-1589313"></a>

## UScrollBox::SetScrollWhenFocusChanges

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 215 · prototype

```
void UScrollBox::SetScrollWhenFocusChanges(EScrollWhenFocusChanges NewScrollWhenFocusChanges)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585758)

<a id="sym-1589314"></a>

## UScrollBox::GetScrollWhenFocusChanges

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 217 · prototype

```
EScrollWhenFocusChanges UScrollBox::GetScrollWhenFocusChanges() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585759)

<a id="sym-1589315"></a>

## UScrollBox::SetNavigationDestination

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 220 · prototype

```
void UScrollBox::SetNavigationDestination(const EDescendantScrollDestination NewNavigationDestination)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585732)

<a id="sym-1589316"></a>

## UScrollBox::GetNavigationDestination

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 222 · prototype

```
EDescendantScrollDestination UScrollBox::GetNavigationDestination() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585733)

<a id="sym-1589317"></a>

## UScrollBox::SetAlwaysShowScrollbarTrack

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 224 · prototype

```
void UScrollBox::SetAlwaysShowScrollbarTrack(bool NewAlwaysShowScrollbarTrack)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585765)

<a id="sym-1589318"></a>

## UScrollBox::IsAlwaysShowScrollbarTrack

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 226 · prototype

```
bool UScrollBox::IsAlwaysShowScrollbarTrack() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585766)

<a id="sym-1589319"></a>

## UScrollBox::GetNavigationScrollPadding

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 228 · prototype

```
float UScrollBox::GetNavigationScrollPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585767)

<a id="sym-1589320"></a>

## UScrollBox::SetAllowRightClickDragScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 230 · prototype

```
void UScrollBox::SetAllowRightClickDragScrolling(bool bShouldAllowRightClickDragScrolling)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585768)

<a id="sym-1589321"></a>

## UScrollBox::IsAllowRightClickDragScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 232 · prototype

```
bool UScrollBox::IsAllowRightClickDragScrolling() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585769)

<a id="sym-1589322"></a>

## UScrollBox::IsFrontPadScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 234 · prototype

```
bool UScrollBox::IsFrontPadScrolling() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585770)

<a id="sym-1589323"></a>

## UScrollBox::IsBackPadScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 236 · prototype

```
bool UScrollBox::IsBackPadScrolling() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585771)

<a id="sym-1589324"></a>

## UScrollBox::EndInertialScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 240 · prototype

```
void UScrollBox::EndInertialScrolling()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585760)

Комментарий исходника

```
Instantly stops any inertial scrolling that is currently in progress
```

<a id="sym-1589325"></a>

## UScrollBox::GetAnalogMouseWheelKey

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 243 · prototype

```
FKey UScrollBox::GetAnalogMouseWheelKey() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585761)

<a id="sym-1589326"></a>

## UScrollBox::SetAnalogMouseWheelKey

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 246 · prototype

```
void UScrollBox::SetAnalogMouseWheelKey(FKey InMouseWheelKey)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585762)

<a id="sym-1589327"></a>

## UScrollBox::GetIsFocusable

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 249 · prototype

```
bool UScrollBox::GetIsFocusable() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585763)

<a id="sym-1589328"></a>

## UScrollBox::SetIsFocusable

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 252 · prototype

```
void UScrollBox::SetIsFocusable(bool bInIsFocusable)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585764)

<a id="sym-1589329"></a>

## UScrollBox::SetScrollOffset

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 281 · prototype

```
void UScrollBox::SetScrollOffset(float NewScrollOffset)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585722)

Комментарий исходника

```
Updates the scroll offset of the scrollbox.
@param NewScrollOffset is in Slate Units.
```

<a id="sym-1589330"></a>

## UScrollBox::GetScrollOffset

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 287 · prototype

```
float UScrollBox::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585716)

Комментарий исходника

```
Gets the scroll offset of the scrollbox in Slate Units.
```

<a id="sym-1589331"></a>

## UScrollBox::GetOverscrollOffset

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 293 · prototype

```
float UScrollBox::GetOverscrollOffset() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585717)

Комментарий исходника

```
Gets the overscroll offset of the scrollbox in Slate Units.
```

<a id="sym-1589332"></a>

## UScrollBox::GetOverscrollPercentage

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 298 · prototype

```
float UScrollBox::GetOverscrollPercentage() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585718)

Комментарий исходника

```
Gets the overscroll offset of the scrollbox in percentage from its view size.
```

<a id="sym-1589333"></a>

## UScrollBox::GetScrollOffsetOfEnd

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 302 · prototype

```
float UScrollBox::GetScrollOffsetOfEnd() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585719)

Комментарий исходника

```
Gets the scroll offset of the bottom of the ScrollBox in Slate Units.
```

<a id="sym-1589334"></a>

## UScrollBox::GetViewFraction

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 306 · prototype

```
float UScrollBox::GetViewFraction() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585720)

Комментарий исходника

```
Gets the fraction currently visible in the scrollbox
```

<a id="sym-1589335"></a>

## UScrollBox::GetViewOffsetFraction

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 309 · prototype

```
float UScrollBox::GetViewOffsetFraction() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585721)

<a id="sym-1589336"></a>

## UScrollBox::ScrollToStart

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 313 · prototype

```
void UScrollBox::ScrollToStart()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585723)

Комментарий исходника

```
Scrolls the ScrollBox to the top instantly
```

<a id="sym-1589337"></a>

## UScrollBox::ScrollToEnd

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 317 · prototype

```
void UScrollBox::ScrollToEnd()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585724)

Комментарий исходника

```
Scrolls the ScrollBox to the bottom instantly during the next layout pass.
```

<a id="sym-1589338"></a>

## UScrollBox::ScrollWidgetIntoView

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 321 · prototype

```
void UScrollBox::ScrollWidgetIntoView(UWidget * WidgetToFind,bool AnimateScroll=true,EDescendantScrollDestination ScrollDestination=EDescendantScrollDestination::IntoView,float Padding=0)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585725)

Комментарий исходника

```
Scrolls the ScrollBox to the widget during the next layout pass.
```

<a id="sym-1589339"></a>

## UScrollBox::GetIsScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 325 · prototype

```
bool UScrollBox::GetIsScrolling() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585726)

Комментарий исходника

```
Returns true when the widget is currently inertial scrolling
```

<a id="sym-1589340"></a>

## UScrollBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 328 · prototype

```
void UScrollBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585715)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589341"></a>

## UScrollBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 332 · prototype

```
void UScrollBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585710)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589342"></a>

## UScrollBox::Serialize

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 337 · prototype

```
void UScrollBox::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585727)

<a id="sym-1589343"></a>

## UScrollBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 343 · prototype

```
const FText UScrollBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585780)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589344"></a>

## UScrollBox::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 344 · prototype

```
void UScrollBox::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585781)

<a id="sym-1589345"></a>

## UScrollBox::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 345 · prototype

```
void UScrollBox::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585782)

<a id="sym-1589346"></a>

## UScrollBox::GetSlotClass

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 352 · prototype

```
UClass * UScrollBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585711)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589347"></a>

## UScrollBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 353 · prototype

```
void UScrollBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585712)

<a id="sym-1589348"></a>

## UScrollBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 354 · prototype

```
void UScrollBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585713)

<a id="sym-1589349"></a>

## UScrollBox::SlateHandleUserScrolled

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 357 · prototype

```
void UScrollBox::SlateHandleUserScrolled(float CurrentOffset)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585775)

<a id="sym-1589350"></a>

## UScrollBox::SlateHandleScrollBarVisibilityChanged

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 359 · prototype

```
void UScrollBox::SlateHandleScrollBarVisibilityChanged(EVisibility NewVisibility)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585776)

<a id="sym-1589351"></a>

## UScrollBox::SlateHandleFocusReceived

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 361 · prototype

```
void UScrollBox::SlateHandleFocusReceived()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585777)

<a id="sym-1589352"></a>

## UScrollBox::SlateHandleFocusLost

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 363 · prototype

```
void UScrollBox::SlateHandleFocusLost()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585778)

<a id="sym-1589353"></a>

## UScrollBox::SlateHandleFocusChanging

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 365 · prototype

```
void UScrollBox::SlateHandleFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585779)

<a id="sym-1589354"></a>

## UScrollBox::InitBackPadScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 368 · prototype

```
void UScrollBox::InitBackPadScrolling(bool InBackPadScrolling)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585772)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1589355"></a>

## UScrollBox::InitFrontPadScrolling

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 370 · prototype

```
void UScrollBox::InitFrontPadScrolling(bool InFrontPadScrolling)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585773)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1589356"></a>

## UScrollBox::InitNavigationScrollPadding

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 372 · prototype

```
void UScrollBox::InitNavigationScrollPadding(float InNavigationScrollPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585774)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1589357"></a>

## UScrollBox::RebuildWidget

Source/Runtime/UMG/Public/Components/ScrollBox.h, строка 382 · prototype

```
TSharedRef<SWidget> UScrollBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585714)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589358"></a>

## UScrollBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 46 · prototype

```
FMargin UScrollBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585786)

<a id="sym-1589359"></a>

## UScrollBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 49 · prototype

```
void UScrollBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585787)

<a id="sym-1589360"></a>

## UScrollBoxSlot::GetSize

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 51 · prototype

```
FSlateChildSize UScrollBoxSlot::GetSize() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585788)

<a id="sym-1589361"></a>

## UScrollBoxSlot::SetSize

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 53 · prototype

```
void UScrollBoxSlot::SetSize(FSlateChildSize InSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585789)

<a id="sym-1589362"></a>

## UScrollBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 55 · prototype

```
EHorizontalAlignment UScrollBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585790)

<a id="sym-1589363"></a>

## UScrollBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 58 · prototype

```
void UScrollBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585791)

<a id="sym-1589364"></a>

## UScrollBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 60 · prototype

```
EVerticalAlignment UScrollBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585792)

<a id="sym-1589365"></a>

## UScrollBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 63 · prototype

```
void UScrollBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585793)

<a id="sym-1589366"></a>

## UScrollBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 68 · prototype

```
void UScrollBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585794)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589367"></a>

## UScrollBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 72 · prototype

```
void UScrollBoxSlot::BuildSlot(TSharedRef<SScrollBox> ScrollBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585785)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1589368"></a>

## UScrollBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ScrollBoxSlot.h, строка 74 · prototype

```
void UScrollBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585795)

<a id="sym-1589369"></a>

## USizeBox::GetWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 114 · prototype

```
float USizeBox::GetWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585799)

<a id="sym-1589370"></a>

## USizeBox::IsWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 117 · prototype

```
bool USizeBox::IsWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585800)

<a id="sym-1589371"></a>

## USizeBox::SetWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 121 · prototype

```
void USizeBox::SetWidthOverride(float InWidthOverride)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585801)

Комментарий исходника

```
When specified, ignore the content's desired size and report the WidthOverride as the Box's desired width.
```

<a id="sym-1589372"></a>

## USizeBox::ClearWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 124 · prototype

```
void USizeBox::ClearWidthOverride()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585802)

<a id="sym-1589373"></a>

## USizeBox::GetHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 127 · prototype

```
float USizeBox::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585803)

<a id="sym-1589374"></a>

## USizeBox::IsHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 130 · prototype

```
bool USizeBox::IsHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585804)

<a id="sym-1589375"></a>

## USizeBox::SetHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 134 · prototype

```
void USizeBox::SetHeightOverride(float InHeightOverride)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585805)

Комментарий исходника

```
When specified, ignore the content's desired size and report the HeightOverride as the Box's desired height.
```

<a id="sym-1589376"></a>

## USizeBox::ClearHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 137 · prototype

```
void USizeBox::ClearHeightOverride()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585806)

<a id="sym-1589377"></a>

## USizeBox::GetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 140 · prototype

```
float USizeBox::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585807)

<a id="sym-1589378"></a>

## USizeBox::IsMinDesiredWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 143 · prototype

```
bool USizeBox::IsMinDesiredWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585808)

<a id="sym-1589379"></a>

## USizeBox::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 147 · prototype

```
void USizeBox::SetMinDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585809)

Комментарий исходника

```
When specified, will report the MinDesiredWidth if larger than the content's desired width.
```

<a id="sym-1589380"></a>

## USizeBox::ClearMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 150 · prototype

```
void USizeBox::ClearMinDesiredWidth()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585810)

<a id="sym-1589381"></a>

## USizeBox::GetMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 153 · prototype

```
float USizeBox::GetMinDesiredHeight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585811)

<a id="sym-1589382"></a>

## USizeBox::IsMinDesiredHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 156 · prototype

```
bool USizeBox::IsMinDesiredHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585812)

<a id="sym-1589383"></a>

## USizeBox::SetMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 160 · prototype

```
void USizeBox::SetMinDesiredHeight(float InMinDesiredHeight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585813)

Комментарий исходника

```
When specified, will report the MinDesiredHeight if larger than the content's desired height.
```

<a id="sym-1589384"></a>

## USizeBox::ClearMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 163 · prototype

```
void USizeBox::ClearMinDesiredHeight()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585814)

<a id="sym-1589385"></a>

## USizeBox::GetMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 166 · prototype

```
float USizeBox::GetMaxDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585815)

<a id="sym-1589386"></a>

## USizeBox::IsMaxDesiredWidthOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 169 · prototype

```
bool USizeBox::IsMaxDesiredWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585816)

<a id="sym-1589387"></a>

## USizeBox::SetMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 173 · prototype

```
void USizeBox::SetMaxDesiredWidth(float InMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585817)

Комментарий исходника

```
When specified, will report the MaxDesiredWidth if smaller than the content's desired width.
```

<a id="sym-1589388"></a>

## USizeBox::ClearMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 176 · prototype

```
void USizeBox::ClearMaxDesiredWidth()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585818)

<a id="sym-1589389"></a>

## USizeBox::GetMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 179 · prototype

```
float USizeBox::GetMaxDesiredHeight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585819)

<a id="sym-1589390"></a>

## USizeBox::IsMaxDesiredHeightOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 182 · prototype

```
bool USizeBox::IsMaxDesiredHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585820)

<a id="sym-1589391"></a>

## USizeBox::SetMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 186 · prototype

```
void USizeBox::SetMaxDesiredHeight(float InMaxDesiredHeight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585821)

Комментарий исходника

```
When specified, will report the MaxDesiredHeight if smaller than the content's desired height.
```

<a id="sym-1589392"></a>

## USizeBox::ClearMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 189 · prototype

```
void USizeBox::ClearMaxDesiredHeight()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585822)

<a id="sym-1589393"></a>

## USizeBox::GetMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 192 · prototype

```
float USizeBox::GetMinAspectRatio() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585823)

<a id="sym-1589394"></a>

## USizeBox::IsMinAspectRatioOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 195 · prototype

```
bool USizeBox::IsMinAspectRatioOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585824)

<a id="sym-1589395"></a>

## USizeBox::SetMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 198 · prototype

```
void USizeBox::SetMinAspectRatio(float InMinAspectRatio)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585825)

<a id="sym-1589396"></a>

## USizeBox::ClearMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 201 · prototype

```
void USizeBox::ClearMinAspectRatio()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585826)

<a id="sym-1589397"></a>

## USizeBox::GetMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 204 · prototype

```
float USizeBox::GetMaxAspectRatio() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585827)

<a id="sym-1589398"></a>

## USizeBox::IsMaxAspectRatioOverride

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 207 · prototype

```
bool USizeBox::IsMaxAspectRatioOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585828)

<a id="sym-1589399"></a>

## USizeBox::SetMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 210 · prototype

```
void USizeBox::SetMaxAspectRatio(float InMaxAspectRatio)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585829)

<a id="sym-1589400"></a>

## USizeBox::ClearMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 213 · prototype

```
void USizeBox::ClearMaxAspectRatio()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585830)

<a id="sym-1589401"></a>

## USizeBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 217 · prototype

```
void USizeBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585831)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589402"></a>

## USizeBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 221 · prototype

```
void USizeBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585797)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1589403"></a>

## USizeBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 225 · prototype

```
const FText USizeBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585835)

<a id="sym-1589404"></a>

## USizeBox::GetSlotClass

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 231 · prototype

```
UClass * USizeBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585832)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589405"></a>

## USizeBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 232 · prototype

```
void USizeBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585833)

<a id="sym-1589406"></a>

## USizeBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 233 · prototype

```
void USizeBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585834)

<a id="sym-1589407"></a>

## USizeBox::RebuildWidget

Source/Runtime/UMG/Public/Components/SizeBox.h, строка 237 · prototype

```
TSharedRef<SWidget> USizeBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585798)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589408"></a>

## USizeBoxComponent::GetWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 23 · prototype

```
float USizeBoxComponent::GetWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585836)

<a id="sym-1589409"></a>

## USizeBoxComponent::IsWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 26 · prototype

```
bool USizeBoxComponent::IsWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585837)

<a id="sym-1589410"></a>

## USizeBoxComponent::SetWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 29 · prototype

```
void USizeBoxComponent::SetWidthOverride(float InWidthOverride)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585838)

Комментарий исходника

```
When specified, ignore the content's desired size and report the WidthOverride as the Box's desired width.
```

<a id="sym-1589411"></a>

## USizeBoxComponent::ClearWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 32 · prototype

```
void USizeBoxComponent::ClearWidthOverride()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585839)

<a id="sym-1589412"></a>

## USizeBoxComponent::GetHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 35 · prototype

```
float USizeBoxComponent::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585840)

<a id="sym-1589413"></a>

## USizeBoxComponent::IsHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 38 · prototype

```
bool USizeBoxComponent::IsHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585841)

<a id="sym-1589414"></a>

## USizeBoxComponent::SetHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 41 · prototype

```
void USizeBoxComponent::SetHeightOverride(float InHeightOverride)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585842)

Комментарий исходника

```
When specified, ignore the content's desired size and report the HeightOverride as the Box's desired height.
```

<a id="sym-1589415"></a>

## USizeBoxComponent::ClearHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 44 · prototype

```
void USizeBoxComponent::ClearHeightOverride()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585843)

<a id="sym-1589416"></a>

## USizeBoxComponent::GetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 47 · prototype

```
float USizeBoxComponent::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585844)

<a id="sym-1589417"></a>

## USizeBoxComponent::IsMinDesiredWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 50 · prototype

```
bool USizeBoxComponent::IsMinDesiredWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585845)

<a id="sym-1589418"></a>

## USizeBoxComponent::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 53 · prototype

```
void USizeBoxComponent::SetMinDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585846)

Комментарий исходника

```
When specified, will report the MinDesiredWidth if larger than the content's desired width.
```

<a id="sym-1589419"></a>

## USizeBoxComponent::ClearMinDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 56 · prototype

```
void USizeBoxComponent::ClearMinDesiredWidth()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585847)

<a id="sym-1589420"></a>

## USizeBoxComponent::GetMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 59 · prototype

```
float USizeBoxComponent::GetMinDesiredHeight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585848)

<a id="sym-1589421"></a>

## USizeBoxComponent::IsMinDesiredHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 62 · prototype

```
bool USizeBoxComponent::IsMinDesiredHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585849)

<a id="sym-1589422"></a>

## USizeBoxComponent::SetMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 65 · prototype

```
void USizeBoxComponent::SetMinDesiredHeight(float InMinDesiredHeight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585850)

Комментарий исходника

```
When specified, will report the MinDesiredHeight if larger than the content's desired height.
```

<a id="sym-1589423"></a>

## USizeBoxComponent::ClearMinDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 68 · prototype

```
void USizeBoxComponent::ClearMinDesiredHeight()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585851)

<a id="sym-1589424"></a>

## USizeBoxComponent::GetMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 71 · prototype

```
float USizeBoxComponent::GetMaxDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585852)

<a id="sym-1589425"></a>

## USizeBoxComponent::IsMaxDesiredWidthOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 74 · prototype

```
bool USizeBoxComponent::IsMaxDesiredWidthOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585853)

<a id="sym-1589426"></a>

## USizeBoxComponent::SetMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 77 · prototype

```
void USizeBoxComponent::SetMaxDesiredWidth(float InMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585854)

Комментарий исходника

```
When specified, will report the MaxDesiredWidth if smaller than the content's desired width.
```

<a id="sym-1589427"></a>

## USizeBoxComponent::ClearMaxDesiredWidth

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 80 · prototype

```
void USizeBoxComponent::ClearMaxDesiredWidth()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585855)

<a id="sym-1589428"></a>

## USizeBoxComponent::GetMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 83 · prototype

```
float USizeBoxComponent::GetMaxDesiredHeight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585856)

<a id="sym-1589429"></a>

## USizeBoxComponent::IsMaxDesiredHeightOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 86 · prototype

```
bool USizeBoxComponent::IsMaxDesiredHeightOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585857)

<a id="sym-1589430"></a>

## USizeBoxComponent::SetMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 89 · prototype

```
void USizeBoxComponent::SetMaxDesiredHeight(float InMaxDesiredHeight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585858)

Комментарий исходника

```
When specified, will report the MaxDesiredHeight if smaller than the content's desired height.
```

<a id="sym-1589431"></a>

## USizeBoxComponent::ClearMaxDesiredHeight

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 92 · prototype

```
void USizeBoxComponent::ClearMaxDesiredHeight()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585859)

<a id="sym-1589432"></a>

## USizeBoxComponent::GetMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 95 · prototype

```
float USizeBoxComponent::GetMinAspectRatio() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585860)

<a id="sym-1589433"></a>

## USizeBoxComponent::IsMinAspectRatioOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 98 · prototype

```
bool USizeBoxComponent::IsMinAspectRatioOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585861)

<a id="sym-1589434"></a>

## USizeBoxComponent::SetMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 100 · prototype

```
void USizeBoxComponent::SetMinAspectRatio(float InMinAspectRatio)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585862)

<a id="sym-1589435"></a>

## USizeBoxComponent::ClearMinAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 103 · prototype

```
void USizeBoxComponent::ClearMinAspectRatio()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585863)

<a id="sym-1589436"></a>

## USizeBoxComponent::GetMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 106 · prototype

```
float USizeBoxComponent::GetMaxAspectRatio() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585864)

<a id="sym-1589437"></a>

## USizeBoxComponent::IsMaxAspectRatioOverride

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 109 · prototype

```
bool USizeBoxComponent::IsMaxAspectRatioOverride() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585865)

<a id="sym-1589438"></a>

## USizeBoxComponent::SetMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 111 · prototype

```
void USizeBoxComponent::SetMaxAspectRatio(float InMaxAspectRatio)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585866)

<a id="sym-1589439"></a>

## USizeBoxComponent::ClearMaxAspectRatio

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 114 · prototype

```
void USizeBoxComponent::ClearMaxAspectRatio()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585867)

<a id="sym-1589440"></a>

## USizeBoxComponent::GetPadding

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 118 · prototype

```
FMargin USizeBoxComponent::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585868)

<a id="sym-1589441"></a>

## USizeBoxComponent::SetPadding

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 120 · prototype

```
void USizeBoxComponent::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585869)

<a id="sym-1589442"></a>

## USizeBoxComponent::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 122 · prototype

```
EHorizontalAlignment USizeBoxComponent::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585870)

<a id="sym-1589443"></a>

## USizeBoxComponent::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 124 · prototype

```
void USizeBoxComponent::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585871)

<a id="sym-1589444"></a>

## USizeBoxComponent::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 126 · prototype

```
EVerticalAlignment USizeBoxComponent::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585872)

<a id="sym-1589445"></a>

## USizeBoxComponent::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 128 · prototype

```
void USizeBoxComponent::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585873)

<a id="sym-1589446"></a>

## USizeBoxComponent::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 132 · prototype

```
void USizeBoxComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585874)

Комментарий исходника

```
UObject interface
```

<a id="sym-1589447"></a>

## USizeBoxComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 136 · prototype

```
TSharedRef<SWidget> USizeBoxComponent::RebuildWidgetWithContent(const TSharedRef<SWidget> OwnerContent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585876)

<a id="sym-1589448"></a>

## USizeBoxComponent::SynchronizeProperties

Source/Runtime/UMG/Public/Components/SizeBoxComponent.h, строка 140 · prototype

```
void USizeBoxComponent::SynchronizeProperties(TSharedRef<SBox> SizeBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585875)

<a id="sym-1589449"></a>

## USizeBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 44 · prototype

```
FMargin USizeBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585880)

<a id="sym-1589450"></a>

## USizeBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 47 · prototype

```
void USizeBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585881)

<a id="sym-1589451"></a>

## USizeBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 49 · prototype

```
EHorizontalAlignment USizeBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585882)

<a id="sym-1589452"></a>

## USizeBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 52 · prototype

```
void USizeBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585883)

<a id="sym-1589453"></a>

## USizeBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 54 · prototype

```
EVerticalAlignment USizeBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585884)

<a id="sym-1589454"></a>

## USizeBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 57 · prototype

```
void USizeBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585885)

<a id="sym-1589455"></a>

## USizeBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 62 · prototype

```
void USizeBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585886)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589456"></a>

## USizeBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 66 · prototype

```
void USizeBoxSlot::BuildSlot(TSharedRef<SBox> InSizeBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585879)

Комментарий исходника

```
Builds the underlying slot for the slate SizeBox.
```

<a id="sym-1589457"></a>

## USizeBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/SizeBoxSlot.h, строка 68 · prototype

```
void USizeBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585878)

<a id="sym-1589458"></a>

## USlateAccessibleWidgetData::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 66 · prototype

```
USlateAccessibleWidgetData::DECLARE_DYNAMIC_DELEGATE_RetVal(FText,FGetText)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589459"></a>

## USlateAccessibleWidgetData::USlateAccessibleWidgetData

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 68 · function

```
USlateAccessibleWidgetData::USlateAccessibleWidgetData()
```

AST · строки 68–73

```
70 Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
71 Записывает в AccessibleSummaryBehavior значение ESlateAccessibleBehavior::Auto
72 Записывает в bCanChildrenBeAccessible значение true
```

<a id="sym-1589460"></a>

## USlateAccessibleWidgetData::CreateAccessibleTextAttribute

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 75 · function

```
TAttribute<FText> USlateAccessibleWidgetData::CreateAccessibleTextAttribute()
```

AST · строки 75–80

```
77 Возвращает AccessibleTextDelegate.IsBound() ? TAttribute<FText>::Create(AccessibleTextDelegate.GetUObject(), AccessibleTextDelegate.GetFunctionName()) : TAttribute<FText>(AccessibleText)
```

<a id="sym-1589461"></a>

## USlateAccessibleWidgetData::CreateAccessibleSummaryTextAttribute

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 82 · function

```
TAttribute<FText> USlateAccessibleWidgetData::CreateAccessibleSummaryTextAttribute()
```

AST · строки 82–87

```
84 Возвращает AccessibleSummaryTextDelegate.IsBound() ? TAttribute<FText>::Create(AccessibleSummaryTextDelegate.GetUObject(), AccessibleSummaryTextDelegate.GetFunctionName()) : TAttribute<FText>(AccessibleSummaryText)
```

<a id="sym-1589462"></a>

## FEventReply::FEventReply

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 134 · function

```
FEventReply::FEventReply(bool IsHandled=false)
```

AST · строки 134–137

```
135 Инициализирует — : NativeReply(IsHandled ? FReply::Handled() : FReply::Unhandled())
136 Пустое тело функции.
```

<a id="sym-1589463"></a>

## FEventReply::operator ==

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 139 · function

```
bool FEventReply::operator ==(const FEventReply & Other) const
```

AST · строки 139–139

```
139 Возвращает NativeReply.IsEventHandled() == Other.NativeReply.IsEventHandled()
```

<a id="sym-1589464"></a>

## FSlateChildSize::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 157 · prototype

```
FSlateChildSize::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1589465"></a>

## FSlateChildSize::FSlateChildSize

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 167 · function

```
FSlateChildSize::FSlateChildSize()
```

AST · строки 167–171

```
168 Инициализирует — : Value(1.0f) , SizeRule(ESlateSizeRule::Fill)
170 Пустое тело функции.
```

<a id="sym-1589466"></a>

## FSlateChildSize::FSlateChildSize

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 173 · function

```
FSlateChildSize::FSlateChildSize(ESlateSizeRule::Type InSizeRule)
```

AST · строки 173–177

```
174 Инициализирует — : Value(1.0f) , SizeRule(InSizeRule)
176 Пустое тело функции.
```

<a id="sym-1589467"></a>

## EVirtualKeyboardType::AsKeyboardType

Source/Runtime/UMG/Public/Components/SlateWrapperTypes.h, строка 197 · function

```
EKeyboardType EVirtualKeyboardType::AsKeyboardType(Type InType)
```

AST · строки 197–216

```
199 Выбор ветви — switch ( InType )
201   Ветка Type::Default
202     Возвращает EKeyboardType::Keyboard_Default
203   Ветка Type::Number
204     Возвращает EKeyboardType::Keyboard_Number
205   Ветка Type::Web
206     Возвращает EKeyboardType::Keyboard_Web
207   Ветка Type::Email
208     Возвращает EKeyboardType::Keyboard_Email
209   Ветка Type::Password
210     Возвращает EKeyboardType::Keyboard_Password
211   Ветка Type::AlphaNumeric
212     Возвращает EKeyboardType::Keyboard_AlphaNumeric
215 Возвращает EKeyboardType::Keyboard_Default
```

<a id="sym-1589468"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Slider.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnMouseCaptureBeginEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMouseCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589469"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Slider.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnMouseCaptureEndEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMouseCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589470"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Slider.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControllerCaptureBeginEvent)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589471"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Slider.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControllerCaptureEndEvent)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589472"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/Slider.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnFloatValueChangedEvent,float,Value)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFloatValueChangedEvent,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1589473"></a>

## USlider::GetValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 126 · prototype

```
float USlider::GetValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585896)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-1589474"></a>

## USlider::GetNormalizedValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 130 · prototype

```
float USlider::GetNormalizedValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585897)

Комментарий исходника

```
Get the current value scaled from 0 to 1
```

<a id="sym-1589475"></a>

## USlider::SetValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 134 · prototype

```
void USlider::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585898)

Комментарий исходника

```
Sets the current value of the slider.
```

<a id="sym-1589476"></a>

## USlider::GetMinValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 137 · prototype

```
float USlider::GetMinValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585899)

Комментарий исходника

```
Gets the minimum value of the slider.
```

<a id="sym-1589477"></a>

## USlider::SetMinValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 141 · prototype

```
void USlider::SetMinValue(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585900)

Комментарий исходника

```
Sets the minimum value of the slider.
```

<a id="sym-1589478"></a>

## USlider::GetMaxValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 144 · prototype

```
float USlider::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585901)

Комментарий исходника

```
Gets the maximum value of the slider.
```

<a id="sym-1589479"></a>

## USlider::SetMaxValue

Source/Runtime/UMG/Public/Components/Slider.h, строка 148 · prototype

```
void USlider::SetMaxValue(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585902)

Комментарий исходника

```
Sets the maximum value of the slider.
```

<a id="sym-1589480"></a>

## USlider::GetWidgetStyle

Source/Runtime/UMG/Public/Components/Slider.h, строка 151 · prototype

```
const FSliderStyle & USlider::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585903)

Комментарий исходника

```
Get the style used by the widget.
```

<a id="sym-1589481"></a>

## USlider::SetWidgetStyle

Source/Runtime/UMG/Public/Components/Slider.h, строка 154 · prototype

```
void USlider::SetWidgetStyle(const FSliderStyle & InStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585904)

Комментарий исходника

```
Set the style used by the widget.
```

<a id="sym-1589482"></a>

## USlider::GetOrientation

Source/Runtime/UMG/Public/Components/Slider.h, строка 157 · prototype

```
EOrientation USlider::GetOrientation() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585905)

Комментарий исходника

```
Getg the slider's orientation.
```

<a id="sym-1589483"></a>

## USlider::SetOrientation

Source/Runtime/UMG/Public/Components/Slider.h, строка 160 · prototype

```
void USlider::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585906)

Комментарий исходника

```
Sets the slider's orientation.
```

<a id="sym-1589484"></a>

## USlider::HasIndentHandle

Source/Runtime/UMG/Public/Components/Slider.h, строка 163 · prototype

```
bool USlider::HasIndentHandle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585907)

Комментарий исходника

```
Gets if the slidable area should be indented to fit the handle.
```

<a id="sym-1589485"></a>

## USlider::SetIndentHandle

Source/Runtime/UMG/Public/Components/Slider.h, строка 167 · prototype

```
void USlider::SetIndentHandle(bool InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585908)

Комментарий исходника

```
Sets if the slidable area should be indented to fit the handle.
```

<a id="sym-1589486"></a>

## USlider::IsLocked

Source/Runtime/UMG/Public/Components/Slider.h, строка 170 · prototype

```
bool USlider::IsLocked() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585909)

Комментарий исходника

```
Returns true when the handle is fixed.
```

<a id="sym-1589487"></a>

## USlider::SetLocked

Source/Runtime/UMG/Public/Components/Slider.h, строка 174 · prototype

```
void USlider::SetLocked(bool InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585910)

Комментарий исходника

```
Sets the handle to be interactive or fixed.
```

<a id="sym-1589488"></a>

## USlider::GetStepSize

Source/Runtime/UMG/Public/Components/Slider.h, строка 177 · prototype

```
float USlider::GetStepSize() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585911)

Комментарий исходника

```
Gets the amount to adjust the value by.
```

<a id="sym-1589489"></a>

## USlider::SetStepSize

Source/Runtime/UMG/Public/Components/Slider.h, строка 181 · prototype

```
void USlider::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585912)

Комментарий исходника

```
Sets the amount to adjust the value by, when using a controller or keyboard.
```

<a id="sym-1589490"></a>

## USlider::GetSliderBarColor

Source/Runtime/UMG/Public/Components/Slider.h, строка 184 · prototype

```
FLinearColor USlider::GetSliderBarColor() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585915)

Комментарий исходника

```
Gets the color of the slider bar.
```

<a id="sym-1589491"></a>

## USlider::SetSliderBarColor

Source/Runtime/UMG/Public/Components/Slider.h, строка 188 · prototype

```
void USlider::SetSliderBarColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585916)

Комментарий исходника

```
Sets the color of the slider bar.
```

<a id="sym-1589492"></a>

## USlider::GetSliderHandleColor

Source/Runtime/UMG/Public/Components/Slider.h, строка 191 · prototype

```
FLinearColor USlider::GetSliderHandleColor() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585913)

Комментарий исходника

```
Gets the color of the handle bar
```

<a id="sym-1589493"></a>

## USlider::SetSliderHandleColor

Source/Runtime/UMG/Public/Components/Slider.h, строка 195 · prototype

```
void USlider::SetSliderHandleColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585914)

Комментарий исходника

```
Sets the color of the handle bar
```

<a id="sym-1589494"></a>

## USlider::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Slider.h, строка 198 · prototype

```
void USlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585889)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589495"></a>

## USlider::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Slider.h, строка 202 · prototype

```
void USlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585890)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1589496"></a>

## USlider::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Slider.h, строка 206 · prototype

```
const FText USlider::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585918)

<a id="sym-1589497"></a>

## USlider::RebuildWidget

Source/Runtime/UMG/Public/Components/Slider.h, строка 214 · prototype

```
TSharedRef<SWidget> USlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585888)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589498"></a>

## USlider::HandleOnValueChanged

Source/Runtime/UMG/Public/Components/Slider.h, строка 217 · prototype

```
void USlider::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585891)

<a id="sym-1589499"></a>

## USlider::HandleOnMouseCaptureBegin

Source/Runtime/UMG/Public/Components/Slider.h, строка 218 · prototype

```
void USlider::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585892)

<a id="sym-1589500"></a>

## USlider::HandleOnMouseCaptureEnd

Source/Runtime/UMG/Public/Components/Slider.h, строка 219 · prototype

```
void USlider::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585893)

<a id="sym-1589501"></a>

## USlider::HandleOnControllerCaptureBegin

Source/Runtime/UMG/Public/Components/Slider.h, строка 220 · prototype

```
void USlider::HandleOnControllerCaptureBegin()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585894)

<a id="sym-1589502"></a>

## USlider::HandleOnControllerCaptureEnd

Source/Runtime/UMG/Public/Components/Slider.h, строка 221 · prototype

```
void USlider::HandleOnControllerCaptureEnd()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585895)

<a id="sym-1589503"></a>

## USlider::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/Slider.h, строка 224 · prototype

```
TSharedPtr<SWidget> USlider::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585917)

<a id="sym-1589504"></a>

## USlider::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Slider.h, строка 227 · prototype

```
USlider::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589505"></a>

## USpacer::GetSize

Source/Runtime/UMG/Public/Components/Spacer.h, строка 33 · prototype

```
FVector2D USpacer::GetSize() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585921)

<a id="sym-1589506"></a>

## USpacer::SetSize

Source/Runtime/UMG/Public/Components/Spacer.h, строка 37 · prototype

```
void USpacer::SetSize(FVector2D InSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585922)

Комментарий исходника

```
Sets the size of the spacer
```

<a id="sym-1589507"></a>

## USpacer::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Spacer.h, строка 40 · prototype

```
void USpacer::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585924)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1589508"></a>

## USpacer::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Spacer.h, строка 41 · prototype

```
void USpacer::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585920)

<a id="sym-1589509"></a>

## USpacer::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Spacer.h, строка 45 · prototype

```
const FText USpacer::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585925)

<a id="sym-1589510"></a>

## USpacer::RebuildWidget

Source/Runtime/UMG/Public/Components/Spacer.h, строка 50 · prototype

```
TSharedRef<SWidget> USpacer::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585923)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1589511"></a>

## USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 24 · prototype

```
USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSpinBoxValueChangedEvent,float,InValue)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpinBoxValueChangedEvent,float,InValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1589512"></a>

## USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 25 · prototype

```
USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSpinBoxValueCommittedEvent,float,InValue,ETextCommit::Type,CommitMethod)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpinBoxValueCommittedEvent,float,InValue,ETextCommit::Type,CommitMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1589513"></a>

## USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 26 · prototype

```
USpinBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSpinBoxBeginSliderMovement)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSpinBoxBeginSliderMovement). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1589514"></a>

## USpinBox::GetValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 133 · prototype

```
float USpinBox::GetValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585930)

Комментарий исходника

```
Get the current value of the spin box.
```

<a id="sym-1589515"></a>

## USpinBox::SetValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 137 · prototype

```
void USpinBox::SetValue(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585931)

Комментарий исходника

```
Set the value of the spin box.
```

<a id="sym-1589516"></a>

## USpinBox::GetWidgetStyle

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 142 · prototype

```
const FSpinBoxStyle & USpinBox::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585932)

Комментарий исходника

```
Set the style for the spin box.
```

<a id="sym-1589517"></a>

## USpinBox::SetWidgetStyle

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 145 · prototype

```
void USpinBox::SetWidgetStyle(const FSpinBoxStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585933)

Комментарий исходника

```
Get the style for the spin box.
```

<a id="sym-1589518"></a>

## USpinBox::GetMinFractionalDigits

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 149 · prototype

```
int32 USpinBox::GetMinFractionalDigits() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585934)

Комментарий исходника

```
Get the current Min Fractional Digits for the spin box.
```

<a id="sym-1589519"></a>

## USpinBox::SetMinFractionalDigits

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 153 · prototype

```
void USpinBox::SetMinFractionalDigits(int32 NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585935)

Комментарий исходника

```
Set the Min Fractional Digits for the spin box.
```

<a id="sym-1589520"></a>

## USpinBox::GetMaxFractionalDigits

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 157 · prototype

```
int32 USpinBox::GetMaxFractionalDigits() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585936)

Комментарий исходника

```
Get the current Max Fractional Digits for the spin box.
```

<a id="sym-1589521"></a>

## USpinBox::SetMaxFractionalDigits

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 161 · prototype

```
void USpinBox::SetMaxFractionalDigits(int32 NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585937)

Комментарий исходника

```
Set the Max Fractional Digits for the spin box.
```

<a id="sym-1589522"></a>

## USpinBox::GetAlwaysUsesDeltaSnap

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 165 · prototype

```
bool USpinBox::GetAlwaysUsesDeltaSnap() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585938)

Комментарий исходника

```
Get whether the spin box uses delta snap on type.
```

<a id="sym-1589523"></a>

## USpinBox::SetAlwaysUsesDeltaSnap

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 169 · prototype

```
void USpinBox::SetAlwaysUsesDeltaSnap(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585939)

Комментарий исходника

```
Set whether the spin box uses delta snap on type.
```

<a id="sym-1589524"></a>

## USpinBox::GetEnableSlider

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 172 · prototype

```
bool USpinBox::GetEnableSlider() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585940)

Комментарий исходника

```
Get whether the spin box uses the slider feature.
```

<a id="sym-1589525"></a>

## USpinBox::SetEnableSlider

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 175 · prototype

```
void USpinBox::SetEnableSlider(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585941)

Комментарий исходника

```
Set whether the spin box uses the slider feature.
```

<a id="sym-1589526"></a>

## USpinBox::GetDelta

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 179 · prototype

```
float USpinBox::GetDelta() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585942)

Комментарий исходника

```
Get the current delta for the spin box.
```

<a id="sym-1589527"></a>

## USpinBox::SetDelta

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 183 · prototype

```
void USpinBox::SetDelta(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585943)

Комментарий исходника

```
Set the delta for the spin box.
```

<a id="sym-1589528"></a>

## USpinBox::GetSliderExponent

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 186 · prototype

```
float USpinBox::GetSliderExponent() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585944)

Комментарий исходника

```
Get the current slider exponent for the spin box.
```

<a id="sym-1589529"></a>

## USpinBox::SetSliderExponent

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 189 · prototype

```
void USpinBox::SetSliderExponent(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585945)

Комментарий исходника

```
Set the slider exponent for the spin box.
```

<a id="sym-1589530"></a>

## USpinBox::GetFont

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 192 · prototype

```
const FSlateFontInfo & USpinBox::GetFont() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585946)

Комментарий исходника

```
Get the font color and opacity that overrides the style font.
```

<a id="sym-1589531"></a>

## USpinBox::SetFont

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 195 · prototype

```
void USpinBox::SetFont(const FSlateFontInfo & InFont)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585947)

Комментарий исходника

```
Set the font color and opacity that overrides the style font.
```

<a id="sym-1589532"></a>

## USpinBox::GetJustification

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 198 · prototype

```
const ETextJustify::Type USpinBox::GetJustification() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585948)

Комментарий исходника

```
Get the justification for value text.
```

<a id="sym-1589533"></a>

## USpinBox::SetJustification

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 201 · prototype

```
void USpinBox::SetJustification(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585949)

Комментарий исходника

```
Set the justification for value text.
```

<a id="sym-1589534"></a>

## USpinBox::GetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 204 · prototype

```
float USpinBox::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585950)

Комментарий исходника

```
Get the minimum width of the spin box.
```

<a id="sym-1589535"></a>

## USpinBox::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 207 · prototype

```
void USpinBox::SetMinDesiredWidth(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585951)

Комментарий исходника

```
Set the minimum width of the spin box.
```

<a id="sym-1589536"></a>

## USpinBox::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 210 · prototype

```
bool USpinBox::GetClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585952)

Комментарий исходника

```
Get whether the keyboard focus is removed from the spin box when the value is committed.
```

<a id="sym-1589537"></a>

## USpinBox::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 213 · prototype

```
void USpinBox::SetClearKeyboardFocusOnCommit(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585953)

Комментарий исходника

```
Set whether the keyboard focus is removed from the spin box when the value is committed.
```

<a id="sym-1589538"></a>

## USpinBox::GetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 216 · prototype

```
bool USpinBox::GetSelectAllTextOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585954)

Комментарий исходника

```
Get whether to select the text in the spin box when the value is committed.
```

<a id="sym-1589539"></a>

## USpinBox::SetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 219 · prototype

```
void USpinBox::SetSelectAllTextOnCommit(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585955)

Комментарий исходника

```
Set whether to select the text in the spin box when the value is committed.
```

<a id="sym-1589540"></a>

## USpinBox::GetMinValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 223 · prototype

```
float USpinBox::GetMinValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585956)

Комментарий исходника

```
Get the current minimum value that can be manually set in the spin box.
```

<a id="sym-1589541"></a>

## USpinBox::SetMinValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 227 · prototype

```
void USpinBox::SetMinValue(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585957)

Комментарий исходника

```
Set the minimum value that can be manually set in the spin box.
```

<a id="sym-1589542"></a>

## USpinBox::ClearMinValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 231 · prototype

```
void USpinBox::ClearMinValue()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585958)

Комментарий исходника

```
Clear the minimum value that can be manually set in the spin box.
```

<a id="sym-1589543"></a>

## USpinBox::GetMaxValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 235 · prototype

```
float USpinBox::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585959)

Комментарий исходника

```
Get the current maximum value that can be manually set in the spin box.
```

<a id="sym-1589544"></a>

## USpinBox::SetMaxValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 239 · prototype

```
void USpinBox::SetMaxValue(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585960)

Комментарий исходника

```
Set the maximum value that can be manually set in the spin box.
```

<a id="sym-1589545"></a>

## USpinBox::ClearMaxValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 243 · prototype

```
void USpinBox::ClearMaxValue()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585961)

Комментарий исходника

```
Clear the maximum value that can be manually set in the spin box.
```

<a id="sym-1589546"></a>

## USpinBox::GetMinSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 247 · prototype

```
float USpinBox::GetMinSliderValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585962)

Комментарий исходника

```
Get the current minimum value that can be specified using the slider.
```

<a id="sym-1589547"></a>

## USpinBox::SetMinSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 251 · prototype

```
void USpinBox::SetMinSliderValue(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585963)

Комментарий исходника

```
Set the minimum value that can be specified using the slider.
```

<a id="sym-1589548"></a>

## USpinBox::ClearMinSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 255 · prototype

```
void USpinBox::ClearMinSliderValue()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585964)

Комментарий исходника

```
Clear the minimum value that can be specified using the slider.
```

<a id="sym-1589549"></a>

## USpinBox::GetMaxSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 259 · prototype

```
float USpinBox::GetMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585965)

Комментарий исходника

```
Get the current maximum value that can be specified using the slider.
```

<a id="sym-1589550"></a>

## USpinBox::SetMaxSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 263 · prototype

```
void USpinBox::SetMaxSliderValue(float NewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585966)

Комментарий исходника

```
Set the maximum value that can be specified using the slider.
```

<a id="sym-1589551"></a>

## USpinBox::ClearMaxSliderValue

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 267 · prototype

```
void USpinBox::ClearMaxSliderValue()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585967)

Комментарий исходника

```
Clear the maximum value that can be specified using the slider.
```

<a id="sym-1589552"></a>

## USpinBox::SetForegroundColor

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 271 · prototype

```
void USpinBox::SetForegroundColor(FSlateColor InForegroundColor)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585968)

<a id="sym-1589553"></a>

## USpinBox::GetForegroundColor

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 274 · prototype

```
FSlateColor USpinBox::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585969)

Комментарий исходника

```
Get the foreground color of the spin box.
```

<a id="sym-1589554"></a>

## USpinBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 279 · prototype

```
void USpinBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585929)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589555"></a>

## USpinBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 283 · prototype

```
void USpinBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585927)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589556"></a>

## USpinBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 287 · prototype

```
const FText USpinBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585974)

<a id="sym-1589557"></a>

## USpinBox::RebuildWidget

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 293 · prototype

```
TSharedRef<SWidget> USpinBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585928)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589558"></a>

## USpinBox::HandleOnValueChanged

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 296 · prototype

```
void USpinBox::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585970)

<a id="sym-1589559"></a>

## USpinBox::HandleOnValueCommitted

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 297 · prototype

```
void USpinBox::HandleOnValueCommitted(float InValue,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585971)

<a id="sym-1589560"></a>

## USpinBox::HandleOnBeginSliderMovement

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 298 · prototype

```
void USpinBox::HandleOnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585972)

<a id="sym-1589561"></a>

## USpinBox::HandleOnEndSliderMovement

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 299 · prototype

```
void USpinBox::HandleOnEndSliderMovement(float InValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585973)

<a id="sym-1589562"></a>

## USpinBox::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/SpinBox.h, строка 341 · prototype

```
USpinBox::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589563"></a>

## UStackBox::UStackBox

Source/Runtime/UMG/Public/Components/StackBox.h, строка 26 · prototype

```
UStackBox::UStackBox()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585975)

<a id="sym-1589564"></a>

## UStackBox::GetOrientation

Source/Runtime/UMG/Public/Components/StackBox.h, строка 35 · prototype

```
EOrientation UStackBox::GetOrientation() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585980)

Комментарий исходника

```
Get the orientation of the stack box.
```

<a id="sym-1589565"></a>

## UStackBox::SetOrientation

Source/Runtime/UMG/Public/Components/StackBox.h, строка 37 · prototype

```
void UStackBox::SetOrientation(EOrientation InType)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585981)

Комментарий исходника

```
Set the orientation of the stack box. The existing elements will be rearranged.
```

<a id="sym-1589566"></a>

## UStackBox::AddChildToStackBox

Source/Runtime/UMG/Public/Components/StackBox.h, строка 41 · prototype

```
UStackBoxSlot * UStackBox::AddChildToStackBox(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585982)

Комментарий исходника

```
Adds a new child widget to the container.
```

<a id="sym-1589567"></a>

## UStackBox::ReplaceStackBoxChildAt

Source/Runtime/UMG/Public/Components/StackBox.h, строка 45 · prototype

```
bool UStackBox::ReplaceStackBoxChildAt(int32 Index,UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585983)

Комментарий исходника

```
Replace the widget at the given index it with a different widget.
```

<a id="sym-1589568"></a>

## UStackBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/StackBox.h, строка 49 · prototype

```
const FText UStackBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585986)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1589569"></a>

## UStackBox::GetSlotClass

Source/Runtime/UMG/Public/Components/StackBox.h, строка 55 · prototype

```
UClass * UStackBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585977)

Комментарий исходника

```
~ UPanelWidget
```

<a id="sym-1589570"></a>

## UStackBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/StackBox.h, строка 56 · prototype

```
void UStackBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585978)

<a id="sym-1589571"></a>

## UStackBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/StackBox.h, строка 57 · prototype

```
void UStackBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585979)

<a id="sym-1589572"></a>

## UStackBox::RebuildWidget

Source/Runtime/UMG/Public/Components/StackBox.h, строка 58 · prototype

```
TSharedRef<SWidget> UStackBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585984)

<a id="sym-1589573"></a>

## UStackBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/StackBox.h, строка 59 · prototype

```
void UStackBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585985)

<a id="sym-1589574"></a>

## UStackBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/StackBox.h, строка 62 · prototype

```
void UStackBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585976)

<a id="sym-1589575"></a>

## UStackBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 43 · prototype

```
FMargin UStackBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585990)

<a id="sym-1589576"></a>

## UStackBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 44 · prototype

```
void UStackBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585991)

<a id="sym-1589577"></a>

## UStackBoxSlot::GetSize

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 46 · prototype

```
FSlateChildSize UStackBoxSlot::GetSize() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585992)

<a id="sym-1589578"></a>

## UStackBoxSlot::SetSize

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 47 · prototype

```
void UStackBoxSlot::SetSize(FSlateChildSize InSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585993)

<a id="sym-1589579"></a>

## UStackBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 49 · prototype

```
EHorizontalAlignment UStackBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585994)

<a id="sym-1589580"></a>

## UStackBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 50 · prototype

```
void UStackBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585995)

<a id="sym-1589581"></a>

## UStackBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 52 · prototype

```
EVerticalAlignment UStackBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585996)

<a id="sym-1589582"></a>

## UStackBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 53 · prototype

```
void UStackBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585997)

<a id="sym-1589583"></a>

## UStackBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 57 · prototype

```
void UStackBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585998)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589584"></a>

## UStackBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 60 · prototype

```
void UStackBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585987)

<a id="sym-1589585"></a>

## UStackBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 63 · prototype

```
void UStackBoxSlot::BuildSlot(TSharedRef<SStackBox> InBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585988)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1589586"></a>

## UStackBoxSlot::ReplaceContent

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 66 · prototype

```
void UStackBoxSlot::ReplaceContent(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585989)

Комментарий исходника

```
Replace the slot content.
```

<a id="sym-1589587"></a>

## UStackBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 69 · prototype

```
bool UStackBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585999)

<a id="sym-1589588"></a>

## UStackBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/StackBoxSlot.h, строка 70 · prototype

```
void UStackBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1586000)

<a id="sym-1589589"></a>

## UTextBlock::GetText

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 95 · prototype

```
FText UTextBlock::GetText() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586040)

Комментарий исходника

```
Gets the widget text
@return The widget text
```

<a id="sym-1589590"></a>

## UTextBlock::SetText

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 103 · prototype

```
void UTextBlock::SetText(FText InText)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586041)

Комментарий исходника

```
Directly sets the widget text.
Warning: This will wipe any binding created for the Text property!
@param InText The text to assign to the widget
```

<a id="sym-1589591"></a>

## UTextBlock::GetColorAndOpacity

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 106 · prototype

```
FSlateColor UTextBlock::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586003)

Комментарий исходника

```
@return the color and opacity of the text in this text block.
```

<a id="sym-1589592"></a>

## UTextBlock::SetColorAndOpacity

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 114 · prototype

```
void UTextBlock::SetColorAndOpacity(FSlateColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586004)

Комментарий исходника

```
Sets the color and opacity of the text in this text block

@param InColorAndOpacity		The new text color and opacity
```

<a id="sym-1589593"></a>

## UTextBlock::SetOpacity

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 122 · prototype

```
void UTextBlock::SetOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586005)

Комментарий исходника

```
Sets the opacity of the text in this text block

@param InOpacity		The new text opacity
```

<a id="sym-1589594"></a>

## UTextBlock::GetShadowColorAndOpacity

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 125 · prototype

```
FLinearColor UTextBlock::GetShadowColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586006)

Комментарий исходника

```
@return the color and opacity of the text drop shadow.
```

<a id="sym-1589595"></a>

## UTextBlock::SetShadowColorAndOpacity

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 134 · prototype

```
void UTextBlock::SetShadowColorAndOpacity(FLinearColor InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586007)

Комментарий исходника

```
Sets the color and opacity of the text drop shadow
Note: if opacity is zero no shadow will be drawn

@param InShadowColorAndOpacity		The new drop shadow color and opacity
```

<a id="sym-1589596"></a>

## UTextBlock::GetShadowOffset

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 137 · prototype

```
FVector2D UTextBlock::GetShadowOffset() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586008)

Комментарий исходника

```
@return the offset that the text drop shadow should be drawn at.
```

<a id="sym-1589597"></a>

## UTextBlock::SetShadowOffset

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 145 · prototype

```
void UTextBlock::SetShadowOffset(FVector2D InShadowOffset)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586009)

Комментарий исходника

```
Sets the offset that the text drop shadow should be drawn at

@param InShadowOffset		The new offset
```

<a id="sym-1589598"></a>

## UTextBlock::GetFont

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 148 · prototype

```
const FSlateFontInfo & UTextBlock::GetFont() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586010)

Комментарий исходника

```
@return the font info for this text block.
```

<a id="sym-1589599"></a>

## UTextBlock::SetFont

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 156 · prototype

```
void UTextBlock::SetFont(FSlateFontInfo InFontInfo)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586011)

Комментарий исходника

```
Dynamically set the font info for this text block

@param InFontInfo The new font info
```

<a id="sym-1589600"></a>

## UTextBlock::GetStrikeBrush

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 159 · prototype

```
const FSlateBrush & UTextBlock::GetStrikeBrush() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586012)

Комментарий исходника

```
@return the brush to use to strike through text.
```

<a id="sym-1589601"></a>

## UTextBlock::SetStrikeBrush

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 167 · prototype

```
void UTextBlock::SetStrikeBrush(FSlateBrush InStrikeBrush)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586013)

Комментарий исходника

```
Dynamically set the strike brush for this text block

@param InStrikeBrush The new brush to use to strike through text
```

<a id="sym-1589602"></a>

## UTextBlock::GetMinDesiredWidth

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 170 · prototype

```
float UTextBlock::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586022)

Комментарий исходника

```
@return the minimum desired width for this text block
```

<a id="sym-1589603"></a>

## UTextBlock::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 178 · prototype

```
void UTextBlock::SetMinDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586023)

Комментарий исходника

```
Set the minimum desired width for this text block

 @param InMinDesiredWidth new minimum desired width
```

<a id="sym-1589604"></a>

## UTextBlock::SetAutoWrapText

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 186 · prototype

```
void UTextBlock::SetAutoWrapText(bool InAutoTextWrap)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586024)

Комментарий исходника

```
Set the auto wrap for this text block.

@param InAutoTextWrap to turn wrap on or off.
```

<a id="sym-1589605"></a>

## UTextBlock::GetTextTransformPolicy

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 189 · prototype

```
ETextTransformPolicy UTextBlock::GetTextTransformPolicy() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586025)

Комментарий исходника

```
@return the text transformation policy for this text block.
```

<a id="sym-1589606"></a>

## UTextBlock::SetTextTransformPolicy

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 197 · prototype

```
void UTextBlock::SetTextTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586026)

Комментарий исходника

```
Set the text transformation policy for this text block.

@param InTransformPolicy the new text transformation policy.
```

<a id="sym-1589607"></a>

## UTextBlock::GetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 200 · prototype

```
ETextOverflowPolicy UTextBlock::GetTextOverflowPolicy() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586027)

Комментарий исходника

```
@return the text overflow policy for this text block.
```

<a id="sym-1589608"></a>

## UTextBlock::SetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 208 · prototype

```
void UTextBlock::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586028)

Комментарий исходника

```
Set the text overflow policy for this text block.

@param InOverflowPolicy the new text overflow policy.
```

<a id="sym-1589609"></a>

## UTextBlock::SetFontMaterial

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 211 · prototype

```
void UTextBlock::SetFontMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586029)

<a id="sym-1589610"></a>

## UTextBlock::SetFontOutlineMaterial

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 214 · prototype

```
void UTextBlock::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586030)

<a id="sym-1589611"></a>

## UTextBlock::SetFontSize

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 222 · prototype

```
void UTextBlock::SetFontSize(float DisplayFontSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586031)

Комментарий исходника

```
Set the font size of this text block directly, respecting project-specified font resolution DPI

@param The display font size, at the intended DPI (generally 72)
```

<a id="sym-1589612"></a>

## UTextBlock::GetFontSize

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 230 · prototype

```
float UTextBlock::GetFontSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586032)

Комментарий исходника

```
Get the font size of this text block directly, respecting project-specified font resolution DPI

@return The display font size, at the intended DPI (generally 72)
```

<a id="sym-1589613"></a>

## UTextBlock::GetDynamicFontMaterial

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 234 · prototype

```
UMaterialInstanceDynamic * UTextBlock::GetDynamicFontMaterial()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586033)

<a id="sym-1589614"></a>

## UTextBlock::GetDynamicOutlineMaterial

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 238 · prototype

```
UMaterialInstanceDynamic * UTextBlock::GetDynamicOutlineMaterial()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586034)

<a id="sym-1589615"></a>

## UTextBlock::OnTextChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 241 · function

```
void UTextBlock::OnTextChanged()
```

AST · строки 241–243

```
242 Пустое тело функции.
```

<a id="sym-1589616"></a>

## UTextBlock::OnFontChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 245 · function

```
void UTextBlock::OnFontChanged()
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-1589617"></a>

## UTextBlock::SynchronizeProperties

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 251 · prototype

```
void UTextBlock::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586039)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589618"></a>

## UTextBlock::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 255 · prototype

```
void UTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586002)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589619"></a>

## UTextBlock::GetPaletteCategory

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 260 · prototype

```
const FText UTextBlock::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586045)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589620"></a>

## UTextBlock::OnCreationFromPalette

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 261 · prototype

```
void UTextBlock::OnCreationFromPalette()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586046)

<a id="sym-1589621"></a>

## UTextBlock::CanEditChange

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 262 · prototype

```
bool UTextBlock::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586047)

<a id="sym-1589622"></a>

## UTextBlock::GetLabelMetadata

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 265 · prototype

```
FString UTextBlock::GetLabelMetadata() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586043)

<a id="sym-1589623"></a>

## UTextBlock::HandleTextCommitted

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 267 · prototype

```
void UTextBlock::HandleTextCommitted(const FText & InText,ETextCommit::Type CommitteType)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586044)

<a id="sym-1589624"></a>

## UTextBlock::OnShapedTextOptionsChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 272 · prototype

```
void UTextBlock::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586014)

Комментарий исходника

```
~ Begin UTextLayoutWidget Interface
```

<a id="sym-1589625"></a>

## UTextBlock::OnJustificationChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 273 · prototype

```
void UTextBlock::OnJustificationChanged(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586015)

<a id="sym-1589626"></a>

## UTextBlock::OnWrappingPolicyChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 274 · prototype

```
void UTextBlock::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586016)

<a id="sym-1589627"></a>

## UTextBlock::OnAutoWrapTextChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 275 · prototype

```
void UTextBlock::OnAutoWrapTextChanged(bool InAutoWrapText)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586017)

<a id="sym-1589628"></a>

## UTextBlock::OnWrapTextAtChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 276 · prototype

```
void UTextBlock::OnWrapTextAtChanged(float InWrapTextAt)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586018)

<a id="sym-1589629"></a>

## UTextBlock::OnLineHeightPercentageChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 277 · prototype

```
void UTextBlock::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586019)

<a id="sym-1589630"></a>

## UTextBlock::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 278 · prototype

```
void UTextBlock::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586020)

<a id="sym-1589631"></a>

## UTextBlock::OnMarginChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 279 · prototype

```
void UTextBlock::OnMarginChanged(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586021)

<a id="sym-1589632"></a>

## UTextBlock::RebuildWidget

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 291 · prototype

```
TSharedRef<SWidget> UTextBlock::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586035)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589633"></a>

## UTextBlock::OnBindingChanged

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 292 · prototype

```
void UTextBlock::OnBindingChanged(const FName & Property)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586038)

<a id="sym-1589634"></a>

## UTextBlock::GetDisplayText

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 296 · prototype

```
TAttribute<FText> UTextBlock::GetDisplayText()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586042)

Комментарий исходника

```
Get the text that should be displayed in the internal Slate widget (allows flags to mutate the display text without modifying the persistent designer property data)
```

<a id="sym-1589635"></a>

## UTextBlock::GetTextWarningImageVisibility

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 298 · prototype

```
EVisibility UTextBlock::GetTextWarningImageVisibility() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586036)

<a id="sym-1589636"></a>

## UTextBlock::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 301 · prototype

```
TSharedPtr<SWidget> UTextBlock::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586037)

<a id="sym-1589637"></a>

## UTextBlock::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 308 · prototype

```
UTextBlock::PROPERTY_BINDING_IMPLEMENTATION(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589638"></a>

## UTextBlock::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 309 · prototype

```
UTextBlock::PROPERTY_BINDING_IMPLEMENTATION(FSlateColor,ColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589639"></a>

## UTextBlock::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/TextBlock.h, строка 310 · prototype

```
UTextBlock::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,ShadowColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589640"></a>

## FShapedTextOptions::FShapedTextOptions

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 24 · prototype

```
GENERATED_USTRUCT_BODY () FShapedTextOptions::FShapedTextOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1589641"></a>

## FShapedTextOptions::SynchronizeShapedTextProperties

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 28 · function

```
void FShapedTextOptions::SynchronizeShapedTextProperties(TWidgetType & InWidget) const
```

AST · строки 28–32

```
30 Вызывает InWidget.SetTextShapingMethod(bOverride_TextShapingMethod ? TOptional<ETextShapingMethod>(TextShapingMethod) : TOptional<ETextShapingMethod>())
31 Вызывает InWidget.SetTextFlowDirection(bOverride_TextFlowDirection ? TOptional<ETextFlowDirection>(TextFlowDirection) : TOptional<ETextFlowDirection>())
```

<a id="sym-1589642"></a>

## FShapedTextOptions::operator ==

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 34 · function

```
bool FShapedTextOptions::operator ==(const FShapedTextOptions & Other) const
```

AST · строки 34–40

```
36 Возвращает bOverride_TextShapingMethod == Other.bOverride_TextShapingMethod && bOverride_TextFlowDirection == Other.bOverride_TextFlowDirection && (!bOverride_TextShapingMethod || TextShapingMethod == Other.TextShapingMethod) && (!bOverride_TextFlowDirection || TextFlowDirection == Other.TextFlowDirection)
```

<a id="sym-1589643"></a>

## FShapedTextOptions::operator !=

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 42 · function

```
bool FShapedTextOptions::operator !=(const FShapedTextOptions & Other) const
```

AST · строки 42–45

```
44 Возвращает !operator==(Other)
```

<a id="sym-1589644"></a>

## UTextLayoutWidget::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 77 · prototype

```
UTextLayoutWidget::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE(FOnAllFontFacesFinishLoading_TextLayoutWidget,UTextLayoutWidget,OnAllFontFacesFinishLoading)
```

[Одноимённые определения макроса](macros.md#macro-292)

<a id="sym-1589645"></a>

## UTextLayoutWidget::GetAutoWrapText

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 79 · function

```
bool UTextLayoutWidget::GetAutoWrapText() const
```

AST · строки 79–79

```
79 Возвращает AutoWrapText
```

<a id="sym-1589646"></a>

## UTextLayoutWidget::GetWrapTextAt

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 80 · function

```
float UTextLayoutWidget::GetWrapTextAt() const
```

AST · строки 80–80

```
80 Возвращает WrapTextAt
```

<a id="sym-1589647"></a>

## UTextLayoutWidget::SetJustification

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 83 · prototype

```
void UTextLayoutWidget::SetJustification(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586050)

<a id="sym-1589648"></a>

## UTextLayoutWidget::SetShapedTextOptions

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 85 · prototype

```
void UTextLayoutWidget::SetShapedTextOptions(FShapedTextOptions InShapedTextOptions)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586051)

<a id="sym-1589649"></a>

## UTextLayoutWidget::SetWrappingPolicy

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 86 · prototype

```
void UTextLayoutWidget::SetWrappingPolicy(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586052)

<a id="sym-1589650"></a>

## UTextLayoutWidget::SetAutoWrapText

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 87 · prototype

```
void UTextLayoutWidget::SetAutoWrapText(bool InAutoWrapText)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586053)

<a id="sym-1589651"></a>

## UTextLayoutWidget::SetWrapTextAt

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 88 · prototype

```
void UTextLayoutWidget::SetWrapTextAt(float InWrapTextAt)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586054)

<a id="sym-1589652"></a>

## UTextLayoutWidget::SetLineHeightPercentage

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 89 · prototype

```
void UTextLayoutWidget::SetLineHeightPercentage(float InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586055)

<a id="sym-1589653"></a>

## UTextLayoutWidget::SetApplyLineHeightToBottomLine

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 90 · prototype

```
void UTextLayoutWidget::SetApplyLineHeightToBottomLine(bool InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586056)

<a id="sym-1589654"></a>

## UTextLayoutWidget::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 91 · prototype

```
void UTextLayoutWidget::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586057)

<a id="sym-1589655"></a>

## UTextLayoutWidget::SetMargin

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 92 · prototype

```
void UTextLayoutWidget::SetMargin(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586058)

<a id="sym-1589656"></a>

## UTextLayoutWidget::OnShapedTextOptionsChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 95 · function

```
void UTextLayoutWidget::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1589657"></a>

## UTextLayoutWidget::OnJustificationChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 96 · function

```
void UTextLayoutWidget::OnJustificationChanged(ETextJustify::Type InJustification)
```

Границы Ctags · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1589658"></a>

## UTextLayoutWidget::OnWrappingPolicyChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 97 · function

```
void UTextLayoutWidget::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

Границы Ctags · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1589659"></a>

## UTextLayoutWidget::OnAutoWrapTextChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 98 · function

```
void UTextLayoutWidget::OnAutoWrapTextChanged(bool InAutoWrapText)
```

Границы Ctags · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1589660"></a>

## UTextLayoutWidget::OnWrapTextAtChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 99 · function

```
void UTextLayoutWidget::OnWrapTextAtChanged(float InWrapTextAt)
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1589661"></a>

## UTextLayoutWidget::OnLineHeightPercentageChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 100 · function

```
void UTextLayoutWidget::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

Границы Ctags · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1589662"></a>

## UTextLayoutWidget::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 101 · function

```
void UTextLayoutWidget::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1589663"></a>

## UTextLayoutWidget::OnFontFacesLoadingPaintPolicyChange

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 102 · function

```
void UTextLayoutWidget::OnFontFacesLoadingPaintPolicyChange(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Границы Ctags · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1589664"></a>

## UTextLayoutWidget::OnMarginChanged

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 103 · function

```
void UTextLayoutWidget::OnMarginChanged(const FMargin & InMargin)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1589665"></a>

## UTextLayoutWidget::SynchronizeTextLayoutProperties

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 107 · function

```
void UTextLayoutWidget::SynchronizeTextLayoutProperties(TWidgetType & InWidget)
```

AST · строки 107–119

```
109 Вызывает ShapedTextOptions.SynchronizeShapedTextProperties(InWidget)
111 Вызывает InWidget.SetJustification(Justification)
112 Вызывает InWidget.SetAutoWrapText(!!AutoWrapText)
113 Вызывает InWidget.SetWrapTextAt(WrapTextAt != 0 ? WrapTextAt : TAttribute<float>())
114 Вызывает InWidget.SetWrappingPolicy(WrappingPolicy)
115 Вызывает InWidget.SetMargin(Margin)
116 Вызывает InWidget.SetLineHeightPercentage(LineHeightPercentage)
117 Вызывает InWidget.SetApplyLineHeightToBottomLine(ApplyLineHeightToBottomLine)
118 Вызывает InWidget.SetFontFacesLoadingPaintPolicy(FontFacesLoadingPaintPolicy)
```

<a id="sym-1589666"></a>

## UTextLayoutWidget::SlateHandleAllFontFacesFinishLoading

Source/Runtime/UMG/Public/Components/TextWidgetTypes.h, строка 121 · function

```
void UTextLayoutWidget::SlateHandleAllFontFacesFinishLoading()
```

Передаёт управление OnAllFontFacesFinishLoading.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnAllFontFacesFinishLoading.Broadcast()
```

<a id="sym-1589667"></a>

## UThrobber::SetNumberOfPieces

Source/Runtime/UMG/Public/Components/Throbber.h, строка 54 · prototype

```
void UThrobber::SetNumberOfPieces(int32 InNumberOfPieces)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586064)

Комментарий исходника

```
Sets how many pieces there are
```

<a id="sym-1589668"></a>

## UThrobber::GetNumberOfPieces

Source/Runtime/UMG/Public/Components/Throbber.h, строка 55 · prototype

```
int32 UThrobber::GetNumberOfPieces() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586065)

<a id="sym-1589669"></a>

## UThrobber::SetAnimateHorizontally

Source/Runtime/UMG/Public/Components/Throbber.h, строка 59 · prototype

```
void UThrobber::SetAnimateHorizontally(bool bInAnimateHorizontally)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586066)

Комментарий исходника

```
Sets whether the pieces animate horizontally.
```

<a id="sym-1589670"></a>

## UThrobber::IsAnimateHorizontally

Source/Runtime/UMG/Public/Components/Throbber.h, строка 60 · prototype

```
bool UThrobber::IsAnimateHorizontally() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586067)

<a id="sym-1589671"></a>

## UThrobber::SetAnimateVertically

Source/Runtime/UMG/Public/Components/Throbber.h, строка 64 · prototype

```
void UThrobber::SetAnimateVertically(bool bInAnimateVertically)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586068)

Комментарий исходника

```
Sets whether the pieces animate vertically.
```

<a id="sym-1589672"></a>

## UThrobber::IsAnimateVertically

Source/Runtime/UMG/Public/Components/Throbber.h, строка 65 · prototype

```
bool UThrobber::IsAnimateVertically() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586069)

<a id="sym-1589673"></a>

## UThrobber::SetAnimateOpacity

Source/Runtime/UMG/Public/Components/Throbber.h, строка 69 · prototype

```
void UThrobber::SetAnimateOpacity(bool bInAnimateOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586070)

Комментарий исходника

```
Sets whether the pieces animate their opacity.
```

<a id="sym-1589674"></a>

## UThrobber::IsAnimateOpacity

Source/Runtime/UMG/Public/Components/Throbber.h, строка 70 · prototype

```
bool UThrobber::IsAnimateOpacity() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586071)

<a id="sym-1589675"></a>

## UThrobber::SetImage

Source/Runtime/UMG/Public/Components/Throbber.h, строка 72 · prototype

```
void UThrobber::SetImage(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586072)

<a id="sym-1589676"></a>

## UThrobber::GetImage

Source/Runtime/UMG/Public/Components/Throbber.h, строка 73 · prototype

```
const FSlateBrush & UThrobber::GetImage() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586073)

<a id="sym-1589677"></a>

## UThrobber::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Throbber.h, строка 76 · prototype

```
void UThrobber::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586062)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589678"></a>

## UThrobber::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Throbber.h, строка 80 · prototype

```
void UThrobber::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586060)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1589679"></a>

## UThrobber::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Throbber.h, строка 84 · prototype

```
const FText UThrobber::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586074)

<a id="sym-1589680"></a>

## UThrobber::RebuildWidget

Source/Runtime/UMG/Public/Components/Throbber.h, строка 89 · prototype

```
TSharedRef<SWidget> UThrobber::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586061)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1589681"></a>

## UThrobber::GetAnimation

Source/Runtime/UMG/Public/Components/Throbber.h, строка 94 · prototype

```
SThrobber::EAnimation UThrobber::GetAnimation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586063)

Комментарий исходника

```
Gets the combined value of the animation properties as a single SThrobber::EAnimation value.
```

<a id="sym-1589682"></a>

## UTileView::UTileView

Source/Runtime/UMG/Public/Components/TileView.h, строка 20 · prototype

```
UTileView::UTileView(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586075)

<a id="sym-1589683"></a>

## UTileView::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/TileView.h, строка 22 · prototype

```
void UTileView::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586083)

<a id="sym-1589684"></a>

## UTileView::SetEntryHeight

Source/Runtime/UMG/Public/Components/TileView.h, строка 26 · prototype

```
void UTileView::SetEntryHeight(float NewHeight)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586080)

Комментарий исходника

```
Sets the height of every tile entry
```

<a id="sym-1589685"></a>

## UTileView::SetEntryWidth

Source/Runtime/UMG/Public/Components/TileView.h, строка 30 · prototype

```
void UTileView::SetEntryWidth(float NewWidth)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586081)

Комментарий исходника

```
Sets the width of every tile entry
```

<a id="sym-1589686"></a>

## UTileView::GetEntryHeight

Source/Runtime/UMG/Public/Components/TileView.h, строка 34 · function

```
float UTileView::GetEntryHeight() const
```

AST · строки 34–34

```
34 Возвращает EntryHeight
```

<a id="sym-1589687"></a>

## UTileView::GetEntryWidth

Source/Runtime/UMG/Public/Components/TileView.h, строка 38 · function

```
float UTileView::GetEntryWidth() const
```

AST · строки 38–38

```
38 Возвращает EntryWidth
```

<a id="sym-1589688"></a>

## UTileView::RebuildListWidget

Source/Runtime/UMG/Public/Components/TileView.h, строка 41 · prototype

```
TSharedRef<STableViewBase> UTileView::RebuildListWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586076)

<a id="sym-1589689"></a>

## UTileView::GetDesiredEntryPadding

Source/Runtime/UMG/Public/Components/TileView.h, строка 42 · prototype

```
FMargin UTileView::GetDesiredEntryPadding(UObject * Item) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586077)

<a id="sym-1589690"></a>

## UTileView::GetTotalEntryHeight

Source/Runtime/UMG/Public/Components/TileView.h, строка 44 · prototype

```
float UTileView::GetTotalEntryHeight() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586078)

<a id="sym-1589691"></a>

## UTileView::GetTotalEntryWidth

Source/Runtime/UMG/Public/Components/TileView.h, строка 45 · prototype

```
float UTileView::GetTotalEntryWidth() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586079)

<a id="sym-1589692"></a>

## UTileView::ConstructTileView

Source/Runtime/UMG/Public/Components/TileView.h, строка 49 · function

```
TSharedRef<TileViewT<UObject * >> UTileView::ConstructTileView()
```

AST · строки 49–82

```
51 Объявляет — FTileViewConstructArgs Args;
52 Записывает в Args.bAllowFocus значение bIsFocusable
53 Записывает в Args.SelectionMode значение SelectionMode
54 Записывает в Args.bClearSelectionOnClick значение bClearSelectionOnClick
55 Записывает в Args.ConsumeMouseWheel значение ConsumeMouseWheel
56 Записывает в Args.bReturnFocusToSelection значение bReturnFocusToSelection
57 Записывает в Args.bEnableProximateEntryNavigation значение bEnableProximateEntryNavigation
58 Записывает в Args.TileAlignment значение TileAlignment
59 Записывает в Args.bWrapDirectionalNavigation значение bWrapHorizontalNavigation
60 Записывает в Args.Orientation значение Orientation
61 Записывает в Args.ScrollBarStyle значение &ScrollBarStyle
62 Записывает в Args.ScrollbarDisabledVisibility значение UWidget::ConvertSerializedVisibilityToRuntime(ScrollbarDisabledVisibility)
64 Если (IsAligned() && !bEntrySizeIncludesEntrySpacing)
68   Записывает в Args.EntryWidth значение GetTotalEntryWidth()
69   Записывает в Args.EntryHeight значение GetTotalEntryHeight()
71 Иначе
75   Записывает в Args.EntryWidth значение EntryWidth
76   Записывает в Args.EntryHeight значение EntryHeight
79 Записывает в MyListView значение MyTileView = ITypedUMGListView<UObject*>::ConstructTileView<TileViewT>(this, ListItems, Args)
80 Вызывает MyTileView->SetOnEntryInitialized(SListView<UObject*>::FOnEntryInitialized::CreateUObject(this, &UTileView::HandleOnEntryInitializedInternal))
81 Возвращает StaticCastSharedRef<TileViewT<UObject*>>(MyTileView.ToSharedRef())
```

<a id="sym-1589693"></a>

## UTileView::IsAligned

Source/Runtime/UMG/Public/Components/TileView.h, строка 87 · prototype

```
bool UTileView::IsAligned() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586082)

Комментарий исходника

```
Returns whether the TileView is left, right or center aligned.
```

<a id="sym-1589694"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/TreeView.h, строка 9 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnGetItemChildrenDynamic,UObject *,Item,TArray<UObject * > &,Children)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetItemChildrenDynamic,UObject *,Item,TArray<UObject * > &,Children). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1589695"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/TreeView.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnItemExpansionChangedDynamic,UObject *,Item,bool,bIsExpanded)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemExpansionChangedDynamic,UObject *,Item,bool,bIsExpanded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1589696"></a>

## UTreeView::UTreeView

Source/Runtime/UMG/Public/Components/TreeView.h, строка 25 · prototype

```
UTreeView::UTreeView(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586084)

<a id="sym-1589697"></a>

## UTreeView::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/TreeView.h, строка 26 · prototype

```
void UTreeView::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586088)

<a id="sym-1589698"></a>

## UTreeView::SetItemExpansion

Source/Runtime/UMG/Public/Components/TreeView.h, строка 30 · prototype

```
void UTreeView::SetItemExpansion(UObject * Item,bool bExpandItem)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586089)

Комментарий исходника

```
Attempts to expand/collapse the given item (only relevant if the item has children)
```

<a id="sym-1589699"></a>

## UTreeView::ExpandAll

Source/Runtime/UMG/Public/Components/TreeView.h, строка 34 · prototype

```
void UTreeView::ExpandAll()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586090)

Комментарий исходника

```
Expands all items with children
```

<a id="sym-1589700"></a>

## UTreeView::CollapseAll

Source/Runtime/UMG/Public/Components/TreeView.h, строка 38 · prototype

```
void UTreeView::CollapseAll()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586091)

Комментарий исходника

```
Collapses all currently expanded items
```

<a id="sym-1589701"></a>

## UTreeView::SetOnGetItemChildren

Source/Runtime/UMG/Public/Components/TreeView.h, строка 41 · function

```
void UTreeView::SetOnGetItemChildren(ObjectT * InUserObject,typename TSlateDelegates<UObject * >::FOnGetChildren::TMethodPtr<ObjectT> InMethodPtr)
```

AST · строки 41–45

```
43 Операция — static_assert(TIsDerivedFrom<ObjectT, UObject>::IsDerived, "Only UObject ptrs can be passed directly when binding to SetOnGetItemChildren. Pass a shared ref for non-UObject binders.");
44 Записывает в OnGetItemChildren значение TSlateDelegates<UObject*>::FOnGetChildren::CreateUObject(InUserObject, InMethodPtr)
```

<a id="sym-1589702"></a>

## UTreeView::SetOnGetItemChildren

Source/Runtime/UMG/Public/Components/TreeView.h, строка 47 · function

```
void UTreeView::SetOnGetItemChildren(TSharedRef<ObjectT> InUserObject,typename TSlateDelegates<UObject * >::FOnGetChildren::TMethodPtr<ObjectT> InMethodPtr)
```

AST · строки 47–50

```
49 Записывает в OnGetItemChildren значение TSlateDelegates<UObject*>::FOnGetChildren::CreateSP(InUserObject, InMethodPtr)
```

<a id="sym-1589703"></a>

## UTreeView::RebuildListWidget

Source/Runtime/UMG/Public/Components/TreeView.h, строка 53 · prototype

```
TSharedRef<STableViewBase> UTreeView::RebuildListWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586085)

<a id="sym-1589704"></a>

## UTreeView::OnItemClickedInternal

Source/Runtime/UMG/Public/Components/TreeView.h, строка 54 · prototype

```
void UTreeView::OnItemClickedInternal(UObject * ListItem)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586092)

<a id="sym-1589705"></a>

## UTreeView::OnItemExpansionChangedInternal

Source/Runtime/UMG/Public/Components/TreeView.h, строка 56 · prototype

```
void UTreeView::OnItemExpansionChangedInternal(UObject * Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586086)

<a id="sym-1589706"></a>

## UTreeView::OnGetChildrenInternal

Source/Runtime/UMG/Public/Components/TreeView.h, строка 57 · prototype

```
void UTreeView::OnGetChildrenInternal(UObject * Item,TArray<UObject * > & OutChildren) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586087)

<a id="sym-1589707"></a>

## UTreeView::ConstructTreeView

Source/Runtime/UMG/Public/Components/TreeView.h, строка 61 · function

```
TSharedRef<TreeViewT<UObject * >> UTreeView::ConstructTreeView()
```

AST · строки 61–74

```
63 Объявляет — FTreeViewConstructArgs Args;
64 Записывает в Args.bClearSelectionOnClick значение bClearSelectionOnClick
65 Записывает в Args.SelectionMode значение SelectionMode
66 Записывает в Args.ConsumeMouseWheel значение ConsumeMouseWheel
67 Записывает в Args.bReturnFocusToSelection значение bReturnFocusToSelection
68 Записывает в Args.TreeViewStyle значение &WidgetStyle
69 Записывает в Args.ScrollBarStyle значение &ScrollBarStyle
71 Записывает в MyListView значение MyTreeView = ITypedUMGListView<UObject*>::ConstructTreeView<TreeViewT>(this, ListItems, Args)
72 Вызывает MyTreeView->SetOnEntryInitialized(SListView<UObject*>::FOnEntryInitialized::CreateUObject(this, &UTreeView::HandleOnEntryInitializedInternal))
73 Возвращает StaticCastSharedRef<TreeViewT<UObject*>>(MyTreeView.ToSharedRef())
```

<a id="sym-1589708"></a>

## UUniformGridPanel::GetSlotPadding

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 43 · prototype

```
FMargin UUniformGridPanel::GetSlotPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586100)

<a id="sym-1589709"></a>

## UUniformGridPanel::SetSlotPadding

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 47 · prototype

```
void UUniformGridPanel::SetSlotPadding(FMargin InSlotPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586101)

<a id="sym-1589710"></a>

## UUniformGridPanel::GetMinDesiredSlotWidth

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 50 · prototype

```
float UUniformGridPanel::GetMinDesiredSlotWidth() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586102)

<a id="sym-1589711"></a>

## UUniformGridPanel::SetMinDesiredSlotWidth

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 54 · prototype

```
void UUniformGridPanel::SetMinDesiredSlotWidth(float InMinDesiredSlotWidth)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586103)

<a id="sym-1589712"></a>

## UUniformGridPanel::GetMinDesiredSlotHeight

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 57 · prototype

```
float UUniformGridPanel::GetMinDesiredSlotHeight() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586104)

<a id="sym-1589713"></a>

## UUniformGridPanel::SetMinDesiredSlotHeight

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 61 · prototype

```
void UUniformGridPanel::SetMinDesiredSlotHeight(float InMinDesiredSlotHeight)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586105)

<a id="sym-1589714"></a>

## UUniformGridPanel::AddChildToUniformGrid

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 67 · prototype

```
UUniformGridSlot * UUniformGridPanel::AddChildToUniformGrid(UWidget * Content,int32 InRow=0,int32 InColumn=0)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586099)

<a id="sym-1589715"></a>

## UUniformGridPanel::SynchronizeProperties

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 72 · prototype

```
void UUniformGridPanel::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586106)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1589716"></a>

## UUniformGridPanel::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 73 · prototype

```
void UUniformGridPanel::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586094)

<a id="sym-1589717"></a>

## UUniformGridPanel::GetPaletteCategory

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 76 · prototype

```
const FText UUniformGridPanel::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586107)

<a id="sym-1589718"></a>

## UUniformGridPanel::GetSlotClass

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 83 · prototype

```
UClass * UUniformGridPanel::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586095)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589719"></a>

## UUniformGridPanel::OnSlotAdded

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 84 · prototype

```
void UUniformGridPanel::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586096)

<a id="sym-1589720"></a>

## UUniformGridPanel::OnSlotRemoved

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 85 · prototype

```
void UUniformGridPanel::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586097)

<a id="sym-1589721"></a>

## UUniformGridPanel::RebuildWidget

Source/Runtime/UMG/Public/Components/UniformGridPanel.h, строка 94 · prototype

```
TSharedRef<SWidget> UUniformGridPanel::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586098)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1589722"></a>

## UUniformGridSlot::GetRow

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 47 · prototype

```
int32 UUniformGridSlot::GetRow() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586111)

Комментарий исходника

```
Gets the row index of the slot
```

<a id="sym-1589723"></a>

## UUniformGridSlot::SetRow

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 51 · prototype

```
void UUniformGridSlot::SetRow(int32 InRow)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586112)

Комментарий исходника

```
Sets the row index of the slot, this determines what cell the slot is in the panel
```

<a id="sym-1589724"></a>

## UUniformGridSlot::GetColumn

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 54 · prototype

```
int32 UUniformGridSlot::GetColumn() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586113)

Комментарий исходника

```
Gets the column index of the slot.
```

<a id="sym-1589725"></a>

## UUniformGridSlot::SetColumn

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 58 · prototype

```
void UUniformGridSlot::SetColumn(int32 InColumn)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586114)

Комментарий исходника

```
Sets the column index of the slot, this determines what cell the slot is in the panel
```

<a id="sym-1589726"></a>

## UUniformGridSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 61 · prototype

```
EHorizontalAlignment UUniformGridSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586115)

<a id="sym-1589727"></a>

## UUniformGridSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 65 · prototype

```
void UUniformGridSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586116)

<a id="sym-1589728"></a>

## UUniformGridSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 68 · prototype

```
EVerticalAlignment UUniformGridSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586117)

<a id="sym-1589729"></a>

## UUniformGridSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 72 · prototype

```
void UUniformGridSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586118)

<a id="sym-1589730"></a>

## UUniformGridSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 77 · prototype

```
void UUniformGridSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586119)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1589731"></a>

## UUniformGridSlot::BuildSlot

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 81 · prototype

```
void UUniformGridSlot::BuildSlot(TSharedRef<SUniformGridPanel> GridPanel)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586110)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1589732"></a>

## UUniformGridSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 83 · prototype

```
void UUniformGridSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586109)

<a id="sym-1589733"></a>

## UUniformGridSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 86 · prototype

```
bool UUniformGridSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586120)

<a id="sym-1589734"></a>

## UUniformGridSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/UniformGridSlot.h, строка 87 · prototype

```
void UUniformGridSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586121)

<a id="sym-1589735"></a>

## UVerticalBox::AddChildToVerticalBox

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 30 · prototype

```
UVerticalBoxSlot * UVerticalBox::AddChildToVerticalBox(UWidget * Content)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586127)

<a id="sym-1589736"></a>

## UVerticalBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 34 · prototype

```
const FText UVerticalBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586129)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589737"></a>

## UVerticalBox::GetSlotClass

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 41 · prototype

```
UClass * UVerticalBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586124)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589738"></a>

## UVerticalBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 42 · prototype

```
void UVerticalBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586125)

<a id="sym-1589739"></a>

## UVerticalBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 43 · prototype

```
void UVerticalBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586126)

<a id="sym-1589740"></a>

## UVerticalBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 46 · prototype

```
void UVerticalBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586123)

<a id="sym-1589741"></a>

## UVerticalBox::RebuildWidget

Source/Runtime/UMG/Public/Components/VerticalBox.h, строка 54 · prototype

```
TSharedRef<SWidget> UVerticalBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586128)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589742"></a>

## UVerticalBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 50 · prototype

```
FMargin UVerticalBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586133)

<a id="sym-1589743"></a>

## UVerticalBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 53 · prototype

```
void UVerticalBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586134)

<a id="sym-1589744"></a>

## UVerticalBoxSlot::GetSize

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 55 · prototype

```
FSlateChildSize UVerticalBoxSlot::GetSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586135)

<a id="sym-1589745"></a>

## UVerticalBoxSlot::SetSize

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 58 · prototype

```
void UVerticalBoxSlot::SetSize(FSlateChildSize InSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586136)

<a id="sym-1589746"></a>

## UVerticalBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 60 · prototype

```
EHorizontalAlignment UVerticalBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586137)

<a id="sym-1589747"></a>

## UVerticalBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 63 · prototype

```
void UVerticalBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586138)

<a id="sym-1589748"></a>

## UVerticalBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 65 · prototype

```
EVerticalAlignment UVerticalBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586139)

<a id="sym-1589749"></a>

## UVerticalBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 68 · prototype

```
void UVerticalBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586140)

<a id="sym-1589750"></a>

## UVerticalBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 73 · prototype

```
void UVerticalBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586141)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1589751"></a>

## UVerticalBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 76 · prototype

```
void UVerticalBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586131)

<a id="sym-1589752"></a>

## UVerticalBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 79 · prototype

```
void UVerticalBoxSlot::BuildSlot(TSharedRef<SVerticalBox> InVerticalBox)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586132)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1589753"></a>

## UVerticalBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 82 · prototype

```
bool UVerticalBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586142)

<a id="sym-1589754"></a>

## UVerticalBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/VerticalBoxSlot.h, строка 83 · prototype

```
void UVerticalBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586143)

<a id="sym-1589755"></a>

## FUMGViewportCameraTransform::FUMGViewportCameraTransform

Source/Runtime/UMG/Public/Components/Viewport.h, строка 30 · prototype

```
FUMGViewportCameraTransform::FUMGViewportCameraTransform()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586144)

<a id="sym-1589756"></a>

## FUMGViewportCameraTransform::SetLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 33 · prototype

```
void FUMGViewportCameraTransform::SetLocation(const FVector & Position)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586145)

Комментарий исходника

```
Sets the transform's location
```

<a id="sym-1589757"></a>

## FUMGViewportCameraTransform::SetRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 36 · function

```
void FUMGViewportCameraTransform::SetRotation(const FRotator & Rotation)
```

Выполняет присваивание ViewRotation из Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в ViewRotation значение Rotation
```

<a id="sym-1589758"></a>

## FUMGViewportCameraTransform::SetLookAt

Source/Runtime/UMG/Public/Components/Viewport.h, строка 42 · function

```
void FUMGViewportCameraTransform::SetLookAt(const FVector & InLookAt)
```

Выполняет присваивание LookAt из InLookAt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в LookAt значение InLookAt
```

<a id="sym-1589759"></a>

## FUMGViewportCameraTransform::SetOrthoZoom

Source/Runtime/UMG/Public/Components/Viewport.h, строка 48 · function

```
void FUMGViewportCameraTransform::SetOrthoZoom(float InOrthoZoom)
```

Выполняет присваивание OrthoZoom из InOrthoZoom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в OrthoZoom значение InOrthoZoom
```

<a id="sym-1589760"></a>

## FUMGViewportCameraTransform::GetLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 55 · function

```
const FVector & FUMGViewportCameraTransform::GetLocation() const
```

Границы Ctags · строки 55–55

```
55 Возвращает ViewLocation
```

<a id="sym-1589761"></a>

## FUMGViewportCameraTransform::GetRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 58 · function

```
const FRotator & FUMGViewportCameraTransform::GetRotation() const
```

Границы Ctags · строки 58–58

```
58 Возвращает ViewRotation
```

<a id="sym-1589762"></a>

## FUMGViewportCameraTransform::GetLookAt

Source/Runtime/UMG/Public/Components/Viewport.h, строка 61 · function

```
const FVector & FUMGViewportCameraTransform::GetLookAt() const
```

Границы Ctags · строки 61–61

```
61 Возвращает LookAt
```

<a id="sym-1589763"></a>

## FUMGViewportCameraTransform::GetOrthoZoom

Source/Runtime/UMG/Public/Components/Viewport.h, строка 64 · function

```
float FUMGViewportCameraTransform::GetOrthoZoom() const
```

AST · строки 64–64

```
64 Возвращает OrthoZoom
```

<a id="sym-1589764"></a>

## FUMGViewportCameraTransform::TransitionToLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 72 · prototype

```
void FUMGViewportCameraTransform::TransitionToLocation(const FVector & InDesiredLocation,bool bInstant)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586146)

Комментарий исходника

```
Animates from the current location to the desired location

@param InDesiredLocation	The location to transition to
@param bInstant			If the desired location should be set instantly rather than transitioned to over time
```

<a id="sym-1589765"></a>

## FUMGViewportCameraTransform::UpdateTransition

Source/Runtime/UMG/Public/Components/Viewport.h, строка 79 · prototype

```
bool FUMGViewportCameraTransform::UpdateTransition()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586147)

Комментарий исходника

```
Updates any current location transitions

@return true if there is currently a transition
```

<a id="sym-1589766"></a>

## FUMGViewportCameraTransform::ComputeOrbitMatrix

Source/Runtime/UMG/Public/Components/Viewport.h, строка 84 · prototype

```
FMatrix FUMGViewportCameraTransform::ComputeOrbitMatrix() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586148)

Комментарий исходника

```
Computes a matrix to use for viewport location and rotation when orbiting
```

<a id="sym-1589767"></a>

## FUMGViewportClient::FUMGViewportClient

Source/Runtime/UMG/Public/Components/Viewport.h, строка 106 · prototype

```
FUMGViewportClient::FUMGViewportClient(FPreviewScene * InPreviewScene=nullptr)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586149)

<a id="sym-1589768"></a>

## FUMGViewportClient::~FUMGViewportClient

Source/Runtime/UMG/Public/Components/Viewport.h, строка 107 · prototype

```
FUMGViewportClient::~FUMGViewportClient()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586150)

<a id="sym-1589769"></a>

## FUMGViewportClient::GetWorld

Source/Runtime/UMG/Public/Components/Viewport.h, строка 112 · prototype

```
UWorld * FUMGViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586154)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1589770"></a>

## FUMGViewportClient::Draw

Source/Runtime/UMG/Public/Components/Viewport.h, строка 113 · prototype

```
void FUMGViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586152)

<a id="sym-1589771"></a>

## FUMGViewportClient::Tick

Source/Runtime/UMG/Public/Components/Viewport.h, строка 117 · prototype

```
void FUMGViewportClient::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586151)

<a id="sym-1589772"></a>

## FUMGViewportClient::CalcSceneView

Source/Runtime/UMG/Public/Components/Viewport.h, строка 119 · prototype

```
FSceneView * FUMGViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586160)

<a id="sym-1589773"></a>

## FUMGViewportClient::GetScene

Source/Runtime/UMG/Public/Components/Viewport.h, строка 125 · prototype

```
FSceneInterface * FUMGViewportClient::GetScene() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586153)

Комментарий исходника

```
@return The scene being rendered in this viewport
```

<a id="sym-1589774"></a>

## FUMGViewportClient::IsAspectRatioConstrained

Source/Runtime/UMG/Public/Components/Viewport.h, строка 128 · prototype

```
bool FUMGViewportClient::IsAspectRatioConstrained() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586155)

<a id="sym-1589775"></a>

## FUMGViewportClient::SetBackgroundColor

Source/Runtime/UMG/Public/Components/Viewport.h, строка 130 · prototype

```
void FUMGViewportClient::SetBackgroundColor(FLinearColor InBackgroundColor)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586156)

<a id="sym-1589776"></a>

## FUMGViewportClient::GetBackgroundColor

Source/Runtime/UMG/Public/Components/Viewport.h, строка 131 · prototype

```
FLinearColor FUMGViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586157)

<a id="sym-1589777"></a>

## FUMGViewportClient::SetViewLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 134 · function

```
void FUMGViewportClient::SetViewLocation(const FVector & NewLocation)
```

Передаёт управление ViewTransform.SetLocation с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает ViewTransform.SetLocation(NewLocation)
```

<a id="sym-1589778"></a>

## FUMGViewportClient::SetViewRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 140 · function

```
void FUMGViewportClient::SetViewRotation(const FRotator & NewRotation)
```

Передаёт управление ViewTransform.SetRotation с аргументами NewRotation. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает ViewTransform.SetRotation(NewRotation)
```

<a id="sym-1589779"></a>

## FUMGViewportClient::SetLookAtLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 151 · function

```
void FUMGViewportClient::SetLookAtLocation(const FVector & LookAt,bool bRecalculateView=false)
```

AST · строки 151–163

```
153 Вызывает ViewTransform.SetLookAt(LookAt)
155 Если ( bRecalculateView )
157   Объявляет — FMatrix OrbitMatrix = ViewTransform.ComputeOrbitMatrix();
158   Записывает в OrbitMatrix значение OrbitMatrix.InverseFast()
160   Вызывает ViewTransform.SetRotation(OrbitMatrix.Rotator())
161   Вызывает ViewTransform.SetLocation(OrbitMatrix.GetOrigin())
```

<a id="sym-1589780"></a>

## FUMGViewportClient::SetOrthoZoom

Source/Runtime/UMG/Public/Components/Viewport.h, строка 166 · function

```
void FUMGViewportClient::SetOrthoZoom(float InOrthoZoom)
```

AST · строки 166–171

```
169 Вызывает check(InOrthoZoom != 0)
170 Вызывает ViewTransform.SetOrthoZoom(InOrthoZoom)
```

<a id="sym-1589781"></a>

## FUMGViewportClient::GetViewLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 174 · function

```
const FVector & FUMGViewportClient::GetViewLocation() const
```

Возвращает результат ViewTransform.GetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–177

```
176 Возвращает ViewTransform.GetLocation()
```

<a id="sym-1589782"></a>

## FUMGViewportClient::GetViewRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 180 · function

```
const FRotator & FUMGViewportClient::GetViewRotation() const
```

Возвращает результат ViewTransform.GetRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–183

```
182 Возвращает ViewTransform.GetRotation()
```

<a id="sym-1589783"></a>

## FUMGViewportClient::GetLookAtLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 186 · function

```
const FVector & FUMGViewportClient::GetLookAtLocation() const
```

Возвращает результат ViewTransform.GetLookAt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–189

```
188 Возвращает ViewTransform.GetLookAt()
```

<a id="sym-1589784"></a>

## FUMGViewportClient::GetOrthoZoom

Source/Runtime/UMG/Public/Components/Viewport.h, строка 192 · function

```
float FUMGViewportClient::GetOrthoZoom() const
```

Возвращает результат ViewTransform.GetOrthoZoom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает ViewTransform.GetOrthoZoom()
```

<a id="sym-1589785"></a>

## FUMGViewportClient::GetOrthoUnitsPerPixel

Source/Runtime/UMG/Public/Components/Viewport.h, строка 198 · prototype

```
float FUMGViewportClient::GetOrthoUnitsPerPixel(const FViewport * Viewport) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586158)

Комментарий исходника

```
@return The number of units per pixel displayed in this viewport
```

<a id="sym-1589786"></a>

## FUMGViewportClient::SetEngineShowFlags

Source/Runtime/UMG/Public/Components/Viewport.h, строка 200 · function

```
void FUMGViewportClient::SetEngineShowFlags(FEngineShowFlags InEngineShowFlags)
```

Выполняет присваивание EngineShowFlags из InEngineShowFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в EngineShowFlags значение InEngineShowFlags
```

<a id="sym-1589787"></a>

## FUMGViewportClient::GetViewProjectionMatrix

Source/Runtime/UMG/Public/Components/Viewport.h, строка 205 · prototype

```
FMatrix FUMGViewportClient::GetViewProjectionMatrix() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586159)

<a id="sym-1589788"></a>

## UViewport::GetViewportWorld

Source/Runtime/UMG/Public/Components/Viewport.h, строка 250 · prototype

```
UWorld * UViewport::GetViewportWorld() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586171)

<a id="sym-1589789"></a>

## UViewport::GetViewLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 253 · prototype

```
FVector UViewport::GetViewLocation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586172)

<a id="sym-1589790"></a>

## UViewport::SetViewLocation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 256 · prototype

```
void UViewport::SetViewLocation(FVector Location)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586173)

<a id="sym-1589791"></a>

## UViewport::GetViewRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 259 · prototype

```
FRotator UViewport::GetViewRotation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586174)

<a id="sym-1589792"></a>

## UViewport::SetViewRotation

Source/Runtime/UMG/Public/Components/Viewport.h, строка 262 · prototype

```
void UViewport::SetViewRotation(FRotator Rotation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586175)

<a id="sym-1589793"></a>

## UViewport::Spawn

Source/Runtime/UMG/Public/Components/Viewport.h, строка 265 · prototype

```
AActor * UViewport::Spawn(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586176)

<a id="sym-1589794"></a>

## UViewport::SetBackgroundColor

Source/Runtime/UMG/Public/Components/Viewport.h, строка 267 · prototype

```
void UViewport::SetBackgroundColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586183)

<a id="sym-1589795"></a>

## UViewport::GetBackgroundColor

Source/Runtime/UMG/Public/Components/Viewport.h, строка 269 · prototype

```
const FLinearColor & UViewport::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586182)

<a id="sym-1589796"></a>

## UViewport::SetEnableAdvancedFeatures

Source/Runtime/UMG/Public/Components/Viewport.h, строка 272 · prototype

```
void UViewport::SetEnableAdvancedFeatures(bool InEnableAdvancedFeatures)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586179)

<a id="sym-1589797"></a>

## UViewport::SetLightIntensity

Source/Runtime/UMG/Public/Components/Viewport.h, строка 275 · prototype

```
void UViewport::SetLightIntensity(float LightIntensity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586180)

<a id="sym-1589798"></a>

## UViewport::SetSkyIntensity

Source/Runtime/UMG/Public/Components/Viewport.h, строка 278 · prototype

```
void UViewport::SetSkyIntensity(float LightIntensity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586181)

<a id="sym-1589799"></a>

## UViewport::SetShowFlag

Source/Runtime/UMG/Public/Components/Viewport.h, строка 281 · prototype

```
void UViewport::SetShowFlag(FString InShowFlagName,bool InValue)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586177)

<a id="sym-1589800"></a>

## UViewport::GetViewProjectionMatrix

Source/Runtime/UMG/Public/Components/Viewport.h, строка 284 · prototype

```
FMatrix UViewport::GetViewProjectionMatrix() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586178)

<a id="sym-1589801"></a>

## UViewport::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Viewport.h, строка 288 · prototype

```
void UViewport::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586168)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589802"></a>

## UViewport::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Viewport.h, строка 291 · prototype

```
void UViewport::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586166)

<a id="sym-1589803"></a>

## UViewport::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Viewport.h, строка 294 · prototype

```
const FText UViewport::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586184)

<a id="sym-1589804"></a>

## UViewport::OnSlotAdded

Source/Runtime/UMG/Public/Components/Viewport.h, строка 300 · prototype

```
void UViewport::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586169)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1589805"></a>

## UViewport::OnSlotRemoved

Source/Runtime/UMG/Public/Components/Viewport.h, строка 301 · prototype

```
void UViewport::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586170)

<a id="sym-1589806"></a>

## UViewport::RebuildWidget

Source/Runtime/UMG/Public/Components/Viewport.h, строка 309 · prototype

```
TSharedRef<SWidget> UViewport::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586167)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1589807"></a>

## UVisual::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Visual.h, строка 17 · prototype

```
void UVisual::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586186)

<a id="sym-1589808"></a>

## UVisual::BeginDestroy

Source/Runtime/UMG/Public/Components/Visual.h, строка 20 · prototype

```
void UVisual::BeginDestroy()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586187)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1589809"></a>

## UVisual::NeedsLoadForServer

Source/Runtime/UMG/Public/Components/Visual.h, строка 21 · prototype

```
bool UVisual::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586188)

<a id="sym-1589810"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/UMG/Public/Components/Widget.h, строка 184 · prototype

```
ENUM_CLASS_FLAGS(EWidgetDesignFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1589811"></a>

## FDesignerChangedEventArgs::FDesignerChangedEventArgs

Source/Runtime/UMG/Public/Components/Widget.h, строка 196 · function

```
FDesignerChangedEventArgs::FDesignerChangedEventArgs()
```

AST · строки 196–201

```
197 Инициализирует — : bScreenPreview(false) , Size(0, 0) , DpiScale(1.0f)
200 Пустое тело функции.
```

<a id="sym-1589812"></a>

## UWidget::UE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD_BEGIN

Source/Runtime/UMG/Public/Components/Widget.h, строка 227 · prototype

```
UWidget::UE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD_BEGIN(ToolTipText)
```

[Одноимённые определения макроса](macros.md#macro-1941)

<a id="sym-1589813"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 236 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(bool,FGetBool)
```

Явное объявление · строки 236–236

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589814"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 237 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(float,FGetFloat)
```

Явное объявление · строки 237–237

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetFloat). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589815"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 238 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(int32,FGetInt32)
```

Явное объявление · строки 238–238

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FGetInt32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589816"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 239 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(FText,FGetText)
```

Явное объявление · строки 239–239

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589817"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 240 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(FSlateColor,FGetSlateColor)
```

Явное объявление · строки 240–240

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateColor,FGetSlateColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589818"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 241 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(FLinearColor,FGetLinearColor)
```

Явное объявление · строки 241–241

```
Объявляет одноадресный делегат. Аргументы объявления — (FLinearColor,FGetLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589819"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 242 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(FSlateBrush,FGetSlateBrush)
```

Явное объявление · строки 242–242

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateBrush,FGetSlateBrush). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589820"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 243 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(ESlateVisibility,FGetSlateVisibility)
```

Явное объявление · строки 243–243

```
Объявляет одноадресный делегат. Аргументы объявления — (ESlateVisibility,FGetSlateVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589821"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 244 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(EMouseCursor::Type,FGetMouseCursor)
```

Явное объявление · строки 244–244

```
Объявляет одноадресный делегат. Аргументы объявления — (EMouseCursor::Type,FGetMouseCursor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589822"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 245 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(ECheckBoxState,FGetCheckBoxState)
```

Явное объявление · строки 245–245

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FGetCheckBoxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589823"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 246 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(UWidget *,FGetWidget)
```

Явное объявление · строки 246–246

```
Объявляет одноадресный делегат. Аргументы объявления — (UWidget *,FGetWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589824"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/Widget.h, строка 249 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(UWidget *,FGenerateWidgetForString,FString,Item)
```

Явное объявление · строки 249–249

```
Объявляет одноадресный делегат. Аргументы объявления — (UWidget *,FGenerateWidgetForString,FString,Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1589825"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/Widget.h, строка 250 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(UWidget *,FGenerateWidgetForObject,UObject *,Item)
```

Явное объявление · строки 250–250

```
Объявляет одноадресный делегат. Аргументы объявления — (UWidget *,FGenerateWidgetForObject,UObject *,Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1589826"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/Widget.h, строка 253 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal(FEventReply,FOnReply)
```

Явное объявление · строки 253–253

```
Объявляет одноадресный делегат. Аргументы объявления — (FEventReply,FOnReply). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1589827"></a>

## UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Source/Runtime/UMG/Public/Components/Widget.h, строка 254 · prototype

```
UWidget::DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(FEventReply,FOnPointerEvent,FGeometry,MyGeometry,const FPointerEvent &,MouseEvent)
```

Явное объявление · строки 254–254

```
Объявляет одноадресный делегат. Аргументы объявления — (FEventReply,FOnPointerEvent,FGeometry,MyGeometry,const FPointerEvent &,MouseEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1589828"></a>

## UWidget::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/Widget.h, строка 256 · prototype

```
UWidget::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWidgetStateBroadcast,UWidget *,const FWidgetStateBitfield &)
```

Явное объявление · строки 256–256

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWidgetStateBroadcast,UWidget *,const FWidgetStateBitfield &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1589829"></a>

## UWidget::IsLockedInDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 480 · function

```
bool UWidget::IsLockedInDesigner() const
```

AST · строки 480–483

```
482 Возвращает bLockedInDesigner
```

<a id="sym-1589830"></a>

## UWidget::SetLockedInDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 486 · function

```
void UWidget::SetLockedInDesigner(bool NewLockedInDesigner)
```

Выполняет присваивание bLockedInDesigner из NewLockedInDesigner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 486–489

```
488 Записывает в bLockedInDesigner значение NewLockedInDesigner
```

<a id="sym-1589831"></a>

## UWidget::GetRenderTransform

Source/Runtime/UMG/Public/Components/Widget.h, строка 500 · prototype

```
const FWidgetTransform & UWidget::GetRenderTransform() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586200)

<a id="sym-1589832"></a>

## UWidget::SetRenderTransform

Source/Runtime/UMG/Public/Components/Widget.h, строка 504 · prototype

```
void UWidget::SetRenderTransform(FWidgetTransform InTransform)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586201)

<a id="sym-1589833"></a>

## UWidget::SetRenderScale

Source/Runtime/UMG/Public/Components/Widget.h, строка 508 · prototype

```
void UWidget::SetRenderScale(FVector2D Scale)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586202)

<a id="sym-1589834"></a>

## UWidget::SetRenderShear

Source/Runtime/UMG/Public/Components/Widget.h, строка 512 · prototype

```
void UWidget::SetRenderShear(FVector2D Shear)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586203)

<a id="sym-1589835"></a>

## UWidget::SetRenderTransformAngle

Source/Runtime/UMG/Public/Components/Widget.h, строка 516 · prototype

```
void UWidget::SetRenderTransformAngle(float Angle)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586204)

<a id="sym-1589836"></a>

## UWidget::GetRenderTransformAngle

Source/Runtime/UMG/Public/Components/Widget.h, строка 520 · prototype

```
float UWidget::GetRenderTransformAngle() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586205)

<a id="sym-1589837"></a>

## UWidget::SetRenderTranslation

Source/Runtime/UMG/Public/Components/Widget.h, строка 524 · prototype

```
void UWidget::SetRenderTranslation(FVector2D Translation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586206)

<a id="sym-1589838"></a>

## UWidget::GetRenderTransformPivot

Source/Runtime/UMG/Public/Components/Widget.h, строка 527 · prototype

```
FVector2D UWidget::GetRenderTransformPivot() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586208)

<a id="sym-1589839"></a>

## UWidget::SetRenderTransformPivot

Source/Runtime/UMG/Public/Components/Widget.h, строка 531 · prototype

```
void UWidget::SetRenderTransformPivot(FVector2D Pivot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586209)

<a id="sym-1589840"></a>

## UWidget::GetFlowDirectionPreference

Source/Runtime/UMG/Public/Components/Widget.h, строка 534 · prototype

```
EFlowDirectionPreference UWidget::GetFlowDirectionPreference() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586210)

Комментарий исходника

```
Gets the flow direction preference of the widget
```

<a id="sym-1589841"></a>

## UWidget::SetFlowDirectionPreference

Source/Runtime/UMG/Public/Components/Widget.h, строка 537 · prototype

```
void UWidget::SetFlowDirectionPreference(EFlowDirectionPreference FlowDirection)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586211)

Комментарий исходника

```
Sets the flow direction preference of the widget
```

<a id="sym-1589842"></a>

## UWidget::GetIsEnabled

Source/Runtime/UMG/Public/Components/Widget.h, строка 541 · prototype

```
bool UWidget::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586212)

Комментарий исходника

```
Gets the current enabled status of the widget
```

<a id="sym-1589843"></a>

## UWidget::SetIsEnabled

Source/Runtime/UMG/Public/Components/Widget.h, строка 545 · prototype

```
void UWidget::SetIsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586213)

Комментарий исходника

```
Sets the current enabled status of the widget
```

<a id="sym-1589844"></a>

## UWidget::IsInViewport

Source/Runtime/UMG/Public/Components/Widget.h, строка 549 · prototype

```
bool UWidget::IsInViewport() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586214)

Комментарий исходника

```
@return true if the widget was added to the viewport using AddToViewport or AddToPlayerScreen.
```

<a id="sym-1589845"></a>

## UWidget::GetToolTipText

Source/Runtime/UMG/Public/Components/Widget.h, строка 552 · prototype

```
FText UWidget::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586230)

Комментарий исходника

```
@return the tooltip text for the widget.
```

<a id="sym-1589846"></a>

## UWidget::SetToolTipText

Source/Runtime/UMG/Public/Components/Widget.h, строка 556 · prototype

```
void UWidget::SetToolTipText(const FText & InToolTipText)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586231)

Комментарий исходника

```
Sets the tooltip text for the widget.
```

<a id="sym-1589847"></a>

## UWidget::GetToolTip

Source/Runtime/UMG/Public/Components/Widget.h, строка 559 · prototype

```
UWidget * UWidget::GetToolTip() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586232)

Комментарий исходника

```
@return the custom widget as the tooltip of the widget.
```

<a id="sym-1589848"></a>

## UWidget::SetToolTip

Source/Runtime/UMG/Public/Components/Widget.h, строка 563 · prototype

```
void UWidget::SetToolTip(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586233)

Комментарий исходника

```
Sets a custom widget as the tooltip of the widget.
```

<a id="sym-1589849"></a>

## UWidget::GetCursor

Source/Runtime/UMG/Public/Components/Widget.h, строка 566 · prototype

```
EMouseCursor::Type UWidget::GetCursor() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586215)

Комментарий исходника

```
Sets the cursor to show over the widget.
```

<a id="sym-1589850"></a>

## UWidget::SetCursor

Source/Runtime/UMG/Public/Components/Widget.h, строка 570 · prototype

```
void UWidget::SetCursor(EMouseCursor::Type InCursor)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586216)

Комментарий исходника

```
Sets the cursor to show over the widget.
```

<a id="sym-1589851"></a>

## UWidget::ResetCursor

Source/Runtime/UMG/Public/Components/Widget.h, строка 574 · prototype

```
void UWidget::ResetCursor()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586217)

Комментарий исходника

```
Resets the cursor to use on the widget, removing any customization for it.
```

<a id="sym-1589852"></a>

## UWidget::IsRendered

Source/Runtime/UMG/Public/Components/Widget.h, строка 578 · prototype

```
bool UWidget::IsRendered() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586218)

Комментарий исходника

```
Returns true if the widget is Visible, HitTestInvisible or SelfHitTestInvisible and the Render Opacity is greater than 0.
```

<a id="sym-1589853"></a>

## UWidget::IsVisible

Source/Runtime/UMG/Public/Components/Widget.h, строка 582 · prototype

```
bool UWidget::IsVisible() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586219)

Комментарий исходника

```
Returns true if the widget is Visible, HitTestInvisible or SelfHitTestInvisible.
```

<a id="sym-1589854"></a>

## UWidget::GetVisibility

Source/Runtime/UMG/Public/Components/Widget.h, строка 586 · prototype

```
ESlateVisibility UWidget::GetVisibility() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586220)

Комментарий исходника

```
Gets the current visibility of the widget.
```

<a id="sym-1589855"></a>

## UWidget::SetVisibility

Source/Runtime/UMG/Public/Components/Widget.h, строка 590 · prototype

```
void UWidget::SetVisibility(ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586221)

Комментарий исходника

```
Sets the visibility of the widget.
```

<a id="sym-1589856"></a>

## UWidget::SetVisibilityInternal

Source/Runtime/UMG/Public/Components/Widget.h, строка 593 · prototype

```
void UWidget::SetVisibilityInternal(ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586222)

<a id="sym-1589857"></a>

## UWidget::GetRenderOpacity

Source/Runtime/UMG/Public/Components/Widget.h, строка 598 · prototype

```
float UWidget::GetRenderOpacity() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586223)

Комментарий исходника

```
Gets the current visibility of the widget.
```

<a id="sym-1589858"></a>

## UWidget::SetRenderOpacity

Source/Runtime/UMG/Public/Components/Widget.h, строка 602 · prototype

```
void UWidget::SetRenderOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586224)

Комментарий исходника

```
Sets the visibility of the widget.
```

<a id="sym-1589859"></a>

## UWidget::GetClipping

Source/Runtime/UMG/Public/Components/Widget.h, строка 606 · prototype

```
EWidgetClipping UWidget::GetClipping() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586225)

Комментарий исходника

```
Gets the clipping state of this widget.
```

<a id="sym-1589860"></a>

## UWidget::SetClipping

Source/Runtime/UMG/Public/Components/Widget.h, строка 610 · prototype

```
void UWidget::SetClipping(EWidgetClipping InClipping)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586226)

Комментарий исходника

```
Sets the clipping state of this widget.
```

<a id="sym-1589861"></a>

## UWidget::GetPixelSnapping

Source/Runtime/UMG/Public/Components/Widget.h, строка 613 · prototype

```
EWidgetPixelSnapping UWidget::GetPixelSnapping() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586227)

Комментарий исходника

```
Gets the pixel snapping method of this widget.
```

<a id="sym-1589862"></a>

## UWidget::SetPixelSnapping

Source/Runtime/UMG/Public/Components/Widget.h, строка 616 · prototype

```
void UWidget::SetPixelSnapping(EWidgetPixelSnapping InPixelSnapping)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586228)

Комментарий исходника

```
Sets the pixel snapping method of this widget.
```

<a id="sym-1589863"></a>

## UWidget::ForceVolatile

Source/Runtime/UMG/Public/Components/Widget.h, строка 620 · prototype

```
void UWidget::ForceVolatile(bool bForce)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586229)

Комментарий исходника

```
Sets the forced volatility of the widget.
```

<a id="sym-1589864"></a>

## UWidget::IsHovered

Source/Runtime/UMG/Public/Components/Widget.h, строка 624 · prototype

```
bool UWidget::IsHovered() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586234)

Комментарий исходника

```
Returns true if the widget is currently being hovered by a pointer device
```

<a id="sym-1589865"></a>

## UWidget::HasKeyboardFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 632 · prototype

```
bool UWidget::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586235)

Комментарий исходника

```
Checks to see if this widget currently has the keyboard focus

@return  True if this widget has keyboard focus
```

<a id="sym-1589866"></a>

## UWidget::SupportsKeyboardFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 640 · prototype

```
bool UWidget::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586236)

Комментарий исходника

```
Checks to see if this widget supports keyboard focus

@return  True if this widget supports keyboard focus
```

<a id="sym-1589867"></a>

## UWidget::HasMouseCapture

Source/Runtime/UMG/Public/Components/Widget.h, строка 647 · prototype

```
bool UWidget::HasMouseCapture() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586237)

Комментарий исходника

```
Checks to see if this widget is the current mouse captor
@return  True if this widget has captured the mouse
```

<a id="sym-1589868"></a>

## UWidget::HasMouseCaptureByUser

Source/Runtime/UMG/Public/Components/Widget.h, строка 656 · prototype

```
bool UWidget::HasMouseCaptureByUser(int32 UserIndex,int32 PointerIndex=-1) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586238)

Комментарий исходника

```
Checks to see if this widget is the current mouse captor
@param User index to check for capture
@param Optional pointer index to check for capture
@return  True if this widget has captured the mouse with given user and pointer
```

<a id="sym-1589869"></a>

## UWidget::SetKeyboardFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 660 · prototype

```
void UWidget::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586239)

Комментарий исходника

```
Sets the focus to this widget.
```

<a id="sym-1589870"></a>

## UWidget::HasUserFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 664 · prototype

```
bool UWidget::HasUserFocus(APlayerController * PlayerController) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586240)

Комментарий исходника

```
Returns true if this widget is focused by a specific user.
```

<a id="sym-1589871"></a>

## UWidget::HasAnyUserFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 668 · prototype

```
bool UWidget::HasAnyUserFocus() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586241)

Комментарий исходника

```
Returns true if this widget is focused by any user.
```

<a id="sym-1589872"></a>

## UWidget::HasFocusedDescendants

Source/Runtime/UMG/Public/Components/Widget.h, строка 672 · prototype

```
bool UWidget::HasFocusedDescendants() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586242)

Комментарий исходника

```
Returns true if any descendant widget is focused by any user.
```

<a id="sym-1589873"></a>

## UWidget::HasUserFocusedDescendants

Source/Runtime/UMG/Public/Components/Widget.h, строка 676 · prototype

```
bool UWidget::HasUserFocusedDescendants(APlayerController * PlayerController) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586243)

Комментарий исходника

```
Returns true if any descendant widget is focused by a specific user.
```

<a id="sym-1589874"></a>

## UWidget::SetFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 680 · prototype

```
void UWidget::SetFocus()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586244)

Комментарий исходника

```
Sets the focus to this widget for the owning user
```

<a id="sym-1589875"></a>

## UWidget::SetUserFocus

Source/Runtime/UMG/Public/Components/Widget.h, строка 684 · prototype

```
void UWidget::SetUserFocus(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586245)

Комментарий исходника

```
Sets the focus to this widget for a specific user (if setting focus for the owning user, prefer SetFocus())
```

<a id="sym-1589876"></a>

## UWidget::ForceLayoutPrepass

Source/Runtime/UMG/Public/Components/Widget.h, строка 692 · prototype

```
void UWidget::ForceLayoutPrepass()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586246)

Комментарий исходника

```
Forces a pre-pass.  A pre-pass caches the desired size of the widget hierarchy owned by this widget.  
One pre-pass already happens for every widget before Tick occurs.  You only need to perform another 
pre-pass if you are adding child widgets this frame and want them to immediately be visible this frame.
```

<a id="sym-1589877"></a>

## UWidget::InvalidateLayoutAndVolatility

Source/Runtime/UMG/Public/Components/Widget.h, строка 699 · prototype

```
void UWidget::InvalidateLayoutAndVolatility()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586247)

Комментарий исходника

```
Invalidates the widget from the view of a layout caching widget that may own this widget.
will force the owning widget to redraw and cache children on the next paint pass.
```

<a id="sym-1589878"></a>

## UWidget::GetDesiredSize

Source/Runtime/UMG/Public/Components/Widget.h, строка 709 · prototype

```
FVector2D UWidget::GetDesiredSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586248)

Комментарий исходника

```
Gets the widgets desired size.
NOTE: The underlying Slate widget must exist and be valid, also at least one pre-pass must
      have occurred before this value will be of any use.

@return The widget's desired size
```

<a id="sym-1589879"></a>

## UWidget::SetAllNavigationRules

Source/Runtime/UMG/Public/Components/Widget.h, строка 717 · prototype

```
void UWidget::SetAllNavigationRules(EUINavigationRule Rule,FName WidgetToFocus)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586255)

Комментарий исходника

```
Sets the widget navigation rules for all directions. This can only be called on widgets that are in a widget tree.
@param Rule The rule to use when navigation is taking place
@param WidgetToFocus When using the Explicit rule, focus on this widget
```

<a id="sym-1589880"></a>

## UWidget::SetNavigationRule

Source/Runtime/UMG/Public/Components/Widget.h, строка 727 · prototype

```
void UWidget::SetNavigationRule(EUINavigation Direction,EUINavigationRule Rule,FName WidgetToFocus)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586250)

Комментарий исходника

```
Sets the widget navigation rules for a specific direction. This can only be called on widgets that are in a widget tree.
@param Direction
@param Rule The rule to use when navigation is taking place
@param WidgetToFocus When using the Explicit rule, focus on this widget
```

<a id="sym-1589881"></a>

## UWidget::SetNavigationRuleBase

Source/Runtime/UMG/Public/Components/Widget.h, строка 735 · prototype

```
void UWidget::SetNavigationRuleBase(EUINavigation Direction,EUINavigationRule Rule)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586251)

Комментарий исходника

```
Sets the widget navigation rules for a specific direction. This can only be called on widgets that are in a widget tree. This works only for non Explicit, non Custom and non CustomBoundary Rules.
@param Direction
@param Rule The rule to use when navigation is taking place
```

<a id="sym-1589882"></a>

## UWidget::SetNavigationRuleExplicit

Source/Runtime/UMG/Public/Components/Widget.h, строка 743 · prototype

```
void UWidget::SetNavigationRuleExplicit(EUINavigation Direction,UWidget * InWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586252)

Комментарий исходника

```
Sets the widget navigation rules for a specific direction. This can only be called on widgets that are in a widget tree. This works only for Explicit Rule.
@param Direction
@param InWidget Focus on this widget instance
```

<a id="sym-1589883"></a>

## UWidget::SetNavigationRuleCustom

Source/Runtime/UMG/Public/Components/Widget.h, строка 751 · prototype

```
void UWidget::SetNavigationRuleCustom(EUINavigation Direction,FCustomWidgetNavigationDelegate InCustomDelegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586253)

Комментарий исходника

```
Sets the widget navigation rules for a specific direction. This can only be called on widgets that are in a widget tree. This works only for Custom Rule.
@param Direction
@param InCustomDelegate Custom Delegate that will be called
```

<a id="sym-1589884"></a>

## UWidget::SetNavigationRuleCustomBoundary

Source/Runtime/UMG/Public/Components/Widget.h, строка 759 · prototype

```
void UWidget::SetNavigationRuleCustomBoundary(EUINavigation Direction,FCustomWidgetNavigationDelegate InCustomDelegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586254)

Комментарий исходника

```
Sets the widget navigation rules for a specific direction. This can only be called on widgets that are in a widget tree. This works only for CustomBoundary Rule.
@param Direction
@param InCustomDelegate Custom Delegate that will be called
```

<a id="sym-1589885"></a>

## UWidget::SetNavigationMethod

Source/Runtime/UMG/Public/Components/Widget.h, строка 765 · prototype

```
void UWidget::SetNavigationMethod(const TInstancedStruct<FNavigationMethod> & NavigationMethod)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586256)

Комментарий исходника

```
Sets the widget navigation method for this widget hierarchy. This can only be called on widgets that are in a widget tree. 
@param NavigationMethodStruct. Must be the StaticStruct of type FNavigationMethod
```

<a id="sym-1589886"></a>

## UWidget::GetParent

Source/Runtime/UMG/Public/Components/Widget.h, строка 769 · prototype

```
class:UPanelWidget * UWidget::GetParent() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586257)

Комментарий исходника

```
Gets the parent widget
```

<a id="sym-1589887"></a>

## UWidget::RemoveFromParent

Source/Runtime/UMG/Public/Components/Widget.h, строка 776 · prototype

```
void UWidget::RemoveFromParent()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586258)

Комментарий исходника

```
Removes the widget from its parent widget.  If this widget was added to the player's screen or the viewport
it will also be removed from those containers.
```

<a id="sym-1589888"></a>

## UWidget::GetCachedGeometry

Source/Runtime/UMG/Public/Components/Widget.h, строка 788 · prototype

```
const FGeometry & UWidget::GetCachedGeometry() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586259)

Комментарий исходника

```
Gets the last geometry used to Tick the widget.  This data may not exist yet if this call happens prior to 
the widget having been ticked/painted, or it may be out of date, or a frame behind.

We recommend not to use this data unless there's no other way to solve your problem.  Normally in Slate we
try and handle these issues by making a dependent widget part of the hierarchy, as to avoid frame behind
or what are referred to as hysteresis problems, both caused by depending on geometry from the previous frame
being used to advise how to layout a dependent object the current frame.
```

<a id="sym-1589889"></a>

## UWidget::GetTickSpaceGeometry

Source/Runtime/UMG/Public/Components/Widget.h, строка 791 · prototype

```
const FGeometry & UWidget::GetTickSpaceGeometry() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586260)

<a id="sym-1589890"></a>

## UWidget::GetPaintSpaceGeometry

Source/Runtime/UMG/Public/Components/Widget.h, строка 794 · prototype

```
const FGeometry & UWidget::GetPaintSpaceGeometry() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586261)

<a id="sym-1589891"></a>

## UWidget::AddFieldValueChangedDelegate

Source/Runtime/UMG/Public/Components/Widget.h, строка 798 · prototype

```
FDelegateHandle UWidget::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586322)

<a id="sym-1589892"></a>

## UWidget::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Public/Components/Widget.h, строка 799 · prototype

```
bool UWidget::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586324)

<a id="sym-1589893"></a>

## UWidget::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Public/Components/Widget.h, строка 800 · prototype

```
int32 UWidget::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586326)

<a id="sym-1589894"></a>

## UWidget::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Public/Components/Widget.h, строка 801 · prototype

```
int32 UWidget::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586327)

<a id="sym-1589895"></a>

## UWidget::BroadcastFieldValueChanged

Source/Runtime/UMG/Public/Components/Widget.h, строка 802 · prototype

```
void UWidget::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586328)

<a id="sym-1589896"></a>

## UWidget::K2_AddFieldValueChangedDelegate

Source/Runtime/UMG/Public/Components/Widget.h, строка 806 · prototype

```
void UWidget::K2_AddFieldValueChangedDelegate(FFieldNotificationId FieldId,FFieldValueChangedDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586323)

<a id="sym-1589897"></a>

## UWidget::K2_RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Public/Components/Widget.h, строка 809 · prototype

```
void UWidget::K2_RemoveFieldValueChangedDelegate(FFieldNotificationId FieldId,FFieldValueChangedDynamicDelegate Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586325)

<a id="sym-1589898"></a>

## UWidget::K2_BroadcastFieldValueChanged

Source/Runtime/UMG/Public/Components/Widget.h, строка 813 · prototype

```
void UWidget::K2_BroadcastFieldValueChanged(FFieldNotificationId FieldId)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586329)

<a id="sym-1589899"></a>

## UWidget::TakeWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 823 · prototype

```
TSharedRef<SWidget> UWidget::TakeWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586264)

Комментарий исходника

```
Gets the underlying slate widget or constructs it if it doesn't exist.  If you're looking to replace
what slate widget gets constructed look for RebuildWidget.  For extremely special cases where you actually
need to change the GC Root widget of the constructed User Widget - you need to use TakeDerivedWidget
you must also take care to not call TakeWidget before calling TakeDerivedWidget, as that would put the wrong
expected wrapper around the resulting widget being constructed.
```

<a id="sym-1589900"></a>

## UWidget::TakeDerivedWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 845 · function

```
TSharedRef<WidgetType> UWidget::TakeDerivedWidget(ConstructMethodType ConstructMethod)
```

AST · строки 845–849

```
847 Операция — static_assert(TIsDerivedFrom<WidgetType, SObjectWidget>::IsDerived, "TakeDerivedWidget can only be used to create SObjectWidget instances");
848 Возвращает StaticCastSharedRef<WidgetType>(TakeWidget_Private(ConstructMethod))
```

<a id="sym-1589901"></a>

## UWidget::TakeWidget_Private

Source/Runtime/UMG/Public/Components/Widget.h, строка 852 · prototype

```
TSharedRef<SWidget> UWidget::TakeWidget_Private(ConstructMethodType ConstructMethod)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586267)

<a id="sym-1589902"></a>

## UWidget::GetCachedWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 857 · prototype

```
TSharedPtr<SWidget> UWidget::GetCachedWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586268)

Комментарий исходника

```
Gets the last created widget from RebuildWidget does not recreate the gc container for the widget if one is needed.
```

<a id="sym-1589903"></a>

## UWidget::GetCachedWrappedWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 860 · prototype

```
TSharedPtr<SWidget> UWidget::GetCachedWrappedWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586269)

Комментарий исходника

```
Gets the last created widget from RebuildDesignWidget does not recreate the gc container for the widget if one is needed.
```

<a id="sym-1589904"></a>

## UWidget::IsConstructed

Source/Runtime/UMG/Public/Components/Widget.h, строка 864 · prototype

```
bool UWidget::IsConstructed() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586270)

Комментарий исходника

```
Gets the last created widget does not recreate the gc container for the widget if one is needed.
```

<a id="sym-1589905"></a>

## UWidget::GetGameInstance

Source/Runtime/UMG/Public/Components/Widget.h, строка 871 · prototype

```
UGameInstance * UWidget::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586273)

Комментарий исходника

```
Gets the game instance associated with this UI.
@return a pointer to the owning game instance
```

<a id="sym-1589906"></a>

## UWidget::GetGameInstance

Source/Runtime/UMG/Public/Components/Widget.h, строка 878 · function

```
TGameInstance * UWidget::GetGameInstance() const
```

AST · строки 878–881

```
880 Возвращает Cast<TGameInstance>(GetGameInstance())
```

<a id="sym-1589907"></a>

## UWidget::GetOwningPlayer

Source/Runtime/UMG/Public/Components/Widget.h, строка 888 · prototype

```
APlayerController * UWidget::GetOwningPlayer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586274)

Комментарий исходника

```
Gets the player controller associated with this UI.
@return The player controller that owns the UI.
```

<a id="sym-1589908"></a>

## UWidget::GetOwningPlayer

Source/Runtime/UMG/Public/Components/Widget.h, строка 895 · function

```
TPlayerController * UWidget::GetOwningPlayer() const
```

AST · строки 895–898

```
897 Возвращает Cast<TPlayerController>(GetOwningPlayer())
```

<a id="sym-1589909"></a>

## UWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Public/Components/Widget.h, строка 905 · prototype

```
ULocalPlayer * UWidget::GetOwningLocalPlayer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586275)

Комментарий исходника

```
Gets the local player associated with this UI.
@return The owning local player.
```

<a id="sym-1589910"></a>

## UWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Public/Components/Widget.h, строка 912 · function

```
T * UWidget::GetOwningLocalPlayer() const
```

AST · строки 912–915

```
914 Возвращает Cast<T>(GetOwningLocalPlayer())
```

<a id="sym-1589911"></a>

## UWidget::GetAccessibleText

Source/Runtime/UMG/Public/Components/Widget.h, строка 923 · prototype

```
FText UWidget::GetAccessibleText() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586300)

Комментарий исходника

```
Gets the accessible text from the underlying Slate accessible widget
@return The accessible text of the underlying Slate accessible widget. Returns an empty text if
accessibility is dsabled or the underlying accessible widget is invalid.
```

<a id="sym-1589912"></a>

## UWidget::GetAccessibleSummaryText

Source/Runtime/UMG/Public/Components/Widget.h, строка 931 · prototype

```
FText UWidget::GetAccessibleSummaryText() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586301)

Комментарий исходника

```
Gets the accessible summary text from the underlying Slate accessible widget.
@return The accessible summary text of the underlying Slate accessible widget. Returns an empty text if
accessibility is dsabled or the underlying accessible widget is invalid.
```

<a id="sym-1589913"></a>

## UWidget::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Widget.h, строка 938 · prototype

```
void UWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586297)

Комментарий исходника

```
Applies all properties to the native widget if possible.  This is called after a widget is constructed.
It can also be called by the editor to update modified state, so ensure all initialization to a widgets
properties are performed here, or the property and visual state may become unsynced.
```

<a id="sym-1589914"></a>

## UWidget::BuildNavigation

Source/Runtime/UMG/Public/Components/Widget.h, строка 945 · prototype

```
void UWidget::BuildNavigation()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586303)

Комментарий исходника

```
Called by the owning user widget after the slate widget has been created.  After the entire widget tree
has been initialized, any widget reference that was needed to support navigating to another widget will
now be initialized and ready for usage.
```

<a id="sym-1589915"></a>

## UWidget::IsDesignTime

Source/Runtime/UMG/Public/Components/Widget.h, строка 949 · function

```
bool UWidget::IsDesignTime() const
```

Возвращает результат HasAnyDesignerFlags с аргументами EWidgetDesignFlags::Designing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает HasAnyDesignerFlags(EWidgetDesignFlags::Designing)
```

<a id="sym-1589916"></a>

## UWidget::SetDesignerFlags

Source/Runtime/UMG/Public/Components/Widget.h, строка 955 · prototype

```
void UWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586276)

Комментарий исходника

```
Sets the designer flags on the widget.
```

<a id="sym-1589917"></a>

## UWidget::GetDesignerFlags

Source/Runtime/UMG/Public/Components/Widget.h, строка 958 · function

```
EWidgetDesignFlags UWidget::GetDesignerFlags() const
```

AST · строки 958–961

```
960 Возвращает static_cast<EWidgetDesignFlags>(DesignerFlags)
```

<a id="sym-1589918"></a>

## UWidget::HasAnyDesignerFlags

Source/Runtime/UMG/Public/Components/Widget.h, строка 964 · function

```
bool UWidget::HasAnyDesignerFlags(EWidgetDesignFlags FlagsToCheck) const
```

AST · строки 964–967

```
966 Возвращает EnumHasAnyFlags(GetDesignerFlags(), FlagsToCheck)
```

<a id="sym-1589919"></a>

## UWidget::IsPreviewTime

Source/Runtime/UMG/Public/Components/Widget.h, строка 969 · function

```
bool UWidget::IsPreviewTime() const
```

Возвращает результат HasAnyDesignerFlags с аргументами EWidgetDesignFlags::Previewing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает HasAnyDesignerFlags(EWidgetDesignFlags::Previewing)
```

<a id="sym-1589920"></a>

## UWidget::GetDisplayLabel

Source/Runtime/UMG/Public/Components/Widget.h, строка 975 · function

```
const FString & UWidget::GetDisplayLabel() const
```

Границы Ctags · строки 975–978

```
977 Возвращает DisplayLabel
```

<a id="sym-1589921"></a>

## UWidget::SetDisplayLabel

Source/Runtime/UMG/Public/Components/Widget.h, строка 981 · prototype

```
void UWidget::SetDisplayLabel(const FString & DisplayLabel)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586277)

Комментарий исходника

```
Sets the friendly name of the widget to display in the editor
```

<a id="sym-1589922"></a>

## UWidget::GetCategoryName

Source/Runtime/UMG/Public/Components/Widget.h, строка 984 · prototype

```
const FString & UWidget::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586278)

Комментарий исходника

```
Returns the category name of the widget
```

<a id="sym-1589923"></a>

## UWidget::SetCategoryName

Source/Runtime/UMG/Public/Components/Widget.h, строка 987 · prototype

```
void UWidget::SetCategoryName(const FString & InValue)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586279)

Комментарий исходника

```
Sets the category name of the widget
```

<a id="sym-1589924"></a>

## UWidget::ValidateCompiledDefaults

Source/Runtime/UMG/Public/Components/Widget.h, строка 994 · function

```
void UWidget::ValidateCompiledDefaults(class IWidgetCompilerLog & CompileLog) const
```

AST · строки 994–994

```
994 Пустое тело функции.
```

<a id="sym-1589925"></a>

## UWidget::Modify

Source/Runtime/UMG/Public/Components/Widget.h, строка 997 · prototype

```
bool UWidget::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586294)

Комментарий исходника

```
Mark this object as modified, also mark the slot as modified.
```

<a id="sym-1589926"></a>

## UWidget::IsDesignTime

Source/Runtime/UMG/Public/Components/Widget.h, строка 999 · function

```
bool UWidget::IsDesignTime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 999–999

```
999 Возвращает false
```

<a id="sym-1589927"></a>

## UWidget::IsPreviewTime

Source/Runtime/UMG/Public/Components/Widget.h, строка 1000 · function

```
bool UWidget::IsPreviewTime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1000–1000

```
1000 Возвращает false
```

<a id="sym-1589928"></a>

## UWidget::IsChildOf

Source/Runtime/UMG/Public/Components/Widget.h, строка 1007 · prototype

```
bool UWidget::IsChildOf(UWidget * PossibleParent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586295)

Комментарий исходника

```
Recurses up the list of parents and returns true if this widget is a descendant of the PossibleParent
@return true if this widget is a child of the PossibleParent
```

<a id="sym-1589929"></a>

## UWidget::AddBinding

Source/Runtime/UMG/Public/Components/Widget.h, строка 1010 · prototype

```
bool UWidget::AddBinding(FDelegateProperty * DelegateProperty,UObject * SourceObject,const FDynamicPropertyPath & BindingPath)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586314)

<a id="sym-1589930"></a>

## UWidget::RegisterPostStateListener

Source/Runtime/UMG/Public/Components/Widget.h, строка 1020 · prototype

```
FDelegateHandle UWidget::RegisterPostStateListener(const FOnWidgetStateBroadcast::FDelegate & ListenerDelegate,bool bBroadcastCurrentState=true)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586315)

Комментарий исходника

```
Add a post-state-changed listener to this widget, will fire after a state changed and all related side effects are resolved.

Note: Currently we only support post-state-changed broadcasts.

@param ListenerDelegate Delegate to fire when state changes
@param bBroadcastCurrentState true if we should trigger this delegate once on registration with the current widget state (Does not globally broadcast).
```

<a id="sym-1589931"></a>

## UWidget::UnregisterPostStateListener

Source/Runtime/UMG/Public/Components/Widget.h, строка 1027 · prototype

```
void UWidget::UnregisterPostStateListener(const FDelegateHandle & ListenerDelegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586316)

Комментарий исходника

```
Remove a post-state-changed  listener from this widget, resets state bitfield if no other state listeners exist

@param ListenerDelegate Delegate to remove
```

<a id="sym-1589932"></a>

## UWidget::FindBinderClassForDestination

Source/Runtime/UMG/Public/Components/Widget.h, строка 1029 · prototype

```
TSubclassOf<UPropertyBinding> UWidget::FindBinderClassForDestination(FProperty * Property)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586312)

<a id="sym-1589933"></a>

## UWidget::GetWorld

Source/Runtime/UMG/Public/Components/Widget.h, строка 1032 · prototype

```
UWorld * UWidget::GetWorld() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586304)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1589934"></a>

## UWidget::BeginDestroy

Source/Runtime/UMG/Public/Components/Widget.h, строка 1033 · prototype

```
void UWidget::BeginDestroy()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586305)

<a id="sym-1589935"></a>

## UWidget::FinishDestroy

Source/Runtime/UMG/Public/Components/Widget.h, строка 1034 · prototype

```
void UWidget::FinishDestroy()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586306)

<a id="sym-1589936"></a>

## UWidget::PreSave

Source/Runtime/UMG/Public/Components/Widget.h, строка 1035 · prototype

```
void UWidget::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586293)

<a id="sym-1589937"></a>

## UWidget::CanSafelyRouteEvent

Source/Runtime/UMG/Public/Components/Widget.h, строка 1038 · function

```
bool UWidget::CanSafelyRouteEvent()
```

AST · строки 1038–1041

```
1040 Возвращает !IsDesignTime() && CanSafelyRouteCall()
```

<a id="sym-1589938"></a>

## UWidget::CanSafelyRoutePaint

Source/Runtime/UMG/Public/Components/Widget.h, строка 1043 · function

```
bool UWidget::CanSafelyRoutePaint()
```

Возвращает результат CanSafelyRouteCall без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1046

```
1045 Возвращает CanSafelyRouteCall()
```

<a id="sym-1589939"></a>

## UWidget::CanSafelyRouteCall

Source/Runtime/UMG/Public/Components/Widget.h, строка 1049 · function

```
bool UWidget::CanSafelyRouteCall()
```

AST · строки 1049–1049

```
1049 Возвращает !(GIntraFrameDebuggingGameThread || IsUnreachable() || FUObjectThreadContext::Get().IsRoutingPostLoad)
```

<a id="sym-1589940"></a>

## UWidget::IsGeneratedName

Source/Runtime/UMG/Public/Components/Widget.h, строка 1056 · prototype

```
bool UWidget::IsGeneratedName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586280)

Комментарий исходника

```
Is the label generated or provided by the user?
```

<a id="sym-1589941"></a>

## UWidget::GetLabelMetadata

Source/Runtime/UMG/Public/Components/Widget.h, строка 1059 · prototype

```
FString UWidget::GetLabelMetadata() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586281)

Комментарий исходника

```
Get Label Metadata, which may be as simple as a bit of string data to help identify an anonymous text block.
```

<a id="sym-1589942"></a>

## UWidget::GetLabelText

Source/Runtime/UMG/Public/Components/Widget.h, строка 1062 · prototype

```
FText UWidget::GetLabelText() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586282)

Комментарий исходника

```
Gets the label to display to the user for this widget.
```

<a id="sym-1589943"></a>

## UWidget::GetLabelTextWithMetadata

Source/Runtime/UMG/Public/Components/Widget.h, строка 1065 · prototype

```
FText UWidget::GetLabelTextWithMetadata() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586283)

Комментарий исходника

```
Gets the label to display to the user for this widget, including any extra metadata like the text string for text.
```

<a id="sym-1589944"></a>

## UWidget::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Widget.h, строка 1068 · prototype

```
const FText UWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586285)

Комментарий исходника

```
Gets the palette category of the widget
```

<a id="sym-1589945"></a>

## UWidget::CreatedFromPalette

Source/Runtime/UMG/Public/Components/Widget.h, строка 1071 · prototype

```
void UWidget::CreatedFromPalette()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586286)

Комментарий исходника

```
Called by the palette after constructing a new widget.
```

<a id="sym-1589946"></a>

## UWidget::OnCreationFromPalette

Source/Runtime/UMG/Public/Components/Widget.h, строка 1077 · function

```
void UWidget::OnCreationFromPalette()
```

AST · строки 1077–1077

```
1077 Пустое тело функции.
```

<a id="sym-1589947"></a>

## UWidget::ConnectEditorData

Source/Runtime/UMG/Public/Components/Widget.h, строка 1080 · function

```
void UWidget::ConnectEditorData()
```

AST · строки 1080–1080

```
1080 Пустое тело функции.
```

<a id="sym-1589948"></a>

## UWidget::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/Widget.h, строка 1083 · prototype

```
void UWidget::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586290)

Комментарий исходника

```
UObject interface
```

<a id="sym-1589949"></a>

## UWidget::IsVisibleInDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1087 · prototype

```
bool UWidget::IsVisibleInDesigner() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586289)

Комментарий исходника

```
Is the widget visible in the designer?  If this widget is 'hidden in the designer' or a parent is, this widget will also return false here.
```

<a id="sym-1589950"></a>

## UWidget::SelectByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1090 · prototype

```
void UWidget::SelectByDesigner()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586291)

Комментарий исходника

```
Begin Designer contextual events
```

<a id="sym-1589951"></a>

## UWidget::DeselectByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1091 · prototype

```
void UWidget::DeselectByDesigner()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586292)

<a id="sym-1589952"></a>

## UWidget::OnDesignerChanged

Source/Runtime/UMG/Public/Components/Widget.h, строка 1093 · function

```
void UWidget::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

AST · строки 1093–1093

```
1093 Пустое тело функции.
```

<a id="sym-1589953"></a>

## UWidget::OnSelectedByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1095 · function

```
void UWidget::OnSelectedByDesigner()
```

AST · строки 1095–1095

```
1095 Пустое тело функции.
```

<a id="sym-1589954"></a>

## UWidget::OnDeselectedByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1096 · function

```
void UWidget::OnDeselectedByDesigner()
```

AST · строки 1096–1096

```
1096 Пустое тело функции.
```

<a id="sym-1589955"></a>

## UWidget::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1098 · function

```
void UWidget::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 1098–1098

```
1098 Пустое тело функции.
```

<a id="sym-1589956"></a>

## UWidget::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1099 · function

```
void UWidget::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 1099–1099

```
1099 Пустое тело функции.
```

<a id="sym-1589957"></a>

## UWidget::OnBeginEditByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1101 · function

```
void UWidget::OnBeginEditByDesigner()
```

AST · строки 1101–1101

```
1101 Пустое тело функции.
```

<a id="sym-1589958"></a>

## UWidget::OnEndEditByDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1102 · function

```
void UWidget::OnEndEditByDesigner()
```

AST · строки 1102–1102

```
1102 Пустое тело функции.
```

<a id="sym-1589959"></a>

## UWidget::ConvertSerializedVisibilityToRuntime

Source/Runtime/UMG/Public/Components/Widget.h, строка 1108 · prototype

```
EVisibility UWidget::ConvertSerializedVisibilityToRuntime(ESlateVisibility Input)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586307)

Комментарий исходника

```
Utility methods
@TODO UMG: Should move elsewhere
```

<a id="sym-1589960"></a>

## UWidget::ConvertRuntimeToSerializedVisibility

Source/Runtime/UMG/Public/Components/Widget.h, строка 1109 · prototype

```
ESlateVisibility UWidget::ConvertRuntimeToSerializedVisibility(const EVisibility & Input)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586308)

<a id="sym-1589961"></a>

## UWidget::ConvertSerializedSizeParamToRuntime

Source/Runtime/UMG/Public/Components/Widget.h, строка 1111 · prototype

```
FSizeParam UWidget::ConvertSerializedSizeParamToRuntime(const FSlateChildSize & Input)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586309)

<a id="sym-1589962"></a>

## UWidget::FindChildContainingDescendant

Source/Runtime/UMG/Public/Components/Widget.h, строка 1113 · prototype

```
UWidget * UWidget::FindChildContainingDescendant(UWidget * Root,UWidget * Descendant)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586310)

<a id="sym-1589963"></a>

## UWidget::GetDefaultFontName

Source/Runtime/UMG/Public/Components/Widget.h, строка 1115 · prototype

```
FString UWidget::GetDefaultFontName()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586311)

<a id="sym-1589964"></a>

## UWidget::GetVisibilityInDesigner

Source/Runtime/UMG/Public/Components/Widget.h, строка 1121 · prototype

```
EVisibility UWidget::GetVisibilityInDesigner() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586287)

Комментарий исходника

```
This is an implementation detail that allows us to show and hide the widget in the designer
regardless of the actual visibility state set by the user.
```

<a id="sym-1589965"></a>

## UWidget::IsEditorWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 1123 · prototype

```
bool UWidget::IsEditorWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586288)

<a id="sym-1589966"></a>

## UWidget::OnBindingChanged

Source/Runtime/UMG/Public/Components/Widget.h, строка 1126 · prototype

```
void UWidget::OnBindingChanged(const FName & Property)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586317)

<a id="sym-1589967"></a>

## UWidget::BroadcastBinaryPostStateChange

Source/Runtime/UMG/Public/Components/Widget.h, строка 1134 · prototype

```
void UWidget::BroadcastBinaryPostStateChange(const FWidgetStateBitfield & StateChange,bool bInValue)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586318)

Комментарий исходника

```
Broadcast a binary state post change

@param StateChange bitfield marking states that should be changed
@param bInValue true if marked states should be enabled, false otherwise
```

<a id="sym-1589968"></a>

## UWidget::BroadcastEnumPostStateChange

Source/Runtime/UMG/Public/Components/Widget.h, строка 1142 · prototype

```
void UWidget::BroadcastEnumPostStateChange(const FWidgetStateBitfield & StateChange)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586319)

Комментарий исходника

```
Broadcast an enum state post change

@param StateChange bitfield marking states that should be changed
```

<a id="sym-1589969"></a>

## UWidget::GetSourceAssetOrClass

Source/Runtime/UMG/Public/Components/Widget.h, строка 1145 · prototype

```
UObject * UWidget::GetSourceAssetOrClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586302)

<a id="sym-1589970"></a>

## UWidget::RebuildWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 1148 · prototype

```
TSharedRef<SWidget> UWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586296)

Комментарий исходника

```
Function implemented by all subclasses of UWidget is called when the underlying SWidget needs to be constructed.
```

<a id="sym-1589971"></a>

## UWidget::OnWidgetRebuilt

Source/Runtime/UMG/Public/Components/Widget.h, строка 1151 · prototype

```
void UWidget::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586263)

Комментарий исходника

```
Function called after the underlying SWidget is constructed.
```

<a id="sym-1589972"></a>

## UWidget::RebuildDesignWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 1154 · prototype

```
TSharedRef<SWidget> UWidget::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586271)

<a id="sym-1589973"></a>

## UWidget::CreateDesignerOutline

Source/Runtime/UMG/Public/Components/Widget.h, строка 1156 · prototype

```
TSharedRef<SWidget> UWidget::CreateDesignerOutline(TSharedRef<SWidget> Content) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586272)

<a id="sym-1589974"></a>

## UWidget::GetDisplayNameBase

Source/Runtime/UMG/Public/Components/Widget.h, строка 1159 · prototype

```
FText UWidget::GetDisplayNameBase() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586284)

Комментарий исходника

```
Gets the base name used to generate the display label/name of this widget.
```

<a id="sym-1589975"></a>

## UWidget::UpdateRenderTransform

Source/Runtime/UMG/Public/Components/Widget.h, строка 1162 · prototype

```
void UWidget::UpdateRenderTransform()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586207)

<a id="sym-1589976"></a>

## UWidget::SynchronizeAccessibleData

Source/Runtime/UMG/Public/Components/Widget.h, строка 1165 · prototype

```
void UWidget::SynchronizeAccessibleData()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586298)

Комментарий исходника

```
Copy all accessible properties to the AccessibleWidgetData object
```

<a id="sym-1589977"></a>

## UWidget::ConvertVisibility

Source/Runtime/UMG/Public/Components/Widget.h, строка 1170 · function

```
EVisibility UWidget::ConvertVisibility(TAttribute<ESlateVisibility> SerializedType) const
```

AST · строки 1170–1174

```
1172 Объявляет — ESlateVisibility SlateVisibility = SerializedType.Get();
1173 Возвращает ConvertSerializedVisibilityToRuntime(SlateVisibility)
```

<a id="sym-1589978"></a>

## UWidget::ConvertFloatToOptionalFloat

Source/Runtime/UMG/Public/Components/Widget.h, строка 1176 · function

```
TOptional<float> UWidget::ConvertFloatToOptionalFloat(TAttribute<float> InFloat) const
```

Возвращает результат InFloat.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1179

```
1178 Возвращает InFloat.Get()
```

<a id="sym-1589979"></a>

## UWidget::ConvertLinearColorToSlateColor

Source/Runtime/UMG/Public/Components/Widget.h, строка 1181 · function

```
FSlateColor UWidget::ConvertLinearColorToSlateColor(TAttribute<FLinearColor> InLinearColor) const
```

AST · строки 1181–1184

```
1183 Возвращает FSlateColor(InLinearColor.Get())
```

<a id="sym-1589980"></a>

## UWidget::SetNavigationRuleInternal

Source/Runtime/UMG/Public/Components/Widget.h, строка 1186 · prototype

```
void UWidget::SetNavigationRuleInternal(EUINavigation Direction,EUINavigationRule Rule,FName WidgetToFocus=NAME_None,UWidget * InWidget=nullptr,FCustomWidgetNavigationDelegate InCustomDelegate=FCustomWidgetNavigationDelegate ())
```

[Разбор связанной реализации](symbols-1587.md#sym-1586249)

<a id="sym-1589981"></a>

## UWidget::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/Widget.h, строка 1190 · prototype

```
TSharedPtr<SWidget> UWidget::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586299)

Комментарий исходника

```
Gets the widget that accessibility properties should synchronize to.
```

<a id="sym-1589982"></a>

## UWidget::VerifySynchronizeProperties

Source/Runtime/UMG/Public/Components/Widget.h, строка 1237 · prototype

```
void UWidget::VerifySynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586262)

<a id="sym-1589983"></a>

## UWidget::VerifySynchronizeProperties

Source/Runtime/UMG/Public/Components/Widget.h, строка 1243 · function

```
void UWidget::VerifySynchronizeProperties()
```

AST · строки 1243–1243

```
1243 Пустое тело функции.
```

<a id="sym-1589984"></a>

## UWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Widget.h, строка 1247 · prototype

```
UWidget::PROPERTY_BINDING_IMPLEMENTATION(FText,ToolTipText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589985"></a>

## UWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Widget.h, строка 1248 · prototype

```
UWidget::PROPERTY_BINDING_IMPLEMENTATION(bool,bIsEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589986"></a>

## UWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Widget.h, строка 1250 · prototype

```
UWidget::PROPERTY_BINDING_IMPLEMENTATION(FText,AccessibleText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589987"></a>

## UWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Widget.h, строка 1251 · prototype

```
UWidget::PROPERTY_BINDING_IMPLEMENTATION(FText,AccessibleSummaryText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1589988"></a>

## UWidgetComponent::Serialize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 101 · prototype

```
void UWidgetComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586355)

Комментарий исходника

```
UObject interface
```

<a id="sym-1589989"></a>

## UWidgetComponent::CanBeInCluster

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 102 · prototype

```
bool UWidgetComponent::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586356)

<a id="sym-1589990"></a>

## UWidgetComponent::PostLoad

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 103 · prototype

```
void UWidgetComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586357)

<a id="sym-1589991"></a>

## UWidgetComponent::BeginPlay

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 107 · prototype

```
void UWidgetComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586359)

Комментарий исходника

```
UActorComponent Interface
```

<a id="sym-1589992"></a>

## UWidgetComponent::EndPlay

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 108 · prototype

```
void UWidgetComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586360)

<a id="sym-1589993"></a>

## UWidgetComponent::CreateSceneProxy

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 111 · prototype

```
FPrimitiveSceneProxy * UWidgetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586365)

Комментарий исходника

```
UPrimitiveComponent Interface
```

<a id="sym-1589994"></a>

## UWidgetComponent::CalcBounds

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 112 · prototype

```
FBoxSphereBounds UWidgetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586372)

<a id="sym-1589995"></a>

## UWidgetComponent::GetBodySetup

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 113 · prototype

```
UBodySetup * UWidgetComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586373)

<a id="sym-1589996"></a>

## UWidgetComponent::GetCollisionShape

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 114 · prototype

```
FCollisionShape UWidgetComponent::GetCollisionShape(float Inflation) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586374)

<a id="sym-1589997"></a>

## UWidgetComponent::OnRegister

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 115 · prototype

```
void UWidgetComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586375)

<a id="sym-1589998"></a>

## UWidgetComponent::OnUnregister

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 116 · prototype

```
void UWidgetComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586385)

<a id="sym-1589999"></a>

## UWidgetComponent::DestroyComponent

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 117 · prototype

```
void UWidgetComponent::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586386)

<a id="sym-1590000"></a>

## UWidgetComponent::GetMaterial

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 118 · prototype

```
UMaterialInterface * UWidgetComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586437)

