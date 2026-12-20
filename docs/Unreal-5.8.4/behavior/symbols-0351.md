# Записи 350001–351000

[По модулям](README.md) · [Предыдущий том](symbols-0350.md) · [Следующий том](symbols-0352.md)

<a id="sym-350001"></a>

## UUIFrameworkSafeZoneBox::LocalAddChild

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFSafeZoneBox.h, строка 36 · prototype

```
UE_API void UUIFrameworkSafeZoneBox::LocalAddChild(FUIFrameworkWidgetId ChildId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349582)

<a id="sym-350002"></a>

## FUIFrameworkStackBoxSlotList::FUIFrameworkStackBoxSlotList

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 59 · prototype

```
FUIFrameworkStackBoxSlotList::FUIFrameworkStackBoxSlotList()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350003"></a>

## FUIFrameworkStackBoxSlotList::FUIFrameworkStackBoxSlotList

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 60 · function

```
FUIFrameworkStackBoxSlotList::FUIFrameworkStackBoxSlotList(UUIFrameworkStackBox * InOwner)
```

AST · строки 60–62

```
61 Инициализирует — : Owner(InOwner)
62 Пустое тело функции.
```

<a id="sym-350004"></a>

## FUIFrameworkStackBoxSlotList::PostReplicatedChange

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 66 · prototype

```
UE_API void FUIFrameworkStackBoxSlotList::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0350.md#sym-349583)

Комментарий исходника

```
~ Begin of FFastArraySerializer
```

<a id="sym-350005"></a>

## FUIFrameworkStackBoxSlotList::NetDeltaSerialize

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 69 · prototype

```
UE_API bool FUIFrameworkStackBoxSlotList::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0350.md#sym-349584)

<a id="sym-350006"></a>

## FUIFrameworkStackBoxSlotList::AddEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 71 · prototype

```
UE_API void FUIFrameworkStackBoxSlotList::AddEntry(FUIFrameworkStackBoxSlot Entry)
```

[Разбор связанной реализации](symbols-0350.md#sym-349585)

<a id="sym-350007"></a>

## FUIFrameworkStackBoxSlotList::RemoveEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 72 · prototype

```
UE_API bool FUIFrameworkStackBoxSlotList::RemoveEntry(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349586)

<a id="sym-350008"></a>

## FUIFrameworkStackBoxSlotList::FindEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 73 · prototype

```
UE_API FUIFrameworkStackBoxSlot * FUIFrameworkStackBoxSlotList::FindEntry(FUIFrameworkWidgetId WidgetId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349588)

<a id="sym-350009"></a>

## FUIFrameworkStackBoxSlotList::ForEachChildren

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 74 · prototype

```
UE_API void FUIFrameworkStackBoxSlotList::ForEachChildren(const TFunctionRef<void (UUIFrameworkWidget *)> & Func)
```

[Разбор связанной реализации](symbols-0350.md#sym-349590)

<a id="sym-350010"></a>

## UUIFrameworkStackBox::UUIFrameworkStackBox

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 103 · prototype

```
UE_API UUIFrameworkStackBox::UUIFrameworkStackBox()
```

[Разбор связанной реализации](symbols-0350.md#sym-349591)

<a id="sym-350011"></a>

## UUIFrameworkStackBox::AddWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 112 · prototype

```
UE_API void UUIFrameworkStackBox::AddWidget(FUIFrameworkStackBoxSlot Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349593)

<a id="sym-350012"></a>

## UUIFrameworkStackBox::RemoveWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 115 · prototype

```
UE_API void UUIFrameworkStackBox::RemoveWidget(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349594)

<a id="sym-350013"></a>

## UUIFrameworkStackBox::GetOrientation

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 118 · prototype

```
UE_API EOrientation UUIFrameworkStackBox::GetOrientation() const
```

[Разбор связанной реализации](symbols-0350.md#sym-349595)

Комментарий исходника

```
Get the orientation of the stack box.
```

<a id="sym-350014"></a>

## UUIFrameworkStackBox::SetOrientation

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 120 · prototype

```
UE_API void UUIFrameworkStackBox::SetOrientation(EOrientation Value)
```

[Разбор связанной реализации](symbols-0350.md#sym-349596)

Комментарий исходника

```
Set the orientation of the stack box. The existing elements will be rearranged.
```

<a id="sym-350015"></a>

## UUIFrameworkStackBox::AuthorityForEachChildren

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 122 · prototype

```
UE_API void UUIFrameworkStackBox::AuthorityForEachChildren(const TFunctionRef<void (UUIFrameworkWidget *)> & Func)
```

[Разбор связанной реализации](symbols-0350.md#sym-349597)

<a id="sym-350016"></a>

## UUIFrameworkStackBox::AuthorityRemoveChild

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 123 · prototype

```
UE_API void UUIFrameworkStackBox::AuthorityRemoveChild(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349598)

<a id="sym-350017"></a>

## UUIFrameworkStackBox::LocalAddChild

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 124 · prototype

```
UE_API void UUIFrameworkStackBox::LocalAddChild(FUIFrameworkWidgetId ChildId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349600)

<a id="sym-350018"></a>

## UUIFrameworkStackBox::LocalOnUMGWidgetCreated

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 125 · prototype

```
UE_API void UUIFrameworkStackBox::LocalOnUMGWidgetCreated()
```

[Разбор связанной реализации](symbols-0350.md#sym-349599)

<a id="sym-350019"></a>

## UUIFrameworkStackBox::AddEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 128 · prototype

```
UE_API void UUIFrameworkStackBox::AddEntry(FUIFrameworkStackBoxSlot Entry)
```

[Разбор связанной реализации](symbols-0350.md#sym-349602)

<a id="sym-350020"></a>

## UUIFrameworkStackBox::RemoveEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 129 · prototype

```
UE_API bool UUIFrameworkStackBox::RemoveEntry(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349603)

<a id="sym-350021"></a>

## UUIFrameworkStackBox::FindEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 130 · prototype

```
UE_API FUIFrameworkStackBoxSlot * UUIFrameworkStackBox::FindEntry(FUIFrameworkWidgetId WidgetId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349604)

<a id="sym-350022"></a>

## UUIFrameworkStackBox::OnRep_Orientation

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFStackBox.h, строка 133 · prototype

```
UE_API void UUIFrameworkStackBox::OnRep_Orientation()
```

[Разбор связанной реализации](symbols-0350.md#sym-349601)

<a id="sym-350023"></a>

## UUIFrameworkTextBase::UUIFrameworkTextBase

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 27 · prototype

```
UE_API UUIFrameworkTextBase::UUIFrameworkTextBase()
```

[Разбор связанной реализации](symbols-0350.md#sym-349605)

<a id="sym-350024"></a>

## UUIFrameworkTextBase::SetMessage

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 29 · prototype

```
UE_API void UUIFrameworkTextBase::SetMessage(FLocalizableMessage && InMessage)
```

[Разбор связанной реализации](symbols-0350.md#sym-349608)

<a id="sym-350025"></a>

## UUIFrameworkTextBase::GetText

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 32 · function

```
FText UUIFrameworkTextBase::GetText() const
```

AST · строки 32–35

```
34 Возвращает Text
```

<a id="sym-350026"></a>

## UUIFrameworkTextBase::SetTextColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 38 · prototype

```
UE_API void UUIFrameworkTextBase::SetTextColor(FLinearColor TextColor)
```

[Разбор связанной реализации](symbols-0350.md#sym-349609)

<a id="sym-350027"></a>

## UUIFrameworkTextBase::GetTextColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 41 · function

```
FLinearColor UUIFrameworkTextBase::GetTextColor() const
```

AST · строки 41–44

```
43 Возвращает TextColor
```

<a id="sym-350028"></a>

## UUIFrameworkTextBase::SetTextSize

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 47 · prototype

```
UE_API void UUIFrameworkTextBase::SetTextSize(float TextSize)
```

[Разбор связанной реализации](symbols-0350.md#sym-349610)

<a id="sym-350029"></a>

## UUIFrameworkTextBase::GetTextSize

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 50 · function

```
float UUIFrameworkTextBase::GetTextSize() const
```

AST · строки 50–53

```
52 Возвращает TextSize
```

<a id="sym-350030"></a>

## UUIFrameworkTextBase::SetAutoWrap

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 56 · prototype

```
UE_API void UUIFrameworkTextBase::SetAutoWrap(bool InAutoWrap)
```

[Разбор связанной реализации](symbols-0350.md#sym-349611)

<a id="sym-350031"></a>

## UUIFrameworkTextBase::GetAutoWrap

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 59 · function

```
bool UUIFrameworkTextBase::GetAutoWrap() const
```

AST · строки 59–62

```
61 Возвращает AutoWrap
```

<a id="sym-350032"></a>

## UUIFrameworkTextBase::SetWrapWidth

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 65 · prototype

```
UE_API void UUIFrameworkTextBase::SetWrapWidth(float InWrapWidth)
```

[Разбор связанной реализации](symbols-0350.md#sym-349612)

<a id="sym-350033"></a>

## UUIFrameworkTextBase::GetWrapWidth

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 68 · function

```
float UUIFrameworkTextBase::GetWrapWidth() const
```

AST · строки 68–71

```
70 Возвращает WrapWidth
```

<a id="sym-350034"></a>

## UUIFrameworkTextBase::SetWrappingPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 74 · prototype

```
UE_API void UUIFrameworkTextBase::SetWrappingPolicy(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-0350.md#sym-349613)

<a id="sym-350035"></a>

## UUIFrameworkTextBase::GetWrappingPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 77 · function

```
ETextWrappingPolicy UUIFrameworkTextBase::GetWrappingPolicy() const
```

AST · строки 77–80

```
79 Возвращает WrappingPolicy
```

<a id="sym-350036"></a>

## UUIFrameworkTextBase::SetJustification

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 83 · prototype

```
UE_API void UUIFrameworkTextBase::SetJustification(ETextJustify::Type Justification)
```

[Разбор связанной реализации](symbols-0350.md#sym-349614)

<a id="sym-350037"></a>

## UUIFrameworkTextBase::GetJustification

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 86 · function

```
ETextJustify::Type UUIFrameworkTextBase::GetJustification() const
```

AST · строки 86–89

```
88 Возвращает Justification
```

<a id="sym-350038"></a>

## UUIFrameworkTextBase::SetOverflowPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 92 · prototype

```
UE_API void UUIFrameworkTextBase::SetOverflowPolicy(ETextOverflowPolicy OverflowPolicy)
```

[Разбор связанной реализации](symbols-0350.md#sym-349615)

<a id="sym-350039"></a>

## UUIFrameworkTextBase::GetOverflowPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 95 · function

```
ETextOverflowPolicy UUIFrameworkTextBase::GetOverflowPolicy() const
```

AST · строки 95–98

```
97 Возвращает OverflowPolicy
```

<a id="sym-350040"></a>

## UUIFrameworkTextBase::LocalOnUMGWidgetCreated

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 100 · prototype

```
UE_API void UUIFrameworkTextBase::LocalOnUMGWidgetCreated()
```

[Разбор связанной реализации](symbols-0350.md#sym-349616)

<a id="sym-350041"></a>

## UUIFrameworkTextBase::OnRep_Message

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 104 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_Message()
```

[Разбор связанной реализации](symbols-0350.md#sym-349617)

<a id="sym-350042"></a>

## UUIFrameworkTextBase::OnRep_TextColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 107 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_TextColor()
```

[Разбор связанной реализации](symbols-0350.md#sym-349618)

<a id="sym-350043"></a>

## UUIFrameworkTextBase::OnRep_TextSize

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 110 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_TextSize()
```

[Разбор связанной реализации](symbols-0350.md#sym-349619)

<a id="sym-350044"></a>

## UUIFrameworkTextBase::OnRep_AutoWrap

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 113 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_AutoWrap()
```

[Разбор связанной реализации](symbols-0350.md#sym-349620)

<a id="sym-350045"></a>

## UUIFrameworkTextBase::OnRep_WrapWidth

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 116 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_WrapWidth()
```

[Разбор связанной реализации](symbols-0350.md#sym-349621)

<a id="sym-350046"></a>

## UUIFrameworkTextBase::OnRep_WrappingPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 119 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_WrappingPolicy()
```

[Разбор связанной реализации](symbols-0350.md#sym-349622)

<a id="sym-350047"></a>

## UUIFrameworkTextBase::OnRep_Justification

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 122 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_Justification()
```

[Разбор связанной реализации](symbols-0350.md#sym-349623)

<a id="sym-350048"></a>

## UUIFrameworkTextBase::OnRep_OverflowPolicy

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 125 · prototype

```
UE_API void UUIFrameworkTextBase::OnRep_OverflowPolicy()
```

[Разбор связанной реализации](symbols-0350.md#sym-349624)

<a id="sym-350049"></a>

## UUIFrameworkTextBase::SetText

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 127 · prototype

```
UE_API void UUIFrameworkTextBase::SetText(const FLocalizableMessage & InMessage)
```

[Разбор связанной реализации](symbols-0350.md#sym-349607)

<a id="sym-350050"></a>

## UUIFrameworkTextBase::SetTextToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 130 · function

```
void UUIFrameworkTextBase::SetTextToWidget(const FText &)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-350051"></a>

## UUIFrameworkTextBase::SetTextColorToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 133 · function

```
void UUIFrameworkTextBase::SetTextColorToWidget(FLinearColor)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-350052"></a>

## UUIFrameworkTextBase::SetTextSizeToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 136 · function

```
void UUIFrameworkTextBase::SetTextSizeToWidget(float)
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-350053"></a>

## UUIFrameworkTextBase::SetAutoWrapToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 139 · function

```
void UUIFrameworkTextBase::SetAutoWrapToWidget(bool)
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-350054"></a>

## UUIFrameworkTextBase::SetWrapWidthToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 142 · function

```
void UUIFrameworkTextBase::SetWrapWidthToWidget(float)
```

AST · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-350055"></a>

## UUIFrameworkTextBase::SetWrappingPolicyToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 145 · function

```
void UUIFrameworkTextBase::SetWrappingPolicyToWidget(ETextWrappingPolicy)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-350056"></a>

## UUIFrameworkTextBase::SetJustificationToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 148 · function

```
void UUIFrameworkTextBase::SetJustificationToWidget(ETextJustify::Type)
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-350057"></a>

## UUIFrameworkTextBase::SetOverflowPolicyToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 151 · function

```
void UUIFrameworkTextBase::SetOverflowPolicyToWidget(ETextOverflowPolicy)
```

AST · строки 151–153

```
152 Пустое тело функции.
```

<a id="sym-350058"></a>

## UUIFrameworkTextBlock::UUIFrameworkTextBlock

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 193 · prototype

```
UE_API UUIFrameworkTextBlock::UUIFrameworkTextBlock()
```

[Разбор связанной реализации](symbols-0350.md#sym-349625)

<a id="sym-350059"></a>

## UUIFrameworkTextBlock::SetShadowOffset

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 196 · prototype

```
UE_API void UUIFrameworkTextBlock::SetShadowOffset(FVector2f ShadowOffset)
```

[Разбор связанной реализации](symbols-0350.md#sym-349627)

<a id="sym-350060"></a>

## UUIFrameworkTextBlock::GetShadowOffset

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 199 · function

```
FVector2f UUIFrameworkTextBlock::GetShadowOffset() const
```

AST · строки 199–202

```
201 Возвращает ShadowOffset
```

<a id="sym-350061"></a>

## UUIFrameworkTextBlock::SetShadowColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 205 · prototype

```
UE_API void UUIFrameworkTextBlock::SetShadowColor(FLinearColor ShadowColor)
```

[Разбор связанной реализации](symbols-0350.md#sym-349628)

<a id="sym-350062"></a>

## UUIFrameworkTextBlock::GetShadowColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 208 · function

```
FLinearColor UUIFrameworkTextBlock::GetShadowColor() const
```

AST · строки 208–211

```
210 Возвращает ShadowColor
```

<a id="sym-350063"></a>

## UUIFrameworkTextBlock::LocalOnUMGWidgetCreated

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 213 · prototype

```
UE_API void UUIFrameworkTextBlock::LocalOnUMGWidgetCreated()
```

[Разбор связанной реализации](symbols-0350.md#sym-349629)

<a id="sym-350064"></a>

## UUIFrameworkTextBlock::OnRep_ShadowOffset

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 217 · prototype

```
UE_API void UUIFrameworkTextBlock::OnRep_ShadowOffset()
```

[Разбор связанной реализации](symbols-0350.md#sym-349630)

<a id="sym-350065"></a>

## UUIFrameworkTextBlock::OnRep_ShadowColor

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 219 · prototype

```
UE_API void UUIFrameworkTextBlock::OnRep_ShadowColor()
```

[Разбор связанной реализации](symbols-0350.md#sym-349631)

<a id="sym-350066"></a>

## UUIFrameworkTextBlock::SetTextToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 222 · prototype

```
UE_API void UUIFrameworkTextBlock::SetTextToWidget(const FText &)
```

[Разбор связанной реализации](symbols-0350.md#sym-349632)

<a id="sym-350067"></a>

## UUIFrameworkTextBlock::SetJustificationToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 223 · prototype

```
UE_API void UUIFrameworkTextBlock::SetJustificationToWidget(ETextJustify::Type)
```

[Разбор связанной реализации](symbols-0350.md#sym-349640)

<a id="sym-350068"></a>

## UUIFrameworkTextBlock::SetOverflowPolicyToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 224 · prototype

```
UE_API void UUIFrameworkTextBlock::SetOverflowPolicyToWidget(ETextOverflowPolicy)
```

[Разбор связанной реализации](symbols-0350.md#sym-349641)

<a id="sym-350069"></a>

## UUIFrameworkTextBlock::SetTextColorToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 225 · prototype

```
UE_API void UUIFrameworkTextBlock::SetTextColorToWidget(FLinearColor)
```

[Разбор связанной реализации](symbols-0350.md#sym-349637)

<a id="sym-350070"></a>

## UUIFrameworkTextBlock::SetTextSizeToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 226 · prototype

```
UE_API void UUIFrameworkTextBlock::SetTextSizeToWidget(float)
```

[Разбор связанной реализации](symbols-0350.md#sym-349633)

<a id="sym-350071"></a>

## UUIFrameworkTextBlock::SetAutoWrapToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 227 · prototype

```
UE_API void UUIFrameworkTextBlock::SetAutoWrapToWidget(bool)
```

[Разбор связанной реализации](symbols-0350.md#sym-349634)

<a id="sym-350072"></a>

## UUIFrameworkTextBlock::SetWrapWidthToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 228 · prototype

```
UE_API void UUIFrameworkTextBlock::SetWrapWidthToWidget(float)
```

[Разбор связанной реализации](symbols-0350.md#sym-349635)

<a id="sym-350073"></a>

## UUIFrameworkTextBlock::SetWrappingPolicyToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 229 · prototype

```
UE_API void UUIFrameworkTextBlock::SetWrappingPolicyToWidget(ETextWrappingPolicy)
```

[Разбор связанной реализации](symbols-0350.md#sym-349636)

<a id="sym-350074"></a>

## UUIFrameworkTextBlock::SetShadowOffsetToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 230 · prototype

```
UE_API void UUIFrameworkTextBlock::SetShadowOffsetToWidget(FVector2f)
```

[Разбор связанной реализации](symbols-0350.md#sym-349638)

<a id="sym-350075"></a>

## UUIFrameworkTextBlock::SetShadowColorToWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFTextBlock.h, строка 231 · prototype

```
UE_API void UUIFrameworkTextBlock::SetShadowColorToWidget(FLinearColor)
```

[Разбор связанной реализации](symbols-0350.md#sym-349639)

<a id="sym-350076"></a>

## FUIFrameworkUserWidgetNamedSlotList::FUIFrameworkUserWidgetNamedSlotList

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 39 · prototype

```
FUIFrameworkUserWidgetNamedSlotList::FUIFrameworkUserWidgetNamedSlotList()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350077"></a>

## FUIFrameworkUserWidgetNamedSlotList::FUIFrameworkUserWidgetNamedSlotList

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 40 · function

```
FUIFrameworkUserWidgetNamedSlotList::FUIFrameworkUserWidgetNamedSlotList(UUIFrameworkUserWidget * InOwner)
```

AST · строки 40–42

```
41 Инициализирует — : Owner(InOwner)
42 Пустое тело функции.
```

<a id="sym-350078"></a>

## FUIFrameworkUserWidgetNamedSlotList::PostReplicatedChange

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 46 · prototype

```
UE_API void FUIFrameworkUserWidgetNamedSlotList::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0350.md#sym-349642)

Комментарий исходника

```
~ Begin of FFastArraySerializer
```

<a id="sym-350079"></a>

## FUIFrameworkUserWidgetNamedSlotList::NetDeltaSerialize

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 49 · prototype

```
UE_API bool FUIFrameworkUserWidgetNamedSlotList::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0350.md#sym-349643)

<a id="sym-350080"></a>

## FUIFrameworkUserWidgetNamedSlotList::AuthorityAddEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 51 · prototype

```
UE_API void FUIFrameworkUserWidgetNamedSlotList::AuthorityAddEntry(FUIFrameworkUserWidgetNamedSlot Entry)
```

[Разбор связанной реализации](symbols-0350.md#sym-349644)

<a id="sym-350081"></a>

## FUIFrameworkUserWidgetNamedSlotList::AuthorityRemoveEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 52 · prototype

```
UE_API bool FUIFrameworkUserWidgetNamedSlotList::AuthorityRemoveEntry(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349646)

<a id="sym-350082"></a>

## FUIFrameworkUserWidgetNamedSlotList::FindEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 53 · prototype

```
UE_API FUIFrameworkUserWidgetNamedSlot * FUIFrameworkUserWidgetNamedSlotList::FindEntry(FUIFrameworkWidgetId WidgetId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349648)

<a id="sym-350083"></a>

## FUIFrameworkUserWidgetNamedSlotList::AuthorityFindEntry

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 54 · prototype

```
UE_API const FUIFrameworkUserWidgetNamedSlot * FUIFrameworkUserWidgetNamedSlotList::AuthorityFindEntry(FName SlotName) const
```

[Разбор связанной реализации](symbols-0350.md#sym-349650)

<a id="sym-350084"></a>

## FUIFrameworkUserWidgetNamedSlotList::AuthorityForEachChildren

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 55 · prototype

```
UE_API void FUIFrameworkUserWidgetNamedSlotList::AuthorityForEachChildren(const TFunctionRef<void (UUIFrameworkWidget *)> & Func)
```

[Разбор связанной реализации](symbols-0350.md#sym-349652)

<a id="sym-350085"></a>

## UUIFrameworkUserWidget::UUIFrameworkUserWidget

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 81 · prototype

```
UE_API UUIFrameworkUserWidget::UUIFrameworkUserWidget()
```

[Разбор связанной реализации](symbols-0350.md#sym-349653)

<a id="sym-350086"></a>

## UUIFrameworkUserWidget::SetWidgetClass

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 85 · prototype

```
UE_API void UUIFrameworkUserWidget::SetWidgetClass(TSoftClassPtr<UWidget> Value)
```

[Разбор связанной реализации](symbols-0350.md#sym-349656)

<a id="sym-350087"></a>

## UUIFrameworkUserWidget::SetNamedSlot

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 88 · prototype

```
UE_API void UUIFrameworkUserWidget::SetNamedSlot(FName SlotName,UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349657)

<a id="sym-350088"></a>

## UUIFrameworkUserWidget::GetNamedSlot

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 91 · prototype

```
UE_API UUIFrameworkWidget * UUIFrameworkUserWidget::GetNamedSlot(FName SlotName) const
```

[Разбор связанной реализации](symbols-0350.md#sym-349658)

<a id="sym-350089"></a>

## UUIFrameworkUserWidget::LocalIsReplicationReady

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 94 · prototype

```
UE_API bool UUIFrameworkUserWidget::LocalIsReplicationReady() const
```

[Разбор связанной реализации](symbols-0350.md#sym-349655)

<a id="sym-350090"></a>

## UUIFrameworkUserWidget::AuthorityForEachChildren

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 96 · prototype

```
UE_API void UUIFrameworkUserWidget::AuthorityForEachChildren(const TFunctionRef<void (UUIFrameworkWidget *)> & Func)
```

[Разбор связанной реализации](symbols-0350.md#sym-349659)

<a id="sym-350091"></a>

## UUIFrameworkUserWidget::AuthorityRemoveChild

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 97 · prototype

```
UE_API void UUIFrameworkUserWidget::AuthorityRemoveChild(UUIFrameworkWidget * Widget)
```

[Разбор связанной реализации](symbols-0350.md#sym-349660)

<a id="sym-350092"></a>

## UUIFrameworkUserWidget::LocalAddChild

Plugins/Experimental/UIFramework/Source/Public/Widgets/UIFUserWidget.h, строка 98 · prototype

```
UE_API void UUIFrameworkUserWidget::LocalAddChild(FUIFrameworkWidgetId ChildId)
```

[Разбор связанной реализации](symbols-0350.md#sym-349661)

<a id="sym-350093"></a>

## FUSDPregenCoreModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/USDPregenCoreModule.cpp, строка 9 · function

```
void FUSDPregenCoreModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-350094"></a>

## FUSDPregenCoreModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/USDPregenCoreModule.cpp, строка 14 · function

```
void FUSDPregenCoreModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-350095"></a>

## TF_INSTANTIATE_SINGLETON

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 28 · prototype

```
PXR_NAMESPACE_USING_DIRECTIVE PREGEN_NAMESPACE_USING_DIRECTIVE TF_INSTANTIATE_SINGLETON(AssetDefinitionRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1868)

<a id="sym-350096"></a>

## __anon8cbbdced0111::_MakeRegistryKey

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 37 · function

```
pxr::TfToken __anon8cbbdced0111::_MakeRegistryKey(const std::string & baseKey)
```

Возвращает результат pxr::TfToken с аргументами baseKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает pxr::TfToken(baseKey)
```

<a id="sym-350097"></a>

## __anon8cbbdced0111::_CheckDefinitionConflicts

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 45 · function

```
void __anon8cbbdced0111::_CheckDefinitionConflicts(const ExtAssetDefinition & newDefn,const ExtAssetDefinition & existingDefn)
```

AST · строки 45–120

```
49 Если (ExtAssetDefinition::HasSameFields(newDefn, existingDefn))
51   Завершает вызов без значения
54 Объявляет — std::ostringstream msg;
56 Операция — msg << "New asset definition with (uid='" << newDefn.GetUniqueId() << "') has" " one or more fields that conflict with an existing definition with the" " same unique id. The new definition will not be added to the registry" " and the existing will be used instead.\n" " The conflicting fields are:\n"
63 Объявляет — auto _CompareField = [&msg, &newDefn, &existingDefn] (auto&& getter, const char* label) { const auto& a = (newDefn.*getter)(); const auto& b = (existingDefn.*getter)(); if (a != b) { msg << " - " << label << ": " << "'" << a << "' (new) vs " << "'" << b << "' (existing)\n"; } };
87 Объявляет — auto _CompareIdentifier = [&msg, &newDefn, &existingDefn] (auto&& getter, const char* label) { const pxr::SdfAssetPath& a = (newDefn.*getter)(); const pxr::SdfAssetPath& b = (existingDefn.*getter)(); if (a.GetAuthoredPath() != b.GetAuthoredPath()) { msg << " - " << label << " (authored path): " << a.GetAuthoredPath() << " (new) vs " << b.GetAuthoredPath() << " (existing)\n"; } };
100 Объявляет — auto _CompareMetadata = [&msg, &newDefn, &existingDefn]() { static const pxr::VtDictionary empty; auto a = newDefn.GetMetadata(); auto b = existingDefn.GetMetadata(); const pxr::VtDictionary& da = a ? *a : empty; const pxr::VtDictionary& db = b ? *b : empty; if (da == db) { return; } msg << "- metadata: " << da << " (new) vs " << db << " (existing)\n"; };
114 Вызывает _CompareField(&ExtAssetDefinition::GetName, "name")
115 Вызывает _CompareField(&ExtAssetDefinition::GetVersion, "version")
116 Вызывает _CompareIdentifier(&ExtAssetDefinition::GetIdentifier, "identifier")
117 Вызывает _CompareMetadata()
119 Вызывает TF_WARN("%s", msg.str().c_str())
```

<a id="sym-350098"></a>

## __anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 65 · function

```
__anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0202(auto&& getter, const char* label)
```

Лямбда AST · строки 65–74

```
63 Захват лямбды — [&msg, &newDefn, &existingDefn]
66 Объявляет — const auto& a = (newDefn.*getter)();
67 Объявляет — const auto& b = (existingDefn.*getter)();
68 Если (a != b)
70   Операция — msg << " - " << label << ": " << "'" << a << "' (new) vs " << "'" << b << "' (existing)\n"
```

<a id="sym-350099"></a>

## __anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0302

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 89 · function

```
__anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0302(auto&& getter, const char* label)
```

Лямбда AST · строки 89–98

```
87 Захват лямбды — [&msg, &newDefn, &existingDefn]
90 Объявляет — const pxr::SdfAssetPath& a = (newDefn.*getter)();
91 Объявляет — const pxr::SdfAssetPath& b = (existingDefn.*getter)();
92 Если (a.GetAuthoredPath() != b.GetAuthoredPath())
94   Операция — msg << " - " << label << " (authored path): " << a.GetAuthoredPath() << " (new) vs " << b.GetAuthoredPath() << " (existing)\n"
```

<a id="sym-350100"></a>

## __anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0402

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 100 · function

```
__anon8cbbdced0111::_CheckDefinitionConflicts::__anon8cbbdced0402()
```

Лямбда AST · строки 100–112

```
100 Захват лямбды — [&msg, &newDefn, &existingDefn]
101 Объявляет — static const pxr::VtDictionary empty;
102 Объявляет — auto a = newDefn.GetMetadata();
103 Объявляет — auto b = existingDefn.GetMetadata();
104 Объявляет — const pxr::VtDictionary& da = a ? *a : empty;
105 Объявляет — const pxr::VtDictionary& db = b ? *b : empty;
106 Если (da == db)
108   Завершает вызов без значения
111 Операция — msg << "- metadata: " << da << " (new) vs " << db << " (existing)\n"
```

<a id="sym-350101"></a>

## AssetDefinitionRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 125 · function

```
AssetDefinitionRegistry & AssetDefinitionRegistry::GetInstance()
```

Границы Ctags · строки 125–128

```
127 Возвращает pxr::TfSingleton<AssetDefinitionRegistry>::GetInstance()
```

<a id="sym-350102"></a>

## AssetDefinitionRegistry::AddDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 131 · function

```
const ExtAssetDefinition * AssetDefinitionRegistry::AddDefinition(const ExtAssetDefinition & defn)
```

AST · строки 131–165

```
133 Если (std::string errorMsg; !defn.IsValid(&errorMsg))
135   Вызывает TF_WARN( "New asset definition (uid='%s') is invalid and cannot" " be added to the registry - %s." , defn.GetUniqueId().c_str() , errorMsg.c_str() )
142   Возвращает nullptr
145 Объявляет — const pxr::TfToken key = _MakeRegistryKey(defn.GetUniqueId());
147 Объявляет — std::lock_guard<std::mutex> lock(_mutex);
149 Объявляет — auto [itr, inserted] = _entries.try_emplace( key, std::make_unique<ExtAssetDefinition>(defn));
152 Объявляет — const ExtAssetDefinition* regDefn = itr->second.get();
153 Если (!inserted)
161   Вызывает _CheckDefinitionConflicts(defn, *regDefn)
164 Возвращает regDefn
```

<a id="sym-350103"></a>

## AssetDefinitionRegistry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 168 · function

```
const ExtAssetDefinition * AssetDefinitionRegistry::GetDefinition(const std::string & uniqueId) const
```

AST · строки 168–181

```
170 Объявляет — const TfToken key = _MakeRegistryKey(uniqueId);
172 Объявляет — std::lock_guard<std::mutex> lock(_mutex);
174 Объявляет — auto itr = _entries.find(key);
175 Если (itr != _entries.end())
177   Возвращает itr->second.get()
180 Возвращает nullptr
```

<a id="sym-350104"></a>

## AssetDefinitionRegistry::GetAllDefinitions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/assetDefinitionRegistry.cpp, строка 184 · function

```
std::vector<const ExtAssetDefinition * > AssetDefinitionRegistry::GetAllDefinitions() const
```

AST · строки 184–196

```
186 Объявляет — std::lock_guard<std::mutex> lock(_mutex);
188 Объявляет — std::vector<const ExtAssetDefinition*> values;
189 Вызывает values.reserve(_entries.size())
191 Перебор — for (const auto& [key, ptr] : _entries)
192   Вызывает values.push_back(ptr.get())
195 Возвращает values
```

<a id="sym-350105"></a>

## TF_REGISTRY_FUNCTION

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/debugCodes.cpp, строка 14 · function

```
PXR_NAMESPACE_USING_DIRECTIVE TF_REGISTRY_FUNCTION(TfDebug)
```

AST · строки 14–55

```
16 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_ASSET, "Pregen asset and references." )
21 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_DISCOVERY, "Pregen default discovery plugin." )
26 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_ITEM, "Pregen item and item scopes." )
31 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_MANIFEST, "Pregen manifest." )
36 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_PERMUTATION, "Pregen permutation processing." )
41 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_REGISTRY, "Pregen registry." )
46 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_TARGET, "Pregen target generation." )
51 Вызывает TF_DEBUG_ENVIRONMENT_SYMBOL( PREGEN_TRACKING, "Pregen tracking." )
```

<a id="sym-350106"></a>

## TF_DEBUG_CODES

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/debugCodes.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(PREGEN_ASSET,PREGEN_DISCOVERY,PREGEN_ITEM,PREGEN_MANIFEST,PREGEN_PERMUTATION,PREGEN_REGISTRY,PREGEN_TARGET,PREGEN_TRACKING)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-350107"></a>

## TF_REGISTRY_FUNCTION

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryOptions.cpp, строка 21 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfEnum)
```

AST · строки 21–32

```
23 Вызывает TF_ADD_ENUM_NAME(DiscoveryMode::AllPermutations)
24 Вызывает TF_ADD_ENUM_NAME(DiscoveryMode::ComposedPermutationOnly)
26 Вызывает TF_ADD_ENUM_NAME(IdentifierFallbackMode::None)
27 Вызывает TF_ADD_ENUM_NAME(IdentifierFallbackMode::FirstDirectReferenceOrPayload)
29 Вызывает TF_ADD_ENUM_NAME(VersionFallbackMode::None)
30 Вызывает TF_ADD_ENUM_NAME(VersionFallbackMode::LayerStackFilesAndTimestamps)
31 Вызывает TF_ADD_ENUM_NAME(VersionFallbackMode::ResolvedLayerStackFilesAndTimestamps)
```

<a id="sym-350108"></a>

## DiscoveryOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryOptions.cpp, строка 39 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PREGEN_NAMESPACE_OPEN_SCOPE bool DiscoveryOptions::operator ==(const DiscoveryOptions & rhs) const
```

AST · строки 39–51

```
41 Возвращает discoveryMode == rhs.discoveryMode && discoveryPluginName == rhs.discoveryPluginName && definitionPrefix == rhs.definitionPrefix && initialPath == rhs.initialPath && purposes == rhs.purposes && excludeVariantSets == rhs.excludeVariantSets && assetIdentifierFallback == rhs.assetIdentifierFallback && assetVersionFallback == rhs.assetVersionFallback && traversalPredicate == rhs.traversalPredicate
```

<a id="sym-350109"></a>

## DiscoveryOptions::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryOptions.cpp, строка 54 · function

```
bool DiscoveryOptions::operator !=(const DiscoveryOptions & rhs) const
```

AST · строки 54–57

```
56 Возвращает !(*this == rhs)
```

<a id="sym-350110"></a>

## DiscoveryOptions::DumpToString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryOptions.cpp, строка 60 · function

```
std::string DiscoveryOptions::DumpToString() const
```

AST · строки 60–111

```
62 Объявляет — std::ostringstream os;
64 Операция — os << "DiscoveryOptions {\n"
66 Операция — os << "  discoveryMode: " << pxr::TfEnum::GetName(discoveryMode) << "\n"
69 Операция — os << "  discoveryPluginName: \"" << discoveryPluginName << "\"\n"
72 Операция — os << "  definitionPrefix: \"" << definitionPrefix << "\"\n"
75 Операция — os << "  initialPath: " << initialPath.GetString() << "\n"
78 Операция — os << "  purposes: ["
80 Цикл — for (std::size_t i = 0; i < purposes.size(); ++i)
82   Если (i > 0)
82     Операция — os << ", "
83   Операция — os << purposes[i].GetString()
85 Операция — os << "]\n"
87 Операция — os << "  excludeVariantSets: ["
89 Цикл — for (std::size_t i = 0; i < excludeVariantSets.size(); ++i)
91   Если (i > 0)
91     Операция — os << ", "
92   Операция — os << excludeVariantSets[i].GetString()
94 Операция — os << "]\n"
96 Операция — os << "  assetIdentifierFallback: " << pxr::TfEnum::GetName(assetIdentifierFallback) << "\n"
99 Операция — os << "  assetVersionFallback: " << pxr::TfEnum::GetName(assetVersionFallback) << "\n"
102 Операция — os << "  traversalPredicate: " << (traversalPredicate == pxr::UsdPrimDefaultPredicate ? "UsdPrimDefaultPredicate" : "<custom>") << "\n"
108 Операция — os << "}"
110 Возвращает os.str()
```

<a id="sym-350111"></a>

## __anoneadcc7120111::EncodeUint64Base36

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 92 · function

```
std::string __anoneadcc7120111::EncodeUint64Base36(std::uint64_t value)
```

AST · строки 92–114

```
94 Объявляет — static constexpr char alphabet[] = "0123456789abcdefghijklmnopqrstuvwxyz";
95 Объявляет — static constexpr std::uint64_t base = 36;
97 Если (value == 0)
99   Возвращает "0"
103 Объявляет — std::string result;
104 Вызывает result.reserve(13)
105 Цикл с условием — while (value > 0)
107   Вызывает result.push_back(alphabet[value % base])
108   Обновляет value операцией /= с base
112 Вызывает std::reverse(result.begin(), result.end())
113 Возвращает result
```

<a id="sym-350112"></a>

## __anoneadcc7120111::_GetIdentifierFallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 134 · function

```
bool __anoneadcc7120111::_GetIdentifierFallback(const pxr::UsdPrim & prim,const pxr::SdfPath & initialPath,pxr::SdfAssetPath & identifier,const DiscoveryOptions & options)
```

AST · строки 134–251

```
140 Объявляет — using namespace internal::util;
144 Объявляет — const std::string inAuthoredPath = identifier.GetAuthoredPath();
147 Записывает в identifier значение pxr::SdfAssetPath{}
149 Объявляет — const auto fallbackMode = options.assetIdentifierFallback;
150 Если (fallbackMode == IdentifierFallbackMode::None)
152   Возвращает false
155 Вызывает TF_VERIFY(fallbackMode == IdentifierFallbackMode::FirstDirectReferenceOrPayload)
159 Если (prim.GetPrimPath() == initialPath)
161   Вызывает DEBUG_DISCOVERY( "Initial asset prim <%s> is missing authored AssetInfo identifier " "metadata - attempting to extract from local layer stack.\n" , prim.GetPrimPath().GetText() )
167   Записывает в identifier значение GetAssetFromFirstDefiningSpec(prim)
170 Иначе
172   Вызывает DEBUG_DISCOVERY( "Asset prim <%s> is missing authored AssetInfo identifier metadata " "- attempting to extract from direct reference or payload.\n" , prim.GetPrimPath().GetText() )
178   Записывает в identifier значение GetAssetFromFirstDirectReferenceOrPayload(prim)
183   Если (identifier == pxr::SdfAssetPath{})
185     Вызывает DEBUG_DISCOVERY( "Asset prim <%s> has no direct reference or payload. Attempting " "to extract from local layer stack.\n", prim.GetPrimPath().GetText() )
191     Записывает в identifier значение GetAssetFromFirstDefiningSpec(prim)
195 Если (identifier == pxr::SdfAssetPath{})
197   Вызывает TF_WARN( "Failed to deduce fallback identifier for asset prim <%s>" , prim.GetPrimPath().GetText() )
202   Возвращает false
205 Объявляет — const std::string& authoredPath = identifier.GetAuthoredPath();
206 Объявляет — const std::string& resolvedPath = identifier.GetResolvedPath();
223 Объявляет — const std::string normAuthored = pxr::TfNormPath(inAuthoredPath);
224 Объявляет — const std::string normResolved = pxr::TfNormPath(resolvedPath);
226 Если (!inAuthoredPath.empty() && // unanchored paths cannot start with "." or ".." !pxr::TfStringStartsWith(inAuthoredPath, ".") && // out path must not contain ":" (either a Windows drive letter or URI) !pxr::TfStringContains(inAuthoredPath, ":") && // ignore absolute paths !pxr::TfStringStartsWith(inAuthoredPath, "/") && !pxr::TfStringStartsWith(inAuthoredPath, "\\") && // the resolved and authored path must end the same. pxr::TfStringEndsWith(normResolved, normAuthored) && // boundary check to ensure it's the start of the string or preceded by a slash
		(normResolved.length() == normAuthored.length() ||
		 normResolved[normResolved.length() - normAuthored.length() - 1] == '/'))
240   Вызывает identifier.SetAuthoredPath(inAuthoredPath)
245 Иначе
245   Если (pxr::TfStringStartsWith(authoredPath, "."))
247     Вызывает identifier.SetAuthoredPath(resolvedPath)
250 Возвращает true
```

<a id="sym-350113"></a>

## __anoneadcc7120111::_GetVersionFallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 265 · function

```
std::string __anoneadcc7120111::_GetVersionFallback(const pxr::UsdStageConstRefPtr & stage,const DiscoveryOptions & options)
```

AST с фрагментами · строки 265–285

```
268 Объявляет — using namespace internal::util;
270 Объявляет — const VersionFallbackMode versionFallback = options.assetVersionFallback;
271 Если (versionFallback == VersionFallbackMode::None)
273   Возвращает {}
276 Объявляет — const bool hashRealPaths = versionFallback == VersionFallbackMode::ResolvedLayerStackFilesAndTimestamps;
279 Объявляет — const std::pair<std::string, std::uint64_t> timestampAndHash = GetLocalLayerStackTimestampAndHash(stage, hashRealPaths);
282 Возвращает TfStringPrintf("v%s_%016" PRIx64, timestampAndHash.first.c_str(), timestampAndHash.second)
```

<a id="sym-350114"></a>

## __anoneadcc7120111::_GetVersionFallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 296 · function

```
std::string __anoneadcc7120111::_GetVersionFallback(const pxr::SdfAssetPath & identifier,internal::_VersionCache & cache,const DiscoveryOptions & options)
```

AST · строки 296–343

```
300 Объявляет — const std::string& usdFilePath = identifier.GetResolvedPath();
302 Если (!TF_VERIFY(!usdFilePath.empty()))
304   Возвращает {}
308 Объявляет — std::scoped_lock lock(cache.mutex);
309 Если (const auto& itr = cache.assetToVersionMap.find(identifier); itr != cache.assetToVersionMap.end())
312   Возвращает itr->second
320 Объявляет — std::string version;
322 Если (const pxr::UsdStageRefPtr stage = UsdStage::OpenMasked(usdFilePath, {}))
324   Записывает в version значение _GetVersionFallback(stage, options)
326 Иначе
328   Вызывает TF_WARN( "Failed to open stage for identifier @%s@ while computing version " "fallback for asset. Version string may be missing or incomplete." , identifier.GetAssetPath().c_str() )
335 Объявляет — std::scoped_lock lock(cache.mutex);
337 Объявляет — auto [itr, _] = cache.assetToVersionMap.emplace( identifier, std::move(version) );
342 Возвращает itr->second
```

<a id="sym-350115"></a>

## __anoneadcc7120111::_CopyDictionaryRecursive

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 346 · function

```
void __anoneadcc7120111::_CopyDictionaryRecursive(const pxr::VtDictionary & src,pxr::VtDictionary & dst)
```

AST · строки 346–363

```
348 Перебор — for (const auto& [key, value] : src)
350   Если (value.IsHolding<pxr::VtDictionary>())
353     Объявляет — pxr::VtDictionary nestedDst;
354     Вызывает _CopyDictionaryRecursive(value.UncheckedGet<pxr::VtDictionary>(), nestedDst)
355     Записывает в dst[key] значение nestedDst
357   Иначе
360     Записывает в dst[key] значение value
```

<a id="sym-350116"></a>

## __anoneadcc7120111::_AttachCustomAssetInfoMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 366 · function

```
void __anoneadcc7120111::_AttachCustomAssetInfoMetadata(const pxr::UsdPrim & prim,pxr::VtDictionary & dict)
```

AST · строки 366–388

```
368 Если (!prim || prim.IsPseudoRoot())
370   Завершает вызов без значения
373 Объявляет — const pxr::UsdModelAPI modelApi{ prim };
374 Объявляет — pxr::VtDictionary assetInfo;
375 Если (!modelApi.GetAssetInfo(&assetInfo))
377   Завершает вызов без значения
381 Перебор — for (const pxr::TfToken& token : pxr::UsdModelAPIAssetInfoKeys->allTokens)
383   Вызывает assetInfo.erase(token)
387 Вызывает _CopyDictionaryRecursive(assetInfo, dict)
```

<a id="sym-350117"></a>

## DiscoveryPlugin::DiscoveryPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 392 · function

```
DiscoveryPlugin::DiscoveryPlugin(const DiscoveryOptions & options)
```

AST · строки 392–404

```
393 Инициализирует — : _options(options)
395 Вызывает _excludeVariantSets.reserve(_options.excludeVariantSets.size())
396 Вызывает _excludeVariantSets.insert( _options.excludeVariantSets.begin(), _options.excludeVariantSets.end())
400 Если (_excludeVariantSets.count(TfToken("*")))
402   Записывает в _excludeAllVariantSets значение true
```

<a id="sym-350118"></a>

## DiscoveryPlugin::~DiscoveryPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 406 · prototype

```
DiscoveryPlugin::~DiscoveryPlugin()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350119"></a>

## DiscoveryPlugin::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 410 · function

```
bool DiscoveryPlugin::Initialize(const pxr::UsdStageRefPtr & stage)
```

AST · строки 410–432

```
412 Записывает в _initialPath значение [&stage]() { // Prefer the stage default prim if there is one if (stage->HasDefaultPrim()) { return stage->GetDefaultPrim().GetPrimPath(); } // Otherwise start from the pseudo root. return pxr::SdfPath::AbsoluteRootPath(); }()
424 Вызывает DEBUG_DISCOVERY( "Default discovery plugin initialized with options ...\n%s\n" , _options.DumpToString().c_str() )
429 Записывает в _versionCache значение std::make_unique<internal::_VersionCache>()
431 Возвращает true
```

<a id="sym-350120"></a>

## DiscoveryPlugin::Initialize::__anoneadcc7120202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 413 · function

```
DiscoveryPlugin::Initialize::__anoneadcc7120202()
```

Лямбда AST · строки 413–422

```
412 Захват лямбды — [&stage]
415 Если (stage->HasDefaultPrim())
417   Возвращает stage->GetDefaultPrim().GetPrimPath()
421 Возвращает pxr::SdfPath::AbsoluteRootPath()
```

<a id="sym-350121"></a>

## DiscoveryPlugin::GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 436 · function

```
pxr::SdfPath DiscoveryPlugin::GetInitialPath() const
```

AST · строки 436–439

```
438 Возвращает _initialPath
```

<a id="sym-350122"></a>

## DiscoveryPlugin::IsAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 443 · function

```
bool DiscoveryPlugin::IsAsset(const pxr::UsdPrim & prim) const
```

AST · строки 443–451

```
445 Объявляет — std::string name;
447 Объявляет — const pxr::UsdModelAPI modelApi{ prim };
448 Объявляет — const bool hasAssetName = modelApi.GetAssetName(&name);
450 Возвращает hasAssetName
```

<a id="sym-350123"></a>

## DiscoveryPlugin::PrunePrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 455 · function

```
bool DiscoveryPlugin::PrunePrim(const pxr::UsdPrim & prim) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 455–458

```
457 Возвращает false
```

<a id="sym-350124"></a>

## DiscoveryPlugin::GetAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 462 · function

```
ExtAssetDefinition DiscoveryPlugin::GetAssetDefinition(const pxr::UsdPrim & prim) const
```

AST · строки 462–535

```
464 Если (!prim)
466   Возвращает {}
472 Если (prim.IsPseudoRoot())
474   Возвращает CreateRootDefinition(prim)
479 Объявляет — std::string name;
480 Объявляет — std::string version;
481 Объявляет — pxr::SdfAssetPath identifier;
482 Объявляет — pxr::VtDictionary metadata;
484 Объявляет — const pxr::UsdModelAPI modelApi {prim};
488 Объявляет — const bool hasAssetName = modelApi.GetAssetName(&name);
489 Если (!TF_VERIFY(hasAssetName))
491   Возвращает {}
495 Если (const std::string prefix = GetOptions().definitionPrefix; !prefix.empty())
498   Записывает в name значение prefix + name
499   Записывает в metadata[DiscoveryPluginTokens::definitionPrefix] значение prefix
504 Объявляет — bool hasAssetIdentifier = modelApi.GetAssetIdentifier(&identifier);
505 Если (!hasAssetIdentifier || identifier.GetResolvedPath().empty())
507   Записывает в hasAssetIdentifier значение _GetIdentifierFallback( prim, _initialPath, identifier, GetOptions() )
516 Если (!modelApi.GetAssetVersion(&version) && hasAssetIdentifier)
518   Записывает в version значение _GetVersionFallback(identifier, *_versionCache.get(), GetOptions())
521 Если (hasAssetIdentifier)
523   Вызывает _AttachCustomAssetInfoMetadata(prim, metadata)
525   Возвращает { name, version, identifier, metadata }
528 Вызывает TF_WARN( "Failed to get valid asset identifier while generating " "external asset definition for prim <%s>" , prim.GetPath().GetText() )
534 Возвращает {}
```

<a id="sym-350125"></a>

## DiscoveryPlugin::GetCurrentPrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 539 · function

```
PrimPermutation DiscoveryPlugin::GetCurrentPrimPermutation(const pxr::UsdPrim & prim) const
```

AST · строки 539–582

```
541 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
543 Если (_excludeAllVariantSets)
545   Возвращает { primPath }
548 Объявляет — PermutationOpVector variantOps;
550 Объявляет — pxr::UsdVariantSets variantSets = prim.GetVariantSets();
551 Перебор — for (const std::string& variantSetName : variantSets.GetNames())
553   Если (_excludeVariantSets.count(pxr::TfToken{variantSetName}))
555     Вызывает DEBUG_DISCOVERY( "Excluding variant set (%s) on prim <%s>\n" , variantSetName.c_str() , primPath.GetText() )
560     Переходит к следующей итерации — continue;
563   Объявляет — const std::string variantName = variantSets.GetVariantSelection(variantSetName);
565   Если (!variantName.empty())
567     Вызывает variantOps.push_back(std::make_shared <UsdVariantPermutationOp>(variantSetName, variantName))
572 Если (!variantOps.empty())
574   Вызывает DEBUG_DISCOVERY( "Got (%zu) variant ops for current permutation on prim <%s>\n" , variantOps.size() , primPath.GetText() )
581 Возвращает { primPath, variantOps }
```

<a id="sym-350126"></a>

## DiscoveryPlugin::GetPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 586 · function

```
std::vector<PrimPermutation> DiscoveryPlugin::GetPrimPermutations(const pxr::UsdPrim & prim) const
```

AST · строки 586–658

```
588 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
590 Если (_excludeAllVariantSets)
592   Возвращает { primPath }
595 Объявляет — std::vector<PermutationOpVector> ops;
597 Объявляет — pxr::UsdVariantSets variantSets = prim.GetVariantSets();
598 Перебор — for (const std::string& variantSetName : variantSets.GetNames())
600   Если (_excludeVariantSets.count(pxr::TfToken{variantSetName}))
602     Вызывает DEBUG_DISCOVERY( "Excluding variant set (%s) on prim <%s>\n" , variantSetName.c_str() , primPath.GetText() )
607     Переходит к следующей итерации — continue;
612   Объявляет — const std::string currentSelection = variantSets.GetVariantSelection(variantSetName);
615   Если (!currentSelection.empty())
617     Вызывает DEBUG_DISCOVERY("Ignoring variantset (%s) with currently " "active selection (%s)\n", variantSetName.c_str(), currentSelection.c_str())
620     Переходит к следующей итерации — continue;
623   Объявляет — PermutationOpVector variantOps;
624   Объявляет — pxr::UsdVariantSet variantSet = variantSets.GetVariantSet(variantSetName);
625   Перебор — for (const std::string& variantName : variantSet.GetVariantNames())
627     Вызывает variantOps.push_back(std::make_shared <UsdVariantPermutationOp>(variantSetName, variantName) )
632   Если (!variantOps.empty())
634     Вызывает ops.push_back(variantOps)
638 Если (ops.empty())
640   Возвращает {}
643 Объявляет — const auto products = internal::util::CartesianProduct(ops);
644 Объявляет — std::vector<PrimPermutation> result;
645 Вызывает result.reserve(products.size())
646 Перебор — for (const auto& product : products)
648   Вызывает result.emplace_back(primPath, product)
651 Вызывает DEBUG_DISCOVERY( "Got (%zu) permutations for prim <%s>\n" , result.size() , primPath.GetText() )
657 Возвращает result
```

<a id="sym-350127"></a>

## DiscoveryPlugin::CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 662 · function

```
ExtAssetDefinition DiscoveryPlugin::CreateRootDefinition(const pxr::UsdPrim & prim) const
```

AST · строки 662–733

```
664 Если (!TF_VERIFY(prim))
666   Возвращает {}
669 Объявляет — const pxr::SdfLayerRefPtr layer = prim.GetStage()->GetRootLayer();
670 Объявляет — const pxr::SdfAssetPath identifier{ layer->GetIdentifier(), layer->GetRealPath() };
675 Объявляет — const bool haveRealPath = !layer->GetRealPath().empty();
677 Объявляет — pxr::VtDictionary metadata;
678 Записывает в metadata[DiscoveryPluginTokens::initialPrim] значение prim.GetPrimPath().GetString()
680 Объявляет — std::string name;
681 Если (layer->IsAnonymous())
683   Вызывает TF_WARN( "Anonymous root layer (%s) detected) - root-level scene" "description will not be associated with a persistent file." , identifier.GetAssetPath().c_str() )
688   Записывает в name значение identifier.GetAssetPath()
690 Иначе
692   Объявляет — internal::PersistentHasher hasher;
694   Объявляет — const std::string baseName = pxr::TfStringGetBeforeSuffix(haveRealPath ? pxr::TfGetBaseName(identifier.GetResolvedPath()) : identifier.GetAuthoredPath());
698   Если (haveRealPath)
703     Вызывает hasher.AddFilePath(identifier.GetResolvedPath())
708   Если (!prim.IsPseudoRoot())
710     Вызывает hasher.AddString(prim.GetPrimPath().GetString())
714   Объявляет — const std::string prefix = GetOptions().definitionPrefix;
715   Если (!prefix.empty())
717     Записывает в metadata[DiscoveryPluginTokens::definitionPrefix] значение prefix
724   Записывает в name значение prefix + baseName + "_" + EncodeUint64Base36(hasher.GetHash64())
728 Объявляет — const std::string version = _GetVersionFallback(prim.GetStage(), GetOptions());
730 Вызывает _AttachCustomAssetInfoMetadata(prim, metadata)
732 Возвращает ExtAssetDefinition{name, version, identifier, metadata}
```

<a id="sym-350128"></a>

## DiscoveryPlugin::GetContentCategoryForPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 737 · function

```
pxr::TfToken DiscoveryPlugin::GetContentCategoryForPrim(const pxr::UsdPrim & prim,const ExtAssetDefinition * defn) const
```

AST · строки 737–767

```
741 Если (prim.IsA<pxr::UsdGeomMesh>())
742   Возвращает DefaultCategoryTokens::meshes
744 Если (prim.IsA<pxr::UsdShadeMaterial>())
745   Возвращает DefaultCategoryTokens::materials
747 Если (prim.IsA<pxr::UsdShadeShader>())
748   Возвращает DefaultCategoryTokens::shaders
750 Если (prim.IsA<pxr::UsdSkelRoot>())
751   Возвращает DefaultCategoryTokens::skelRoots
753 Если (prim.IsA<pxr::UsdSkelSkeleton>())
754   Возвращает DefaultCategoryTokens::skeletons
756 Если (prim.IsA<pxr::UsdSkelAnimation>())
757   Возвращает DefaultCategoryTokens::skelAnimations
759 Если (prim.IsA<pxr::UsdLuxBoundableLightBase>() || prim.IsA<pxr::UsdLuxNonboundableLightBase>())
761   Возвращает DefaultCategoryTokens::lights
763 Если (prim.IsA<pxr::UsdGeomBoundable>())
764   Возвращает DefaultCategoryTokens::boundables
766 Возвращает DefaultCategoryTokens::noCategory
```

<a id="sym-350129"></a>

## DiscoveryPlugin::GetOverrideCandidatePrimPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 771 · function

```
std::optional<pxr::SdfPathSet> DiscoveryPlugin::GetOverrideCandidatePrimPaths(const pxr::UsdPrim & assetPrim,const ExtAssetDefinition * defn) const
```

AST · строки 771–776

```
775 Возвращает std::nullopt
```

<a id="sym-350130"></a>

## DiscoveryPlugin::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPlugin.cpp, строка 779 · function

```
const DiscoveryOptions & DiscoveryPlugin::GetOptions() const
```

AST · строки 779–782

```
781 Возвращает _options
```

<a id="sym-350131"></a>

## TF_INSTANTIATE_SINGLETON

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPluginRegistry.cpp, строка 27 · prototype

```
PXR_NAMESPACE_USING_DIRECTIVE PREGEN_NAMESPACE_USING_DIRECTIVE TF_INSTANTIATE_SINGLETON(DiscoveryPluginRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1868)

<a id="sym-350132"></a>

## DiscoveryPluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPluginRegistry.cpp, строка 32 · function

```
PREGEN_NAMESPACE_OPEN_SCOPE bool DiscoveryPluginRegistry::RegisterFactory(const std::string & pluginName,FactoryFn fn)
```

AST · строки 32–48

```
34 Если (pluginName.empty() || !fn)
36   Вызывает TF_WARN("Failed to register factory with invalid name and/or callback")
37   Возвращает false
40 Вызывает DEBUG_REGISTRY( "Registering discovery plugin (%s)\n" , pluginName.c_str() )
45 Объявляет — auto [itr, inserted] = _registry.emplace(pluginName, fn);
47 Возвращает inserted
```

<a id="sym-350133"></a>

## DiscoveryPluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPluginRegistry.cpp, строка 51 · function

```
DiscoveryPluginRefPtr DiscoveryPluginRegistry::Create(const DiscoveryOptions & options) const
```

AST · строки 51–75

```
53 Вызывает pxr::TfRegistryManager::GetInstance().SubscribeTo<DiscoveryPluginRegistry>()
55 Объявляет — const std::string& pluginName = options.discoveryPluginName;
57 Объявляет — auto itr = _registry.find(pluginName);
58 Если (itr == _registry.end() || itr->second == nullptr)
60   Вызывает TF_WARN( "Failed to find a valid factory function for requested " "pregen discovery plugin (%s)\n" , pluginName.c_str() )
66   Возвращает nullptr
69 Вызывает DEBUG_REGISTRY( "Creating discovery plugin instance (%s)\n" , pluginName.c_str() )
74 Возвращает DiscoveryPluginRefPtr(itr->second(options))
```

<a id="sym-350134"></a>

## DiscoveryPluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/discoveryPluginRegistry.cpp, строка 78 · function

```
DiscoveryPluginRegistry & DiscoveryPluginRegistry::GetInstance()
```

Границы Ctags · строки 78–81

```
80 Возвращает TfSingleton<DiscoveryPluginRegistry>::GetInstance()
```

<a id="sym-350135"></a>

## __anonda1eeee50111::_StartsWithValidIdChar

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 31 · function

```
bool __anonda1eeee50111::_StartsWithValidIdChar(const std::string & str)
```

AST · строки 31–43

```
33 Если (str.empty())
35   Возвращает false
38 Объявляет — const char c = str.front();
40 Возвращает (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_'
```

<a id="sym-350136"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 47 · prototype

```
ExtAssetDefinition::ExtAssetDefinition()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350137"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 49 · function

```
ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier)
```

AST · строки 49–60

```
53 Инициализирует — : ExtAssetDefinition( name, version, identifier, /*customUniqueId*/ std::string{}, /*metadata*/ std::nullopt)
59 Пустое тело функции.
```

<a id="sym-350138"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 62 · function

```
ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId)
```

AST · строки 62–74

```
67 Инициализирует — : ExtAssetDefinition( name, version, identifier, customUniqueId, /*metadata*/ std::nullopt)
73 Пустое тело функции.
```

<a id="sym-350139"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 76 · function

```
ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const pxr::VtDictionary & metadata)
```

AST · строки 76–88

```
81 Инициализирует — : ExtAssetDefinition( name, version, identifier, /*customUniqueId*/ std::string{}, metadata)
87 Пустое тело функции.
```

<a id="sym-350140"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 90 · function

```
ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId,const pxr::VtDictionary & metadata)
```

AST · строки 90–103

```
96 Инициализирует — : ExtAssetDefinition( name, version, identifier, customUniqueId, std::optional<VtDictionary>{metadata})
102 Пустое тело функции.
```

<a id="sym-350141"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 106 · function

```
ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId,const std::optional<pxr::VtDictionary> & metadata)
```

AST · строки 106–149

```
112 Инициализирует — : _name(name) , _version(version) , _identifier(identifier) , _uniqueId(customUniqueId.empty() ? _UniqueId{ _DefaultUniqueId{ MakeDefaultUniqueId(name, version) } } : _UniqueId{ _CustomUniqueId{ customUniqueId } }) , _metadata(metadata)
122 Если (!_identifier.GetResolvedPath().empty())
124   Вызывает _identifier.SetResolvedPath( pxr::TfNormPath(_identifier.GetResolvedPath()) )
131   Если (pxr::TfStringStartsWith(_identifier.GetAuthoredPath(), "."))
133     Вызывает _identifier.SetAuthoredPath(_identifier.GetResolvedPath())
137 Вызывает DEBUG_ASSET("Constructing %s ExtAssetDefinition ...\n" ".. name: %s\n" ".. version: %s\n" ".. identifier: (authoredPath=%s, resolvedPath=%s)\n" ".. uniqueId: %s\n" , HasCustomUniqueId() ? "custom" : "default" , GetName().c_str() , GetVersion().c_str() , GetIdentifier().GetAuthoredPath().c_str() , GetIdentifier().GetResolvedPath().c_str() , GetUniqueId().c_str() )
```

<a id="sym-350142"></a>

## ExtAssetDefinition::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 152 · function

```
bool ExtAssetDefinition::operator ==(const ExtAssetDefinition & rhs) const
```

AST · строки 152–155

```
154 Возвращает GetUniqueId() == rhs.GetUniqueId()
```

<a id="sym-350143"></a>

## ExtAssetDefinition::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 158 · function

```
bool ExtAssetDefinition::operator !=(const ExtAssetDefinition & rhs) const
```

AST · строки 158–161

```
160 Возвращает !(*this == rhs)
```

<a id="sym-350144"></a>

## ExtAssetDefinition::operator <

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 164 · function

```
bool ExtAssetDefinition::operator <(const ExtAssetDefinition & rhs) const
```

AST · строки 164–167

```
166 Возвращает GetUniqueId() < rhs.GetUniqueId()
```

<a id="sym-350145"></a>

## ExtAssetDefinition::GetName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 170 · function

```
const std::string & ExtAssetDefinition::GetName() const
```

AST · строки 170–173

```
172 Возвращает _name
```

<a id="sym-350146"></a>

## ExtAssetDefinition::GetVersion

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 176 · function

```
const std::string & ExtAssetDefinition::GetVersion() const
```

AST · строки 176–179

```
178 Возвращает _version
```

<a id="sym-350147"></a>

## ExtAssetDefinition::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 182 · function

```
const pxr::SdfAssetPath & ExtAssetDefinition::GetIdentifier() const
```

AST · строки 182–185

```
184 Возвращает _identifier
```

<a id="sym-350148"></a>

## ExtAssetDefinition::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 188 · function

```
const std::string & ExtAssetDefinition::GetUniqueId() const
```

AST · строки 188–194

```
190 Возвращает std::visit( [](const auto& id) -> const std::string& { return id.value; }, _uniqueId)
```

<a id="sym-350149"></a>

## ExtAssetDefinition::GetUniqueId::__anonda1eeee50202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 191 · function

```
const std::string & ExtAssetDefinition::GetUniqueId::__anonda1eeee50202(const auto& id)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — []
192 Возвращает id.value
```

<a id="sym-350150"></a>

## ExtAssetDefinition::HasMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 197 · function

```
bool ExtAssetDefinition::HasMetadata() const
```

Результат определяет оператор != для левого операнда _metadata и правого операнда std::nullopt.

AST · строки 197–200

```
199 Возвращает _metadata != std::nullopt
```

<a id="sym-350151"></a>

## ExtAssetDefinition::HasCustomUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 203 · function

```
bool ExtAssetDefinition::HasCustomUniqueId() const
```

AST · строки 203–206

```
205 Возвращает std::holds_alternative<_CustomUniqueId>(_uniqueId)
```

<a id="sym-350152"></a>

## ExtAssetDefinition::GetMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 209 · function

```
const std::optional<pxr::VtDictionary> & ExtAssetDefinition::GetMetadata() const
```

AST · строки 209–212

```
211 Возвращает _metadata
```

<a id="sym-350153"></a>

## ExtAssetDefinition::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 215 · function

```
bool ExtAssetDefinition::IsValid(std::string * reason) const
```

AST · строки 215–275

```
224 Объявляет — const std::string& uid = GetUniqueId();
226 Если (!_StartsWithValidIdChar(uid))
228   Если (reason)
230     Записывает в *reason значение "unique identifier must start with an ascii alpha " "character or an underscore"
233   Возвращает false
236 Если (!_name.empty() && !_identifier.GetAuthoredPath().empty() && !_identifier.GetResolvedPath().empty())
240   Возвращает true
243 Если (reason)
245   Объявляет — std::string result;
247   Если (_name.empty())
249     Обновляет result операцией += с "asset name cannot be empty"
252   Если (_identifier.GetAuthoredPath().empty())
254     Если (!result.empty())
256       Обновляет result операцией += с ", "
258     Обновляет result операцией += с "asset identifier cannot have an empty authored path"
261   Если (_identifier.GetResolvedPath().empty())
263     Если (!result.empty())
265       Обновляет result операцией += с ", "
267     Обновляет result операцией += с "asset identifier cannot have an empty resolved path"
270   Обновляет result операцией += с "."
271   Записывает в *reason значение std::move(result)
274 Возвращает false
```

<a id="sym-350154"></a>

## ExtAssetDefinition::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 277 · function

```
ExtAssetDefinition::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–280

```
279 Возвращает IsValid()
```

<a id="sym-350155"></a>

## ExtAssetDefinition::MakeDefaultUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 284 · function

```
std::string ExtAssetDefinition::MakeDefaultUniqueId(const std::string & name,const std::string & version)
```

AST · строки 284–299

```
288 Объявляет — std::string uid = version.empty() ? name : name + "_v" + version;
293 Если (!_StartsWithValidIdChar(uid))
295   Вызывает uid.insert(uid.begin(), '_')
298 Возвращает uid
```

<a id="sym-350156"></a>

## ExtAssetDefinition::HasSameFields

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 303 · function

```
bool ExtAssetDefinition::HasSameFields(const ExtAssetDefinition & defn1,const ExtAssetDefinition & defn2)
```

AST · строки 303–333

```
308 Объявляет — auto _MetadataIsSame = [&defn1, &defn2]() -> bool { static const pxr::VtDictionary empty; const std::optional<pxr::VtDictionary>& a = defn1.GetMetadata(); const std::optional<pxr::VtDictionary>& b = defn2.GetMetadata(); const pxr::VtDictionary& da = a ? *a : empty; const pxr::VtDictionary& db = b ? *b : empty; return da == db; };
317 Объявляет — auto _IdentifierIsSame = [&defn1, &defn2]() -> bool { // Only compare the authored path, not the evaluated or resolved paths, // since an asset resolver may be intentionally pointing at files in // different filesystem locations. return defn1.GetIdentifier().GetAuthoredPath() == defn2.GetIdentifier().GetAuthoredPath(); };
327 Возвращает defn1.GetName() == defn2.GetName() && defn1.GetVersion() == defn2.GetVersion() && _IdentifierIsSame() && defn1.GetUniqueId() == defn2.GetUniqueId() && _MetadataIsSame()
```

<a id="sym-350157"></a>

## ExtAssetDefinition::HasSameFields::__anonda1eeee50302

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 308 · function

```
bool ExtAssetDefinition::HasSameFields::__anonda1eeee50302()
```

Лямбда AST · строки 308–315

```
308 Захват лямбды — [&defn1, &defn2]
309 Объявляет — static const pxr::VtDictionary empty;
310 Объявляет — const std::optional<pxr::VtDictionary>& a = defn1.GetMetadata();
311 Объявляет — const std::optional<pxr::VtDictionary>& b = defn2.GetMetadata();
312 Объявляет — const pxr::VtDictionary& da = a ? *a : empty;
313 Объявляет — const pxr::VtDictionary& db = b ? *b : empty;
314 Возвращает da == db
```

<a id="sym-350158"></a>

## ExtAssetDefinition::HasSameFields::__anonda1eeee50402

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/extAssetDefinition.cpp, строка 318 · function

```
bool ExtAssetDefinition::HasSameFields::__anonda1eeee50402()
```

Лямбда AST · строки 318–325

```
317 Захват лямбды — [&defn1, &defn2]
322 Возвращает defn1.GetIdentifier().GetAuthoredPath() == defn2.GetIdentifier().GetAuthoredPath()
```

<a id="sym-350159"></a>

## _ContentPathWritesAreEnabled

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 39 · function

```
PXR_NAMESPACE_USING_DIRECTIVE PREGEN_NAMESPACE_OPEN_SCOPE bool _ContentPathWritesAreEnabled()
```

AST · строки 39–53

```
41 Объявляет — static const bool enabled = []() { const std::string value = pxr::ArchGetEnv("USDPREGEN_STORE_CONTENT_PATHS"); if (value.empty()) { return true; // default = "1" } return value != "0"; // anything except "0" = true }();
52 Возвращает enabled
```

<a id="sym-350160"></a>

## _ContentPathWritesAreEnabled::__anonf8c9dfba0102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 42 · function

```
_ContentPathWritesAreEnabled::__anonf8c9dfba0102()
```

Лямбда AST · строки 42–50

```
41 Захват лямбды — []
43 Объявляет — const std::string value = pxr::ArchGetEnv("USDPREGEN_STORE_CONTENT_PATHS");
44 Если (value.empty())
46   Возвращает true
49 Возвращает value != "0"
```

<a id="sym-350161"></a>

## internal::ItemScope::ItemScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 58 · function

```
internal::ItemScope::ItemScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const Item * owner)
```

AST · строки 58–90

```
63 Инициализирует — : _handle(handle) , _path(path) , _parent(parent) , _owner(owner)
68 Вызывает TF_AXIOM(_owner)
70 Записывает в _opinionDepth значение _owner->GetDepth()
72 Если (const Item* itemParent = _owner->GetParentItem())
74   Объявляет — const ItemScope* parentScope = itemParent->GetCurrentScope();
75   Вызывает TF_AXIOM(parentScope)
76   Записывает в _consumerDepth значение parentScope->_consumerDepth
79 Вызывает DEBUG_ITEM( "Constructed new item scope ...\n" ".. owning asset uid: %s\n" ".. owning path: %s\n" ".. scope path: %s\n" ".. consumer depth: %d\n" , _owner->GetUniqueId().c_str() , _owner->GetPath().GetText() , _path.GetText() , _consumerDepth )
```

<a id="sym-350162"></a>

## internal::ItemScope::ItemScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 92 · function

```
internal::ItemScope::ItemScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const PrimPermutationRefPtr & perm,bool consumesDescendants)
```

AST · строки 92–133

```
98 Инициализирует — : _handle(handle) , _path(path) , _parent(parent) , _perm(perm)
103 Вызывает TF_AXIOM(_parent)
105 Записывает в _owner значение _parent->_owner
106 Записывает в _opinionDepth значение _owner->GetDepth()
108 Объявляет — const types::int32 parentConsumerDepth = _parent->_consumerDepth;
109 Если (consumesDescendants && parentConsumerDepth == types::InvalidIndex)
112   Записывает в _consumerDepth значение _owner->GetDepth()
114 Иначе
117   Записывает в _consumerDepth значение parentConsumerDepth
120 Вызывает DEBUG_ITEM( "Constructed new permutation scope ...\n" ".. owning asset uid: %s\n" ".. owning path: %s\n" ".. scope path: %s\n" ".. consumes descendents: %d\n" ".. consumer depth: %d\n" , _owner->GetUniqueId().c_str() , _owner->GetPath().GetText() , _path.GetText() , consumesDescendants , _consumerDepth )
```

<a id="sym-350163"></a>

## internal::ItemScope::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 136 · function

```
const pxr::SdfPath & internal::ItemScope::GetPath() const
```

AST · строки 136–139

```
138 Возвращает _path
```

<a id="sym-350164"></a>

## internal::ItemScope::GetHandle

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 142 · function

```
ScopeHandle internal::ItemScope::GetHandle() const
```

AST · строки 142–145

```
144 Возвращает _handle
```

<a id="sym-350165"></a>

## internal::ItemScope::GetParent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 148 · function

```
const ItemScope * internal::ItemScope::GetParent() const
```

AST · строки 148–151

```
150 Возвращает _parent
```

<a id="sym-350166"></a>

## internal::ItemScope::GetConsumerDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 154 · function

```
types::int32 internal::ItemScope::GetConsumerDepth() const
```

AST · строки 154–157

```
156 Возвращает _consumerDepth
```

<a id="sym-350167"></a>

## internal::ItemScope::GetOpinionDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 160 · function

```
types::int32 internal::ItemScope::GetOpinionDepth() const
```

AST · строки 160–163

```
162 Возвращает _opinionDepth
```

<a id="sym-350168"></a>

## internal::ItemScope::AddContent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 166 · function

```
bool internal::ItemScope::AddContent(const pxr::TfToken & category,const pxr::SdfPath & path)
```

AST · строки 166–189

```
168 Вызывает TF_VERIFY(!category.IsEmpty())
173 Объявляет — auto [itr, inserted] = _contentCountsByCategory.try_emplace(category, 0);
174 Если (inserted && !pxr::SdfPath::IsValidIdentifier(category))
176   Возвращает false
180 Операция — ++itr->second
183 Если (_ContentPathWritesAreEnabled())
185   Вызывает _contentPathsByCategory[category].push_back(path)
188 Возвращает true
```

<a id="sym-350169"></a>

## internal::ItemScope::HasContent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 192 · function

```
bool internal::ItemScope::HasContent() const
```

AST · строки 192–195

```
194 Возвращает !_contentCountsByCategory.empty()
```

<a id="sym-350170"></a>

## internal::ItemScope::GetContentCategoryNames

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 198 · function

```
pxr::TfTokenVector internal::ItemScope::GetContentCategoryNames() const
```

AST · строки 198–209

```
200 Объявляет — pxr::TfTokenVector result;
202 Вызывает result.reserve(_contentCountsByCategory.size())
203 Перебор — for (const auto& [category, _] : _contentCountsByCategory)
205   Вызывает result.push_back(category)
208 Возвращает result
```

<a id="sym-350171"></a>

## internal::ItemScope::GetCategoryView

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 212 · function

```
ItemScope::CategoryView internal::ItemScope::GetCategoryView(const pxr::TfToken & category) const
```

AST · строки 212–232

```
215 Объявляет — auto countItr = _contentCountsByCategory.find(category);
216 Если (!TF_VERIFY(countItr != _contentCountsByCategory.end()))
218   Объявляет — static const pxr::SdfPathVector emptyPaths;
219   Возвращает { 0, emptyPaths }
223 Объявляет — auto pathsItr = _contentPathsByCategory.find(category);
224 Если (pathsItr != _contentPathsByCategory.end())
226   Возвращает { countItr->second, pathsItr->second }
229 Объявляет — static const pxr::SdfPathVector emptyPaths;
231 Возвращает { countItr->second, emptyPaths }
```

<a id="sym-350172"></a>

## internal::ItemScope::AddOverridePathIfNeeded

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 235 · function

```
bool internal::ItemScope::AddOverridePathIfNeeded(const pxr::SdfPath & path,types::int32 depth)
```

AST · строки 235–271

```
237 Если (!TF_VERIFY(depth > types::InvalidIndex))
239   Возвращает false
242 Если (!TF_VERIFY(path.IsPropertyPath()))
244   Возвращает false
247 Если (depth < _opinionDepth)
249   Вызывает DEBUG_ITEM( "Reducing opinion depth for scope <%s> from (%d) to (%d) " "due to override first encountered via property <%s>\n" , _path.GetText() , _opinionDepth , depth , path.GetText() )
258   Записывает в _opinionDepth значение depth
263 Если (depth < _owner->GetDepth())
265   Вызывает _unencapsulatedPropertyPaths.push_back(path)
266   Вызывает _unencapsulatedPropertyDepths.push_back(depth)
267   Возвращает true
270 Возвращает false
```

<a id="sym-350173"></a>

## internal::ItemScope::GetOverridePaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 274 · function

```
TfSpan<const pxr::SdfPath> internal::ItemScope::GetOverridePaths() const
```

Возвращает результат TfMakeConstSpan с аргументами _unencapsulatedPropertyPaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает TfMakeConstSpan(_unencapsulatedPropertyPaths)
```

<a id="sym-350174"></a>

## internal::ItemScope::HasDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 280 · function

```
bool internal::ItemScope::HasDependencies() const
```

AST · строки 280–283

```
282 Возвращает !_dependsOn.empty()
```

<a id="sym-350175"></a>

## internal::ItemScope::AddDependency

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 286 · function

```
bool internal::ItemScope::AddDependency(const pxr::SdfPath & path)
```

AST · строки 286–290

```
288 Объявляет — auto [itr, inserted] = _dependsOn.insert(path);
289 Возвращает inserted
```

<a id="sym-350176"></a>

## internal::ItemScope::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 293 · function

```
const pxr::SdfPathSet & internal::ItemScope::GetDependencies() const
```

AST · строки 293–296

```
295 Возвращает _dependsOn
```

<a id="sym-350177"></a>

## internal::ItemScope::AddDescendantDefinitionScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 299 · function

```
bool internal::ItemScope::AddDescendantDefinitionScenePath(const pxr::SdfPath & path,const bool isEncapsulated)
```

AST · строки 299–314

```
303 Если (TF_VERIFY(path.IsPrimPath()))
305   Объявляет — pxr::SdfPathSet& pathSet = isEncapsulated ? _encapsulatedDefinitionScenePaths : _unencapsulatedDefinitionScenePaths;
309   Объявляет — auto [_, inserted] = pathSet.insert(path);
310   Возвращает inserted
313 Возвращает false
```

<a id="sym-350178"></a>

## internal::ItemScope::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 317 · function

```
const pxr::SdfPathSet & internal::ItemScope::GetEncapsulatedDefinitionPaths() const
```

AST · строки 317–320

```
319 Возвращает _encapsulatedDefinitionScenePaths
```

<a id="sym-350179"></a>

## internal::ItemScope::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 323 · function

```
const pxr::SdfPathSet & internal::ItemScope::GetUnencapsulatedDefinitionPaths() const
```

AST · строки 323–326

```
325 Возвращает _unencapsulatedDefinitionScenePaths
```

<a id="sym-350180"></a>

## internal::ItemScope::GetPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 329 · function

```
std::shared_ptr<const PrimPermutation> internal::ItemScope::GetPermutation() const
```

AST · строки 329–332

```
331 Возвращает _perm
```

<a id="sym-350181"></a>

## internal::Item::Item

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 334 · function

```
internal::Item::Item(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn,const ScopeHandle & handle,Item * parent,const std::optional<pxr::SdfPathSet> & candidateOverridePaths)
```

AST · строки 334–374

```
340 Инициализирует — : _path(prim.GetPath()) , _parent(parent)
343 Вызывает TF_AXIOM(assetDefn)
345 Объявляет — const std::string& uid = assetDefn->GetUniqueId();
346 Если (_parent)
348   Записывает в _depth значение 1 + _parent->GetDepth()
350   Вызывает DEBUG_ITEM( "Constructed new item ...\n" ".. asset uid: %s\n" ".. scene path: %s\n" ".. parent uid: %s\n" ".. parent consumer depth: %d\n" , uid.c_str() , _path.GetText() , _parent->GetUniqueId().c_str() , _parent->GetCurrentScope()->GetConsumerDepth() )
362 Иначе
364   Вызывает DEBUG_ITEM( "Constructed root item ...\n" ".. asset uid: %s\n" ".. scene path: %s\n" , uid.c_str() , _path.GetText() )
373 Вызывает UpdateAssetDefinition(prim, assetDefn, handle, candidateOverridePaths)
```

<a id="sym-350182"></a>

## internal::Item::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 377 · function

```
const pxr::SdfPath & internal::Item::GetPath() const
```

AST · строки 377–380

```
379 Возвращает _path
```

<a id="sym-350183"></a>

## internal::Item::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 383 · function

```
const ExtAssetDefinition * internal::Item::GetDefinition() const
```

AST · строки 383–386

```
385 Возвращает _ctx->assetDefn
```

<a id="sym-350184"></a>

## internal::Item::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 389 · function

```
const std::string & internal::Item::GetUniqueId() const
```

Возвращает результат _ctx->assetDefn->GetUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает _ctx->assetDefn->GetUniqueId()
```

<a id="sym-350185"></a>

## internal::Item::GetDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 395 · function

```
types::int32 internal::Item::GetDepth() const
```

AST · строки 395–398

```
397 Возвращает _depth
```

<a id="sym-350186"></a>

## internal::Item::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 401 · function

```
const pxr::SdfAssetPath & internal::Item::GetIdentifier() const
```

Возвращает результат _ctx->assetDefn->GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает _ctx->assetDefn->GetIdentifier()
```

<a id="sym-350187"></a>

## internal::Item::GetDefaultPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 407 · function

```
const TfToken & internal::Item::GetDefaultPrim() const
```

AST · строки 407–410

```
409 Возвращает _ctx->defaultPrim
```

<a id="sym-350188"></a>

## internal::Item::GetPathAtIntroduction

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 413 · function

```
const pxr::SdfPath & internal::Item::GetPathAtIntroduction() const
```

AST · строки 413–416

```
415 Возвращает _ctx->pathAtIntroduction
```

<a id="sym-350189"></a>

## internal::Item::GetParentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 419 · function

```
Item * internal::Item::GetParentItem()
```

AST · строки 419–422

```
421 Возвращает _parent
```

<a id="sym-350190"></a>

## internal::Item::GetParentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 425 · function

```
const Item * internal::Item::GetParentItem() const
```

AST · строки 425–428

```
427 Возвращает _parent
```

<a id="sym-350191"></a>

## internal::Item::ContainsPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 431 · function

```
bool internal::Item::ContainsPermutations() const
```

AST · строки 431–434

```
433 Возвращает _scopes->size() > 1
```

<a id="sym-350192"></a>

## internal::Item::GetOverrideDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 437 · function

```
types::int32 internal::Item::GetOverrideDepth() const
```

AST · строки 437–441

```
439 Вызывает TF_AXIOM(!_scopes->empty())
440 Возвращает _scopes->back()->GetOpinionDepth()
```

<a id="sym-350193"></a>

## internal::Item::PushScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 444 · function

```
ItemScope * internal::Item::PushScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const PrimPermutationRefPtr & perm,bool consumesDescendants)
```

AST · строки 444–456

```
451 Вызывает _scopes->push_back( std::make_unique<ItemScope>(handle, path, parent, perm, consumesDescendants) )
455 Возвращает _scopes->back().get()
```

<a id="sym-350194"></a>

## internal::Item::PopScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 459 · function

```
void internal::Item::PopScope()
```

AST · строки 459–463

```
461 Вызывает TF_AXIOM(!_scopes->empty())
462 Вызывает _scopes->pop_back()
```

<a id="sym-350195"></a>

## internal::Item::GetCurrentScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 466 · function

```
ItemScope * internal::Item::GetCurrentScope()
```

AST · строки 466–469

```
468 Возвращает _scopes->empty() ? nullptr : _scopes->back().get()
```

<a id="sym-350196"></a>

## internal::Item::GetCurrentScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 472 · function

```
const ItemScope * internal::Item::GetCurrentScope() const
```

AST · строки 472–475

```
474 Возвращает _scopes->empty() ? nullptr : _scopes->back().get()
```

<a id="sym-350197"></a>

## internal::Item::GetPrimScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 478 · function

```
ItemScope * internal::Item::GetPrimScope()
```

AST · строки 478–481

```
480 Возвращает _scopes->empty() ? nullptr : _scopes->at(0).get()
```

<a id="sym-350198"></a>

## internal::Item::GetPrimScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 484 · function

```
const ItemScope * internal::Item::GetPrimScope() const
```

AST · строки 484–487

```
486 Возвращает _scopes->empty() ? nullptr : _scopes->at(0).get()
```

<a id="sym-350199"></a>

## internal::Item::IsRootItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 490 · function

```
bool internal::Item::IsRootItem() const
```

Результат определяет оператор == для левого операнда _parent и правого операнда nullptr.

AST · строки 490–493

```
492 Возвращает _parent == nullptr
```

<a id="sym-350200"></a>

## internal::Item::NumScopes

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 496 · function

```
size_t internal::Item::NumScopes() const
```

Возвращает результат _scopes->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает _scopes->size()
```

<a id="sym-350201"></a>

## internal::Item::GetScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 502 · function

```
ItemScope * internal::Item::GetScope(size_t idx)
```

AST · строки 502–509

```
504 Если (TF_VERIFY(idx < _scopes->size()))
506   Возвращает _scopes->at(idx).get()
508 Возвращает nullptr
```

<a id="sym-350202"></a>

## internal::Item::GetScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 512 · function

```
const ItemScope * internal::Item::GetScope(size_t idx) const
```

AST · строки 512–519

```
514 Если (TF_VERIFY(idx < _scopes->size()))
516   Возвращает _scopes->at(idx).get()
518 Возвращает nullptr
```

<a id="sym-350203"></a>

## internal::Item::UpdateAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 522 · function

```
void internal::Item::UpdateAssetDefinition(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn,const ScopeHandle & handle,const std::optional<pxr::SdfPathSet> & candidateOverridePaths)
```

AST · строки 522–544

```
528 Вызывает TF_AXIOM(assetDefn)
530 Записывает в _ctx значение std::make_unique<_Context>()
531 Записывает в _ctx->assetDefn значение assetDefn
532 Записывает в _ctx->candidateOverridePaths значение candidateOverridePaths
534 Вызывает util::GetIntroPathAndDefaultPrim( prim, assetDefn->GetIdentifier(), &_ctx->pathAtIntroduction, &_ctx->defaultPrim)
540 Записывает в _scopes значение &_ctx->scopes
541 Вызывает _scopes->push_back( std::make_unique<ItemScope>(handle, _path, nullptr, this) )
```

<a id="sym-350204"></a>

## internal::Item::ShouldCollectOverridesForPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.cpp, строка 547 · function

```
bool internal::Item::ShouldCollectOverridesForPrim(const pxr::SdfPath & path) const
```

AST · строки 547–564

```
549 Объявляет — const std::optional<pxr::SdfPathSet>& paths = _ctx->candidateOverridePaths;
552 Если (!paths)
554   Возвращает true
558 Если (paths->empty())
560   Возвращает false
563 Возвращает static_cast<bool>(paths->count(path))
```

<a id="sym-350205"></a>

## internal::ItemScope::ItemScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 93 · prototype

```
internal::ItemScope::ItemScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const Item * owner)
```

[Разбор связанной реализации](symbols-0351.md#sym-350161)

Комментарий исходника

```
Construct the initial (root) scope for an Item.

This scope corresponds to the prim that introduced the asset
definition and represents the non-permutation scene description.
```

<a id="sym-350206"></a>

## internal::ItemScope::ItemScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 102 · prototype

```
internal::ItemScope::ItemScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const PrimPermutationRefPtr & perm,bool consumesDescendants)
```

[Разбор связанной реализации](symbols-0351.md#sym-350162)

Комментарий исходника

```
Construct a permutation scope.

Permutation scopes represent additional composition contexts
created by permutation operations (variants, inherits, etc.).
```

<a id="sym-350207"></a>

## internal::ItemScope::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 116 · prototype

```
const pxr::SdfPath & internal::ItemScope::GetPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350163)

Комментарий исходника

```
Returns the scene path associated with this scope.
```

<a id="sym-350208"></a>

## internal::ItemScope::GetHandle

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 119 · prototype

```
ScopeHandle internal::ItemScope::GetHandle() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350164)

Комментарий исходника

```
Returns the Sdf spec handle representing the scope.
```

<a id="sym-350209"></a>

## internal::ItemScope::GetParent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 122 · prototype

```
const ItemScope * internal::ItemScope::GetParent() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350165)

Комментарий исходника

```
Returns the parent scope.
```

<a id="sym-350210"></a>

## internal::ItemScope::GetConsumerDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 126 · prototype

```
types::int32 internal::ItemScope::GetConsumerDepth() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350166)

Комментарий исходника

```
Returns the depth of the ancestor asset that consumes descendant
targets originating in this scope.
```

<a id="sym-350211"></a>

## internal::ItemScope::GetOpinionDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 129 · prototype

```
types::int32 internal::ItemScope::GetOpinionDepth() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350167)

Комментарий исходника

```
Returns the minimum depth at which overriding opinions were found.
```

<a id="sym-350212"></a>

## internal::ItemScope::AddContent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 132 · prototype

```
bool internal::ItemScope::AddContent(const pxr::TfToken & category,const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350168)

Комментарий исходника

```
Add content for the given category and path.
```

<a id="sym-350213"></a>

## internal::ItemScope::HasContent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 136 · prototype

```
bool internal::ItemScope::HasContent() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350169)

Комментарий исходника

```
Returns true if this scope holds content or false if the
scope is effectively a grouping of other scopes.
```

<a id="sym-350214"></a>

## internal::ItemScope::GetContentCategoryNames

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 139 · prototype

```
pxr::TfTokenVector internal::ItemScope::GetContentCategoryNames() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350170)

Комментарий исходника

```
Get all the content category names registered on this scope.
```

<a id="sym-350215"></a>

## internal::ItemScope::GetCategoryView

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 142 · prototype

```
CategoryView internal::ItemScope::GetCategoryView(const pxr::TfToken & category) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350171)

Комментарий исходника

```
Get the count and (optional) paths for the given category.
```

<a id="sym-350216"></a>

## internal::ItemScope::AddOverridePathIfNeeded

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 147 · prototype

```
bool internal::ItemScope::AddOverridePathIfNeeded(const pxr::SdfPath & path,types::int32 depth)
```

[Разбор связанной реализации](symbols-0351.md#sym-350172)

Комментарий исходника

```
Add the given property as an override path - if the property at the
given depth is less than the scopes depth, add the property path to the
list of overrides for this scope.
```

<a id="sym-350217"></a>

## internal::ItemScope::GetOverridePaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 150 · prototype

```
pxr::TfSpan<const pxr::SdfPath> internal::ItemScope::GetOverridePaths() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350173)

Комментарий исходника

```
Returns paths whose opinions override ancestor assets.
```

<a id="sym-350218"></a>

## internal::ItemScope::HasDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 153 · prototype

```
bool internal::ItemScope::HasDependencies() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350174)

Комментарий исходника

```
Returns true if this scope has one or more dependencies.
```

<a id="sym-350219"></a>

## internal::ItemScope::AddDependency

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 156 · prototype

```
bool internal::ItemScope::AddDependency(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350175)

Комментарий исходника

```
Add a dependency to this scope.
```

<a id="sym-350220"></a>

## internal::ItemScope::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 159 · prototype

```
const pxr::SdfPathSet & internal::ItemScope::GetDependencies() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350176)

Комментарий исходника

```
Get all dependencies for this scope.
```

<a id="sym-350221"></a>

## internal::ItemScope::AddDescendantDefinitionScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 164 · prototype

```
bool internal::ItemScope::AddDescendantDefinitionScenePath(const pxr::SdfPath & path,bool isEncapsulated)
```

[Разбор связанной реализации](symbols-0351.md#sym-350177)

Комментарий исходника

```
Adds an encapsulated/unencapsulated descendant scene path to the current
scope. The scene path provided should represent the location of an asset
definition.
```

<a id="sym-350222"></a>

## internal::ItemScope::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 168 · prototype

```
const pxr::SdfPathSet & internal::ItemScope::GetEncapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350178)

Комментарий исходника

```
Get the encapsulated definition paths.
```

<a id="sym-350223"></a>

## internal::ItemScope::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 171 · prototype

```
const pxr::SdfPathSet & internal::ItemScope::GetUnencapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350179)

Комментарий исходника

```
Get the unencapsulated definition paths.
```

<a id="sym-350224"></a>

## internal::ItemScope::GetPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 174 · prototype

```
PrimPermutationConstRefPtr internal::ItemScope::GetPermutation() const
```

Комментарий исходника

```
Returns the permutation associated with this scope, if any.
```

<a id="sym-350225"></a>

## internal::Item::Item

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 265 · prototype

```
internal::Item::Item(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn,const ScopeHandle & handle,Item * parent,const std::optional<pxr::SdfPathSet> & candidateOverridePaths)
```

[Разбор связанной реализации](symbols-0351.md#sym-350181)

<a id="sym-350226"></a>

## internal::Item::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 272 · prototype

```
const pxr::SdfPath & internal::Item::GetPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350182)

Комментарий исходника

```
Returns the scene path for the prim that introduced this item.
```

<a id="sym-350227"></a>

## internal::Item::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 275 · prototype

```
const ExtAssetDefinition * internal::Item::GetDefinition() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350183)

Комментарий исходника

```
Returns the asset definition for this item.
```

<a id="sym-350228"></a>

## internal::Item::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 278 · prototype

```
const std::string & internal::Item::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350184)

Комментарий исходника

```
Returns the unique identifier of the active asset definition.
```

<a id="sym-350229"></a>

## internal::Item::GetDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 281 · prototype

```
types::int32 internal::Item::GetDepth() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350185)

Комментарий исходника

```
Returns the depth of this item within the asset hierarchy.
```

<a id="sym-350230"></a>

## internal::Item::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 283 · prototype

```
const pxr::SdfAssetPath & internal::Item::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350186)

<a id="sym-350231"></a>

## internal::Item::GetDefaultPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 285 · prototype

```
const pxr::TfToken & internal::Item::GetDefaultPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-350232"></a>

## internal::Item::GetPathAtIntroduction

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 287 · prototype

```
const pxr::SdfPath & internal::Item::GetPathAtIntroduction() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350188)

<a id="sym-350233"></a>

## internal::Item::ContainsPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 289 · prototype

```
bool internal::Item::ContainsPermutations() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350191)

<a id="sym-350234"></a>

## internal::Item::GetOverrideDepth

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 291 · prototype

```
types::int32 internal::Item::GetOverrideDepth() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350192)

<a id="sym-350235"></a>

## internal::Item::PushScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 293 · prototype

```
ItemScope * internal::Item::PushScope(const ScopeHandle & handle,const pxr::SdfPath & path,const ItemScope * parent,const PrimPermutationRefPtr & perm,bool consumesDescendants)
```

[Разбор связанной реализации](symbols-0351.md#sym-350193)

<a id="sym-350236"></a>

## internal::Item::PopScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 299 · prototype

```
void internal::Item::PopScope()
```

[Разбор связанной реализации](symbols-0351.md#sym-350194)

<a id="sym-350237"></a>

## internal::Item::GetCurrentScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 301 · prototype

```
ItemScope * internal::Item::GetCurrentScope()
```

[Разбор связанной реализации](symbols-0351.md#sym-350195)

<a id="sym-350238"></a>

## internal::Item::GetCurrentScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 303 · prototype

```
const ItemScope * internal::Item::GetCurrentScope() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350196)

<a id="sym-350239"></a>

## internal::Item::GetParentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 305 · prototype

```
Item * internal::Item::GetParentItem()
```

[Разбор связанной реализации](symbols-0351.md#sym-350189)

<a id="sym-350240"></a>

## internal::Item::GetParentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 307 · prototype

```
const Item * internal::Item::GetParentItem() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350190)

<a id="sym-350241"></a>

## internal::Item::GetPrimScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 309 · prototype

```
ItemScope * internal::Item::GetPrimScope()
```

[Разбор связанной реализации](symbols-0351.md#sym-350197)

<a id="sym-350242"></a>

## internal::Item::GetPrimScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 311 · prototype

```
const ItemScope * internal::Item::GetPrimScope() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350198)

<a id="sym-350243"></a>

## internal::Item::IsRootItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 313 · prototype

```
bool internal::Item::IsRootItem() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350199)

<a id="sym-350244"></a>

## internal::Item::NumScopes

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 315 · prototype

```
std::size_t internal::Item::NumScopes() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350200)

<a id="sym-350245"></a>

## internal::Item::GetScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 317 · prototype

```
ItemScope * internal::Item::GetScope(size_t idx)
```

[Разбор связанной реализации](symbols-0351.md#sym-350201)

<a id="sym-350246"></a>

## internal::Item::GetScope

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 319 · prototype

```
const ItemScope * internal::Item::GetScope(size_t idx) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350202)

<a id="sym-350247"></a>

## internal::Item::UpdateAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 322 · prototype

```
void internal::Item::UpdateAssetDefinition(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn,const ScopeHandle & handle,const std::optional<pxr::SdfPathSet> & candidateOverridePaths)
```

[Разбор связанной реализации](symbols-0351.md#sym-350203)

Комментарий исходника

```
Replace the active asset definition context.
```

<a id="sym-350248"></a>

## internal::Item::ShouldCollectOverridesForPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/item.h, строка 329 · prototype

```
bool internal::Item::ShouldCollectOverridesForPrim(const pxr::SdfPath & path) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350204)

Комментарий исходника

```
Returns true if the given path should be inspected for overrides.
```

<a id="sym-350249"></a>

## __anonb2e625760111::_ValueExtractor::GetObject

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 67 · function

```
std::optional<std::reference_wrapper<const pxr::JsObject>> __anonb2e625760111::_ValueExtractor::GetObject(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 67–82

```
69 Объявляет — auto it = obj.find(key);
70 Если (it == obj.end() || !it->second.IsObject())
72   Возвращает std::nullopt
75 Объявляет — const pxr::JsObject& value = it->second.GetJsObject();
76 Если (value.empty() && !emptyOk)
78   Возвращает std::nullopt
81 Возвращает std::cref(value)
```

<a id="sym-350250"></a>

## __anonb2e625760111::_ValueExtractor::GetString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 85 · function

```
std::optional<std::string> __anonb2e625760111::_ValueExtractor::GetString(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 85–100

```
87 Объявляет — auto it = obj.find(key);
88 Если (it == obj.end() || !it->second.IsString())
90   Возвращает std::nullopt
93 Объявляет — const std::string value = it->second.GetString();
94 Если (value.empty() && !emptyOk)
96   Возвращает std::nullopt
99 Возвращает value
```

<a id="sym-350251"></a>

## __anonb2e625760111::_ValueExtractor::GetInt

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 103 · function

```
std::optional<std::int32_t> __anonb2e625760111::_ValueExtractor::GetInt(const pxr::JsObject & obj,const char * key) const
```

AST · строки 103–140

```
105 Объявляет — auto it = obj.find(key);
106 Если (it == obj.end())
108   Возвращает std::nullopt
111 Объявляет — const pxr::JsValue& value = it->second;
113 Если (value.IsInt())
115   Возвращает value.GetInt()
118 Если (value.IsUInt64())
120   Объявляет — const std::uint64_t v = value.GetUInt64();
121   Если (v <= static_cast<std::uint64_t>(std::numeric_limits<std::int32_t>::max()))
123     Возвращает static_cast<std::int32_t>(v)
126   Возвращает std::nullopt
129 Если (value.Is<std::int64_t>())
131   Объявляет — const std::int64_t v = value.GetInt64();
132   Если (v >= std::numeric_limits<std::int32_t>::min() && v <= std::numeric_limits<std::int32_t>::max())
135     Возвращает static_cast<std::int32_t>(v)
139 Возвращает std::nullopt
```

<a id="sym-350252"></a>

## __anonb2e625760111::_ValueExtractor::GetArray

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 143 · function

```
std::optional<std::reference_wrapper<const pxr::JsArray>> __anonb2e625760111::_ValueExtractor::GetArray(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 143–158

```
145 Объявляет — auto it = obj.find(key);
146 Если (it == obj.end() || !it->second.IsArray())
148   Возвращает std::nullopt
151 Объявляет — const pxr::JsArray& value = it->second.GetJsArray();
152 Если (value.empty() && !emptyOk)
154   Возвращает std::nullopt
157 Возвращает std::cref(value)
```

<a id="sym-350253"></a>

## __anonb2e625760111::_ValueExtractor::RequireObject

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 161 · function

```
std::optional<std::reference_wrapper<const pxr::JsObject>> __anonb2e625760111::_ValueExtractor::RequireObject(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 161–169

```
163 Объявляет — auto value = GetObject(obj, key, emptyOk);
164 Если (!value)
166   Вызывает _Warn("expected object", key, emptyOk)
168 Возвращает value
```

<a id="sym-350254"></a>

## __anonb2e625760111::_ValueExtractor::RequireString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 172 · function

```
std::optional<std::string> __anonb2e625760111::_ValueExtractor::RequireString(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 172–180

```
174 Объявляет — auto value = GetString(obj, key, emptyOk);
175 Если (!value)
177   Вызывает _Warn("expected string", key, emptyOk)
179 Возвращает value
```

<a id="sym-350255"></a>

## __anonb2e625760111::_ValueExtractor::RequireInt

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 183 · function

```
std::optional<std::int32_t> __anonb2e625760111::_ValueExtractor::RequireInt(const pxr::JsObject & obj,const char * key) const
```

AST · строки 183–191

```
185 Объявляет — auto value = GetInt(obj, key);
186 Если (!value)
188   Вызывает _Warn("expected int", key, true)
190 Возвращает value
```

<a id="sym-350256"></a>

## __anonb2e625760111::_ValueExtractor::RequireArray

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 194 · function

```
std::optional<std::reference_wrapper<const pxr::JsArray>> __anonb2e625760111::_ValueExtractor::RequireArray(const pxr::JsObject & obj,const char * key,bool emptyOk=false) const
```

AST · строки 194–202

```
196 Объявляет — auto value = GetArray(obj, key, emptyOk);
197 Если (!value)
199   Вызывает _Warn("expected array", key, emptyOk)
201 Возвращает value
```

<a id="sym-350257"></a>

## __anonb2e625760111::_ValueExtractor::_Warn

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 205 · function

```
void __anonb2e625760111::_ValueExtractor::_Warn(const char * expectedType,const char * key,bool emptyOk) const
```

Передаёт управление TF_WARN с аргументами  "Failed to parse buffer - %s%s for key: %s" , expectedType , emptyOk ? "" : "non-empty " ,key . Сам вызов записан как отдельная инструкция.

AST · строки 205–213

```
207 Вызывает TF_WARN( "Failed to parse buffer - %s%s for key: %s" , expectedType , emptyOk ? "" : "non-empty " ,key )
```

<a id="sym-350258"></a>

## __anonb2e625760111::_ExtractTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 217 · function

```
TargetUid __anonb2e625760111::_ExtractTargetUid(const _ValueExtractor & extract,const pxr::JsObject & root)
```

AST · строки 217–233

```
219 Объявляет — const auto target = extract.RequireObject(root, "target");
220 Если (!target)
220   Возвращает {}
222 Объявляет — const auto uid = extract.RequireObject(target->get(), "uid");
223 Если (!uid)
223   Возвращает {}
225 Объявляет — const auto defnUid = extract.RequireString(uid->get(), "definition_uid");
226 Если (!defnUid)
226   Возвращает {}
229 Объявляет — const auto permUid = extract.RequireString(uid->get(), "permutation_uid", true);
230 Если (!permUid)
230   Возвращает {}
232 Возвращает TargetUid{ *defnUid, *permUid }
```

<a id="sym-350259"></a>

## __anonb2e625760111::_ExtractProduct

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 236 · function

```
std::optional<Product> __anonb2e625760111::_ExtractProduct(const _ValueExtractor & extract,const pxr::JsObject & obj)
```

AST · строки 236–262

```
238 Объявляет — Product product;
240 Объявляет — const auto upackagePath = extract.RequireString(obj, "upackage_path");
241 Если (!upackagePath)
241   Возвращает std::nullopt
242 Записывает в product.upackagePath значение *upackagePath
244 Объявляет — const auto uclass = extract.RequireString(obj, "uclass");
245 Если (!uclass)
245   Возвращает std::nullopt
246 Записывает в product.uclass значение *uclass
248 Объявляет — const auto unodeId = extract.RequireString(obj, "unode_id");
249 Если (!unodeId)
249   Возвращает std::nullopt
250 Записывает в product.unodeId значение *unodeId
253 Объявляет — const auto usdPrimType = extract.RequireString(obj, "usd_prim_type", true);
254 Если (!usdPrimType)
254   Возвращает std::nullopt
255 Записывает в product.usdPrimType значение *usdPrimType
257 Объявляет — const auto usdPrimPath = extract.RequireString(obj, "usd_prim_path", true);
258 Если (!usdPrimPath)
258   Возвращает std::nullopt
259 Записывает в product.usdPrimPath значение *usdPrimPath
261 Возвращает product
```

<a id="sym-350260"></a>

## __anonb2e625760111::_OpToJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 269 · function

```
pxr::JsObject __anonb2e625760111::_OpToJs(const PermutationOpRefPtr & op)
```

AST · строки 269–288

```
271 Объявляет — pxr::JsObject obj;
273 Объявляет — const SerializedOp serialized = ToSerializedOp(op);
274 Записывает в obj["type_name"] значение pxr::JsValue(serialized.typeName)
276 Объявляет — pxr::JsArray args;
277 Перебор — for (const SerializedOpArg& arg : serialized.args)
279   Объявляет — pxr::JsObject argObj;
280   Записывает в argObj["name"] значение pxr::JsValue(arg.name)
281   Записывает в argObj["type"] значение pxr::JsValue(arg.typeName)
282   Записывает в argObj["value"] значение pxr::JsValue(arg.value)
283   Вызывает args.push_back(argObj)
285 Записывает в obj["opargs"] значение args
287 Возвращает obj
```

<a id="sym-350261"></a>

## __anonb2e625760111::_OpFromJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 291 · function

```
PermutationOpRefPtr __anonb2e625760111::_OpFromJs(const _ValueExtractor & extract,const pxr::JsObject & obj)
```

AST · строки 291–327

```
293 Объявляет — const auto typeName = extract.RequireString(obj, "type_name");
294 Если (!typeName)
294   Возвращает nullptr
296 Объявляет — SerializedOp serialized;
297 Записывает в serialized.typeName значение *typeName
299 Если (const auto args = extract.GetArray(obj, "opargs", /*emptyOk*/true))
301   Перебор — for (const pxr::JsValue& argVal : args->get())
303     Если (!argVal.IsObject())
305       Переходит к следующей итерации — continue;
307     Объявляет — const pxr::JsObject& argObj = argVal.GetJsObject();
309     Объявляет — const auto argName = extract.RequireString(argObj, "name");
310     Если (!argName)
310       Переходит к следующей итерации — continue;
312     Объявляет — const auto argType = extract.RequireString(argObj, "type");
313     Если (!argType)
313       Переходит к следующей итерации — continue;
315     Объявляет — const auto argValue = extract.RequireString(argObj, "value", /*emptyOk*/true);
316     Если (!argValue)
316       Переходит к следующей итерации — continue;
318     Объявляет — SerializedOpArg arg;
319     Записывает в arg.name значение *argName
320     Записывает в arg.typeName значение *argType
321     Записывает в arg.value значение *argValue
322     Вызывает serialized.args.push_back(std::move(arg))
326 Возвращает FromSerializedOp(serialized)
```

<a id="sym-350262"></a>

## __anonb2e625760111::_DefinitionToJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 338 · function

```
pxr::JsObject __anonb2e625760111::_DefinitionToJs(const ExtAssetDefinition & defn,const TargetDefinitionEntry & info)
```

AST · строки 338–371

```
341 Объявляет — pxr::JsObject obj;
343 Записывает в obj["unique_id"] значение pxr::JsValue(defn.GetUniqueId())
344 Записывает в obj["name"] значение pxr::JsValue(defn.GetName())
345 Записывает в obj["version"] значение pxr::JsValue(defn.GetVersion())
347 Объявляет — pxr::JsObject identifier;
348 Записывает в identifier["authored"] значение pxr::JsValue(defn.GetIdentifier().GetAuthoredPath())
349 Записывает в identifier["resolved"] значение pxr::JsValue(defn.GetIdentifier().GetResolvedPath())
350 Записывает в obj["identifier"] значение identifier
352 Записывает в obj["has_custom_unique_id"] значение pxr::JsValue(defn.HasCustomUniqueId())
354 Объявляет — std::string metadataBlob;
355 Если (const std::optional<pxr::VtDictionary>& metadata = defn.GetMetadata())
357   Записывает в metadataBlob значение MetadataToUsdaBlob(*metadata)
359 Записывает в obj["metadata"] значение pxr::JsValue(metadataBlob)
361 Записывает в obj["scene_path"] значение pxr::JsValue(info.GetScenePath().GetString())
363 Объявляет — pxr::JsArray ops;
364 Перебор — for (const PermutationOpRefPtr& op : info.GetPermutationOps())
366   Вызывает ops.push_back(_OpToJs(op))
368 Записывает в obj["permutation_ops"] значение ops
370 Возвращает obj
```

<a id="sym-350263"></a>

## __anonb2e625760111::_DefinitionFromJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 384 · function

```
std::optional<_DecodedDefinition> __anonb2e625760111::_DefinitionFromJs(const _ValueExtractor & extract,const pxr::JsObject & obj)
```

AST · строки 384–466

```
386 Объявляет — const auto uniqueId = extract.RequireString(obj, "unique_id");
387 Если (!uniqueId)
387   Возвращает std::nullopt
389 Объявляет — const auto name = extract.RequireString(obj, "name", /*emptyOk*/true);
390 Если (!name)
390   Возвращает std::nullopt
392 Объявляет — const auto version = extract.RequireString(obj, "version", /*emptyOk*/true);
393 Если (!version)
393   Возвращает std::nullopt
395 Объявляет — const auto identifierObj = extract.RequireObject(obj, "identifier", /*emptyOk*/true);
397 Если (!identifierObj)
397   Возвращает std::nullopt
399 Объявляет — const auto authored = extract.RequireString(identifierObj->get(), "authored", /*emptyOk*/true);
401 Объявляет — const auto resolved = extract.RequireString(identifierObj->get(), "resolved", /*emptyOk*/true);
403 Если (!authored || !resolved)
403   Возвращает std::nullopt
405 Объявляет — const pxr::SdfAssetPath identifier{*authored, *resolved};
407 Объявляет — const auto metadataBlob = extract.RequireString(obj, "metadata", /*emptyOk*/true);
409 Если (!metadataBlob)
409   Возвращает std::nullopt
411 Объявляет — const std::optional<pxr::VtDictionary> metadata = UsdaBlobToMetadata(*metadataBlob);
413 Объявляет — bool hasCustomUniqueId = false;
414 Если (auto it = obj.find("has_custom_unique_id"); it != obj.end() && it->second.IsBool())
417   Записывает в hasCustomUniqueId значение it->second.GetBool()
420 Объявляет — const auto scenePathStr = extract.RequireString(obj, "scene_path");
421 Если (!scenePathStr)
421   Возвращает std::nullopt
422 Если (!pxr::SdfPath::IsValidPathString(*scenePathStr))
424   Вызывает TF_WARN("Invalid scene path string: %s", scenePathStr->c_str())
425   Возвращает std::nullopt
428 Объявляет — PermutationOpVector ops;
429 Если (const auto opsArr = extract.GetArray(obj, "permutation_ops", /*emptyOk*/true))
431   Перебор — for (const pxr::JsValue& opVal : opsArr->get())
433     Если (!opVal.IsObject())
435       Переходит к следующей итерации — continue;
437     Если (PermutationOpRefPtr op = _OpFromJs(extract, opVal.GetJsObject()))
439       Вызывает ops.push_back(std::move(op))
448 Объявляет — auto buildDefn = [&]() -> ExtAssetDefinition { if (hasCustomUniqueId) { return metadata ? ExtAssetDefinition(*name, *version, identifier, *uniqueId, *metadata) : ExtAssetDefinition(*name, *version, identifier, *uniqueId); } return metadata ? ExtAssetDefinition(*name, *version, identifier, *metadata) : ExtAssetDefinition(*name, *version, identifier); };
460 Объявляет — _DecodedDefinition result { buildDefn(), pxr::SdfPath(*scenePathStr), std::move(ops) };
465 Возвращает result
```

<a id="sym-350264"></a>

## __anonb2e625760111::_DefinitionFromJs::__anonb2e625760202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 448 · function

```
ExtAssetDefinition __anonb2e625760111::_DefinitionFromJs::__anonb2e625760202()
```

Лямбда AST · строки 448–458

```
448 Захват лямбды — [&]
449 Если (hasCustomUniqueId)
451   Возвращает metadata ? ExtAssetDefinition(*name, *version, identifier, *uniqueId, *metadata) : ExtAssetDefinition(*name, *version, identifier, *uniqueId)
455 Возвращает metadata ? ExtAssetDefinition(*name, *version, identifier, *metadata) : ExtAssetDefinition(*name, *version, identifier)
```

<a id="sym-350265"></a>

## __anonb2e625760111::_TargetUidsToJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 473 · function

```
pxr::JsArray __anonb2e625760111::_TargetUidsToJs(const std::vector<TargetUid> & uids)
```

AST · строки 473–484

```
475 Объявляет — pxr::JsArray result;
476 Перебор — for (const TargetUid& uid : uids)
478   Объявляет — pxr::JsObject obj;
479   Записывает в obj["definition_uid"] значение pxr::JsValue(uid.GetDefinitionUid())
480   Записывает в obj["permutation_uid"] значение pxr::JsValue(uid.GetPermutationUid())
481   Вызывает result.push_back(obj)
483 Возвращает result
```

<a id="sym-350266"></a>

## __anonb2e625760111::_TargetUidsFromJs

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 487 · function

```
std::vector<TargetUid> __anonb2e625760111::_TargetUidsFromJs(const _ValueExtractor & extract,const pxr::JsArray & arr)
```

AST · строки 487–511

```
489 Объявляет — std::vector<TargetUid> result;
490 Вызывает result.reserve(arr.size())
492 Перебор — for (const pxr::JsValue& val : arr)
494   Если (!val.IsObject())
496     Переходит к следующей итерации — continue;
498   Объявляет — const pxr::JsObject& obj = val.GetJsObject();
500   Объявляет — const auto defnUid = extract.RequireString(obj, "definition_uid");
501   Если (!defnUid)
501     Переходит к следующей итерации — continue;
503   Объявляет — const auto permUid = extract.RequireString(obj, "permutation_uid", /*emptyOk*/true);
505   Если (!permUid)
505     Переходит к следующей итерации — continue;
507   Вызывает result.emplace_back(*defnUid, *permUid)
510 Возвращает result
```

<a id="sym-350267"></a>

## JsonManifestSerializer::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 517 · function

```
bool JsonManifestSerializer::Serialize(const Manifest & manifest,ManifestPayload & payload) const
```

AST · строки 517–612

```
521 Вызывает payload.encoding.clear()
522 Вызывает payload.data.clear()
522 Операция — ;
524 Если (!manifest.IsValid())
526   Возвращает false
529 Объявляет — const TargetUid& targetUid = manifest.GetTargetUid();
531 Вызывает DEBUG_MANIFEST( "Begin manifest serialize for target (%s) with (%zu) products.\n" , pxr::TfStringify(targetUid).c_str() , manifest.GetProducts().size() )
537 Объявляет — pxr::JsObject root;
539 Объявляет — pxr::JsObject schema;
541 Записывает в schema["name"] значение pxr::JsValue(JsonManifestSerializer::GetSchemaName())
542 Записывает в schema["version"] значение pxr::JsValue(JsonManifestSerializer::GetSchemaVersion())
544 Записывает в root["schema"] значение pxr::JsValue(schema)
546 Объявляет — pxr::JsObject uid;
547 Записывает в uid["definition_uid"] значение pxr::JsValue(targetUid.GetDefinitionUid())
548 Записывает в uid["permutation_uid"] значение pxr::JsValue(targetUid.GetPermutationUid())
550 Объявляет — pxr::JsObject target;
551 Записывает в target["uid"] значение pxr::JsValue(uid)
553 Объявляет — pxr::JsArray products;
555 Перебор — for (const Product& product : manifest.GetProducts())
557   Объявляет — pxr::JsObject p;
559   Записывает в p["upackage_path"] значение pxr::JsValue(product.upackagePath)
560   Записывает в p["uclass"] значение pxr::JsValue(product.uclass)
561   Записывает в p["unode_id"] значение pxr::JsValue(product.unodeId)
562   Записывает в p["usd_prim_type"] значение pxr::JsValue(product.usdPrimType)
563   Записывает в p["usd_prim_path"] значение pxr::JsValue(product.usdPrimPath)
565   Вызывает products.push_back(p)
568 Записывает в root["products"] значение products
572 Объявляет — const TargetDataRefPtr& targetData = manifest.GetTargetData();
575 Записывает в target["dependencies"] значение _TargetUidsToJs(targetData->GetDependencies())
581 Объявляет — pxr::JsArray definitions;
582 Объявляет — std::set<std::string> seen;
583 Перебор — for (const TargetDefinitionEntry& info : targetData->GetDefinitionEntries())
585   Объявляет — const ExtAssetDefinition* defn = info.GetDefinition();
586   Если (!defn)
586     Переходит к следующей итерации — continue;
587   Если (!seen.insert(defn->GetUniqueId()).second)
587     Переходит к следующей итерации — continue;
589   Вызывает definitions.push_back(_DefinitionToJs(*defn, info))
591 Записывает в root["definitions"] значение definitions
593 Записывает в root["target"] значение target
595 Объявляет — std::ostringstream stream;
597 Вызывает pxr::JsWriteToStream(JsValue(root), stream)
599 Объявляет — const std::string str = stream.str();
601 Записывает в payload.encoding значение _tokens->jsonEncoding.GetString()
603 Вызывает payload.data.assign(str.begin(), str.end())
605 Вызывает DEBUG_MANIFEST( "Serialize complete for target (%s), size: (%zu) bytes.\n" , pxr::TfStringify(targetUid).c_str() , payload.data.size() )
611 Возвращает true
```

<a id="sym-350268"></a>

## JsonManifestSerializer::Deserialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 616 · function

```
Manifest JsonManifestSerializer::Deserialize(const ManifestPayload & payload) const
```

AST · строки 616–797

```
618 Если (payload.encoding != GetEncoding())
620   Вызывает TF_WARN("Failed to deserialize manifest payload - unsupported encoding \"%s\"" , payload.encoding.c_str())
622   Возвращает {}
625 Если (payload.data.empty())
627   Вызывает TF_WARN("Failed to deserialize manifest payload - payload data is empty.")
628   Возвращает {}
632 Если (payload.data.size() > _maxFileSizeBytes)
634   Вызывает TF_WARN("Failed to deserialize manifest payload - payload " "size is too large (greater than 64MiB)")
636   Возвращает {}
639 Объявляет — const std::string jsonStr(reinterpret_cast<const char*>(payload.data.data()), payload.data.size());
641 Объявляет — pxr::JsParseError error;
642 Объявляет — pxr::JsValue rootValue = pxr::JsParseString(jsonStr, &error);
643 Если (rootValue.IsNull())
645   Вызывает TF_WARN("Failed to parse input (line %d, col %d) - %s", error.line, error.column, error.reason.c_str())
647   Возвращает {}
650 Если (!rootValue.IsObject())
652   Вызывает TF_WARN("Invalid json document - root value is not an object")
653   Возвращает {}
656 Объявляет — const pxr::JsObject& root = rootValue.GetJsObject();
658 Объявляет — _ValueExtractor extract;
660 Объявляет — const auto schema = extract.RequireObject(root, "schema");
661 Если (!schema)
661   Возвращает {}
663 Объявляет — const auto schemaName = extract.RequireString(schema->get(), "name");
664 Если (!schemaName)
664   Возвращает {}
666 Если (*schemaName != std::string(JsonManifestSerializer::GetSchemaName()))
668   Вызывает TF_WARN("Unexpected schema name (%s)", schemaName->c_str())
669   Возвращает {}
672 Объявляет — const auto schemaVersion = extract.RequireInt(schema->get(), "version");
673 Если (!schemaVersion)
673   Возвращает {}
675 Если (*schemaVersion < 1)
677   Вызывает TF_WARN("Invalid schema version (%d)", *schemaVersion)
678   Возвращает {}
681 Если (*schemaVersion > JsonManifestSerializer::GetSchemaVersion())
683   Вызывает TF_WARN("Unsupported schema version (%d)", *schemaVersion)
684   Возвращает {}
687 Объявляет — const TargetUid targetUid = _ExtractTargetUid(extract, root);
688 Если (!targetUid.IsValid())
688   Возвращает {}
690 Объявляет — Manifest manifest;
692 Объявляет — const auto products = extract.RequireArray(root, "products");
693 Если (!products)
693   Возвращает {}
695 Перебор — for (const pxr::JsValue& value : products->get())
697   Если (!value.IsObject())
699     Переходит к следующей итерации — continue;
702   Объявляет — const pxr::JsObject& p = value.GetJsObject();
703   Если (p.empty())
705     Переходит к следующей итерации — continue;
708   Объявляет — const auto product = _ExtractProduct(extract, p);
709   Если (!product)
711     Переходит к следующей итерации — continue;
714   Вызывает manifest.AddProduct(*product)
717 Объявляет — const std::size_t totalProducts = products->get().size();
718 Объявляет — const std::size_t validProducts = manifest.GetProducts().size();
719 Объявляет — const std::size_t invalidProducts = totalProducts - validProducts;
721 Если (validProducts == 0)
723   Вызывает TF_WARN( "All products are invalid or malformed (%zu invalid products) - " "the resulting manifest for target (%s) is invalid." , invalidProducts , pxr::TfStringify(targetUid).c_str() )
729   Возвращает {}
732 Если (invalidProducts > 0)
734   Вызывает TF_WARN( "Skipped (%zu) invalid or malformed products while " "deserializing manifest for target (%s)" , invalidProducts , pxr::TfStringify(targetUid).c_str() )
745 Объявляет — const auto definitions = extract.RequireArray(root, "definitions");
746 Если (!definitions)
746   Возвращает {}
748 Объявляет — AssetDefinitionRegistry& registry = AssetDefinitionRegistry::GetInstance();
750 Объявляет — internal::TargetDataBuilder builder(targetUid);
752 Перебор — for (const pxr::JsValue& val : definitions->get())
754   Если (!val.IsObject())
756     Переходит к следующей итерации — continue;
759   Объявляет — std::optional<_DecodedDefinition> decoded = _DefinitionFromJs(extract, val.GetJsObject());
761   Если (!decoded)
763     Переходит к следующей итерации — continue;
768   Вызывает registry.AddDefinition(decoded->defn)
772   Вызывает builder.AddInfo(TargetDefinitionEntry( decoded->defn.GetUniqueId(), decoded->scenePath, std::move(decoded->permutationOps)))
780 Объявляет — const auto target = extract.RequireObject(root, "target");
781 Если (!target)
781   Возвращает {}
783 Если (const auto dependencies = extract.GetArray(target->get(), "dependencies", /*emptyOk*/true))
786   Вызывает builder.SetDependencies(_TargetUidsFromJs(extract, dependencies->get()))
789 Вызывает manifest.SetTargetData(builder.Build())
791 Вызывает DEBUG_MANIFEST( "Successfully deserialized manifest for target (%s)\n" , pxr::TfStringify(targetUid).c_str() )
796 Возвращает manifest
```

<a id="sym-350269"></a>

## JsonManifestSerializer::GetEncoding

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 801 · function

```
std::string JsonManifestSerializer::GetEncoding() const
```

Возвращает результат _tokens->jsonEncoding.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–804

```
803 Возвращает _tokens->jsonEncoding.GetString()
```

<a id="sym-350270"></a>

## JsonManifestSerializer::GetFileExtension

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 808 · function

```
std::string JsonManifestSerializer::GetFileExtension() const
```

Возвращает результат _tokens->jsonSuffix.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает _tokens->jsonSuffix.GetString()
```

<a id="sym-350271"></a>

## JsonManifestSerializer::GetSchemaName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 815 · function

```
std::string JsonManifestSerializer::GetSchemaName()
```

Возвращает результат _tokens->schemaName.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает _tokens->schemaName.GetString()
```

<a id="sym-350272"></a>

## JsonManifestSerializer::GetSchemaVersion

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 822 · function

```
std::int32_t JsonManifestSerializer::GetSchemaVersion()
```

AST · строки 822–825

```
824 Возвращает _schemaVersion
```

<a id="sym-350273"></a>

## JsonManifestSerializer::Encoding

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 829 · function

```
std::string JsonManifestSerializer::Encoding()
```

Возвращает результат _tokens->jsonEncoding.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает _tokens->jsonEncoding.GetString()
```

<a id="sym-350274"></a>

## JsonManifestSerializer::FileExtension

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 836 · function

```
std::string JsonManifestSerializer::FileExtension()
```

Возвращает результат _tokens->jsonSuffix.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–839

```
838 Возвращает _tokens->jsonSuffix.GetString()
```

<a id="sym-350275"></a>

## JsonManifestSerializer::MaxFileSize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonManifestSerializer.cpp, строка 843 · function

```
std::size_t JsonManifestSerializer::MaxFileSize()
```

AST · строки 843–846

```
845 Возвращает _maxFileSizeBytes
```

<a id="sym-350276"></a>

## JsonStoragePlugin::JsonStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 43 · function

```
JsonStoragePlugin::JsonStoragePlugin(const StorageOptions & options)
```

AST · строки 43–49

```
44 Инициализирует — : StoragePlugin(options) , _packageSubPathTemplate(options.packageSubPathTemplate)
48 Вызывает _CheckOrCreateManifestDir(options.manifestDir)
```

<a id="sym-350277"></a>

## JsonStoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 53 · function

```
ManifestLoadResult JsonStoragePlugin::LoadManifestPayload(const TargetUid & targetUid)
```

AST · строки 53–169

```
55 Операция — using Result = ManifestLoadResult;
56 Операция — using Status = ManifestLoadStatus;
58 Объявляет — Result result;
59 Записывает в result.status значение Status::Error
61 Если (!_manifestDirReady)
63   Записывает в result.message значение "Invalid or missing manifest directory."
64   Возвращает result
67 Если (!targetUid)
69   Записывает в result.message значение "Invalid target uid."
70   Возвращает result
73 Объявляет — const std::string path = GetPathForManifest(targetUid);
74 Объявляет — const std::string absPath = pxr::TfAbsPath(path);
76 Объявляет — FILE* inputFile = pxr::ArchOpenFile(path.c_str(), "rb");
77 Если (!inputFile)
79   Ветка препроцессора — #if defined(ARCH_OS_WINDOWS)
82     Если (!pxr::TfPathExists(path))
84       Записывает в result.status значение Status::DoesNotExist
85       Возвращает result
88     Записывает в result.message значение TfStringPrintf( "Failed to open existing manifest file (%s)" , absPath.c_str())
91     Ветка препроцессора — #else
92       Если (errno == ENOENT)
94         Записывает в result.status значение Status::DoesNotExist
95         Возвращает result
98       Записывает в result.message значение TfStringPrintf( "Failed to open manifest file (%s): %s" , absPath.c_str() , pxr::ArchStrerror(errno).c_str())
103   Возвращает result
106 Операция — struct _FileCloser { void operator()(FILE* f) const { if (f) { fclose(f); } } }
117 Объявляет — std::unique_ptr<FILE, _FileCloser> fileGuard(inputFile);
119 Объявляет — const int64_t fileSize = pxr::ArchGetFileLength(inputFile);
120 Если (fileSize < 0)
122   Записывает в result.message значение TfStringPrintf( "Failed to determine file size (%s)" , absPath.c_str())
125   Возвращает result
128 Если (fileSize == 0)
130   Записывает в result.message значение TfStringPrintf( "File (%s) is empty" , absPath.c_str())
133   Возвращает result
136 Объявляет — const std::size_t numBytes = static_cast<std::size_t>(fileSize);
137 Объявляет — const std::size_t maxBytes = JsonManifestSerializer::MaxFileSize();
138 Если (numBytes > maxBytes)
140   Записывает в result.message значение TfStringPrintf( "Manifest file is too large (%s, %zu bytes, max %zu)" , absPath.c_str() , numBytes , maxBytes)
145   Возвращает result
148 Вызывает result.payload.data.resize(numBytes)
150 Объявляет — const int64_t bytesRead = pxr::ArchPRead(inputFile, result.payload.data.data(), numBytes, /*offset=*/0);
155 Если (bytesRead < 0 || static_cast<std::size_t>(bytesRead) != numBytes)
157   Вызывает result.payload.data.clear()
158   Записывает в result.message значение TfStringPrintf( "Failed to read %zu bytes from file (%s)" , numBytes , absPath.c_str())
162   Возвращает result
165 Записывает в result.payload.encoding значение JsonManifestSerializer::Encoding()
166 Записывает в result.status значение Status::Loaded
168 Возвращает result
```

<a id="sym-350278"></a>

## JsonStoragePlugin::LoadManifestPayload::_FileCloser::operator ()

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 108 · function

```
void JsonStoragePlugin::LoadManifestPayload::_FileCloser::operator ()(FILE * f) const
```

AST · строки 108–114

```
110 Если (f)
112   Вызывает fclose(f)
```

<a id="sym-350279"></a>

## JsonStoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 173 · function

```
ManifestSaveResult JsonStoragePlugin::StoreManifestPayload(const TargetUid & targetUid,const ManifestPayload & payload)
```

AST · строки 173–284

```
176 Операция — using Result = ManifestSaveResult;
177 Операция — using Status = ManifestSaveStatus;
179 Объявляет — Result result;
180 Записывает в result.status значение Status::Error
182 Если (!_manifestDirReady)
184   Записывает в result.message значение "Invalid or missing manifest directory."
185   Возвращает result
188 Если (!targetUid || payload.encoding.empty() || payload.data.empty())
190   Записывает в result.message значение "Invalid target uid and/or manifest payload"
191   Возвращает result
194 Если (payload.encoding != JsonManifestSerializer::Encoding())
196   Записывает в result.message значение TfStringPrintf( "Unsupported manifest encoding (%s)" , payload.encoding.c_str())
199   Возвращает result
202 Если (payload.data.size() > JsonManifestSerializer::MaxFileSize())
204   Записывает в result.message значение TfStringPrintf( "Payload size is too large (%zu bytes, max %zu)" , payload.data.size() , JsonManifestSerializer::MaxFileSize())
208   Возвращает result
211 Объявляет — const std::string path = GetPathForManifest(targetUid);
212 Объявляет — const std::string absPath = pxr::TfAbsPath(path);
215 Если (TfIsFile(path, /*resolveSymlinks=*/true))
217   Записывает в result.status значение Status::NotSaved
218   Возвращает result
220 Иначе
220   Если (TfPathExists(path, /*resolveSymlinks=*/true))
222     Записывает в result.message значение TfStringPrintf( "Path (%s) exists but is not a file." , absPath.c_str())
225     Возвращает result
241 Объявляет — pxr::TfSafeOutputFile safeFile = pxr::TfSafeOutputFile::Replace(path);
242 Объявляет — FILE* outputFile = safeFile.Get();
243 Если (!outputFile)
245   Записывает в result.message значение TfStringPrintf( "Failed to open file (%s) for writing." , absPath.c_str())
248   Возвращает result
251 Объявляет — const int64_t bytesWritten = pxr::ArchPWrite(outputFile, payload.data.data(), payload.data.size(), /*offset=*/0);
255 Если (bytesWritten < 0 || static_cast<std::size_t>(bytesWritten) != payload.data.size())
258   Вызывает safeFile.Discard()
259   Записывает в result.message значение TfStringPrintf( "Failed to write (%zu) bytes to file (%s)" , payload.data.size() , absPath.c_str())
263   Возвращает result
266 Если (fflush(outputFile) != 0)
268   Вызывает safeFile.Discard()
269   Записывает в result.message значение TfStringPrintf( "Failed to flush file (%s)" , absPath.c_str())
272   Возвращает result
275 Вызывает safeFile.Close()
277 Вызывает DEBUG_MANIFEST( "Saved manifest to file (%s) (JSON storage plugin)" , absPath.c_str() )
282 Записывает в result.status значение Status::Saved
283 Возвращает result
```

<a id="sym-350280"></a>

## JsonStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 288 · function

```
ManifestSaveResult JsonStoragePlugin::PersistManifestPayload(const TargetUid &)
```

AST · строки 288–296

```
293 Объявляет — ManifestSaveResult result;
294 Записывает в result.status значение ManifestSaveStatus::NotSaved
295 Возвращает result
```

<a id="sym-350281"></a>

## JsonStoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 300 · function

```
ManifestPayload JsonStoragePlugin::SerializeManifest(const Manifest & manifest)
```

AST · строки 300–313

```
302 Объявляет — ManifestPayload payload;
304 Объявляет — JsonManifestSerializer serializer;
306 Если (!serializer.Serialize(manifest, payload))
308   Вызывает payload.encoding.clear()
309   Вызывает payload.data.clear()
312 Возвращает payload
```

<a id="sym-350282"></a>

## JsonStoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 317 · function

```
Manifest JsonStoragePlugin::DeserializeManifestPayload(const ManifestPayload & payload)
```

AST · строки 317–330

```
319 Объявляет — JsonManifestSerializer serializer;
321 Если (payload.encoding != JsonManifestSerializer::Encoding())
323   Вызывает TF_RUNTIME_ERROR( "Unsupported manifest encoding (%s)" , payload.encoding.c_str())
326   Возвращает Manifest()
329 Возвращает serializer.Deserialize(payload)
```

<a id="sym-350283"></a>

## JsonStoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 334 · function

```
std::string JsonStoragePlugin::GetNameForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

AST · строки 334–341

```
340 Возвращает {}
```

<a id="sym-350284"></a>

## JsonStoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 345 · function

```
std::string JsonStoragePlugin::GetPackageSubPathForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

AST · строки 345–366

```
350 Если (!TF_VERIFY(targetUid))
352   Возвращает {}
355 Если (!TF_VERIFY(!definitions.empty()))
357   Возвращает {}
360 Объявляет — const std::string& effectiveTemplate = _packageSubPathTemplate.empty() ? StoragePlugin::DefaultPackageSubPathTemplate() : _packageSubPathTemplate;
364 Возвращает StoragePlugin::ResolvePackageSubPathTemplate( effectiveTemplate, targetUid, definitions, assetType)
```

<a id="sym-350285"></a>

## JsonStoragePlugin::_CheckOrCreateManifestDir

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 369 · function

```
void JsonStoragePlugin::_CheckOrCreateManifestDir(const std::string & inDir)
```

AST · строки 369–444

```
371 Объявляет — const std::string manifestDirEnvvar = JsonStoragePluginTokens::manifestDirEnvvar.GetString();
378 Объявляет — const std::string manifestDir = [&]() { if (pxr::ArchHasEnv(manifestDirEnvvar)) { const std::string path = pxr::ArchExpandEnvironmentVariables( pxr::ArchGetEnv(manifestDirEnvvar)); TF_STATUS( "[USDPregen] Using manifest storage directory from " "environment variable %s - (%s)" , manifestDirEnvvar.c_str() , path.c_str() ); return path; } if (!inDir.empty()) { return inDir; } // Final fallback: "<HOME>/UE_UsdPregen_Manifests". #if defined(ARCH_OS_WINDOWS) const std::string homeDir = pxr::ArchGetEnv("USERPROFILE"); #else const std::string homeDir = pxr::ArchGetEnv("HOME"); #endif if (homeDir.empty()) { return std::string{}; } return pxr::TfNormPath(pxr::TfStringCatPaths(homeDir, "UE_UsdPregen_Manifests")); }();
411 Если (manifestDir.empty())
413   Вызывает TF_WARN("No manifest directory specified.")
414   Завершает вызов без значения
417 Объявляет — const std::string absPath = pxr::TfAbsPath(manifestDir);
419 Если (pxr::TfPathExists(absPath))
421   Если (!pxr::TfIsDir(absPath))
423     Вызывает TF_WARN( "Invalid manifest directory (%s) - path exists but is not a directory." , absPath.c_str() )
427     Завершает вызов без значения
430 Иначе
432   Если (!pxr::TfMakeDirs(absPath, -1, /*existOk=*/true))
434     Вызывает TF_WARN( "Failed to create manifest directory (%s)" , absPath.c_str() )
438     Завершает вызов без значения
442 Записывает в _manifestDir значение absPath
443 Записывает в _manifestDirReady значение true
```

<a id="sym-350286"></a>

## JsonStoragePlugin::_CheckOrCreateManifestDir::__anon27e9cf090102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 379 · function

```
JsonStoragePlugin::_CheckOrCreateManifestDir::__anon27e9cf090102()
```

Лямбда AST · строки 379–409

```
378 Захват лямбды — [&]
380 Если (pxr::ArchHasEnv(manifestDirEnvvar))
382   Объявляет — const std::string path = pxr::ArchExpandEnvironmentVariables( pxr::ArchGetEnv(manifestDirEnvvar));
384   Вызывает TF_STATUS( "[USDPregen] Using manifest storage directory from " "environment variable %s - (%s)" , manifestDirEnvvar.c_str() , path.c_str() )
390   Возвращает path
393 Если (!inDir.empty())
395   Возвращает inDir
399 Ветка препроцессора — #if defined(ARCH_OS_WINDOWS)
400   Объявляет — const std::string homeDir = pxr::ArchGetEnv("USERPROFILE");
401   Ветка препроцессора — #else
402     Объявляет — const std::string homeDir = pxr::ArchGetEnv("HOME");
404 Если (homeDir.empty())
406   Возвращает std::string{}
408 Возвращает pxr::TfNormPath(pxr::TfStringCatPaths(homeDir, "UE_UsdPregen_Manifests"))
```

<a id="sym-350287"></a>

## JsonStoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/jsonStoragePlugin.cpp, строка 448 · function

```
std::string JsonStoragePlugin::GetPathForManifest(const TargetUid & targetUid)
```

AST · строки 448–468

```
450 Если (!_manifestDirReady || !targetUid)
452   Возвращает {}
456 Объявляет — std::string uidStr = pxr::TfStringify(targetUid);
457 Перебор — for (char& c : uidStr)
459   Если (c == '/' || c == '\\')
461     Записывает в c значение '%'
465 Возвращает pxr::TfNormPath(pxr::TfStringCatPaths( _manifestDir, uidStr + JsonManifestSerializer::FileExtension()))
```

<a id="sym-350288"></a>

## __anond1454d450111::_ReportAttrFailure

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 93 · function

```
void __anond1454d450111::_ReportAttrFailure(const pxr::UsdPrim & prim,const pxr::TfToken & name)
```

AST · строки 93–101

```
95 Вызывает TF_VERIFY(false, "Failed to read attribute or value '%s' on prim <%s>, " "resulting tracker and target data may be invalid.\n" , name.GetText() , prim.GetPath().GetText() )
```

<a id="sym-350289"></a>

## __anond1454d450111::_GetAttrValueImpl

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 104 · function

```
std::optional<T> __anond1454d450111::_GetAttrValueImpl(const pxr::UsdPrim & prim,const pxr::TfToken & name,bool emptyOk=false)
```

AST · строки 104–121

```
109 Если (prim)
110   Если (pxr::UsdAttribute attr = prim.GetAttribute(name))
111     Если (T value; attr.Get(&value))
112       Возвращает value
115   Если (emptyOk)
116     Возвращает T{}
120 Возвращает std::nullopt
```

<a id="sym-350290"></a>

## __anond1454d450111::_GetAttrValue

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 124 · function

```
T __anond1454d450111::_GetAttrValue(const pxr::UsdPrim & prim,const pxr::TfToken & name,bool emptyOk=false)
```

AST · строки 124–135

```
129 Если (auto v = _GetAttrValueImpl<T>(prim, name, emptyOk))
130   Возвращает std::move(*v)
133 Вызывает _ReportAttrFailure(prim, name)
134 Возвращает T{}
```

<a id="sym-350291"></a>

## __anond1454d450111::_GetStringArrayAttrAsPathSet

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 138 · function

```
pxr::SdfPathSet __anond1454d450111::_GetStringArrayAttrAsPathSet(const pxr::UsdPrim & prim,const pxr::TfToken & attrName)
```

AST · строки 138–157

```
142 Объявляет — pxr::SdfPathSet pathSet;
144 Объявляет — const VtStringArray strings = _GetAttrValue<pxr::VtStringArray>(prim, attrName);
147 Перебор — for (const std::string& str : strings)
149   Объявляет — pxr::SdfPath path(str);
150   Если (TF_VERIFY(!path.IsEmpty()))
152     Вызывает pathSet.insert(std::move(path))
156 Возвращает pathSet
```

<a id="sym-350292"></a>

## __anond1454d450111::_BuildSerializedOpFromPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 167 · function

```
SerializedOp __anond1454d450111::_BuildSerializedOpFromPrim(const pxr::UsdPrim & opPrim)
```

AST · строки 167–207

```
169 Объявляет — SerializedOp result;
171 Записывает в result.typeName значение opPrim.GetTypeName().GetString()
173 Объявляет — constexpr const char* opargsPrefix = "opargs:";
174 Объявляет — constexpr std::size_t opargsPrefixLen = 7;
176 Перебор — for (const pxr::UsdAttribute& attr : opPrim.GetAttributes())
178   Объявляет — const std::string name = attr.GetName().GetString();
179   Если (name.size() <= opargsPrefixLen || name.compare(0, opargsPrefixLen, opargsPrefix) != 0)
182     Переходит к следующей итерации — continue;
185   Объявляет — pxr::VtValue value;
186   Если (!attr.Get(&value))
188     Переходит к следующей итерации — continue;
191   Объявляет — SerializedOpArg arg;
192   Записывает в arg.name значение name.substr(opargsPrefixLen)
193   Записывает в arg.typeName значение attr.GetTypeName().GetAsToken().GetString()
194   Если (value.IsHolding<std::string>())
196     Записывает в arg.value значение value.UncheckedGet<std::string>()
198   Иначе
200     Записывает в arg.value значение pxr::TfStringify(value)
203   Вызывает result.args.push_back(std::move(arg))
206 Возвращает result
```

<a id="sym-350293"></a>

## __anond1454d450111::_ExtractOpsFromDefn

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 216 · function

```
PermutationOpVector __anond1454d450111::_ExtractOpsFromDefn(const pxr::UsdPrim & initialDefn)
```

AST · строки 216–246

```
218 Объявляет — PermutationOpVector ops;
220 Если (!initialDefn)
222   Возвращает ops
225 Объявляет — const pxr::UsdPrim opsPrim = initialDefn.GetChild((_tokens->ops));
226 Если (!opsPrim)
228   Возвращает ops
231 Перебор — for (const pxr::UsdPrim& childPrim : opsPrim.GetAllChildren())
233   Объявляет — SerializedOp serialized = _BuildSerializedOpFromPrim(childPrim);
234   Если (serialized.typeName.empty())
236     Переходит к следующей итерации — continue;
239   Если (PermutationOpRefPtr op = FromSerializedOp(serialized))
241     Вызывает ops.push_back(std::move(op))
245 Возвращает ops
```

<a id="sym-350294"></a>

## __anond1454d450111::_ApplyOpsToLayer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 249 · function

```
bool __anond1454d450111::_ApplyOpsToLayer(const pxr::UsdPrim & initialDefn,pxr::SdfLayerRefPtr permOverlayLayer)
```

AST · строки 249–377

```
252 Объявляет — pxr::UsdPrim opsPrim = initialDefn.GetChild((_tokens->ops));
253 Если (!opsPrim)
255   Возвращает false
258 Перебор — for (const UsdPrim& childPrim : opsPrim.GetAllChildren())
260   Объявляет — const std::string opPathString = _GetAttrValue<std::string>(childPrim, _tokens->scenePathAttr);
262   Если (!TF_VERIFY(SdfPath::IsValidPathString(opPathString)))
264     Переходит к следующей итерации — continue;
267   Объявляет — const pxr::SdfPath opPath{opPathString};
268   Если (!TF_VERIFY(opPath.IsPrimPath()))
270     Переходит к следующей итерации — continue;
273   Если (childPrim.GetTypeName() == "UsdVariantSelectionOp")
275     Объявляет — const std::string variantSetName = _GetAttrValue<std::string>(childPrim, TfToken{"opargs:variantSet"});
277     Объявляет — const std::string variantName = _GetAttrValue<std::string>(childPrim, TfToken{"opargs:variant"});
279     Если (!TF_VERIFY(!variantSetName.empty() && !variantName.empty()))
281       Переходит к следующей итерации — continue;
284     Объявляет — pxr::SdfPrimSpecHandle variantPrimSpec = pxr::SdfCreatePrimInLayer(permOverlayLayer, opPath);
286     Вызывает variantPrimSpec->SetVariantSelection(variantSetName, variantName)
288   Иначе
288     Если (childPrim.GetTypeName() == "UsdInheritOp")
290       Объявляет — const std::string listOpTypeStr = _GetAttrValue<std::string>(childPrim, TfToken{"opargs:listOpType"});
293       Объявляет — bool found = false;
294       Объявляет — pxr::SdfListOpType listOpType = pxr::TfEnum::GetValueFromName<pxr::SdfListOpType>(listOpTypeStr, &found);
296       Если (!found)
298         Вызывает TF_WARN( "Invalid inherit list op type (%s) - defaulting to 'prepended'", listOpTypeStr.c_str() )
302         Записывает в listOpType значение pxr::SdfListOpTypePrepended
305       Объявляет — const std::string pathToInheritStr = _GetAttrValue<std::string>(childPrim, TfToken{"opargs:pathToInherit"});
308       Если (!TF_VERIFY(SdfPath::IsValidPathString(pathToInheritStr)))
310         Переходит к следующей итерации — continue;
313       Объявляет — pxr::SdfPath pathToInherit{ pathToInheritStr };
314       Объявляет — pxr::SdfPrimSpecHandle inheritPrimSpec = pxr::SdfCreatePrimInLayer(permOverlayLayer, opPath);
317       Объявляет — pxr::SdfPathListOp op;
318       Объявляет — pxr::VtValue value = inheritPrimSpec->GetInfo(pxr::SdfFieldKeys->InheritPaths);
319       Если (value.IsHolding<pxr::SdfPathListOp>())
321         Записывает в op значение value.UncheckedGet<pxr::SdfPathListOp>()
324       Выбор ветви — switch (listOpType)
326         Ветка pxr::SdfListOpTypeExplicit
328           Объявляет — pxr::SdfPathVector items = op.GetExplicitItems();
329           Вызывает items.push_back(pathToInherit)
330           Вызывает op.SetExplicitItems(items)
331           Выходит из ближайшего цикла или switch — break;
333         Ветка pxr::SdfListOpTypePrepended
335           Объявляет — pxr::SdfPathVector items = op.GetPrependedItems();
336           Вызывает items.push_back(pathToInherit)
337           Вызывает op.SetPrependedItems(items)
338           Выходит из ближайшего цикла или switch — break;
340         Ветка pxr::SdfListOpTypeAppended
342           Объявляет — pxr::SdfPathVector items = op.GetAppendedItems();
343           Вызывает items.push_back(pathToInherit)
344           Вызывает op.SetAppendedItems(items)
345           Выходит из ближайшего цикла или switch — break;
347         Ветка pxr::SdfListOpTypeAdded
349           Объявляет — pxr::SdfPathVector items = op.GetAddedItems();
350           Вызывает items.push_back(pathToInherit)
351           Вызывает op.SetAddedItems(items)
352           Выходит из ближайшего цикла или switch — break;
354         Ветка pxr::SdfListOpTypeDeleted
356           Объявляет — pxr::SdfPathVector items = op.GetDeletedItems();
357           Вызывает items.push_back(pathToInherit)
358           Вызывает op.SetDeletedItems(items)
359           Выходит из ближайшего цикла или switch — break;
361         Ветка pxr::SdfListOpTypeOrdered
363           Объявляет — pxr::SdfPathVector items = op.GetOrderedItems();
364           Вызывает items.push_back(pathToInherit)
365           Вызывает op.SetOrderedItems(items)
366           Выходит из ближайшего цикла или switch — break;
368         Ветка default
369           Выходит из ближайшего цикла или switch — break;
372       Вызывает inheritPrimSpec->SetInfo(pxr::SdfFieldKeys->InheritPaths, VtValue(op))
376 Возвращает true
```

<a id="sym-350295"></a>

## internal::LayerWriter::LayerWriter

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 384 · function

```
internal::LayerWriter::LayerWriter(const pxr::UsdStageRefPtr & stage)
```

AST · строки 384–388

```
385 Инициализирует — : _dataLayer(pxr::SdfLayer::CreateAnonymous()) , _stage(stage)
387 Пустое тело функции.
```

<a id="sym-350296"></a>

## internal::LayerWriter::AssetDefinitionAdded

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 391 · function

```
ScopeHandle internal::LayerWriter::AssetDefinitionAdded(const ExtAssetDefinition & assetDefn)
```

AST · строки 391–451

```
394 Объявляет — const TfToken assetUidToken { TfMakeValidIdentifier(assetDefn.GetUniqueId()) };
398 Объявляет — const pxr::SdfPath assetSpecPath = _definitionsRootPath.AppendChild(assetUidToken);
399 Если (_dataLayer->HasSpec(assetSpecPath))
401   Возвращает ScopeHandle { assetSpecPath }
404 Объявляет — const pxr::SdfPrimSpecHandle assetSpec = _CreatePrimInDataLayer(assetSpecPath);
405 Вызывает assetSpec->SetTypeName(_tokens->assetDefinitionTypeName.GetString())
408 Объявляет — const pxr::SdfPath infoSpecPath = assetSpecPath.AppendChild(_tokens->info);
409 Объявляет — const pxr::SdfPrimSpecHandle infoSpec = _CreatePrimInDataLayer(infoSpecPath);
412 Вызывает pxr::SdfAttributeSpec::New( infoSpec, _tokens->uidAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(assetDefn.GetUniqueId()))
419 Вызывает pxr::SdfAttributeSpec::New( infoSpec, _tokens->nameAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(assetDefn.GetName()))
426 Вызывает pxr::SdfAttributeSpec::New( infoSpec, _tokens->identifierAttr, pxr::SdfValueTypeNames->Asset) ->SetDefaultValue(VtValue(assetDefn.GetIdentifier()))
433 Объявляет — auto versionSpec = pxr::SdfAttributeSpec::New( infoSpec, _tokens->versionAttr, pxr::SdfValueTypeNames->String);
438 Объявляет — const std::string& version = assetDefn.GetVersion();
439 Если (!version.empty())
441   Вызывает versionSpec->SetDefaultValue(VtValue(version))
445 Если (const std::optional<VtDictionary>& metadata = assetDefn.GetMetadata())
447   Вызывает infoSpec->SetCustomData(_tokens->assetMetadata, VtValue(*metadata))
450 Возвращает ScopeHandle { assetSpec->GetPath() }
```

<a id="sym-350297"></a>

## internal::LayerWriter::AddPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 454 · function

```
ScopeHandle internal::LayerWriter::AddPermutation(const Item * curItem,const pxr::SdfPath & primPath,const PrimPermutationConstRefPtr & perm,types::int32 nestingLevel)
```

AST · строки 454–527

```
460 Вызывает TF_AXIOM(curItem)
462 Объявляет — const ItemScope* curScope = curItem->GetCurrentScope();
464 Объявляет — const std::string nextIndex = std::to_string(nestingLevel);
465 Объявляет — const std::string variantSetName = _tokens->permutations.GetString() + nextIndex;
466 Объявляет — std::string variantName = perm->GetUniqueId();
474 Если (primPath != curItem->GetPath())
476   Записывает в variantName значение variantName + "_" + primPath.GetName()
479 Вызывает DEBUG_PERMUTATION( "Pushing permutation (%s), level (%s), on <%s>\n" , variantName.c_str() , nextIndex.c_str() , primPath.GetText() )
486 Объявляет — const pxr::SdfSpecHandle curSpec = _GetPrimAtPath(curScope->GetHandle());
488 Объявляет — const pxr::SdfVariantSetSpecHandle variantSetSpec = util::GetOrCreateVariantSetSpec(curSpec, variantSetName);
491 Объявляет — const pxr::SdfVariantSpecHandle variantSpec = internal::util::GetOrCreateVariantSpec(variantSetSpec, variantName, [&curItem, &primPath, &perm, &nextIndex] (const pxr::SdfVariantSpecHandle& variantSpec) { // If this is the first time creating this variant write each op in // the permutation set as a prim below the ops scope. const pxr::SdfPrimSpecHandle opsHolderSpec = pxr::SdfPrimSpec::New(variantSpec->GetPrimSpec(), _tokens->ops, pxr::SdfSpecifierOver); const std::string opPrefix = _tokens->opPrefix.GetString() + nextIndex + "_"; int opNum = 1; for (const PermutationOpRefPtr& op : perm->GetOps()) { const std::string opSpecName = opPrefix + std::to_string(opNum++); pxr::SdfPrimSpecHandle opSpec = pxr::SdfPrimSpec::New( opsHolderSpec, opSpecName, pxr::SdfSpecifierOver); // TODO rename this to WriteToSpec or something op->Serialize(opSpec); const pxr::SdfPath opScenePath = primPath.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction()); pxr::SdfAttributeSpec::New(opSpec, _tokens->scenePathAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(opScenePath.GetString())); } });
526 Возвращает ScopeHandle { variantSpec->GetPath() }
```

<a id="sym-350298"></a>

## internal::LayerWriter::AddPermutation::__anond1454d450202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 495 · function

```
internal::LayerWriter::AddPermutation::__anond1454d450202(const pxr::SdfVariantSpecHandle& variantSpec)
```

Лямбда AST · строки 495–524

```
493 Захват лямбды — [&curItem, &primPath, &perm, &nextIndex]
498 Объявляет — const pxr::SdfPrimSpecHandle opsHolderSpec = pxr::SdfPrimSpec::New(variantSpec->GetPrimSpec(), _tokens->ops, pxr::SdfSpecifierOver);
503 Объявляет — const std::string opPrefix = _tokens->opPrefix.GetString() + nextIndex + "_";
504 Объявляет — int opNum = 1;
505 Перебор — for (const PermutationOpRefPtr& op : perm->GetOps())
507   Объявляет — const std::string opSpecName = opPrefix + std::to_string(opNum++);
508   Объявляет — pxr::SdfPrimSpecHandle opSpec = pxr::SdfPrimSpec::New( opsHolderSpec, opSpecName, pxr::SdfSpecifierOver);
514   Вызывает op->Serialize(opSpec)
516   Объявляет — const pxr::SdfPath opScenePath = primPath.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction());
519   Вызывает pxr::SdfAttributeSpec::New(opSpec, _tokens->scenePathAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(opScenePath.GetString()))
```

<a id="sym-350299"></a>

## internal::LayerWriter::AddChildAssetDependencyToParent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 529 · function

```
void internal::LayerWriter::AddChildAssetDependencyToParent(const Item * curItem)
```

AST · строки 529–563

```
531 Вызывает TF_AXIOM(curItem)
533 Если (curItem->IsRootItem())
535   Завершает вызов без значения
538 Объявляет — const Item* parentItem = curItem->GetParentItem();
540 Объявляет — const pxr::SdfSpecHandle curSpec = _GetPrimAtPath(curItem->GetCurrentScope()->GetHandle());
541 Объявляет — const pxr::SdfSpecHandle parentSpec = _GetPrimAtPath(parentItem->GetCurrentScope()->GetHandle());
543 Объявляет — const pxr::SdfPrimSpecHandle assetsSpec = _GetAssetsContainerSpec(parentSpec);
548 Объявляет — const pxr::SdfPath assetRefPath = assetsSpec->GetPath().AppendChild( TfToken(TfMakeValidIdentifier(curItem->GetUniqueId())));
551 Если (!_dataLayer->HasSpec(assetRefPath))
553   Объявляет — pxr::SdfPrimSpecHandle assetRefSpec = _CreatePrimInDataLayer(assetRefPath);
554   Объявляет — pxr::SdfPathListOp op;
555   Вызывает op.SetExplicitItems({curSpec->GetPath()})
556   Вызывает assetRefSpec->SetInfo(pxr::SdfFieldKeys->InheritPaths, VtValue(op))
557   Вызывает assetRefSpec->SetActive(false)
559   Вызывает DEBUG_TARGET("Added dependency <%s> to parent <%s>\n" , curSpec->GetPath().GetText() , parentSpec->GetPath().GetText())
```

<a id="sym-350300"></a>

## internal::LayerWriter::AddNewScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 566 · function

```
void internal::LayerWriter::AddNewScenePath(const pxr::SdfPath & path)
```

AST · строки 566–608

```
569 Объявляет — pxr::SdfPrimSpecHandle sceneRootSpec = _GetPrimAtPath(_sceneRootPath);
570 Если (!sceneRootSpec)
572   Записывает в sceneRootSpec значение _CreatePrimInDataLayer(_sceneRootPath)
573   Если (!TF_VERIFY(sceneRootSpec))
575     Завершает вызов без значения
577   Вызывает sceneRootSpec->SetSpecifier(pxr::SdfSpecifierDef)
580 Если (path == pxr::SdfPath::AbsoluteRootPath())
582   Завершает вызов без значения
585 Объявляет — const pxr::SdfPath scenePath = sceneRootSpec->GetPath().AppendPath(path .MakeRelativePath(pxr::SdfPath::AbsoluteRootPath()));
588 Объявляет — const pxr::SdfPrimSpecHandle sceneSpec = _CreatePrimInDataLayer(scenePath);
589 Если (!TF_VERIFY(sceneSpec))
591   Завершает вызов без значения
594 Вызывает sceneSpec->SetSpecifier(pxr::SdfSpecifierDef)
596 Если (const pxr::UsdPrim& srcPrim = _stage->GetPrimAtPath(path))
598   Объявляет — const pxr::TfToken& srcTypeName = srcPrim.GetTypeName();
599   Если (!srcTypeName.IsEmpty())
601     Вызывает sceneSpec->SetTypeName(srcPrim.GetTypeName())
```

<a id="sym-350301"></a>

## internal::LayerWriter::Save

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 611 · function

```
bool internal::LayerWriter::Save(const std::string & filename)
```

AST · строки 611–614

```
613 Возвращает _dataLayer && _dataLayer->Export(filename)
```

<a id="sym-350302"></a>

## internal::LayerWriter::_CreatePrimInDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 617 · function

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_CreatePrimInDataLayer(const pxr::SdfPath & primPath)
```

Возвращает результат pxr::SdfCreatePrimInLayer с аргументами _dataLayer, primPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает pxr::SdfCreatePrimInLayer(_dataLayer, primPath)
```

<a id="sym-350303"></a>

## internal::LayerWriter::_GetPrimAtPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 623 · function

```
pxr::SdfSpecHandle internal::LayerWriter::_GetPrimAtPath(const ScopeHandle & handle)
```

Возвращает результат _dataLayer->GetPrimAtPath с аргументами handle.id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает _dataLayer->GetPrimAtPath(handle.id)
```

<a id="sym-350304"></a>

## internal::LayerWriter::_GetPrimAtPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 629 · function

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_GetPrimAtPath(const pxr::SdfPath & primPath) const
```

AST · строки 629–637

```
631 Если (TF_VERIFY(primPath.IsPrimPath()))
633   Возвращает _dataLayer->GetPrimAtPath(primPath)
636 Возвращает {}
```

<a id="sym-350305"></a>

## internal::LayerWriter::_GetAssetsContainerSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 640 · function

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_GetAssetsContainerSpec(const pxr::SdfSpecHandle & parentSpec)
```

AST · строки 640–650

```
642 Объявляет — const pxr::SdfPath assetsSpecPath = parentSpec->GetPath().AppendChild(_tokens->assets);
644 Если (!_dataLayer->HasSpec(assetsSpecPath))
646   Возвращает _CreatePrimInDataLayer(assetsSpecPath)
649 Возвращает _dataLayer->GetPrimAtPath(assetsSpecPath)
```

<a id="sym-350306"></a>

## internal::LayerWriter::GenerateOrReuseTarget

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 653 · function

```
std::optional<TargetUid> internal::LayerWriter::GenerateOrReuseTarget(const pxr::TfSpan<Item * > & itemStack)
```

AST с фрагментами · строки 653–992

```
655 Если (!TF_VERIFY(!itemStack.empty(), "Item stack is empty\n"))
657   Возвращает std::nullopt
660 Объявляет — Item* curItem = itemStack.back();
661 Если (!TF_VERIFY(curItem, "Current item stack entry is null\n"))
663   Возвращает std::nullopt
666 Объявляет — ItemScope* curScope = curItem->GetCurrentScope();
667 Если (!TF_VERIFY(curScope, "Current item scope is null\n"))
669   Возвращает std::nullopt
672 Если (!curScope->HasContent())
674   Вызывает DEBUG_TARGET( "Skipping target for asset %s (scope <%s> has " "no content at namespace location <%s>)\n" , curItem->GetUniqueId().c_str() , curScope->GetHandle().id.GetText() , curScope->GetPath().GetText() )
682   Возвращает std::nullopt
685 Вызывает DEBUG_TARGET( "Generating target for asset (%s) at namespace location <%s> ...\n" , curItem->GetUniqueId().c_str() , curScope->GetPath().GetText() )
708 Объявляет — const bool isConsumingDescendants = curScope->GetConsumerDepth() != types::InvalidIndex;
711 Объявляет — const types::int32 overrideDepth = isConsumingDescendants ? curScope->GetConsumerDepth() : curItem->GetOverrideDepth();
715 Объявляет — const bool isEncapsulated = curItem->GetDepth() == overrideDepth;
717 Если (!TF_VERIFY( overrideDepth >= 0 && static_cast<size_t>(overrideDepth) < itemStack.size() , "Invalid override depth (%d) encountered for scope <%s> " "and current stack size (%zu)" , overrideDepth , curScope->GetPath().GetText() , itemStack.size()))
726   Возвращает std::nullopt
729 Вызывает DEBUG_TARGET( "Item depth is %d, override depth is %d\n" , curItem->GetDepth() , overrideDepth )
738 Объявляет — const TfToken targetSpecName {"t" + std::to_string(util::RandomUInt64())};
739 Объявляет — const pxr::SdfPath targetSpecPath = _targetsRootPath.AppendChild(targetSpecName);
740 Объявляет — const pxr::SdfPrimSpecHandle targetSpec = _CreatePrimInDataLayer(targetSpecPath);
741 Вызывает targetSpec->SetTypeName(_tokens->targetTypeName.GetString())
744 Объявляет — Item* rootItem = itemStack[overrideDepth];
746 Вызывает DEBUG_TARGET("Root item uid is %s\n", rootItem->GetUniqueId().c_str())
750 Объявляет — pxr::SdfPathListOp op;
751 Вызывает op.SetExplicitItems({rootItem->GetPrimScope()->GetHandle().id})
752 Вызывает targetSpec->SetInfo(pxr::SdfFieldKeys->InheritPaths, VtValue(op))
757 Если (curScope->HasDependencies())
759   Объявляет — const pxr::SdfPrimSpecHandle infoSpec = _CreatePrimInDataLayer(targetSpecPath.AppendChild(_tokens->info));
761   Объявляет — auto rel = pxr::SdfRelationshipSpec::New(infoSpec, _tokens->dependsOnRel);
762   Объявляет — auto targetPathList = rel->GetTargetPathList();
763   Перебор — for (const pxr::SdfPath& path : curScope->GetDependencies())
765     Вызывает targetPathList.Append(path)
770 Если (Item* parentItem = curItem->GetParentItem())
772   Вызывает parentItem->GetCurrentScope() ->AddDescendantDefinitionScenePath( curItem->GetPath(), isEncapsulated)
779 Объявляет — auto _WriteDefinitionPaths = [this, &curItem, &targetSpecPath] (const pxr::SdfPathSet& pathSet, const pxr::TfToken& attrName) { pxr::VtStringArray strings; strings.reserve(pathSet.size()); const pxr::SdfPrimSpecHandle contentSpec = _CreatePrimInDataLayer(targetSpecPath.AppendChild(_tokens->content)); std::transform(pathSet.begin(), pathSet.end(), std::back_inserter(strings), [&curItem](const pxr::SdfPath& path) { return path.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction() ).GetString(); }); pxr::SdfAttributeSpec::New( contentSpec, attrName, pxr::SdfValueTypeNames->StringArray )->SetDefaultValue(VtValue(strings)); };
805 Вызывает _WriteDefinitionPaths(curScope->GetEncapsulatedDefinitionPaths(), _tokens->encapsulatedPathsAttr)
807 Вызывает _WriteDefinitionPaths(curScope->GetUnencapsulatedDefinitionPaths(), _tokens->unencapsulatedPathsAttr)
813 Объявляет — PersistentHasher permHasher;
828 Объявляет — const TfToken& defaultPrim = curItem->GetDefaultPrim();
829 Объявляет — const pxr::SdfPath& introPath = curItem->GetPathAtIntroduction();
830 Если (defaultPrim.IsEmpty() || pxr::SdfPath::AbsoluteRootPath().AppendChild(defaultPrim) != introPath)
833   Вызывает permHasher.AddString(TfStringPrintf("introPath=%s", introPath.GetText()))
837 Объявляет — pxr::SdfPrimSpecHandle curTarget = targetSpec;
839 Цикл — for (size_t itemIdx = overrideDepth; itemIdx < itemStack.size(); ++itemIdx)
841   Объявляет — const Item* thisItem = itemStack[itemIdx];
843   Вызывает TF_VERIFY(thisItem->GetPath().HasPrefix(rootItem->GetPath()))
845   Вызывает DEBUG_TARGET( "Processing asset %s %zu/%zu ...\n" , thisItem->GetUniqueId().c_str() , itemIdx+1 , itemStack.size() )
852   Если (thisItem != curItem)
854     Вызывает permHasher.AddString(thisItem->GetUniqueId())
860   Цикл — for (size_t scopeIdx = 1; scopeIdx < thisItem->NumScopes(); ++scopeIdx)
862     Вызывает _ConfigureTargetOpsForLevel( itemStack, curTarget, itemIdx, scopeIdx, overrideDepth, permHasher)
871   Вызывает _ConfigureTarget(itemStack, curTarget, itemIdx, overrideDepth, permHasher)
874   Если (itemIdx < itemStack.size() - 1)
876     Объявляет — const pxr::SdfPath assetsPath = curTarget->GetPath().AppendChild(_tokens->assets);
877     Объявляет — const pxr::SdfPath nextAssetPath = assetsPath.AppendChild( TfToken(TfMakeValidIdentifier(itemStack[itemIdx+1]->GetUniqueId())));
880     Записывает в curTarget значение _CreatePrimInDataLayer(nextAssetPath)
881     Вызывает curTarget->SetActive(true)
886 Объявляет — const TfSpan<const pxr::SdfPath> overridePaths = curScope->GetOverridePaths();
887 Перебор — for (const pxr::SdfPath& overridePath : overridePaths)
889   Вызывает permHasher.AddString(overridePath.GetString())
893 Объявляет — TargetUid targetUid(curItem->GetUniqueId());
895 Вызывает pxr::SdfAttributeSpec::New(targetSpec, _tokens->defnUidAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(targetUid._definitionUid.GetString()))
900 Если (!permHasher.IsEmpty())
902   Объявляет — pxr::SdfPath contentSpecPath = curTarget->GetPath().AppendChild(_tokens->content);
903   Объявляет — const pxr::SdfPrimSpecHandle contentSpec = _CreatePrimInDataLayer(contentSpecPath);
904   Вызывает pxr::SdfAttributeSpec::New(contentSpec, _tokens->pidHashEntriesAttr, pxr::SdfValueTypeNames->StringArray) ->SetDefaultValue(VtValue( VtStringArray(permHasher.GetEntries().begin(), permHasher.GetEntries().end())))
911   Вызывает DEBUG_TARGET( "Generating permutation id from (%zu) elements ...\n" , permHasher.GetEntries().size() )
916   Перебор — for (const std::string& hashEntry : permHasher.GetEntries())
917     Вызывает DEBUG_TARGET(" - %s\n", hashEntry.c_str())
921   Записывает в targetUid._permutationUid значение TfToken { TfStringPrintf("%012" PRIx64, static_cast<std::uint64_t>(permHasher.GetHash64() & 0xFFFFFFFFFFFFULL)) }
927   Вызывает pxr::SdfAttributeSpec::New(targetSpec, _tokens->pidUidAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(targetUid._permutationUid.GetString()))
934 Объявляет — const TfToken sanitizedTargetUid = TargetUid::ConvertToUsdPrimName(targetUid);
935 Объявляет — const pxr::SdfPath targetPrimPath = _targetsRootPath.AppendChild(sanitizedTargetUid);
937 Объявляет — bool writeTarget = true;
938 Если (isConsumingDescendants && curScope->GetConsumerDepth() != curItem->GetDepth())
950   Вызывает TF_WARN( "Ignoring consumable descendant state for asset (%s) at namespace " "location <%s> - consumable targets are not currently implemented.\n" , curItem->GetUniqueId().c_str() , curScope->GetPath().GetText() )
957 Иначе
957   Если (_dataLayer->HasSpec(targetPrimPath))
959     Вызывает DEBUG_TARGET("Elided pre-existing target <%s>)\n", targetPrimPath.GetText())
960     Записывает в writeTarget значение false
962   Иначе
964     Вызывает DEBUG_TARGET("Created target <%s>\n", targetPrimPath.GetText())
967 Объявляет — auto namespaceEdit = pxr::SdfBatchNamespaceEdit();
968 Вызывает namespaceEdit.Add(targetSpec->GetPath(), writeTarget ? targetPrimPath : pxr::SdfPath())
971 Если (!TF_VERIFY(_dataLayer->Apply(namespaceEdit), "Failed to apply namespace edit for target (%s)" , pxr::TfStringify(targetUid).c_str()))
975   Возвращает std::nullopt
980 Если (Item* parentItem = curItem->GetParentItem())
982   Вызывает parentItem->GetCurrentScope()->AddDependency(targetPrimPath)
986 Если (_dataLayer->HasSpec(targetPrimPath))
988   Возвращает std::optional<TargetUid>(targetUid)
991 Возвращает std::nullopt
```

<a id="sym-350307"></a>

## internal::LayerWriter::GenerateOrReuseTarget::__anond1454d450302

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 781 · function

```
internal::LayerWriter::GenerateOrReuseTarget::__anond1454d450302(const pxr::SdfPathSet& pathSet, const pxr::TfToken& attrName)
```

Лямбда AST · строки 781–803

```
779 Захват лямбды — [this, &curItem, &targetSpecPath]
782 Объявляет — pxr::VtStringArray strings;
783 Вызывает strings.reserve(pathSet.size())
785 Объявляет — const pxr::SdfPrimSpecHandle contentSpec = _CreatePrimInDataLayer(targetSpecPath.AppendChild(_tokens->content));
788 Вызывает std::transform(pathSet.begin(), pathSet.end(), std::back_inserter(strings), [&curItem](const pxr::SdfPath& path) { return path.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction() ).GetString(); })
798 Вызывает pxr::SdfAttributeSpec::New( contentSpec, attrName, pxr::SdfValueTypeNames->StringArray )->SetDefaultValue(VtValue(strings))
```

<a id="sym-350308"></a>

## internal::LayerWriter::GenerateOrReuseTarget::__anond1454d450302::__anond1454d450402

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 791 · function

```
internal::LayerWriter::GenerateOrReuseTarget::__anond1454d450302::__anond1454d450402(const pxr::SdfPath& path)
```

Лямбда AST · строки 791–796

```
790 Захват лямбды — [&curItem]
792 Возвращает path.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction() ).GetString()
```

<a id="sym-350309"></a>

## internal::LayerWriter::BuildTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 995 · function

```
TargetDataRefPtr internal::LayerWriter::BuildTargetData(const TargetUid & targetUid) const
```

AST · строки 995–1100

```
997 Если (!targetUid.IsValid())
999   Возвращает {}
1002 Объявляет — const TfToken targetSpecName = TargetUid::ConvertToUsdPrimName(targetUid);
1003 Объявляет — const pxr::SdfPath targetSpecPath = _targetsRootPath.AppendChild(targetSpecName);
1004 Объявляет — const pxr::SdfPrimSpecHandle targetSpec = _GetPrimAtPath(targetSpecPath);
1006 Если (!targetSpec)
1008   Вызывает TF_WARN( "Invalid request for nonexistent target (%s)." , TfStringify(targetUid).c_str() )
1012   Возвращает {}
1017 Объявляет — pxr::UsdStagePopulationMask mask{_GetDependsOnPaths(targetSpec)};
1018 Вызывает mask.Add(targetSpecPath)
1019 Объявляет — pxr::UsdStageRefPtr stage = pxr::UsdStage::OpenMasked(_dataLayer, mask);
1020 Если (!TF_VERIFY(stage))
1022   Возвращает {}
1025 Объявляет — TargetDataRefPtr targetData = std::shared_ptr<TargetData>(new TargetData{targetUid});
1027 Объявляет — pxr::SdfLayerRefPtr permOverlayLayer = pxr::SdfLayer::CreateAnonymous();
1029 Объявляет — pxr::UsdPrim curDefn = stage->GetPrimAtPath(targetSpecPath);
1030 Если (!TF_VERIFY(curDefn))
1032   Возвращает {}
1035 Записывает в targetData->_dependencies значение _GetTargetDependencies(curDefn)
1037 Объявляет — pxr::UsdPrim contentPrim = curDefn.GetChild((_tokens->content));
1038 Записывает в targetData->_encapsulatedDefinitions значение _GetStringArrayAttrAsPathSet(contentPrim, _tokens->encapsulatedPathsAttr)
1040 Записывает в targetData->_unencapsulatedDefinitions значение _GetStringArrayAttrAsPathSet(contentPrim, _tokens->unencapsulatedPathsAttr)
1043 Цикл с условием — while (curDefn)
1045   Объявляет — pxr::UsdPrim infoPrim = curDefn.GetChild((_tokens->info));
1046   Если (!TF_VERIFY(infoPrim))
1048     Возвращает {}
1051   Объявляет — const std::string uid = _GetAttrValue<std::string>(infoPrim, _tokens->uidAttr);
1053   Объявляет — const std::string scenePath = _GetAttrValue<std::string>(infoPrim, _tokens->scenePathAttr);
1055   Если (!TF_VERIFY(!uid.empty() && pxr::SdfPath::IsValidPathString(scenePath)))
1057     Возвращает {}
1060   Объявляет — PermutationOpVector ops = _ExtractOpsFromDefn(curDefn);
1061   Вызывает targetData->_definitionEntries.emplace_back( TargetDefinitionEntry{uid, pxr::SdfPath(scenePath), std::move(ops)})
1064   Вызывает _ApplyOpsToLayer(curDefn, permOverlayLayer)
1068   Объявляет — pxr::UsdPrim assetsPrim = curDefn.GetChild((_tokens->assets));
1069   Если (!assetsPrim)
1071     Выходит из ближайшего цикла или switch — break;
1074   Объявляет — auto firstChild = [&assetsPrim]() -> pxr::UsdPrim { auto children = assetsPrim.GetFilteredChildren(UsdPrimIsActive); auto itr = children.begin(); if (itr == children.end()) { return {}; } return *itr; };
1084   Если (UsdPrim nextDefn = firstChild())
1086     Записывает в curDefn значение nextDefn
1088   Иначе
1090     Выходит из ближайшего цикла или switch — break;
1094 Если (!permOverlayLayer->IsEmpty())
1096   Записывает в targetData->_permOverlayLayer значение permOverlayLayer
1099 Возвращает targetData
```

<a id="sym-350310"></a>

## internal::LayerWriter::BuildTargetData::__anond1454d450502

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1074 · function

```
pxr::UsdPrim internal::LayerWriter::BuildTargetData::__anond1454d450502()
```

Лямбда AST · строки 1074–1082

```
1074 Захват лямбды — [&assetsPrim]
1075 Объявляет — auto children = assetsPrim.GetFilteredChildren(UsdPrimIsActive);
1076 Объявляет — auto itr = children.begin();
1077 Если (itr == children.end())
1079   Возвращает {}
1081 Возвращает *itr
```

<a id="sym-350311"></a>

## internal::LayerWriter::_ConfigureTargetOpsForLevel

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1104 · function

```
void internal::LayerWriter::_ConfigureTargetOpsForLevel(const pxr::TfSpan<Item * > & itemStack,const pxr::SdfPrimSpecHandle & curTarget,const size_t itemIdx,const size_t scopeIdx,const types::int32 overrideDepth,PersistentHasher & permHasher)
```

AST · строки 1104–1182

```
1112 Объявляет — const Item* thisItem = itemStack[itemIdx];
1113 Объявляет — const Item* rootItem = itemStack[overrideDepth];
1114 Объявляет — const pxr::SdfSpecHandle thisScopeSpec = _GetPrimAtPath(thisItem->GetScope(scopeIdx)->GetHandle());
1117 Вызывает DEBUG_TARGET("`- Spec %zu:%zu <%s> <%s>\n" , itemIdx+1 , scopeIdx , thisScopeSpec->GetPath().GetText() , thisItem->GetScope(scopeIdx)->GetPath().GetText() )
1124 Если (static_cast<types::int32>(itemIdx) < overrideDepth)
1126   Вызывает DEBUG_TARGET("Elided non-contributing item (%zu)\n", itemIdx)
1127   Завершает вызов без значения
1130 Объявляет — pxr::SdfVariantSpecHandle variantSpec = pxr::SdfSpecStatic_cast<pxr::SdfVariantSpecHandle>(thisScopeSpec);
1132 Объявляет — const std::string variantSetName = variantSpec->GetOwner()->GetName();
1133 Объявляет — const std::string variantName = variantSpec->GetName();
1134 Вызывает curTarget->SetVariantSelection(variantSetName, variantName)
1136 Вызывает permHasher.AddString(variantName)
1140 Объявляет — const pxr::SdfPath targetOpsSpecPath = curTarget->GetPath().AppendChild(_tokens->ops);
1143 Объявляет — const pxr::SdfPrimSpecHandle targetOpsSpec = _CreatePrimInDataLayer(targetOpsSpecPath);
1146 Объявляет — const pxr::SdfPrimSpecHandle opsHolderSpec = util::GetChildSpec(variantSpec->GetPrimSpec(), _tokens->ops);
1148 Если (!TF_VERIFY(opsHolderSpec))
1150   Завершает вызов без значения
1153 Объявляет — const pxr::SdfChildrenView children = opsHolderSpec->GetNameChildren();
1154 Перебор — for (const pxr::SdfPrimSpecHandle& opSpec : children)
1156   Объявляет — const pxr::SdfPath scopeSubPath = thisItem->GetScope(scopeIdx)->GetPath() .MakeRelativePath(thisItem->GetPath());
1160   Объявляет — const pxr::SdfPath targetOpSpecPath = targetOpsSpec->GetPath() .AppendChild(TfToken(opSpec->GetName()));
1164   Объявляет — const pxr::SdfPrimSpecHandle targetOpSpec = _CreatePrimInDataLayer(targetOpSpecPath);
1167   Объявляет — const pxr::SdfPath targetScenePath = static_cast<types::int32>(itemIdx) > overrideDepth ? thisItem->GetPath().ReplacePrefix( rootItem->GetPath(), rootItem->GetPathAtIntroduction()) .AppendPath(scopeSubPath) : thisItem->GetPathAtIntroduction() .AppendPath(scopeSubPath);
1176   Вызывает pxr::SdfAttributeSpec::New( targetOpSpec, _tokens->scenePathAttr, pxr::SdfValueTypeNames->String ) ->SetDefaultValue(VtValue(targetScenePath.GetString()))
```

<a id="sym-350312"></a>

## internal::LayerWriter::_ConfigureTarget

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1185 · function

```
void internal::LayerWriter::_ConfigureTarget(const pxr::TfSpan<Item * > & itemStack,const pxr::SdfPrimSpecHandle & curTarget,const size_t itemIdx,const types::int32 overrideDepth,PersistentHasher & permHasher)
```

AST · строки 1185–1313

```
1192 Объявляет — const Item* thisItem = itemStack[itemIdx];
1193 Объявляет — const Item* rootItem = itemStack[overrideDepth];
1194 Объявляет — const Item* curItem = itemStack.back();
1195 Объявляет — const ItemScope* curScope = thisItem->GetCurrentScope();
1198 Объявляет — const pxr::SdfPath infoSpecPath = curTarget->GetPath().AppendChild(_tokens->info);
1199 Объявляет — const pxr::SdfPrimSpecHandle infoSpec = _CreatePrimInDataLayer(infoSpecPath);
1202 Вызывает pxr::SdfAttributeSpec::New(infoSpec, _tokens->pathAtIntroductionAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(thisItem->GetPathAtIntroduction().GetString()))
1213 Объявляет — const pxr::SdfPath scopeSubPath = curScope->GetPath().MakeRelativePath(thisItem->GetPath());
1216 Объявляет — const pxr::SdfPath scenePath = static_cast<types::int32>(itemIdx) > overrideDepth ? thisItem->GetPath().ReplacePrefix( rootItem->GetPath(), rootItem->GetPathAtIntroduction()) .AppendPath(scopeSubPath) : thisItem->GetPathAtIntroduction() .AppendPath(scopeSubPath);
1225 Вызывает pxr::SdfAttributeSpec::New(infoSpec, _tokens->scenePathAttr, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(scenePath.GetString()))
1232 Объявляет — pxr::SdfPath contentSpecPath = curTarget->GetPath().AppendChild(_tokens->content);
1233 Объявляет — const pxr::SdfPrimSpecHandle contentSpec = _CreatePrimInDataLayer(contentSpecPath);
1236 Объявляет — auto _RemapToString = [&curItem](const pxr::SdfPath& path) { return path.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction() ).GetString(); };
1245 Объявляет — auto _PathToString = [](const pxr::SdfPath& path) { return path.GetString(); };
1251 Объявляет — auto _WritePathsToAttr = [&](const pxr::TfSpan<const pxr::SdfPath>& paths, const pxr::TfToken& attrName, auto&& transform) { VtStringArray array; array.reserve(paths.size()); std::transform(paths.cbegin(), paths.cend(), std::back_inserter(array), transform); pxr::SdfAttributeSpec::New(contentSpec, attrName, pxr::SdfValueTypeNames->StringArray) ->SetDefaultValue(VtValue(array)); };
1269 Объявляет — bool hasContent = false;
1275 Перебор — for (const pxr::TfToken& category : curScope->GetContentCategoryNames())
1277   Объявляет — const ItemScope::CategoryView view = curScope->GetCategoryView(category);
1281   Если (view.count <= 0)
1283     Переходит к следующей итерации — continue;
1286   Записывает в hasContent значение true
1288   Объявляет — const std::string prefix = TfStringPrintf("pregen:content:%s:", category.GetText());
1293   Объявляет — const pxr::TfToken countAttrName(prefix + "count");
1295   Вызывает pxr::SdfAttributeSpec::New(contentSpec, countAttrName, pxr::SdfValueTypeNames->Int) ->SetDefaultValue(VtValue(view.count))
1300   Если (!view.paths.empty())
1302     Объявляет — const pxr::TfToken pathsAttrName(prefix + "paths");
1303     Вызывает _WritePathsToAttr(view.paths, pathsAttrName, _RemapToString)
1307 Вызывает _WritePathsToAttr(curScope->GetOverridePaths(), _tokens->overridesAttr, _PathToString)
1312 Вызывает contentSpec->SetActive(hasContent)
```

<a id="sym-350313"></a>

## internal::LayerWriter::_ConfigureTarget::__anond1454d450602

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1237 · function

```
internal::LayerWriter::_ConfigureTarget::__anond1454d450602(const pxr::SdfPath& path)
```

Лямбда AST · строки 1237–1242

```
1236 Захват лямбды — [&curItem]
1238 Возвращает path.ReplacePrefix( curItem->GetPath(), curItem->GetPathAtIntroduction() ).GetString()
```

<a id="sym-350314"></a>

## internal::LayerWriter::_ConfigureTarget::__anond1454d450702

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1246 · function

```
internal::LayerWriter::_ConfigureTarget::__anond1454d450702(const pxr::SdfPath& path)
```

Лямбда AST · строки 1246–1248

```
1245 Захват лямбды — []
1247 Возвращает path.GetString()
```

<a id="sym-350315"></a>

## internal::LayerWriter::_ConfigureTarget::__anond1454d450802

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1254 · function

```
internal::LayerWriter::_ConfigureTarget::__anond1454d450802(const pxr::TfSpan<const pxr::SdfPath>& paths, const pxr::TfToken& attrName, auto&& transform)
```

Лямбда AST · строки 1254–1266

```
1251 Захват лямбды — [&]
1255 Объявляет — VtStringArray array;
1256 Вызывает array.reserve(paths.size())
1258 Вызывает std::transform(paths.cbegin(), paths.cend(), std::back_inserter(array), transform)
1262 Вызывает pxr::SdfAttributeSpec::New(contentSpec, attrName, pxr::SdfValueTypeNames->StringArray) ->SetDefaultValue(VtValue(array))
```

<a id="sym-350316"></a>

## internal::LayerWriter::_GetDependsOnPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1317 · function

```
SdfPathVector internal::LayerWriter::_GetDependsOnPaths(const pxr::SdfPrimSpecHandle & targetSpec) const
```

AST · строки 1317–1343

```
1319 Объявляет — pxr::SdfPathVector depPaths;
1321 Объявляет — const pxr::SdfPrimSpecHandle targetInfo = _GetPrimAtPath(targetSpec->GetPath().AppendChild(_tokens->info));
1324 Если (!TF_VERIFY(targetInfo))
1326   Возвращает {}
1329 Объявляет — const pxr::SdfPath relPath = targetInfo->GetPath().AppendProperty(_tokens->dependsOnRel);
1331 Если (pxr::SdfRelationshipSpecHandle relSpec = _dataLayer->GetRelationshipAtPath(relPath))
1334   Объявляет — const pxr::SdfTargetsProxy targets = relSpec->GetTargetPathList();
1335   Объявляет — const pxr::SdfListProxy appendedItems = targets.GetAppendedItems();
1336   Вызывает depPaths.reserve(appendedItems.size())
1337   Перебор — for (const SdfPath& path : appendedItems)
1338     Вызывает depPaths.push_back(path)
1342 Возвращает depPaths
```

<a id="sym-350317"></a>

## internal::LayerWriter::_GetTargetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.cpp, строка 1346 · function

```
std::vector<TargetUid> internal::LayerWriter::_GetTargetDependencies(const pxr::UsdPrim & target) const
```

AST · строки 1346–1383

```
1348 Объявляет — pxr::UsdPrim infoPrim = target.GetChild((_tokens->info));
1349 Если (!TF_VERIFY(infoPrim))
1351   Возвращает {}
1354 Объявляет — std::vector<TargetUid> deps;
1356 Если (pxr::UsdRelationship rel = infoPrim.GetRelationship(_tokens->dependsOnRel))
1358   Если (pxr::SdfPathVector targets; rel.GetTargets(&targets))
1360     Вызывает deps.reserve(targets.size())
1361     Перебор — for (const pxr::SdfPath& targetPath : targets)
1363       Если (UsdPrim targetPrim = target.GetStage()->GetPrimAtPath(targetPath))
1365         Объявляет — TargetUid dep;
1366         Записывает в dep._definitionUid значение TfToken(_GetAttrValue<std::string>( targetPrim, _tokens->defnUidAttr))
1369         Записывает в dep._permutationUid значение TfToken(_GetAttrValue<std::string>( targetPrim, _tokens->pidUidAttr, /*emptyOk=*/true))
1373         Если (TF_VERIFY(dep))
1375           Вызывает deps.push_back(dep)
1382 Возвращает deps
```

<a id="sym-350318"></a>

## internal::LayerWriter::LayerWriter

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 91 · prototype

```
internal::LayerWriter::LayerWriter(const pxr::UsdStageRefPtr & stage)
```

[Разбор связанной реализации](symbols-0351.md#sym-350295)

<a id="sym-350319"></a>

## internal::LayerWriter::~LayerWriter

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 93 · prototype

```
internal::LayerWriter::~LayerWriter()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350320"></a>

## internal::LayerWriter::AssetDefinitionAdded

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 102 · prototype

```
ScopeHandle internal::LayerWriter::AssetDefinitionAdded(const ExtAssetDefinition & assetDefn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350296)

Комментарий исходника

```
Record that an external asset definition has been discovered.

Creates (or reuses) an "AssetDefinition" prim spec under
/__definitions__ and writes identifying information (uid, name,
identifier, version,  metadata) as properties.

\return A handle to the definition scope in the data layer.
```

<a id="sym-350321"></a>

## internal::LayerWriter::AddPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 110 · prototype

```
ScopeHandle internal::LayerWriter::AddPermutation(const Item * curItem,const pxr::SdfPath & primPath,const PrimPermutationConstRefPtr & perm,types::int32 nestingLevel)
```

[Разбор связанной реализации](symbols-0351.md#sym-350297)

Комментарий исходника

```
Record a permutation applied at a given nesting level.

Creates or updates a variant set spec on the current scope and
serializes the permutation's ops into the layer.

\return A handle to the created variant spec.
```

<a id="sym-350322"></a>

## internal::LayerWriter::AddChildAssetDependencyToParent

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 120 · prototype

```
void internal::LayerWriter::AddChildAssetDependencyToParent(const Item * curItem)
```

[Разбор связанной реализации](symbols-0351.md#sym-350299)

Комментарий исходника

```
Record a dependency between a child asset and its parent.

This authors an inherits arc under the parent’s "assets" scope so that
dependency relationships can later be reconstructed.
```

<a id="sym-350323"></a>

## internal::LayerWriter::GenerateOrReuseTarget

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 137 · prototype

```
std::optional<TargetUid> internal::LayerWriter::GenerateOrReuseTarget(const pxr::TfSpan<Item * > & itemStack)
```

[Разбор связанной реализации](symbols-0351.md#sym-350306)

Комментарий исходника

```
Generate (or reuse) a target prim spec for the current item stack under
/__targets__

The created target spec inherits the root definition spec needed by the
target, and configures the definitions permutation variants (if any).

A target represents a fully resolved combination of:
- Asset definition
- Permutations
- Override paths

Targets are uniquely identified via a hash derived from these inputs.
If an equivalent target already exists, it will be reused.

\return The generated TargetUid, or nullopt if no target was produced.
```

<a id="sym-350324"></a>

## internal::LayerWriter::BuildTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 148 · prototype

```
TargetDataRefPtr internal::LayerWriter::BuildTargetData(const TargetUid & targetUid) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350309)

Комментарий исходника

```
Reconstruct TargetData for a previously generated target.

This opens a masked stage over the internal data layer and extracts:
- Dependency information
- Definition paths
- Target info chain
- A permutation overlay layer describing applied ops

\return A populated TargetData object, or null if invalid.
```

<a id="sym-350325"></a>

## internal::LayerWriter::AddNewScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 155 · prototype

```
void internal::LayerWriter::AddNewScenePath(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350300)

Комментарий исходника

```
Record that a scene path was encountered during traversal.

This builds a structural representation of the scene under
/__scene__, preserving the prim type information from the source stage
when available. This data is only used for diagnostic purposes.
```

<a id="sym-350326"></a>

## internal::LayerWriter::Save

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 160 · prototype

```
bool internal::LayerWriter::Save(const std::string & filename)
```

[Разбор связанной реализации](symbols-0351.md#sym-350301)

Комментарий исходника

```
Export the internal data layer to disk.

\return True on success.
```

<a id="sym-350327"></a>

## internal::LayerWriter::_CreatePrimInDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 164 · prototype

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_CreatePrimInDataLayer(const pxr::SdfPath & primPath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350302)

<a id="sym-350328"></a>

## internal::LayerWriter::_GetAssetsContainerSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 166 · prototype

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_GetAssetsContainerSpec(const pxr::SdfSpecHandle & parentSpec)
```

[Разбор связанной реализации](symbols-0351.md#sym-350305)

<a id="sym-350329"></a>

## internal::LayerWriter::_GetPrimAtPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 169 · prototype

```
pxr::SdfSpecHandle internal::LayerWriter::_GetPrimAtPath(const ScopeHandle & handle)
```

[Разбор связанной реализации](symbols-0351.md#sym-350303)

<a id="sym-350330"></a>

## internal::LayerWriter::_GetPrimAtPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 171 · prototype

```
pxr::SdfPrimSpecHandle internal::LayerWriter::_GetPrimAtPath(const pxr::SdfPath & primPath) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350304)

<a id="sym-350331"></a>

## internal::LayerWriter::_ConfigureTargetOpsForLevel

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 173 · prototype

```
void internal::LayerWriter::_ConfigureTargetOpsForLevel(const pxr::TfSpan<Item * > & itemStack,const pxr::SdfPrimSpecHandle & curTarget,const size_t itemIdx,const size_t scopeIdx,const types::int32 overrideDepth,PersistentHasher & permHasher)
```

[Разбор связанной реализации](symbols-0351.md#sym-350311)

<a id="sym-350332"></a>

## internal::LayerWriter::_ConfigureTarget

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 181 · prototype

```
void internal::LayerWriter::_ConfigureTarget(const pxr::TfSpan<Item * > & itemStack,const pxr::SdfPrimSpecHandle & curTarget,const size_t itemIdx,const types::int32 overrideDepth,PersistentHasher & permHasher)
```

[Разбор связанной реализации](symbols-0351.md#sym-350312)

<a id="sym-350333"></a>

## internal::LayerWriter::_GetDependsOnPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 188 · prototype

```
pxr::SdfPathVector internal::LayerWriter::_GetDependsOnPaths(const pxr::SdfPrimSpecHandle & targetSpec) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350316)

<a id="sym-350334"></a>

## internal::LayerWriter::_GetTargetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/layerWriter.h, строка 191 · prototype

```
std::vector<TargetUid> internal::LayerWriter::_GetTargetDependencies(const pxr::UsdPrim & target) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350317)

<a id="sym-350335"></a>

## Manifest::GetTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 13 · function

```
PREGEN_NAMESPACE_OPEN_SCOPE TargetUid Manifest::GetTargetUid() const
```

AST · строки 13–16

```
15 Возвращает _targetData ? _targetData->GetUniqueId() : TargetUid{}
```

<a id="sym-350336"></a>

## Manifest::AddProduct

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 19 · function

```
void Manifest::AddProduct(const Product & product)
```

Передаёт управление _products.push_back с аргументами product. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает _products.push_back(product)
```

<a id="sym-350337"></a>

## Manifest::GetProducts

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 26 · function

```
const std::vector<Product> & Manifest::GetProducts() const
```

AST · строки 26–29

```
28 Возвращает _products
```

<a id="sym-350338"></a>

## Manifest::SetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 32 · function

```
void Manifest::SetTargetData(const TargetDataRefPtr & targetData)
```

Выполняет присваивание _targetData из targetData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в _targetData значение targetData
```

<a id="sym-350339"></a>

## Manifest::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 38 · function

```
const TargetDataRefPtr & Manifest::GetTargetData() const
```

AST · строки 38–41

```
40 Возвращает _targetData
```

<a id="sym-350340"></a>

## Manifest::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 44 · function

```
bool Manifest::IsValid() const
```

AST · строки 44–47

```
46 Возвращает _targetData && _targetData->IsValid() && !_products.empty()
```

<a id="sym-350341"></a>

## Manifest::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifest.cpp, строка 49 · function

```
Manifest::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает IsValid()
```

<a id="sym-350342"></a>

## ManifestSerializer::~ManifestSerializer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifestSerializer.cpp, строка 10 · prototype

```
PREGEN_NAMESPACE_OPEN_SCOPE ManifestSerializer::~ManifestSerializer()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350343"></a>

## TF_REGISTRY_FUNCTION

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/manifestTypes.cpp, строка 18 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfEnum)
```

AST · строки 18–27

```
20 Вызывает TF_ADD_ENUM_NAME(ManifestLoadStatus::Loaded)
21 Вызывает TF_ADD_ENUM_NAME(ManifestLoadStatus::DoesNotExist)
22 Вызывает TF_ADD_ENUM_NAME(ManifestLoadStatus::Error)
24 Вызывает TF_ADD_ENUM_NAME(ManifestSaveStatus::Saved)
25 Вызывает TF_ADD_ENUM_NAME(ManifestSaveStatus::NotSaved)
26 Вызывает TF_ADD_ENUM_NAME(ManifestSaveStatus::Error)
```

<a id="sym-350344"></a>

## __anonde6c5b150111::_GetFactoryRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 46 · function

```
std::unordered_map<std::string,PermutationOp::FromSpecFn> & __anonde6c5b150111::_GetFactoryRegistry()
```

AST · строки 46–50

```
48 Объявляет — static std::unordered_map<std::string, PermutationOp::FromSpecFn> registry;
49 Возвращает registry
```

<a id="sym-350345"></a>

## __anonde6c5b150111::_GetOpargString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 54 · function

```
std::string __anonde6c5b150111::_GetOpargString(const pxr::SdfPrimSpecHandle & primSpec,const char * attrName)
```

AST · строки 54–74

```
56 Если (!primSpec)
58   Возвращает {}
61 Объявляет — const pxr::SdfAttributeSpecHandle attr = primSpec->GetAttributes()[pxr::TfToken(attrName)];
62 Если (!attr)
64   Возвращает {}
67 Объявляет — const pxr::VtValue value = attr->GetDefaultValue();
68 Если (!value.IsHolding<std::string>())
70   Возвращает {}
73 Возвращает value.UncheckedGet<std::string>()
```

<a id="sym-350346"></a>

## PermutationOp::~PermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 79 · function

```
PermutationOp::~PermutationOp()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-350347"></a>

## PermutationOp::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 85 · function

```
bool PermutationOp::RegisterFactory(const std::string & typeName,FromSpecFn fn)
```

AST · строки 85–95

```
87 Если (typeName.empty() || !fn)
89   Возвращает false
92 Объявляет — auto& registry = _GetFactoryRegistry();
93 Объявляет — const auto [it, inserted] = registry.emplace(typeName, std::move(fn));
94 Возвращает inserted
```

<a id="sym-350348"></a>

## PermutationOp::CreateFromSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 99 · function

```
PermutationOpRefPtr PermutationOp::CreateFromSpec(const pxr::SdfPrimSpecHandle & primSpec)
```

AST · строки 99–119

```
101 Если (!primSpec)
103   Возвращает nullptr
106 Объявляет — const std::string typeName = primSpec->GetTypeName();
107 Объявляет — const auto& registry = _GetFactoryRegistry();
108 Объявляет — const auto it = registry.find(typeName);
109 Если (it == registry.end())
111   Вызывает TF_WARN( "No PermutationOp factory registered for type name '%s'", typeName.c_str() )
115   Возвращает nullptr
118 Возвращает it->second(primSpec)
```

<a id="sym-350349"></a>

## UsdVariantPermutationOp::UsdVariantPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 121 · function

```
UsdVariantPermutationOp::UsdVariantPermutationOp(const std::string & variantSetName,const std::string & variantName)
```

AST · строки 121–127

```
124 Инициализирует — : _variantSetName(variantSetName) , _variantName(variantName)
126 Пустое тело функции.
```

<a id="sym-350350"></a>

## UsdVariantPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 131 · function

```
PermutationOpRefPtr UsdVariantPermutationOp::FromSerialized(const std::string & variantSetName,const std::string & variantName)
```

AST · строки 131–137

```
134 Возвращает std::shared_ptr<UsdVariantPermutationOp>( new UsdVariantPermutationOp(variantSetName, variantName) )
```

<a id="sym-350351"></a>

## UsdVariantPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 141 · function

```
void UsdVariantPermutationOp::Apply(pxr::UsdPrim & prim)
```

AST · строки 141–157

```
143 Вызывает DEBUG_PERMUTATION( "Applying permutation op (UsdVariant) {%s=%s} on prim <%s>\n" ,_variantSetName.c_str(), _variantName.c_str() , prim.GetPrimPath().GetText() )
149 Объявляет — pxr::UsdVariantSets variantSets = prim.GetVariantSets();
150 Если (!variantSets[_variantSetName].SetVariantSelection(_variantName))
152   Вызывает TF_WARN("failed to set variant {%s=%s} on prim <%s> - one " "or more permutations may be misconfigured." ,_variantSetName.c_str(), _variantName.c_str() ,prim.GetPrimPath().GetText())
```

<a id="sym-350352"></a>

## UsdVariantPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 161 · function

```
std::string UsdVariantPermutationOp::GetUniqueId() const
```

AST · строки 161–165

```
163 Возвращает _tokens->variantOpPrefix.GetString() + _variantSetName + "_" + _variantName
```

<a id="sym-350353"></a>

## UsdVariantPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 169 · function

```
void UsdVariantPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

AST · строки 169–183

```
171 Вызывает primSpec->SetTypeName(std::string("UsdVariantSelectionOp"))
173 Объявляет — auto _WriteStringAttr = [&primSpec] ( const std::string& attrName, const std::string& attrValue ) { pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue)); };
181 Вызывает _WriteStringAttr("opargs:variantSet", _variantSetName)
182 Вызывает _WriteStringAttr("opargs:variant", _variantName)
```

<a id="sym-350354"></a>

## UsdVariantPermutationOp::Serialize::__anonde6c5b150202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 176 · function

```
UsdVariantPermutationOp::Serialize::__anonde6c5b150202( const std::string& attrName, const std::string& attrValue )
```

Лямбда AST · строки 176–179

```
173 Захват лямбды — [&primSpec]
177 Вызывает pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue))
```

<a id="sym-350355"></a>

## UsdVariantPermutationOp::GetVariantSelection

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 186 · function

```
std::pair<std::string,std::string> UsdVariantPermutationOp::GetVariantSelection() const
```

Возвращает результат std::make_pair с аргументами _variantSetName, _variantName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает std::make_pair(_variantSetName, _variantName)
```

<a id="sym-350356"></a>

## UsdVariantPermutationOp::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 192 · function

```
bool UsdVariantPermutationOp::operator ==(const UsdVariantPermutationOp & rhs) const
```

AST · строки 192–197

```
194 Возвращает _variantSetName == rhs._variantSetName && _variantName == rhs._variantName
```

<a id="sym-350357"></a>

## UsdVariantPermutationOp::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 200 · function

```
bool UsdVariantPermutationOp::operator !=(const UsdVariantPermutationOp & rhs) const
```

AST · строки 200–203

```
202 Возвращает !(*this == rhs)
```

<a id="sym-350358"></a>

## UsdInheritPermutationOp::UsdInheritPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 206 · function

```
UsdInheritPermutationOp::UsdInheritPermutationOp(const pxr::SdfPath & pathToInherit,pxr::SdfListOpType listOpType)
```

AST · строки 206–212

```
209 Инициализирует — : _pathToInherit(pathToInherit) , _listOpType(listOpType)
211 Пустое тело функции.
```

<a id="sym-350359"></a>

## UsdInheritPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 216 · function

```
PermutationOpRefPtr UsdInheritPermutationOp::FromSerialized(const pxr::SdfPath & pathToInherit,pxr::SdfListOpType listOpType)
```

AST · строки 216–222

```
219 Возвращает std::shared_ptr<UsdInheritPermutationOp>( new UsdInheritPermutationOp(pathToInherit, listOpType) )
```

<a id="sym-350360"></a>

## UsdInheritPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 226 · function

```
void UsdInheritPermutationOp::Apply(pxr::UsdPrim & prim)
```

AST · строки 226–240

```
228 Вызывает DEBUG_PERMUTATION( "Applying permutation op (UsdInherit) <%s> on prim <%s>\n" , _pathToInherit.GetText(), prim.GetPrimPath().GetText() )
233 Если (!prim.GetInherits().AddInherit(_pathToInherit))
235   Вызывает TF_WARN("failed to add inherit <%s> on prim <%s> - one " "or more permutations may be misconfigured." , _pathToInherit.GetText(), prim.GetPrimPath().GetText() )
```

<a id="sym-350361"></a>

## UsdInheritPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 244 · function

```
std::string UsdInheritPermutationOp::GetUniqueId() const
```

AST · строки 244–255

```
246 Объявляет — std::string uid = _tokens->inheritOpPrefix.GetString() + _pathToInherit.GetName();
248 Если (_pathToInherit.GetPathElementCount() == 1)
250   Возвращает uid
254 Возвращает uid + "_" + std::to_string(TfHash()(_pathToInherit))
```

<a id="sym-350362"></a>

## UsdInheritPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 259 · function

```
void UsdInheritPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

AST · строки 259–273

```
261 Вызывает primSpec->SetTypeName(std::string("UsdInheritOp"))
263 Объявляет — auto _WriteStringAttr = [&primSpec] ( const std::string& attrName, const std::string& attrValue ) { pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue)); };
271 Вызывает _WriteStringAttr("opargs:pathToInherit", _pathToInherit.GetString())
272 Вызывает _WriteStringAttr("opargs:listOpType", pxr::TfEnum::GetName(_listOpType))
```

<a id="sym-350363"></a>

## UsdInheritPermutationOp::Serialize::__anonde6c5b150302

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 266 · function

```
UsdInheritPermutationOp::Serialize::__anonde6c5b150302( const std::string& attrName, const std::string& attrValue )
```

Лямбда AST · строки 266–269

```
263 Захват лямбды — [&primSpec]
267 Вызывает pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue))
```

<a id="sym-350364"></a>

## UsdInheritPermutationOp::GetPathToInherit

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 276 · function

```
const pxr::SdfPath & UsdInheritPermutationOp::GetPathToInherit() const
```

AST · строки 276–279

```
278 Возвращает _pathToInherit
```

<a id="sym-350365"></a>

## UsdInheritPermutationOp::GetListOpType

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 282 · function

```
pxr::SdfListOpType UsdInheritPermutationOp::GetListOpType() const
```

AST · строки 282–285

```
284 Возвращает _listOpType
```

<a id="sym-350366"></a>

## SchemaApplyPermutationOp::SchemaApplyPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 287 · function

```
SchemaApplyPermutationOp::SchemaApplyPermutationOp(const std::string & schemaName)
```

AST · строки 287–291

```
289 Инициализирует — : _schemaName(schemaName)
290 Пустое тело функции.
```

<a id="sym-350367"></a>

## SchemaApplyPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 295 · function

```
PermutationOpRefPtr SchemaApplyPermutationOp::FromSerialized(const std::string & schemaName)
```

AST · строки 295–298

```
297 Возвращает std::make_shared<SchemaApplyPermutationOp>(schemaName)
```

<a id="sym-350368"></a>

## SchemaApplyPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 302 · function

```
void SchemaApplyPermutationOp::Apply(pxr::UsdPrim & prim)
```

AST · строки 302–305

```
304 Завершает вызов без значения
```

<a id="sym-350369"></a>

## SchemaApplyPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 309 · function

```
std::string SchemaApplyPermutationOp::GetUniqueId() const
```

AST · строки 309–312

```
311 Возвращает "schemaapply_" + _schemaName
```

<a id="sym-350370"></a>

## SchemaApplyPermutationOp::GetSchemaName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 315 · function

```
std::string SchemaApplyPermutationOp::GetSchemaName() const
```

AST · строки 315–318

```
317 Возвращает _schemaName
```

<a id="sym-350371"></a>

## SchemaApplyPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 322 · function

```
void SchemaApplyPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

AST · строки 322–335

```
324 Вызывает primSpec->SetTypeName(std::string("UsdSchemaApplyOp"))
326 Объявляет — auto _WriteStringAttr = [&primSpec] ( const std::string& attrName, const std::string& attrValue ) { pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue)); };
334 Вызывает _WriteStringAttr("opargs:schemaName", _schemaName)
```

<a id="sym-350372"></a>

## SchemaApplyPermutationOp::Serialize::__anonde6c5b150402

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 329 · function

```
SchemaApplyPermutationOp::Serialize::__anonde6c5b150402( const std::string& attrName, const std::string& attrValue )
```

Лямбда AST · строки 329–332

```
326 Захват лямбды — [&primSpec]
330 Вызывает pxr::SdfAttributeSpec::New(primSpec, attrName, pxr::SdfValueTypeNames->String) ->SetDefaultValue(VtValue(attrValue))
```

<a id="sym-350373"></a>

## __anonde6c5b150511::__anonde6c5b150602

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 343 · function

```
__anonde6c5b150511::__anonde6c5b150602()
```

Лямбда AST · строки 343–409

```
342 Захват лямбды — []
344 Вызывает PermutationOp::RegisterFactory( "UsdVariantSelectionOp", [](const pxr::SdfPrimSpecHandle& spec) -> PermutationOpRefPtr { const std::string variantSet = _GetOpargString(spec, "opargs:variantSet"); const std::string variant = _GetOpargString(spec, "opargs:variant"); if (variantSet.empty() || variant.empty()) { TF_WARN("UsdVariantSelectionOp factory: missing required opargs"); return nullptr; } return UsdVariantPermutationOp::FromSerialized(variantSet, variant); } )
361 Вызывает PermutationOp::RegisterFactory( "UsdInheritOp", [](const pxr::SdfPrimSpecHandle& spec) -> PermutationOpRefPtr { const std::string pathToInheritStr = _GetOpargString(spec, "opargs:pathToInherit"); if (!pxr::SdfPath::IsValidPathString(pathToInheritStr)) { TF_WARN("UsdInheritOp factory: invalid or missing opargs:pathToInherit"); return nullptr; } const std::string listOpTypeStr = _GetOpargString(spec, "opargs:listOpType"); bool found = false; pxr::SdfListOpType listOpType = pxr::TfEnum::GetValueFromName<pxr::SdfListOpType>(listOpTypeStr, &found); if (!found) { TF_WARN( "UsdInheritOp factory: invalid list op type '%s' - " "defaulting to 'prepended'", listOpTypeStr.c_str() ); listOpType = pxr::SdfListOpTypePrepended; } return UsdInheritPermutationOp::FromSerialized( pxr::SdfPath(pathToInheritStr), listOpType); } )
393 Вызывает PermutationOp::RegisterFactory( "UsdSchemaApplyOp", [](const pxr::SdfPrimSpecHandle& spec) -> PermutationOpRefPtr { const std::string schemaName = _GetOpargString(spec, "opargs:schemaName"); if (schemaName.empty()) { TF_WARN("UsdSchemaApplyOp factory: missing opargs:schemaName"); return nullptr; } return SchemaApplyPermutationOp::FromSerialized(schemaName); } )
408 Возвращает true
```

<a id="sym-350374"></a>

## __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150702

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 347 · function

```
PermutationOpRefPtr __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150702(const pxr::SdfPrimSpecHandle& spec)
```

Лямбда AST · строки 347–358

```
346 Захват лямбды — []
348 Объявляет — const std::string variantSet = _GetOpargString(spec, "opargs:variantSet");
350 Объявляет — const std::string variant = _GetOpargString(spec, "opargs:variant");
352 Если (variantSet.empty() || variant.empty())
354   Вызывает TF_WARN("UsdVariantSelectionOp factory: missing required opargs")
355   Возвращает nullptr
357 Возвращает UsdVariantPermutationOp::FromSerialized(variantSet, variant)
```

<a id="sym-350375"></a>

## __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150802

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 364 · function

```
PermutationOpRefPtr __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150802(const pxr::SdfPrimSpecHandle& spec)
```

Лямбда AST · строки 364–390

```
363 Захват лямбды — []
365 Объявляет — const std::string pathToInheritStr = _GetOpargString(spec, "opargs:pathToInherit");
367 Если (!pxr::SdfPath::IsValidPathString(pathToInheritStr))
369   Вызывает TF_WARN("UsdInheritOp factory: invalid or missing opargs:pathToInherit")
370   Возвращает nullptr
373 Объявляет — const std::string listOpTypeStr = _GetOpargString(spec, "opargs:listOpType");
375 Объявляет — bool found = false;
376 Объявляет — pxr::SdfListOpType listOpType = pxr::TfEnum::GetValueFromName<pxr::SdfListOpType>(listOpTypeStr, &found);
378 Если (!found)
380   Вызывает TF_WARN( "UsdInheritOp factory: invalid list op type '%s' - " "defaulting to 'prepended'", listOpTypeStr.c_str() )
385   Записывает в listOpType значение pxr::SdfListOpTypePrepended
388 Возвращает UsdInheritPermutationOp::FromSerialized( pxr::SdfPath(pathToInheritStr), listOpType)
```

<a id="sym-350376"></a>

## __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150902

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/permutationOps.cpp, строка 396 · function

```
PermutationOpRefPtr __anonde6c5b150511::__anonde6c5b150602::__anonde6c5b150902(const pxr::SdfPrimSpecHandle& spec)
```

Лямбда AST · строки 396–405

```
395 Захват лямбды — []
397 Объявляет — const std::string schemaName = _GetOpargString(spec, "opargs:schemaName");
399 Если (schemaName.empty())
401   Вызывает TF_WARN("UsdSchemaApplyOp factory: missing opargs:schemaName")
402   Возвращает nullptr
404 Возвращает SchemaApplyPermutationOp::FromSerialized(schemaName)
```

<a id="sym-350377"></a>

## internal::PersistentHasher::GetHash64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 21 · function

```
std::uint64_t internal::PersistentHasher::GetHash64() const
```

AST · строки 21–24

```
23 Возвращает _hash
```

<a id="sym-350378"></a>

## internal::PersistentHasher::GetHash32

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 27 · function

```
std::uint32_t internal::PersistentHasher::GetHash32() const
```

AST · строки 27–36

```
29 Объявляет — std::uint64_t x = _hash;
30 Обновляет x операцией ^= с x >> 33
31 Обновляет x операцией *= с 0xff51afd7ed558ccdULL
32 Обновляет x операцией ^= с x >> 33
33 Обновляет x операцией *= с 0xc4ceb9fe1a85ec53ULL
34 Обновляет x операцией ^= с x >> 33
35 Возвращает static_cast<uint32_t>(x ^ (x >> 32))
```

<a id="sym-350379"></a>

## internal::PersistentHasher::AddString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 39 · function

```
void internal::PersistentHasher::AddString(const std::string & str)
```

AST · строки 39–46

```
41 Вызывает _entries.push_back(str)
43 Объявляет — std::size_t len = str.size();
44 Вызывает _AddBytes(&len, sizeof(len))
45 Вызывает _AddBytes(str.data(), str.size())
```

<a id="sym-350380"></a>

## internal::PersistentHasher::AddFilePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 49 · function

```
void internal::PersistentHasher::AddFilePath(const std::string & filePath)
```

AST · строки 49–54

```
51 Объявляет — const std::string normPath = pxr::TfNormPath(filePath);
52 Вызывает _entries.push_back(normPath)
53 Вызывает AddString(normPath)
```

<a id="sym-350381"></a>

## internal::PersistentHasher::AddUint64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 57 · function

```
void internal::PersistentHasher::AddUint64(std::uint64_t val)
```

AST с фрагментами · строки 57–61

```
59 Вызывает _entries.push_back(pxr::TfStringPrintf("%" PRIu64, val))
60 Вызывает _AddBytes(&val, sizeof(val))
```

<a id="sym-350382"></a>

## internal::PersistentHasher::GetEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 64 · function

```
const std::vector<std::string> & internal::PersistentHasher::GetEntries() const
```

AST · строки 64–67

```
66 Возвращает _entries
```

<a id="sym-350383"></a>

## internal::PersistentHasher::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 70 · function

```
bool internal::PersistentHasher::IsEmpty() const
```

Возвращает результат _entries.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает _entries.empty()
```

<a id="sym-350384"></a>

## internal::PersistentHasher::_AddBytes

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.cpp, строка 76 · function

```
void internal::PersistentHasher::_AddBytes(const void * data,size_t size)
```

AST · строки 76–83

```
78 Объявляет — const std::uint8_t* bytes = static_cast<const std::uint8_t*>(data);
79 Цикл — for (std::size_t i = 0; i < size; ++i)
80   Обновляет _hash операцией ^= с bytes[i]
81   Обновляет _hash операцией *= с _prime
```

<a id="sym-350385"></a>

## internal::PersistentHasher::GetHash64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 21 · prototype

```
std::uint64_t internal::PersistentHasher::GetHash64() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350377)

<a id="sym-350386"></a>

## internal::PersistentHasher::GetHash32

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 23 · prototype

```
std::uint32_t internal::PersistentHasher::GetHash32() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350378)

<a id="sym-350387"></a>

## internal::PersistentHasher::AddString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 25 · prototype

```
void internal::PersistentHasher::AddString(const std::string & str)
```

[Разбор связанной реализации](symbols-0351.md#sym-350379)

<a id="sym-350388"></a>

## internal::PersistentHasher::AddFilePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 27 · prototype

```
void internal::PersistentHasher::AddFilePath(const std::string & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350380)

<a id="sym-350389"></a>

## internal::PersistentHasher::AddUint64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 29 · prototype

```
void internal::PersistentHasher::AddUint64(const std::uint64_t val)
```

[Разбор связанной реализации](symbols-0351.md#sym-350381)

<a id="sym-350390"></a>

## internal::PersistentHasher::GetEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 31 · prototype

```
const std::vector<std::string> & internal::PersistentHasher::GetEntries() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350382)

<a id="sym-350391"></a>

## internal::PersistentHasher::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 33 · prototype

```
bool internal::PersistentHasher::IsEmpty() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350383)

<a id="sym-350392"></a>

## internal::PersistentHasher::_AddBytes

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/persistentHasher.h, строка 37 · prototype

```
void internal::PersistentHasher::_AddBytes(const void * data,std::size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-0351.md#sym-350379) · [строка 60](symbols-0351.md#sym-350381)

<a id="sym-350393"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 31 · prototype

```
PREGEN_NAMESPACE_OPEN_SCOPE PrimPermutation::PrimPermutation()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350394"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 33 · function

```
PrimPermutation::PrimPermutation(const pxr::SdfPath & path)
```

AST · строки 33–36

```
34 Инициализирует — : _path(path)
35 Пустое тело функции.
```

<a id="sym-350395"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 38 · function

```
PrimPermutation::PrimPermutation(const pxr::SdfPath & path,const PermutationOpVector & ops)
```

AST · строки 38–48

```
41 Инициализирует — : _path(path)
43 Вызывает _ops.reserve(ops.size())
44 Перебор — for (const PermutationOpRefPtr& op : ops)
46   Вызывает AppendOp(op)
```

<a id="sym-350396"></a>

## PrimPermutation::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 51 · function

```
const pxr::SdfPath & PrimPermutation::GetPath() const
```

AST · строки 51–54

```
53 Возвращает _path
```

<a id="sym-350397"></a>

## PrimPermutation::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 57 · function

```
std::string PrimPermutation::GetUniqueId() const
```

AST · строки 57–78

```
59 Если (_ops.empty())
61   Возвращает _tokens->permEmpty.GetString()
64 Объявляет — std::string name;
65 Вызывает name.reserve(256)
67 Обновляет name операцией += с _tokens->permPrefix.GetString()
68 Цикл — for (size_t i = 0; i < _ops.size(); ++i)
70   Обновляет name операцией += с _ops[i]->GetUniqueId()
71   Если (i + 1 != _ops.size())
73     Обновляет name операцией += с _tokens->permSeparator.GetString()
77 Возвращает name
```

<a id="sym-350398"></a>

## PrimPermutation::AppendOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 81 · function

```
bool PrimPermutation::AppendOp(const PermutationOpRefPtr & op)
```

AST · строки 81–92

```
83 Объявляет — const std::string uid = op->GetUniqueId();
84 Если (!_addedOps.count(uid))
86   Вызывает _ops.push_back(op)
87   Вызывает _addedOps.insert(uid)
88   Возвращает true
91 Возвращает false
```

<a id="sym-350399"></a>

## PrimPermutation::GetOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 95 · function

```
const PermutationOpVector & PrimPermutation::GetOps() const
```

AST · строки 95–98

```
97 Возвращает _ops
```

<a id="sym-350400"></a>

## PrimPermutation::RemoveOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 101 · function

```
void PrimPermutation::RemoveOps(const PermutationOpVector & opsToRemove)
```

AST · строки 101–112

```
103 Перебор — for (const PermutationOpRefPtr& op : opsToRemove)
105   Объявляет — auto itr = std::find(_ops.begin(), _ops.end(), op);
106   Если (itr != _ops.end())
108     Вызывает _ops.erase(itr)
109     Вызывает _addedOps.erase(op->GetUniqueId())
```

<a id="sym-350401"></a>

## PrimPermutation::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 115 · function

```
bool PrimPermutation::IsEmpty() const
```

Возвращает результат _ops.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает _ops.empty()
```

<a id="sym-350402"></a>

## PrimPermutation::GetConsumesDescendants

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 121 · function

```
bool PrimPermutation::GetConsumesDescendants() const
```

AST · строки 121–124

```
123 Возвращает _consumesDescendants
```

<a id="sym-350403"></a>

## PrimPermutation::SetConsumesDescendants

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 127 · function

```
void PrimPermutation::SetConsumesDescendants(bool value)
```

Выполняет присваивание _consumesDescendants из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в _consumesDescendants значение value
```

<a id="sym-350404"></a>

## PrimPermutation::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutation.cpp, строка 132 · function

```
PrimPermutation::operator bool() const
```

Границы Ctags · строки 132–135

```
134 Возвращает !IsEmpty()
```

<a id="sym-350405"></a>

## internal::PrimPermutationSet::PrimPermutationSet

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 24 · function

```
internal::PrimPermutationSet::PrimPermutationSet(const pxr::SdfPath & path)
```

AST · строки 24–27

```
25 Инициализирует — : _path(path)
26 Пустое тело функции.
```

<a id="sym-350406"></a>

## internal::PrimPermutationSet::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 30 · function

```
const pxr::SdfPath & internal::PrimPermutationSet::GetPath() const
```

AST · строки 30–33

```
32 Возвращает _path
```

<a id="sym-350407"></a>

## internal::PrimPermutationSet::AddPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 36 · function

```
void internal::PrimPermutationSet::AddPermutations(const std::vector<PrimPermutation> & perms)
```

AST · строки 36–44

```
38 Вызывает FinalizeCurrentEntries()
39 Вызывает _curEntries.reserve(perms.size())
40 Перебор — for (const PrimPermutation& perm : perms)
42   Вызывает _AddPermutation(std::make_shared<PrimPermutation>(std::move(perm)))
```

<a id="sym-350408"></a>

## internal::PrimPermutationSet::GetPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 47 · function

```
std::vector<PrimPermutationRefPtr> internal::PrimPermutationSet::GetPermutations() const
```

AST · строки 47–51

```
50 Возвращает _curEntries
```

<a id="sym-350409"></a>

## internal::PrimPermutationSet::FinalizeCurrentEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 54 · function

```
void internal::PrimPermutationSet::FinalizeCurrentEntries()
```

AST · строки 54–73

```
56 Вызывает DEBUG_PERMUTATION( "Finalizing (%zu) entries for iteration (%zu) on permutation " "set for prim <%s>\n" , _curEntries.size() , _iterationNum , _path.GetText() )
66 Перебор — for (const PrimPermutationRefPtr& primPerm : _curEntries)
68   Вызывает _prevEntries.insert(primPerm->GetUniqueId())
71 Вызывает _curEntries.clear()
72 Операция — _iterationNum++
```

<a id="sym-350410"></a>

## internal::PrimPermutationSet::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 76 · function

```
bool internal::PrimPermutationSet::IsEmpty() const
```

Возвращает результат _curEntries.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает _curEntries.empty()
```

<a id="sym-350411"></a>

## internal::PrimPermutationSet::_AddPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.cpp, строка 82 · function

```
void internal::PrimPermutationSet::_AddPermutation(const PrimPermutationRefPtr & primPerm)
```

AST · строки 82–108

```
84 Если (!TF_VERIFY(_path == primPerm->GetPath()))
86   Завершает вызов без значения
89 Объявляет — const std::string uid = primPerm->GetUniqueId();
91 Если (!_prevEntries.count(uid))
93   Вызывает _curEntries.push_back(primPerm)
95   Вызывает DEBUG_PERMUTATION( "Added permutation (%s) to prim <%s>\n" , uid.c_str() , _path.GetText() )
101 Иначе
103   Вызывает DEBUG_PERMUTATION( "Ignoring previously processed permutation (%s)\n", uid.c_str() )
```

<a id="sym-350412"></a>

## internal::PrimPermutationSet::PrimPermutationSet

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 42 · prototype

```
internal::PrimPermutationSet::PrimPermutationSet(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350405)

<a id="sym-350413"></a>

## internal::PrimPermutationSet::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 44 · prototype

```
const pxr::SdfPath & internal::PrimPermutationSet::GetPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350406)

<a id="sym-350414"></a>

## internal::PrimPermutationSet::AddPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 46 · prototype

```
void internal::PrimPermutationSet::AddPermutations(const std::vector<PrimPermutation> & perms)
```

[Разбор связанной реализации](symbols-0351.md#sym-350407)

<a id="sym-350415"></a>

## internal::PrimPermutationSet::GetPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 48 · prototype

```
std::vector<PrimPermutationRefPtr> internal::PrimPermutationSet::GetPermutations() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350408)

<a id="sym-350416"></a>

## internal::PrimPermutationSet::FinalizeCurrentEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 50 · prototype

```
void internal::PrimPermutationSet::FinalizeCurrentEntries()
```

[Разбор связанной реализации](symbols-0351.md#sym-350409)

<a id="sym-350417"></a>

## internal::PrimPermutationSet::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 52 · prototype

```
bool internal::PrimPermutationSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350410)

<a id="sym-350418"></a>

## internal::PrimPermutationSet::_AddPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/primPermutationSet.h, строка 56 · prototype

```
void internal::PrimPermutationSet::_AddPermutation(const PrimPermutationRefPtr & primPerm)
```

[Разбор связанной реализации](symbols-0351.md#sym-350411)

<a id="sym-350419"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 23 · function

```
PXR_NAMESPACE_USING_DIRECTIVE PREGEN_NAMESPACE_OPEN_SCOPE SceneDiscovery::SceneDiscovery(const pxr::UsdStageRefPtr & stage)
```

AST · строки 23–26

```
24 Инициализирует — : SceneDiscovery(stage, {})
25 Пустое тело функции.
```

<a id="sym-350420"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 28 · function

```
SceneDiscovery::SceneDiscovery(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options)
```

AST · строки 28–34

```
31 Инициализирует — : _stage(stage) , _tracker(SceneTracker::Create(_stage, options))
33 Пустое тело функции.
```

<a id="sym-350421"></a>

## SceneDiscovery::TraverseAndFindTargets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 37 · function

```
bool SceneDiscovery::TraverseAndFindTargets(SceneDiscovery::ResultMap & results)
```

AST · строки 37–104

```
39 Вызывает results.clear()
41 Если (!_stage || !_tracker)
43   Возвращает false
46 Операция — class _ScopedCallback { public: _ScopedCallback(SceneTracker& tracker, SceneTracker::TargetCreatedCallback callback) : _trackerRef(tracker) { _trackerRef.SetTargetCreatedCallback(std::move(callback)); } ~_ScopedCallback() { _trackerRef.RemoveTargetCreatedCallback(); } private: SceneTracker& _trackerRef; }
64 Объявляет — _ScopedCallback ScopedCallback( *_tracker, [&results](const pxr::SdfPath& path, const TargetUid& targetUid) { results[path].push_back(targetUid); } );
72 Объявляет — const pxr::SdfPath initialPath = _tracker->GetInitialPath();
74 Если (initialPath.IsEmpty())
76   Вызывает TF_WARN( "Failed to get initial traversal path for stage @%s@" , _stage->GetRootLayer()->GetIdentifier().c_str() )
80   Возвращает false
83 Объявляет — const pxr::UsdPrim initialPrim = _stage->GetPrimAtPath(initialPath);
84 Если (!initialPrim)
86   Вызывает TF_WARN( "Failed to get valid prim for initial path <%s> on stage @%s@" , initialPath.GetText() , _stage->GetRootLayer()->GetIdentifier().c_str() )
91   Возвращает false
94 Вызывает DEBUG_TRACKING( "Begin traversal from prim <%s>%s\n" , initialPrim.GetPrimPath().GetText() , initialPrim == _stage->GetDefaultPrim() ? " (stage default prim)" : "" )
100 Вызывает _Traverse(initialPrim)
102 Объявляет — bool success = !_tracker->HasErrors();
103 Возвращает success
```

<a id="sym-350422"></a>

## SceneDiscovery::TraverseAndFindTargets::_ScopedCallback::_ScopedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 49 · function

```
SceneDiscovery::TraverseAndFindTargets::_ScopedCallback::_ScopedCallback(SceneTracker & tracker,SceneTracker::TargetCreatedCallback callback)
```

AST · строки 49–53

```
50 Инициализирует — : _trackerRef(tracker)
52 Вызывает _trackerRef.SetTargetCreatedCallback(std::move(callback))
```

<a id="sym-350423"></a>

## SceneDiscovery::TraverseAndFindTargets::_ScopedCallback::~_ScopedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 55 · function

```
SceneDiscovery::TraverseAndFindTargets::_ScopedCallback::~_ScopedCallback()
```

Передаёт управление _trackerRef.RemoveTargetCreatedCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает _trackerRef.RemoveTargetCreatedCallback()
```

<a id="sym-350424"></a>

## SceneDiscovery::TraverseAndFindTargets::__anone05faf710102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 67 · function

```
SceneDiscovery::TraverseAndFindTargets::__anone05faf710102(const pxr::SdfPath& path, const TargetUid& targetUid)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&results]
68 Вызывает results[path].push_back(targetUid)
```

<a id="sym-350425"></a>

## SceneDiscovery::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 107 · function

```
TargetDataRefPtr SceneDiscovery::GetTargetData(const TargetUid & targetUid)
```

AST · строки 107–110

```
109 Возвращает _tracker ? _tracker->GetTargetData(targetUid) : nullptr
```

<a id="sym-350426"></a>

## SceneDiscovery::SaveDiscoveryData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 113 · function

```
bool SceneDiscovery::SaveDiscoveryData(const std::string & filename)
```

AST · строки 113–121

```
115 Если (!_stage || !_tracker)
117   Возвращает false
120 Возвращает _tracker->SaveDataLayer(filename)
```

<a id="sym-350427"></a>

## SceneDiscovery::_Traverse

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneDiscovery.cpp, строка 124 · function

```
void SceneDiscovery::_Traverse(const pxr::UsdPrim & prim)
```

AST · строки 124–152

```
126 Объявляет — TrackedPrim tracked = _tracker->StartTrackingPrim(prim);
128 Если (!tracked)
130   Завершает вызов без значения
133 Если (tracked.HasUnprocessedPermutations())
135   Цикл с условием — while(tracked.PrepareNextPermutation())
137     Вызывает _Traverse(prim)
139   Завершает вызов без значения
142 Объявляет — UsdPrimSiblingRange children = prim.GetFilteredChildren(pxr::UsdTraverseInstanceProxies( _tracker->GetOptions().traversalPredicate));
148 Перебор — for (pxr::UsdPrim childPrim : children)
150   Вызывает _Traverse(childPrim)
```

<a id="sym-350428"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 52 · function

```
TrackedPrim::TrackedPrim()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-350429"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 56 · function

```
TrackedPrim::TrackedPrim(const pxr::UsdPrim & prim,std::shared_ptr<SceneTracker> tracker)
```

AST · строки 56–76

```
57 Инициализирует — : _prim(prim) , _tracker(tracker)
61 Если (prim && tracker)
63   Выбор ветви — switch (tracker->GetOptions().discoveryMode)
65     Ветка DiscoveryMode::AllPermutations
66       Записывает в _phase значение _Phase::Started
67       Выходит из ближайшего цикла или switch — break;
68     Ветка DiscoveryMode::ComposedPermutationOnly
69       Записывает в _phase значение _Phase::Completed
70       Выходит из ближайшего цикла или switch — break;
71     Ветка default
72       Вызывает TF_CODING_ERROR("Unsupported discovery mode.")
73       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-350430"></a>

## TrackedPrim::~TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 78 · function

```
TrackedPrim::~TrackedPrim()
```

AST · строки 78–92

```
84 Если (_phase != _Phase::Invalid)
86   Если (SceneTrackerRefPtr tracker = _tracker.lock())
88     Вызывает tracker->_PopAssetOrPermutation(_prim.GetPrimPath())
89     Вызывает tracker->_PopPurpose()
```

<a id="sym-350431"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 94 · function

```
TrackedPrim::TrackedPrim(TrackedPrim && other)
```

AST · строки 94–104

```
95 Инициализирует — : _prim(other._prim) , _tracker(std::move(other._tracker)) , _permState(std::move(other._permState)) , _phase(other._phase)
101 Записывает в other._prim значение pxr::UsdPrim()
102 Записывает в other._phase значение _Phase::Invalid
103 Вызывает other._tracker.reset()
```

<a id="sym-350432"></a>

## TrackedPrim::HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 107 · function

```
bool TrackedPrim::HasUnprocessedPermutations() const
```

AST · строки 107–149

```
109 Если (_phase == _Phase::Invalid || _phase == _Phase::Completed)
111   Возвращает false
114 Объявляет — SceneTrackerRefPtr tracker = _tracker.lock();
116 Если (!tracker || !_IsUsdPrimValid())
118   Возвращает false
122 Если (_phase != _Phase::Started)
124   Вызывает TF_WARN( "Invalid call to TrackedPrim.HasUnprocessedPermutations() while " "tracking prim <%s> - perhaps PrepareNextPermutation() has already " "been invoked?" , _prim.GetPrimPath().GetText() )
130   Возвращает false
133 Если (tracker->_HasUnprocessedPermutations(_prim))
135   Записывает в _phase значение _Phase::Ready
136   Возвращает true
145 Вызывает tracker->_GatherPrimData(_prim)
147 Записывает в _phase значение _Phase::Completed
148 Возвращает false
```

<a id="sym-350433"></a>

## TrackedPrim::PrepareNextPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 152 · function

```
bool TrackedPrim::PrepareNextPermutation()
```

AST · строки 152–199

```
154 Если (_phase == _Phase::Invalid || _phase == _Phase::Completed)
156   Возвращает false
159 Объявляет — SceneTrackerRefPtr tracker = _tracker.lock();
160 Если (!tracker || !_IsUsdPrimValid())
162   Возвращает false
166 Если (_phase < _Phase::Ready)
168   Вызывает TF_WARN( "Invalid call to TrackedPrim.PrepareNextPermutation() while tracking " "prim <%s> with no permutations to prepare. Please make sure to call " "TrackedPrim.HasUnprocessedPermutations() first." , _prim.GetPrimPath().GetText() )
174   Возвращает false
177 Записывает в _phase значение _Phase::Preparing
180 Если (!_permState)
182   Записывает в _permState значение _PermutationState{ tracker->_GetCurrentPermutations(_prim) }
188 Если (_permState->currentIndex >= _permState->perms.size())
192   Возвращает false
196 Вызывает tracker->_PushPermutation(_permState->perms.at(_permState->currentIndex++))
198 Возвращает true
```

<a id="sym-350434"></a>

## TrackedPrim::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 201 · function

```
TrackedPrim::operator bool() const
```

Границы Ctags · строки 201–204

```
203 Возвращает static_cast<bool>(_prim)
```

<a id="sym-350435"></a>

## TrackedPrim::_IsUsdPrimValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 207 · function

```
bool TrackedPrim::_IsUsdPrimValid() const
```

AST · строки 207–219

```
209 Если (_prim)
211   Возвращает true
214 Вызывает TF_WARN( "Underlying USD Prim for TrackedPrim <%s> has expired." , _prim.GetPath().GetText() )
218 Возвращает false
```

<a id="sym-350436"></a>

## SceneTracker::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 223 · function

```
SceneTrackerRefPtr SceneTracker::Create(const pxr::UsdStageRefPtr & stage)
```

Возвращает результат SceneTracker::Create с аргументами stage, DiscoveryOptions{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает SceneTracker::Create(stage, DiscoveryOptions{})
```

<a id="sym-350437"></a>

## SceneTracker::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 230 · function

```
SceneTrackerRefPtr SceneTracker::Create(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options)
```

AST · строки 230–287

```
233 Если (!stage)
235   Вызывает TF_RUNTIME_ERROR("Failed to create tracker - USD stage is null.")
236   Возвращает nullptr
239 Объявляет — const std::string& discoveryPluginName = options.discoveryPluginName;
240 Объявляет — DiscoveryPluginRefPtr discoveryPlugin;
241 Если (discoveryPluginName.empty())
243   Вызывает DEBUG_TRACKING( "Initialized tracker with root layer @%s@ and " "default discovery plugin\n" , stage->GetRootLayer()->GetIdentifier().c_str() )
248   Записывает в discoveryPlugin значение DiscoveryPluginRefPtr(new DiscoveryPlugin(options))
250 Иначе
252   Объявляет — DiscoveryPluginRegistry& registry = DiscoveryPluginRegistry::GetInstance();
254   Записывает в discoveryPlugin значение registry.Create(options)
255   Если (discoveryPlugin)
257     Вызывает DEBUG_TRACKING( "Initialized tracker with root layer @%s@ and " "discovery plugin (%s)\n" , stage->GetRootLayer()->GetIdentifier().c_str() , discoveryPluginName.c_str() )
264   Иначе
266     Вызывает TF_RUNTIME_ERROR( "Failed to create SceneTracker - failed to find or " "create discovery plugin (%s)" , discoveryPluginName.c_str() )
272     Возвращает nullptr
276 Если (!discoveryPlugin->Initialize(stage))
278   Вызывает TF_RUNTIME_ERROR( "Failed to create SceneTracker - discovery plugin (%s) " "failed to initialize." , discoveryPluginName.empty() ? "default" : discoveryPluginName.c_str() )
283   Возвращает nullptr
286 Возвращает SceneTrackerRefPtr(new SceneTracker(stage, options, discoveryPlugin))
```

<a id="sym-350438"></a>

## SceneTracker::SceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 289 · function

```
SceneTracker::SceneTracker(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options,const DiscoveryPluginRefPtr & discoveryPlugin)
```

AST · строки 289–314

```
293 Инициализирует — : _stage(stage) , _options(options) , _discoveryPlugin(discoveryPlugin) , _writer(std::make_unique<LayerWriter>(stage))
298 Вызывает _SetInitialPath()
300 Если (_options.purposes.empty())
302   Записывает в _allowedPurposeMask значение 0xFF
304 Иначе
307   Обновляет _allowedPurposeMask операцией |= с (1 << 0)
309   Перебор — for (const pxr::TfToken& purpose : _options.purposes)
311     Обновляет _allowedPurposeMask операцией |= с _ToPurposeMask(purpose)
```

<a id="sym-350439"></a>

## SceneTracker::SceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 316 · function

```
SceneTracker::SceneTracker(const pxr::UsdStageRefPtr & stage)
```

AST · строки 316–322

```
317 Инициализирует — : SceneTracker( stage, DiscoveryOptions{}, DiscoveryPluginRefPtr(new DiscoveryPlugin({})))
321 Пустое тело функции.
```

<a id="sym-350440"></a>

## SceneTracker::StartTrackingPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 325 · function

```
TrackedPrim SceneTracker::StartTrackingPrim(const pxr::UsdPrim & prim)
```

AST · строки 325–439

```
327 Если (!TF_VERIFY(_stage && prim))
329   Возвращает {}
332 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
334 Если (ARCH_UNLIKELY(!_errorMark.Check(primPath)))
336   Возвращает {}
340 Объявляет — bool isFirstTrackedPrim = false;
341 Если (_firstTrackedPath.IsEmpty())
343   Записывает в _firstTrackedPath значение primPath
344   Записывает в isFirstTrackedPrim значение true
346   Если (_firstTrackedPath != _initialPath)
348     Вызывает TF_WARN( "SceneTracker starting at prim <%s> which is different " "to the provided initial path <%s>" , _firstTrackedPath.GetText() , _initialPath.GetText() )
357 Если (_discoveryPlugin->PrunePrim(prim))
359   Если (ARCH_UNLIKELY(_firstTrackedPath == primPath))
361     Вызывает TF_WARN( "The active discovery plugin pruned the initial path <%s>" , _initialPath.GetText() )
367   Вызывает DEBUG_TRACKING("Pruned prim <%s>", primPath.GetText())
369   Возвращает {}
372 Вызывает DEBUG_TRACKING( "Start tracking %s prim <%s>\n" , prim.GetTypeName().GetText() , primPath.GetText() )
380 Объявляет — PrimPermutationRefPtr authoredPerm = nullptr;
381 Если (!_visitedScenePaths.count(primPath))
383   Вызывает DEBUG_TRACKING( "Found new scene path <%s>\n" , primPath.GetText() )
388   Вызывает _visitedScenePaths.insert(primPath)
390   Объявляет — PrimPermutation perm = _discoveryPlugin->GetCurrentPrimPermutation(prim);
391   Если (!perm.IsEmpty())
393     Записывает в authoredPerm значение std::make_shared<PrimPermutation>(std::move(perm))
394     Вызывает _permState.emplace( primPath, std::make_unique<_PrimPermutationState>(authoredPerm) )
399     Вызывает DEBUG_PERMUTATION( "Got authored prim permutation (uid='%s') for prim <%s>\n" , authoredPerm->GetUniqueId().c_str() , primPath.GetText() )
411 Объявляет — const bool isAsset = _discoveryPlugin->IsAsset(prim);
412 Если (isAsset || isFirstTrackedPrim)
414   Объявляет — const ExtAssetDefinition* assetDefn = isAsset ? _GetDefinitionFromPlugin(prim) : _CreateRootDefinition(prim);
418   Если (!_PushAsset(prim, assetDefn))
420     Возвращает {}
424 Вызывает _TrackPurpose(prim)
426 Если (_options.discoveryMode == DiscoveryMode::AllPermutations)
428   Вызывает _AddPrimPermutations(prim)
430 Иначе
432   Вызывает _PushPermutation(authoredPerm)
435   Вызывает _GatherPrimData(prim)
438 Возвращает {prim, shared_from_this()}
```

<a id="sym-350441"></a>

## SceneTracker::SetTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 442 · function

```
void SceneTracker::SetTargetCreatedCallback(const TargetCreatedCallback & callback)
```

Выполняет присваивание _targetCreatedCallback из callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–445

```
444 Записывает в _targetCreatedCallback значение callback
```

<a id="sym-350442"></a>

## SceneTracker::RemoveTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 448 · function

```
void SceneTracker::RemoveTargetCreatedCallback()
```

Выполняет присваивание _targetCreatedCallback из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–451

```
450 Записывает в _targetCreatedCallback значение nullptr
```

<a id="sym-350443"></a>

## SceneTracker::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 454 · function

```
const DiscoveryOptions & SceneTracker::GetOptions() const
```

AST · строки 454–457

```
456 Возвращает _options
```

<a id="sym-350444"></a>

## SceneTracker::GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 460 · function

```
pxr::SdfPath SceneTracker::GetInitialPath() const
```

AST · строки 460–463

```
462 Возвращает _initialPath
```

<a id="sym-350445"></a>

## SceneTracker::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 466 · function

```
TargetDataRefPtr SceneTracker::GetTargetData(const TargetUid & targetUid) const
```

Возвращает результат _writer->BuildTargetData с аргументами targetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает _writer->BuildTargetData(targetUid)
```

<a id="sym-350446"></a>

## SceneTracker::HasErrors

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 472 · function

```
bool SceneTracker::HasErrors() const
```

Возвращает результат _errorMark.HasErrors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает _errorMark.HasErrors()
```

<a id="sym-350447"></a>

## SceneTracker::SaveDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 478 · function

```
bool SceneTracker::SaveDataLayer(const std::string & filename) const
```

Возвращает результат _writer->Save с аргументами filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает _writer->Save(filename)
```

<a id="sym-350448"></a>

## SceneTracker::_SetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 484 · function

```
void SceneTracker::_SetInitialPath()
```

AST · строки 484–502

```
486 Записывает в _initialPath значение [this]() -> pxr::SdfPath { // Check options if (!GetOptions().initialPath.IsEmpty()) { return GetOptions().initialPath; } // Check plugin const pxr::SdfPath pluginPath = _discoveryPlugin->GetInitialPath(); if (!pluginPath.IsEmpty()) { return pluginPath; } // Pseudo root fallback return pxr::SdfPath::AbsoluteRootPath(); }()
```

<a id="sym-350449"></a>

## SceneTracker::_SetInitialPath::__anon12cbbe850102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 487 · function

```
pxr::SdfPath SceneTracker::_SetInitialPath::__anon12cbbe850102()
```

Лямбда AST · строки 487–501

```
486 Захват лямбды — [this]
489 Если (!GetOptions().initialPath.IsEmpty())
490   Возвращает GetOptions().initialPath
494 Объявляет — const pxr::SdfPath pluginPath = _discoveryPlugin->GetInitialPath();
495 Если (!pluginPath.IsEmpty())
496   Возвращает pluginPath
500 Возвращает pxr::SdfPath::AbsoluteRootPath()
```

<a id="sym-350450"></a>

## SceneTracker::_PushAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 505 · function

```
bool SceneTracker::_PushAsset(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn)
```

AST · строки 505–600

```
509 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
511 Объявляет — auto _SetErrorMarkAndReturn = [this, &primPath]() -> bool { _errorMark.Set(primPath); return false; };
516 Если (!TF_VERIFY(prim))
518   Возвращает _SetErrorMarkAndReturn()
521 Если (ARCH_UNLIKELY(!assetDefn))
523   Вызывает TF_WARN( "Failed to push invalid asset at namespace location <%s>" " ... this prim and descendants will not be tracked." , prim.GetPrimPath().GetText() )
529   Возвращает _SetErrorMarkAndReturn()
532 Объявляет — Item* curItem = _GetCurrentItem();
534 Если (curItem)
538   Если (curItem->GetPath() == prim.GetPrimPath())
540     Вызывает DEBUG_TRACKING( "Eliding push asset request for revisited path <%s>\n" , prim.GetPrimPath().GetText() )
545     Возвращает true
553   Если (!TF_VERIFY(prim.GetPath().HasPrefix(curItem->GetPath()), "Asset prim <%s> is not a namespace descendant of the current " "asset <%s>", prim.GetPath().GetText(), curItem->GetPath().GetText()))
557     Возвращает _SetErrorMarkAndReturn()
561 Объявляет — const pxr::SdfAssetPath& assetIdentifier = assetDefn->GetIdentifier();
565 Если (!_itemStack.empty() && _options.assetIdentifierFallback != IdentifierFallbackMode::None && !util::PrimHasReferenceToAsset(prim, assetIdentifier))
569   Вызывает TF_WARN( "Prim <%s> does not reference or payload external " "asset (%s) with resolved identifier (%s)" , prim.GetPath().GetText() , assetDefn->GetUniqueId().c_str() , assetIdentifier.GetResolvedPath().c_str() )
578 Вызывает _CreateAndPushNewItem(prim, assetDefn)
580 Если (TfDebug::IsEnabled(PREGEN_TRACKING))
582   Если (_itemStack.size() == 1)
584     Вызывает DEBUG_TRACKING( "Pushed root asset (uid='%s') onto stack\n" , _GetCurrentItem()->GetUniqueId().c_str() )
589   Иначе
591     Вызывает DEBUG_TRACKING( "Pushed asset (uid='%s') onto stack - asset hierarchy is now: %s\n" , _GetCurrentItem()->GetUniqueId().c_str() , _MakeAssetHierarchyString().c_str() )
599 Возвращает true
```

<a id="sym-350451"></a>

## SceneTracker::_PushAsset::__anon12cbbe850202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 511 · function

```
bool SceneTracker::_PushAsset::__anon12cbbe850202()
```

Лямбда AST · строки 511–514

```
511 Захват лямбды — [this, &primPath]
512 Вызывает _errorMark.Set(primPath)
513 Возвращает false
```

<a id="sym-350452"></a>

## SceneTracker::_AddPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 603 · function

```
void SceneTracker::_AddPrimPermutations(const pxr::UsdPrim & prim)
```

AST · строки 603–652

```
605 Вызывает TF_AXIOM(_options.discoveryMode == DiscoveryMode::AllPermutations)
607 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
613 Вызывает _BlockNewlyDiscoveredVariantSets(prim)
615 Объявляет — const std::vector<PrimPermutation> perms = _discoveryPlugin->GetPrimPermutations(prim);
617 Вызывает DEBUG_PERMUTATION( "Discovered (%zu) permutations for prim <%s>\n" , perms.size() , primPath.GetText() )
623 Объявляет — _PrimPermutationState* state = _FindPrimPermutationState(primPath);
629 Если (perms.empty() && (!state || !state->HasPermutationSet()))
631   Завершает вызов без значения
637 Если (!state)
639   Объявляет — auto [itr, unused] = _permState.emplace(primPath, std::make_unique<_PrimPermutationState>(primPath));
641   Записывает в state значение itr->second.get()
644 Иначе
644   Если (!state->permSet)
646     Записывает в state->permSet значение std::make_unique<PrimPermutationSet>(primPath)
651 Вызывает state->permSet->AddPermutations(perms)
```

<a id="sym-350453"></a>

## SceneTracker::_FindPrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 655 · function

```
SceneTracker::_PrimPermutationState * SceneTracker::_FindPrimPermutationState(const pxr::SdfPath & path)
```

AST · строки 655–663

```
657 Если (auto itr = _permState.find(path); itr != _permState.end())
659   Возвращает itr->second.get()
662 Возвращает nullptr
```

<a id="sym-350454"></a>

## SceneTracker::_FindPrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 666 · function

```
const SceneTracker::_PrimPermutationState * SceneTracker::_FindPrimPermutationState(const pxr::SdfPath & path) const
```

AST · строки 666–674

```
668 Если (const auto itr = _permState.find(path); itr != _permState.cend())
670   Возвращает itr->second.get()
673 Возвращает nullptr
```

<a id="sym-350455"></a>

## SceneTracker::_HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 677 · function

```
bool SceneTracker::_HasUnprocessedPermutations(const pxr::UsdPrim & prim) const
```

AST · строки 677–689

```
679 Вызывает TF_AXIOM(_options.discoveryMode == DiscoveryMode::AllPermutations)
681 Если (const _PrimPermutationState* state = _FindPrimPermutationState(prim.GetPath()))
684   Объявляет — PrimPermutationSet* permSet = state->permSet.get();
685   Возвращает permSet ? !permSet->IsEmpty() : false
688 Возвращает false
```

<a id="sym-350456"></a>

## SceneTracker::_GetCurrentPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 692 · function

```
std::vector<PrimPermutationRefPtr> SceneTracker::_GetCurrentPermutations(const pxr::UsdPrim & prim)
```

AST · строки 692–697

```
694 Объявляет — _PrimPermutationState* state = _FindPrimPermutationState(prim.GetPrimPath());
695 Вызывает TF_AXIOM(state && state->HasPermutationSet())
696 Возвращает state->permSet->GetPermutations()
```

<a id="sym-350457"></a>

## SceneTracker::_PushPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 700 · function

```
void SceneTracker::_PushPermutation(const PrimPermutationRefPtr & perm)
```

AST · строки 700–753

```
702 Если (!perm)
704   Завершает вызов без значения
707 Вызывает DEBUG_TRACKING( "Push permutation (uid='%s')\n" , perm->GetUniqueId().c_str() )
714 Объявляет — UsdPrim prim = _stage->GetPrimAtPath(perm->GetPath());
715 Объявляет — Item* curItem = _GetCurrentItem();
717 Вызывает TF_AXIOM(prim && curItem)
719 Объявляет — ItemScope* curScope = curItem->GetCurrentScope();
720 Вызывает TF_AXIOM(curScope)
723 Если (_options.discoveryMode == DiscoveryMode::AllPermutations)
725   Объявляет — const _PermutationApplyResult result = _ApplyPermutationOps(perm);
727   Если (result == _PermutationApplyResult::Completed)
729     Завершает вызов без значения
731   Иначе
731     Если (ARCH_UNLIKELY(result == _PermutationApplyResult::Invalid))
733       Вызывает TF_WARN( "Failed to apply permutation (uid='%s') at <%s>" , perm->GetUniqueId().c_str() , perm->GetPath().GetText() )
738       Завершает вызов без значения
742 Объявляет — const types::int32 nextIndex = _GetNextPermutationIndex();
743 Объявляет — const ScopeHandle handle = _writer->AddPermutation( curItem, prim.GetPrimPath(), perm, nextIndex);
748 Вызывает curItem->PushScope(handle, prim.GetPath(), curScope, perm, perm->GetConsumesDescendants())
```

<a id="sym-350458"></a>

## SceneTracker::_PopAssetOrPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 756 · function

```
void SceneTracker::_PopAssetOrPermutation(const pxr::SdfPath & primPath)
```

AST · строки 756–861

```
758 Вызывает TF_AXIOM(primPath.IsAbsoluteRootOrPrimPath())
760 Объявляет — Item* curItem = _GetCurrentItem();
761 Если (!curItem)
763   Завершает вызов без значения
766 Объявляет — const pxr::SdfPath& scopePath = curItem->GetCurrentScope()->GetPath();
777 Если (_options.discoveryMode == DiscoveryMode::AllPermutations && !curItem->ContainsPermutations())
780   Если (_PrimPermutationState* state = _FindPrimPermutationState(primPath))
782     Вызывает state->permSet.reset()
788   Если (const pxr::UsdPrim prim = _stage->GetPrimAtPath(primPath))
790     Если (!util::BlockAllVariantSets(prim))
792       Вызывает TF_WARN( "Failed to block one or more variant sets on prim <%s>" , primPath.GetText() )
804 Если (scopePath != primPath)
806   Завершает вызов без значения
810 Объявляет — const std::optional<TargetUid> targetUid = _writer->GenerateOrReuseTarget(_MakeItemView());
815 Объявляет — auto _ShouldPopScope = [this, &curItem, &primPath]() -> bool { // If we are in all-permutations mode, we must keep popping scopes while // the item has more permutations to process. if (DiscoveryMode::AllPermutations == _options.discoveryMode && curItem->ContainsPermutations()) { return true; } // Or, in composed-only mode, if the scope path matches the current prim path if (DiscoveryMode::ComposedPermutationOnly == _options.discoveryMode && curItem->GetPath() != primPath) { return true; } // Otherwise we are done with the item and can remove it from the stack. return false; };
836 Если (_ShouldPopScope())
838   Вызывает DEBUG_TRACKING( "Popping item-scope (%s) <%s>\n" , curItem->GetUniqueId().c_str() , curItem->GetCurrentScope()->GetPath().GetText() )
844   Вызывает curItem->PopScope()
846 Иначе
848   Вызывает DEBUG_TRACKING( "Popping item (%s)\n" , curItem->GetUniqueId().c_str() )
853   Вызывает _identifierInfo.erase(curItem->GetIdentifier().GetResolvedPath())
854   Вызывает _itemStack.pop_back()
857 Если (targetUid && _targetCreatedCallback)
859   Вызывает _targetCreatedCallback(primPath, *targetUid)
```

<a id="sym-350459"></a>

## SceneTracker::_PopAssetOrPermutation::__anon12cbbe850302

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 816 · function

```
bool SceneTracker::_PopAssetOrPermutation::__anon12cbbe850302()
```

Лямбда AST · строки 816–834

```
815 Захват лямбды — [this, &curItem, &primPath]
819 Если (DiscoveryMode::AllPermutations == _options.discoveryMode && curItem->ContainsPermutations())
822   Возвращает true
826 Если (DiscoveryMode::ComposedPermutationOnly == _options.discoveryMode && curItem->GetPath() != primPath)
829   Возвращает true
833 Возвращает false
```

<a id="sym-350460"></a>

## SceneTracker::_PopPurpose

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 864 · function

```
void SceneTracker::_PopPurpose()
```

AST · строки 864–870

```
866 Если (!_purposeStack.empty())
868   Вызывает _purposeStack.pop_back()
```

<a id="sym-350461"></a>

## SceneTracker::_GetOverrideDepthForSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 873 · function

```
types::int32 SceneTracker::_GetOverrideDepthForSpec(const PcpPrimIndex & index,const pxr::SdfPrimSpecHandle & spec) const
```

AST · строки 873–927

```
876 Объявляет — PcpNodeRef curNode = index.GetNodeProvidingSpec(spec);
878 Цикл с условием — while (curNode.GetArcType() != PcpArcType::PcpArcTypeRoot)
880   Объявляет — const PcpArcType arcType = curNode.GetArcType();
881   Если (arcType == PcpArcType::PcpArcTypeReference || arcType == PcpArcType::PcpArcTypePayload)
884     Объявляет — const std::string resolvedPath = pxr::TfNormPath( curNode.GetLayerStack()->GetIdentifier() .rootLayer->GetResolvedPath());
889     Если (auto itr = _identifierInfo.find(resolvedPath); itr != _identifierInfo.end())
892       Возвращает itr->second.assetDepth
896   Записывает в curNode значение curNode.GetParentNode()
912 Если (curNode)
914   Объявляет — const std::string resolvedPath = pxr::TfNormPath( curNode.GetLayerStack()->GetIdentifier() .rootLayer->GetResolvedPath());
919   Если (auto itr = _identifierInfo.find(resolvedPath); itr != _identifierInfo.end())
922     Возвращает itr->second.assetDepth
926 Возвращает 0
```

<a id="sym-350462"></a>

## SceneTracker::_GatherPrimData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 930 · function

```
void SceneTracker::_GatherPrimData(const pxr::UsdPrim & prim)
```

AST · строки 930–1022

```
932 Если (!_purposeStack.empty())
934   Если (const _PurposeInfo& purposeInfo = _purposeStack.back(); !purposeInfo.isIncluded)
937     Вызывает DEBUG_TRACKING("Skipping prim <%s> due to purpose (%s)\n" , prim.GetPrimPath().GetText() , purposeInfo.purpose.GetText() )
941     Завершает вызов без значения
945 Вызывает DEBUG_TRACKING("Begin gather prim data for <%s>\n", prim.GetPrimPath().GetText())
947 Объявляет — Item* curItem = _GetCurrentItem();
951 Если (!curItem)
953   Завершает вызов без значения
956 Объявляет — ItemScope* curScope = curItem->GetCurrentScope();
957 Вызывает TF_AXIOM(curScope)
959 Объявляет — const SdfPath& primPath = prim.GetPrimPath();
963 Если (_ScopeMatchesAuthoredPermutation(curScope))
965   Вызывает _writer->AddNewScenePath(primPath)
972 Если (curItem->GetPath() == primPath && prim.IsA<pxr::UsdGeomXform>())
974   Вызывает DEBUG_TRACKING( "Ignoring overrides on asset root xform prim <%s>\n" , primPath.GetText() )
978   Завершает вызов без значения
981 Вызывает DEBUG_TRACKING( "Gathering content and overrides for prim <%s>\n" , primPath.GetText() )
987 Объявляет — const TfToken category = _discoveryPlugin->GetContentCategoryForPrim( prim, curItem->GetDefinition());
989 Если (!category.IsEmpty() && _invalidCategories.find(category) == _invalidCategories.end())
992   Если (!curScope->AddContent(category, primPath))
994     Вызывает _invalidCategories.insert(category)
996     Вызывает TF_WARN( "Ignoring invalid category identifier '%s' first encountered " "while processing prim <%s> of type (%s)" , category.GetText() , primPath.GetText() , prim.GetTypeName().GetText() )
1007 Если (curItem->ShouldCollectOverridesForPrim(primPath))
1009   Объявляет — const PcpPrimIndex index = prim.GetPrimIndex();
1010   Перебор — for (const pxr::SdfPrimSpecHandle& spec : prim.GetPrimStack())
1012     Объявляет — const types::int32 opinionDepth = _GetOverrideDepthForSpec(index, spec);
1013     Перебор — for (const pxr::SdfPropertySpecHandle& prop : spec->GetProperties())
1015       Если (!prop->IsCustom())
1017         Вызывает curScope->AddOverridePathIfNeeded(prop->GetPath(), opinionDepth)
```

<a id="sym-350463"></a>

## SceneTracker::_ApplyPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1025 · function

```
SceneTracker::_PermutationApplyResult SceneTracker::_ApplyPermutationOps(const PrimPermutationRefPtr & perm)
```

AST · строки 1025–1169

```
1027 Если (!TF_VERIFY(perm))
1029   Возвращает _PermutationApplyResult::Invalid
1032 Объявляет — Item* curItem = _GetCurrentItem();
1033 Вызывает TF_AXIOM(curItem)
1035 Вызывает DEBUG_TRACKING("Applying (%zu) permutation ops ...\n", perm->GetOps().size())
1037 Объявляет — const pxr::SdfPath& primPath = perm->GetPath();
1039 Объявляет — UsdPrim prim = _stage->GetPrimAtPath(primPath);
1040 Если (!TF_VERIFY(prim, "Got invalid/null USD prim from path <%s> held by permutation (uid='%s')" , primPath.GetText() , perm->GetUniqueId().c_str()))
1045   Возвращает _PermutationApplyResult::Invalid
1048 Объявляет — bool reblockVariantSets = false;
1049 Перебор — for (const PermutationOpRefPtr& op : perm->GetOps())
1051   Вызывает op->Apply(prim)
1055   Обновляет reblockVariantSets операцией |= с bool(std::dynamic_pointer_cast<UsdInheritPermutationOp>(op))
1058 Если (reblockVariantSets && !util::BlockAllVariantSets(prim))
1060   Вызывает TF_WARN( "Failed to block one or more variant sets on prim <%s> while " "processing permutations for asset (uid='%s')" , primPath.GetText() , curItem->GetUniqueId().c_str() )
1073 Если (_discoveryPlugin->IsAsset(prim))
1075   Объявляет — const ExtAssetDefinition* assetDefn = _GetDefinitionFromPlugin(prim);
1076   Если (!assetDefn)
1078     Возвращает _PermutationApplyResult::Invalid
1081   Если (curItem->GetUniqueId() != assetDefn->GetUniqueId())
1083     Вызывает DEBUG_TRACKING( "Asset definition changed following permutation op apply - " "current definition (uid='%s') vs new definition (uid='%s')\n" , curItem->GetUniqueId().c_str() , assetDefn->GetUniqueId().c_str() )
1093     Если (curItem->GetPath() != primPath)
1095       Возвращает _PermutationApplyResult::Completed
1100     Вызывает _identifierInfo.erase(curItem->GetIdentifier().GetResolvedPath())
1101     Объявляет — ScopeHandle handle = _writer->AssetDefinitionAdded(*assetDefn);
1103     Объявляет — const std::optional<pxr::SdfPathSet> overridePaths = _discoveryPlugin->GetOverrideCandidatePrimPaths(prim, assetDefn);
1106     Вызывает curItem->UpdateAssetDefinition(prim, assetDefn, handle, overridePaths)
1108     Вызывает _identifierInfo.insert({curItem->GetIdentifier().GetResolvedPath(), {prim.GetPath(), curItem->GetDepth()}})
1111     Вызывает _writer->AddChildAssetDependencyToParent(curItem)
1115 Если (!curItem->IsRootItem())
1117   Объявляет — const PcpNodeRef refNode = util::GetNodeReferencingAsset(prim, curItem->GetIdentifier());
1118   Если (!TF_VERIFY(refNode, "Failed to find pcp node with arc-type 'reference', that references " "identifier @%s@, as specified by asset (uid='%s')" , curItem->GetIdentifier().GetResolvedPath().c_str() , curItem->GetUniqueId().c_str()))
1124     Возвращает _PermutationApplyResult::Invalid
1130   Объявляет — std::set<std::pair<std::string, std::string>> variantsBelowRef;
1131   Объявляет — auto _VisitNode = [&](auto&& self, const PcpNodeRef& node) -> void { for (const PcpNodeRef& childNode : node.GetChildrenRange()) { if (childNode.GetArcType() == PcpArcTypeVariant) { const pxr::SdfPath& variantPath = childNode.GetPath(); variantsBelowRef.insert(variantPath.GetVariantSelection()); } self(self, childNode); } };
1143   Вызывает _VisitNode(_VisitNode, refNode)
1145   Объявляет — PermutationOpVector opsToRemove;
1146   Перебор — for (const PermutationOpRefPtr& opBase : perm->GetOps())
1148     Если (const auto op = std::dynamic_pointer_cast<UsdVariantPermutationOp>(opBase))
1150       Если (!variantsBelowRef.count(op->GetVariantSelection()))
1152         Вызывает opsToRemove.push_back(opBase)
1161   Вызывает perm->RemoveOps(opsToRemove)
1162   Если (perm->IsEmpty())
1164     Возвращает _PermutationApplyResult::Completed
1168 Возвращает _PermutationApplyResult::InProgress
```

<a id="sym-350464"></a>

## SceneTracker::_ApplyPermutationOps::__anon12cbbe850402

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1132 · function

```
void SceneTracker::_ApplyPermutationOps::__anon12cbbe850402(auto&& self, const PcpNodeRef& node)
```

Лямбда AST · строки 1132–1142

```
1131 Захват лямбды — [&]
1133 Перебор — for (const PcpNodeRef& childNode : node.GetChildrenRange())
1135   Если (childNode.GetArcType() == PcpArcTypeVariant)
1137     Объявляет — const pxr::SdfPath& variantPath = childNode.GetPath();
1138     Вызывает variantsBelowRef.insert(variantPath.GetVariantSelection())
1140   Вызывает self(self, childNode)
```

<a id="sym-350465"></a>

## SceneTracker::_BlockNewlyDiscoveredVariantSets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1172 · function

```
void SceneTracker::_BlockNewlyDiscoveredVariantSets(const pxr::UsdPrim & prim)
```

AST · строки 1172–1205

```
1174 Объявляет — const pxr::SdfPath& primPath = prim.GetPrimPath();
1176 Объявляет — _PrimPermutationState* state = _FindPrimPermutationState(primPath);
1177 Если (!state)
1179   Завершает вызов без значения
1182 Объявляет — pxr::UsdVariantSets variantSets = prim.GetVariantSets();
1183 Перебор — for (const std::string& variantSetName : variantSets.GetNames())
1185   Если (!state->blockedVariantSets.count(variantSetName))
1187     Вызывает DEBUG_TRACKING( "Blocking newly discovered variant set (%s)\n" , variantSetName.c_str() )
1192     Объявляет — pxr::UsdVariantSet variantSet = variantSets.GetVariantSet(variantSetName);
1193     Если (!variantSet.BlockVariantSelection())
1195       Вызывает TF_WARN( "Failed to block variant set (%s) on prim <%s>" , variantSetName.c_str() , primPath.GetText() )
1202     Вызывает state->blockedVariantSets.insert(variantSetName)
```

<a id="sym-350466"></a>

## SceneTracker::_GetCurrentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1208 · function

```
Item * SceneTracker::_GetCurrentItem()
```

AST · строки 1208–1211

```
1210 Возвращает _itemStack.empty() ? nullptr : _itemStack.back().get()
```

<a id="sym-350467"></a>

## SceneTracker::_GetCurrentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1214 · function

```
const Item * SceneTracker::_GetCurrentItem() const
```

AST · строки 1214–1217

```
1216 Возвращает _itemStack.empty() ? nullptr : _itemStack.back().get()
```

<a id="sym-350468"></a>

## SceneTracker::_GetNextPermutationIndex

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1220 · function

```
types::int32 SceneTracker::_GetNextPermutationIndex() const
```

AST · строки 1220–1229

```
1222 Если (const Item* curItem = _GetCurrentItem())
1224   Возвращает static_cast<types::int32>(curItem->NumScopes())
1227 Вызывает TF_AXIOM(false)
1228 Возвращает -1
```

<a id="sym-350469"></a>

## SceneTracker::_GetDefinitionFromPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1232 · function

```
const ExtAssetDefinition * SceneTracker::_GetDefinitionFromPlugin(const pxr::UsdPrim & prim)
```

AST · строки 1232–1236

```
1234 Объявляет — AssetDefinitionRegistry& registry = AssetDefinitionRegistry::GetInstance();
1235 Возвращает registry.AddDefinition(_discoveryPlugin->GetAssetDefinition(prim))
```

<a id="sym-350470"></a>

## SceneTracker::_CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1239 · function

```
const ExtAssetDefinition * SceneTracker::_CreateRootDefinition(const pxr::UsdPrim & prim)
```

AST · строки 1239–1243

```
1241 Объявляет — AssetDefinitionRegistry& registry = AssetDefinitionRegistry::GetInstance();
1242 Возвращает registry.AddDefinition(_discoveryPlugin->CreateRootDefinition(prim))
```

<a id="sym-350471"></a>

## SceneTracker::_CreateAndPushNewItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1246 · function

```
void SceneTracker::_CreateAndPushNewItem(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn)
```

AST · строки 1246–1278

```
1250 Вызывает TF_AXIOM(prim && assetDefn)
1252 Объявляет — ScopeHandle handle = _writer->AssetDefinitionAdded(*assetDefn);
1254 Объявляет — const std::optional<pxr::SdfPathSet> overridePaths = _discoveryPlugin->GetOverrideCandidatePrimPaths(prim, assetDefn);
1257 Объявляет — Item* parentItem = _GetCurrentItem();
1258 Объявляет — auto newItem = std::make_unique<Item>( prim, assetDefn, handle, parentItem, overridePaths);
1270 Вызывает _identifierInfo.insert_or_assign( assetDefn->GetIdentifier().GetResolvedPath(), _IdentifierEntry{ prim.GetPrimPath(), newItem->GetDepth() } )
1275 Вызывает _itemStack.push_back(std::move(newItem))
1277 Вызывает _writer->AddChildAssetDependencyToParent(_GetCurrentItem())
```

<a id="sym-350472"></a>

## SceneTracker::_ScopeMatchesAuthoredPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1281 · function

```
bool SceneTracker::_ScopeMatchesAuthoredPermutation(const ItemScope * itemScope) const
```

AST · строки 1281–1299

```
1286 Объявляет — const PrimPermutationConstRefPtr itemPerm = itemScope->GetPermutation();
1287 Если (!itemPerm)
1289   Возвращает true
1292 Объявляет — const _PrimPermutationState* state = _FindPrimPermutationState(itemScope->GetPath());
1293 Если (!state || !state->authoredPerm)
1295   Возвращает true
1298 Возвращает state->authoredPerm->GetUniqueId() == itemPerm->GetUniqueId()
```

<a id="sym-350473"></a>

## SceneTracker::_TrackPurpose

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1302 · function

```
void SceneTracker::_TrackPurpose(const pxr::UsdPrim & prim)
```

AST · строки 1302–1346

```
1304 Объявляет — const _PurposeInfo parent = _purposeStack.empty() ? _PurposeInfo{pxr::UsdGeomTokens->default_, false} : _purposeStack.back();
1309 Объявляет — pxr::UsdGeomImageable img(prim);
1311 Объявляет — pxr::TfToken authoredPurpose;
1312 Если (img)
1314   Объявляет — pxr::UsdAttribute attr = img.GetPurposeAttr();
1315   Если (attr.HasAuthoredValue())
1317     Вызывает attr.Get(&authoredPurpose)
1321 Объявляет — _PurposeInfo result;
1323 Если (!authoredPurpose.IsEmpty())
1325   Записывает в result значение { authoredPurpose, true }
1327 Иначе
1327   Если (parent.hasAuthoredPurpose)
1329     Записывает в result значение parent
1331   Иначе
1333     Объявляет — pxr::TfToken fallback = pxr::UsdGeomTokens->default_;
1334     Если (img)
1336       Вызывает img.GetPurposeAttr().Get(&fallback)
1339     Записывает в result значение { fallback, false }
1342 Записывает в result.mask значение _ToPurposeMask(result.purpose)
1343 Записывает в result.isIncluded значение (_allowedPurposeMask & result.mask) != 0
1345 Вызывает _purposeStack.push_back(result)
```

<a id="sym-350474"></a>

## SceneTracker::_MakeAssetHierarchyString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1349 · function

```
std::string SceneTracker::_MakeAssetHierarchyString() const
```

AST · строки 1349–1362

```
1351 Объявляет — std::ostringstream oss;
1352 Цикл — for (size_t i = 0; i < _itemStack.size(); ++i)
1354   Операция — oss << _itemStack[i]->GetUniqueId()
1355   Если (i != _itemStack.size() - 1)
1357     Операция — oss << " > "
1361 Возвращает oss.str()
```

<a id="sym-350475"></a>

## SceneTracker::_MakeItemView

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1365 · function

```
pxr::TfSpan<Item * > SceneTracker::_MakeItemView() const
```

AST · строки 1365–1375

```
1367 Вызывает _itemStore.clear()
1368 Вызывает _itemStore.reserve(_itemStack.size())
1369 Перебор — for (const auto& item : _itemStack)
1371   Вызывает _itemStore.push_back(item.get())
1374 Возвращает pxr::TfMakeSpan(_itemStore)
```

<a id="sym-350476"></a>

## SceneTracker::_PrimPermutationState::_PrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1377 · function

```
SceneTracker::_PrimPermutationState::_PrimPermutationState(const PrimPermutationConstRefPtr & authoredPerm)
```

Границы Ctags · строки 1377–1381

```
1380 Пустое тело функции.
```

<a id="sym-350477"></a>

## SceneTracker::_PrimPermutationState::_PrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1383 · function

```
SceneTracker::_PrimPermutationState::_PrimPermutationState(const pxr::SdfPath & path)
```

Границы Ctags · строки 1383–1386

```
1385 Пустое тело функции.
```

<a id="sym-350478"></a>

## SceneTracker::_PrimPermutationState::HasAuthoredPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1389 · function

```
bool SceneTracker::_PrimPermutationState::HasAuthoredPermutation() const
```

Результат определяет оператор != для левого операнда authoredPerm и правого операнда nullptr.

Границы Ctags · строки 1389–1392

```
1391 Возвращает authoredPerm != nullptr
```

<a id="sym-350479"></a>

## SceneTracker::_PrimPermutationState::HasPermutationSet

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1395 · function

```
bool SceneTracker::_PrimPermutationState::HasPermutationSet() const
```

Результат определяет оператор != для левого операнда permSet и правого операнда nullptr.

Границы Ctags · строки 1395–1398

```
1397 Возвращает permSet != nullptr
```

<a id="sym-350480"></a>

## SceneTracker::_ToPurposeMask

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/sceneTracker.cpp, строка 1401 · function

```
SceneTracker::_PurposeMask SceneTracker::_ToPurposeMask(const pxr::TfToken & purpose)
```

AST · строки 1401–1408

```
1403 Если (purpose == pxr::UsdGeomTokens->default_)
1403   Возвращает 1 << 0
1404 Если (purpose == pxr::UsdGeomTokens->render)
1404   Возвращает 1 << 1
1405 Если (purpose == pxr::UsdGeomTokens->proxy)
1405   Возвращает 1 << 2
1406 Если (purpose == pxr::UsdGeomTokens->guide)
1406   Возвращает 1 << 3
1407 Возвращает 0
```

<a id="sym-350481"></a>

## StorageOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storageOptions.cpp, строка 12 · function

```
PREGEN_NAMESPACE_OPEN_SCOPE bool StorageOptions::operator ==(const StorageOptions & rhs) const
```

AST · строки 12–18

```
14 Возвращает storagePluginName == rhs.storagePluginName && manifestDir == rhs.manifestDir && packageSubPathTemplate == rhs.packageSubPathTemplate
```

<a id="sym-350482"></a>

## StorageOptions::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storageOptions.cpp, строка 21 · function

```
bool StorageOptions::operator !=(const StorageOptions & rhs) const
```

AST · строки 21–24

```
23 Возвращает !(*this == rhs)
```

<a id="sym-350483"></a>

## StorageOptions::DumpToString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storageOptions.cpp, строка 27 · function

```
std::string StorageOptions::DumpToString() const
```

AST · строки 27–45

```
29 Объявляет — std::ostringstream os;
31 Операция — os << "StorageOptions {\n"
33 Операция — os << "  storagePluginName: \"" << storagePluginName << "\"\n"
36 Операция — os << "  manifestDir: \"" << manifestDir << "\"\n"
39 Операция — os << "  packageSubPathTemplate: \"" << packageSubPathTemplate << "\"\n"
42 Операция — os << "}"
44 Возвращает os.str()
```

<a id="sym-350484"></a>

## __anonc01262cf0111::SanitizePackageSegment

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 34 · function

```
std::string __anonc01262cf0111::SanitizePackageSegment(const std::string & inValue)
```

AST · строки 34–53

```
36 Объявляет — std::string result;
37 Вызывает result.reserve(inValue.size())
39 Перебор — for (char character : inValue)
41   Объявляет — const unsigned char unsignedChar = static_cast<unsigned char>(character);
42   Если (std::isalnum(unsignedChar) || character == '_')
44     Вызывает result.push_back(character)
46   Иначе
48     Вызывает result.push_back('_')
52 Возвращает result
```

<a id="sym-350485"></a>

## __anonc01262cf0111::StringifyMetadataValue

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 59 · function

```
std::string __anonc01262cf0111::StringifyMetadataValue(const pxr::VtValue & value)
```

AST · строки 59–88

```
61 Если (value.IsEmpty())
63   Возвращает {}
65 Если (value.IsHolding<pxr::VtDictionary>())
67   Возвращает {}
69 Если (value.IsArrayValued())
71   Возвращает {}
73 Если (value.IsHolding<std::string>())
75   Возвращает value.UncheckedGet<std::string>()
77 Если (value.IsHolding<pxr::TfToken>())
79   Возвращает value.UncheckedGet<pxr::TfToken>().GetString()
85 Объявляет — std::ostringstream os;
86 Операция — os << value
87 Возвращает os.str()
```

<a id="sym-350486"></a>

## __anonc01262cf0111::LookupMetadataPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 93 · function

```
std::optional<pxr::VtValue> __anonc01262cf0111::LookupMetadataPath(const pxr::VtDictionary & rootDict,const std::string & path)
```

AST · строки 93–147

```
97 Если (path.empty())
99   Возвращает std::nullopt
102 Объявляет — const pxr::VtDictionary* currentDict = &rootDict;
103 Объявляет — std::size_t segmentStart = 0;
104 Цикл с условием — while (segmentStart <= path.size())
106   Объявляет — std::size_t separator = path.find(':', segmentStart);
107   Если (separator == std::string::npos)
109     Записывает в separator значение path.size()
111   Объявляет — const std::string segment = path.substr(segmentStart, separator - segmentStart);
112   Если (segment.empty())
114     Возвращает std::nullopt
117   Если (!currentDict)
119     Возвращает std::nullopt
122   Объявляет — const auto entry = currentDict->find(segment);
123   Если (entry == currentDict->end())
125     Возвращает std::nullopt
128   Объявляет — const bool isLastSegment = (separator >= path.size());
129   Если (isLastSegment)
131     Возвращает entry->second
135   Если (entry->second.IsHolding<pxr::VtDictionary>())
137     Записывает в currentDict значение &entry->second.UncheckedGet<pxr::VtDictionary>()
139   Иначе
141     Возвращает std::nullopt
143   Записывает в segmentStart значение separator + 1
146 Возвращает std::nullopt
```

<a id="sym-350487"></a>

## __anonc01262cf0111::ResolveRawPlaceholder

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 153 · function

```
std::string __anonc01262cf0111::ResolveRawPlaceholder(const std::string & key,const TargetUid & targetUid,const ExtAssetDefinition * leafDefinition,const std::string & assetType,const std::unordered_map<std::string,std::string> & extraSubstitutions)
```

AST · строки 153–214

```
160 Объявляет — const auto extraIt = extraSubstitutions.find(key);
161 Если (extraIt != extraSubstitutions.end())
163   Возвращает extraIt->second
166 Если (key == "DEFINITION_NAME")
168   Возвращает leafDefinition ? leafDefinition->GetName() : std::string{}
170 Если (key == "DEFINITION_VERSION")
172   Возвращает leafDefinition ? leafDefinition->GetVersion() : std::string{}
174 Если (key == "DEFINITION_UID")
176   Возвращает leafDefinition ? leafDefinition->GetUniqueId() : std::string{}
178 Если (key == "PERMUTATION_ID")
180   Возвращает targetUid.GetPermutationUid()
182 Если (key == "ASSET_TYPE")
184   Возвращает assetType
192 Объявляет — static const std::string metadataPrefix = "METADATA:";
193 Если (key.rfind(metadataPrefix, 0) == 0)
195   Если (!leafDefinition || !leafDefinition->HasMetadata())
197     Возвращает {}
200   Объявляет — const std::string metadataPath = key.substr(metadataPrefix.size());
201   Объявляет — const std::optional<pxr::VtValue> resolved = LookupMetadataPath( *leafDefinition->GetMetadata(), metadataPath);
203   Если (!resolved.has_value())
205     Возвращает {}
208   Возвращает StringifyMetadataValue(*resolved)
213 Возвращает {}
```

<a id="sym-350488"></a>

## __anonc01262cf0111::WarnLegacyTemplateOnce

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 220 · function

```
void __anonc01262cf0111::WarnLegacyTemplateOnce(const std::string & legacyTemplate,const std::string & migratedTemplate)
```

AST · строки 220–244

```
224 Объявляет — static std::mutex warnedMutex;
225 Объявляет — static std::unordered_set<std::string> warnedTemplates;
228 Объявляет — std::scoped_lock lock(warnedMutex);
229 Если (!warnedTemplates.insert(legacyTemplate).second)
231   Завершает вызов без значения
235 Вызывает TF_WARN( "[USDPregen] Package sub-path template uses the deprecated " "`${KEY}` placeholder form. Auto-migrating to the new " "`${$KEY}` form for this resolve. Note that support for the old format " "may be removed in the future.\n" "  before: %s\n" "  after:  %s", legacyTemplate.c_str(), migratedTemplate.c_str())
```

<a id="sym-350489"></a>

## __anonc01262cf0111::MigrateLegacyPlaceholders

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 256 · function

```
std::string __anonc01262cf0111::MigrateLegacyPlaceholders(const std::string & templateStr)
```

AST · строки 256–312

```
258 Объявляет — std::string result;
259 Вызывает result.reserve(templateStr.size())
261 Объявляет — bool didMigrate = false;
262 Объявляет — std::size_t cursor = 0;
263 Цикл с условием — while (cursor < templateStr.size())
265   Объявляет — const char character = templateStr[cursor];
266   Если (character == '$' && (cursor + 1) < templateStr.size() && templateStr[cursor + 1] == '{')
270     Объявляет — const std::size_t closeIndex = templateStr.find('}', cursor + 2);
271     Если (closeIndex != std::string::npos)
273       Объявляет — const std::string blockContent = templateStr.substr(cursor + 2, closeIndex - (cursor + 2));
276       Объявляет — bool looksLegacy = !blockContent.empty();
277       Перебор — for (char identChar : blockContent)
279         Объявляет — const unsigned char unsignedChar = static_cast<unsigned char>(identChar);
281         Если (!std::isalnum(unsignedChar) && identChar != '_' && identChar != ':')
285           Записывает в looksLegacy значение false
286           Выходит из ближайшего цикла или switch — break;
290       Если (looksLegacy)
292         Обновляет result операцией += с "${$"
293         Обновляет result операцией += с blockContent
294         Обновляет result операцией += с '}'
295         Записывает в didMigrate значение true
296         Записывает в cursor значение closeIndex + 1
297         Переходит к следующей итерации — continue;
302   Вызывает result.push_back(character)
303   Операция — ++cursor
306 Если (didMigrate)
308   Вызывает WarnLegacyTemplateOnce(templateStr, result)
311 Возвращает result
```

<a id="sym-350490"></a>

## __anonc01262cf0111::ResolveBlock

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 328 · function

```
std::string __anonc01262cf0111::ResolveBlock(const std::string & blockContent,const TargetUid & targetUid,const ExtAssetDefinition * leafDefinition,const std::string & assetType,const std::unordered_map<std::string,std::string> & extraSubstitutions)
```

AST · строки 328–399

```
335 Объявляет — std::string result;
336 Вызывает result.reserve(blockContent.size())
337 Объявляет — bool anyEmpty = false;
339 Объявляет — std::size_t cursor = 0;
340 Цикл с условием — while (cursor < blockContent.size())
342   Объявляет — const char character = blockContent[cursor];
343   Если (character == '$' && (cursor + 1) < blockContent.size())
347     Объявляет — std::size_t identStart = cursor + 1;
348     Объявляет — std::size_t identEnd = identStart;
349     Цикл с условием — while (identEnd < blockContent.size())
351       Объявляет — const char identCharacter = blockContent[identEnd];
352       Объявляет — const unsigned char unsignedChar = static_cast<unsigned char>(identCharacter);
354       Если (std::isalnum(unsignedChar) || identCharacter == '_' || identCharacter == ':')
358         Операция — ++identEnd
360       Иначе
362         Выходит из ближайшего цикла или switch — break;
366     Если (identEnd > identStart)
368       Объявляет — const std::string identifier = blockContent.substr(identStart, identEnd - identStart);
370       Объявляет — const std::string rawValue = ResolveRawPlaceholder( identifier, targetUid, leafDefinition, assetType, extraSubstitutions);
376       Если (rawValue.empty())
378         Записывает в anyEmpty значение true
380       Иначе
382         Обновляет result операцией += с SanitizePackageSegment(rawValue)
384       Записывает в cursor значение identEnd
385       Переходит к следующей итерации — continue;
390   Вызывает result.push_back(character)
391   Операция — ++cursor
394 Если (anyEmpty)
396   Возвращает {}
398 Возвращает result
```

<a id="sym-350491"></a>

## __anonc01262cf0111::CollapseSlashesAndTrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 402 · function

```
void __anonc01262cf0111::CollapseSlashesAndTrim(std::string & path)
```

AST · строки 402–430

```
404 Объявляет — std::string collapsed;
405 Вызывает collapsed.reserve(path.size())
406 Объявляет — bool previousWasSlash = false;
407 Перебор — for (char character : path)
409   Если (character == '/')
411     Если (previousWasSlash)
413       Переходит к следующей итерации — continue;
415     Записывает в previousWasSlash значение true
417   Иначе
419     Записывает в previousWasSlash значение false
421   Вызывает collapsed.push_back(character)
424 Если (!collapsed.empty() && collapsed.back() == '/')
426   Вызывает collapsed.pop_back()
429 Записывает в path значение std::move(collapsed)
```

<a id="sym-350492"></a>

## StoragePlugin::StoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 433 · function

```
StoragePlugin::StoragePlugin(const StorageOptions & options)
```

AST · строки 433–436

```
434 Инициализирует — : _options(options)
435 Пустое тело функции.
```

<a id="sym-350493"></a>

## StoragePlugin::~StoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 439 · prototype

```
StoragePlugin::~StoragePlugin()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350494"></a>

## StoragePlugin::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 443 · function

```
bool StoragePlugin::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 443–446

```
445 Возвращает true
```

<a id="sym-350495"></a>

## StoragePlugin::Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 450 · function

```
bool StoragePlugin::Shutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–453

```
452 Возвращает true
```

<a id="sym-350496"></a>

## StoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 457 · function

```
ManifestSaveResult StoragePlugin::PersistManifestPayload(const TargetUid & targetUid)
```

AST · строки 457–460

```
459 Возвращает {}
```

<a id="sym-350497"></a>

## StoragePlugin::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 463 · function

```
const StorageOptions & StoragePlugin::GetOptions() const
```

AST · строки 463–466

```
465 Возвращает _options
```

<a id="sym-350498"></a>

## StoragePlugin::DefaultPackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 470 · function

```
const std::string & StoragePlugin::DefaultPackageSubPathTemplate()
```

AST · строки 470–475

```
472 Объявляет — static const std::string sTemplate = "assets/${$DEFINITION_NAME}/${versions/$DEFINITION_VERSION}/${permutations/id_$PERMUTATION_ID}";
474 Возвращает sTemplate
```

<a id="sym-350499"></a>

## StoragePlugin::EmptyValueSentinel

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 479 · function

```
const std::string & StoragePlugin::EmptyValueSentinel()
```

AST · строки 479–483

```
481 Объявляет — static const std::string sSentinel = "_";
482 Возвращает sSentinel
```

<a id="sym-350500"></a>

## StoragePlugin::ResolvePackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePlugin.cpp, строка 487 · function

```
std::string StoragePlugin::ResolvePackageSubPathTemplate(const std::string & templateStr,const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType,const std::unordered_map<std::string,std::string> & extraSubstitutions)
```

AST · строки 487–539

```
494 Объявляет — const ExtAssetDefinition* leafDefinition = definitions.empty() ? nullptr : definitions.back();
503 Объявляет — const std::string migratedTemplate = MigrateLegacyPlaceholders(templateStr);
505 Объявляет — std::string result;
506 Вызывает result.reserve(migratedTemplate.size())
508 Объявляет — std::size_t cursor = 0;
509 Цикл с условием — while (cursor < migratedTemplate.size())
512   Объявляет — const char character = migratedTemplate[cursor];
513   Если (character == '$' && (cursor + 1) < migratedTemplate.size() && migratedTemplate[cursor + 1] == '{')
515     Объявляет — const std::size_t closeIndex = migratedTemplate.find('}', cursor + 2);
516     Если (closeIndex != std::string::npos)
518       Объявляет — const std::string blockContent = migratedTemplate.substr(cursor + 2, closeIndex - (cursor + 2));
521       Обновляет result операцией += с ResolveBlock( blockContent, targetUid, leafDefinition, assetType, extraSubstitutions)
527       Записывает в cursor значение closeIndex + 1
528       Переходит к следующей итерации — continue;
533   Вызывает result.push_back(character)
534   Операция — ++cursor
537 Вызывает CollapseSlashesAndTrim(result)
538 Возвращает result
```

<a id="sym-350501"></a>

## TF_INSTANTIATE_SINGLETON

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 40 · prototype

```
PREGEN_NAMESPACE_USING_DIRECTIVE TF_INSTANTIATE_SINGLETON(StoragePluginRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1868)

<a id="sym-350502"></a>

## __anon34aadf680111::_IsReservedPluginName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 46 · function

```
bool __anon34aadf680111::_IsReservedPluginName(const std::string & inName)
```

Возвращает результат pxr::TfStringStartsWith с аргументами inName, _tokens->builtin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает pxr::TfStringStartsWith(inName, _tokens->builtin)
```

<a id="sym-350503"></a>

## StoragePluginRegistry::StoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 52 · function

```
StoragePluginRegistry::StoragePluginRegistry()
```

AST · строки 52–65

```
54 Объявляет — const bool inserted = _registry.emplace(_tokens->jsonStorage, [](const StorageOptions& options) -> StoragePlugin* { return new JsonStoragePlugin(options); } ).second;
61 Если (!inserted)
63   Вызывает TF_WARN("Failed to register built-in storage plugin '%s'", _tokens->jsonStorage.GetText())
```

<a id="sym-350504"></a>

## StoragePluginRegistry::StoragePluginRegistry::__anon34aadf680202

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 56 · function

```
StoragePlugin * StoragePluginRegistry::StoragePluginRegistry::__anon34aadf680202(const StorageOptions& options)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает new JsonStoragePlugin(options)
```

<a id="sym-350505"></a>

## StoragePluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 69 · function

```
bool StoragePluginRegistry::RegisterFactory(const std::string & pluginName,FactoryFn fn)
```

AST · строки 69–94

```
71 Если (pluginName.empty() || !fn)
73   Вызывает TF_WARN("Failed to register factory with invalid name and/or callback")
74   Возвращает false
77 Если (_IsReservedPluginName(pluginName))
79   Вызывает TF_WARN( "Failed to register storage plugin (%s): '%s' is a reserved prefix." , pluginName.c_str() , _tokens->builtin.GetText() )
84   Возвращает false
87 Вызывает DEBUG_REGISTRY( "Registering storage plugin (%s)\n" , pluginName.c_str() )
92 Объявляет — auto [itr, inserted] = _registry.emplace(pluginName, fn);
93 Возвращает inserted
```

<a id="sym-350506"></a>

## StoragePluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 97 · function

```
StoragePluginRefPtr StoragePluginRegistry::Create(const StorageOptions & options) const
```

AST · строки 97–123

```
99 Вызывает pxr::TfRegistryManager::GetInstance().SubscribeTo<StoragePluginRegistry>()
101 Объявляет — const std::string& effectivePluginName = options.storagePluginName.empty() ? _tokens->jsonStorage.GetString() : options.storagePluginName;
105 Объявляет — auto itr = _registry.find(effectivePluginName);
106 Если (itr == _registry.end() || itr->second == nullptr)
108   Вызывает TF_WARN( "Failed to find a valid factory function for requested " "pregen storage plugin (%s)\n" , effectivePluginName.c_str() )
114   Возвращает nullptr
117 Вызывает DEBUG_REGISTRY( "Creating storage plugin instance (%s)\n" , effectivePluginName.c_str() )
122 Возвращает StoragePluginRefPtr(itr->second(options))
```

<a id="sym-350507"></a>

## StoragePluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/storagePluginRegistry.cpp, строка 126 · function

```
StoragePluginRegistry & StoragePluginRegistry::GetInstance()
```

Границы Ctags · строки 126–129

```
128 Возвращает TfSingleton<StoragePluginRegistry>::GetInstance()
```

<a id="sym-350508"></a>

## TargetUid::TargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 24 · function

```
PXR_NAMESPACE_USING_DIRECTIVE PREGEN_NAMESPACE_OPEN_SCOPE TargetUid::TargetUid(const std::string & definitionUid)
```

AST · строки 24–27

```
25 Инициализирует — : _definitionUid(definitionUid)
26 Пустое тело функции.
```

<a id="sym-350509"></a>

## TargetUid::TargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 29 · function

```
TargetUid::TargetUid(const std::string & definitionUid,const std::string & permutationUid)
```

AST · строки 29–34

```
31 Инициализирует — : _definitionUid(definitionUid) , _permutationUid(permutationUid)
33 Пустое тело функции.
```

<a id="sym-350510"></a>

## TargetUid::GetDefinitionUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 37 · function

```
std::string TargetUid::GetDefinitionUid() const
```

Возвращает результат _definitionUid.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает _definitionUid.GetString()
```

<a id="sym-350511"></a>

## TargetUid::GetPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 43 · function

```
std::string TargetUid::GetPermutationUid() const
```

Возвращает результат _permutationUid.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает _permutationUid.GetString()
```

<a id="sym-350512"></a>

## TargetUid::HasPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 49 · function

```
bool TargetUid::HasPermutationUid() const
```

AST · строки 49–52

```
51 Возвращает !_permutationUid.IsEmpty()
```

<a id="sym-350513"></a>

## TargetUid::GetString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 55 · function

```
std::string TargetUid::GetString() const
```

Возвращает результат pxr::TfStringify с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает pxr::TfStringify(*this)
```

<a id="sym-350514"></a>

## TargetUid::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 61 · function

```
bool TargetUid::IsValid() const
```

AST · строки 61–64

```
63 Возвращает !_definitionUid.IsEmpty()
```

<a id="sym-350515"></a>

## TargetUid::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 66 · function

```
TargetUid::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–69

```
68 Возвращает IsValid()
```

<a id="sym-350516"></a>

## TargetUid::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 72 · function

```
bool TargetUid::operator ==(const TargetUid & rhs) const
```

AST · строки 72–76

```
74 Возвращает _definitionUid == rhs._definitionUid && _permutationUid == rhs._permutationUid
```

<a id="sym-350517"></a>

## TargetUid::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 79 · function

```
bool TargetUid::operator !=(const TargetUid & rhs) const
```

AST · строки 79–82

```
81 Возвращает !(*this == rhs)
```

<a id="sym-350518"></a>

## TargetUid::operator <

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 85 · function

```
bool TargetUid::operator <(const TargetUid & rhs) const
```

AST · строки 85–93

```
87 Если (_definitionUid != rhs._definitionUid)
89   Возвращает _definitionUid < rhs._definitionUid
92 Возвращает _permutationUid < rhs._permutationUid
```

<a id="sym-350519"></a>

## operator <<

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 95 · function

```
std::ostream & operator <<(std::ostream & os,const TargetUid & targetUid)
```

Границы Ctags · строки 95–105

```
97 Операция — os << targetUid.GetDefinitionUid()
99 Если (targetUid.HasPermutationUid())
101   Операция — os << "_" << targetUid.GetPermutationUid()
104 Возвращает os
```

<a id="sym-350520"></a>

## TargetUid::ConvertToUsdPrimName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 109 · function

```
TfToken TargetUid::ConvertToUsdPrimName(const TargetUid & targetUid)
```

AST · строки 109–117

```
111 Если (!TF_VERIFY(targetUid.IsValid()))
113   Возвращает {}
116 Возвращает pxr::TfToken(pxr::TfMakeValidIdentifier(pxr::TfStringify(targetUid)))
```

<a id="sym-350521"></a>

## TargetDefinitionEntry::TargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 119 · function

```
TargetDefinitionEntry::TargetDefinitionEntry(const std::string & defnUid,const pxr::SdfPath & scenePath)
```

AST · строки 119–125

```
122 Инициализирует — : _defnUid(defnUid) , _scenePath(scenePath)
124 Пустое тело функции.
```

<a id="sym-350522"></a>

## TargetDefinitionEntry::TargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 127 · function

```
TargetDefinitionEntry::TargetDefinitionEntry(const std::string & defnUid,const pxr::SdfPath & scenePath,PermutationOpVector permutationOps)
```

AST · строки 127–135

```
131 Инициализирует — : _defnUid(defnUid) , _scenePath(scenePath) , _permutationOps(std::move(permutationOps))
134 Пустое тело функции.
```

<a id="sym-350523"></a>

## TargetDefinitionEntry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 138 · function

```
const ExtAssetDefinition * TargetDefinitionEntry::GetDefinition() const
```

AST · строки 138–142

```
140 Объявляет — AssetDefinitionRegistry& registry = AssetDefinitionRegistry::GetInstance();
141 Возвращает registry.GetDefinition(_defnUid)
```

<a id="sym-350524"></a>

## TargetDefinitionEntry::GetScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 145 · function

```
const pxr::SdfPath & TargetDefinitionEntry::GetScenePath() const
```

AST · строки 145–148

```
147 Возвращает _scenePath
```

<a id="sym-350525"></a>

## TargetDefinitionEntry::GetPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 151 · function

```
const PermutationOpVector & TargetDefinitionEntry::GetPermutationOps() const
```

AST · строки 151–154

```
153 Возвращает _permutationOps
```

<a id="sym-350526"></a>

## TargetData::TargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 156 · function

```
TargetData::TargetData(const TargetUid & targetUid)
```

AST · строки 156–159

```
157 Инициализирует — : _targetUid(targetUid)
158 Пустое тело функции.
```

<a id="sym-350527"></a>

## TargetData::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 162 · function

```
TargetUid TargetData::GetUniqueId() const
```

AST · строки 162–165

```
164 Возвращает _targetUid
```

<a id="sym-350528"></a>

## TargetData::NumDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 168 · function

```
std::size_t TargetData::NumDefinitionEntries() const
```

Возвращает результат _definitionEntries.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает _definitionEntries.size()
```

<a id="sym-350529"></a>

## TargetData::GetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 174 · function

```
const TargetDefinitionEntry & TargetData::GetDefinitionEntry(std::size_t index) const
```

AST · строки 174–183

```
176 Если (index < _definitionEntries.size())
178   Возвращает _definitionEntries[index]
181 Объявляет — static const TargetDefinitionEntry invalidInfo{};
182 Возвращает invalidInfo
```

<a id="sym-350530"></a>

## TargetData::GetDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 186 · function

```
const std::vector<TargetDefinitionEntry> & TargetData::GetDefinitionEntries() const
```

AST · строки 186–189

```
188 Возвращает _definitionEntries
```

<a id="sym-350531"></a>

## TargetData::GetPermutationOverlay

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 192 · function

```
pxr::SdfLayerRefPtr TargetData::GetPermutationOverlay() const
```

AST · строки 192–195

```
194 Возвращает _permOverlayLayer
```

<a id="sym-350532"></a>

## TargetData::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 198 · function

```
const std::vector<TargetUid> & TargetData::GetDependencies() const
```

AST · строки 198–201

```
200 Возвращает _dependencies
```

<a id="sym-350533"></a>

## TargetData::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 204 · function

```
const pxr::SdfPathSet & TargetData::GetEncapsulatedDefinitionPaths() const
```

AST · строки 204–207

```
206 Возвращает _encapsulatedDefinitions
```

<a id="sym-350534"></a>

## TargetData::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 210 · function

```
const pxr::SdfPathSet & TargetData::GetUnencapsulatedDefinitionPaths() const
```

AST · строки 210–213

```
212 Возвращает _unencapsulatedDefinitions
```

<a id="sym-350535"></a>

## TargetData::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 216 · function

```
bool TargetData::IsValid() const
```

AST · строки 216–232

```
218 Если (!_targetUid.IsValid() || _definitionEntries.empty())
220   Возвращает false
223 Перебор — for (const TargetDefinitionEntry& targetInfo : GetDefinitionEntries())
225   Если (!targetInfo.GetDefinition() || !targetInfo.GetScenePath().IsAbsoluteRootOrPrimPath())
227     Возвращает false
231 Возвращает true
```

<a id="sym-350536"></a>

## TargetData::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 234 · function

```
TargetData::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает IsValid()
```

<a id="sym-350537"></a>

## internal::TargetDataBuilder::TargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 242 · function

```
internal::TargetDataBuilder::TargetDataBuilder(const TargetUid & targetUid)
```

AST · строки 242–245

```
243 Инициализирует — : _targetData(std::shared_ptr<TargetData>(new TargetData(targetUid)))
244 Пустое тело функции.
```

<a id="sym-350538"></a>

## internal::TargetDataBuilder::AddInfo

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 248 · function

```
void internal::TargetDataBuilder::AddInfo(TargetDefinitionEntry info)
```

AST · строки 248–251

```
250 Вызывает _targetData->_definitionEntries.push_back(std::move(info))
```

<a id="sym-350539"></a>

## internal::TargetDataBuilder::SetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 254 · function

```
void internal::TargetDataBuilder::SetDependencies(std::vector<TargetUid> dependencies)
```

AST · строки 254–257

```
256 Записывает в _targetData->_dependencies значение std::move(dependencies)
```

<a id="sym-350540"></a>

## internal::TargetDataBuilder::SetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 260 · function

```
void internal::TargetDataBuilder::SetEncapsulatedDefinitionPaths(pxr::SdfPathSet paths)
```

AST · строки 260–263

```
262 Записывает в _targetData->_encapsulatedDefinitions значение std::move(paths)
```

<a id="sym-350541"></a>

## internal::TargetDataBuilder::SetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 266 · function

```
void internal::TargetDataBuilder::SetUnencapsulatedDefinitionPaths(pxr::SdfPathSet paths)
```

AST · строки 266–269

```
268 Записывает в _targetData->_unencapsulatedDefinitions значение std::move(paths)
```

<a id="sym-350542"></a>

## internal::TargetDataBuilder::Build

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/target.cpp, строка 272 · function

```
TargetDataRefPtr internal::TargetDataBuilder::Build()
```

Возвращает результат std::move с аргументами _targetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает std::move(_targetData)
```

<a id="sym-350543"></a>

## internal::util::GetAssetFromFirstDefiningSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 52 · function

```
pxr::SdfAssetPath internal::util::GetAssetFromFirstDefiningSpec(const pxr::UsdPrim & prim)
```

AST · строки 52–69

```
54 Объявляет — const pxr::SdfPrimSpecHandleVector primStack = prim.GetPrimStack();
56 Перебор — for (const pxr::SdfPrimSpecHandle& spec : primStack)
58   Если (spec->GetSpecifier() == pxr::SdfSpecifierDef)
60     Объявляет — const pxr::SdfLayerRefPtr layer = spec->GetLayer();
61     Возвращает { layer->GetIdentifier(), pxr::TfNormPath(layer->GetResolvedPath().GetPathString()) }
68 Возвращает {}
```

<a id="sym-350544"></a>

## internal::util::GetAssetFromFirstDirectReferenceOrPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 74 · function

```
pxr::SdfAssetPath internal::util::GetAssetFromFirstDirectReferenceOrPayload(const pxr::UsdPrim & prim)
```

AST · строки 74–102

```
76 Объявляет — pxr::UsdPrimCompositionQuery::Filter filter;
78 Записывает в filter.arcTypeFilter значение pxr::UsdPrimCompositionQuery::ArcTypeFilter::ReferenceOrPayload
81 Записывает в filter.dependencyTypeFilter значение pxr::UsdPrimCompositionQuery::DependencyTypeFilter::Direct
84 Объявляет — pxr::UsdPrimCompositionQuery query(prim);
85 Вызывает query.SetFilter(filter)
87 Перебор — for (const pxr::UsdPrimCompositionQueryArc& arc : query.GetCompositionArcs())
89   Объявляет — const pxr::SdfLayerRefPtr layer = arc.GetTargetLayer();
90   Если (!layer)
92     Переходит к следующей итерации — continue;
95   Возвращает { layer->GetIdentifier(), pxr::TfNormPath(layer->GetResolvedPath().GetPathString()) }
101 Возвращает {}
```

<a id="sym-350545"></a>

## internal::util::GetNodeReferencingAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 105 · function

```
pxr::PcpNodeRef internal::util::GetNodeReferencingAsset(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath)
```

AST · строки 105–130

```
107 Объявляет — const pxr::PcpPrimIndex index = prim.GetPrimIndex();
108 Перебор — for (pxr::PcpNodeRef node : index.GetNodeRange())
110   Если (!(node.GetArcType() == pxr::PcpArcType::PcpArcTypeReference || node.GetArcType() == pxr::PcpArcType::PcpArcTypePayload))
113     Переходит к следующей итерации — continue;
116   Объявляет — const pxr::PcpLayerStackIdentifier layerStack = node.GetLayerStack()->GetIdentifier();
119   Объявляет — const std::string referenceFile = layerStack.rootLayer->GetResolvedPath().GetPathString();
122   Если (pxr::TfNormPath(referenceFile) == pxr::TfNormPath(assetPath.GetResolvedPath()))
125     Возвращает node
129 Возвращает {}
```

<a id="sym-350546"></a>

## internal::util::GetIntroPathAndDefaultPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 133 · function

```
void internal::util::GetIntroPathAndDefaultPrim(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath,pxr::SdfPath * pathAtIntroduction,TfToken * defaultPrim)
```

AST · строки 133–181

```
138 Если (!TF_VERIFY(pathAtIntroduction && defaultPrim))
140   Завершает вызов без значения
143 Объявляет — const pxr::UsdPrim stageDefaultPrim = prim.GetStage()->GetDefaultPrim();
144 Если (prim.IsPseudoRoot() || stageDefaultPrim == prim)
146   Записывает в *pathAtIntroduction значение prim.GetPrimPath()
147   Записывает в *defaultPrim значение prim.GetName()
148   Завершает вызов без значения
151 Объявляет — const pxr::PcpNodeRef node = GetNodeReferencingAsset(prim, assetPath);
152 Если (!node)
154   Вызывает DEBUG_TRACKING( "Prim <%s> does not reference asset path @%s@ - using prim path.\n" , prim.GetPrimPath().GetText() , assetPath.GetAuthoredPath().c_str() )
160   Записывает в *pathAtIntroduction значение prim.GetPrimPath()
161   Записывает в *defaultPrim значение TfToken()
162   Завершает вызов без значения
165 Записывает в *pathAtIntroduction значение node.GetPathAtIntroduction()
167 Объявляет — const pxr::PcpLayerStackIdentifier layerStack = node.GetLayerStack()->GetIdentifier();
169 Записывает в *defaultPrim значение layerStack.rootLayer->GetDefaultPrim()
171 Вызывает DEBUG_TRACKING( "Got path-at-introduction <%s> and default prim (%s) for asset path " "@%s@, prim <%s>\n" , pathAtIntroduction->GetText() , defaultPrim->GetText() , assetPath.GetAuthoredPath().c_str() , prim.GetPrimPath().GetText() )
180 Завершает вызов без значения
```

<a id="sym-350547"></a>

## internal::util::PrimHasReferenceToAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 184 · function

```
bool internal::util::PrimHasReferenceToAsset(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath)
```

AST · строки 184–187

```
186 Возвращает GetNodeReferencingAsset(prim, assetPath) != nullptr
```

<a id="sym-350548"></a>

## internal::util::BlockAllVariantSets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 190 · function

```
bool internal::util::BlockAllVariantSets(const pxr::UsdPrim & prim)
```

AST · строки 190–201

```
192 Объявляет — bool blocked = true;
193 Объявляет — pxr::UsdVariantSets variantSets = prim.GetVariantSets();
194 Перебор — for (const std::string& variantSetName : variantSets.GetNames())
196   Объявляет — pxr::UsdVariantSet variantSet = variantSets.GetVariantSet(variantSetName);
197   Обновляет blocked операцией &= с variantSet.BlockVariantSelection()
200 Возвращает blocked
```

<a id="sym-350549"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 204 · function

```
SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const SdfSpecHandle & spec,const std::string & variantSetName)
```

AST · строки 204–221

```
208 Если (spec->GetSpecType() == SdfSpecType::SdfSpecTypeVariant)
210   Объявляет — SdfVariantSpecHandle variantSpec = SdfSpecStatic_cast<SdfVariantSpecHandle>(spec);
212   Возвращает GetOrCreateVariantSetSpec(variantSpec, variantSetName)
214 Иначе
214   Если (spec->GetSpecType() == SdfSpecType::SdfSpecTypePrim)
216     Объявляет — SdfPrimSpecHandle primSpec = SdfSpecStatic_cast<SdfPrimSpecHandle>(spec);
217     Возвращает GetOrCreateVariantSetSpec(primSpec, variantSetName)
220 Возвращает {}
```

<a id="sym-350550"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 224 · function

```
SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const SdfPrimSpecHandle & primSpec,const std::string & variantSetName)
```

AST · строки 224–236

```
228 Объявляет — const SdfVariantSetsProxy& variantSets = primSpec->GetVariantSets();
229 Если (auto itr = variantSets.find(variantSetName); itr != variantSets.end())
231   Возвращает itr->second
234 Вызывает primSpec->GetVariantSetNameList().Prepend(TfToken(variantSetName))
235 Возвращает SdfVariantSetSpec::New(primSpec, variantSetName)
```

<a id="sym-350551"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 239 · function

```
SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const SdfVariantSpecHandle & variantSpec,const std::string & variantSetName)
```

AST · строки 239–252

```
243 Объявляет — const SdfVariantSetsProxy& variantSets = variantSpec->GetVariantSets();
244 Если (auto itr = variantSets.find(variantSetName); itr != variantSets.end())
246   Возвращает itr->second
249 Вызывает variantSpec->GetPrimSpec() ->GetVariantSetNameList().Prepend(TfToken(variantSetName))
251 Возвращает SdfVariantSetSpec::New(variantSpec, variantSetName)
```

<a id="sym-350552"></a>

## internal::util::GetOrCreateVariantSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 256 · function

```
pxr::SdfVariantSpecHandle internal::util::GetOrCreateVariantSpec(pxr::SdfVariantSetSpecHandle variantSetSpec,const std::string & variantName,const std::function<void (const pxr::SdfVariantSpecHandle &)> & onCreate)
```

AST · строки 256–277

```
261 Объявляет — auto variants = variantSetSpec->GetVariants();
263 Если (auto itr = variants.find(variantName); itr != variants.end())
265   Возвращает *itr
268 Объявляет — pxr::SdfVariantSpecHandle spec = pxr::SdfVariantSpec::New(variantSetSpec, variantName);
271 Если (onCreate)
273   Вызывает onCreate(spec)
276 Возвращает spec
```

<a id="sym-350553"></a>

## internal::util::GetOrCreateVariantSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 280 · function

```
pxr::SdfVariantSpecHandle internal::util::GetOrCreateVariantSpec(pxr::SdfVariantSetSpecHandle variantSetSpec,const std::string & variantName)
```

AST · строки 280–288

```
284 Возвращает GetOrCreateVariantSpec( variantSetSpec, variantName, [](const pxr::SdfVariantSpecHandle&) {})
```

<a id="sym-350554"></a>

## internal::util::GetOrCreateVariantSpec::__anon152264490102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 287 · function

```
internal::util::GetOrCreateVariantSpec::__anon152264490102(const pxr::SdfVariantSpecHandle&)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — []
287 Пустое тело функции.
```

<a id="sym-350555"></a>

## internal::util::GetChildSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 291 · function

```
pxr::SdfPrimSpecHandle internal::util::GetChildSpec(const pxr::SdfPrimSpecHandle & parent,const TfToken & childName)
```

AST · строки 291–302

```
294 Объявляет — const pxr::SdfChildrenView children = parent->GetNameChildren();
296 Если (auto childSpec = children.find(childName); childSpec != children.end())
298   Возвращает *childSpec
301 Возвращает pxr::SdfPrimSpecHandle()
```

<a id="sym-350556"></a>

## internal::util::GetLocalLayerStackTimestampAndHash

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 305 · function

```
std::pair<std::string,std::uint64_t> internal::util::GetLocalLayerStackTimestampAndHash(const pxr::UsdStageConstRefPtr & stage,bool useRealPaths)
```

AST · строки 305–363

```
309 Объявляет — using std::chrono::system_clock;
310 Объявляет — using std::filesystem::file_time_type;
312 Объявляет — PersistentHasher hasher;
314 Если (!stage)
316   Возвращает {}
319 Объявляет — const pxr::SdfLayerHandleVector layerStack = stage->GetLayerStack(/*includeSessionLayers=*/false);
322 Объявляет — std::uint64_t maxTime = 0;
324 Перебор — for (const auto& layer : layerStack)
326   Объявляет — const std::string realPath = layer->GetRealPath();
327   Если (realPath.empty())
329     Переходит к следующей итерации — continue;
332   Объявляет — const std::string pathToHash = useRealPaths ? realPath : layer->GetIdentifier();
336   Вызывает DEBUG_ASSET("Hashing sublayer path @%s@\n", pathToHash.c_str())
337   Вызывает hasher.AddFilePath(pathToHash)
339   Объявляет — std::error_code error;
340   Объявляет — const file_time_type fmodTime = std::filesystem::last_write_time(realPath, error);
342   Если (error)
344     Вызывает TF_WARN( "Failed to get last write time for file (%s) - %s" , realPath.c_str() , error.message().c_str() )
349     Переходит к следующей итерации — continue;
352   Объявляет — const std::uint64_t modTimeSeconds = FileTimeToSystemTimeSeconds(fmodTime);
354   Вызывает hasher.AddUint64(modTimeSeconds)
356   Записывает в maxTime значение std::max(maxTime, modTimeSeconds)
359 Объявляет — const std::string latestTimestamp = FormatTimestamp(maxTime);
360 Объявляет — const std::uint64_t hash = hasher.GetHash64();
362 Возвращает std::make_pair(latestTimestamp, hash)
```

<a id="sym-350557"></a>

## internal::util::FileTimeToSystemTimeSeconds

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 366 · function

```
std::uint64_t internal::util::FileTimeToSystemTimeSeconds(const std::filesystem::file_time_type & fileTime)
```

AST · строки 366–393

```
368 Объявляет — using namespace std::chrono;
370 Ветка препроцессора — #if defined(__cpp_lib_chrono) && (__cpp_lib_chrono >= 201907L)
372   Объявляет — const auto sysTime = floor<seconds>(clock_cast<system_clock>(fileTime));
373   Ветка препроцессора — #else
376     Операция — using FileClock = std::filesystem::file_time_type::clock;
380     Объявляет — const auto nowFile = FileClock::now();
381     Объявляет — const auto nowSys = system_clock::now();
389     Объявляет — const auto sysTime = floor<seconds>(fileTime - nowFile + nowSys);
392 Возвращает static_cast<std::uint64_t>(sysTime.time_since_epoch().count())
```

<a id="sym-350558"></a>

## internal::util::FormatTimestamp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 396 · function

```
std::string internal::util::FormatTimestamp(const std::uint64_t seconds)
```

AST · строки 396–426

```
398 Объявляет — using std::chrono::system_clock;
399 Объявляет — using std::filesystem::file_time_type;
401 Если (seconds == 0)
403   Возвращает "0000-00-00_00-00-00"
406 Объявляет — const std::time_t epochTime = static_cast<std::time_t>(seconds);
407 Объявляет — std::tm timeInfo{};
408 Объявляет — bool success = false;
410 Ветка препроцессора — #if defined(_WIN32)
412   Записывает в success значение (gmtime_s(&timeInfo, &epochTime) == 0)
413   Ветка препроцессора — #else
415     Записывает в success значение (gmtime_r(&epochTime, &timeInfo) != nullptr)
418 Если (!success)
419   Возвращает "error_invalid_time"
422 Объявляет — std::ostringstream oss;
424 Операция — oss << std::put_time(&timeInfo, "%Y-%m-%d_%H-%M-%S")
425 Возвращает oss.str()
```

<a id="sym-350559"></a>

## internal::util::RandomUInt64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 429 · function

```
uint64_t internal::util::RandomUInt64()
```

AST · строки 429–434

```
431 Объявляет — thread_local std::mt19937_64 rng(std::random_device{}());
432 Объявляет — static std::uniform_int_distribution<uint64_t> dist;
433 Возвращает dist(rng)
```

<a id="sym-350560"></a>

## internal::util::HashStringArrayToUInt32

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 437 · function

```
uint32_t internal::util::HashStringArrayToUInt32(const std::vector<std::string> & values)
```

AST · строки 437–449

```
439 Объявляет — const std::size_t h = pxr::TfHash()(values);
441 Объявляет — std::uint64_t x = static_cast<std::uint64_t>(h);
443 Обновляет x операцией ^= с x >> 33
444 Обновляет x операцией *= с 0xff51afd7ed558ccdULL
445 Обновляет x операцией ^= с x >> 33
446 Обновляет x операцией *= с 0xc4ceb9fe1a85ec53ULL
447 Обновляет x операцией ^= с x >> 33
448 Возвращает static_cast<std::uint32_t>(x)
```

<a id="sym-350561"></a>

## internal::util::MetadataToUsdaBlob

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 457 · function

```
std::string internal::util::MetadataToUsdaBlob(const pxr::VtDictionary & metadata)
```

AST · строки 457–483

```
461 Если (metadata.empty())
463   Возвращает {}
466 Объявляет — pxr::SdfLayerRefPtr layer = pxr::SdfLayer::CreateAnonymous(".usda");
467 Если (!layer)
469   Вызывает TF_WARN("MetadataToUsdaBlob: failed to create scratch layer")
470   Возвращает {}
473 Вызывает layer->SetCustomLayerData(metadata)
475 Объявляет — std::string out;
476 Если (!layer->ExportToString(&out))
478   Вызывает TF_WARN("MetadataToUsdaBlob: failed to export layer to string")
479   Возвращает {}
482 Возвращает out
```

<a id="sym-350562"></a>

## internal::util::UsdaBlobToMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 486 · function

```
std::optional<pxr::VtDictionary> internal::util::UsdaBlobToMetadata(const std::string & blob)
```

AST · строки 486–509

```
490 Если (blob.empty())
492   Возвращает pxr::VtDictionary{}
495 Объявляет — pxr::SdfLayerRefPtr layer = pxr::SdfLayer::CreateAnonymous(".usda");
496 Если (!layer)
498   Вызывает TF_WARN("UsdaBlobToMetadata: failed to create scratch layer")
499   Возвращает std::nullopt
502 Если (!layer->ImportFromString(blob))
504   Вызывает TF_WARN("UsdaBlobToMetadata: failed to import metadata blob")
505   Возвращает std::nullopt
508 Возвращает layer->GetCustomLayerData()
```

<a id="sym-350563"></a>

## internal::util::__anon152264490211::_CreateTempOpPrimSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 527 · function

```
pxr::SdfPrimSpecHandle internal::util::__anon152264490211::_CreateTempOpPrimSpec(pxr::SdfLayerRefPtr & outLayer)
```

AST · строки 527–540

```
529 Записывает в outLayer значение pxr::SdfLayer::CreateAnonymous()
530 Если (!outLayer)
532   Возвращает {}
535 Объявляет — const pxr::SdfPath primPath = pxr::SdfPath::AbsoluteRootPath().AppendChild( pxr::TfToken(_TempPrimName));
537 Объявляет — pxr::SdfPrimSpecHandle primSpec = pxr::SdfCreatePrimInLayer(outLayer, primPath);
539 Возвращает primSpec
```

<a id="sym-350564"></a>

## internal::util::ToSerializedOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 545 · function

```
SerializedOp internal::util::ToSerializedOp(const PermutationOpRefPtr & op)
```

AST · строки 545–608

```
547 Объявляет — SerializedOp result;
549 Если (!op)
551   Возвращает result
554 Объявляет — pxr::SdfLayerRefPtr scratchLayer;
555 Объявляет — pxr::SdfPrimSpecHandle primSpec = _CreateTempOpPrimSpec(scratchLayer);
556 Если (!primSpec)
558   Вызывает TF_WARN("ToSerializedOp: failed to create scratch prim spec")
559   Возвращает result
562 Вызывает op->Serialize(primSpec)
564 Записывает в result.typeName значение primSpec->GetTypeName()
566 Перебор — for (const pxr::SdfPropertySpecHandle& prop : primSpec->GetProperties())
568   Если (!prop)
570     Переходит к следующей итерации — continue;
573   Объявляет — const std::string& propName = prop->GetName();
574   Если (propName.size() <= _OpargsPrefixLen || propName.compare(0, _OpargsPrefixLen, _OpargsPrefix) != 0)
577     Переходит к следующей итерации — continue;
580   Объявляет — const pxr::SdfAttributeSpecHandle attr = pxr::TfDynamic_cast<pxr::SdfAttributeSpecHandle>(prop);
582   Если (!attr)
584     Переходит к следующей итерации — continue;
587   Объявляет — SerializedOpArg arg;
588   Записывает в arg.name значение propName.substr(_OpargsPrefixLen)
589   Записывает в arg.typeName значение attr->GetTypeName().GetAsToken().GetString()
591   Объявляет — const pxr::VtValue defaultValue = attr->GetDefaultValue();
592   Если (defaultValue.IsHolding<std::string>())
594     Записывает в arg.value значение defaultValue.UncheckedGet<std::string>()
596   Иначе
601     Записывает в arg.value значение pxr::TfStringify(defaultValue)
604   Вызывает result.args.push_back(std::move(arg))
607 Возвращает result
```

<a id="sym-350565"></a>

## internal::util::FromSerializedOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.cpp, строка 611 · function

```
PermutationOpRefPtr internal::util::FromSerializedOp(const SerializedOp & serializedOp)
```

AST · строки 611–673

```
613 Если (serializedOp.typeName.empty())
615   Возвращает nullptr
618 Объявляет — pxr::SdfLayerRefPtr scratchLayer;
619 Объявляет — pxr::SdfPrimSpecHandle primSpec = _CreateTempOpPrimSpec(scratchLayer);
620 Если (!primSpec)
622   Вызывает TF_WARN("FromSerializedOp: failed to create scratch prim spec")
623   Возвращает nullptr
626 Вызывает primSpec->SetTypeName(serializedOp.typeName)
628 Объявляет — const pxr::SdfSchema& schema = pxr::SdfSchema::GetInstance();
630 Перебор — for (const SerializedOpArg& arg : serializedOp.args)
632   Объявляет — const pxr::SdfValueTypeName valueType = schema.FindType(pxr::TfToken(arg.typeName));
634   Если (!valueType)
636     Вызывает TF_WARN( "FromSerializedOp: unrecognized SdfValueTypeName '%s' for " "arg '%s' on op type '%s' - skipping", arg.typeName.c_str(), arg.name.c_str(), serializedOp.typeName.c_str() )
643     Переходит к следующей итерации — continue;
646   Объявляет — const std::string fullName = std::string(_OpargsPrefix) + arg.name;
647   Объявляет — pxr::SdfAttributeSpecHandle attr = pxr::SdfAttributeSpec::New(primSpec, fullName, valueType);
649   Если (!attr)
651     Переходит к следующей итерации — continue;
657   Если (arg.typeName == "string")
659     Вызывает attr->SetDefaultValue(pxr::VtValue(arg.value))
661   Иначе
663     Вызывает TF_WARN( "FromSerializedOp: non-string opargs type '%s' on arg '%s' " "is not supported in v1 - skipping value", arg.typeName.c_str(), arg.name.c_str() )
672 Возвращает PermutationOp::CreateFromSpec(primSpec)
```

<a id="sym-350566"></a>

## internal::util::GetAssetFromFirstDefiningSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 59 · prototype

```
pxr::SdfAssetPath internal::util::GetAssetFromFirstDefiningSpec(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350543)

<a id="sym-350567"></a>

## internal::util::GetAssetFromFirstDirectReferenceOrPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 62 · prototype

```
pxr::SdfAssetPath internal::util::GetAssetFromFirstDirectReferenceOrPayload(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350544)

<a id="sym-350568"></a>

## internal::util::GetNodeReferencingAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 65 · prototype

```
pxr::PcpNodeRef internal::util::GetNodeReferencingAsset(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350545)

<a id="sym-350569"></a>

## internal::util::GetIntroPathAndDefaultPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 70 · prototype

```
void internal::util::GetIntroPathAndDefaultPrim(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath,pxr::SdfPath * targetedPrimPath,pxr::TfToken * defaultPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-350570"></a>

## internal::util::PrimHasReferenceToAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 77 · prototype

```
bool internal::util::PrimHasReferenceToAsset(const pxr::UsdPrim & prim,const pxr::SdfAssetPath & assetPath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350547)

<a id="sym-350571"></a>

## internal::util::CartesianProduct

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 83 · function

```
std::vector<std::vector<T>> internal::util::CartesianProduct(const std::vector<std::vector<T>> & sets)
```

AST · строки 83–104

```
85 Объявляет — std::vector<std::vector<T>> result;
86 Объявляет — std::vector<T> current;
88 Объявляет — std::function<void(size_t)> recurse = [&](size_t depth) { if (depth == sets.size()) { result.push_back(current); return; } for (const auto& value : sets[depth]) { current.push_back(value); recurse(depth + 1); current.pop_back(); } };
102 Вызывает recurse(0)
103 Возвращает result
```

<a id="sym-350572"></a>

## internal::util::CartesianProduct::__anon428be72e0102

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 89 · function

```
internal::util::CartesianProduct::__anon428be72e0102(size_t depth)
```

Лямбда AST · строки 89–100

```
88 Захват лямбды — [&]
90 Если (depth == sets.size())
91   Вызывает result.push_back(current)
92   Завершает вызов без значения
95 Перебор — for (const auto& value : sets[depth])
96   Вызывает current.push_back(value)
97   Вызывает recurse(depth + 1)
98   Вызывает current.pop_back()
```

<a id="sym-350573"></a>

## internal::util::BlockAllVariantSets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 107 · prototype

```
bool internal::util::BlockAllVariantSets(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350548)

<a id="sym-350574"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 110 · prototype

```
pxr::SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const pxr::SdfSpecHandle & spec,const std::string & variantSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-350575"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 115 · prototype

```
pxr::SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const pxr::SdfPrimSpecHandle & primSpec,const std::string & variantSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-350576"></a>

## internal::util::GetOrCreateVariantSetSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 120 · prototype

```
pxr::SdfVariantSetSpecHandle internal::util::GetOrCreateVariantSetSpec(const pxr::SdfVariantSpecHandle & variantSpec,const std::string & variantSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-350577"></a>

## internal::util::GetOrCreateVariantSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 125 · prototype

```
pxr::SdfVariantSpecHandle internal::util::GetOrCreateVariantSpec(pxr::SdfVariantSetSpecHandle variantSetSpec,const std::string & variantName,const std::function<void (const pxr::SdfVariantSpecHandle &)> & onCreate)
```

[Разбор связанной реализации](symbols-0351.md#sym-350552)

<a id="sym-350578"></a>

## internal::util::GetOrCreateVariantSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 131 · prototype

```
pxr::SdfVariantSpecHandle internal::util::GetOrCreateVariantSpec(pxr::SdfVariantSetSpecHandle variantSetSpec,const std::string & variantName)
```

[Разбор связанной реализации](symbols-0351.md#sym-350553)

<a id="sym-350579"></a>

## internal::util::GetChildSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 136 · prototype

```
pxr::SdfPrimSpecHandle internal::util::GetChildSpec(const pxr::SdfPrimSpecHandle & parent,const pxr::TfToken & childName)
```

Реализация для этой записи пока не установлена.

<a id="sym-350580"></a>

## internal::util::GetLocalLayerStackTimestampAndHash

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 141 · prototype

```
std::pair<std::string,std::uint64_t> internal::util::GetLocalLayerStackTimestampAndHash(const pxr::UsdStageConstRefPtr & stage,bool hashRealPaths=false)
```

[Разбор связанной реализации](symbols-0351.md#sym-350556)

<a id="sym-350581"></a>

## internal::util::FileTimeToSystemTimeSeconds

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 146 · prototype

```
std::uint64_t internal::util::FileTimeToSystemTimeSeconds(const std::filesystem::file_time_type & fileTime)
```

[Разбор связанной реализации](symbols-0351.md#sym-350557)

<a id="sym-350582"></a>

## internal::util::FormatTimestamp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 149 · prototype

```
std::string internal::util::FormatTimestamp(const std::uint64_t seconds)
```

[Разбор связанной реализации](symbols-0351.md#sym-350558)

<a id="sym-350583"></a>

## internal::util::RandomUInt64

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 152 · prototype

```
std::uint64_t internal::util::RandomUInt64()
```

[Разбор связанной реализации](symbols-0351.md#sym-350559)

<a id="sym-350584"></a>

## internal::util::HashStringArrayToUInt32

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 155 · prototype

```
std::uint32_t internal::util::HashStringArrayToUInt32(const std::vector<std::string> & values)
```

[Разбор связанной реализации](symbols-0351.md#sym-350560)

<a id="sym-350585"></a>

## internal::util::MetadataToUsdaBlob

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 171 · prototype

```
PREGEN_API std::string internal::util::MetadataToUsdaBlob(const pxr::VtDictionary & metadata)
```

[Разбор связанной реализации](symbols-0351.md#sym-350561)

<a id="sym-350586"></a>

## internal::util::UsdaBlobToMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 181 · prototype

```
PREGEN_API std::optional<pxr::VtDictionary> internal::util::UsdaBlobToMetadata(const std::string & blob)
```

[Разбор связанной реализации](symbols-0351.md#sym-350562)

<a id="sym-350587"></a>

## internal::util::ToSerializedOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 228 · prototype

```
PREGEN_API SerializedOp internal::util::ToSerializedOp(const PermutationOpRefPtr & op)
```

[Разбор связанной реализации](symbols-0351.md#sym-350564)

<a id="sym-350588"></a>

## internal::util::FromSerializedOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Private/UsdPregen/util.h, строка 238 · prototype

```
PREGEN_API PermutationOpRefPtr internal::util::FromSerializedOp(const SerializedOp & serializedOp)
```

[Разбор связанной реализации](symbols-0351.md#sym-350565)

<a id="sym-350589"></a>

## FUSDPregenCoreModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/USDPregenCoreModule.h, строка 11 · prototype

```
void FUSDPregenCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350093)

<a id="sym-350590"></a>

## FUSDPregenCoreModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/USDPregenCoreModule.h, строка 12 · prototype

```
void FUSDPregenCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350094)

<a id="sym-350591"></a>

## AssetDefinitionRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 56 · prototype

```
PREGEN_API AssetDefinitionRegistry & AssetDefinitionRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0351.md#sym-350101)

Комментарий исходника

```
Returns the global AssetDefinitionRegistry instance.
```

<a id="sym-350592"></a>

## AssetDefinitionRegistry::AddDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 70 · prototype

```
PREGEN_API const ExtAssetDefinition * AssetDefinitionRegistry::AddDefinition(const ExtAssetDefinition & assetDefn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350102)

Комментарий исходника

```
Registers an asset definition with the registry.

If a definition with the same identifier already exists, the
registry will compare the definitions fields, including custom
metadata, and return the existing definition if both are
identical. If mismatching fields are encountered nullptr will
be returned.

\param assetDefn Asset definition to register.

\return Pointer to the stored definition instance, or nullptr
if the definition could not be registered.
```

<a id="sym-350593"></a>

## AssetDefinitionRegistry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 79 · prototype

```
PREGEN_API const ExtAssetDefinition * AssetDefinitionRegistry::GetDefinition(const std::string & uniqueId) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350103)

Комментарий исходника

```
Returns the asset definition associated with the given identifier.

\param uniqueId Unique identifier of the asset definition.

\return Pointer to the registered definition, or nullptr if
no matching definition exists.
```

<a id="sym-350594"></a>

## AssetDefinitionRegistry::GetAllDefinitions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 86 · prototype

```
PREGEN_API std::vector<const ExtAssetDefinition * > AssetDefinitionRegistry::GetAllDefinitions() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350104)

<a id="sym-350595"></a>

## AssetDefinitionRegistry::AssetDefinitionRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 94 · prototype

```
AssetDefinitionRegistry::AssetDefinitionRegistry()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350596"></a>

## AssetDefinitionRegistry::~AssetDefinitionRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/assetDefinitionRegistry.h, строка 95 · prototype

```
AssetDefinitionRegistry::~AssetDefinitionRegistry()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350597"></a>

## DiscoveryOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryOptions.h, строка 105 · prototype

```
PREGEN_API bool DiscoveryOptions::operator ==(const DiscoveryOptions & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-350598"></a>

## DiscoveryOptions::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryOptions.h, строка 107 · prototype

```
PREGEN_API bool DiscoveryOptions::operator !=(const DiscoveryOptions & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350109)

<a id="sym-350599"></a>

## DiscoveryOptions::DumpToString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryOptions.h, строка 109 · prototype

```
PREGEN_API std::string DiscoveryOptions::DumpToString() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350110)

<a id="sym-350600"></a>

## DiscoveryPlugin::DiscoveryPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 118 · prototype

```
PREGEN_API DiscoveryPlugin::DiscoveryPlugin(const DiscoveryOptions & options)
```

[Разбор связанной реализации](symbols-0351.md#sym-350117)

<a id="sym-350601"></a>

## DiscoveryPlugin::~DiscoveryPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 120 · prototype

```
PREGEN_API DiscoveryPlugin::~DiscoveryPlugin()
```

[Разбор связанной реализации](symbols-0351.md#sym-350118)

<a id="sym-350602"></a>

## DiscoveryPlugin::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 123 · prototype

```
PREGEN_API bool DiscoveryPlugin::Initialize(const pxr::UsdStageRefPtr & stage)
```

[Разбор связанной реализации](symbols-0351.md#sym-350119)

Комментарий исходника

```
Initialize any internal data, prior to traversal.
```

<a id="sym-350603"></a>

## DiscoveryPlugin::GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 126 · prototype

```
PREGEN_API pxr::SdfPath DiscoveryPlugin::GetInitialPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350121)

Комментарий исходника

```
Get the initial path from which to start traversals.
```

<a id="sym-350604"></a>

## DiscoveryPlugin::IsAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 135 · prototype

```
PREGEN_API bool DiscoveryPlugin::IsAsset(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350122)

Комментарий исходника

```
Returns true if the given prim represents an asset.

The default implementation considers a prim to be an asset when the
prim's asset info metadata has an authored 'name' field.

Discovery traversals will call this method for every prim
encountered in the scene.
```

<a id="sym-350605"></a>

## DiscoveryPlugin::GetAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 169 · prototype

```
PREGEN_API ExtAssetDefinition DiscoveryPlugin::GetAssetDefinition(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350124)

<a id="sym-350606"></a>

## DiscoveryPlugin::CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 185 · prototype

```
PREGEN_API ExtAssetDefinition DiscoveryPlugin::CreateRootDefinition(const pxr::UsdPrim & rootPrim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350127)

<a id="sym-350607"></a>

## DiscoveryPlugin::PrunePrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 198 · prototype

```
PREGEN_API bool DiscoveryPlugin::PrunePrim(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350123)

Комментарий исходника

```
Returns whether this prim and its descendants should be skipped during
discovery. This can be used to discard prims that are not relevant to
the discovery but would otherwise be considered, without requiring
changes to the authored USD

Note that pruned prim paths are not currently factored into the
permutation uid (hash) of the target. Changing the pruned state of
otherwise identical scene description will not result in a different
target.

Returning true prevents traversal of this prim and its subtree.
```

<a id="sym-350608"></a>

## DiscoveryPlugin::GetCurrentPrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 208 · prototype

```
PREGEN_API PrimPermutation DiscoveryPlugin::GetCurrentPrimPermutation(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350125)

<a id="sym-350609"></a>

## DiscoveryPlugin::GetPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 224 · prototype

```
PREGEN_API std::vector<PrimPermutation> DiscoveryPlugin::GetPrimPermutations(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350126)

<a id="sym-350610"></a>

## DiscoveryPlugin::GetContentCategoryForPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 237 · prototype

```
PREGEN_API pxr::TfToken DiscoveryPlugin::GetContentCategoryForPrim(const pxr::UsdPrim & prim,const ExtAssetDefinition * defn) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350128)

<a id="sym-350611"></a>

## DiscoveryPlugin::GetOverrideCandidatePrimPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 254 · prototype

```
PREGEN_API std::optional<pxr::SdfPathSet> DiscoveryPlugin::GetOverrideCandidatePrimPaths(const pxr::UsdPrim & assetPrim,const ExtAssetDefinition * defn) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350129)

<a id="sym-350612"></a>

## DiscoveryPlugin::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPlugin.h, строка 260 · prototype

```
PREGEN_API const DiscoveryOptions & DiscoveryPlugin::GetOptions() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350130)

Комментарий исходника

```
Get the current options.
```

<a id="sym-350613"></a>

## DiscoveryPluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPluginRegistry.h, строка 68 · prototype

```
PREGEN_API bool DiscoveryPluginRegistry::RegisterFactory(const std::string & name,FactoryFn fn)
```

Комментарий исходника

```
Registers a discovery plugin factory under the given name.

If a factory with the same name already exists, the registration
will be rejected.

\param name Unique name identifying the plugin implementation.
\param fn Factory function used to construct the plugin.

\return True if the factory was successfully registered.
```

<a id="sym-350614"></a>

## DiscoveryPluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPluginRegistry.h, строка 78 · prototype

```
PREGEN_API DiscoveryPluginRefPtr DiscoveryPluginRegistry::Create(const DiscoveryOptions & options) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350133)

Комментарий исходника

```
Creates a discovery plugin instance.

\param options Discovery options. `options.discoveryPluginName`
selects the implementation; an empty name resolves to the
built-in default discovery plugin.

\return A shared pointer to the constructed plugin instance,
or nullptr if the plugin name is not registered.
```

<a id="sym-350615"></a>

## DiscoveryPluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPluginRegistry.h, строка 82 · prototype

```
PREGEN_API DiscoveryPluginRegistry & DiscoveryPluginRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0351.md#sym-350134)

Комментарий исходника

```
Returns the global DiscoveryPluginRegistry instance.
```

<a id="sym-350616"></a>

## DiscoveryPluginRegistry::DiscoveryPluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPluginRegistry.h, строка 87 · prototype

```
DiscoveryPluginRegistry::DiscoveryPluginRegistry()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350617"></a>

## DiscoveryPluginRegistry::~DiscoveryPluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/discoveryPluginRegistry.h, строка 88 · prototype

```
DiscoveryPluginRegistry::~DiscoveryPluginRegistry()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350618"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 56 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition()
```

[Разбор связанной реализации](symbols-0351.md#sym-350136)

Комментарий исходника

```
Constructs an invalid asset definition.

A default-constructed instance does not represent a valid asset
and will return false from IsValid().
```

<a id="sym-350619"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 66 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier)
```

[Разбор связанной реализации](symbols-0351.md#sym-350137)

Комментарий исходника

```
Constructs an asset definition using the default unique id scheme.

The unique id will be generated from the asset name and version. For
example if the asset name is "Chair" and the version is "2", the
resulting unique id would be "Chair_v2".

If a definition prefix was provided by the discovery options, it will
be prepended, resulting in "Prefix_Chair_v2"
```

<a id="sym-350620"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 78 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId)
```

[Разбор связанной реализации](symbols-0351.md#sym-350138)

Комментарий исходника

```
Constructs an asset definition with a custom unique id.

This allows for additional state beyond name and version to contribute
to the definition's unique id.

Note that the definition prefix is not automatically applied to the
unique id, and must be applied by the caller by querying the current
discovery options.
```

<a id="sym-350621"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 87 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const pxr::VtDictionary & metadata)
```

[Разбор связанной реализации](symbols-0351.md#sym-350139)

Комментарий исходника

```
Constructs an asset definition with metadata.

The unique id will be generated from the asset name and version.
```

<a id="sym-350622"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 93 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId,const pxr::VtDictionary & metadata)
```

[Разбор связанной реализации](symbols-0351.md#sym-350140)

Комментарий исходника

```
Constructs an asset definition with both custom unique id and metadata.
```

<a id="sym-350623"></a>

## ExtAssetDefinition::~ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 99 · prototype

```
PREGEN_API ExtAssetDefinition::~ExtAssetDefinition()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350624"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 101 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const ExtAssetDefinition &)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350625"></a>

## ExtAssetDefinition::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 102 · prototype

```
PREGEN_API ExtAssetDefinition & ExtAssetDefinition::operator =(const ExtAssetDefinition &)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-350626"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 104 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(ExtAssetDefinition &&)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350627"></a>

## ExtAssetDefinition::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 105 · prototype

```
PREGEN_API ExtAssetDefinition & ExtAssetDefinition::operator =(ExtAssetDefinition &&)
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-350628"></a>

## ExtAssetDefinition::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 107 · prototype

```
PREGEN_API bool ExtAssetDefinition::operator ==(const ExtAssetDefinition & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350142)

<a id="sym-350629"></a>

## ExtAssetDefinition::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 108 · prototype

```
PREGEN_API bool ExtAssetDefinition::operator !=(const ExtAssetDefinition & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350143)

<a id="sym-350630"></a>

## ExtAssetDefinition::operator <

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 109 · prototype

```
PREGEN_API bool ExtAssetDefinition::operator <(const ExtAssetDefinition & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350144)

<a id="sym-350631"></a>

## ExtAssetDefinition::GetName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 114 · prototype

```
PREGEN_API const std::string & ExtAssetDefinition::GetName() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350145)

Комментарий исходника

```
Returns the asset name.

The name is an arbitrary identifier that describes the asset.
```

<a id="sym-350632"></a>

## ExtAssetDefinition::GetVersion

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 119 · prototype

```
PREGEN_API const std::string & ExtAssetDefinition::GetVersion() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350146)

Комментарий исходника

```
Returns the asset version string.

The version may be empty if the definition is unversioned.
```

<a id="sym-350633"></a>

## ExtAssetDefinition::GetIdentifier

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 125 · prototype

```
PREGEN_API const pxr::SdfAssetPath & ExtAssetDefinition::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350147)

Комментарий исходника

```
Returns the identifier used to locate the asset.

Typically this is an SdfAssetPath referencing the USD file
or entry point of the external asset.
```

<a id="sym-350634"></a>

## ExtAssetDefinition::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 131 · prototype

```
PREGEN_API const std::string & ExtAssetDefinition::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350148)

Комментарий исходника

```
Returns the unique id for this asset definition.

The unique id is either automatically generated from the
name and version or explicitly supplied at construction.
```

<a id="sym-350635"></a>

## ExtAssetDefinition::GetMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 137 · prototype

```
PREGEN_API const std::optional<pxr::VtDictionary> & ExtAssetDefinition::GetMetadata() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350152)

Комментарий исходника

```
Returns additional metadata associated with the asset.

Metadata is optional and may contain arbitrary key-value
pairs used by discovery or asset processing systems.
```

<a id="sym-350636"></a>

## ExtAssetDefinition::HasMetadata

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 140 · prototype

```
PREGEN_API bool ExtAssetDefinition::HasMetadata() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350150)

Комментарий исходника

```
Returns true if metadata is present.
```

<a id="sym-350637"></a>

## ExtAssetDefinition::HasCustomUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 143 · prototype

```
PREGEN_API bool ExtAssetDefinition::HasCustomUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350151)

Комментарий исходника

```
Returns true if a custom unique id was supplied.
```

<a id="sym-350638"></a>

## ExtAssetDefinition::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 149 · prototype

```
PREGEN_API bool ExtAssetDefinition::IsValid(std::string * reason=nullptr) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350153)

Комментарий исходника

```
Returns true if this asset definition represents a valid asset.

If \p reason is provided, it will be populated with a description
of the validation failure.
```

<a id="sym-350639"></a>

## ExtAssetDefinition::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 152 · prototype

```
PREGEN_API ExtAssetDefinition::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350154)

Комментарий исходника

```
Convenience boolean conversion for validity checks.
```

<a id="sym-350640"></a>

## ExtAssetDefinition::MakeDefaultUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 155 · prototype

```
PREGEN_API std::string ExtAssetDefinition::MakeDefaultUniqueId(const std::string & name,const std::string & version)
```

[Разбор связанной реализации](symbols-0351.md#sym-350155)

Комментарий исходника

```
Generates the default unique id from the asset name and version.
```

<a id="sym-350641"></a>

## ExtAssetDefinition::HasSameFields

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 162 · prototype

```
PREGEN_API bool ExtAssetDefinition::HasSameFields(const ExtAssetDefinition & defn1,const ExtAssetDefinition & defn2)
```

[Разбор связанной реализации](symbols-0351.md#sym-350156)

Комментарий исходника

```
Returns true if two asset definitions share the same defining fields.

This comparison includes differences in metadata.
```

<a id="sym-350642"></a>

## ExtAssetDefinition::ExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/extAssetDefinition.h, строка 168 · prototype

```
PREGEN_API ExtAssetDefinition::ExtAssetDefinition(const std::string & name,const std::string & version,const pxr::SdfAssetPath & identifier,const std::string & customUniqueId,const std::optional<pxr::VtDictionary> & metadata)
```

[Разбор связанной реализации](symbols-0351.md#sym-350141)

Комментарий исходника

```
Internal constructor used to unify construction paths.
```

<a id="sym-350643"></a>

## JsonManifestSerializer::JsonManifestSerializer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 29 · prototype

```
PREGEN_API JsonManifestSerializer::JsonManifestSerializer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350644"></a>

## JsonManifestSerializer::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 31 · prototype

```
PREGEN_API bool JsonManifestSerializer::Serialize(const Manifest & manifest,ManifestPayload & payload) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350267)

<a id="sym-350645"></a>

## JsonManifestSerializer::Deserialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 34 · prototype

```
PREGEN_API Manifest JsonManifestSerializer::Deserialize(const ManifestPayload & payload) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350268)

<a id="sym-350646"></a>

## JsonManifestSerializer::GetEncoding

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 36 · prototype

```
PREGEN_API std::string JsonManifestSerializer::GetEncoding() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350269)

<a id="sym-350647"></a>

## JsonManifestSerializer::GetFileExtension

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 38 · prototype

```
PREGEN_API std::string JsonManifestSerializer::GetFileExtension() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350270)

<a id="sym-350648"></a>

## JsonManifestSerializer::GetSchemaName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 40 · prototype

```
PREGEN_API std::string JsonManifestSerializer::GetSchemaName()
```

[Разбор связанной реализации](symbols-0351.md#sym-350271)

<a id="sym-350649"></a>

## JsonManifestSerializer::GetSchemaVersion

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 42 · prototype

```
PREGEN_API std::int32_t JsonManifestSerializer::GetSchemaVersion()
```

[Разбор связанной реализации](symbols-0351.md#sym-350272)

<a id="sym-350650"></a>

## JsonManifestSerializer::Encoding

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 44 · prototype

```
PREGEN_API std::string JsonManifestSerializer::Encoding()
```

[Разбор связанной реализации](symbols-0351.md#sym-350273)

<a id="sym-350651"></a>

## JsonManifestSerializer::FileExtension

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 46 · prototype

```
PREGEN_API std::string JsonManifestSerializer::FileExtension()
```

[Разбор связанной реализации](symbols-0351.md#sym-350274)

<a id="sym-350652"></a>

## JsonManifestSerializer::MaxFileSize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonManifestSerializer.h, строка 48 · prototype

```
PREGEN_API std::size_t JsonManifestSerializer::MaxFileSize()
```

[Разбор связанной реализации](symbols-0351.md#sym-350275)

<a id="sym-350653"></a>

## JsonStoragePlugin::JsonStoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 52 · prototype

```
PREGEN_API JsonStoragePlugin::JsonStoragePlugin(const StorageOptions & options={})
```

[Разбор связанной реализации](symbols-0351.md#sym-350276)

Комментарий исходника

```
Construct a filesystem-backed storage plugin.
```

<a id="sym-350654"></a>

## JsonStoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 65 · prototype

```
PREGEN_API ManifestLoadResult JsonStoragePlugin::LoadManifestPayload(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350277)

<a id="sym-350655"></a>

## JsonStoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 78 · prototype

```
PREGEN_API ManifestSaveResult JsonStoragePlugin::StoreManifestPayload(const TargetUid & targetUid,const ManifestPayload & payload)
```

[Разбор связанной реализации](symbols-0351.md#sym-350279)

<a id="sym-350656"></a>

## JsonStoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 85 · prototype

```
PREGEN_API ManifestSaveResult JsonStoragePlugin::PersistManifestPayload(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350280)

<a id="sym-350657"></a>

## JsonStoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 92 · prototype

```
PREGEN_API ManifestPayload JsonStoragePlugin::SerializeManifest(const Manifest & manifest)
```

[Разбор связанной реализации](symbols-0351.md#sym-350281)

<a id="sym-350658"></a>

## JsonStoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 100 · prototype

```
PREGEN_API Manifest JsonStoragePlugin::DeserializeManifestPayload(const ManifestPayload & payload)
```

[Разбор связанной реализации](symbols-0351.md#sym-350282)

<a id="sym-350659"></a>

## JsonStoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 107 · prototype

```
PREGEN_API std::string JsonStoragePlugin::GetNameForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

[Разбор связанной реализации](symbols-0351.md#sym-350283)

<a id="sym-350660"></a>

## JsonStoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 116 · prototype

```
PREGEN_API std::string JsonStoragePlugin::GetPackageSubPathForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

[Разбор связанной реализации](symbols-0351.md#sym-350284)

<a id="sym-350661"></a>

## JsonStoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 122 · prototype

```
PREGEN_API std::string JsonStoragePlugin::GetPathForManifest(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350287)

<a id="sym-350662"></a>

## JsonStoragePlugin::_CheckOrCreateManifestDir

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/jsonStoragePlugin.h, строка 126 · prototype

```
void JsonStoragePlugin::_CheckOrCreateManifestDir(const std::string & manifestDir)
```

[Разбор связанной реализации](symbols-0351.md#sym-350285)

Комментарий исходника

```
Validate and optionally create the manifest directory.
```

<a id="sym-350663"></a>

## Manifest::Manifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 74 · prototype

```
PREGEN_API Manifest::Manifest()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350664"></a>

## Manifest::GetTargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 79 · prototype

```
PREGEN_API TargetUid Manifest::GetTargetUid() const
```

Комментарий исходника

```
Returns the target identifier sourced from the attached TargetData.

Returns an invalid TargetUid when no target data is attached.
```

<a id="sym-350665"></a>

## Manifest::AddProduct

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 85 · prototype

```
PREGEN_API void Manifest::AddProduct(const Product & product)
```

[Разбор связанной реализации](symbols-0351.md#sym-350336)

Комментарий исходника

```
Adds a product entry to the manifest.

Products describe Unreal assets generated when this target is
materialized.
```

<a id="sym-350666"></a>

## Manifest::GetProducts

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 88 · prototype

```
PREGEN_API const std::vector<Product> & Manifest::GetProducts() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350337)

Комментарий исходника

```
Returns the list of products associated with this manifest.
```

<a id="sym-350667"></a>

## Manifest::SetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 99 · prototype

```
PREGEN_API void Manifest::SetTargetData(const TargetDataRefPtr & targetData)
```

[Разбор связанной реализации](symbols-0351.md#sym-350338)

Комментарий исходника

```
Attaches the originating target data to this manifest.

The target data carries the manifest's target identifier (via
GetTargetUid) plus the asset definition stack, dependencies, and
per-info permutation ops that produced this manifest. Storage
plugins use it to serialize a snapshot of the originating target
alongside the products.

May be set to a null pointer to clear any previously attached data.
```

<a id="sym-350668"></a>

## Manifest::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 104 · prototype

```
PREGEN_API const TargetDataRefPtr & Manifest::GetTargetData() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350339)

Комментарий исходника

```
Returns the target data attached to this manifest.

May return null if no target data was attached.
```

<a id="sym-350669"></a>

## Manifest::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 108 · prototype

```
PREGEN_API bool Manifest::IsValid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350340)

Комментарий исходника

```
Returns true if this manifest has valid target data attached and at
least one product.
```

<a id="sym-350670"></a>

## Manifest::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifest.h, строка 111 · prototype

```
PREGEN_API Manifest::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350341)

Комментарий исходника

```
Convenience boolean conversion that returns IsValid().
```

<a id="sym-350671"></a>

## ManifestSerializer::~ManifestSerializer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifestSerializer.h, строка 50 · prototype

```
PREGEN_API ManifestSerializer::~ManifestSerializer()
```

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-350672"></a>

## ManifestSerializer::GetFileExtension

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifestSerializer.h, строка 56 · prototype

```
PREGEN_API std::string ManifestSerializer::GetFileExtension() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350673"></a>

## ManifestSerializer::GetEncoding

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifestSerializer.h, строка 62 · prototype

```
PREGEN_API std::string ManifestSerializer::GetEncoding() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350674"></a>

## ManifestSerializer::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifestSerializer.h, строка 71 · prototype

```
PREGEN_API bool ManifestSerializer::Serialize(const Manifest & manifest,ManifestPayload & payload) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350675"></a>

## ManifestSerializer::Deserialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/manifestSerializer.h, строка 79 · prototype

```
PREGEN_API Manifest ManifestSerializer::Deserialize(const ManifestPayload & payload) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350676"></a>

## PermutationOp::~PermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 57 · prototype

```
PREGEN_API PermutationOp::~PermutationOp()
```

[Разбор связанной реализации](symbols-0351.md#sym-350346)

<a id="sym-350677"></a>

## PermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 60 · prototype

```
void PermutationOp::Apply(pxr::UsdPrim & prim)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350678"></a>

## PermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 63 · prototype

```
std::string PermutationOp::GetUniqueId() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350679"></a>

## PermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 66 · prototype

```
void PermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350680"></a>

## PermutationOp::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 79 · prototype

```
PREGEN_API bool PermutationOp::RegisterFactory(const std::string & typeName,FromSpecFn fn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350347)

Комментарий исходника

```
Registers a factory used to reconstruct ops authored with the given
prim spec type name. Type names must match the value written by the
associated subclass's Serialize() implementation.

Returns false if a factory for the type name was already registered.
```

<a id="sym-350681"></a>

## PermutationOp::CreateFromSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 87 · prototype

```
PREGEN_API PermutationOpRefPtr PermutationOp::CreateFromSpec(const pxr::SdfPrimSpecHandle & primSpec)
```

[Разбор связанной реализации](symbols-0351.md#sym-350348)

Комментарий исходника

```
Reconstructs a PermutationOp from a serialized prim spec.

The prim spec's type name is used to look up a factory previously
registered via RegisterFactory(). Returns nullptr if no factory is
registered for the spec's type name, or if the spec is null.
```

<a id="sym-350682"></a>

## UsdVariantPermutationOp::UsdVariantPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 105 · prototype

```
PREGEN_API UsdVariantPermutationOp::UsdVariantPermutationOp(const std::string & variantSetName,const std::string & variantName)
```

[Разбор связанной реализации](symbols-0351.md#sym-350349)

Комментарий исходника

```
Constructs a variant permutation operation.
```

<a id="sym-350683"></a>

## UsdVariantPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 110 · prototype

```
PREGEN_API PermutationOpRefPtr UsdVariantPermutationOp::FromSerialized(const std::string & variantSetName,const std::string & variantName)
```

[Разбор связанной реализации](symbols-0351.md#sym-350350)

Комментарий исходника

```
Equivalent to calling the standard constructor; provided for symmetry
with the other PermutationOp subclasses.
```

<a id="sym-350684"></a>

## UsdVariantPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 115 · prototype

```
PREGEN_API void UsdVariantPermutationOp::Apply(pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350351)

Комментарий исходника

```
Applies the variant selection to the prim.
```

<a id="sym-350685"></a>

## UsdVariantPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 118 · prototype

```
PREGEN_API std::string UsdVariantPermutationOp::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350352)

Комментарий исходника

```
Returns the unique identifier for this operation.
```

<a id="sym-350686"></a>

## UsdVariantPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 121 · prototype

```
PREGEN_API void UsdVariantPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350353)

Комментарий исходника

```
Serializes parameters to the given prim spec.
```

<a id="sym-350687"></a>

## UsdVariantPermutationOp::GetVariantSelection

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 124 · prototype

```
PREGEN_API std::pair<std::string,std::string> UsdVariantPermutationOp::GetVariantSelection() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350355)

Комментарий исходника

```
Returns the variant set and variant name.
```

<a id="sym-350688"></a>

## UsdVariantPermutationOp::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 126 · prototype

```
PREGEN_API bool UsdVariantPermutationOp::operator ==(const UsdVariantPermutationOp & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350356)

<a id="sym-350689"></a>

## UsdVariantPermutationOp::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 127 · prototype

```
PREGEN_API bool UsdVariantPermutationOp::operator !=(const UsdVariantPermutationOp & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350357)

<a id="sym-350690"></a>

## UsdInheritPermutationOp::UsdInheritPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 145 · prototype

```
PREGEN_API UsdInheritPermutationOp::UsdInheritPermutationOp(const pxr::SdfPath & pathToInherit,pxr::SdfListOpType listOpType=pxr::SdfListOpTypePrepended)
```

[Разбор связанной реализации](symbols-0351.md#sym-350358)

<a id="sym-350691"></a>

## UsdInheritPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 151 · prototype

```
PREGEN_API PermutationOpRefPtr UsdInheritPermutationOp::FromSerialized(const pxr::SdfPath & pathToInherit,pxr::SdfListOpType listOpType=pxr::SdfListOpTypePrepended)
```

[Разбор связанной реализации](symbols-0351.md#sym-350359)

Комментарий исходника

```
Equivalent to calling the standard constructor; provided for symmetry
with the other PermutationOp subclasses.
```

<a id="sym-350692"></a>

## UsdInheritPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 156 · prototype

```
PREGEN_API void UsdInheritPermutationOp::Apply(pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350360)

Комментарий исходника

```
Applies the inherit to the prim.
```

<a id="sym-350693"></a>

## UsdInheritPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 159 · prototype

```
PREGEN_API std::string UsdInheritPermutationOp::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350361)

Комментарий исходника

```
Returns the unique identifier for this operation.
```

<a id="sym-350694"></a>

## UsdInheritPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 162 · prototype

```
PREGEN_API void UsdInheritPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350362)

Комментарий исходника

```
Serializes parameters to the given prim spec.
```

<a id="sym-350695"></a>

## UsdInheritPermutationOp::GetPathToInherit

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 165 · prototype

```
PREGEN_API const pxr::SdfPath & UsdInheritPermutationOp::GetPathToInherit() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350364)

Комментарий исходника

```
Returns the path that will be inherited.
```

<a id="sym-350696"></a>

## UsdInheritPermutationOp::GetListOpType

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 168 · prototype

```
PREGEN_API pxr::SdfListOpType UsdInheritPermutationOp::GetListOpType() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350365)

Комментарий исходника

```
Returns the list operation type used when authoring the inherit.
```

<a id="sym-350697"></a>

## SchemaApplyPermutationOp::SchemaApplyPermutationOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 187 · prototype

```
PREGEN_API SchemaApplyPermutationOp::SchemaApplyPermutationOp(const std::string & schemaName)
```

[Разбор связанной реализации](symbols-0351.md#sym-350366)

Комментарий исходника

```
Constructs an operation that applies the given schema.
```

<a id="sym-350698"></a>

## SchemaApplyPermutationOp::FromSerialized

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 193 · prototype

```
PREGEN_API PermutationOpRefPtr SchemaApplyPermutationOp::FromSerialized(const std::string & schemaName)
```

[Разбор связанной реализации](symbols-0351.md#sym-350367)

Комментарий исходника

```
Reconstructs a schema-apply permutation operation from serialized fields.

Equivalent to calling the standard constructor; provided for symmetry
with the other PermutationOp subclasses.
```

<a id="sym-350699"></a>

## SchemaApplyPermutationOp::Apply

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 196 · prototype

```
PREGEN_API void SchemaApplyPermutationOp::Apply(pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350368)

Комментарий исходника

```
Applies the schema to the prim.
```

<a id="sym-350700"></a>

## SchemaApplyPermutationOp::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 199 · prototype

```
PREGEN_API std::string SchemaApplyPermutationOp::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350369)

Комментарий исходника

```
Returns the unique identifier for this operation.
```

<a id="sym-350701"></a>

## SchemaApplyPermutationOp::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 202 · prototype

```
PREGEN_API void SchemaApplyPermutationOp::Serialize(pxr::SdfPrimSpecHandle & primSpec) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350371)

Комментарий исходника

```
Serializes parameters to the given prim spec.
```

<a id="sym-350702"></a>

## SchemaApplyPermutationOp::GetSchemaName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/permutationOps.h, строка 204 · prototype

```
PREGEN_API std::string SchemaApplyPermutationOp::GetSchemaName() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350370)

<a id="sym-350703"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 46 · prototype

```
PREGEN_API PrimPermutation::PrimPermutation()
```

Комментарий исходника

```
Constructs an empty permutation
```

<a id="sym-350704"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 49 · prototype

```
PREGEN_API PrimPermutation::PrimPermutation(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350394)

Комментарий исходника

```
Constructs an empty permutation for the given prim path.
```

<a id="sym-350705"></a>

## PrimPermutation::PrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 52 · prototype

```
PREGEN_API PrimPermutation::PrimPermutation(const pxr::SdfPath & path,const PermutationOpVector & ops)
```

[Разбор связанной реализации](symbols-0351.md#sym-350395)

Комментарий исходника

```
Constructs a permutation with an initial set of operations.
```

<a id="sym-350706"></a>

## PrimPermutation::GetPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 56 · prototype

```
PREGEN_API const pxr::SdfPath & PrimPermutation::GetPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350396)

Комментарий исходника

```
Returns the prim path associated with this permutation.
```

<a id="sym-350707"></a>

## PrimPermutation::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 62 · prototype

```
PREGEN_API std::string PrimPermutation::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350397)

Комментарий исходника

```
Returns a stable unique identifier for this permutation.

The identifier is derived from the prim path and the set of
permutation operations.
```

<a id="sym-350708"></a>

## PrimPermutation::AppendOp

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 68 · prototype

```
PREGEN_API bool PrimPermutation::AppendOp(const PermutationOpRefPtr & op)
```

[Разбор связанной реализации](symbols-0351.md#sym-350398)

Комментарий исходника

```
Appends a permutation operation.

Returns false if an operation with the same unique identifier
has already been added.
```

<a id="sym-350709"></a>

## PrimPermutation::GetOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 71 · prototype

```
PREGEN_API const PermutationOpVector & PrimPermutation::GetOps() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350399)

Комментарий исходника

```
Returns the ordered set of permutation operations.
```

<a id="sym-350710"></a>

## PrimPermutation::RemoveOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 74 · prototype

```
PREGEN_API void PrimPermutation::RemoveOps(const PermutationOpVector & opsToRemove)
```

[Разбор связанной реализации](symbols-0351.md#sym-350400)

Комментарий исходника

```
Removes the specified operations from the permutation.
```

<a id="sym-350711"></a>

## PrimPermutation::IsEmpty

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 77 · prototype

```
PREGEN_API bool PrimPermutation::IsEmpty() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350401)

Комментарий исходника

```
Returns true if this permutation contains no operations.
```

<a id="sym-350712"></a>

## PrimPermutation::GetConsumesDescendants

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 86 · prototype

```
PREGEN_API bool PrimPermutation::GetConsumesDescendants() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350402)

Комментарий исходника

```
Returns true if this permutation consumes descendant scene
description.

When enabled, all descendant scene description is treated as belonging
to the asset owning this permutation, regardless of asset boundaries
in descendant prims. This can needed if a schema modifies the ownership
semantics of the asset hierarchy (the UE collapsing schema for example)
```

<a id="sym-350713"></a>

## PrimPermutation::SetConsumesDescendants

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 89 · prototype

```
PREGEN_API void PrimPermutation::SetConsumesDescendants(bool value)
```

[Разбор связанной реализации](symbols-0351.md#sym-350403)

Комментарий исходника

```
Sets whether this permutation consumes descendant scene description.
```

<a id="sym-350714"></a>

## PrimPermutation::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/primPermutation.h, строка 92 · prototype

```
PREGEN_API PrimPermutation::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350404)

Комментарий исходника

```
Convenience boolean conversion for validity checks.
```

<a id="sym-350715"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 64 · prototype

```
PREGEN_API SceneDiscovery::SceneDiscovery(const pxr::UsdStageRefPtr & stage)
```

Комментарий исходника

```
Constructs a traversal using the default tracker configuration.
```

<a id="sym-350716"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 67 · prototype

```
PREGEN_API SceneDiscovery::SceneDiscovery(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options)
```

[Разбор связанной реализации](symbols-0351.md#sym-350420)

Комментарий исходника

```
Constructs a traversal with custom tracker options.
```

<a id="sym-350717"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 70 · prototype

```
PREGEN_API SceneDiscovery::SceneDiscovery(const SceneDiscovery &)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350718"></a>

## SceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 71 · prototype

```
PREGEN_API SceneDiscovery & SceneDiscovery::operator =(const SceneDiscovery &)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-350719"></a>

## SceneDiscovery::SceneDiscovery

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 72 · prototype

```
PREGEN_API SceneDiscovery::SceneDiscovery(SceneDiscovery &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350720"></a>

## SceneDiscovery::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 73 · prototype

```
PREGEN_API SceneDiscovery & SceneDiscovery::operator =(SceneDiscovery &&)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-350721"></a>

## SceneDiscovery::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 79 · prototype

```
PREGEN_API TargetDataRefPtr SceneDiscovery::GetTargetData(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350425)

Комментарий исходника

```
Returns the TargetData associated with a previously discovered target.

The provided identifier must originate from the results returned by
TraverseAndFindTargets.
```

<a id="sym-350722"></a>

## SceneDiscovery::TraverseAndFindTargets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 87 · prototype

```
PREGEN_API bool SceneDiscovery::TraverseAndFindTargets(ResultMap & results)
```

Комментарий исходника

```
Traverses the stage and discovers all targets.

The results map will be populated with scene paths mapped to the list
of TargetUid identifiers discovered at each location.

Returns false if traversal encountered fatal tracking errors.
```

<a id="sym-350723"></a>

## SceneDiscovery::SaveDiscoveryData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 93 · prototype

```
PREGEN_API bool SceneDiscovery::SaveDiscoveryData(const std::string & filename)
```

[Разбор связанной реализации](symbols-0351.md#sym-350426)

Комментарий исходника

```
Saves the internal discovery data layer produced by the tracker.

This layer contains serialized target and definition data collected
during traversal.
```

<a id="sym-350724"></a>

## SceneDiscovery::_Traverse

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneDiscovery.h, строка 97 · prototype

```
void SceneDiscovery::_Traverse(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350427)

<a id="sym-350725"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 154 · prototype

```
PREGEN_API TrackedPrim::TrackedPrim(TrackedPrim &&)
```

[Разбор связанной реализации](symbols-0351.md#sym-350431)

Комментарий исходника

```
Move construction is supported so the object can be returned
directly from SceneTracker APIs.
```

<a id="sym-350726"></a>

## TrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 156 · prototype

```
TrackedPrim & TrackedPrim::operator =(TrackedPrim &&)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-350727"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 157 · prototype

```
TrackedPrim::TrackedPrim(const TrackedPrim &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-350728"></a>

## TrackedPrim::operator =

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 158 · prototype

```
TrackedPrim & TrackedPrim::operator =(const TrackedPrim &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-350729"></a>

## TrackedPrim::~TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 161 · prototype

```
PREGEN_API TrackedPrim::~TrackedPrim()
```

[Разбор связанной реализации](symbols-0351.md#sym-350430)

Комментарий исходника

```
Finalizes tracking for the prim and restores tracker state.
```

<a id="sym-350730"></a>

## TrackedPrim::HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 165 · prototype

```
PREGEN_API bool TrackedPrim::HasUnprocessedPermutations() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350432)

Комментарий исходника

```
Returns true if additional permutations remain to be processed.
```

<a id="sym-350731"></a>

## TrackedPrim::PrepareNextPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 174 · prototype

```
PREGEN_API bool TrackedPrim::PrepareNextPermutation()
```

[Разбор связанной реализации](symbols-0351.md#sym-350433)

Комментарий исходника

```
Prepares the next permutation for evaluation.

Each successful call prepares tracker state so traversal can
re-enter the same prim to process another permutation branch.

Returns false when no further permutations remain.
```

<a id="sym-350732"></a>

## TrackedPrim::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 176 · prototype

```
PREGEN_API TrackedPrim::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350434)

<a id="sym-350733"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 229 · prototype

```
TrackedPrim::TrackedPrim()
```

[Разбор связанной реализации](symbols-0351.md#sym-350428)

<a id="sym-350734"></a>

## TrackedPrim::TrackedPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 231 · prototype

```
TrackedPrim::TrackedPrim(const pxr::UsdPrim & prim,std::shared_ptr<class SceneTracker> tracker)
```

[Разбор связанной реализации](symbols-0351.md#sym-350429)

<a id="sym-350735"></a>

## TrackedPrim::_IsUsdPrimValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 234 · prototype

```
bool TrackedPrim::_IsUsdPrimValid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350435)

<a id="sym-350736"></a>

## SceneTracker::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 275 · prototype

```
PREGEN_API SceneTrackerRefPtr SceneTracker::Create(const pxr::UsdStageRefPtr & stage)
```

[Разбор связанной реализации](symbols-0351.md#sym-350436)

<a id="sym-350737"></a>

## SceneTracker::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 279 · prototype

```
PREGEN_API SceneTrackerRefPtr SceneTracker::Create(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options)
```

[Разбор связанной реализации](symbols-0351.md#sym-350437)

<a id="sym-350738"></a>

## SceneTracker::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 282 · prototype

```
PREGEN_API const DiscoveryOptions & SceneTracker::GetOptions() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350443)

Комментарий исходника

```
Returns the tracker configuration.
```

<a id="sym-350739"></a>

## SceneTracker::GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 296 · prototype

```
PREGEN_API pxr::SdfPath SceneTracker::GetInitialPath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350444)

Комментарий исходника

```
Returns the path from which scene discovery starts.

By default this will be the stage default prim, or the pseudo root if the
stage does not have an authored default. A discovery plugin can nominate
an initial path, which can be useful when the assets are known to exist
in a subsection of the scene. The initial path can also be overridden
in the discovery options.

Specifying a non-root initial path limits discovery to that subtree.
Ancestor assets that would normally be discovered will be skipped and so
this is not intended as a general-purpose filtering mechanism. To filter
prims, implement the logic in the discovery plugin’s PrunePrim() method.
```

<a id="sym-350740"></a>

## SceneTracker::GetTargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 301 · prototype

```
PREGEN_API TargetDataRefPtr SceneTracker::GetTargetData(const TargetUid & targetId) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350445)

Комментарий исходника

```
Returns target data for the given target identifier.

The identifier must originate from the target created callback.
```

<a id="sym-350741"></a>

## SceneTracker::HasErrors

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 304 · prototype

```
PREGEN_API bool SceneTracker::HasErrors() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350446)

Комментарий исходника

```
Returns true if errors were encountered during tracking.
```

<a id="sym-350742"></a>

## SceneTracker::SaveDataLayer

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 307 · prototype

```
PREGEN_API bool SceneTracker::SaveDataLayer(const std::string & filename) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350447)

Комментарий исходника

```
Saves the internal Sdf data layer representation to disk.
```

<a id="sym-350743"></a>

## SceneTracker::StartTrackingPrim

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 315 · prototype

```
PREGEN_API TrackedPrim SceneTracker::StartTrackingPrim(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350440)

Комментарий исходника

```
Begins tracking a prim during traversal.

The current implementation requires prims to be visited strictly in
parent-to-child namespace order. Invoking this function on prims out of
traversal order will lead to undefined behavior.
```

<a id="sym-350744"></a>

## SceneTracker::SetTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 318 · prototype

```
PREGEN_API void SceneTracker::SetTargetCreatedCallback(const TargetCreatedCallback & callback)
```

[Разбор связанной реализации](symbols-0351.md#sym-350441)

Комментарий исходника

```
Registers a callback invoked whenever a new target is created.
```

<a id="sym-350745"></a>

## SceneTracker::RemoveTargetCreatedCallback

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 321 · prototype

```
PREGEN_API void SceneTracker::RemoveTargetCreatedCallback()
```

[Разбор связанной реализации](symbols-0351.md#sym-350442)

Комментарий исходника

```
Removes the active target created callback.
```

<a id="sym-350746"></a>

## SceneTracker::_ErrorMark::Set

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 348 · function

```
void SceneTracker::_ErrorMark::Set(const pxr::SdfPath & path)
```

AST · строки 348–352

```
350 Записывает в _errDepth значение path.GetPathElementCount()
351 Вызывает _paths.insert(path)
```

<a id="sym-350747"></a>

## SceneTracker::_ErrorMark::Check

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 354 · function

```
bool SceneTracker::_ErrorMark::Check(const pxr::SdfPath & path)
```

AST · строки 354–369

```
356 Если (!_errDepth.has_value())
358   Возвращает true
360 Иначе
360   Если (path.GetPathElementCount() > *_errDepth)
362     Возвращает false
364   Иначе
366     Записывает в _errDepth значение std::nullopt
367     Возвращает true
```

<a id="sym-350748"></a>

## SceneTracker::_ErrorMark::HasErrors

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 371 · function

```
bool SceneTracker::_ErrorMark::HasErrors() const
```

AST · строки 371–373

```
372 Возвращает !_paths.empty()
```

<a id="sym-350749"></a>

## SceneTracker::_PrimPermutationState::_PrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 390 · prototype

```
SceneTracker::_PrimPermutationState::_PrimPermutationState(const PrimPermutationConstRefPtr & authoredPerm)
```

[Разбор связанной реализации](symbols-0351.md#sym-350476)

Комментарий исходника

```
Create a state and authored permutation, but no permutation set.
```

<a id="sym-350750"></a>

## SceneTracker::_PrimPermutationState::_PrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 393 · prototype

```
SceneTracker::_PrimPermutationState::_PrimPermutationState(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350477)

Комментарий исходника

```
Create permutation set for the given path, but no authored permutation.
```

<a id="sym-350751"></a>

## SceneTracker::_PrimPermutationState::HasAuthoredPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 396 · prototype

```
bool SceneTracker::_PrimPermutationState::HasAuthoredPermutation() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350478)

Комментарий исходника

```
Return true if the state has a valid authored permutation.
```

<a id="sym-350752"></a>

## SceneTracker::_PrimPermutationState::HasPermutationSet

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 399 · prototype

```
bool SceneTracker::_PrimPermutationState::HasPermutationSet() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350479)

Комментарий исходника

```
Return true if the state has a valid permutation set.
```

<a id="sym-350753"></a>

## SceneTracker::SceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 424 · prototype

```
SceneTracker::SceneTracker(const pxr::UsdStageRefPtr & stage)
```

[Разбор связанной реализации](symbols-0351.md#sym-350439)

<a id="sym-350754"></a>

## SceneTracker::SceneTracker

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 426 · prototype

```
SceneTracker::SceneTracker(const pxr::UsdStageRefPtr & stage,const DiscoveryOptions & options,const DiscoveryPluginRefPtr & discoveryPlugin)
```

[Разбор связанной реализации](symbols-0351.md#sym-350438)

<a id="sym-350755"></a>

## SceneTracker::_SetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 430 · prototype

```
void SceneTracker::_SetInitialPath()
```

[Разбор связанной реализации](symbols-0351.md#sym-350448)

<a id="sym-350756"></a>

## SceneTracker::_AddPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 436 · prototype

```
void SceneTracker::_AddPrimPermutations(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350452)

<a id="sym-350757"></a>

## SceneTracker::_ApplyPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 438 · prototype

```
_PermutationApplyResult SceneTracker::_ApplyPermutationOps(const PrimPermutationRefPtr & perm)
```

[Разбор связанной реализации](symbols-0351.md#sym-350463)

<a id="sym-350758"></a>

## SceneTracker::_GetCurrentPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 440 · prototype

```
std::vector<PrimPermutationRefPtr> SceneTracker::_GetCurrentPermutations(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350456)

<a id="sym-350759"></a>

## SceneTracker::_GetNextPermutationIndex

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 442 · prototype

```
types::int32 SceneTracker::_GetNextPermutationIndex() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350468)

<a id="sym-350760"></a>

## SceneTracker::_HasUnprocessedPermutations

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 444 · prototype

```
bool SceneTracker::_HasUnprocessedPermutations(const pxr::UsdPrim & prim) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350455)

<a id="sym-350761"></a>

## SceneTracker::_FindPrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 446 · prototype

```
_PrimPermutationState * SceneTracker::_FindPrimPermutationState(const pxr::SdfPath & path)
```

[Разбор связанной реализации](symbols-0351.md#sym-350453)

<a id="sym-350762"></a>

## SceneTracker::_FindPrimPermutationState

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 448 · prototype

```
const _PrimPermutationState * SceneTracker::_FindPrimPermutationState(const pxr::SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-350763"></a>

## SceneTracker::_GetDefinitionFromPlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 454 · prototype

```
const ExtAssetDefinition * SceneTracker::_GetDefinitionFromPlugin(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350469)

<a id="sym-350764"></a>

## SceneTracker::_CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 456 · prototype

```
const ExtAssetDefinition * SceneTracker::_CreateRootDefinition(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350470)

<a id="sym-350765"></a>

## SceneTracker::_CreateAndPushNewItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 458 · prototype

```
void SceneTracker::_CreateAndPushNewItem(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350471)

<a id="sym-350766"></a>

## SceneTracker::_GetCurrentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 461 · prototype

```
internal::Item * SceneTracker::_GetCurrentItem()
```

[Разбор связанной реализации](symbols-0351.md#sym-350466)

<a id="sym-350767"></a>

## SceneTracker::_GetCurrentItem

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 463 · prototype

```
const internal::Item * SceneTracker::_GetCurrentItem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-350768"></a>

## SceneTracker::_PushAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 465 · prototype

```
bool SceneTracker::_PushAsset(const pxr::UsdPrim & prim,const ExtAssetDefinition * assetDefn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350450)

<a id="sym-350769"></a>

## SceneTracker::_PushPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 467 · prototype

```
void SceneTracker::_PushPermutation(const PrimPermutationRefPtr & perm)
```

[Разбор связанной реализации](symbols-0351.md#sym-350457)

<a id="sym-350770"></a>

## SceneTracker::_PopAssetOrPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 469 · prototype

```
void SceneTracker::_PopAssetOrPermutation(const pxr::SdfPath & primPath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350458)

<a id="sym-350771"></a>

## SceneTracker::_PopPurpose

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 471 · prototype

```
void SceneTracker::_PopPurpose()
```

[Разбор связанной реализации](symbols-0351.md#sym-350460)

<a id="sym-350772"></a>

## SceneTracker::_GatherPrimData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 478 · prototype

```
void SceneTracker::_GatherPrimData(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350462)

<a id="sym-350773"></a>

## SceneTracker::_GetOverrideDepthForSpec

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 480 · prototype

```
types::int32 SceneTracker::_GetOverrideDepthForSpec(const pxr::PcpPrimIndex & index,const pxr::SdfPrimSpecHandle & spec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-350774"></a>

## SceneTracker::_BlockNewlyDiscoveredVariantSets

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 506 · prototype

```
void SceneTracker::_BlockNewlyDiscoveredVariantSets(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350465)

Комментарий исходника

```
Blocks variant sets that have not yet been seen by the permutation state
for this prim. Each time a discovery plugin reports variant sets for a
prim in all-permutations mode, there are two scenarios:

1. The variant set is being reported for the first time, and its variants
have not yet been visited (composed and traversed).

2. The variant set is already active, because the tracker has applied
permutation ops that select it.

For (1), we must block newly discovered variant sets so that their
selections are not incorporated into the scene description we are
inspecting. This effectively gives us a clean starting state. This is
especially important for nested variants, where multiple variants that
appear as siblings when queried via GetVariantSets may actually be
nested—blocking one can cause others to disappear entirely.

For (2), it is important that we do not block these variant sets, as they
are already contributing to the composed scene state.

The _PrimPermutationState structure maintains a list of variant sets it
has blocked, and only applies blocking to those not already in the list.
```

<a id="sym-350775"></a>

## SceneTracker::_ScopeMatchesAuthoredPermutation

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 513 · prototype

```
bool SceneTracker::_ScopeMatchesAuthoredPermutation(const internal::ItemScope * itemScope) const
```

Комментарий исходника

```
Returns true if the given scope represents the original authored
permutation state of the supplied stage (i.e. before any permutations
were applied)  This is only needed right now so that the LayerWriter is
able to author a mirror of the supplied scene hierarchy into the
discovery data layer (which is purely for diagnostic purposes).
```

<a id="sym-350776"></a>

## SceneTracker::_MakeItemView

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 515 · prototype

```
pxr::TfSpan<internal::Item * > SceneTracker::_MakeItemView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-350777"></a>

## SceneTracker::_MakeAssetHierarchyString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 517 · prototype

```
std::string SceneTracker::_MakeAssetHierarchyString() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350474)

<a id="sym-350778"></a>

## SceneTracker::_TrackPurpose

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 519 · prototype

```
void SceneTracker::_TrackPurpose(const pxr::UsdPrim & prim)
```

[Разбор связанной реализации](symbols-0351.md#sym-350473)

<a id="sym-350779"></a>

## SceneTracker::_ToPurposeMask

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/sceneTracker.h, строка 521 · prototype

```
_PurposeMask SceneTracker::_ToPurposeMask(const pxr::TfToken & purpose)
```

[Разбор связанной реализации](symbols-0351.md#sym-350480)

<a id="sym-350780"></a>

## StorageOptions::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storageOptions.h, строка 64 · prototype

```
PREGEN_API bool StorageOptions::operator ==(const StorageOptions & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-350781"></a>

## StorageOptions::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storageOptions.h, строка 66 · prototype

```
PREGEN_API bool StorageOptions::operator !=(const StorageOptions & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350482)

<a id="sym-350782"></a>

## StorageOptions::DumpToString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storageOptions.h, строка 68 · prototype

```
PREGEN_API std::string StorageOptions::DumpToString() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350483)

<a id="sym-350783"></a>

## StoragePlugin::StoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 58 · prototype

```
PREGEN_API StoragePlugin::StoragePlugin(const StorageOptions & options={})
```

[Разбор связанной реализации](symbols-0351.md#sym-350492)

<a id="sym-350784"></a>

## StoragePlugin::~StoragePlugin

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 60 · prototype

```
PREGEN_API StoragePlugin::~StoragePlugin()
```

[Разбор связанной реализации](symbols-0351.md#sym-350493)

<a id="sym-350785"></a>

## StoragePlugin::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 68 · prototype

```
PREGEN_API bool StoragePlugin::Initialize()
```

[Разбор связанной реализации](symbols-0351.md#sym-350494)

Комментарий исходника

```
Performs any one-time setup required to get the plugin into an
operational state.

The base implementation performs no work and returns true.

\return Returns true on success, or false if initialization failed.
```

<a id="sym-350786"></a>

## StoragePlugin::Shutdown

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 82 · prototype

```
PREGEN_API bool StoragePlugin::Shutdown()
```

[Разбор связанной реализации](symbols-0351.md#sym-350495)

Комментарий исходника

```
Performs cleanup prior to shutting down the plugin.

Plugins may override this method to release resources acquired during
Initialize()

Shutdown() is intended to be paired with Initialize() as part of the
plugin lifecycle and should typically be called explicitly by the
owning system before destroying the plugin instance.

The base implementation performs no work and returns true.

\return Returns true on success, or false if clean shutdown failed.
```

<a id="sym-350787"></a>

## StoragePlugin::LoadManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 95 · prototype

```
PREGEN_API ManifestLoadResult StoragePlugin::LoadManifestPayload(const TargetUid & targetUid)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350788"></a>

## StoragePlugin::StoreManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 109 · prototype

```
PREGEN_API ManifestSaveResult StoragePlugin::StoreManifestPayload(const TargetUid & targetUid,const ManifestPayload & payload)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350789"></a>

## StoragePlugin::PersistManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 122 · prototype

```
PREGEN_API ManifestSaveResult StoragePlugin::PersistManifestPayload(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350496)

<a id="sym-350790"></a>

## StoragePlugin::SerializeManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 128 · prototype

```
PREGEN_API ManifestPayload StoragePlugin::SerializeManifest(const Manifest & manifest)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350791"></a>

## StoragePlugin::DeserializeManifestPayload

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 134 · prototype

```
PREGEN_API Manifest StoragePlugin::DeserializeManifestPayload(const ManifestPayload & payload)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350792"></a>

## StoragePlugin::GetNameForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 141 · prototype

```
PREGEN_API std::string StoragePlugin::GetNameForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350793"></a>

## StoragePlugin::GetPackageSubPathForUAsset

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 151 · prototype

```
PREGEN_API std::string StoragePlugin::GetPackageSubPathForUAsset(const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350794"></a>

## StoragePlugin::GetPathForManifest

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 162 · prototype

```
PREGEN_API std::string StoragePlugin::GetPathForManifest(const TargetUid & targetUid)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-350795"></a>

## StoragePlugin::DefaultPackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 168 · prototype

```
PREGEN_API const std::string & StoragePlugin::DefaultPackageSubPathTemplate()
```

[Разбор связанной реализации](symbols-0351.md#sym-350498)

Комментарий исходника

```
Default template used by ResolvePackageSubPathTemplate when no
explicit template is provided. Matches the layout the built-in
plugins used before the template became configurable, e.g.
"assets/tree_02/versions/v01/permutations/2559017893".
```

<a id="sym-350796"></a>

## StoragePlugin::EmptyValueSentinel

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 174 · prototype

```
PREGEN_API const std::string & StoragePlugin::EmptyValueSentinel()
```

[Разбор связанной реализации](symbols-0351.md#sym-350499)

Комментарий исходника

```
Sentinel substituted for placeholder values that resolve to empty
(or to an entirely non-alphanumeric string). Keeps templates like
"versions/${DEFINITION_VERSION}/" producing "versions/_/" rather
than orphan "versions/" segments when a definition has no version.
```

<a id="sym-350797"></a>

## StoragePlugin::ResolvePackageSubPathTemplate

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 210 · prototype

```
PREGEN_API std::string StoragePlugin::ResolvePackageSubPathTemplate(const std::string & templateStr,const TargetUid & targetUid,const std::vector<const ExtAssetDefinition * > & definitions,const std::string & assetType,const std::unordered_map<std::string,std::string> & extraSubstitutions={} )
```

[Разбор связанной реализации](symbols-0351.md#sym-350500)

<a id="sym-350798"></a>

## StoragePlugin::GetOptions

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePlugin.h, строка 218 · prototype

```
PREGEN_API const StorageOptions & StoragePlugin::GetOptions() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350497)

<a id="sym-350799"></a>

## StoragePluginRegistry::RegisterFactory

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePluginRegistry.h, строка 77 · prototype

```
PREGEN_API bool StoragePluginRegistry::RegisterFactory(const std::string & name,FactoryFn fn)
```

[Разбор связанной реализации](symbols-0351.md#sym-350505)

Комментарий исходника

```
Register a storage plugin factory under a given name.

Returns true if the factory was successfully registered.
If a factory with the same name already exists, registration
will fail.
```

<a id="sym-350800"></a>

## StoragePluginRegistry::Create

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePluginRegistry.h, строка 88 · prototype

```
PREGEN_API StoragePluginRefPtr StoragePluginRegistry::Create(const StorageOptions & options) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350506)

Комментарий исходника

```
Create a storage plugin instance.

The registry will invoke the factory associated with
`options.storagePluginName`, forwarding `options`, and return the
resulting instance wrapped in a shared_ptr. An empty plugin
name resolves to the built-in JSON plugin ("json_storage").

Returns nullptr if no plugin has been registered under the
requested name.
```

<a id="sym-350801"></a>

## StoragePluginRegistry::GetInstance

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePluginRegistry.h, строка 93 · prototype

```
PREGEN_API StoragePluginRegistry & StoragePluginRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0351.md#sym-350507)

Комментарий исходника

```
Returns the global StoragePluginRegistry instance.
```

<a id="sym-350802"></a>

## StoragePluginRegistry::StoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePluginRegistry.h, строка 99 · prototype

```
StoragePluginRegistry::StoragePluginRegistry()
```

[Разбор связанной реализации](symbols-0351.md#sym-350503)

<a id="sym-350803"></a>

## StoragePluginRegistry::~StoragePluginRegistry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/storagePluginRegistry.h, строка 100 · prototype

```
StoragePluginRegistry::~StoragePluginRegistry()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350804"></a>

## TargetUid::TargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 53 · prototype

```
PREGEN_API TargetUid::TargetUid()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350805"></a>

## TargetUid::TargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 58 · prototype

```
PREGEN_API TargetUid::TargetUid(const std::string & definitionUid)
```

Комментарий исходника

```
Constructs a TargetUid for a definition with no permutation.

\param definitionUid Unique identifier of the asset definition.
```

<a id="sym-350806"></a>

## TargetUid::TargetUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 64 · prototype

```
PREGEN_API TargetUid::TargetUid(const std::string & definitionUid,const std::string & permutationUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350509)

Комментарий исходника

```
Constructs a TargetUid with a definition and permutation identifier.

\param definitionUid Unique identifier of the asset definition.
\param permutationUid Identifier of the specific permutation.
```

<a id="sym-350807"></a>

## TargetUid::GetDefinitionUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 68 · prototype

```
PREGEN_API std::string TargetUid::GetDefinitionUid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350510)

Комментарий исходника

```
Returns the definition UID string.
```

<a id="sym-350808"></a>

## TargetUid::GetPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 73 · prototype

```
PREGEN_API std::string TargetUid::GetPermutationUid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350511)

Комментарий исходника

```
Returns the permutation UID string.

Returns an empty string if no permutation is present.
```

<a id="sym-350809"></a>

## TargetUid::HasPermutationUid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 76 · prototype

```
PREGEN_API bool TargetUid::HasPermutationUid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350512)

Комментарий исходника

```
Returns true if this TargetUid contains a permutation identifier.
```

<a id="sym-350810"></a>

## TargetUid::GetString

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 79 · prototype

```
PREGEN_API std::string TargetUid::GetString() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350513)

Комментарий исходника

```
Returns the UID as a string.
```

<a id="sym-350811"></a>

## TargetUid::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 82 · prototype

```
PREGEN_API bool TargetUid::IsValid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350514)

Комментарий исходника

```
Returns true if this TargetUid represents a valid identifier.
```

<a id="sym-350812"></a>

## TargetUid::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 85 · prototype

```
PREGEN_API TargetUid::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350515)

Комментарий исходника

```
Returns true if this TargetUid is valid.
```

<a id="sym-350813"></a>

## TargetUid::operator ==

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 87 · prototype

```
PREGEN_API bool TargetUid::operator ==(const TargetUid & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350516)

<a id="sym-350814"></a>

## TargetUid::operator !=

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 89 · prototype

```
PREGEN_API bool TargetUid::operator !=(const TargetUid & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350517)

<a id="sym-350815"></a>

## TargetUid::operator <

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 91 · prototype

```
PREGEN_API bool TargetUid::operator <(const TargetUid & rhs) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350518)

<a id="sym-350816"></a>

## TargetUid::ConvertToUsdPrimName

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 97 · prototype

```
PREGEN_API pxr::TfToken TargetUid::ConvertToUsdPrimName(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350520)

Комментарий исходника

```
Converts this TargetUid into a valid USD prim name.

Encodes the identifier into a form suitable for use as
a prim name within a USD stage.
```

<a id="sym-350817"></a>

## operator <<

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 108 · prototype

```
PREGEN_API std::ostream & operator <<(std::ostream & os,const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350519)

Комментарий исходника

```
Stream output operator for debugging and logging.
```

<a id="sym-350818"></a>

## TargetDefinitionEntry::TargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 124 · prototype

```
PREGEN_API TargetDefinitionEntry::TargetDefinitionEntry()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350819"></a>

## TargetDefinitionEntry::TargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 130 · prototype

```
PREGEN_API TargetDefinitionEntry::TargetDefinitionEntry(const std::string & defnUid,const pxr::SdfPath & scenePath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350521)

Комментарий исходника

```
Constructs a TargetDefinitionEntry.

\param defnUid Unique identifier of the asset definition.
\param scenePath Path of the prim in the scene where the target occurs.
```

<a id="sym-350820"></a>

## TargetDefinitionEntry::TargetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 137 · prototype

```
PREGEN_API TargetDefinitionEntry::TargetDefinitionEntry(const std::string & defnUid,const pxr::SdfPath & scenePath,PermutationOpVector permutationOps)
```

[Разбор связанной реализации](symbols-0351.md#sym-350522)

Комментарий исходника

```
Constructs a TargetDefinitionEntry with an associated list of permutation ops.

Used during target data construction to attach the permutation ops
that produced this scope of the target.
```

<a id="sym-350821"></a>

## TargetDefinitionEntry::GetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 144 · prototype

```
PREGEN_API const ExtAssetDefinition * TargetDefinitionEntry::GetDefinition() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350523)

Комментарий исходника

```
Returns the resolved asset definition associated with this target.

May return nullptr if the definition cannot be resolved.
```

<a id="sym-350822"></a>

## TargetDefinitionEntry::GetScenePath

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 147 · prototype

```
PREGEN_API const pxr::SdfPath & TargetDefinitionEntry::GetScenePath() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350524)

Комментарий исходника

```
Returns the scene path associated with this target instance.
```

<a id="sym-350823"></a>

## TargetDefinitionEntry::GetPermutationOps

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 152 · prototype

```
PREGEN_API const PermutationOpVector & TargetDefinitionEntry::GetPermutationOps() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350525)

Комментарий исходника

```
Returns the permutation ops applied at this scope of the target.

May be empty when no permutation ops are associated with this scope.
```

<a id="sym-350824"></a>

## TargetData::TargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 179 · prototype

```
PREGEN_API TargetData::TargetData()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350825"></a>

## TargetData::TargetData

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 182 · prototype

```
PREGEN_API TargetData::TargetData(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350526)

Комментарий исходника

```
Constructs TargetData for the given TargetUid.
```

<a id="sym-350826"></a>

## TargetData::IsValid

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 185 · prototype

```
PREGEN_API bool TargetData::IsValid() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350535)

Комментарий исходника

```
Returns true if this TargetData instance contains valid data.
```

<a id="sym-350827"></a>

## TargetData::operator bool

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 188 · prototype

```
PREGEN_API TargetData::operator bool() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350536)

Комментарий исходника

```
Convenience boolean conversion for validity checks.
```

<a id="sym-350828"></a>

## TargetData::GetUniqueId

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 191 · prototype

```
PREGEN_API TargetUid TargetData::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350527)

Комментарий исходника

```
Returns the unique identifier of this target.
```

<a id="sym-350829"></a>

## TargetData::NumDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 194 · prototype

```
PREGEN_API std::size_t TargetData::NumDefinitionEntries() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350528)

Комментарий исходника

```
Returns the number of TargetDefinitionEntry entries associated with this target.
```

<a id="sym-350830"></a>

## TargetData::GetDefinitionEntry

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 197 · prototype

```
PREGEN_API const TargetDefinitionEntry & TargetData::GetDefinitionEntry(std::size_t index) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350529)

Комментарий исходника

```
Returns the TargetDefinitionEntry at the given index.
```

<a id="sym-350831"></a>

## TargetData::GetDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 200 · prototype

```
PREGEN_API const std::vector<TargetDefinitionEntry> & TargetData::GetDefinitionEntries() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350530)

Комментарий исходника

```
Returns the list of TargetDefinitionEntry entries associated with this target.
```

<a id="sym-350832"></a>

## TargetData::GetDefinitionEntries

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 203 · prototype

```
const std::vector<TargetDefinitionEntry> & TargetData::GetDefinitionEntries() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350530)

Комментарий исходника

```
Disallow access on rvalues to prevent dangling references.
```

<a id="sym-350833"></a>

## TargetData::GetPermutationOverlay

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 208 · prototype

```
PREGEN_API pxr::SdfLayerRefPtr TargetData::GetPermutationOverlay() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350531)

Комментарий исходника

```
Returns a USD layer containing the permutation overlay.

May return null if no overlay layer is required.
```

<a id="sym-350834"></a>

## TargetData::GetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 211 · prototype

```
PREGEN_API const std::vector<TargetUid> & TargetData::GetDependencies() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350532)

Комментарий исходника

```
Returns the list of target dependencies for this target.
```

<a id="sym-350835"></a>

## TargetData::GetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 217 · prototype

```
PREGEN_API const pxr::SdfPathSet & TargetData::GetEncapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350533)

Комментарий исходника

```
Returns the lists of encapsulated/unencapsulated definition scene paths.

This can be useful for identifying override sources and avoiding
processing of fully encapsulated regions of namespace.
```

<a id="sym-350836"></a>

## TargetData::GetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 218 · prototype

```
PREGEN_API const pxr::SdfPathSet & TargetData::GetUnencapsulatedDefinitionPaths() const
```

[Разбор связанной реализации](symbols-0351.md#sym-350534)

<a id="sym-350837"></a>

## internal::TargetDataBuilder::TargetDataBuilder

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 249 · prototype

```
PREGEN_API internal::TargetDataBuilder::TargetDataBuilder(const TargetUid & targetUid)
```

[Разбор связанной реализации](symbols-0351.md#sym-350537)

<a id="sym-350838"></a>

## internal::TargetDataBuilder::AddInfo

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 251 · prototype

```
PREGEN_API void internal::TargetDataBuilder::AddInfo(TargetDefinitionEntry info)
```

[Разбор связанной реализации](symbols-0351.md#sym-350538)

<a id="sym-350839"></a>

## internal::TargetDataBuilder::SetDependencies

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 253 · prototype

```
PREGEN_API void internal::TargetDataBuilder::SetDependencies(std::vector<TargetUid> dependencies)
```

[Разбор связанной реализации](symbols-0351.md#sym-350539)

<a id="sym-350840"></a>

## internal::TargetDataBuilder::SetEncapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 255 · prototype

```
PREGEN_API void internal::TargetDataBuilder::SetEncapsulatedDefinitionPaths(pxr::SdfPathSet paths)
```

[Разбор связанной реализации](symbols-0351.md#sym-350540)

<a id="sym-350841"></a>

## internal::TargetDataBuilder::SetUnencapsulatedDefinitionPaths

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 257 · prototype

```
PREGEN_API void internal::TargetDataBuilder::SetUnencapsulatedDefinitionPaths(pxr::SdfPathSet paths)
```

[Разбор связанной реализации](symbols-0351.md#sym-350541)

<a id="sym-350842"></a>

## internal::TargetDataBuilder::Build

Plugins/Experimental/USDPregen/Source/USDPregenCore/Public/UsdPregen/target.h, строка 259 · prototype

```
PREGEN_API TargetDataRefPtr internal::TargetDataBuilder::Build()
```

[Разбор связанной реализации](symbols-0351.md#sym-350542)

<a id="sym-350843"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUSDPregen,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-350844"></a>

## UE::USDPregenHttpWorker::Private::ParseDiscoveryMode

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 33 · function

```
void UE::USDPregenHttpWorker::Private::ParseDiscoveryMode(const FString & InValue,EPregenDiscoveryMode & OutValue)
```

AST · строки 33–43

```
35 Если (InValue == TEXT("all_permutations"))
37   Записывает в OutValue значение EPregenDiscoveryMode::AllPermutations
39 Иначе
39   Если (InValue == TEXT("composed_permutation_only"))
41     Записывает в OutValue значение EPregenDiscoveryMode::ComposedPermutationOnly
```

<a id="sym-350845"></a>

## UE::USDPregenHttpWorker::Private::ParseIdentifierFallbackMode

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 45 · function

```
void UE::USDPregenHttpWorker::Private::ParseIdentifierFallbackMode(const FString & InValue,EPregenIdentifierFallbackMode & OutValue)
```

AST · строки 45–55

```
47 Если (InValue == TEXT("none"))
49   Записывает в OutValue значение EPregenIdentifierFallbackMode::None
51 Иначе
51   Если (InValue == TEXT("first_direct_reference_or_payload"))
53     Записывает в OutValue значение EPregenIdentifierFallbackMode::FirstDirectReferenceOrPayload
```

<a id="sym-350846"></a>

## UE::USDPregenHttpWorker::Private::ParseVersionFallbackMode

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 57 · function

```
void UE::USDPregenHttpWorker::Private::ParseVersionFallbackMode(const FString & InValue,EPregenVersionFallbackMode & OutValue)
```

AST · строки 57–71

```
59 Если (InValue == TEXT("none"))
61   Записывает в OutValue значение EPregenVersionFallbackMode::None
63 Иначе
63   Если (InValue == TEXT("layer_stack_files_and_timestamps"))
65     Записывает в OutValue значение EPregenVersionFallbackMode::LayerStackFilesAndTimestamps
67   Иначе
67     Если (InValue == TEXT("resolved_layer_stack_files_and_timestamps"))
69       Записывает в OutValue значение EPregenVersionFallbackMode::ResolvedLayerStackFilesAndTimestamps
```

<a id="sym-350847"></a>

## UE::USDPregenHttpWorker::Private::ParseStringArray

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 73 · function

```
void UE::USDPregenHttpWorker::Private::ParseStringArray(const TArray<TSharedPtr<FJsonValue>> * InValues,TArray<FString> & OutValues)
```

AST · строки 73–88

```
75 Если (!InValues)
77   Завершает вызов без значения
79 Вызывает OutValues.Reset(InValues->Num())
80 Перебор — for (const TSharedPtr<FJsonValue>& Entry : *InValues)
82   Объявляет — FString EntryStr;
83   Если (Entry.IsValid() && Entry->TryGetString(EntryStr))
85     Вызывает OutValues.Add(MoveTemp(EntryStr))
```

<a id="sym-350848"></a>

## UE::USDPregenHttpWorker::Private::ParseDiscoveryOptions

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 90 · function

```
void UE::USDPregenHttpWorker::Private::ParseDiscoveryOptions(const TSharedPtr<FJsonObject> & InObj,FPregenDiscoveryOptions & OutOptions)
```

AST · строки 90–126

```
92 Если (!InObj.IsValid())
94   Завершает вызов без значения
97 Вызывает InObj->TryGetStringField(TEXT("discovery_plugin_name"), OutOptions.DiscoveryPluginName)
98 Вызывает InObj->TryGetStringField(TEXT("definition_prefix"), OutOptions.DefinitionPrefix)
99 Вызывает InObj->TryGetStringField(TEXT("initial_path"), OutOptions.InitialPath)
101 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Purposes = nullptr;
102 Если (InObj->TryGetArrayField(TEXT("purposes"), Purposes))
104   Вызывает ParseStringArray(Purposes, OutOptions.Purposes)
107 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ExcludeVariantSets = nullptr;
108 Если (InObj->TryGetArrayField(TEXT("exclude_variant_sets"), ExcludeVariantSets))
110   Вызывает ParseStringArray(ExcludeVariantSets, OutOptions.ExcludeVariantSets)
113 Объявляет — FString EnumStr;
114 Если (InObj->TryGetStringField(TEXT("discovery_mode"), EnumStr))
116   Вызывает ParseDiscoveryMode(EnumStr, OutOptions.DiscoveryMode)
118 Если (InObj->TryGetStringField(TEXT("asset_identifier_fallback"), EnumStr))
120   Вызывает ParseIdentifierFallbackMode(EnumStr, OutOptions.AssetIdentifierFallback)
122 Если (InObj->TryGetStringField(TEXT("asset_version_fallback"), EnumStr))
124   Вызывает ParseVersionFallbackMode(EnumStr, OutOptions.AssetVersionFallback)
```

<a id="sym-350849"></a>

## UE::USDPregenHttpWorker::Private::ParseStorageOptions

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 128 · function

```
void UE::USDPregenHttpWorker::Private::ParseStorageOptions(const TSharedPtr<FJsonObject> & InObj,FPregenStorageOptions & OutOptions)
```

AST · строки 128–138

```
130 Если (!InObj.IsValid())
132   Завершает вызов без значения
135 Вызывает InObj->TryGetStringField(TEXT("storage_plugin_name"), OutOptions.StoragePluginName)
136 Вызывает InObj->TryGetStringField(TEXT("manifest_dir"), OutOptions.ManifestDir)
137 Вызывает InObj->TryGetStringField(TEXT("package_sub_path_template"), OutOptions.PackageSubPathTemplate)
```

<a id="sym-350850"></a>

## FUSDPregenWorkerLog::Serialize

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 144 · function

```
void FUSDPregenWorkerLog::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 144–151

```
146 Вызывает Lines.Add(FString(V))
147 Если (Lines.Num() > 1000)
149   Вызывает Lines.RemoveAt(0, Lines.Num() - 1000)
```

<a id="sym-350851"></a>

## FUSDPregenWorkerLog::Consume

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 153 · function

```
TArray<FString> FUSDPregenWorkerLog::Consume()
```

AST · строки 153–158

```
155 Объявляет — TArray<FString> Copy = MoveTemp(Lines);
156 Вызывает Lines.Reset()
157 Возвращает Copy
```

<a id="sym-350852"></a>

## FUSDPregenWorkerState::MakeLogValue

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 220 · function

```
TArray<TSharedPtr<FJsonValue>> FUSDPregenWorkerState::MakeLogValue()
```

AST · строки 220–235

```
222 Объявляет — TArray<FString> LogLines;
223 Если (LogCapture)
225   Записывает в LogLines значение LogCapture->Consume()
228 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonLogs;
229 Перебор — for (const FString& LogLine : LogLines)
231   Вызывает JsonLogs.Add(MakeShared<FJsonValueString>(LogLine))
234 Возвращает JsonLogs
```

<a id="sym-350853"></a>

## UE::USDPregenHttpWorker::Private::IsShuttingDown

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 249 · function

```
bool UE::USDPregenHttpWorker::Private::IsShuttingDown(const FStatePtr & State)
```

AST · строки 249–252

```
251 Возвращает !State.IsValid() || State->bShuttingDown
```

<a id="sym-350854"></a>

## UE::USDPregenHttpWorker::Private::CreateTrackedRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 254 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> UE::USDPregenHttpWorker::Private::CreateTrackedRequest(const FStatePtr & State)
```

AST · строки 254–262

```
256 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Req = FHttpModule::Get().CreateRequest();
257 Если (State.IsValid())
259   Вызывает State->InFlightRequests.Add(Req)
261 Возвращает Req
```

<a id="sym-350855"></a>

## UE::USDPregenHttpWorker::Private::UntrackRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 264 · function

```
void UE::USDPregenHttpWorker::Private::UntrackRequest(const FStatePtr & State,const FHttpRequestPtr & Req)
```

AST · строки 264–276

```
266 Если (!State.IsValid() || !Req.IsValid())
268   Завершает вызов без значения
271 Вызывает State->InFlightRequests.RemoveAll( [&Req](const TSharedRef<IHttpRequest, ESPMode::ThreadSafe>& Candidate) { return Candidate == Req.ToSharedRef(); })
```

<a id="sym-350856"></a>

## UE::USDPregenHttpWorker::Private::UntrackRequest::__anonaa6adf870102

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 273 · function

```
UE::USDPregenHttpWorker::Private::UntrackRequest::__anonaa6adf870102(const TSharedRef<IHttpRequest, ESPMode::ThreadSafe>& Candidate)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [&Req]
274 Возвращает Candidate == Req.ToSharedRef()
```

<a id="sym-350857"></a>

## UE::USDPregenHttpWorker::Private::ConfigurePostRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 278 · function

```
TSharedPtr<FJsonObject> UE::USDPregenHttpWorker::Private::ConfigurePostRequest(const FStatePtr & State,TSharedRef<IHttpRequest,ESPMode::ThreadSafe> Req,const FString & Endpoint)
```

AST · строки 278–294

```
283 Вызывает Req->SetURL(State->ControllerUrl + TEXT("/") + Endpoint)
284 Вызывает Req->SetVerb(TEXT("POST"))
285 Вызывает Req->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
287 Объявляет — const TSharedPtr<FJsonObject> Obj = MakeShared<FJsonObject>();
288 Вызывает Obj->SetStringField(TEXT("worker_id"), State->WorkerId)
289 Вызывает Obj->SetStringField(TEXT("job_id"), State->ControllerJobId)
290 Вызывает Obj->SetStringField(TEXT("task_id"), State->CurrentTaskId)
291 Вызывает Obj->SetStringField(TEXT("lease_id"), State->CurrentLeaseId)
293 Возвращает Obj
```

<a id="sym-350858"></a>

## UE::USDPregenHttpWorker::Private::SetRequestContent

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 296 · function

```
void UE::USDPregenHttpWorker::Private::SetRequestContent(TSharedRef<IHttpRequest,ESPMode::ThreadSafe> Req,TSharedPtr<FJsonObject> JsonObj)
```

AST · строки 296–309

```
300 Если (!ensure(JsonObj.IsValid()))
302   Завершает вызов без значения
305 Объявляет — FString Body;
306 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Body);
307 Вызывает FJsonSerializer::Serialize(JsonObj.ToSharedRef(), Writer)
308 Вызывает Req->SetContentAsString(Body)
```

<a id="sym-350859"></a>

## UE::USDPregenHttpWorker::Private::StartLongPoll

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 312 · prototype

```
void UE::USDPregenHttpWorker::Private::StartLongPoll(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350875)

<a id="sym-350860"></a>

## UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 313 · prototype

```
void UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest(const FStatePtr & State,float DelaySeconds=0.0f)
```

[Разбор связанной реализации](symbols-0351.md#sym-350876)

<a id="sym-350861"></a>

## UE::USDPregenHttpWorker::Private::IssueNextTaskRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 314 · prototype

```
void UE::USDPregenHttpWorker::Private::IssueNextTaskRequest(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350878)

<a id="sym-350862"></a>

## UE::USDPregenHttpWorker::Private::ScheduleRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 315 · prototype

```
void UE::USDPregenHttpWorker::Private::ScheduleRetry(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350882)

<a id="sym-350863"></a>

## UE::USDPregenHttpWorker::Private::TickRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 316 · prototype

```
bool UE::USDPregenHttpWorker::Private::TickRetry(const FStatePtr & State,float DeltaTime)
```

[Разбор связанной реализации](symbols-0351.md#sym-350881)

<a id="sym-350864"></a>

## UE::USDPregenHttpWorker::Private::ResetConnectionRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 317 · prototype

```
void UE::USDPregenHttpWorker::Private::ResetConnectionRetry(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350884)

<a id="sym-350865"></a>

## UE::USDPregenHttpWorker::Private::BeginTask_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 318 · prototype

```
void UE::USDPregenHttpWorker::Private::BeginTask_OnGameThread(const FStatePtr & State,const TSharedPtr<FJsonObject> & TaskObj)
```

[Разбор связанной реализации](symbols-0351.md#sym-350885)

<a id="sym-350866"></a>

## UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 319 · prototype

```
void UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread(const FStatePtr & State,const FString & Filename)
```

[Разбор связанной реализации](symbols-0351.md#sym-350886)

<a id="sym-350867"></a>

## UE::USDPregenHttpWorker::Private::OnImportDone_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 320 · prototype

```
void UE::USDPregenHttpWorker::Private::OnImportDone_OnGameThread(const FStatePtr & State,int32 ImportedCount,bool bSuccess,const FString & ErrorMsg)
```

[Разбор связанной реализации](symbols-0351.md#sym-350889)

<a id="sym-350868"></a>

## UE::USDPregenHttpWorker::Private::StartHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 321 · prototype

```
void UE::USDPregenHttpWorker::Private::StartHeartbeat(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350890)

<a id="sym-350869"></a>

## UE::USDPregenHttpWorker::Private::StopHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 322 · prototype

```
void UE::USDPregenHttpWorker::Private::StopHeartbeat(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350892)

<a id="sym-350870"></a>

## UE::USDPregenHttpWorker::Private::SendHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 323 · prototype

```
bool UE::USDPregenHttpWorker::Private::SendHeartbeat(const FStatePtr & State,float DeltaTime)
```

[Разбор связанной реализации](symbols-0351.md#sym-350893)

<a id="sym-350871"></a>

## UE::USDPregenHttpWorker::Private::NotifyTaskDone

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 324 · prototype

```
void UE::USDPregenHttpWorker::Private::NotifyTaskDone(const FStatePtr & State,bool bSuccess,int32 ImportedCount,const FString & Message)
```

[Разбор связанной реализации](symbols-0351.md#sym-350895)

<a id="sym-350872"></a>

## UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 325 · prototype

```
void UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350897)

<a id="sym-350873"></a>

## UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 326 · prototype

```
void UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350899)

<a id="sym-350874"></a>

## UE::USDPregenHttpWorker::Private::ResetCurrentTask

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 327 · prototype

```
void UE::USDPregenHttpWorker::Private::ResetCurrentTask(const FStatePtr & State)
```

[Разбор связанной реализации](symbols-0351.md#sym-350901)

<a id="sym-350875"></a>

## UE::USDPregenHttpWorker::Private::StartLongPoll

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 329 · function

```
void UE::USDPregenHttpWorker::Private::StartLongPoll(const FStatePtr & State)
```

AST · строки 329–348

```
331 Если (IsShuttingDown(State) || State->bMustShutdown)
333   Завершает вызов без значения
336 Если (State->EngineInitCompleteHandle.IsValid())
338   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(State->EngineInitCompleteHandle)
339   Вызывает State->EngineInitCompleteHandle.Reset()
341 Если (State->FirstEndFrameHandle.IsValid())
343   Вызывает FCoreDelegates::OnEndFrame.Remove(State->FirstEndFrameHandle)
344   Вызывает State->FirstEndFrameHandle.Reset()
347 Вызывает IssueNextTaskRequest(State)
```

<a id="sym-350876"></a>

## UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 350 · function

```
void UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest(const FStatePtr & State,float DelaySeconds)
```

AST · строки 350–370

```
352 Если (IsShuttingDown(State))
354   Завершает вызов без значения
357 Объявляет — FWeakStatePtr WeakState = State;
358 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([WeakState](float DeltaTime) { FStatePtr PinnedState = WeakState.Pin(); if (!IsShuttingDown(PinnedState)) { IssueNextTaskRequest(PinnedState); } return false; }), DelaySeconds)
```

<a id="sym-350877"></a>

## UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest::__anonaa6adf870202

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 360 · function

```
UE::USDPregenHttpWorker::Private::ScheduleNextTaskRequest::__anonaa6adf870202(float DeltaTime)
```

Лямбда AST · строки 360–368

```
359 Захват лямбды — [WeakState]
361 Объявляет — FStatePtr PinnedState = WeakState.Pin();
362 Если (!IsShuttingDown(PinnedState))
364   Вызывает IssueNextTaskRequest(PinnedState)
367 Возвращает false
```

<a id="sym-350878"></a>

## UE::USDPregenHttpWorker::Private::IssueNextTaskRequest

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 372 · function

```
void UE::USDPregenHttpWorker::Private::IssueNextTaskRequest(const FStatePtr & State)
```

AST · строки 372–466

```
374 Если (IsShuttingDown(State) || State->bPollInFlight || State->bBusyRunningTask || State->bMustShutdown)
376   Завершает вызов без значения
379 Записывает в State->bPollInFlight значение true
381 Объявляет — const FString Url = FString::Printf( TEXT("%s/next_task?worker_id=%s&job_id=%s"), *State->ControllerUrl, *FGenericPlatformHttp::UrlEncode(State->WorkerId), *FGenericPlatformHttp::UrlEncode(State->ControllerJobId));
387 Объявляет — const FStatePtr RequestState = State;
388 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Req = CreateTrackedRequest(RequestState);
389 Вызывает Req->SetURL(Url)
390 Вызывает Req->SetVerb(TEXT("GET"))
393 Объявляет — const float PollPadding = 5.0f;
394 Вызывает Req->SetTimeout(State->LongpollIntervalSeconds + PollPadding)
396 Объявляет — FWeakStatePtr WeakState = RequestState;
397 Вызывает Req->OnProcessRequestComplete().BindLambda( [WeakState](FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk) { FStatePtr PinnedState = WeakState.Pin(); if (IsShuttingDown(PinnedState)) { return; } UntrackRequest(PinnedState, CompletedReq); PinnedState->bPollInFlight = false; if (!bOk || !Resp.IsValid()) { ScheduleRetry(PinnedState); return; } ResetConnectionRetry(PinnedState); const FString Body = Resp->GetContentAsString(); TSharedPtr<FJsonObject> Root; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Body); if (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid()) { // TODO: Add a new "task_assignment_failed" endpoint to the controller // so that it can immediately reclaim the lease for the task it sent // to this worker, if any. Right now the task won't get reissued until // the lease expires. ScheduleNextTaskRequest(PinnedState, UE::USDPregenHttpWorker::Private::NextTaskDelaySeconds); return; } bool bControllerRequestedShutdown = false; Root->TryGetBoolField(TEXT("must_shutdown"), bControllerRequestedShutdown); if (bControllerRequestedShutdown) { RequestWorkerShutdownAndExit(PinnedState); return; } const TSharedPtr<FJsonObject>* TaskObjPtr = nullptr; if (!Root->TryGetObjectField(TEXT("task"), TaskObjPtr) || !TaskObjPtr || !TaskObjPtr->IsValid()) { // "task": null currently indicates there is no work, and so // we can just schedule another task request. ScheduleNextTaskRequest(PinnedState, UE::USDPregenHttpWorker::Private::NextTaskDelaySeconds); return; } PinnedState->bBusyRunningTask = true; FWeakStatePtr TaskWeakState = PinnedState; TSharedPtr<FJsonObject> TaskObj = *TaskObjPtr; AsyncTask(ENamedThreads::GameThread, [TaskWeakState, TaskObj]() { FStatePtr TaskState = TaskWeakState.Pin(); if (IsShuttingDown(TaskState)) { return; } BeginTask_OnGameThread(TaskState, TaskObj); }); })
465 Вызывает Req->ProcessRequest()
```

<a id="sym-350879"></a>

## UE::USDPregenHttpWorker::Private::IssueNextTaskRequest::__anonaa6adf870302

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 399 · function

```
UE::USDPregenHttpWorker::Private::IssueNextTaskRequest::__anonaa6adf870302(FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk)
```

Лямбда AST · строки 399–463

```
398 Захват лямбды — [WeakState]
400 Объявляет — FStatePtr PinnedState = WeakState.Pin();
401 Если (IsShuttingDown(PinnedState))
403   Завершает вызов без значения
406 Вызывает UntrackRequest(PinnedState, CompletedReq)
408 Записывает в PinnedState->bPollInFlight значение false
410 Если (!bOk || !Resp.IsValid())
412   Вызывает ScheduleRetry(PinnedState)
413   Завершает вызов без значения
416 Вызывает ResetConnectionRetry(PinnedState)
418 Объявляет — const FString Body = Resp->GetContentAsString();
420 Объявляет — TSharedPtr<FJsonObject> Root;
421 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Body);
422 Если (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid())
428   Вызывает ScheduleNextTaskRequest(PinnedState, UE::USDPregenHttpWorker::Private::NextTaskDelaySeconds)
429   Завершает вызов без значения
432 Объявляет — bool bControllerRequestedShutdown = false;
433 Вызывает Root->TryGetBoolField(TEXT("must_shutdown"), bControllerRequestedShutdown)
434 Если (bControllerRequestedShutdown)
436   Вызывает RequestWorkerShutdownAndExit(PinnedState)
437   Завершает вызов без значения
440 Объявляет — const TSharedPtr<FJsonObject>* TaskObjPtr = nullptr;
441 Если (!Root->TryGetObjectField(TEXT("task"), TaskObjPtr) || !TaskObjPtr || !TaskObjPtr->IsValid())
445   Вызывает ScheduleNextTaskRequest(PinnedState, UE::USDPregenHttpWorker::Private::NextTaskDelaySeconds)
446   Завершает вызов без значения
449 Записывает в PinnedState->bBusyRunningTask значение true
451 Объявляет — FWeakStatePtr TaskWeakState = PinnedState;
452 Объявляет — TSharedPtr<FJsonObject> TaskObj = *TaskObjPtr;
453 Вызывает AsyncTask(ENamedThreads::GameThread, [TaskWeakState, TaskObj]() { FStatePtr TaskState = TaskWeakState.Pin(); if (IsShuttingDown(TaskState)) { return; } BeginTask_OnGameThread(TaskState, TaskObj); })
```

<a id="sym-350880"></a>

## UE::USDPregenHttpWorker::Private::IssueNextTaskRequest::__anonaa6adf870302::__anonaa6adf870402

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 454 · function

```
UE::USDPregenHttpWorker::Private::IssueNextTaskRequest::__anonaa6adf870302::__anonaa6adf870402()
```

Лямбда AST · строки 454–462

```
453 Захват лямбды — [TaskWeakState, TaskObj]
455 Объявляет — FStatePtr TaskState = TaskWeakState.Pin();
456 Если (IsShuttingDown(TaskState))
458   Завершает вызов без значения
461 Вызывает BeginTask_OnGameThread(TaskState, TaskObj)
```

<a id="sym-350881"></a>

## UE::USDPregenHttpWorker::Private::TickRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 468 · function

```
bool UE::USDPregenHttpWorker::Private::TickRetry(const FStatePtr & State,float DeltaTime)
```

AST · строки 468–478

```
470 Если (IsShuttingDown(State))
472   Возвращает false
475 Вызывает State->RetryHandle.Reset()
476 Вызывает IssueNextTaskRequest(State)
477 Возвращает false
```

<a id="sym-350882"></a>

## UE::USDPregenHttpWorker::Private::ScheduleRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 480 · function

```
void UE::USDPregenHttpWorker::Private::ScheduleRetry(const FStatePtr & State)
```

AST · строки 480–521

```
482 Если (IsShuttingDown(State))
484   Завершает вызов без значения
487 Операция — State->ConsecutiveConnectionFailures++
488 Записывает в State->RetrySeconds значение FMath::Min(State->RetrySeconds * 2.0f, 60.0f)
490 Вызывает UE_LOGF( LogUSDPregen, Warning, "Task request failed - retrying in %.1f seconds.", State->RetrySeconds )
500 Если (State->RetryHandle.IsValid())
502   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(State->RetryHandle)
503   Вызывает State->RetryHandle.Reset()
508 Объявляет — FWeakStatePtr WeakState = State;
509 Записывает в State->RetryHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([WeakState](float DeltaTime) { FStatePtr PinnedState = WeakState.Pin(); if (IsShuttingDown(PinnedState)) { return false; } return TickRetry(PinnedState, DeltaTime); }), State->RetrySeconds)
```

<a id="sym-350883"></a>

## UE::USDPregenHttpWorker::Private::ScheduleRetry::__anonaa6adf870502

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 511 · function

```
UE::USDPregenHttpWorker::Private::ScheduleRetry::__anonaa6adf870502(float DeltaTime)
```

Лямбда AST · строки 511–519

```
510 Захват лямбды — [WeakState]
512 Объявляет — FStatePtr PinnedState = WeakState.Pin();
513 Если (IsShuttingDown(PinnedState))
515   Возвращает false
518 Возвращает TickRetry(PinnedState, DeltaTime)
```

<a id="sym-350884"></a>

## UE::USDPregenHttpWorker::Private::ResetConnectionRetry

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 523 · function

```
void UE::USDPregenHttpWorker::Private::ResetConnectionRetry(const FStatePtr & State)
```

AST · строки 523–532

```
525 Если (!State.IsValid())
527   Завершает вызов без значения
530 Записывает в State->ConsecutiveConnectionFailures значение 0
531 Записывает в State->RetrySeconds значение UE::USDPregenHttpWorker::Private::ConnectionRetrySeconds
```

<a id="sym-350885"></a>

## UE::USDPregenHttpWorker::Private::BeginTask_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 534 · function

```
void UE::USDPregenHttpWorker::Private::BeginTask_OnGameThread(const FStatePtr & State,const TSharedPtr<FJsonObject> & TaskObj)
```

AST · строки 534–586

```
536 Если (IsShuttingDown(State) || !TaskObj.IsValid())
538   Завершает вызов без значения
541 Вызывает ResetCurrentTask(State)
543 Записывает в State->CurrentTaskId значение TaskObj->GetStringField(TEXT("task_id"))
544 Записывает в State->CurrentLeaseId значение TaskObj->GetStringField(TEXT("lease_id"))
545 Записывает в State->CurrentJobId значение TaskObj->GetStringField(TEXT("job_id"))
546 Записывает в State->CurrentNodeId значение TaskObj->GetStringField(TEXT("node_id"))
547 Записывает в State->CurrentTitle значение TaskObj->GetStringField(TEXT("title"))
549 Записывает в State->CurrentFile1 значение TaskObj->GetStringField(TEXT("file_1"))
550 Записывает в State->bEnabled значение TaskObj->GetBoolField(TEXT("enabled"))
552 Вызывает TaskObj->TryGetStringField(TEXT("permutation_layer_path"), State->CurrentPermutationLayerPath)
554 Объявляет — const TSharedPtr<FJsonObject>* DiscoveryOptionsObj = nullptr;
555 Если (TaskObj->TryGetObjectField(TEXT("discovery_options"), DiscoveryOptionsObj))
557   Вызывает ParseDiscoveryOptions(*DiscoveryOptionsObj, State->CurrentDiscoveryOptions)
560 Объявляет — const TSharedPtr<FJsonObject>* StorageOptionsObj = nullptr;
561 Если (TaskObj->TryGetObjectField(TEXT("storage_options"), StorageOptionsObj))
563   Вызывает ParseStorageOptions(*StorageOptionsObj, State->CurrentStorageOptions)
566 Вызывает UE_LOGF( LogUSDPregen, Log, "Starting task %ls (%ls)", *State->CurrentTaskId, *State->CurrentTitle)
573 Вызывает StartHeartbeat(State)
575 Если (!State->bEnabled)
577   Объявляет — const int32 ImportedCount = 0;
578   Объявляет — const bool bSuccess = true;
579   Объявляет — const FString DisabledMessage = TEXT("disabled");
581   Вызывает OnImportDone_OnGameThread(State, ImportedCount, bSuccess, DisabledMessage)
582   Завершает вызов без значения
585 Вызывает StartSingleImport_OnGameThread(State, State->CurrentFile1)
```

<a id="sym-350886"></a>

## UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 588 · function

```
void UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread(const FStatePtr & State,const FString & Filename)
```

AST · строки 588–644

```
590 Если (IsShuttingDown(State))
592   Завершает вызов без значения
598 Объявляет — FPregenImportOptions ImportOptions;
599 Записывает в ImportOptions.SourceFilePath значение Filename
600 Записывает в ImportOptions.TargetUid значение State->CurrentNodeId
601 Записывает в ImportOptions.Title значение State->CurrentTitle
602 Записывает в ImportOptions.PermutationLayerPath значение State->CurrentPermutationLayerPath
603 Записывает в ImportOptions.DiscoveryOptions значение State->CurrentDiscoveryOptions
604 Записывает в ImportOptions.StorageOptions значение State->CurrentStorageOptions
605 Записывает в ImportOptions.bAutomated значение true
606 Записывает в ImportOptions.bAutoSavePackages значение true
608 Объявляет — FWeakStatePtr WeakState = State;
609 Вызывает FUSDPregenInterchangeModule::ImportFile( ImportOptions, [WeakState]( const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>& PackageFilePaths) { FStatePtr PinnedState = WeakState.Pin(); if (IsShuttingDown(PinnedState)) { return; } UE_LOGF( LogUSDPregen, Log, "Import for target '%ls' finished with (%d) packages (success=%ls)", *CompletedOptions.TargetUid, PackageFilePaths.Num(), bSuccess ? TEXT("true") : TEXT("false") ); const int32 SavedCount = PackageFilePaths.Num(); AsyncTask(ENamedThreads::GameThread, [WeakState, SavedCount, bSuccess]() { FStatePtr GameThreadState = WeakState.Pin(); if (IsShuttingDown(GameThreadState)) { return; } OnImportDone_OnGameThread(GameThreadState, SavedCount, bSuccess, TEXT("")); }); })
```

<a id="sym-350887"></a>

## UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread::__anonaa6adf870602

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 615 · function

```
UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread::__anonaa6adf870602( const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>& PackageFilePaths)
```

Лямбда AST · строки 615–643

```
611 Захват лямбды — [WeakState]
616 Объявляет — FStatePtr PinnedState = WeakState.Pin();
617 Если (IsShuttingDown(PinnedState))
619   Завершает вызов без значения
622 Вызывает UE_LOGF( LogUSDPregen, Log, "Import for target '%ls' finished with (%d) packages (success=%ls)", *CompletedOptions.TargetUid, PackageFilePaths.Num(), bSuccess ? TEXT("true") : TEXT("false") )
631 Объявляет — const int32 SavedCount = PackageFilePaths.Num();
633 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakState, SavedCount, bSuccess]() { FStatePtr GameThreadState = WeakState.Pin(); if (IsShuttingDown(GameThreadState)) { return; } OnImportDone_OnGameThread(GameThreadState, SavedCount, bSuccess, TEXT("")); })
```

<a id="sym-350888"></a>

## UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread::__anonaa6adf870602::__anonaa6adf870702

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 634 · function

```
UE::USDPregenHttpWorker::Private::StartSingleImport_OnGameThread::__anonaa6adf870602::__anonaa6adf870702()
```

Лямбда AST · строки 634–642

```
633 Захват лямбды — [WeakState, SavedCount, bSuccess]
635 Объявляет — FStatePtr GameThreadState = WeakState.Pin();
636 Если (IsShuttingDown(GameThreadState))
638   Завершает вызов без значения
641 Вызывает OnImportDone_OnGameThread(GameThreadState, SavedCount, bSuccess, TEXT(""))
```

<a id="sym-350889"></a>

## UE::USDPregenHttpWorker::Private::OnImportDone_OnGameThread

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 646 · function

```
void UE::USDPregenHttpWorker::Private::OnImportDone_OnGameThread(const FStatePtr & State,int32 ImportedCount,bool bSuccess,const FString & ErrorMsg)
```

AST · строки 646–658

```
648 Если (IsShuttingDown(State))
650   Завершает вызов без значения
653 Вызывает StopHeartbeat(State)
654 Вызывает NotifyTaskDone(State, bSuccess, ImportedCount, ErrorMsg)
655 Вызывает ResetCurrentTask(State)
656 Записывает в State->bBusyRunningTask значение false
657 Вызывает IssueNextTaskRequest(State)
```

<a id="sym-350890"></a>

## UE::USDPregenHttpWorker::Private::StartHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 660 · function

```
void UE::USDPregenHttpWorker::Private::StartHeartbeat(const FStatePtr & State)
```

AST · строки 660–683

```
662 Если (IsShuttingDown(State))
664   Завершает вызов без значения
667 Если (!State->HeartbeatHandle.IsValid())
669   Объявляет — FWeakStatePtr WeakState = State;
670   Записывает в State->HeartbeatHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([WeakState](float DeltaTime) { FStatePtr PinnedState = WeakState.Pin(); if (IsShuttingDown(PinnedState)) { return false; } return SendHeartbeat(PinnedState, DeltaTime); }), UE::USDPregenHttpWorker::Private::HeartbeatIntervalSeconds)
```

<a id="sym-350891"></a>

## UE::USDPregenHttpWorker::Private::StartHeartbeat::__anonaa6adf870802

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 672 · function

```
UE::USDPregenHttpWorker::Private::StartHeartbeat::__anonaa6adf870802(float DeltaTime)
```

Лямбда AST · строки 672–680

```
671 Захват лямбды — [WeakState]
673 Объявляет — FStatePtr PinnedState = WeakState.Pin();
674 Если (IsShuttingDown(PinnedState))
676   Возвращает false
679 Возвращает SendHeartbeat(PinnedState, DeltaTime)
```

<a id="sym-350892"></a>

## UE::USDPregenHttpWorker::Private::StopHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 685 · function

```
void UE::USDPregenHttpWorker::Private::StopHeartbeat(const FStatePtr & State)
```

AST · строки 685–692

```
687 Если (State.IsValid() && State->HeartbeatHandle.IsValid())
689   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(State->HeartbeatHandle)
690   Вызывает State->HeartbeatHandle.Reset()
```

<a id="sym-350893"></a>

## UE::USDPregenHttpWorker::Private::SendHeartbeat

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 694 · function

```
bool UE::USDPregenHttpWorker::Private::SendHeartbeat(const FStatePtr & State,float DeltaTime)
```

AST · строки 694–725

```
696 Если (IsShuttingDown(State) || State->CurrentTaskId.IsEmpty())
698   Возвращает false
701 Объявляет — const FStatePtr RequestState = State;
702 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Req = CreateTrackedRequest(RequestState);
704 Объявляет — const TSharedPtr<FJsonObject> Obj = ConfigurePostRequest(RequestState, Req, TEXT("task_heartbeat"));
706 Вызывает Obj->SetArrayField(TEXT("log_tail"), RequestState->MakeLogValue())
707 Вызывает SetRequestContent(Req, Obj)
709 Объявляет — FWeakStatePtr WeakState = RequestState;
710 Вызывает Req->OnProcessRequestComplete().BindLambda( [WeakState](FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk) { FStatePtr PinnedState = WeakState.Pin(); if (IsShuttingDown(PinnedState)) { return; } UntrackRequest(PinnedState, CompletedReq); })
722 Вызывает Req->ProcessRequest()
724 Возвращает true
```

<a id="sym-350894"></a>

## UE::USDPregenHttpWorker::Private::SendHeartbeat::__anonaa6adf870902

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 712 · function

```
UE::USDPregenHttpWorker::Private::SendHeartbeat::__anonaa6adf870902(FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk)
```

Лямбда AST · строки 712–720

```
711 Захват лямбды — [WeakState]
713 Объявляет — FStatePtr PinnedState = WeakState.Pin();
714 Если (IsShuttingDown(PinnedState))
716   Завершает вызов без значения
719 Вызывает UntrackRequest(PinnedState, CompletedReq)
```

<a id="sym-350895"></a>

## UE::USDPregenHttpWorker::Private::NotifyTaskDone

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 727 · function

```
void UE::USDPregenHttpWorker::Private::NotifyTaskDone(const FStatePtr & State,bool bSuccess,int32 ImportedCount,const FString & Message)
```

AST · строки 727–759

```
729 Если (!State.IsValid())
731   Завершает вызов без значения
734 Объявляет — const FStatePtr RequestState = State;
735 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Req = CreateTrackedRequest(RequestState);
736 Объявляет — const TSharedPtr<FJsonObject> Obj = ConfigurePostRequest(RequestState, Req, TEXT("task_done"));
738 Вызывает Obj->SetStringField(TEXT("state"), bSuccess ? TEXT("succeeded") : TEXT("failed"))
739 Вызывает Obj->SetNumberField(TEXT("imported_count"), ImportedCount)
740 Вызывает Obj->SetStringField(TEXT("message"), Message)
741 Вызывает Obj->SetArrayField(TEXT("log_tail"), RequestState->MakeLogValue())
743 Вызывает SetRequestContent(Req, Obj)
745 Объявляет — FWeakStatePtr WeakState = RequestState;
746 Вызывает Req->OnProcessRequestComplete().BindLambda( [WeakState](FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk) { FStatePtr PinnedState = WeakState.Pin(); if (!PinnedState.IsValid()) { return; } UntrackRequest(PinnedState, CompletedReq); })
758 Вызывает Req->ProcessRequest()
```

<a id="sym-350896"></a>

## UE::USDPregenHttpWorker::Private::NotifyTaskDone::__anonaa6adf870a02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 748 · function

```
UE::USDPregenHttpWorker::Private::NotifyTaskDone::__anonaa6adf870a02(FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk)
```

Лямбда AST · строки 748–756

```
747 Захват лямбды — [WeakState]
749 Объявляет — FStatePtr PinnedState = WeakState.Pin();
750 Если (!PinnedState.IsValid())
752   Завершает вызов без значения
755 Вызывает UntrackRequest(PinnedState, CompletedReq)
```

<a id="sym-350897"></a>

## UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 761 · function

```
void UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown(const FStatePtr & State)
```

AST · строки 761–789

```
763 Если (!State.IsValid() || State->WorkerId.IsEmpty() || State->bShutdownNotificationSent)
765   Завершает вызов без значения
768 Записывает в State->bShutdownNotificationSent значение true
770 Объявляет — const FStatePtr RequestState = State;
771 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Req = CreateTrackedRequest(RequestState);
772 Объявляет — const TSharedPtr<FJsonObject> Obj = ConfigurePostRequest(RequestState, Req, TEXT("worker_shutdown"));
773 Вызывает SetRequestContent(Req, Obj)
775 Объявляет — FWeakStatePtr WeakState = RequestState;
776 Вызывает Req->OnProcessRequestComplete().BindLambda( [WeakState](FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk) { FStatePtr PinnedState = WeakState.Pin(); if (!PinnedState.IsValid()) { return; } UntrackRequest(PinnedState, CompletedReq); })
788 Вызывает Req->ProcessRequest()
```

<a id="sym-350898"></a>

## UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown::__anonaa6adf870b02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 778 · function

```
UE::USDPregenHttpWorker::Private::NotifyWorkerShutdown::__anonaa6adf870b02(FHttpRequestPtr CompletedReq, FHttpResponsePtr Resp, bool bOk)
```

Лямбда AST · строки 778–786

```
777 Захват лямбды — [WeakState]
779 Объявляет — FStatePtr PinnedState = WeakState.Pin();
780 Если (!PinnedState.IsValid())
782   Завершает вызов без значения
785 Вызывает UntrackRequest(PinnedState, CompletedReq)
```

<a id="sym-350899"></a>

## UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 791 · function

```
void UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit(const FStatePtr & State)
```

AST · строки 791–821

```
793 Если (IsShuttingDown(State))
795   Завершает вызов без значения
798 Записывает в State->bMustShutdown значение true
800 Вызывает UE_LOGF( LogUSDPregen, Log, "Worker shutdown requested by controller: WorkerId=%ls, JobId=%ls", *State->WorkerId, *State->ControllerJobId )
808 Вызывает StopHeartbeat(State)
809 Вызывает NotifyWorkerShutdown(State)
813 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([](float DeltaTime) { const bool bForced = false; FPlatformMisc::RequestExit(bForced); return false; }), UE::USDPregenHttpWorker::Private::RequestExitDelaySeconds)
```

<a id="sym-350900"></a>

## UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit::__anonaa6adf870c02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 815 · function

```
UE::USDPregenHttpWorker::Private::RequestWorkerShutdownAndExit::__anonaa6adf870c02(float DeltaTime)
```

Лямбда AST · строки 815–819

```
814 Захват лямбды — []
816 Объявляет — const bool bForced = false;
817 Вызывает FPlatformMisc::RequestExit(bForced)
818 Возвращает false
```

<a id="sym-350901"></a>

## UE::USDPregenHttpWorker::Private::ResetCurrentTask

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 823 · function

```
void UE::USDPregenHttpWorker::Private::ResetCurrentTask(const FStatePtr & State)
```

AST · строки 823–839

```
825 Если (!State.IsValid())
827   Завершает вызов без значения
830 Вызывает State->CurrentTaskId.Reset()
831 Вызывает State->CurrentLeaseId.Reset()
832 Вызывает State->CurrentJobId.Reset()
833 Вызывает State->CurrentNodeId.Reset()
834 Вызывает State->CurrentTitle.Reset()
835 Вызывает State->CurrentFile1.Reset()
836 Вызывает State->CurrentPermutationLayerPath.Reset()
837 Записывает в State->CurrentDiscoveryOptions значение FPregenDiscoveryOptions{}
838 Записывает в State->CurrentStorageOptions значение FPregenStorageOptions{}
```

<a id="sym-350902"></a>

## FUSDPregenHttpWorkerModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 842 · function

```
void FUSDPregenHttpWorkerModule::StartupModule()
```

AST · строки 842–987

```
844 Объявляет — using namespace UE::USDPregenHttpWorker::Private;
846 Записывает в State значение MakeShared<FState, ESPMode::ThreadSafe>()
851 Объявляет — static constexpr TCHAR JobControllerArg[] = TEXT("UsdPregenJobControllerUrl=");
852 Если (FString Url; FParse::Value(FCommandLine::Get(), JobControllerArg, Url))
854   Записывает в Url значение Url.TrimStartAndEnd()
855   Если (Url.IsEmpty() || !(Url.StartsWith(TEXT("http://")) || Url.StartsWith(TEXT("https://"))))
858     Вызывает UE_LOGF( LogUSDPregen, Error, "Invalid controller URL '%ls' (must start with http:// or https://)", *Url )
865     Вызывает State.Reset()
866     Завершает вызов без значения
868   Вызывает Url.RemoveFromEnd(TEXT("/"))
869   Записывает в State->ControllerUrl значение Url
871 Иначе
873   Вызывает UE_LOGF( LogUSDPregen, Log, "A job controller address/port was not provided - this host will not participate in worker-based" "import tasks (use -%lshttp://127.0.0.1:<PORT> to connect to a local controller)", JobControllerArg )
880   Вызывает State.Reset()
881   Завершает вызов без значения
888 Объявляет — static constexpr TCHAR JobIdArg[] = TEXT("UsdPregenJobControllerJobId=");
889 Вызывает FParse::Value(FCommandLine::Get(), JobIdArg, State->ControllerJobId)
894 Объявляет — static constexpr TCHAR WorkerIdArg[] = TEXT("UsdPregenJobControllerWorkerId=");
895 Если (!FParse::Value(FCommandLine::Get(), WorkerIdArg, State->WorkerId) || State->WorkerId.IsEmpty())
897   Записывает в State->WorkerId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphens)
901 Объявляет — static constexpr TCHAR LongpollIntervalArg[] = TEXT("UsdPregenJobControllerLongpollInterval=");
902 Если (FString RawValue; FParse::Value(FCommandLine::Get(), LongpollIntervalArg, RawValue))
904   Если (RawValue.IsNumeric())
906     Записывает в State->LongpollIntervalSeconds значение FCString::Atof(*RawValue)
908   Иначе
910     Вызывает UE_LOGF( LogUSDPregen, Warning, "Invalid float passed for arg %ls=%ls. Using default.", LongpollIntervalArg, *RawValue )
920 Записывает в State->LogCapture значение MakeUnique<FUSDPregenWorkerLog>()
921 Вызывает GLog->AddOutputDevice(State->LogCapture.Get())
923 Вызывает UE_LOGF( LogUSDPregen, Log, "Http worker started: WorkerId=%ls, JobId=%ls, ControllerUrl=%ls", *State->WorkerId, State->ControllerJobId.IsEmpty() ? TEXT("<none>") : *State->ControllerJobId, *State->ControllerUrl )
941 Объявляет — auto SubscribeOnEndFrameOnce = [](const FStatePtr& InState) { if (IsShuttingDown(InState)) { return; } FWeakStatePtr WeakState = InState; InState->FirstEndFrameHandle = FCoreDelegates::OnEndFrame.AddLambda([WeakState]() { FStatePtr PinnedState = WeakState.Pin(); if (PinnedState.IsValid() && PinnedState->FirstEndFrameHandle.IsValid()) { FCoreDelegates::OnEndFrame.Remove(PinnedState->FirstEndFrameHandle); PinnedState->FirstEndFrameHandle.Reset(); } if (IsShuttingDown(PinnedState)) { return; } StartLongPoll(PinnedState); }); };
964 Если (GEngine)
966   Вызывает SubscribeOnEndFrameOnce(State)
968 Иначе
970   Объявляет — FWeakStatePtr WeakState = State;
971   Записывает в State->EngineInitCompleteHandle значение FCoreDelegates::OnFEngineLoopInitComplete.AddLambda( [WeakState, SubscribeOnEndFrameOnce]() { FStatePtr PinnedState = WeakState.Pin(); if (PinnedState.IsValid() && PinnedState->EngineInitCompleteHandle.IsValid()) { FCoreDelegates::OnFEngineLoopInitComplete.Remove(PinnedState->EngineInitCompleteHandle); PinnedState->EngineInitCompleteHandle.Reset(); } if (IsShuttingDown(PinnedState)) { return; } SubscribeOnEndFrameOnce(PinnedState); })
```

<a id="sym-350903"></a>

## FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870d02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 942 · function

```
FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870d02(const FStatePtr& InState)
```

Лямбда AST · строки 942–962

```
941 Захват лямбды — []
943 Если (IsShuttingDown(InState))
945   Завершает вызов без значения
947 Объявляет — FWeakStatePtr WeakState = InState;
948 Записывает в InState->FirstEndFrameHandle значение FCoreDelegates::OnEndFrame.AddLambda([WeakState]() { FStatePtr PinnedState = WeakState.Pin(); if (PinnedState.IsValid() && PinnedState->FirstEndFrameHandle.IsValid()) { FCoreDelegates::OnEndFrame.Remove(PinnedState->FirstEndFrameHandle); PinnedState->FirstEndFrameHandle.Reset(); } if (IsShuttingDown(PinnedState)) { return; } StartLongPoll(PinnedState); })
```

<a id="sym-350904"></a>

## FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870d02::__anonaa6adf870e02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 949 · function

```
FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870d02::__anonaa6adf870e02()
```

Лямбда AST · строки 949–961

```
948 Захват лямбды — [WeakState]
950 Объявляет — FStatePtr PinnedState = WeakState.Pin();
951 Если (PinnedState.IsValid() && PinnedState->FirstEndFrameHandle.IsValid())
953   Вызывает FCoreDelegates::OnEndFrame.Remove(PinnedState->FirstEndFrameHandle)
954   Вызывает PinnedState->FirstEndFrameHandle.Reset()
956 Если (IsShuttingDown(PinnedState))
958   Завершает вызов без значения
960 Вызывает StartLongPoll(PinnedState)
```

<a id="sym-350905"></a>

## FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870f02

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 973 · function

```
FUSDPregenHttpWorkerModule::StartupModule::__anonaa6adf870f02()
```

Лямбда AST · строки 973–985

```
972 Захват лямбды — [WeakState, SubscribeOnEndFrameOnce]
974 Объявляет — FStatePtr PinnedState = WeakState.Pin();
975 Если (PinnedState.IsValid() && PinnedState->EngineInitCompleteHandle.IsValid())
977   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(PinnedState->EngineInitCompleteHandle)
978   Вызывает PinnedState->EngineInitCompleteHandle.Reset()
980 Если (IsShuttingDown(PinnedState))
982   Завершает вызов без значения
984 Вызывает SubscribeOnEndFrameOnce(PinnedState)
```

<a id="sym-350906"></a>

## FUSDPregenHttpWorkerModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Private/USDPregenHttpWorker.cpp, строка 989 · function

```
void FUSDPregenHttpWorkerModule::ShutdownModule()
```

AST · строки 989–1034

```
991 Объявляет — using namespace UE::USDPregenHttpWorker::Private;
993 Объявляет — FStatePtr LocalState = State;
994 Если (!LocalState.IsValid())
996   Завершает вызов без значения
999 Записывает в LocalState->bShuttingDown значение true
1001 Если (LocalState->EngineInitCompleteHandle.IsValid())
1003   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(LocalState->EngineInitCompleteHandle)
1004   Вызывает LocalState->EngineInitCompleteHandle.Reset()
1006 Если (LocalState->FirstEndFrameHandle.IsValid())
1008   Вызывает FCoreDelegates::OnEndFrame.Remove(LocalState->FirstEndFrameHandle)
1009   Вызывает LocalState->FirstEndFrameHandle.Reset()
1012 Вызывает StopHeartbeat(LocalState)
1014 Если (LocalState->RetryHandle.IsValid())
1016   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(LocalState->RetryHandle)
1017   Вызывает LocalState->RetryHandle.Reset()
1020 Перебор — for (const TSharedRef<IHttpRequest, ESPMode::ThreadSafe>& Req : LocalState->InFlightRequests)
1022   Вызывает Req->OnProcessRequestComplete().Unbind()
1023   Вызывает Req->CancelRequest()
1025 Вызывает LocalState->InFlightRequests.Empty()
1027 Если (LocalState->LogCapture)
1029   Вызывает GLog->RemoveOutputDevice(LocalState->LogCapture.Get())
1030   Вызывает LocalState->LogCapture.Reset()
1033 Вызывает State.Reset()
```

<a id="sym-350907"></a>

## FUSDPregenHttpWorkerModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Public/USDPregenHttpWorker.h, строка 19 · prototype

```
void FUSDPregenHttpWorkerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350902)

<a id="sym-350908"></a>

## FUSDPregenHttpWorkerModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenHttpWorker/Public/USDPregenHttpWorker.h, строка 20 · prototype

```
void FUSDPregenHttpWorkerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350906)

<a id="sym-350909"></a>

## UUSDPregenBlueprintLibrary::ImportFile

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenBlueprintLibrary.cpp, строка 7 · function

```
void UUSDPregenBlueprintLibrary::ImportFile(const FPregenImportOptions & ImportOptions,const FUSDPregenOnImportDoneDynamic & OnImportDone)
```

AST · строки 7–23

```
14 Вызывает FUSDPregenInterchangeModule::ImportFile( ImportOptions, [OnImportDoneCopy = OnImportDone](const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>& SavedPackageFilePaths) { if (OnImportDoneCopy.IsBound()) { OnImportDoneCopy.Execute(CompletedOptions, bSuccess, SavedPackageFilePaths); } })
```

<a id="sym-350910"></a>

## UUSDPregenBlueprintLibrary::ImportFile::__anona31d29250102

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenBlueprintLibrary.cpp, строка 17 · function

```
UUSDPregenBlueprintLibrary::ImportFile::__anona31d29250102(const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>& SavedPackageFilePaths)
```

Лямбда AST · строки 17–22

```
16 Захват лямбды — [OnImportDoneCopy = OnImportDone]
18 Если (OnImportDoneCopy.IsBound())
20   Вызывает OnImportDoneCopy.Execute(CompletedOptions, bSuccess, SavedPackageFilePaths)
```

<a id="sym-350911"></a>

## UUSDPregenContext::MakeAssetNodeUid

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenContext.cpp, строка 12 · function

```
FString UUSDPregenContext::MakeAssetNodeUid(const UE::FUsdPrim & Prim,const FString & Prefix,const FString & Suffix) const
```

AST · строки 12–71

```
14 Ветка препроцессора — #if USE_USD_SDK
15   Объявляет — using namespace UE::Interchange::USD;
17   Если (SceneDiscovery)
19     Объявляет — UE::FSdfPath PrimPath = Prim.GetPrimPath();
22     Объявляет — const TArray<UE::UsdPregen::FTargetUid>* TargetUids = nullptr;
23     Объявляет — int32 IntroDepth = 0;
24     Цикл — for (UE::FSdfPath SearchPath = PrimPath; !SearchPath.IsEmpty(); SearchPath = SearchPath.GetParentPath())
26       Записывает в TargetUids значение SceneDiscoveryResults.Find(SearchPath)
27       Если (TargetUids && !TargetUids->IsEmpty())
29         Записывает в IntroDepth значение SearchPath.GetPathElementCount()
30         Выходит из ближайшего цикла или switch — break;
32       Записывает в TargetUids значение nullptr
35     Если (TargetUids)
37       Объявляет — const UE::UsdPregen::FTargetUid& TargetUid = (*TargetUids)[0];
38       Объявляет — UE::UsdPregen::FTargetData TargetData = SceneDiscovery->GetTargetData(TargetUid);
40       Если (TargetData.IsValid())
42         Объявляет — TArray<UE::UsdPregen::FTargetDefinitionEntry> Infos = TargetData.GetDefinitionEntries();
44         Если (!Infos.IsEmpty())
46           Объявляет — UE::FSdfPath ScenePath = Infos.Last().GetScenePath();
49           Объявляет — UE::FSdfPath PrefixPath = PrimPath;
50           Цикл с условием — while (PrefixPath.GetPathElementCount() > IntroDepth)
52             Записывает в PrefixPath значение PrefixPath.GetParentPath()
54           Объявляет — UE::FSdfPath RemappedPath = PrimPath.ReplacePrefix(PrefixPath, ScenePath);
57           Возвращает MakeNodeUid(FString::Printf( TEXT("%s<%s>%s%s"), *Prefix, *TargetUid.GetString(), *RemappedPath.GetString(), *Suffix ))
70 Возвращает Super::MakeAssetNodeUid(Prim, Prefix, Suffix)
```

<a id="sym-350912"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUSDPregenInterchange,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-350913"></a>

## UE::USDPregenInterchange::Private::GetImportDataFromObject

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 73 · function

```
UInterchangeAssetImportData * UE::USDPregenInterchange::Private::GetImportDataFromObject(UObject * Object)
```

AST · строки 73–105

```
75 Если (!Object)
77   Возвращает nullptr
80 Если (UInterchangeAssetImportData* ImportData = UInterchangeAssetImportData::GetFromObject(Object))
82   Возвращает ImportData
89 Объявляет — USkeletalMesh* PreviewMesh = nullptr;
90 Если (const USkeleton* Skeleton = Cast<USkeleton>(Object))
92   Записывает в PreviewMesh значение Skeleton->GetPreviewMesh()
94 Иначе
94   Если (const UPhysicsAsset* PhysicsAsset = Cast<UPhysicsAsset>(Object))
96     Записывает в PreviewMesh значение PhysicsAsset->GetPreviewMesh()
99 Если (PreviewMesh)
101   Возвращает UInterchangeAssetImportData::GetFromObject(PreviewMesh)
104 Возвращает nullptr
```

<a id="sym-350914"></a>

## UE::USDPregenInterchange::Private::FScopedStorageInit::FScopedStorageInit

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 119 · function

```
UE::USDPregenInterchange::Private::FScopedStorageInit::FScopedStorageInit(UE::UsdPregen::FStoragePlugin InStorage)
```

AST · строки 119–122

```
120 Инициализирует — : Storage(MoveTemp(InStorage))
121 Пустое тело функции.
```

<a id="sym-350915"></a>

## UE::USDPregenInterchange::Private::FScopedStorageInit::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 124 · function

```
bool UE::USDPregenInterchange::Private::FScopedStorageInit::Initialize()
```

AST · строки 124–128

```
126 Записывает в bInitialized значение Storage.Initialize()
127 Возвращает bInitialized
```

<a id="sym-350916"></a>

## UE::USDPregenInterchange::Private::FScopedStorageInit::~FScopedStorageInit

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 130 · function

```
UE::USDPregenInterchange::Private::FScopedStorageInit::~FScopedStorageInit()
```

AST · строки 130–136

```
132 Если (bInitialized)
134   Вызывает Storage.Shutdown()
```

<a id="sym-350917"></a>

## UE::USDPregenInterchange::Private::FScopedStorageInit::FScopedStorageInit

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 138 · prototype

```
UE::USDPregenInterchange::Private::FScopedStorageInit::FScopedStorageInit(const FScopedStorageInit &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-350918"></a>

## UE::USDPregenInterchange::Private::FScopedStorageInit::operator =

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 139 · prototype

```
FScopedStorageInit & UE::USDPregenInterchange::Private::FScopedStorageInit::operator =(const FScopedStorageInit &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-350919"></a>

## UE::USDPregenInterchange::Private::GetPrimPathFromAsset

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 145 · function

```
FString UE::USDPregenInterchange::Private::GetPrimPathFromAsset(UObject * Asset)
```

AST · строки 145–184

```
147 Объявляет — UInterchangeAssetImportData* ImportData = GetImportDataFromObject(Asset);
148 Если (!ImportData)
150   Возвращает FString()
153 Объявляет — const UInterchangeBaseNode* FactoryNode = ImportData->GetStoredFactoryNode(ImportData->NodeUniqueID);
154 Если (!FactoryNode)
156   Возвращает FString()
163 Объявляет — TArray<FInterchangeUserDefinedAttributeInfo> AttributeInfos = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(FactoryNode);
164 Объявляет — FString ShortestPrimPath;
165 Перебор — for (const FInterchangeUserDefinedAttributeInfo& Info : AttributeInfos)
167   Если (!Info.Name.Contains(UE::Interchange::USD::PrimPathAttributeKeyString))
169     Переходит к следующей итерации — continue;
172   Объявляет — FString CandidatePath;
173   Объявляет — TOptional<FString> PayloadKey;
174   Если (UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(FactoryNode, Info.Name, CandidatePath, PayloadKey))
176     Если (!CandidatePath.IsEmpty() && (ShortestPrimPath.IsEmpty() || CandidatePath.Len() < ShortestPrimPath.Len()))
179       Записывает в ShortestPrimPath значение CandidatePath
183 Возвращает ShortestPrimPath
```

<a id="sym-350920"></a>

## UE::USDPregenInterchange::Private::MakeDiscoveryOptions

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 186 · function

```
FPregenDiscoveryOptions UE::USDPregenInterchange::Private::MakeDiscoveryOptions(const FPregenImportOptions & ImportOptions)
```

AST · строки 186–203

```
188 Объявляет — FPregenDiscoveryOptions Options = ImportOptions.DiscoveryOptions;
189 Записывает в Options.DiscoveryMode значение EPregenDiscoveryMode::ComposedPermutationOnly
190 Записывает в Options.AssetIdentifierFallback значение EPregenIdentifierFallbackMode::FirstDirectReferenceOrPayload
192 Если (Options.DiscoveryPluginName.IsEmpty())
194   Записывает в Options.DiscoveryPluginName значение GPregenDiscoveryPluginName
197 Если (GPregenAutoGenerateVersions && Options.AssetVersionFallback == EPregenVersionFallbackMode::None)
199   Записывает в Options.AssetVersionFallback значение EPregenVersionFallbackMode::ResolvedLayerStackFilesAndTimestamps
202 Возвращает Options
```

<a id="sym-350921"></a>

## UE::USDPregenInterchange::Private::MakeStorageOptions

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 205 · function

```
FPregenStorageOptions UE::USDPregenInterchange::Private::MakeStorageOptions(const FPregenImportOptions & ImportOptions)
```

AST · строки 205–220

```
207 Объявляет — FPregenStorageOptions Options = ImportOptions.StorageOptions;
209 Если (Options.StoragePluginName.IsEmpty())
211   Записывает в Options.StoragePluginName значение GPregenStoragePluginName
214 Если (Options.PackageSubPathTemplate.IsEmpty())
216   Записывает в Options.PackageSubPathTemplate значение GetDefault<UUSDPregenSettings>()->PackageSubPathTemplate
219 Возвращает Options
```

<a id="sym-350922"></a>

## UE::USDPregenInterchange::Private::ApplyPermutationOverlay

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 225 · function

```
bool UE::USDPregenInterchange::Private::ApplyPermutationOverlay(UE::FUsdStage & Stage,const FString & PermutationLayerPath)
```

AST · строки 225–241

```
227 Если (PermutationLayerPath.IsEmpty())
229   Возвращает true
232 Объявляет — UE::FSdfLayer SessionLayer = Stage.GetSessionLayer();
233 Если (!SessionLayer)
235   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Stage has no session layer; cannot apply permutation overlay '%s'"), *PermutationLayerPath)
236   Возвращает false
239 Вызывает SessionLayer.InsertSubLayerPath(PermutationLayerPath)
240 Возвращает true
```

<a id="sym-350923"></a>

## FUSDPregenInterchangeModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 244 · function

```
void FUSDPregenInterchangeModule::StartupModule()
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-350924"></a>

## FUSDPregenInterchangeModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 248 · function

```
void FUSDPregenInterchangeModule::ShutdownModule()
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-350925"></a>

## FUSDPregenInterchangeModule::ImportFile

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 252 · function

```
void FUSDPregenInterchangeModule::ImportFile(const FPregenImportOptions & ImportOptions,FOnImportDone OnImportDone)
```

AST · строки 252–762

```
256 Объявляет — using namespace UE::USDPregenInterchange::Private;
258 Объявляет — auto NotifyFailedImport = [&ImportOptions, &OnImportDone]() { if (OnImportDone) { const bool bSuccess = false; const static TArray<FString> SavedPackageFilePaths; OnImportDone(ImportOptions, bSuccess, SavedPackageFilePaths); } };
268 Объявляет — const FString& FilePath = ImportOptions.SourceFilePath;
269 Если (FilePath.IsEmpty())
271   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Pregen import has no source file path"))
273   Вызывает NotifyFailedImport()
275   Завершает вызов без значения
278 Если (!ImportOptions.Title.IsEmpty())
280   Вызывает UE_LOG(LogUSDPregenInterchange, Log, TEXT("Pregen import: %s (%s)"), *ImportOptions.Title, *FilePath)
283 Объявляет — const TArray<UE::FUsdStage> StagesBeforeOpen = UnrealUSDWrapper::GetAllStagesFromCache();
285 Объявляет — const bool bUseStageCache = false;
286 Объявляет — const bool bForceReloadLayersFromDisk = true;
287 Объявляет — const EUsdInitialLoadSet InitialLoadSet = EUsdInitialLoadSet::LoadAll;
288 Объявляет — UE::FUsdStage EntryStage = UnrealUSDWrapper::OpenStage(*FilePath, InitialLoadSet, bUseStageCache, bForceReloadLayersFromDisk);
289 Если (!EntryStage)
291   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Failed to open USD stage: %s"), *FilePath)
293   Вызывает NotifyFailedImport()
295   Завершает вызов без значения
301 Если (StagesBeforeOpen.Contains(EntryStage))
303   Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen import: stage for '%s' was already opened in the USD utils stage cache, and may be affected as the layers were reloaded from disk."), *FilePath )
311 Если (!ApplyPermutationOverlay(EntryStage, ImportOptions.PermutationLayerPath))
313   Вызывает NotifyFailedImport()
315   Завершает вызов без значения
319 Объявляет — FPregenDiscoveryOptions DiscoveryOptions = MakeDiscoveryOptions(ImportOptions);
320 Объявляет — UE::UsdPregen::FSceneDiscovery SceneDiscovery{EntryStage, DiscoveryOptions};
321 Объявляет — UE::UsdPregen::FSceneDiscovery::ResultMap SceneDiscoveryResults;
322 Если (!SceneDiscovery.TraverseAndFindTargets(SceneDiscoveryResults))
324   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Pregen discovery/traversal failed for: %s"), *FilePath)
326   Вызывает NotifyFailedImport()
328   Завершает вызов без значения
331 Вызывает UE_LOG( LogUSDPregenInterchange, Log, TEXT("Pregen discovery found %d prim(s) with targets"), SceneDiscoveryResults.Num() )
338 Объявляет — FPregenStorageOptions StorageOptions = MakeStorageOptions(ImportOptions);
339 Объявляет — UE::UsdPregen::FStoragePlugin Storage = UE::UsdPregen::FStoragePluginRegistry::GetInstance().Create(StorageOptions);
340 Если (!Storage.IsValid())
342   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Failed to create storage plugin: %s"), *StorageOptions.StoragePluginName)
344   Вызывает NotifyFailedImport()
346   Завершает вызов без значения
349 Объявляет — TSharedRef<FScopedStorageInit> ScopedStorage = MakeShared<FScopedStorageInit>(MoveTemp(Storage));
350 Если (!ScopedStorage->Initialize())
352   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Failed to initialize storage plugin: %s"), *StorageOptions.StoragePluginName)
354   Вызывает NotifyFailedImport()
356   Завершает вызов без значения
360 Объявляет — UUSDPregenContext* PregenContext = NewObject<UUSDPregenContext>();
361 Вызывает PregenContext->SetUsdStage(EntryStage)
362 Записывает в PregenContext->SceneDiscovery значение MakeShared<UE::UsdPregen::FSceneDiscovery>(SceneDiscovery)
363 Записывает в PregenContext->SceneDiscoveryResults значение SceneDiscoveryResults
364 Записывает в PregenContext->Storage значение ScopedStorage->Storage
365 Записывает в PregenContext->AllowedTargetUid значение ImportOptions.TargetUid
367 Объявляет — UInterchangeSourceData* SourceData = NewObject<UInterchangeSourceData>();
368 Вызывает SourceData->SetFilename(FilePath)
369 Вызывает SourceData->SetContextObjectByTag(UE::Interchange::USD::USDContextTag, PregenContext)
371 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
372 Если (!InterchangeManager.CanTranslateSourceData(SourceData))
374   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Interchange cannot translate source data: %s"), *FilePath)
376   Вызывает NotifyFailedImport()
378   Завершает вызов без значения
382 Объявляет — static IConsoleVariable* InstancingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.InstancingAwareTranslation"));
383 Объявляет — bool bPreviousInstancingValue = true;
384 Если (InstancingCVar)
386   Записывает в bPreviousInstancingValue значение InstancingCVar->GetBool()
387   Вызывает InstancingCVar->Set(false)
394 Объявляет — UInterchangeUsdTranslatorSettings* TranslatorSettingsCDO = GetMutableDefault<UInterchangeUsdTranslatorSettings>();
395 Объявляет — const FString& OptionsInitialPath = ImportOptions.DiscoveryOptions.InitialPath;
396 Объявляет — const bool bOverrodePrimsToImport = !OptionsInitialPath.IsEmpty() && TranslatorSettingsCDO != nullptr;
397 Объявляет — TArray<FString> PreviousPrimsToImport;
398 Если (bOverrodePrimsToImport)
400   Записывает в PreviousPrimsToImport значение TranslatorSettingsCDO->PrimsToImport
401   Записывает в TranslatorSettingsCDO->PrimsToImport значение {OptionsInitialPath}
409 Объявляет — TSharedRef<UE::UsdPregen::FSceneDiscovery::ResultMap> SharedSceneDiscoveryResults = MakeShared<UE::UsdPregen::FSceneDiscovery::ResultMap>(MoveTemp(SceneDiscoveryResults));
413 Объявляет — TSharedRef<UE::UsdPregen::FSceneDiscovery> SharedSceneDiscovery = PregenContext->SceneDiscovery.ToSharedRef();
414 Объявляет — UE::FUsdStage SharedEntryStage = EntryStage;
417 Объявляет — TSharedRef<TMap<FString, UE::UsdPregen::FManifest>> AccumulatedManifests = MakeShared<TMap<FString, UE::UsdPregen::FManifest>>();
419 Объявляет — FImportAssetParameters ImportAssetParameters;
420 Записывает в ImportAssetParameters.bIsAutomated значение ImportOptions.bAutomated
421 Записывает в ImportAssetParameters.OverridePipelines значение GetDefault<UUSDPregenSettings>()->Pipelines
424 Объявляет — TSharedRef<TArray<FString>> SavedPackageFilePaths = MakeShared<TArray<FString>>();
425 Объявляет — TSharedRef<bool> bSuccess = MakeShared<bool>(true);
427 Объявляет — const FString AllowedTargetUid = ImportOptions.TargetUid;
430 Вызывает ImportAssetParameters.OnAssetDoneNative.BindLambda( [SharedSceneDiscoveryResults, SharedSceneDiscovery, SharedEntryStage, AccumulatedManifests, bSuccess, AllowedTargetUid](UObject* Asset) { // TODO: if bSuccess is false here it means we failed to save one or more packages when // bSavePackages was set to true (i.e. headless/worker mode) // // We probably want to: // 1. Clean up all the packages as best we can. // 2. Skip the manifest save. // Skip some assets for which we expect to not have a prim path anyway if (!Asset || Asset->IsA<UInterchangeSceneImportAsset>() || Asset->IsA<ULevelSequence>()) { return; } FString PrimPath = GetPrimPathFromAsset(Asset); if (PrimPath.IsEmpty()) { UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Could not determine prim path for imported asset '%s'"), *Asset->GetPathName() ); return; } // Walk up the prim path hierarchy to find the owning pregen target const TArray<UE::UsdPregen::FTargetUid>* TargetUids = nullptr; for (UE::FSdfPath SearchPrimPath{*PrimPath}; !SearchPrimPath.IsEmpty(); SearchPrimPath = SearchPrimPath.GetParentPath()) { TargetUids = SharedSceneDiscoveryResults->Find(SearchPrimPath); if (TargetUids && !TargetUids->IsEmpty()) { break; } TargetUids = nullptr; } if (!TargetUids) { // This asset's prim is not under any pregen target
				return;
			}

			const UE::UsdPregen::FTargetUid& TargetUid = (*TargetUids)[0];
			const FString TargetUidStr = TargetUid.GetString();

			// Skip targets that don't match the active allow-list (worker imports). // The pipeline already disables the corresponding factory nodes, but assets may // arrive here from prior pipelines or from translated subtrees that didn't match.
			if (!AllowedTargetUid.IsEmpty() && TargetUidStr != AllowedTargetUid)
			{
				return;
			}

			// Get the node UID from the asset's import data FString NodeUniqueId; if (UInterchangeAssetImportData* ImportData = UInterchangeAssetImportData::GetFromObject(Asset)) { NodeUniqueId = ImportData->NodeUniqueID; } // Get the USD prim type from the entry stage FString UsdPrimType; if (SharedEntryStage) { UE::FUsdPrim Prim = SharedEntryStage.GetPrimAtPath(UE::FSdfPath(*PrimPath)); if (Prim) { UsdPrimType = Prim.GetTypeName().ToString(); } } // Find or create the in-memory manifest for this target. The // manifest's target uid is sourced from its attached TargetData,
			// so we must attach one before doing anything else.
			UE::UsdPregen::FManifest& Manifest = AccumulatedManifests->FindOrAdd(TargetUidStr);
			if (!Manifest.GetTargetData())
			{
				UE::UsdPregen::FTargetData TargetData
					= SharedSceneDiscovery->GetTargetData(TargetUid);
				if (!TargetData)
				{
					AccumulatedManifests->Remove(TargetUidStr);
					UE_LOG(
						LogUSDPregenInterchange,
						Warning,
						TEXT("Pregen: No target data available from traversal for target '%s' - skipping product '%s'"),
						*TargetUidStr,
						*Asset->GetPathName()
					);
					return;
				}

				Manifest.SetTargetData(TargetData);
			}

			UE::UsdPregen::FProduct NewProduct;
			NewProduct.UPackagePath = Asset->GetPathName();
			NewProduct.UClass = Asset->GetClass()->GetPathName();
			NewProduct.UNodeId = NodeUniqueId;
			NewProduct.UsdPrimPath = PrimPath;
			NewProduct.UsdPrimType = UsdPrimType;
			Manifest.AddProduct(NewProduct);

			UE_LOG(
				LogUSDPregenInterchange,
				Verbose,
				TEXT("Pregen: Accumulated product '%s' for target '%s' (prim: %s)"), *Asset->GetPathName(), *TargetUidStr, *PrimPath ); } )
549 Объявляет — const bool bAutoSavePackages = ImportOptions.bAutoSavePackages;
550 Объявляет — const bool bAutomated = ImportOptions.bAutomated;
551 Вызывает ImportAssetParameters.OnAssetsImportDoneNative.BindLambda([bAutoSavePackages, bAutomated, SavedPackageFilePaths, bSuccess, FilePath] (const TArray<UObject*>& ImportedAssets) { if (!bAutoSavePackages || !bAutomated) { return; } // Scope saving to the configured import content directory so we never touch random // unsaved assets that happen to be dirty in the worker's project. If the setting is
			// empty we cannot safely scope, so skip saving entirely rather than saving everything.
			FString ImportContentPath = GetDefault<UUSDPregenSettings>()->ImportContentPath.Path;
			if (ImportContentPath.IsEmpty())
			{
				*bSuccess = false;
				UE_LOG(LogUSDPregenInterchange, Warning, TEXT("Pregen ImportContentPath is empty; skipping auto-save of packages for %s"), *FilePath);
				return;
			}
			if (!ImportContentPath.EndsWith(TEXT("/")))
			{
				ImportContentPath += TEXT("/");
			}

			// Collect dirty packages under the import content path.
			//
			// Ideally we'd use the provided list of ImportedAssets, but we run into trouble with the // VT/nonVT textures that are produced on-demand by InterchangeMaterialFactory's
			// GetVirtualTextureStreamingMatchedTexture() function. Those UObjects are additional to the
			// main UObject the factory produces, and don't get properly registered on the AsyncHelper // like the main object does from FTaskImportObject_GameThread. This means those VT/nonVT // textures will be missing from the ImportedAssets list, and we'd otherwise miss saving them. // // In the future we can hopefully register these ancillary objects properly so that they // naturally show up on the ImportedAssets list. TArray<UPackage*> DirtyPackages; FEditorFileUtils::GetDirtyPackages( DirtyPackages, [&ImportContentPath](UPackage* Package) -> bool { // Return true to IGNORE the package (not inside the pregen content folder path) return !Package || !Package->GetName().StartsWith(ImportContentPath); } ); TArray<UObject*> DirtyAssets; DirtyAssets.Reserve(DirtyPackages.Num()); for (UPackage* Package : DirtyPackages) { if (UObject* Asset = Package->FindAssetInPackage(RF_Public | RF_Standalone)) { DirtyAssets.Add(Asset); } } FAssetCompilingManager::Get().FinishCompilationForObjects(DirtyAssets); for (UObject* Asset : DirtyAssets) { if (UTexture* Texture = Cast<UTexture>(Asset)) { Texture->UpdateResource(); } ThumbnailTools::GenerateThumbnailForObjectToSaveToDisk(Asset); } const bool bOnlyDirty = true; if (!UEditorLoadingAndSavingUtils::SavePackages(DirtyPackages, bOnlyDirty)) { *bSuccess = false; UE_LOG(LogUSDPregenInterchange, Error, TEXT("Failed to save one or more packages while processing file %s"), *FilePath); return; } TArray<FString> PackageFilePaths; PackageFilePaths.Reserve(DirtyPackages.Num()); for (UPackage* Package : DirtyPackages) { PackageFilePaths.Add(FPackageName::LongPackageNameToFilename(Package->GetName(), FPackageName::GetAssetPackageExtension())); } *SavedPackageFilePaths = PackageFilePaths; })
641 Вызывает ImportAssetParameters.OnSceneImportDoneNative.BindLambda( [ bPreviousInstancingValue, AccumulatedManifests, ScopedStorage, SavedPackageFilePaths, bSuccess, bAutoSavePackages, bOverrodePrimsToImport, PreviousPrimsToImport = MoveTemp(PreviousPrimsToImport), ImportOptions, OnImportDone = MoveTemp(OnImportDone) ](const TArray<UObject*>&) { // Store all accumulated manifests, then (optionally) persist them. TArray<UE::UsdPregen::FTargetUid> StoredTargets; for (TPair<FString, UE::UsdPregen::FManifest>& Pair : *AccumulatedManifests) { const FString& TargetUidStr = Pair.Key; UE::UsdPregen::FManifest& Manifest = Pair.Value; if (!Manifest.IsValid()) { UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Skipping invalid manifest for target '%s'"), *TargetUidStr ); continue; } UE::UsdPregen::FTargetUid TargetUid = Manifest.GetTargetUid(); UE::UsdPregen::FManifestPayload Payload = ScopedStorage->Storage.SerializeManifest(Manifest); UE::UsdPregen::FManifestSaveResult StoreResult = ScopedStorage->Storage.StoreManifestPayload(TargetUid, Payload); if (StoreResult.Status == UE::UsdPregen::EManifestSaveStatus::Saved) { UE_LOG( LogUSDPregenInterchange, Verbose, TEXT("Pregen: Stored manifest for target '%s' with %d product(s)"), *TargetUidStr, Manifest.GetProducts().Num() ); StoredTargets.Add(TargetUid); } else if (StoreResult.Status == UE::UsdPregen::EManifestSaveStatus::NotSaved) { UE_LOG( LogUSDPregenInterchange, Verbose, TEXT("Pregen: Manifest for target '%s' already exists, skipping: %s"), *TargetUidStr, *StoreResult.Message ); } else { UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Failed to store manifest for target '%s': %s"), *TargetUidStr, *StoreResult.Message ); *bSuccess = false; } } // In auto-save mode, also persist the manifests to their final destination. // For filesystem-backed plugins this is a no-op (Store already wrote to disk); // for UAsset-backed plugins this is what actually flushes the package out. if (bAutoSavePackages) { for (const UE::UsdPregen::FTargetUid& TargetUid : StoredTargets) { UE::UsdPregen::FManifestSaveResult PersistResult = ScopedStorage->Storage.PersistManifestPayload(TargetUid); if (PersistResult.Status == UE::UsdPregen::EManifestSaveStatus::Error) { UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Failed to persist manifest for target '%s': %s"), *TargetUid.GetString(), *PersistResult.Message ); *bSuccess = false; } } } if (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.InstancingAwareTranslation"))) { CVar->Set(bPreviousInstancingValue); } if (bOverrodePrimsToImport) { if (UInterchangeUsdTranslatorSettings* RestoreSettingsCDO = GetMutableDefault<UInterchangeUsdTranslatorSettings>()) { RestoreSettingsCDO->PrimsToImport = PreviousPrimsToImport; } } UE_LOG(LogUSDPregenInterchange, Log, TEXT("Pregen import completed (success=%s, saved=%d)"), *bSuccess ? TEXT("true") : TEXT("false"), SavedPackageFilePaths->Num() ); if (OnImportDone) { OnImportDone(ImportOptions, *bSuccess, *SavedPackageFilePaths); } } )
759 Объявляет — const FString& ContentPath = GetDefault<UUSDPregenSettings>()->ImportContentPath.Path;
761 Вызывает InterchangeManager.ImportSceneAsync(ContentPath, SourceData, ImportAssetParameters)
```

<a id="sym-350926"></a>

## FUSDPregenInterchangeModule::ImportFile::__anon056f00a90102

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 259 · function

```
FUSDPregenInterchangeModule::ImportFile::__anon056f00a90102()
```

Лямбда AST · строки 259–266

```
258 Захват лямбды — [&ImportOptions, &OnImportDone]
260 Если (OnImportDone)
262   Объявляет — const bool bSuccess = false;
263   Объявляет — const static TArray<FString> SavedPackageFilePaths;
264   Вызывает OnImportDone(ImportOptions, bSuccess, SavedPackageFilePaths)
```

<a id="sym-350927"></a>

## FUSDPregenInterchangeModule::ImportFile::__anon056f00a90202

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 432 · function

```
FUSDPregenInterchangeModule::ImportFile::__anon056f00a90202(UObject* Asset)
```

Лямбда AST · строки 432–545

```
431 Захват лямбды — [SharedSceneDiscoveryResults, SharedSceneDiscovery, SharedEntryStage, AccumulatedManifests, bSuccess, AllowedTargetUid]
441 Если (!Asset || Asset->IsA<UInterchangeSceneImportAsset>() || Asset->IsA<ULevelSequence>())
443   Завершает вызов без значения
446 Объявляет — FString PrimPath = GetPrimPathFromAsset(Asset);
447 Если (PrimPath.IsEmpty())
449   Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Could not determine prim path for imported asset '%s'"), *Asset->GetPathName() )
455   Завершает вызов без значения
459 Объявляет — const TArray<UE::UsdPregen::FTargetUid>* TargetUids = nullptr;
460 Цикл — for (UE::FSdfPath SearchPrimPath{*PrimPath}; !SearchPrimPath.IsEmpty(); SearchPrimPath = SearchPrimPath.GetParentPath())
462   Записывает в TargetUids значение SharedSceneDiscoveryResults->Find(SearchPrimPath)
463   Если (TargetUids && !TargetUids->IsEmpty())
465     Выходит из ближайшего цикла или switch — break;
467   Записывает в TargetUids значение nullptr
470 Если (!TargetUids)
473   Завершает вызов без значения
476 Объявляет — const UE::UsdPregen::FTargetUid& TargetUid = (*TargetUids)[0];
477 Объявляет — const FString TargetUidStr = TargetUid.GetString();
482 Если (!AllowedTargetUid.IsEmpty() && TargetUidStr != AllowedTargetUid)
484   Завершает вызов без значения
488 Объявляет — FString NodeUniqueId;
489 Если (UInterchangeAssetImportData* ImportData = UInterchangeAssetImportData::GetFromObject(Asset))
491   Записывает в NodeUniqueId значение ImportData->NodeUniqueID
495 Объявляет — FString UsdPrimType;
496 Если (SharedEntryStage)
498   Объявляет — UE::FUsdPrim Prim = SharedEntryStage.GetPrimAtPath(UE::FSdfPath(*PrimPath));
499   Если (Prim)
501     Записывает в UsdPrimType значение Prim.GetTypeName().ToString()
508 Объявляет — UE::UsdPregen::FManifest& Manifest = AccumulatedManifests->FindOrAdd(TargetUidStr);
509 Если (!Manifest.GetTargetData())
511   Объявляет — UE::UsdPregen::FTargetData TargetData = SharedSceneDiscovery->GetTargetData(TargetUid);
513   Если (!TargetData)
515     Вызывает AccumulatedManifests->Remove(TargetUidStr)
516     Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: No target data available from traversal for target '%s' - skipping product '%s'"), *TargetUidStr, *Asset->GetPathName() )
523     Завершает вызов без значения
526   Вызывает Manifest.SetTargetData(TargetData)
529 Объявляет — UE::UsdPregen::FProduct NewProduct;
530 Записывает в NewProduct.UPackagePath значение Asset->GetPathName()
531 Записывает в NewProduct.UClass значение Asset->GetClass()->GetPathName()
532 Записывает в NewProduct.UNodeId значение NodeUniqueId
533 Записывает в NewProduct.UsdPrimPath значение PrimPath
534 Записывает в NewProduct.UsdPrimType значение UsdPrimType
535 Вызывает Manifest.AddProduct(NewProduct)
537 Вызывает UE_LOG( LogUSDPregenInterchange, Verbose, TEXT("Pregen: Accumulated product '%s' for target '%s' (prim: %s)"), *Asset->GetPathName(), *TargetUidStr, *PrimPath )
```

<a id="sym-350928"></a>

## FUSDPregenInterchangeModule::ImportFile::__anon056f00a90302

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 553 · function

```
FUSDPregenInterchangeModule::ImportFile::__anon056f00a90302(const TArray<UObject*>& ImportedAssets)
```

Лямбда AST · строки 553–632

```
551 Захват лямбды — [bAutoSavePackages, bAutomated, SavedPackageFilePaths, bSuccess, FilePath]
554 Если (!bAutoSavePackages || !bAutomated)
556   Завершает вызов без значения
562 Объявляет — FString ImportContentPath = GetDefault<UUSDPregenSettings>()->ImportContentPath.Path;
563 Если (ImportContentPath.IsEmpty())
565   Записывает в *bSuccess значение false
566   Вызывает UE_LOG(LogUSDPregenInterchange, Warning, TEXT("Pregen ImportContentPath is empty; skipping auto-save of packages for %s"), *FilePath)
567   Завершает вызов без значения
569 Если (!ImportContentPath.EndsWith(TEXT("/")))
571   Обновляет ImportContentPath операцией += с TEXT("/")
585 Объявляет — TArray<UPackage*> DirtyPackages;
586 Вызывает FEditorFileUtils::GetDirtyPackages( DirtyPackages, [&ImportContentPath](UPackage* Package) -> bool { // Return true to IGNORE the package (not inside the pregen content folder path) return !Package || !Package->GetName().StartsWith(ImportContentPath); } )
595 Объявляет — TArray<UObject*> DirtyAssets;
596 Вызывает DirtyAssets.Reserve(DirtyPackages.Num())
597 Перебор — for (UPackage* Package : DirtyPackages)
599   Если (UObject* Asset = Package->FindAssetInPackage(RF_Public | RF_Standalone))
601     Вызывает DirtyAssets.Add(Asset)
605 Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects(DirtyAssets)
607 Перебор — for (UObject* Asset : DirtyAssets)
609   Если (UTexture* Texture = Cast<UTexture>(Asset))
611     Вызывает Texture->UpdateResource()
613   Вызывает ThumbnailTools::GenerateThumbnailForObjectToSaveToDisk(Asset)
616 Объявляет — const bool bOnlyDirty = true;
617 Если (!UEditorLoadingAndSavingUtils::SavePackages(DirtyPackages, bOnlyDirty))
619   Записывает в *bSuccess значение false
620   Вызывает UE_LOG(LogUSDPregenInterchange, Error, TEXT("Failed to save one or more packages while processing file %s"), *FilePath)
621   Завершает вызов без значения
624 Объявляет — TArray<FString> PackageFilePaths;
625 Вызывает PackageFilePaths.Reserve(DirtyPackages.Num())
626 Перебор — for (UPackage* Package : DirtyPackages)
628   Вызывает PackageFilePaths.Add(FPackageName::LongPackageNameToFilename(Package->GetName(), FPackageName::GetAssetPackageExtension()))
631 Записывает в *SavedPackageFilePaths значение PackageFilePaths
```

<a id="sym-350929"></a>

## FUSDPregenInterchangeModule::ImportFile::__anon056f00a90302::__anon056f00a90402

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 589 · function

```
bool FUSDPregenInterchangeModule::ImportFile::__anon056f00a90302::__anon056f00a90402(UPackage* Package)
```

Лямбда AST · строки 589–592

```
588 Захват лямбды — [&ImportContentPath]
591 Возвращает !Package || !Package->GetName().StartsWith(ImportContentPath)
```

<a id="sym-350930"></a>

## FUSDPregenInterchangeModule::ImportFile::__anon056f00a90502

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenInterchangeModule.cpp, строка 654 · function

```
FUSDPregenInterchangeModule::ImportFile::__anon056f00a90502(const TArray<UObject*>&)
```

Лямбда AST · строки 654–756

```
642 Захват лямбды — [ bPreviousInstancingValue, AccumulatedManifests, ScopedStorage, SavedPackageFilePaths, bSuccess, bAutoSavePackages, bOverrodePrimsToImport, PreviousPrimsToImport = MoveTemp(PreviousPrimsToImport), ImportOptions, OnImportDone = MoveTemp(OnImportDone) ]
656 Объявляет — TArray<UE::UsdPregen::FTargetUid> StoredTargets;
657 Перебор — for (TPair<FString, UE::UsdPregen::FManifest>& Pair : *AccumulatedManifests)
659   Объявляет — const FString& TargetUidStr = Pair.Key;
660   Объявляет — UE::UsdPregen::FManifest& Manifest = Pair.Value;
662   Если (!Manifest.IsValid())
664     Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Skipping invalid manifest for target '%s'"), *TargetUidStr )
670     Переходит к следующей итерации — continue;
673   Объявляет — UE::UsdPregen::FTargetUid TargetUid = Manifest.GetTargetUid();
675   Объявляет — UE::UsdPregen::FManifestPayload Payload = ScopedStorage->Storage.SerializeManifest(Manifest);
676   Объявляет — UE::UsdPregen::FManifestSaveResult StoreResult = ScopedStorage->Storage.StoreManifestPayload(TargetUid, Payload);
678   Если (StoreResult.Status == UE::UsdPregen::EManifestSaveStatus::Saved)
680     Вызывает UE_LOG( LogUSDPregenInterchange, Verbose, TEXT("Pregen: Stored manifest for target '%s' with %d product(s)"), *TargetUidStr, Manifest.GetProducts().Num() )
687     Вызывает StoredTargets.Add(TargetUid)
689   Иначе
689     Если (StoreResult.Status == UE::UsdPregen::EManifestSaveStatus::NotSaved)
691       Вызывает UE_LOG( LogUSDPregenInterchange, Verbose, TEXT("Pregen: Manifest for target '%s' already exists, skipping: %s"), *TargetUidStr, *StoreResult.Message )
699     Иначе
701       Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Failed to store manifest for target '%s': %s"), *TargetUidStr, *StoreResult.Message )
708       Записывает в *bSuccess значение false
715 Если (bAutoSavePackages)
717   Перебор — for (const UE::UsdPregen::FTargetUid& TargetUid : StoredTargets)
719     Объявляет — UE::UsdPregen::FManifestSaveResult PersistResult = ScopedStorage->Storage.PersistManifestPayload(TargetUid);
720     Если (PersistResult.Status == UE::UsdPregen::EManifestSaveStatus::Error)
722       Вызывает UE_LOG( LogUSDPregenInterchange, Warning, TEXT("Pregen: Failed to persist manifest for target '%s': %s"), *TargetUid.GetString(), *PersistResult.Message )
729       Записывает в *bSuccess значение false
734 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.InstancingAwareTranslation")))
736   Вызывает CVar->Set(bPreviousInstancingValue)
739 Если (bOverrodePrimsToImport)
741   Если (UInterchangeUsdTranslatorSettings* RestoreSettingsCDO = GetMutableDefault<UInterchangeUsdTranslatorSettings>())
743     Записывает в RestoreSettingsCDO->PrimsToImport значение PreviousPrimsToImport
747 Вызывает UE_LOG(LogUSDPregenInterchange, Log, TEXT("Pregen import completed (success=%s, saved=%d)"), *bSuccess ? TEXT("true") : TEXT("false"), SavedPackageFilePaths->Num() )
752 Если (OnImportDone)
754   Вызывает OnImportDone(ImportOptions, *bSuccess, *SavedPackageFilePaths)
```

<a id="sym-350931"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUSDPregenPipeline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-350932"></a>

## UE::USDPregenPipeline::Private::ReadPrimPathFromNodeAttributes

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 30 · function

```
FString UE::USDPregenPipeline::Private::ReadPrimPathFromNodeAttributes(const UInterchangeBaseNode * Node)
```

AST · строки 30–53

```
32 Если (!Node)
34   Возвращает FString{}
37 Объявляет — TArray<FInterchangeUserDefinedAttributeInfo> AttributeInfos = UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(Node);
38 Перебор — for (const FInterchangeUserDefinedAttributeInfo& Info : AttributeInfos)
40   Если (!Info.Name.Contains(UE::Interchange::USD::PrimPathAttributeKeyString))
42     Переходит к следующей итерации — continue;
45   Объявляет — FString PrimPath;
46   Объявляет — TOptional<FString> PayloadKey;
47   Если (UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(Node, Info.Name, PrimPath, PayloadKey) && !PrimPath.IsEmpty())
49     Возвращает PrimPath
52 Возвращает FString{}
```

<a id="sym-350933"></a>

## UE::USDPregenPipeline::Private::FindPrimPathForFactoryNode

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 55 · function

```
FString UE::USDPregenPipeline::Private::FindPrimPathForFactoryNode(const UInterchangeFactoryBaseNode * FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 55–106

```
60 Объявляет — FString PrimPath = ReadPrimPathFromNodeAttributes(FactoryNode);
61 Если (!PrimPath.IsEmpty())
63   Возвращает PrimPath
66 Если (const UInterchangeSkeletonFactoryNode* SkeletonFactory = Cast<const UInterchangeSkeletonFactoryNode>(FactoryNode))
68   Объявляет — FString RootJointUid;
69   Если (SkeletonFactory->GetCustomRootJointUid(RootJointUid))
71     Цикл — for (FString CurrentUid = RootJointUid; !CurrentUid.IsEmpty();)
73       Объявляет — const UInterchangeBaseNode* CurrentNode = NodeContainer.GetNode(CurrentUid);
74       Если (!CurrentNode)
76         Выходит из ближайшего цикла или switch — break;
79       Записывает в PrimPath значение ReadPrimPathFromNodeAttributes(CurrentNode)
80       Если (!PrimPath.IsEmpty())
82         Возвращает PrimPath
85       Записывает в CurrentUid значение CurrentNode->GetParentUid()
89 Иначе
89   Если (const UInterchangePhysicsAssetFactoryNode* PhysicsAssetFactory = Cast<const UInterchangePhysicsAssetFactoryNode>(FactoryNode))
91     Объявляет — FString SkeletalMeshUid;
92     Если (PhysicsAssetFactory->GetCustomSkeletalMeshUid(SkeletalMeshUid))
94       Если (const UInterchangeFactoryBaseNode* SkeletalMeshFactory = NodeContainer.GetFactoryNode(SkeletalMeshUid))
96         Записывает в PrimPath значение ReadPrimPathFromNodeAttributes(SkeletalMeshFactory)
97         Если (!PrimPath.IsEmpty())
99           Возвращает PrimPath
105 Возвращает FString{}
```

<a id="sym-350934"></a>

## UE::USDPregenPipeline::Private::ResolveTargetSubPath

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 113 · function

```
void UE::USDPregenPipeline::Private::ResolveTargetSubPath(const UInterchangeFactoryBaseNode * FactoryNode,const FString & FactoryNodeUid,const UInterchangeBaseNodeContainer & NodeContainer,const UUSDPregenContext & PregenCtx,const UE::UsdPregen::FAssetDefinitionRegistry & Registry,FString & OutSubPath,bool & bOutShouldDisableNode,FSoftObjectPath & OutCustomReferenceObject,FString & OutPrimPath)
```

AST · строки 113–226

```
125 Вызывает OutSubPath.Reset()
126 Записывает в bOutShouldDisableNode значение false
127 Вызывает OutCustomReferenceObject.Reset()
128 Вызывает OutPrimPath.Reset()
130 Объявляет — const FString PrimPath = FindPrimPathForFactoryNode(FactoryNode, NodeContainer);
131 Если (PrimPath.IsEmpty())
133   Завершает вызов без значения
135 Записывает в OutPrimPath значение PrimPath
141 Объявляет — const TArray<UE::UsdPregen::FTargetUid>* TargetUids = nullptr;
142 Цикл — for (UE::FSdfPath SearchPrimPath{*PrimPath}; !SearchPrimPath.IsEmpty(); SearchPrimPath = SearchPrimPath.GetParentPath())
144   Записывает в TargetUids значение PregenCtx.SceneDiscoveryResults.Find(SearchPrimPath)
145   Если (TargetUids && !TargetUids->IsEmpty())
147     Выходит из ближайшего цикла или switch — break;
149   Записывает в TargetUids значение nullptr
151 Если (!TargetUids)
153   Завершает вызов без значения
155 Объявляет — const UE::UsdPregen::FTargetUid& TargetUid = (*TargetUids)[0];
159 Если (!PregenCtx.AllowedTargetUid.IsEmpty() && TargetUid.GetString() != PregenCtx.AllowedTargetUid)
161   Записывает в bOutShouldDisableNode значение true
162   Завершает вызов без значения
166 Объявляет — UE::UsdPregen::FTargetData TargetData = PregenCtx.SceneDiscovery->GetTargetData(TargetUid);
167 Если (!TargetData.IsValid())
169   Завершает вызов без значения
173 Объявляет — TArray<UE::UsdPregen::FExtAssetDefinition> Definitions;
174 Объявляет — TArray<UE::UsdPregen::FTargetDefinitionEntry> Infos = TargetData.GetDefinitionEntries();
175 Вызывает Definitions.Reserve(Infos.Num())
176 Перебор — for (const UE::UsdPregen::FTargetDefinitionEntry& Info : Infos)
178   Объявляет — UE::UsdPregen::FExtAssetDefinition Defn = Registry.GetDefinition(Info.GetDefinition().GetUniqueId());
179   Если (Defn)
181     Вызывает Definitions.Add(MoveTemp(Defn))
184 Если (Definitions.IsEmpty())
186   Завершает вызов без значения
190 Объявляет — UE::UsdPregen::FManifestLoadResult LoadResult = PregenCtx.Storage.LoadManifestPayload(TargetUid);
191 Если (LoadResult.Status == UE::UsdPregen::EManifestLoadStatus::Loaded)
193   Объявляет — UE::UsdPregen::FManifest Manifest = PregenCtx.Storage.DeserializeManifestPayload(LoadResult.Payload);
194   Если (Manifest.IsValid())
199     Перебор — for (const UE::UsdPregen::FProduct& Product : Manifest.GetProducts())
201       Если (Product.UNodeId != FactoryNodeUid || Product.UPackagePath.IsEmpty())
203         Переходит к следующей итерации — continue;
206       Объявляет — FSoftObjectPath SoftPath{Product.UPackagePath};
207       Объявляет — UObject* ExistingAsset = SoftPath.TryLoad();
208       Если (ExistingAsset)
210         Вызывает UE_LOGF(LogUSDPregenPipeline, Verbose, "Reusing existing asset '%ls' for factory node '%ls'", *Product.UPackagePath, *FactoryNodeUid)
211         Записывает в OutCustomReferenceObject значение SoftPath
212         Записывает в bOutShouldDisableNode значение true
213         Выходит из ближайшего цикла или switch — break;
220 Объявляет — const FString AssetType = FactoryNode->GetObjectClass() ? FactoryNode->GetObjectClass()->GetName() : FString{};
221 Записывает в OutSubPath значение PregenCtx.Storage.GetPackageSubPathForUAsset(TargetUid, Definitions, AssetType)
222 Если (!OutSubPath.IsEmpty())
224   Вызывает UE_LOGF(LogUSDPregenPipeline, Verbose, "Using SubPath '%ls' for factory node '%ls'", *OutSubPath, *FactoryNodeUid)
```

<a id="sym-350935"></a>

## UUSDPregenPipeline::ExecutePipeline

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 229 · function

```
void UUSDPregenPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

AST · строки 229–333

```
235 Ветка препроцессора — #if USE_USD_SDK
236   Если (!BaseNodeContainer || SourceDatas.IsEmpty())
238     Завершает вызов без значения
242   Объявляет — UUSDPregenContext* PregenCtx = Cast<UUSDPregenContext>(SourceDatas[0]->GetContextObjectByTag(UE::Interchange::USD::USDContextTag));
243   Если (!PregenCtx || !PregenCtx->SceneDiscovery)
245     Завершает вызов без значения
248   Объявляет — UE::UsdPregen::FAssetDefinitionRegistry Registry = UE::UsdPregen::FAssetDefinitionRegistry::GetInstance();
255   Объявляет — FString SceneSubPath;
257   Объявляет — const bool bIsWorker = !PregenCtx->AllowedTargetUid.IsEmpty();
259   Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>( [BaseNodeContainer, &SceneSubPath, PregenCtx, &Registry, &SourceDatas, bIsWorker](const FString& FactoryNodeUid, UInterchangeFactoryBaseNode* FactoryNode) { // We only care about produced assets for now if (FactoryNode->IsA<UInterchangeActorFactoryNode>()) { return; } // Worker imports never want the SceneImportAsset: it's used to reimport the whole scene,
			// but a worker is only importing one target at a time. Letting it through would put each
			// worker's SceneImportAsset into the /scenes/ fallback folder, polluting the shared // PregenContent plugin with one /scenes/ subfolder per worker task. if (bIsWorker && FactoryNode->IsA<UInterchangeSceneImportAssetFactoryNode>()) { FactoryNode->SetEnabled(false); return; } FString SubPath; bool bShouldDisableNode = false; FSoftObjectPath CustomReferenceObject; FString ResolvedPrimPath; UE::USDPregenPipeline::Private::ResolveTargetSubPath( FactoryNode, FactoryNodeUid, *BaseNodeContainer, *PregenCtx, Registry, SubPath, bShouldDisableNode, CustomReferenceObject, ResolvedPrimPath ); // Make sure our factory node has whatever prim path we used. // This is important because we may have jumped to other nodes to find the right prim path, // but we need to make sure it's in this exact factory node so that it can be retrieved from
			// the asset later			
			if (!ResolvedPrimPath.IsEmpty())
			{
				UE::Interchange::USD::SetPrimPath(*FactoryNode, ResolvedPrimPath);
			}			

			// We should always have a subpath, or else the asset will fall off completely back to the ImportContentPath folder,
			// and we never want that to happen
			if (SubPath.IsEmpty())
			{
				if (SceneSubPath.IsEmpty())
				{
					FString BaseName = FPaths::GetBaseFilename(SourceDatas[0]->GetFilename());
					FString Timestamp = FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"));
					SceneSubPath = FString::Printf(TEXT("scenes/%s_%s"), *BaseName, *Timestamp);
				}
				SubPath = SceneSubPath;
				UE_LOGF(LogUSDPregenPipeline, Verbose, "Falling back to scenes folder for factory node '%ls': SubPath '%ls'", *FactoryNodeUid, *SubPath);
			}
			FactoryNode->SetCustomSubPath(SubPath);

			// Disable the factory node if we'be been told to do so (i.e. we're reusing an asset, or skipping as
			// it's not from our target) if (bShouldDisableNode) { FactoryNode->SetEnabled(false); } // Set the reference to an existing asset if we have one (i.e. we're reusing an asset) if (CustomReferenceObject.IsValid()) { FactoryNode->SetCustomReferenceObject(CustomReferenceObject); } } )
```

<a id="sym-350936"></a>

## UUSDPregenPipeline::ExecutePipeline::__anon758906310102

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenPipeline.cpp, строка 261 · function

```
UUSDPregenPipeline::ExecutePipeline::__anon758906310102(const FString& FactoryNodeUid, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 261–330

```
260 Захват лямбды — [BaseNodeContainer, &SceneSubPath, PregenCtx, &Registry, &SourceDatas, bIsWorker]
263 Если (FactoryNode->IsA<UInterchangeActorFactoryNode>())
265   Завершает вызов без значения
272 Если (bIsWorker && FactoryNode->IsA<UInterchangeSceneImportAssetFactoryNode>())
274   Вызывает FactoryNode->SetEnabled(false)
275   Завершает вызов без значения
278 Объявляет — FString SubPath;
279 Объявляет — bool bShouldDisableNode = false;
280 Объявляет — FSoftObjectPath CustomReferenceObject;
281 Объявляет — FString ResolvedPrimPath;
282 Вызывает UE::USDPregenPipeline::Private::ResolveTargetSubPath( FactoryNode, FactoryNodeUid, *BaseNodeContainer, *PregenCtx, Registry, SubPath, bShouldDisableNode, CustomReferenceObject, ResolvedPrimPath )
298 Если (!ResolvedPrimPath.IsEmpty())
300   Вызывает UE::Interchange::USD::SetPrimPath(*FactoryNode, ResolvedPrimPath)
305 Если (SubPath.IsEmpty())
307   Если (SceneSubPath.IsEmpty())
309     Объявляет — FString BaseName = FPaths::GetBaseFilename(SourceDatas[0]->GetFilename());
310     Объявляет — FString Timestamp = FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"));
311     Записывает в SceneSubPath значение FString::Printf(TEXT("scenes/%s_%s"), *BaseName, *Timestamp)
313   Записывает в SubPath значение SceneSubPath
314   Вызывает UE_LOGF(LogUSDPregenPipeline, Verbose, "Falling back to scenes folder for factory node '%ls': SubPath '%ls'", *FactoryNodeUid, *SubPath)
316 Вызывает FactoryNode->SetCustomSubPath(SubPath)
320 Если (bShouldDisableNode)
322   Вызывает FactoryNode->SetEnabled(false)
326 Если (CustomReferenceObject.IsValid())
328   Вызывает FactoryNode->SetCustomReferenceObject(CustomReferenceObject)
```

<a id="sym-350937"></a>

## UUSDPregenSettings::UUSDPregenSettings

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenSettings.cpp, строка 7 · function

```
UUSDPregenSettings::UUSDPregenSettings()
```

AST · строки 7–16

```
9 Записывает в ImportContentPath.Path значение TEXT("/Game")
11 Вызывает Pipelines.Add(FSoftObjectPath(TEXT("/USDPregen/Pipelines/USDPregenAssetsPipeline.USDPregenAssetsPipeline")))
12 Вызывает Pipelines.Add(FSoftObjectPath(TEXT("/USDPregen/Pipelines/USDPregenLevelPipeline.USDPregenLevelPipeline")))
13 Вызывает Pipelines.Add(FSoftObjectPath(TEXT("/USDPregen/Pipelines/USDPregenUSDPipeline.USDPregenUSDPipeline")))
14 Вызывает Pipelines.Add(FSoftObjectPath(TEXT("/Interchange/Pipelines/DefaultMaterialXPipeline.DefaultMaterialXPipeline")))
15 Вызывает Pipelines.Add(FSoftObjectPath(TEXT("/USDPregen/Pipelines/USDPregenPipeline.USDPregenPipeline")))
```

<a id="sym-350938"></a>

## UUSDPregenSettings::PostEditChangeProperty

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Private/USDPregenSettings.cpp, строка 19 · function

```
void UUSDPregenSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–24

```
21 Вызывает UDeveloperSettings::PostEditChangeProperty(PropertyChangedEvent)
23 Вызывает SaveConfig()
```

<a id="sym-350939"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenBlueprintLibrary.h, строка 11 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FUSDPregenOnImportDoneDynamic,const FPregenImportOptions &,ImportOptions,bool,bSuccess,const TArray<FString> &,SavedPackageFilePaths)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FUSDPregenOnImportDoneDynamic,const FPregenImportOptions &,ImportOptions,bool,bSuccess,const TArray<FString> &,SavedPackageFilePaths). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-350940"></a>

## UUSDPregenBlueprintLibrary::ImportFile

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenBlueprintLibrary.h, строка 57 · prototype

```
void UUSDPregenBlueprintLibrary::ImportFile(const FPregenImportOptions & ImportOptions,const FUSDPregenOnImportDoneDynamic & OnImportDone)
```

[Разбор связанной реализации](symbols-0351.md#sym-350909)

Комментарий исходника

```
Kicks off an asynchronous USD pregen import described by ImportOptions. If
bound, OnImportDone fires on the game thread once manifests have been
stored, optionally persisted, and (when ImportOptions.bAutoSavePackages is
true) imported asset packages have been saved to disk.

This wraps FUSDPregenInterchangeModule::ImportFile for Python and blueprint usage.
OnImportDone is optional.

=== Python usage ===
import unreal

import_options = unreal.PregenImportOptions()
import_options.source_file_path = '/abs/path/to/scene.usda'

# Plugin choice and discovery/storage options all live on the
# nested option structs. Leave any field empty for the default.
import_options.discovery_options.discovery_plugin_name = 'my_studio_discovery'
import_options.discovery_options.definition_prefix = 'Shot_42_'
import_options.discovery_options.initial_path = '/Root/Hero'
import_options.storage_options.storage_plugin_name = 'json_storage'
import_options.storage_options.package_sub_path_template = 'assets/${DEFINITION_NAME}/${PERMUTATION_ID}'

# Without callback (fire-and-forget):
unreal.USDPregenBlueprintLibrary.import_file(import_options, unreal.USDPregenOnImportDoneDynamic())

# With callback:
def on_done(completed_options, success, saved_paths):
print('Done!')

delegate = unreal.USDPregenOnImportDoneDynamic()
delegate.bind_callable(on_done)
unreal.USDPregenBlueprintLibrary.import_file(import_options, delegate)
```

<a id="sym-350941"></a>

## UUSDPregenContext::MakeAssetNodeUid

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenContext.h, строка 27 · prototype

```
FString UUSDPregenContext::MakeAssetNodeUid(const UE::FUsdPrim & Prim,const FString & Prefix=FString (),const FString & Suffix=FString ()) const
```

[Разбор связанной реализации](symbols-0351.md#sym-350911)

<a id="sym-350942"></a>

## FUSDPregenInterchangeModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenInterchangeModule.h, строка 66 · prototype

```
void FUSDPregenInterchangeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350923)

<a id="sym-350943"></a>

## FUSDPregenInterchangeModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenInterchangeModule.h, строка 67 · prototype

```
void FUSDPregenInterchangeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350924)

<a id="sym-350944"></a>

## FUSDPregenInterchangeModule::ImportFile

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenInterchangeModule.h, строка 80 · prototype

```
void FUSDPregenInterchangeModule::ImportFile(const FPregenImportOptions & ImportOptions,FOnImportDone OnImportDone=nullptr)
```

[Разбор связанной реализации](symbols-0351.md#sym-350925)

Комментарий исходника

```
Runs a full pregen import described by ImportOptions via Interchange.
Optionally fires OnImportDone when the async import completes.
```

<a id="sym-350945"></a>

## UUSDPregenPipeline::ExecutePipeline

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenPipeline.h, строка 20 · prototype

```
void UUSDPregenPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0351.md#sym-350935)

<a id="sym-350946"></a>

## UUSDPregenSettings::UUSDPregenSettings

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenSettings.h, строка 17 · prototype

```
UUSDPregenSettings::UUSDPregenSettings()
```

[Разбор связанной реализации](symbols-0351.md#sym-350937)

<a id="sym-350947"></a>

## UUSDPregenSettings::PostEditChangeProperty

Plugins/Experimental/USDPregen/Source/USDPregenInterchange/Public/USDPregenSettings.h, строка 52 · prototype

```
void UUSDPregenSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0351.md#sym-350938)

<a id="sym-350948"></a>

## UE::USDPregenInterchangeEditor::Private::OpenUsdFileDialog

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 24 · function

```
bool UE::USDPregenInterchangeEditor::Private::OpenUsdFileDialog(FString & OutSelectedFile)
```

AST · строки 24–67

```
26 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
27 Если (!DesktopPlatform)
29   Возвращает false
32 Объявляет — static FString LastDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT);
33 Объявляет — TArray<FString> OpenedFiles;
35 Объявляет — TArray<FString> TextExtensions;
36 Объявляет — TArray<FString> BinaryExtensions;
37 Вызывает UnrealUSDWrapper::GetNativeFileFormats(TextExtensions, BinaryExtensions)
39 Объявляет — TArray<FString> AllExtensions;
40 Вызывает AllExtensions.Append(TextExtensions)
41 Вызывает AllExtensions.Append(BinaryExtensions)
43 Объявляет — FString JoinedExtensions = FString::Join(AllExtensions, TEXT(";*."));
44 Объявляет — FString FileTypes = FString::Printf(TEXT("USD Files (*.%s)|*.%s"), *JoinedExtensions, *JoinedExtensions);
46 Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Select USD file for Pregen Import"), LastDirectory, TEXT(""), FileTypes, EFileDialogFlags::None, OpenedFiles );
56 Если (!bOpened || OpenedFiles.IsEmpty())
58   Возвращает false
63 Записывает в OutSelectedFile значение FPaths::ConvertRelativePathToFull(OpenedFiles[0])
64 Записывает в LastDirectory значение FPaths::GetPath(OutSelectedFile)
65 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, LastDirectory)
66 Возвращает true
```

<a id="sym-350949"></a>

## UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 69 · function

```
void UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast(const FString & SourceFilePath)
```

AST · строки 69–108

```
71 Объявляет — TSharedRef<TWeakPtr<SNotificationItem>> WeakNotificationHolder = MakeShared<TWeakPtr<SNotificationItem>>();
73 Объявляет — FNotificationInfo Info(LOCTEXT("PregenImportFailed", "Pregen Import Failure"));
74 Записывает в Info.SubText значение FText::Format( LOCTEXT("PregenImportFailedSubText", "There were issues when importing '{0}'"), FText::FromString(SourceFilePath) )
78 Записывает в Info.bFireAndForget значение false
79 Записывает в Info.HyperlinkText значение LOCTEXT("PregenImportFailedShowOutputLog", "Show Output Log")
80 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda( []() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); } )
86 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("PregenImportFailedDismiss", "Dismiss"), LOCTEXT("PregenImportFailedDismissTooltip", "Dismiss this notification"), FSimpleDelegate::CreateLambda( [WeakNotificationHolder]() { if (TSharedPtr<SNotificationItem> Item = WeakNotificationHolder->Pin()) { Item->SetCompletionState(SNotificationItem::CS_None); Item->ExpireAndFadeout(); } } ), SNotificationItem::CS_Fail ))
102 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
103 Если (Notification.IsValid())
105   Записывает в *WeakNotificationHolder значение Notification
106   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-350950"></a>

## UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast::__anon5e6470d70102

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 82 · function

```
UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast::__anon5e6470d70102()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-350951"></a>

## UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast::__anon5e6470d70202

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 91 · function

```
UE::USDPregenInterchangeEditor::Private::ShowPregenImportFailedToast::__anon5e6470d70202()
```

Лямбда AST · строки 91–97

```
90 Захват лямбды — [WeakNotificationHolder]
92 Если (TSharedPtr<SNotificationItem> Item = WeakNotificationHolder->Pin())
94   Вызывает Item->SetCompletionState(SNotificationItem::CS_None)
95   Вызывает Item->ExpireAndFadeout()
```

<a id="sym-350952"></a>

## UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 110 · function

```
void UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked()
```

AST · строки 110–133

```
112 Объявляет — FString SelectedFile;
113 Если (!OpenUsdFileDialog(SelectedFile))
115   Завершает вызов без значения
118 Объявляет — FPregenImportOptions ImportOptions;
119 Записывает в ImportOptions.SourceFilePath значение SelectedFile
120 Записывает в ImportOptions.bAutomated значение false
121 Записывает в ImportOptions.bAutoSavePackages значение false
123 Вызывает FUSDPregenInterchangeModule::ImportFile( ImportOptions, [](const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>&) { if (!bSuccess) { ShowPregenImportFailedToast(CompletedOptions.SourceFilePath); } } )
```

<a id="sym-350953"></a>

## UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked::__anon5e6470d70302

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 126 · function

```
UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked::__anon5e6470d70302(const FPregenImportOptions& CompletedOptions, bool bSuccess, const TArray<FString>&)
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — []
127 Если (!bSuccess)
129   Вызывает ShowPregenImportFailedToast(CompletedOptions.SourceFilePath)
```

<a id="sym-350954"></a>

## FUSDPregenInterchangeEditorModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 136 · function

```
void FUSDPregenInterchangeEditorModule::StartupModule()
```

AST · строки 136–165

```
138 Объявляет — auto RegisterItems = []() { if (!IsRunningCommandlet() && UToolMenus::IsToolMenuUIEnabled()) { UToolMenu* ContentMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AddQuickMenu"); check(ContentMenu); FToolMenuSection& Section = ContentMenu->FindOrAddSection("ImportAssets"); Section.InitSection("ImportAssets", LOCTEXT("ImportAssets_Label", "Import Assets"), FToolMenuInsert()); Section.AddMenuEntry( TEXT("ImportPregen"), LOCTEXT("ImportPregenText", "USD Pregen Import"), LOCTEXT("ImportPregenTooltip", "Perform an import using the USD Pregen plugin via USD Interchange"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.USDStage"), FUIAction(FExecuteAction::CreateLambda(&UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked)) ); } };
157 Если (GEngine)
159   Вызывает RegisterItems()
161 Иначе
163   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
```

<a id="sym-350955"></a>

## FUSDPregenInterchangeEditorModule::StartupModule::__anon5e6470d70402

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 139 · function

```
FUSDPregenInterchangeEditorModule::StartupModule::__anon5e6470d70402()
```

Лямбда AST · строки 139–155

```
138 Захват лямбды — []
140 Если (!IsRunningCommandlet() && UToolMenus::IsToolMenuUIEnabled())
142   Объявляет — UToolMenu* ContentMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AddQuickMenu");
143   Вызывает check(ContentMenu)
145   Объявляет — FToolMenuSection& Section = ContentMenu->FindOrAddSection("ImportAssets");
146   Вызывает Section.InitSection("ImportAssets", LOCTEXT("ImportAssets_Label", "Import Assets"), FToolMenuInsert())
147   Вызывает Section.AddMenuEntry( TEXT("ImportPregen"), LOCTEXT("ImportPregenText", "USD Pregen Import"), LOCTEXT("ImportPregenTooltip", "Perform an import using the USD Pregen plugin via USD Interchange"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.USDStage"), FUIAction(FExecuteAction::CreateLambda(&UE::USDPregenInterchangeEditor::Private::OnPregenImportClicked)) )
```

<a id="sym-350956"></a>

## FUSDPregenInterchangeEditorModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Private/USDPregenInterchangeEditorModule.cpp, строка 167 · function

```
void FUSDPregenInterchangeEditorModule::ShutdownModule()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-350957"></a>

## FUSDPregenInterchangeEditorModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Public/USDPregenInterchangeEditorModule.h, строка 10 · prototype

```
void FUSDPregenInterchangeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350954)

<a id="sym-350958"></a>

## FUSDPregenInterchangeEditorModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenInterchangeEditor/Public/USDPregenInterchangeEditorModule.h, строка 11 · prototype

```
void FUSDPregenInterchangeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0351.md#sym-350956)

<a id="sym-350959"></a>

## FUSDPregenPyModule::StartupModule

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/USDPregenPyModule.cpp, строка 9 · function

```
void FUSDPregenPyModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-350960"></a>

## FUSDPregenPyModule::ShutdownModule

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/USDPregenPyModule.cpp, строка 14 · function

```
void FUSDPregenPyModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-350961"></a>

## _DefinitionRegistryTestHelper::reset

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapAssetDefinitionRegistry.cpp, строка 23 · function

```
void _DefinitionRegistryTestHelper::reset()
```

AST · строки 23–25

```
24 Вызывает AssetDefinitionRegistry::GetInstance()._entries.clear()
```

<a id="sym-350962"></a>

## wrapAssetDefinitionRegistry

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapAssetDefinitionRegistry.cpp, строка 30 · function

```
PREGEN_NAMESPACE_CLOSE_SCOPE void wrapAssetDefinitionRegistry()
```

AST · строки 30–50

```
32 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
34 Операция — using This = AssetDefinitionRegistry;
35 Операция — using ThisPtr = pxr::TfWeakPtr<AssetDefinitionRegistry>;
37 Операция — using RefPolicy = py::return_value_policy<py::reference_existing_object>;
39 Вызывает py::class_<This, ThisPtr, py::noncopyable>("AssetDefinitionRegistry", py::no_init) .def(pxr::TfPySingleton()) .def("AddDefinition", &This::AddDefinition, RefPolicy(), "Returns a valid ExtAssetDefinition or None") .def("GetDefinition", &This::GetDefinition, RefPolicy(), "Returns a valid ExtAssetDefinition or None") .def("GetAllDefinitions", &This::GetAllDefinitions, py::return_value_policy<pxr::TfPySequenceToList>())
49 Вызывает py::def("_reset_definition_registry", &_DefinitionRegistryTestHelper::reset)
```

<a id="sym-350963"></a>

## __anon9db14eed0111::_Options_setattr

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryOptions.cpp, строка 24 · function

```
void __anon9db14eed0111::_Options_setattr(py::object obj,py::str name,py::object value)
```

AST · строки 24–56

```
28 Объявляет — static const std::set<std::string> fieldNames { "discoveryMode", "discoveryPluginName", "definitionPrefix", "initialPath", "purposes", "excludeVariantSets", "assetIdentifierFallback", "assetVersionFallback", "traversalPredicate" };
41 Объявляет — const std::string nameStr = py::extract<std::string>(name);
43 Если (fieldNames.count(nameStr))
46   Объявляет — py::object object_type(py::handle<>(py::borrowed((PyObject*)&PyBaseObject_Type)));
47   Объявляет — py::object base_setattr = object_type.attr("__setattr__");
48   Вызывает base_setattr(obj, name, value)
50 Иначе
52   Вызывает PyErr_SetString(PyExc_AttributeError, ("Unknown attribute: " + nameStr).c_str())
54   Вызывает py::throw_error_already_set()
```

<a id="sym-350964"></a>

## wrapDiscoveryOptions

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryOptions.cpp, строка 60 · function

```
void wrapDiscoveryOptions()
```

AST · строки 60–106

```
62 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
64 Вызывает pxr::TfPyWrapEnum<DiscoveryMode>()
65 Вызывает pxr::TfPyWrapEnum<IdentifierFallbackMode>()
66 Вызывает pxr::TfPyWrapEnum<VersionFallbackMode>()
68 Операция — typedef DiscoveryOptions This;
70 Вызывает py::class_<This>("DiscoveryOptions") .def(py::init<>()) .def_readwrite("discoveryMode", &This::discoveryMode) .def_readwrite("discoveryPluginName", &This::discoveryPluginName) .def_readwrite("definitionPrefix", &This::definitionPrefix) .def_readwrite("purposes", &This::purposes) .def_readwrite("excludeVariantSets", &This::excludeVariantSets) .def_readwrite("initialPath", &This::initialPath) .def_readwrite("assetIdentifierFallback", &This::assetIdentifierFallback) .def_readwrite("assetVersionFallback", &This::assetVersionFallback) .def_readwrite("traversalPredicate", &This::traversalPredicate) .def("__repr__", &This::DumpToString) .def("__setattr__", &_Options_setattr) .def(py::self == py::self) .def(py::self != py::self)
```

<a id="sym-350965"></a>

## __anona99534900111::DiscoveryPluginWrapper::DiscoveryPluginWrapper

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 57 · function

```
__anona99534900111::DiscoveryPluginWrapper::DiscoveryPluginWrapper(const DiscoveryOptions & options)
```

AST · строки 57–60

```
58 Инициализирует — : DiscoveryPlugin(options)
59 Пустое тело функции.
```

<a id="sym-350966"></a>

## __anona99534900111::DiscoveryPluginWrapper::~DiscoveryPluginWrapper

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 62 · prototype

```
__anona99534900111::DiscoveryPluginWrapper::~DiscoveryPluginWrapper()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-350967"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_Initialize

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 68 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::default_Initialize(const pxr::UsdStageRefPtr & stage)
```

Возвращает результат Base::Initialize с аргументами stage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Base::Initialize(stage)
```

<a id="sym-350968"></a>

## __anona99534900111::DiscoveryPluginWrapper::Initialize

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 74 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::Initialize(const pxr::UsdStageRefPtr & stage)
```

Возвращает результат CallPythonOverride с аргументами this, "Initialize", // Default implementation &This::default_Initialize, // Args stage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–85

```
76 Возвращает CallPythonOverride(this, "Initialize", // Default implementation &This::default_Initialize, // Args stage)
```

<a id="sym-350969"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 91 · function

```
pxr::SdfPath __anona99534900111::DiscoveryPluginWrapper::default_GetInitialPath() const
```

Возвращает результат Base::GetInitialPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Base::GetInitialPath()
```

<a id="sym-350970"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetInitialPath

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 97 · function

```
pxr::SdfPath __anona99534900111::DiscoveryPluginWrapper::GetInitialPath() const
```

AST · строки 97–115

```
99 Возвращает CallPythonOverrideWithResultHandler(this, "GetInitialPath", // Default implementation &This::default_GetInitialPath, // Python -> C++ result handler [&](py::object result) -> pxr::SdfPath { if (result.is_none()) { return {}; } return py::extract<pxr::SdfPath>(result)(); })
```

<a id="sym-350971"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetInitialPath::__anona99534900202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 108 · function

```
pxr::SdfPath __anona99534900111::DiscoveryPluginWrapper::GetInitialPath::__anona99534900202(py::object result)
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [&]
109 Если (result.is_none())
111   Возвращает {}
113 Возвращает py::extract<pxr::SdfPath>(result)()
```

<a id="sym-350972"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 121 · function

```
ExtAssetDefinition __anona99534900111::DiscoveryPluginWrapper::default_CreateRootDefinition(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::CreateRootDefinition с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Base::CreateRootDefinition(prim)
```

<a id="sym-350973"></a>

## __anona99534900111::DiscoveryPluginWrapper::CreateRootDefinition

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 127 · function

```
ExtAssetDefinition __anona99534900111::DiscoveryPluginWrapper::CreateRootDefinition(const pxr::UsdPrim & prim) const
```

AST · строки 127–148

```
129 Возвращает CallPythonOverrideWithResultHandler(this, "CreateRootDefinition", // Default implementation &This::default_CreateRootDefinition, // Python -> C++ result handler [&](py::object result) -> ExtAssetDefinition { if (result.is_none()) { return {}; } return py::extract<ExtAssetDefinition>(result)(); }, // Args prim)
```

<a id="sym-350974"></a>

## __anona99534900111::DiscoveryPluginWrapper::CreateRootDefinition::__anona99534900302

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 138 · function

```
ExtAssetDefinition __anona99534900111::DiscoveryPluginWrapper::CreateRootDefinition::__anona99534900302(py::object result)
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [&]
139 Если (result.is_none())
141   Возвращает {}
143 Возвращает py::extract<ExtAssetDefinition>(result)()
```

<a id="sym-350975"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_IsAsset

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 154 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::default_IsAsset(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::IsAsset с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Base::IsAsset(prim)
```

<a id="sym-350976"></a>

## __anona99534900111::DiscoveryPluginWrapper::IsAsset

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 160 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::IsAsset(const pxr::UsdPrim & prim) const
```

Возвращает результат CallPythonOverride с аргументами this, "IsAsset", // Default implementation &This::default_IsAsset, // Args prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–171

```
162 Возвращает CallPythonOverride(this, "IsAsset", // Default implementation &This::default_IsAsset, // Args prim)
```

<a id="sym-350977"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 177 · function

```
ExtAssetDefinition __anona99534900111::DiscoveryPluginWrapper::default_GetAssetDefinition(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::GetAssetDefinition с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Base::GetAssetDefinition(prim)
```

<a id="sym-350978"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 183 · function

```
ExtAssetDefinition __anona99534900111::DiscoveryPluginWrapper::GetAssetDefinition(const pxr::UsdPrim & prim) const
```

Возвращает результат CallPythonOverride с аргументами this, "GetAssetDefinition", // Default implementation &This::default_GetAssetDefinition, // Args prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–194

```
185 Возвращает CallPythonOverride(this, "GetAssetDefinition", // Default implementation &This::default_GetAssetDefinition, // Args prim)
```

<a id="sym-350979"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetCurrentPrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 200 · function

```
PrimPermutation __anona99534900111::DiscoveryPluginWrapper::default_GetCurrentPrimPermutation(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::GetCurrentPrimPermutation с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Base::GetCurrentPrimPermutation(prim)
```

<a id="sym-350980"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetCurrentPrimPermutation

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 206 · function

```
PrimPermutation __anona99534900111::DiscoveryPluginWrapper::GetCurrentPrimPermutation(const pxr::UsdPrim & prim) const
```

AST · строки 206–227

```
208 Возвращает CallPythonOverrideWithResultHandler(this, "GetCurrentPrimPermutation", // Default implementation &This::default_GetCurrentPrimPermutation, // Python -> C++ result handler [&](py::object result) -> PrimPermutation { if (result.is_none()) { return {}; } return py::extract<PrimPermutation>(result)(); }, // Args prim)
```

<a id="sym-350981"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetCurrentPrimPermutation::__anona99534900402

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 217 · function

```
PrimPermutation __anona99534900111::DiscoveryPluginWrapper::GetCurrentPrimPermutation::__anona99534900402(py::object result)
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [&]
218 Если (result.is_none())
220   Возвращает {}
222 Возвращает py::extract<PrimPermutation>(result)()
```

<a id="sym-350982"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 233 · function

```
std::vector<PrimPermutation> __anona99534900111::DiscoveryPluginWrapper::default_GetPrimPermutations(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::GetPrimPermutations с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Base::GetPrimPermutations(prim)
```

<a id="sym-350983"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetPrimPermutations

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 239 · function

```
std::vector<PrimPermutation> __anona99534900111::DiscoveryPluginWrapper::GetPrimPermutations(const pxr::UsdPrim & prim) const
```

AST · строки 239–261

```
241 Возвращает CallPythonOverrideWithResultHandler(this, "GetPrimPermutations", // Default implementation &This::default_GetPrimPermutations, // Python -> C++ result handler [&](py::object result) -> std::vector<PrimPermutation> { if (result.is_none()) { return {}; } return py::extract<std::vector<PrimPermutation>>(result)(); }, // Args prim)
```

<a id="sym-350984"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetPrimPermutations::__anona99534900502

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 250 · function

```
std::vector<PrimPermutation> __anona99534900111::DiscoveryPluginWrapper::GetPrimPermutations::__anona99534900502(py::object result)
```

Лямбда AST · строки 250–257

```
249 Захват лямбды — [&]
251 Если (result.is_none())
253   Возвращает {}
256 Возвращает py::extract<std::vector<PrimPermutation>>(result)()
```

<a id="sym-350985"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_PrunePrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 267 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::default_PrunePrim(const pxr::UsdPrim & prim) const
```

Возвращает результат Base::PrunePrim с аргументами prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает Base::PrunePrim(prim)
```

<a id="sym-350986"></a>

## __anona99534900111::DiscoveryPluginWrapper::PrunePrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 273 · function

```
bool __anona99534900111::DiscoveryPluginWrapper::PrunePrim(const pxr::UsdPrim & prim) const
```

Возвращает результат CallPythonOverride с аргументами this, "PrunePrim", // Default implementation &This::default_PrunePrim, // Args prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–284

```
275 Возвращает CallPythonOverride(this, "PrunePrim", // Default implementation &This::default_PrunePrim, // Args prim)
```

<a id="sym-350987"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetContentCategoryForPrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 290 · function

```
pxr::TfToken __anona99534900111::DiscoveryPluginWrapper::default_GetContentCategoryForPrim(const pxr::UsdPrim & prim,const ExtAssetDefinition * defn) const
```

Возвращает результат Base::GetContentCategoryForPrim с аргументами prim, defn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–295

```
294 Возвращает Base::GetContentCategoryForPrim(prim, defn)
```

<a id="sym-350988"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetContentCategoryForPrim

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 298 · function

```
pxr::TfToken __anona99534900111::DiscoveryPluginWrapper::GetContentCategoryForPrim(const pxr::UsdPrim & prim,const ExtAssetDefinition * defn) const
```

Возвращает результат CallPythonOverride с аргументами this, "GetContentCategoryForPrim", // Default implementation &This::default_GetContentCategoryForPrim, // Args prim, defn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–312

```
302 Возвращает CallPythonOverride(this, "GetContentCategoryForPrim", // Default implementation &This::default_GetContentCategoryForPrim, // Args prim, defn)
```

<a id="sym-350989"></a>

## __anona99534900111::DiscoveryPluginWrapper::default_GetOverrideCandidatePrimPaths

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 318 · function

```
std::optional<pxr::SdfPathSet> __anona99534900111::DiscoveryPluginWrapper::default_GetOverrideCandidatePrimPaths(const pxr::UsdPrim & assetPrim,const ExtAssetDefinition * defn) const
```

Возвращает результат Base::GetOverrideCandidatePrimPaths с аргументами assetPrim, defn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–323

```
322 Возвращает Base::GetOverrideCandidatePrimPaths(assetPrim, defn)
```

<a id="sym-350990"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetOverrideCandidatePrimPaths

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 326 · function

```
std::optional<pxr::SdfPathSet> __anona99534900111::DiscoveryPluginWrapper::GetOverrideCandidatePrimPaths(const pxr::UsdPrim & assetPrim,const ExtAssetDefinition * defn) const
```

AST · строки 326–354

```
330 Возвращает CallPythonOverrideWithResultHandler(this, "GetOverrideCandidatePrimPaths", // Default implementation &This::default_GetOverrideCandidatePrimPaths, // Return handler [&](py::object result) -> std::optional<pxr::SdfPathSet> { if (result.is_none()) { return std::nullopt; } pxr::SdfPathSet ret; py::stl_input_iterator<pxr::SdfPath> begin(result), end; ret.insert(begin, end); return ret; }, // Args assetPrim, defn)
```

<a id="sym-350991"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetOverrideCandidatePrimPaths::__anona99534900602

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 339 · function

```
std::optional<pxr::SdfPathSet> __anona99534900111::DiscoveryPluginWrapper::GetOverrideCandidatePrimPaths::__anona99534900602(py::object result)
```

Лямбда AST · строки 339–349

```
338 Захват лямбды — [&]
340 Если (result.is_none())
342   Возвращает std::nullopt
345 Объявляет — pxr::SdfPathSet ret;
346 Объявляет — py::stl_input_iterator<pxr::SdfPath> begin(result), end;
347 Вызывает ret.insert(begin, end)
348 Возвращает ret
```

<a id="sym-350992"></a>

## __anona99534900111::DiscoveryPluginWrapper::GetOverride

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 360 · function

```
py::override __anona99534900111::DiscoveryPluginWrapper::GetOverride(const char * functionName) const
```

Возвращает результат this->get_override с аргументами functionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает this->get_override(functionName)
```

<a id="sym-350993"></a>

## __anona99534900111::DiscoveryPluginWrapper::Construct

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 366 · function

```
DiscoveryPluginWrapper * __anona99534900111::DiscoveryPluginWrapper::Construct(uintptr_t wrapper)
```

AST · строки 366–369

```
368 Возвращает reinterpret_cast<DiscoveryPluginWrapper*>(wrapper)
```

<a id="sym-350994"></a>

## __anona99534900111::DiscoveryPluginWrapper::Register

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 372 · function

```
void __anona99534900111::DiscoveryPluginWrapper::Register(py::object cls,const std::string & pluginName)
```

AST · строки 372–396

```
380 Объявляет — py::object module = py::import("UsdPregen");
381 Объявляет — py::object discoveryPluginClass = module.attr("DiscoveryPlugin");
383 Если (cls.ptr() == discoveryPluginClass.ptr())
385   Вызывает TF_CODING_ERROR( "Cannot register DiscoveryPlugin base class directly. " "Register a Python subclass instead." )
389   Завершает вызов без значения
392 Если (Registry::FactoryFn fn = FactoryHelper::MakeFactory(cls))
394   Вызывает Registry::GetInstance().RegisterFactory(pluginName, fn)
```

<a id="sym-350995"></a>

## __anona99534900111::DiscoveryPluginWrapper::Create

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 399 · function

```
py::object __anona99534900111::DiscoveryPluginWrapper::Create(const DiscoveryOptions & options)
```

AST · строки 399–405

```
401 Объявляет — DiscoveryPluginRefPtr discovery = Registry::GetInstance().Create(options);
403 Возвращает internal::py:: CreatePythonPluginObject<DiscoveryPluginWrapper>(discovery)
```

<a id="sym-350996"></a>

## __anona99534900111::_BaseInitialize

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 434 · function

```
bool __anona99534900111::_BaseInitialize(DiscoveryPlugin & plugin,py::object pyStage)
```

AST · строки 434–440

```
436 Объявляет — pxr::TfPyLock lock;
437 Объявляет — pxr::UsdStage* stage = py::extract<pxr::UsdStage*>(pyStage)();
438 Объявляет — pxr::UsdStageRefPtr stageRef(stage);
439 Возвращает plugin.DiscoveryPlugin::Initialize(stageRef)
```

<a id="sym-350997"></a>

## wrapDiscoveryPlugin

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapDiscoveryPlugin.cpp, строка 454 · function

```
void wrapDiscoveryPlugin()
```

AST с фрагментами · строки 454–537

```
456 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
458 Операция — using This = DiscoveryPlugin;
459 Операция — using Wrapper = DiscoveryPluginWrapper;
461 Вызывает py::register_ptr_to_python<DiscoveryPluginRefPtr>()
463 Объявляет — py::object cls = py::class_<Wrapper, py::noncopyable> ("DiscoveryPlugin", py::no_init) .def("__init__", py::make_constructor(&Wrapper::Construct)) .def("Initialize", &_BaseInitialize, (py::arg("stage"))) .def("GetInitialPath", &This::GetInitialPath, &Wrapper::default_GetInitialPath) .def("IsAsset", &This::IsAsset, &Wrapper::default_IsAsset, (py::arg("prim"))) .def("GetAssetDefinition", &This::GetAssetDefinition, &Wrapper::default_GetAssetDefinition, (py::arg("prim"))) .def("CreateRootDefinition", &This::CreateRootDefinition, &Wrapper::default_CreateRootDefinition, (py::arg("prim"))) .def("GetPrimPermutations", &This::GetPrimPermutations, &Wrapper::default_GetPrimPermutations, py::return_value_policy<pxr::TfPySequenceToList>(), (py::arg("prim"))) .def("GetCurrentPrimPermutation", &This::GetCurrentPrimPermutation, &Wrapper::default_GetCurrentPrimPermutation, (py::arg("prim"))) .def("PrunePrim", &This::PrunePrim, &Wrapper::default_PrunePrim, (py::arg("prim"))) .def("GetContentCategoryForPrim", &This::GetContentCategoryForPrim, &Wrapper::default_GetContentCategoryForPrim, (py::arg("prim"), py::arg("defn"))) .def("GetOverrideCandidatePrimPaths", &This::GetOverrideCandidatePrimPaths, &Wrapper::default_GetOverrideCandidatePrimPaths, (py::arg("assetPrim"), py::arg("defn"))) .def("GetOptions", &This::GetOptions, py::return_internal_reference<>()) .def("Register", &Wrapper::Register) .staticmethod("Register") .def("Create", &Wrapper::Create) .staticmethod("Create") ;
529 Объявляет — py::object tokensClass = py::class_<TokensNamespace>("Tokens", py::no_init)
531 Вызывает WRAP_TOKEN(reservedMetadataPrefix)
532 Вызывает WRAP_TOKEN(definitionPrefix)
533 Вызывает WRAP_TOKEN(initialPrim)
536 Записывает в cls.attr("Tokens") значение tokensClass
```

<a id="sym-350998"></a>

## wrapExtAssetDefinition

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 17 · function

```
PREGEN_NAMESPACE_USING_DIRECTIVE void wrapExtAssetDefinition()
```

AST с фрагментами · строки 17–128

```
19 Операция — namespace py = PXR_BOOST_PYTHON_NAMESPACE;
21 Операция — typedef ExtAssetDefinition This;
23 Вызывает py::class_<This> ("ExtAssetDefinition") .def(py::init<>()) .def(py::init<const std::string&, const std::string&, const pxr::SdfAssetPath&>( (py::arg("name"), py::arg("version"), py::arg("identifier")))) .def(py::init<const std::string&, const std::string&, const pxr::SdfAssetPath&, const std::string&>( (py::arg("name"), py::arg("version"), py::arg("identifier"), py::arg("customUniqueId")))) .def(py::init<const std::string&, const std::string&, const pxr::SdfAssetPath&, const pxr::VtDictionary&>( (py::arg("name"), py::arg("version"), py::arg("identifier"), py::arg("metadata")))) .def(py::init<const std::string&, const std::string&, const pxr::SdfAssetPath&, const std::string&, const pxr::VtDictionary&>( (py::arg("name"), py::arg("version"), py::arg("identifier"), py::arg("customUniqueId"), py::arg("metadata")))) .def("GetName", +[](const This& defn) -> std::string { return defn.GetName(); }) .def("GetVersion", +[](const This& defn) -> std::string { return defn.GetVersion(); }) .def("GetIdentifier", +[](const This& defn) -> pxr::SdfAssetPath { return defn.GetIdentifier(); }) .def("GetUniqueId", +[](const This& defn) -> std::string { return defn.GetUniqueId(); }) .def("GetMetadata", +[](const This& defn) -> py::object { const auto& metadata = defn.GetMetadata(); return metadata ? py::object(*metadata) : py::object(); }) .def("HasCustomUniqueId", &This::HasCustomUniqueId) .def("HasMetadata", &This::HasMetadata) .def("IsValid", +[](const This& defn) -> bool { return defn.IsValid(); }) .def("HasSameFields", &This::HasSameFields) .staticmethod("HasSameFields") .def("__bool__", &This::operator bool) .def("__repr__", +[](const This& defn) -> std::string { std::string reason; if (defn.IsValid(&reason)) { return pxr::TfStringPrintf( "ExtAssetDefinition(name='%s', version='%s', identifier'%s', uniqueId='%s')" , defn.GetName().c_str() , defn.GetVersion().c_str() , defn.GetIdentifier().GetAuthoredPath().c_str() , defn.GetUniqueId().c_str() ); } return pxr::TfStringPrintf("invalid definition - %s", reason.c_str()); }) .def("__hash__", +[](const This & defn) -> std::size_t { return std::hash<std::string>{}(defn.GetUniqueId()); }) .def(py::self == py::self) .def(py::self != py::self)
122 Операция — using Vec = std::vector<const ExtAssetDefinition*>;
123 Вызывает py::to_python_converter<Vec, pxr::TfPySequenceToPython<Vec>>()
124 Вызывает pxr::TfPyContainerConversions::from_python_sequence< std::vector<const ExtAssetDefinition*>, pxr::TfPyContainerConversions:: variable_capacity_all_items_convertible_policy >()
```

<a id="sym-350999"></a>

## wrapExtAssetDefinition::__anonf9e153a30102

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 64 · function

```
std::string wrapExtAssetDefinition::__anonf9e153a30102(const This& defn)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Возвращает defn.GetName()
```

<a id="sym-351000"></a>

## wrapExtAssetDefinition::__anonf9e153a30202

Plugins/Experimental/USDPregen/Source/USDPregenPy/Private/wrapExtAssetDefinition.cpp, строка 68 · function

```
std::string wrapExtAssetDefinition::__anonf9e153a30202(const This& defn)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — []
69 Возвращает defn.GetVersion()
```

