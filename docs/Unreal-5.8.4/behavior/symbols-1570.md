# Записи 1569001–1570000

[По модулям](README.md) · [Предыдущий том](symbols-1569.md) · [Следующий том](symbols-1571.md)

<a id="sym-1569001"></a>

## FSlateInvalidationRoot::GetFastPathWidgetList

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 170 · function

```
FSlateInvalidationWidgetList & FSlateInvalidationRoot::GetFastPathWidgetList()
```

Границы Ctags · строки 170–170

```
170 Возвращает *FastWidgetPathList
```

<a id="sym-1569002"></a>

## FSlateInvalidationRoot::HandleInvalidateAllWidgets

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 171 · prototype

```
void FSlateInvalidationRoot::HandleInvalidateAllWidgets(bool bClearResourcesImmediately)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565882)

<a id="sym-1569003"></a>

## FSlateInvalidationRoot::PaintFastPath

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 173 · prototype

```
bool FSlateInvalidationRoot::PaintFastPath(const FSlateInvalidationContext & Context)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565861)

<a id="sym-1569004"></a>

## FSlateInvalidationRoot::PaintFastPath_UpdateNextWidget

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 174 · prototype

```
bool FSlateInvalidationRoot::PaintFastPath_UpdateNextWidget(const FSlateInvalidationContext & Context,UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPathContext)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565860)

<a id="sym-1569005"></a>

## FSlateInvalidationRoot::PaintFastPath_FixupLayerId

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 175 · prototype

```
void FSlateInvalidationRoot::PaintFastPath_FixupLayerId(UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPathContext,const FWidgetProxy & InvalidationWidget,const int32 NewOutgoingLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565859)

<a id="sym-1569006"></a>

## FSlateInvalidationRoot::PaintFastPath_FixupParentLayerId

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 176 · prototype

```
void FSlateInvalidationRoot::PaintFastPath_FixupParentLayerId(UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPathContext,const FWidgetProxy & InvalidationWidget,const int32 NewOutgoingLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565858)

<a id="sym-1569007"></a>

## FSlateInvalidationRoot::PaintFastPath_AddUniqueSortedToFinalUpdateList

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 177 · prototype

```
void FSlateInvalidationRoot::PaintFastPath_AddUniqueSortedToFinalUpdateList(const FSlateInvalidationWidgetIndex InvalidationWidgetIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565851)

<a id="sym-1569008"></a>

## FSlateInvalidationRoot::InvalidateWidget

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 180 · prototype

```
void FSlateInvalidationRoot::InvalidateWidget(FWidgetProxy & Proxy,EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565846)

Комментарий исходника

```
Call when an invalidation occurred.
```

<a id="sym-1569009"></a>

## FSlateInvalidationRoot::BuildFastPathWidgetList

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 182 · prototype

```
void FSlateInvalidationRoot::BuildFastPathWidgetList(const TSharedRef<SWidget> & RootWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565865)

<a id="sym-1569010"></a>

## FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 183 · prototype

```
void FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry(UE::Slate::FDeprecateVector2DParameter WindowToDesktopTransform)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565863)

<a id="sym-1569011"></a>

## FSlateInvalidationRoot::ProcessPreUpdate

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 186 · prototype

```
void FSlateInvalidationRoot::ProcessPreUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565866)

Комментарий исходника

```
Update child order and slate attribute registration
```

<a id="sym-1569012"></a>

## FSlateInvalidationRoot::ProcessAttributeUpdate

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 188 · prototype

```
void FSlateInvalidationRoot::ProcessAttributeUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565875)

Комментарий исходника

```
Slate attribute update
```

<a id="sym-1569013"></a>

## FSlateInvalidationRoot::ProcessPrepassUpdate

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 190 · prototype

```
void FSlateInvalidationRoot::ProcessPrepassUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565876)

Комментарий исходника

```
Call Slate Prepass.
```

<a id="sym-1569014"></a>

## FSlateInvalidationRoot::ProcessPostUpdate

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 192 · prototype

```
bool FSlateInvalidationRoot::ProcessPostUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565877)

Комментарий исходника

```
Update paint, tick, timers
```

<a id="sym-1569015"></a>

## FSlateInvalidationRootHandle::FSlateInvalidationRootHandle

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 12 · prototype

```
FSlateInvalidationRootHandle::FSlateInvalidationRootHandle()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565911)

<a id="sym-1569016"></a>

## FSlateInvalidationRootHandle::FSlateInvalidationRootHandle

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 13 · prototype

```
FSlateInvalidationRootHandle::FSlateInvalidationRootHandle(int32 UniqueId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565912)

<a id="sym-1569017"></a>

## FSlateInvalidationRootHandle::GetUniqueId

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 15 · function

```
int32 FSlateInvalidationRootHandle::GetUniqueId() const
```

AST · строки 15–18

```
17 Возвращает UniqueId
```

<a id="sym-1569018"></a>

## FSlateInvalidationRootHandle::IsStale

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 21 · function

```
bool FSlateInvalidationRootHandle::IsStale() const
```

AST · строки 21–24

```
23 Возвращает InvalidationRoot != nullptr && GetInvalidationRoot() == nullptr
```

<a id="sym-1569019"></a>

## FSlateInvalidationRootHandle::GetInvalidationRoot

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 26 · prototype

```
FSlateInvalidationRoot * FSlateInvalidationRootHandle::GetInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565913)

<a id="sym-1569020"></a>

## FSlateInvalidationRootHandle::Advanced_GetInvalidationRootNoCheck

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 28 · function

```
FSlateInvalidationRoot * FSlateInvalidationRootHandle::Advanced_GetInvalidationRootNoCheck() const
```

AST · строки 28–31

```
30 Возвращает InvalidationRoot
```

<a id="sym-1569021"></a>

## FSlateInvalidationRootHandle::operator ==

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRootHandle.h, строка 33 · function

```
bool FSlateInvalidationRootHandle::operator ==(const FSlateInvalidationRootHandle & Other) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда Other.UniqueId.

AST · строки 33–36

```
35 Возвращает UniqueId == Other.UniqueId
```

<a id="sym-1569022"></a>

## FSlateInvalidationWidgetIndex::operator ==

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetIndex.h, строка 19 · function

```
bool FSlateInvalidationWidgetIndex::operator ==(FSlateInvalidationWidgetIndex Other) const
```

AST · строки 19–19

```
19 Возвращает ArrayIndex == Other.ArrayIndex && ElementIndex == Other.ElementIndex
```

<a id="sym-1569023"></a>

## FSlateInvalidationWidgetIndex::operator !=

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetIndex.h, строка 20 · function

```
bool FSlateInvalidationWidgetIndex::operator !=(FSlateInvalidationWidgetIndex Other) const
```

AST · строки 20–20

```
20 Возвращает ArrayIndex != Other.ArrayIndex || ElementIndex != Other.ElementIndex
```

<a id="sym-1569024"></a>

## FSlateInvalidationWidgetIndex::ToString

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetIndex.h, строка 21 · function

```
FString FSlateInvalidationWidgetIndex::ToString() const
```

AST · строки 21–21

```
21 Возвращает FString::Printf(TEXT("{%d, %d}"), ArrayIndex, ElementIndex)
```

<a id="sym-1569025"></a>

## FSlateInvalidationWidgetIndex::FSlateInvalidationWidgetIndex

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetIndex.h, строка 26 · function

```
FSlateInvalidationWidgetIndex::FSlateInvalidationWidgetIndex(IndexType InArray,IndexType InElement)
```

AST · строки 26–26

```
26 Инициализирует — : ArrayIndex(InArray), ElementIndex(InElement)
26 Пустое тело функции.
```

<a id="sym-1569026"></a>

## FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 20 · function

```
FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder(uint32 InOrder)
```

AST · строки 20–20

```
20 Инициализирует — : Order(InOrder)
20 Пустое тело функции.
```

<a id="sym-1569027"></a>

## FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 23 · prototype

```
FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569028"></a>

## FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 24 · prototype

```
FSlateInvalidationWidgetSortOrder::FSlateInvalidationWidgetSortOrder(const FSlateInvalidationWidgetList & List,FSlateInvalidationWidgetIndex Index)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566145)

<a id="sym-1569029"></a>

## FSlateInvalidationWidgetSortOrder::LimitMax

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 26 · prototype

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetSortOrder::LimitMax()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566146)

<a id="sym-1569030"></a>

## FSlateInvalidationWidgetSortOrder::LimitMin

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 27 · prototype

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetSortOrder::LimitMin()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566147)

<a id="sym-1569031"></a>

## FSlateInvalidationWidgetSortOrder::operator <

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 29 · function

```
bool FSlateInvalidationWidgetSortOrder::operator <(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор < для левого операнда Order и правого операнда Other.Order.

AST · строки 29–29

```
29 Возвращает Order < Other.Order
```

<a id="sym-1569032"></a>

## FSlateInvalidationWidgetSortOrder::operator <=

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 30 · function

```
bool FSlateInvalidationWidgetSortOrder::operator <=(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор <= для левого операнда Order и правого операнда Other.Order.

AST · строки 30–30

```
30 Возвращает Order <= Other.Order
```

<a id="sym-1569033"></a>

## FSlateInvalidationWidgetSortOrder::operator >

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 31 · function

```
bool FSlateInvalidationWidgetSortOrder::operator >(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор > для левого операнда Order и правого операнда Other.Order.

AST · строки 31–31

```
31 Возвращает Order > Other.Order
```

<a id="sym-1569034"></a>

## FSlateInvalidationWidgetSortOrder::operator >=

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 32 · function

```
bool FSlateInvalidationWidgetSortOrder::operator >=(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор >= для левого операнда Order и правого операнда Other.Order.

AST · строки 32–32

```
32 Возвращает Order >= Other.Order
```

<a id="sym-1569035"></a>

## FSlateInvalidationWidgetSortOrder::operator ==

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 33 · function

```
bool FSlateInvalidationWidgetSortOrder::operator ==(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор == для левого операнда Order и правого операнда Other.Order.

AST · строки 33–33

```
33 Возвращает Order == Other.Order
```

<a id="sym-1569036"></a>

## FSlateInvalidationWidgetSortOrder::operator !=

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 34 · function

```
bool FSlateInvalidationWidgetSortOrder::operator !=(const FSlateInvalidationWidgetSortOrder Other) const
```

Результат определяет оператор != для левого операнда Order и правого операнда Other.Order.

AST · строки 34–34

```
34 Возвращает Order != Other.Order
```

<a id="sym-1569037"></a>

## FSlateInvalidationWidgetHeapElement::FSlateInvalidationWidgetHeapElement

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 44 · function

```
FSlateInvalidationWidgetHeapElement::FSlateInvalidationWidgetHeapElement(FSlateInvalidationWidgetIndex InIndex,FSlateInvalidationWidgetSortOrder InSortOrder)
```

AST · строки 44–47

```
45 Инициализирует — : WidgetIndex(InIndex), WidgetSortOrder(InSortOrder)
46 Пустое тело функции.
```

<a id="sym-1569038"></a>

## FSlateInvalidationWidgetHeapElement::GetWidgetIndex

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 49 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetHeapElement::GetWidgetIndex() const
```

AST · строки 49–52

```
51 Возвращает WidgetIndex
```

<a id="sym-1569039"></a>

## FSlateInvalidationWidgetHeapElement::GetWidgetSortOrder

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationWidgetSortOrder.h, строка 54 · function

```
FSlateInvalidationWidgetSortOrder FSlateInvalidationWidgetHeapElement::GetWidgetSortOrder() const
```

AST · строки 54–57

```
56 Возвращает WidgetSortOrder
```

<a id="sym-1569040"></a>

## FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 37 · function

```
FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility()
```

AST · строки 37–39

```
38 Инициализирует — : Flags(0)
39 Пустое тело функции.
```

<a id="sym-1569041"></a>

## FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 40 · function

```
FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility(EVisibility InVisibility)
```

AST · строки 40–46

```
41 Инициализирует — : bAncestorsVisible(true) , bVisible(InVisibility.IsVisible()) , bAncestorCollapse(false) , bCollapse(InVisibility == EVisibility::Collapsed) , FlagPadding(0)
46 Пустое тело функции.
```

<a id="sym-1569042"></a>

## FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 47 · function

```
FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility(FSlateInvalidationWidgetVisibility ParentFlags,EVisibility InVisibility)
```

AST · строки 47–53

```
48 Инициализирует — : bAncestorsVisible(ParentFlags.IsVisible()) , bVisible(InVisibility.IsVisible()) , bAncestorCollapse(ParentFlags.IsCollapsed()) , bCollapse(InVisibility == EVisibility::Collapsed) , FlagPadding(0)
53 Пустое тело функции.
```

<a id="sym-1569043"></a>

## FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 54 · function

```
FSlateInvalidationWidgetVisibility::FSlateInvalidationWidgetVisibility(const FSlateInvalidationWidgetVisibility & Other)
```

AST · строки 54–54

```
54 Инициализирует — : Flags(Other.Flags)
54 Пустое тело функции.
```

<a id="sym-1569044"></a>

## FSlateInvalidationWidgetVisibility::operator =

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 55 · function

```
FSlateInvalidationWidgetVisibility & FSlateInvalidationWidgetVisibility::operator =(const FSlateInvalidationWidgetVisibility & Other)
```

Границы Ctags · строки 55–55

```
55 Записывает в Flags значение Other.Flags
55 Возвращает *this
```

<a id="sym-1569045"></a>

## FSlateInvalidationWidgetVisibility::IsVisible

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 58 · function

```
bool FSlateInvalidationWidgetVisibility::IsVisible() const
```

AST · строки 58–58

```
58 Возвращает bAncestorsVisible && bVisible
```

<a id="sym-1569046"></a>

## FSlateInvalidationWidgetVisibility::AreAncestorsVisible

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 60 · function

```
bool FSlateInvalidationWidgetVisibility::AreAncestorsVisible() const
```

AST · строки 60–60

```
60 Возвращает bAncestorsVisible
```

<a id="sym-1569047"></a>

## FSlateInvalidationWidgetVisibility::IsVisibleDirectly

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 62 · function

```
bool FSlateInvalidationWidgetVisibility::IsVisibleDirectly() const
```

AST · строки 62–62

```
62 Возвращает bVisible
```

<a id="sym-1569048"></a>

## FSlateInvalidationWidgetVisibility::IsCollapsed

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 64 · function

```
bool FSlateInvalidationWidgetVisibility::IsCollapsed() const
```

AST · строки 64–64

```
64 Возвращает bAncestorCollapse || bCollapse
```

<a id="sym-1569049"></a>

## FSlateInvalidationWidgetVisibility::IsCollapseIndirectly

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 66 · function

```
bool FSlateInvalidationWidgetVisibility::IsCollapseIndirectly() const
```

AST · строки 66–66

```
66 Возвращает bAncestorCollapse
```

<a id="sym-1569050"></a>

## FSlateInvalidationWidgetVisibility::IsCollapseDirectly

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 68 · function

```
bool FSlateInvalidationWidgetVisibility::IsCollapseDirectly() const
```

AST · строки 68–68

```
68 Возвращает bCollapse
```

<a id="sym-1569051"></a>

## FSlateInvalidationWidgetVisibility::SetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 70 · function

```
void FSlateInvalidationWidgetVisibility::SetVisibility(FSlateInvalidationWidgetVisibility ParentFlags,EVisibility InVisibility)
```

AST · строки 70–73

```
72 Записывает в *this значение FSlateInvalidationWidgetVisibility(ParentFlags, InVisibility)
```

<a id="sym-1569052"></a>

## FSlateInvalidationWidgetVisibility::SetAncestorsVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 75 · function

```
void FSlateInvalidationWidgetVisibility::SetAncestorsVisibility(FSlateInvalidationWidgetVisibility ParentFlags)
```

AST · строки 75–79

```
77 Записывает в bAncestorsVisible значение ParentFlags.IsVisible()
78 Записывает в bAncestorCollapse значение ParentFlags.IsCollapsed()
```

<a id="sym-1569053"></a>

## FSlateInvalidationWidgetVisibility::MimicAsParent

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 82 · function

```
FSlateInvalidationWidgetVisibility FSlateInvalidationWidgetVisibility::MimicAsParent() const
```

AST · строки 82–90

```
84 Объявляет — FSlateInvalidationWidgetVisibility Result;
85 Записывает в Result.bAncestorsVisible значение bAncestorsVisible
86 Записывает в Result.bVisible значение bAncestorsVisible
87 Записывает в Result.bCollapse значение bAncestorCollapse
88 Записывает в Result.bAncestorCollapse значение bAncestorCollapse
89 Возвращает Result
```

<a id="sym-1569054"></a>

## FSlateInvalidationWidgetVisibility::operator ==

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 92 · function

```
bool FSlateInvalidationWidgetVisibility::operator ==(FSlateInvalidationWidgetVisibility Other) const
```

Результат определяет оператор == для левого операнда Other.Flags и правого операнда Flags.

AST · строки 92–92

```
92 Возвращает Other.Flags == Flags
```

<a id="sym-1569055"></a>

## FSlateInvalidationWidgetVisibility::operator !=

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 93 · function

```
bool FSlateInvalidationWidgetVisibility::operator !=(FSlateInvalidationWidgetVisibility Other) const
```

Результат определяет оператор != для левого операнда Other.Flags и правого операнда Flags.

AST · строки 93–93

```
93 Возвращает Other.Flags != Flags
```

<a id="sym-1569056"></a>

## FWidgetProxy::FWidgetProxy

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 115 · prototype

```
FWidgetProxy::FWidgetProxy(SWidget & InWidget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566148)

<a id="sym-1569057"></a>

## FWidgetProxy::FUpdateResult::FUpdateResult

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 119 · prototype

```
FWidgetProxy::FUpdateResult::FUpdateResult()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569058"></a>

## FWidgetProxy::FUpdateResult::FUpdateResult

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 120 · function

```
FWidgetProxy::FUpdateResult::FUpdateResult(int32 InPreviousOutgoingLayerId,int32 InNewOutgoingLayerId)
```

AST · строки 120–125

```
121 Инициализирует — : PreviousOutgoingLayerId(InPreviousOutgoingLayerId) , NewOutgoingLayerId(InNewOutgoingLayerId) , bPainted(true)
124 Пустое тело функции.
```

<a id="sym-1569059"></a>

## FWidgetProxy::Update

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 135 · prototype

```
FUpdateResult FWidgetProxy::Update(const FPaintArgs & PaintArgs,FSlateWindowElementList & OutDrawElements)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566150)

Комментарий исходника

```
Similar to SWidget::Paint but use the saved PersistentState. Only paint/tick if needed.
@return the new and previous LayerId is the widget was painted.
```

<a id="sym-1569060"></a>

## FWidgetProxy::ProcessLayoutInvalidation

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 137 · prototype

```
void FWidgetProxy::ProcessLayoutInvalidation(FSlateInvalidationWidgetPostHeap & UpdateList,FSlateInvalidationWidgetList & FastPathWidgetList,FSlateInvalidationRoot & Root)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566151)

<a id="sym-1569061"></a>

## FWidgetProxy::ProcessPostInvalidation

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 138 · prototype

```
bool FWidgetProxy::ProcessPostInvalidation(FSlateInvalidationWidgetPostHeap & UpdateList,FSlateInvalidationWidgetList & FastPathWidgetList,FSlateInvalidationRoot & Root)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566152)

<a id="sym-1569062"></a>

## FWidgetProxy::MarkProxyUpdatedThisFrame

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 140 · prototype

```
void FWidgetProxy::MarkProxyUpdatedThisFrame(FSlateInvalidationWidgetPostHeap & UpdateList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566153)

<a id="sym-1569063"></a>

## FWidgetProxy::GetWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 143 · function

```
SWidget * FWidgetProxy::GetWidget() const
```

AST · строки 143–149

```
145 Ветка препроцессора — #if UE_SLATE_VERIFY_WIDGETPROXY_WEAKPTR_STALE
146   Вызывает ensureAlways(!Widget.IsStale())
148 Возвращает Widget.Pin().Get()
```

<a id="sym-1569064"></a>

## FWidgetProxy::GetWidgetAsShared

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 150 · prototype

```
TSharedPtr<SWidget> FWidgetProxy::GetWidgetAsShared() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566149)

<a id="sym-1569065"></a>

## FWidgetProxy::ResetWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 151 · function

```
void FWidgetProxy::ResetWidget()
```

Передаёт управление Widget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает Widget.Reset()
```

<a id="sym-1569066"></a>

## FWidgetProxy::IsSameWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 152 · function

```
bool FWidgetProxy::IsSameWidget(const SWidget * InWidget) const
```

AST · строки 152–159

```
154 Ветка препроцессора — #if UE_SLATE_VERIFY_WIDGETPROXY_WEAKPTR_STALE
155   Возвращает (InWidget == Widget.Pin().Get()) || (Widget.IsStale() && GetTypeHash(Widget) == GetTypeHash(InWidget))
156   Ветка препроцессора — #else
157     Возвращает InWidget == Widget.Pin().Get()
```

<a id="sym-1569067"></a>

## FWidgetProxy::GetWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 161 · function

```
SWidget * FWidgetProxy::GetWidget() const
```

AST · строки 161–161

```
161 Возвращает Widget
```

<a id="sym-1569068"></a>

## FWidgetProxy::GetWidgetAsShared

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 163 · prototype

```
FORCENOINLINE TSharedPtr<SWidget> FWidgetProxy::GetWidgetAsShared() const
```

Комментарий исходника

```
ForceNoInline to workaround PGO FastGen issue
```

<a id="sym-1569069"></a>

## FWidgetProxy::ResetWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 164 · function

```
void FWidgetProxy::ResetWidget()
```

Выполняет присваивание Widget из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в Widget значение nullptr
```

<a id="sym-1569070"></a>

## FWidgetProxy::IsSameWidget

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 165 · function

```
bool FWidgetProxy::IsSameWidget(const SWidget * InWidget) const
```

Результат определяет оператор == для левого операнда InWidget и правого операнда Widget.

AST · строки 165–165

```
165 Возвращает InWidget == Widget
```

<a id="sym-1569071"></a>

## FWidgetProxy::Repaint

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 169 · prototype

```
FUpdateResult FWidgetProxy::Repaint(const FPaintArgs & PaintArgs,FSlateWindowElementList & OutDrawElements) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566154)

<a id="sym-1569072"></a>

## FSlateWidgetPersistentState::FSlateWidgetPersistentState

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 242 · function

```
FSlateWidgetPersistentState::FSlateWidgetPersistentState()
```

AST · строки 242–256

```
243 Инициализирует — : CachedElementHandle() , LayerId(0) , OutgoingLayerId(0) , IncomingUserIndex(INDEX_NONE) , IncomingSceneIndex(INDEX_NONE) , IncomingFlowDirection(EFlowDirection::LeftToRight) , InitialPixelSnappingMethod(EWidgetPixelSnapping::Inherit) , bParentEnabled(true) , bInheritedHittestability(false) , bDeferredPainting(false) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bIsInGameLayer(false)
256 Пустое тело функции.
```

<a id="sym-1569073"></a>

## FSlateWidgetPersistentState::IsProjectContent

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 280 · function

```
bool FSlateWidgetPersistentState::IsProjectContent() const
```

AST с фрагментами · строки 280–285

```
282 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bIsInGameLayer;
284 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1569074"></a>

## FSlateWidgetPersistentState::SetIsProjectContent

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 288 · function

```
void FSlateWidgetPersistentState::SetIsProjectContent(bool bInIsContent)
```

AST с фрагментами · строки 288–293

```
290 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsInGameLayer = bInIsContent;
292 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1569075"></a>

## FWidgetProxyHandle::FWidgetProxyHandle

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 305 · function

```
FWidgetProxyHandle::FWidgetProxyHandle()
```

AST · строки 305–307

```
306 Инициализирует — : WidgetIndex(FSlateInvalidationWidgetIndex::Invalid)
307 Пустое тело функции.
```

<a id="sym-1569076"></a>

## FWidgetProxyHandle::IsValid

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 310 · prototype

```
bool FWidgetProxyHandle::IsValid(const SWidget & Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566157)

Комментарий исходника

```
@returns true if it has a valid InvalidationRoot and Index.
```

<a id="sym-1569077"></a>

## FWidgetProxyHandle::IsValid

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 311 · prototype

```
bool FWidgetProxyHandle::IsValid(const SWidget * Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566158)

<a id="sym-1569078"></a>

## FWidgetProxyHandle::GetInvalidationRootHandle

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 313 · function

```
FSlateInvalidationRootHandle FWidgetProxyHandle::GetInvalidationRootHandle() const
```

AST · строки 313–313

```
313 Возвращает InvalidationRootHandle
```

<a id="sym-1569079"></a>

## FWidgetProxyHandle::GetWidgetIndex

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 315 · function

```
FSlateInvalidationWidgetIndex FWidgetProxyHandle::GetWidgetIndex() const
```

AST · строки 315–315

```
315 Возвращает WidgetIndex
```

<a id="sym-1569080"></a>

## FWidgetProxyHandle::GetWidgetSortOrder

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 316 · function

```
FSlateInvalidationWidgetSortOrder FWidgetProxyHandle::GetWidgetSortOrder() const
```

AST · строки 316–316

```
316 Возвращает WidgetSortOrder
```

<a id="sym-1569081"></a>

## FWidgetProxyHandle::GetWidgetVisibility

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 318 · prototype

```
FSlateInvalidationWidgetVisibility FWidgetProxyHandle::GetWidgetVisibility(const SWidget * Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566159)

<a id="sym-1569082"></a>

## FWidgetProxyHandle::HasAllInvalidationReason

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 319 · prototype

```
bool FWidgetProxyHandle::HasAllInvalidationReason(const SWidget * Widget,EInvalidateWidgetReason Reason) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566160)

<a id="sym-1569083"></a>

## FWidgetProxyHandle::HasAnyInvalidationReason

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 320 · prototype

```
bool FWidgetProxyHandle::HasAnyInvalidationReason(const SWidget * Widget,EInvalidateWidgetReason Reason) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566161)

<a id="sym-1569084"></a>

## FWidgetProxyHandle::GetProxy

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 322 · prototype

```
FWidgetProxy & FWidgetProxyHandle::GetProxy()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566162)

<a id="sym-1569085"></a>

## FWidgetProxyHandle::GetProxy

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 323 · prototype

```
const FWidgetProxy & FWidgetProxyHandle::GetProxy() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566163)

<a id="sym-1569086"></a>

## FWidgetProxyHandle::GetInvalidationRoot_NoCheck

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 326 · function

```
FSlateInvalidationRoot * FWidgetProxyHandle::GetInvalidationRoot_NoCheck() const
```

Возвращает результат InvalidationRootHandle.Advanced_GetInvalidationRootNoCheck без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает InvalidationRootHandle.Advanced_GetInvalidationRootNoCheck()
```

<a id="sym-1569087"></a>

## FWidgetProxyHandle::MarkWidgetDirty_NoCheck

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 328 · prototype

```
void FWidgetProxyHandle::MarkWidgetDirty_NoCheck(FWidgetProxy & Proxy)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566165)

<a id="sym-1569088"></a>

## FWidgetProxyHandle::MarkWidgetDirty_NoCheck

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 329 · prototype

```
void FWidgetProxyHandle::MarkWidgetDirty_NoCheck(EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566164)

<a id="sym-1569089"></a>

## FWidgetProxyHandle::UpdateWidgetFlags

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 330 · prototype

```
void FWidgetProxyHandle::UpdateWidgetFlags(const SWidget * Widget,EWidgetUpdateFlags Previous,EWidgetUpdateFlags NewFlags)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566166)

<a id="sym-1569090"></a>

## FWidgetProxyHandle::FWidgetProxyHandle

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 333 · prototype

```
FWidgetProxyHandle::FWidgetProxyHandle(const FSlateInvalidationRootHandle & InInvalidationRoot,FSlateInvalidationWidgetIndex InIndex,FSlateInvalidationWidgetSortOrder InSortIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566155)

<a id="sym-1569091"></a>

## FWidgetProxyHandle::FWidgetProxyHandle

Source/Runtime/SlateCore/Public/FastUpdate/WidgetProxy.h, строка 334 · prototype

```
FWidgetProxyHandle::FWidgetProxyHandle(FSlateInvalidationWidgetIndex InIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566156)

<a id="sym-1569092"></a>

## FFontFaceData::FFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 71 · prototype

```
FFontFaceData::FFontFaceData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566167)

Комментарий исходника

```
Default constructor
```

<a id="sym-1569093"></a>

## FFontFaceData::FFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 74 · prototype

```
FFontFaceData::FFontFaceData(TArray<uint8> && InData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566168)

Комментарий исходника

```
Construct from an existing block of font data
```

<a id="sym-1569094"></a>

## FFontFaceData::~FFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 77 · prototype

```
FFontFaceData::~FFontFaceData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566169)

Комментарий исходника

```
Destructor
```

<a id="sym-1569095"></a>

## FFontFaceData::HasData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 80 · function

```
bool FFontFaceData::HasData() const
```

AST · строки 80–83

```
82 Возвращает Data.Num() > 0
```

<a id="sym-1569096"></a>

## FFontFaceData::SetData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 86 · prototype

```
void FFontFaceData::SetData(TArray<uint8> && InData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566170)

Комментарий исходника

```
Set from an existing block of font data
```

<a id="sym-1569097"></a>

## FFontFaceData::SetPreprocessedFontGeometries

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 89 · prototype

```
void FFontFaceData::SetPreprocessedFontGeometries(TArray<UE::Slate::FPreprocessedFontGeometry> && InPreprocessedFontGeometries)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566171)

Комментарий исходника

```
Set the preprocessed font geometry data per sub-face for the given font data
```

<a id="sym-1569098"></a>

## FFontFaceData::GetData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 92 · function

```
const TArray<uint8> & FFontFaceData::GetData() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Data
```

<a id="sym-1569099"></a>

## FFontFaceData::GetPreprocessedFontGeometries

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 98 · function

```
TArrayView<const UE::Slate::FPreprocessedFontGeometry> FFontFaceData::GetPreprocessedFontGeometries() const
```

AST · строки 98–101

```
100 Возвращает PreprocessedFontGeometries
```

<a id="sym-1569100"></a>

## FFontFaceData::GetAllocatedSize

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 104 · prototype

```
SIZE_T FFontFaceData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566172)

Комментарий исходника

```
@return the memory size of the raw font data and the associated preprocessed data
```

<a id="sym-1569101"></a>

## FFontFaceData::Serialize

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 107 · prototype

```
void FFontFaceData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566173)

Комментарий исходника

```
Serialize the data on this instance to/from an archive
```

<a id="sym-1569102"></a>

## FFontFaceData::MakeFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 110 · function

```
FFontFaceDataRef FFontFaceData::MakeFontFaceData()
```

AST · строки 110–113

```
112 Возвращает MakeShared<FFontFaceData, ESPMode::ThreadSafe>()
```

<a id="sym-1569103"></a>

## FFontFaceData::MakeFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 116 · function

```
FFontFaceDataRef FFontFaceData::MakeFontFaceData(TArray<uint8> && InData)
```

AST · строки 116–119

```
118 Возвращает MakeShared<FFontFaceData, ESPMode::ThreadSafe>(MoveTemp(InData))
```

<a id="sym-1569104"></a>

## FFontFaceData::TrackMemoryUsage

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 123 · prototype

```
void FFontFaceData::TrackMemoryUsage() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566174)

Комментарий исходника

```
Memory stat tracking
```

<a id="sym-1569105"></a>

## FFontFaceData::UntrackMemoryUsage

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 124 · prototype

```
void FFontFaceData::UntrackMemoryUsage() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566175)

<a id="sym-1569106"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 149 · prototype

```
GENERATED_USTRUCT_BODY () FFontData::FFontData()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1569107"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 152 · prototype

```
FFontData::FFontData(const UObject * const InFontFaceAsset,const int32 InSubFaceIndex=0)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566177)

Комментарий исходника

```
Construct the raw data from a font face asset
```

<a id="sym-1569108"></a>

## FFontData::FFontData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 155 · prototype

```
FFontData::FFontData(FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy,const int32 InSubFaceIndex=0)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566178)

Комментарий исходника

```
Construct the raw data from a filename and the font data attributes
```

<a id="sym-1569109"></a>

## FFontData::HasFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 158 · prototype

```
bool FFontData::HasFont() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566179)

Комментарий исходника

```
Is this font data set to a font? (either by filename or by inline data)
```

<a id="sym-1569110"></a>

## FFontData::GetFontFilename

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 161 · prototype

```
const FString & FFontData::GetFontFilename() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566180)

Комментарий исходника

```
Get the filename of the font to use. This may not actually exist on disk in editor builds and we should load the face buffer instead.
```

<a id="sym-1569111"></a>

## FFontData::GetHinting

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 164 · prototype

```
EFontHinting FFontData::GetHinting() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566181)

Комментарий исходника

```
Get the hinting algorithm to use with the font.
```

<a id="sym-1569112"></a>

## FFontData::GetLoadingPolicy

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 167 · prototype

```
EFontLoadingPolicy FFontData::GetLoadingPolicy() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566182)

Комментарий исходника

```
Get the enum controlling how this font should be loaded at runtime.
```

<a id="sym-1569113"></a>

## FFontData::GetSubFaceIndex

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 170 · prototype

```
int32 FFontData::GetSubFaceIndex() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566183)

Комментарий исходника

```
Get the index of the sub-face that should be used.
```

<a id="sym-1569114"></a>

## FFontData::SetSubFaceIndex

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 173 · prototype

```
void FFontData::SetSubFaceIndex(const int32 InSubFaceIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566184)

Комментарий исходника

```
Set the index of the sub-face that should be used.
```

<a id="sym-1569115"></a>

## FFontData::GetLayoutMethod

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 176 · prototype

```
EFontLayoutMethod FFontData::GetLayoutMethod() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566185)

Комментарий исходника

```
Get the method to use when laying out the font?
```

<a id="sym-1569116"></a>

## FFontData::IsAscendOverridden

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 179 · prototype

```
bool FFontData::IsAscendOverridden() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566186)

Комментарий исходника

```
Returns true if the ascend is overridden.
```

<a id="sym-1569117"></a>

## FFontData::GetAscendOverriddenValue

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 182 · prototype

```
int32 FFontData::GetAscendOverriddenValue() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566187)

Комментарий исходника

```
Returns the overridden value of the ascend. This value will be used only if IsAscendOverridden returns true.
```

<a id="sym-1569118"></a>

## FFontData::IsDescendOverridden

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 185 · prototype

```
bool FFontData::IsDescendOverridden() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566188)

Комментарий исходника

```
Returns true if the descend is overridden.
```

<a id="sym-1569119"></a>

## FFontData::GetDescendOverriddenValue

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 188 · prototype

```
int32 FFontData::GetDescendOverriddenValue() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566189)

Комментарий исходника

```
Returns the overridden value of the descend. This value will be used only if IsDescendOverridden returns true.
```

<a id="sym-1569120"></a>

## FFontData::GetStrikeBrushHeightPercentage

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 191 · prototype

```
int32 FFontData::GetStrikeBrushHeightPercentage() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566190)

Комментарий исходника

```
Gets the percentage of the font height that's used as the height of the strike brush.
```

<a id="sym-1569121"></a>

## FFontData::GetFontFaceData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 194 · prototype

```
FFontFaceDataConstPtr FFontData::GetFontFaceData() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566191)

Комментарий исходника

```
Get the data buffer containing the data for the current font face.
```

<a id="sym-1569122"></a>

## FFontData::GetFontFaceAsset

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 197 · prototype

```
const UObject * FFontData::GetFontFaceAsset() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566192)

Комментарий исходника

```
Get the font face asset used by this data (if any).
```

<a id="sym-1569123"></a>

## FFontData::GetFontRasterizationSettings

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 200 · prototype

```
FFontRasterizationSettings FFontData::GetFontRasterizationSettings() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566193)

Комментарий исходника

```
Get the font face rasterization settings.
```

<a id="sym-1569124"></a>

## FFontData::HasLegacyData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 204 · prototype

```
bool FFontData::HasLegacyData() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566194)

Комментарий исходника

```
True if this object contains any legacy data that needs to be upgraded PostLoad by calling the functions below (in order).
```

<a id="sym-1569125"></a>

## FFontData::ConditionalUpgradeFontDataToBulkData

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 207 · prototype

```
void FFontData::ConditionalUpgradeFontDataToBulkData(UObject * InOuter)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566195)

Комментарий исходника

```
Upgrade v1 font data to v2 bulk data.
```

<a id="sym-1569126"></a>

## FFontData::ConditionalUpgradeBulkDataToFontFace

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 210 · prototype

```
void FFontData::ConditionalUpgradeBulkDataToFontFace(UObject * InOuter,UClass * InFontFaceClass,const FName InFontFaceName)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566196)

Комментарий исходника

```
Upgrade v2 bulk data to v3 font face.
```

<a id="sym-1569127"></a>

## FFontData::operator ==

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 214 · prototype

```
bool FFontData::operator ==(const FFontData & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566197)

Комментарий исходника

```
Check to see whether this font data is equal to the other font data
```

<a id="sym-1569128"></a>

## FFontData::operator !=

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 217 · prototype

```
bool FFontData::operator !=(const FFontData & Other) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566198)

Комментарий исходника

```
Check to see whether this font data is not equal to the other font data
```

<a id="sym-1569129"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 220 · function

```
uint32 GetTypeHash(const FFontData & Key)
```

AST · строки 220–237

```
222 Объявляет — uint32 KeyHash = 0;
224 Если (Key.FontFaceAsset)
226   Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.FontFaceAsset))
228 Иначе
230   Записывает в KeyHash значение HashCombine(KeyHash, Key.FontFilenameHash)
231   Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.Hinting))
232   Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.LoadingPolicy))
234 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.SubFaceIndex))
236 Возвращает KeyHash
```

<a id="sym-1569130"></a>

## FFontData::Serialize

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 240 · prototype

```
bool FFontData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566199)

Комментарий исходника

```
Handle serialization for this struct.
```

<a id="sym-1569131"></a>

## operator <<

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 241 · function

```
FArchive & operator <<(FArchive & Ar,FFontData & InFontData)
```

Границы Ctags · строки 241–245

```
243 Вызывает InFontData.Serialize(Ar)
244 Возвращает Ar
```

<a id="sym-1569132"></a>

## FFontData::AddReferencedObjects

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 248 · prototype

```
void FFontData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566200)

Комментарий исходника

```
Called by FStandaloneCompositeFont to prevent our objects from being GCd
```

<a id="sym-1569133"></a>

## FTypefaceEntry::FTypefaceEntry

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 325 · function

```
GENERATED_USTRUCT_BODY () FTypefaceEntry::FTypefaceEntry()
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-1569134"></a>

## FTypefaceEntry::FTypefaceEntry

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 330 · function

```
FTypefaceEntry::FTypefaceEntry(const FName & InFontName)
```

AST · строки 330–333

```
331 Инициализирует — : Name(InFontName)
332 Пустое тело функции.
```

<a id="sym-1569135"></a>

## FTypefaceEntry::FTypefaceEntry

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 336 · function

```
FTypefaceEntry::FTypefaceEntry(const FName & InFontName,FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy)
```

AST · строки 336–340

```
337 Инициализирует — : Name(InFontName) , Font(MoveTemp(InFontFilename), InHinting, InLoadingPolicy)
339 Пустое тело функции.
```

<a id="sym-1569136"></a>

## FTypeface::FTypeface

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 358 · function

```
GENERATED_USTRUCT_BODY () FTypeface::FTypeface()
```

AST · строки 358–360

```
359 Пустое тело функции.
```

<a id="sym-1569137"></a>

## FTypeface::FTypeface

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 363 · function

```
FTypeface::FTypeface(const FName & InFontName,FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy)
```

AST · строки 363–366

```
365 Вызывает Fonts.Emplace(InFontName, MoveTemp(InFontFilename), InHinting, InLoadingPolicy)
```

<a id="sym-1569138"></a>

## FTypeface::AppendFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 369 · function

```
FTypeface & FTypeface::AppendFont(const FName & InFontName,FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy)
```

Границы Ctags · строки 369–373

```
371 Вызывает Fonts.Emplace(InFontName, MoveTemp(InFontFilename), InHinting, InLoadingPolicy)
372 Возвращает *this
```

<a id="sym-1569139"></a>

## FCompositeFallbackFont::FCompositeFallbackFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 386 · function

```
GENERATED_USTRUCT_BODY () FCompositeFallbackFont::FCompositeFallbackFont()
```

AST · строки 386–390

```
387 Инициализирует — : Typeface() , ScalingFactor(1.0f)
389 Пустое тело функции.
```

<a id="sym-1569140"></a>

## FCompositeSubFont::FCompositeSubFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 407 · function

```
GENERATED_USTRUCT_BODY () FCompositeSubFont::FCompositeSubFont()
```

AST · строки 407–409

```
408 Пустое тело функции.
```

<a id="sym-1569141"></a>

## FCompositeFont::FCompositeFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 432 · function

```
GENERATED_USTRUCT_BODY () FCompositeFont::FCompositeFont()
```

AST · строки 432–439

```
433 Инициализирует — : DefaultTypeface() , SubTypefaces() #if WITH_EDITORONLY_DATA , HistoryRevision(0)
438 Пустое тело функции.
```

<a id="sym-1569142"></a>

## FCompositeFont::FCompositeFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 442 · function

```
FCompositeFont::FCompositeFont(const FName & InFontName,FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy)
```

AST · строки 442–449

```
443 Инициализирует — : DefaultTypeface(InFontName, MoveTemp(InFontFilename), InHinting, InLoadingPolicy) , SubTypefaces() #if WITH_EDITORONLY_DATA , HistoryRevision(0)
448 Пустое тело функции.
```

<a id="sym-1569143"></a>

## FCompositeFont::MakeDirty

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 453 · function

```
void FCompositeFont::MakeDirty()
```

AST · строки 453–456

```
455 Операция — ++HistoryRevision
```

<a id="sym-1569144"></a>

## FCompositeFont::IsAscentDescentOverrideEnabled

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 484 · function

```
bool FCompositeFont::IsAscentDescentOverrideEnabled() const
```

AST · строки 484–487

```
486 Возвращает bEnableAscentDescentOverride
```

<a id="sym-1569145"></a>

## FStandaloneCompositeFont::FStandaloneCompositeFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 497 · function

```
FStandaloneCompositeFont::FStandaloneCompositeFont()
```

AST · строки 497–499

```
498 Пустое тело функции.
```

<a id="sym-1569146"></a>

## FStandaloneCompositeFont::FStandaloneCompositeFont

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 502 · function

```
FStandaloneCompositeFont::FStandaloneCompositeFont(const FName & InFontName,FString InFontFilename,const EFontHinting InHinting,const EFontLoadingPolicy InLoadingPolicy)
```

AST · строки 502–505

```
503 Инициализирует — : FCompositeFont(InFontName, MoveTemp(InFontFilename), InHinting, InLoadingPolicy)
504 Пустое тело функции.
```

<a id="sym-1569147"></a>

## FStandaloneCompositeFont::AddReferencedObjects

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 508 · prototype

```
void FStandaloneCompositeFont::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566201)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1569148"></a>

## FStandaloneCompositeFont::GetReferencerName

Source/Runtime/SlateCore/Public/Fonts/CompositeFont.h, строка 509 · prototype

```
FString FStandaloneCompositeFont::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566202)

<a id="sym-1569149"></a>

## UFontBulkData::UFontBulkData

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 18 · prototype

```
UFontBulkData::UFontBulkData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566203)

Комментарий исходника

```
Default constructor
```

<a id="sym-1569150"></a>

## UFontBulkData::Initialize

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 21 · prototype

```
void UFontBulkData::Initialize(const FString & InFontFilename)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566204)

Комментарий исходника

```
Construct the bulk font data from the given file
```

<a id="sym-1569151"></a>

## UFontBulkData::Initialize

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 24 · prototype

```
void UFontBulkData::Initialize(const void * const InFontData,const int64 InFontDataSizeBytes)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566205)

Комментарий исходника

```
Construct the bulk font data from the given data
```

<a id="sym-1569152"></a>

## UFontBulkData::Lock

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 27 · prototype

```
const void * UFontBulkData::Lock(int64 & OutFontDataSizeBytes) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566206)

Комментарий исходника

```
Locks the bulk font data and returns a read-only pointer to it
```

<a id="sym-1569153"></a>

## UFontBulkData::Unlock

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 30 · prototype

```
void UFontBulkData::Unlock()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566207)

Комментарий исходника

```
Unlock the bulk font data, after which point the pointer returned by Lock no longer is valid
```

<a id="sym-1569154"></a>

## UFontBulkData::GetBulkDataSize

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 33 · prototype

```
int64 UFontBulkData::GetBulkDataSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566208)

Комментарий исходника

```
Returns the size of the bulk data in bytes
```

<a id="sym-1569155"></a>

## UFontBulkData::Serialize

Source/Runtime/SlateCore/Public/Fonts/FontBulkData.h, строка 36 · prototype

```
void UFontBulkData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566209)

Комментарий исходника

```
UObject interface
```

<a id="sym-1569156"></a>

## IsSlateSdfTextFeatureEnabled

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 31 · prototype

```
bool IsSlateSdfTextFeatureEnabled()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566212)

Комментарий исходника

```
Controls whether the signed distance field rendering mode feature for text is enabled.
```

<a id="sym-1569157"></a>

## GetDefaultTextShapingMethod

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 74 · prototype

```
ETextShapingMethod GetDefaultTextShapingMethod()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566214)

Комментарий исходника

```
Get the default shaping method (from the "Slate.DefaultTextShapingMethod" CVar)
```

<a id="sym-1569158"></a>

## FShapedGlyphEntry::HasValidGlyph

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 187 · prototype

```
bool FShapedGlyphEntry::HasValidGlyph() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566215)

Комментарий исходника

```
Check whether this entry contains a valid glyph (non-zero, and not the SlateFontRendererUtils::InvalidSubChar glyph)
```

<a id="sym-1569159"></a>

## FShapedGlyphEntry::GetBitmapRenderScale

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 190 · prototype

```
float FShapedGlyphEntry::GetBitmapRenderScale() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566216)

Комментарий исходника

```
Get any additional scale that should be applied when rendering this glyph
```

<a id="sym-1569160"></a>

## FShapedGlyphEntryKey::FShapedGlyphEntryKey

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 211 · prototype

```
FShapedGlyphEntryKey::FShapedGlyphEntryKey(const FShapedGlyphFaceData & InFontFaceData,uint32 InGlyphIndex,const FFontOutlineSettings & InOutlineSettings)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566217)

<a id="sym-1569161"></a>

## FShapedGlyphEntryKey::operator ==

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 213 · function

```
bool FShapedGlyphEntryKey::operator ==(const FShapedGlyphEntryKey & Other) const
```

AST · строки 213–222

```
215 Возвращает FontFace == Other.FontFace && FontRenderSize == Other.FontRenderSize && OutlineRenderSize == Other.OutlineRenderSize && OutlineMiteredCorners == Other.OutlineMiteredCorners && OutlineSeparateFillAlpha == Other.OutlineSeparateFillAlpha && GlyphIndex == Other.GlyphIndex && FontSkew == Other.FontSkew
```

<a id="sym-1569162"></a>

## FShapedGlyphEntryKey::operator !=

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 224 · function

```
bool FShapedGlyphEntryKey::operator !=(const FShapedGlyphEntryKey & Other) const
```

AST · строки 224–227

```
226 Возвращает !(*this == Other)
```

<a id="sym-1569163"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 229 · function

```
uint32 GetTypeHash(const FShapedGlyphEntryKey & Key)
```

AST · строки 229–232

```
231 Возвращает Key.KeyHash
```

<a id="sym-1569164"></a>

## FSdfGlyphEntryKey::FSdfGlyphEntryKey

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 257 · prototype

```
FSdfGlyphEntryKey::FSdfGlyphEntryKey(const TWeakPtr<FFreeTypeFace> InFontFace,uint32 InGlyphIndex,ESlateFontAtlasContentType InAtlasContentType,int32 InPpem,float InEmOuterSpread,float InEmInnerSpread)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566218)

<a id="sym-1569165"></a>

## FSdfGlyphEntryKey::operator ==

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 259 · function

```
bool FSdfGlyphEntryKey::operator ==(const FSdfGlyphEntryKey & Other) const
```

AST · строки 259–266

```
261 Возвращает FontFace == Other.FontFace && GlyphIndex == Other.GlyphIndex && AtlasContentType == Other.AtlasContentType && Ppem == Other.Ppem && SpreadCategory == Other.SpreadCategory
```

<a id="sym-1569166"></a>

## FSdfGlyphEntryKey::operator !=

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 268 · function

```
bool FSdfGlyphEntryKey::operator !=(const FSdfGlyphEntryKey & Other) const
```

AST · строки 268–271

```
270 Возвращает !(*this == Other)
```

<a id="sym-1569167"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 273 · function

```
uint32 GetTypeHash(const FSdfGlyphEntryKey & Key)
```

AST · строки 273–276

```
275 Возвращает Key.KeyHash
```

<a id="sym-1569168"></a>

## FSdfGlyphEntryKey::GetSpreadCategory

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 294 · prototype

```
int32 FSdfGlyphEntryKey::GetSpreadCategory(float InEmOuterSpread,float InEmInnerSpread)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566219)

Комментарий исходника

```
Computes the discrete spread category from real spread values specified in em
```

<a id="sym-1569169"></a>

## FSdfGlyphTaskKey::FSdfGlyphTaskKey

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 301 · prototype

```
FSdfGlyphTaskKey::FSdfGlyphTaskKey(const FSdfGlyphEntryKey & InSdfGlyphEntryKey,float InEmOuterSpread,float InEmInnerSpread)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566220)

<a id="sym-1569170"></a>

## FSdfGlyphTaskKey::operator ==

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 303 · function

```
bool FSdfGlyphTaskKey::operator ==(const FSdfGlyphTaskKey & Other) const
```

AST · строки 303–308

```
305 Возвращает SdfGlyphEntryKey == Other.SdfGlyphEntryKey && EmOuterSpread == Other.EmOuterSpread && EmInnerSpread == Other.EmInnerSpread
```

<a id="sym-1569171"></a>

## FSdfGlyphTaskKey::operator !=

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 310 · function

```
bool FSdfGlyphTaskKey::operator !=(const FSdfGlyphTaskKey & Other) const
```

AST · строки 310–313

```
312 Возвращает !(*this == Other)
```

<a id="sym-1569172"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 315 · function

```
uint32 GetTypeHash(const FSdfGlyphTaskKey & Key)
```

AST · строки 315–318

```
317 Возвращает Key.KeyHash
```

<a id="sym-1569173"></a>

## FShapedGlyphSequence::FSourceTextRange::FSourceTextRange

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 338 · function

```
FShapedGlyphSequence::FSourceTextRange::FSourceTextRange(const int32 InTextStart,const int32 InTextLen)
```

AST · строки 338–342

```
339 Инициализирует — : TextStart(InTextStart) , TextLen(InTextLen)
341 Пустое тело функции.
```

<a id="sym-1569174"></a>

## FShapedGlyphSequence::FShapedGlyphSequence

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 348 · function

```
FShapedGlyphSequence::FShapedGlyphSequence()
```

AST · строки 348–359

```
349 Инициализирует — : GlyphsToRender() , TextBaseline(0) , MaxTextHeight(0) , bMaterialIsStencil(false) , FontMaterial(nullptr) , OutlineSettings() , SequenceWidth(0) , GlyphFontFaces() , SourceIndicesToGlyphData(FSourceTextRange(0, 0)) , CachedFontSkew(0.f)
359 Пустое тело функции.
```

<a id="sym-1569175"></a>

## FShapedGlyphSequence::FShapedGlyphSequence

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 361 · prototype

```
FShapedGlyphSequence::FShapedGlyphSequence(TArray<FShapedGlyphEntry> InGlyphsToRender,const int16 InTextBaseline,const uint16 InMaxTextHeight,const UObject * InFontMaterial,const bool InMaterialIsStencil,const FFontOutlineSettings & InOutlineSettings,const FSourceTextRange & InSourceTextRange)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566221)

<a id="sym-1569176"></a>

## FShapedGlyphSequence::~FShapedGlyphSequence

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 368 · prototype

```
FShapedGlyphSequence::~FShapedGlyphSequence()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566222)

<a id="sym-1569177"></a>

## FShapedGlyphSequence::GetAllocatedSize

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 371 · prototype

```
SIZE_T FShapedGlyphSequence::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566223)

Комментарий исходника

```
Get the amount of memory allocated to this sequence
```

<a id="sym-1569178"></a>

## FShapedGlyphSequence::GetGlyphsToRender

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 374 · function

```
const TArray<FShapedGlyphEntry> & FShapedGlyphSequence::GetGlyphsToRender() const
```

Границы Ctags · строки 374–377

```
376 Возвращает GlyphsToRender
```

<a id="sym-1569179"></a>

## FShapedGlyphSequence::GetTextBaseline

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 380 · function

```
int16 FShapedGlyphSequence::GetTextBaseline() const
```

AST · строки 380–383

```
382 Возвращает TextBaseline
```

<a id="sym-1569180"></a>

## FShapedGlyphSequence::GetMaxTextHeight

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 386 · function

```
uint16 FShapedGlyphSequence::GetMaxTextHeight() const
```

AST · строки 386–389

```
388 Возвращает MaxTextHeight
```

<a id="sym-1569181"></a>

## FShapedGlyphSequence::GetFontMaterial

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 392 · function

```
const UObject * FShapedGlyphSequence::GetFontMaterial() const
```

AST · строки 392–395

```
394 Возвращает FontMaterial
```

<a id="sym-1569182"></a>

## FShapedGlyphSequence::IsMaterialStencil

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 398 · function

```
bool FShapedGlyphSequence::IsMaterialStencil() const
```

AST · строки 398–401

```
400 Возвращает bMaterialIsStencil
```

<a id="sym-1569183"></a>

## FShapedGlyphSequence::GetFontOutlineSettings

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 404 · function

```
const FFontOutlineSettings & FShapedGlyphSequence::GetFontOutlineSettings() const
```

Границы Ctags · строки 404–407

```
406 Возвращает OutlineSettings
```

<a id="sym-1569184"></a>

## FShapedGlyphSequence::IsDirty

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 410 · prototype

```
bool FShapedGlyphSequence::IsDirty() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566224)

Комментарий исходника

```
Check to see whether this glyph sequence is dirty (ie, contains glyphs with invalid font pointers)
```

<a id="sym-1569185"></a>

## FShapedGlyphSequence::GetFontSkew

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 413 · prototype

```
float FShapedGlyphSequence::GetFontSkew() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566225)

Комментарий исходника

```
Get the font skew applied when this glyph sequence was shaped
```

<a id="sym-1569186"></a>

## FShapedGlyphSequence::GetMeasuredWidth

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 419 · prototype

```
int32 FShapedGlyphSequence::GetMeasuredWidth() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566226)

Комментарий исходника

```
Get the measured width of the entire shaped text
@return The measured width
```

<a id="sym-1569187"></a>

## FShapedGlyphSequence::GetMeasuredWidth

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 426 · prototype

```
TOptional<int32> FShapedGlyphSequence::GetMeasuredWidth(const int32 InStartIndex,const int32 InEndIndex,const bool InIncludeKerningWithPrecedingGlyph=true) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566227)

Комментарий исходника

```
Get the measured width of the specified range of this shaped text
@note The indices used here are relative to the start of the text we were shaped from, even if we were only shaped from a sub-section of that text
@return The measured width, or an unset value if the text couldn't be measured (eg, because you started or ended on a merged ligature, or because the range is out-of-bounds)
```

<a id="sym-1569188"></a>

## FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 431 · function

```
FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult()
```

AST · строки 431–436

```
432 Инициализирует — : Glyph(nullptr) , GlyphOffset(0) , CharacterIndex(0)
435 Пустое тело функции.
```

<a id="sym-1569189"></a>

## FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 438 · function

```
FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult(const int32 InCharacterIndex)
```

AST · строки 438–443

```
439 Инициализирует — : Glyph(nullptr) , GlyphOffset(0) , CharacterIndex(InCharacterIndex)
442 Пустое тело функции.
```

<a id="sym-1569190"></a>

## FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 445 · function

```
FShapedGlyphSequence::FGlyphOffsetResult::FGlyphOffsetResult(const FShapedGlyphEntry * InGlyph,const int32 InGlyphOffset)
```

AST · строки 445–450

```
446 Инициализирует — : Glyph(InGlyph) , GlyphOffset(InGlyphOffset) , CharacterIndex(InGlyph->SourceIndex)
449 Пустое тело функции.
```

<a id="sym-1569191"></a>

## FShapedGlyphSequence::GetGlyphAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 464 · prototype

```
FGlyphOffsetResult FShapedGlyphSequence::GetGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InHorizontalOffset,const int32 InStartOffset=0) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566229)

Комментарий исходника

```
Get the information for the glyph at the specified position in pixels along the string horizontally
@return The result data (see FGlyphOffsetResult)
```

<a id="sym-1569192"></a>

## FShapedGlyphSequence::GetGlyphAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 471 · prototype

```
TOptional<FGlyphOffsetResult> FShapedGlyphSequence::GetGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InStartIndex,const int32 InEndIndex,const int32 InHorizontalOffset,const int32 InStartOffset=0,const bool InIncludeKerningWithPrecedingGlyph=true) const
```

Комментарий исходника

```
Get the information for the glyph at the specified position in pixels along the string horizontally
@note The indices used here are relative to the start of the text we were shaped from, even if we were only shaped from a sub-section of that text
@return The result data (see FGlyphOffsetResult), or an unset value if we couldn't find the character (eg, because you started or ended on a merged ligature, or because the range is out-of-bounds)
```

<a id="sym-1569193"></a>

## FShapedGlyphSequence::GetKerning

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 478 · prototype

```
TOptional<int8> FShapedGlyphSequence::GetKerning(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566233)

Комментарий исходника

```
Get the kerning value between the given entry and the next entry in the sequence
@note The index used here is relative to the start of the text we were shaped from, even if we were only shaped from a sub-section of that text
@return The kerning, or an unset value if we couldn't get the kerning (eg, because you specified a merged ligature, or because the index is out-of-bounds)
```

<a id="sym-1569194"></a>

## FShapedGlyphSequence::GetSubSequence

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 485 · prototype

```
FShapedGlyphSequencePtr FShapedGlyphSequence::GetSubSequence(const int32 InStartIndex,const int32 InEndIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566234)

Комментарий исходника

```
Get a sub-sequence of the specified range
@note The indices used here are relative to the start of the text we were shaped from, even if we were only shaped from a sub-section of that text
@return The sub-sequence, or an null if the sub-sequence couldn't be created (eg, because you started or ended on a merged ligature, or because the range is out-of-bounds)
```

<a id="sym-1569195"></a>

## FShapedGlyphSequence::AddReferencedObjects

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 487 · prototype

```
void FShapedGlyphSequence::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566236)

<a id="sym-1569196"></a>

## FShapedGlyphSequence::FShapedGlyphSequence

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 491 · prototype

```
FShapedGlyphSequence::FShapedGlyphSequence(const FShapedGlyphSequence &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1569197"></a>

## FShapedGlyphSequence::operator =

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 492 · prototype

```
FShapedGlyphSequence & FShapedGlyphSequence::operator =(const FShapedGlyphSequence &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1569198"></a>

## FShapedGlyphSequence::HasFoundGlyphAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 495 · prototype

```
bool FShapedGlyphSequence::HasFoundGlyphAtOffset(FSlateFontCache & InFontCache,const int32 InHorizontalOffset,const FShapedGlyphEntry & InCurrentGlyph,const int32 InCurrentGlyphIndex,int32 & InOutCurrentOffset,const FShapedGlyphEntry * & OutMatchedGlyph) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566232)

Комментарий исходника

```
Helper function to share some common logic between the bound and unbound GetGlyphAtOffset functions
```

<a id="sym-1569199"></a>

## FShapedGlyphSequence::EnumerateLogicalGlyphsInSourceRange

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 504 · prototype

```
EEnumerateGlyphsResult FShapedGlyphSequence::EnumerateLogicalGlyphsInSourceRange(const int32 InStartIndex,const int32 InEndIndex,const FForEachShapedGlyphEntryCallback & InGlyphCallback) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566237)

<a id="sym-1569200"></a>

## FShapedGlyphSequence::EnumerateVisualGlyphsInSourceRange

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 505 · prototype

```
EEnumerateGlyphsResult FShapedGlyphSequence::EnumerateVisualGlyphsInSourceRange(const int32 InStartIndex,const int32 InEndIndex,const FForEachShapedGlyphEntryCallback & InGlyphCallback) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566238)

<a id="sym-1569201"></a>

## FShapedGlyphSequence::FSourceIndexToGlyphData::FSourceIndexToGlyphData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 510 · function

```
FShapedGlyphSequence::FSourceIndexToGlyphData::FSourceIndexToGlyphData()
```

AST · строки 510–514

```
511 Инициализирует — : GlyphIndex(INDEX_NONE) , AdditionalGlyphIndices()
513 Пустое тело функции.
```

<a id="sym-1569202"></a>

## FShapedGlyphSequence::FSourceIndexToGlyphData::FSourceIndexToGlyphData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 516 · function

```
FShapedGlyphSequence::FSourceIndexToGlyphData::FSourceIndexToGlyphData(const int32 InGlyphIndex)
```

AST · строки 516–520

```
517 Инициализирует — : GlyphIndex(InGlyphIndex) , AdditionalGlyphIndices()
519 Пустое тело функции.
```

<a id="sym-1569203"></a>

## FShapedGlyphSequence::FSourceIndexToGlyphData::IsValid

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 522 · function

```
bool FShapedGlyphSequence::FSourceIndexToGlyphData::IsValid() const
```

Результат определяет оператор != для левого операнда GlyphIndex и правого операнда INDEX_NONE.

AST · строки 522–525

```
524 Возвращает GlyphIndex != INDEX_NONE
```

<a id="sym-1569204"></a>

## FShapedGlyphSequence::FSourceIndexToGlyphData::GetLowestGlyphIndex

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 527 · function

```
int32 FShapedGlyphSequence::FSourceIndexToGlyphData::GetLowestGlyphIndex() const
```

AST · строки 527–530

```
529 Возвращает GlyphIndex
```

<a id="sym-1569205"></a>

## FShapedGlyphSequence::FSourceIndexToGlyphData::GetHighestGlyphIndex

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 532 · function

```
int32 FShapedGlyphSequence::FSourceIndexToGlyphData::GetHighestGlyphIndex() const
```

AST · строки 532–535

```
534 Возвращает (AdditionalGlyphIndices.Num() > 0) ? AdditionalGlyphIndices.Last() : GlyphIndex
```

<a id="sym-1569206"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::FSourceIndicesToGlyphData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 545 · function

```
FShapedGlyphSequence::FSourceIndicesToGlyphData::FSourceIndicesToGlyphData(const FSourceTextRange & InSourceTextRange)
```

AST · строки 545–550

```
546 Инициализирует — : SourceTextRange(InSourceTextRange) , GlyphDataArray()
549 Вызывает GlyphDataArray.SetNum(InSourceTextRange.TextLen)
```

<a id="sym-1569207"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::GetSourceTextStartIndex

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 552 · function

```
int32 FShapedGlyphSequence::FSourceIndicesToGlyphData::GetSourceTextStartIndex() const
```

AST · строки 552–555

```
554 Возвращает SourceTextRange.TextStart
```

<a id="sym-1569208"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::GetSourceTextEndIndex

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 557 · function

```
int32 FShapedGlyphSequence::FSourceIndicesToGlyphData::GetSourceTextEndIndex() const
```

AST · строки 557–560

```
559 Возвращает SourceTextRange.TextStart + SourceTextRange.TextLen
```

<a id="sym-1569209"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::GetGlyphData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 562 · function

```
FSourceIndexToGlyphData * FShapedGlyphSequence::FSourceIndicesToGlyphData::GetGlyphData(const int32 InSourceTextIndex)
```

AST · строки 562–566

```
564 Объявляет — const int32 InternalIndex = InSourceTextIndex - SourceTextRange.TextStart;
565 Возвращает (GlyphDataArray.IsValidIndex(InternalIndex)) ? &GlyphDataArray[InternalIndex] : nullptr
```

<a id="sym-1569210"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::GetGlyphData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 568 · function

```
const FSourceIndexToGlyphData * FShapedGlyphSequence::FSourceIndicesToGlyphData::GetGlyphData(const int32 InSourceTextIndex) const
```

AST · строки 568–572

```
570 Объявляет — const int32 InternalIndex = InSourceTextIndex - SourceTextRange.TextStart;
571 Возвращает (GlyphDataArray.IsValidIndex(InternalIndex)) ? &GlyphDataArray[InternalIndex] : nullptr
```

<a id="sym-1569211"></a>

## FShapedGlyphSequence::FSourceIndicesToGlyphData::GetAllocatedSize

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 574 · function

```
SIZE_T FShapedGlyphSequence::FSourceIndicesToGlyphData::GetAllocatedSize() const
```

Возвращает результат GlyphDataArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает GlyphDataArray.GetAllocatedSize()
```

<a id="sym-1569212"></a>

## FCharacterList::FCharacterList

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 669 · prototype

```
FCharacterList::FCharacterList(const FSlateFontKey & InFontKey,FSlateFontCache & InFontCache)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566239)

<a id="sym-1569213"></a>

## FCharacterList::GetCharacter

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 680 · prototype

```
const FCharacterEntry & FCharacterList::GetCharacter(TCHAR Character,const EFontFallback MaxFontFallback)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566246)

Комментарий исходника

```
Gets data about how to render and measure a character.
Caching and atlasing it if needed.
Subsequent calls may invalidate previous pointers.

@param Character			The character to get
@param MaxFontFallback	The maximum fallback level that can be used when resolving glyphs
@return				Data about the character
```

<a id="sym-1569214"></a>

## FCharacterList::IsStale

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 684 · prototype

```
bool FCharacterList::IsStale() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566240)

Комментарий исходника

```
Check to see if our cached data is potentially stale for our font
```

<a id="sym-1569215"></a>

## FCharacterList::GetKerning

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 695 · prototype

```
int8 FCharacterList::GetKerning(TCHAR FirstChar,TCHAR SecondChar,const EFontFallback MaxFontFallback)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566241)

Комментарий исходника

```
Gets a kerning value for a pair of characters

@param FirstChar			The first character in the pair
@param SecondChar		The second character in the pair
@param MaxFontFallback	The maximum fallback level that can be used when resolving glyphs
@return The kerning value
```

<a id="sym-1569216"></a>

## FCharacterList::GetKerning

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 704 · prototype

```
int8 FCharacterList::GetKerning(const FCharacterEntry & FirstCharacterEntry,const FCharacterEntry & SecondCharacterEntry)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566242)

Комментарий исходника

```
Gets a kerning value for a pair of character entries

@param FirstCharacterEntry	The first character entry in the pair
@param SecondCharacterEntry	The second character entry in the pair
@return The kerning value
```

<a id="sym-1569217"></a>

## FCharacterList::GetMaxHeight

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 709 · prototype

```
uint16 FCharacterList::GetMaxHeight() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566243)

Комментарий исходника

```
@return The global max height for any character in this font
```

<a id="sym-1569218"></a>

## FCharacterList::GetBaseline

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 716 · prototype

```
int16 FCharacterList::GetBaseline() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566244)

Комментарий исходника

```
Returns the baseline for the font used by this character 

@return The offset from the bottom of the max character height to the baseline. Be aware that the value will be negative.
```

<a id="sym-1569219"></a>

## FCharacterList::CanCacheCharacter

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 725 · prototype

```
bool FCharacterList::CanCacheCharacter(TCHAR Character,const EFontFallback MaxFontFallback) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566245)

Комментарий исходника

```
Returns whether the specified character is valid for caching (i.e. whether it matches the FontFallback level)

@param Character			The character to check
@param MaxFontFallback	The maximum fallback level that can be used when resolving glyphs
```

<a id="sym-1569220"></a>

## FCharacterList::CacheCharacter

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 732 · prototype

```
const FCharacterEntry * FCharacterList::CacheCharacter(TCHAR Character)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566247)

Комментарий исходника

```
Caches a new character

@param Character	The character to cache
```

<a id="sym-1569221"></a>

## FSlateFontCache::FSlateFontCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 767 · prototype

```
FSlateFontCache::FSlateFontCache(TSharedRef<ISlateFontAtlasFactory> InFontAtlasFactory,ESlateTextureAtlasThreadId InOwningThread)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566248)

Комментарий исходника

```
Constructor

@param InTextureSize The size of the atlas texture
@param InFontAlas	Platform specific font atlas resource
```

<a id="sym-1569222"></a>

## FSlateFontCache::~FSlateFontCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 768 · prototype

```
FSlateFontCache::~FSlateFontCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566249)

<a id="sym-1569223"></a>

## FSlateFontCache::GetNumAtlasPages

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 771 · prototype

```
int32 FSlateFontCache::GetNumAtlasPages() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566250)

Комментарий исходника

```
ISlateAtlasProvider
```

<a id="sym-1569224"></a>

## FSlateFontCache::GetAtlasPageResource

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 772 · prototype

```
FSlateShaderResource * FSlateFontCache::GetAtlasPageResource(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566251)

<a id="sym-1569225"></a>

## FSlateFontCache::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 773 · prototype

```
bool FSlateFontCache::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566252)

<a id="sym-1569226"></a>

## FSlateFontCache::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 775 · prototype

```
FAtlasSlotInfo FSlateFontCache::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566253)

<a id="sym-1569227"></a>

## FSlateFontCache::ShapeBidirectionalText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 791 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeBidirectionalText(const FString & InText,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566261)

Комментарий исходника

```
Performs text shaping on the given string using the given font info. Returns you the shaped text sequence to use for text rendering via FSlateDrawElement::MakeShapedText.
When using the version which takes a start point and length, the text outside of the given range won't be shaped, but will provide context information to allow the shaping to function correctly.
ShapeBidirectionalText is used when you have text that may contain a mixture of LTR and RTL text runs.

@param InText				The string to shape
@param InTextStart			The start position of the text to shape
@param InTextLen				The length of the text to shape
@param InFontInfo			Information about the font that the string is drawn with
@param InFontScale			The scale to apply to the font
@param InBaseDirection		The overall reading direction of the text (see TextBiDi::ComputeBaseDirection). This will affect where some characters (such as brackets and quotes) are placed within the resultant shaped text
@param InTextShapingMethod	The text shaping method to use
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a text during shaping.
```

<a id="sym-1569228"></a>

## FSlateFontCache::ShapeBidirectionalText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 792 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeBidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InBaseDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566262)

<a id="sym-1569229"></a>

## FSlateFontCache::ShapeUnidirectionalText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 808 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeUnidirectionalText(const FString & InText,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566263)

Комментарий исходника

```
Performs text shaping on the given range of the string using the given font info. Returns you the shaped text sequence to use for text rendering via FSlateDrawElement::MakeShapedText.
When using the version which takes a start point and length, the text outside of the given range won't be shaped, but will provide context information to allow the shaping to function correctly.
ShapeUnidirectionalText is used when you have text that all reads in the same direction (either LTR or RTL).

@param InText				The string containing the sub-string to shape
@param InTextStart			The start position of the text to shape
@param InTextLen				The length of the text to shape
@param InFontInfo			Information about the font that the string is drawn with
@param InFontScale			The scale to apply to the font
@param InTextDirection		The reading direction of the text to shape (valid values are LeftToRight or RightToLeft)
@param InTextShapingMethod	The text shaping method to use
@param OutLoadingFontFaces	An array (if provided) that keeps track of the unique font faces that are loading for a text during shaping.
```

<a id="sym-1569230"></a>

## FSlateFontCache::ShapeUnidirectionalText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 809 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeUnidirectionalText(const TCHAR * InText,const int32 InTextStart,const int32 InTextLen,const FSlateFontInfo & InFontInfo,const float InFontScale,const TextBiDi::ETextDirection InTextDirection,const ETextShapingMethod InTextShapingMethod,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces=nullptr) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566264)

<a id="sym-1569231"></a>

## FSlateFontCache::ShapeOverflowEllipsisText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 814 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::ShapeOverflowEllipsisText(const FSlateFontInfo & InFontInfo,const float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566273)

Комментарий исходника

```
Performs text shaping on the overflow glyph sequence for a given font. The overflow sequence is used to replace characters that are clipped
```

<a id="sym-1569232"></a>

## FSlateFontCache::GetCharacterList

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 823 · prototype

```
class:FCharacterList & FSlateFontCache::GetCharacterList(const FSlateFontInfo & InFontInfo,float FontScale,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings::NoOutline)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566265)

Комментарий исходника

```
Gets information for how to draw all non-shaped characters in the specified string. Caches characters as they are found

@param InFontInfo		Information about the font that the string is drawn with
@param FontScale			The scale to apply to the font
@param OutCharacterEntries	Populated array of character entries. Indices of characters in Text match indices in this array
```

<a id="sym-1569233"></a>

## FSlateFontCache::GetShapedGlyphFontAtlasData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 828 · prototype

```
FShapedGlyphFontAtlasData FSlateFontCache::GetShapedGlyphFontAtlasData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566266)

Комментарий исходника

```
Get the atlas information for the given shaped glyph. This information will be cached if required
```

<a id="sym-1569234"></a>

## FSlateFontCache::GetSdfGlyphFontAtlasData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 833 · prototype

```
FSdfGlyphFontAtlasData FSlateFontCache::GetSdfGlyphFontAtlasData(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566268)

Комментарий исходника

```
Get the atlas information and the scaled metrics of a given shaped sdf glyph. This information will be cached if required.
```

<a id="sym-1569235"></a>

## FSlateFontCache::GetOverflowEllipsisText

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 839 · prototype

```
FShapedGlyphSequenceRef FSlateFontCache::GetOverflowEllipsisText(const FSlateFontInfo & InFontInfo,const float InFontScale)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566272)

Комментарий исходника

```
Gets the overflow glyph sequence for a given font. The overflow sequence is used to replace characters that are clipped
```

<a id="sym-1569236"></a>

## FSlateFontCache::FlushObject

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 845 · prototype

```
void FSlateFontCache::FlushObject(const UObject * const InObject)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566288)

Комментарий исходника

```
Flush the given object out of the cache
```

<a id="sym-1569237"></a>

## FSlateFontCache::FlushCompositeFont

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 850 · prototype

```
void FSlateFontCache::FlushCompositeFont(const FCompositeFont & InCompositeFont)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566289)

Комментарий исходника

```
Flush the given composite font out of the cache
```

<a id="sym-1569238"></a>

## FSlateFontCache::ConditionalFlushCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 855 · prototype

```
bool FSlateFontCache::ConditionalFlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566296)

Комментарий исходника

```
Flush the cache if needed
```

<a id="sym-1569239"></a>

## FSlateFontCache::UpdateCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 860 · prototype

```
void FSlateFontCache::UpdateCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566297)

Комментарий исходника

```
Updates the texture used for rendering
```

<a id="sym-1569240"></a>

## FSlateFontCache::ReleaseResources

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 865 · prototype

```
void FSlateFontCache::ReleaseResources()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566300)

Комментарий исходника

```
Releases rendering resources
```

<a id="sym-1569241"></a>

## FSlateFontCache::OnReleaseResources

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 870 · function

```
FOnReleaseFontResources & FSlateFontCache::OnReleaseResources()
```

Границы Ctags · строки 870–870

```
870 Возвращает OnReleaseResourcesDelegate
```

<a id="sym-1569242"></a>

## FSlateFontCache::GetFontTexture

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 878 · function

```
ISlateFontTexture * FSlateFontCache::GetFontTexture(uint32 Index)
```

AST · строки 878–878

```
878 Возвращает &AllFontTextures[Index].Get()
```

<a id="sym-1569243"></a>

## FSlateFontCache::GetDefaultFontData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 887 · prototype

```
const FFontData & FSlateFontCache::GetDefaultFontData(const FSlateFontInfo & InFontInfo) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566274)

Комментарий исходника

```
Returns the font to use from the default typeface

@param InFontInfo	A descriptor of the font to get the default typeface for

@return The raw font data
```

<a id="sym-1569244"></a>

## FSlateFontCache::GetFontDataForCodepoint

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 898 · prototype

```
const FFontData & FSlateFontCache::GetFontDataForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint,float & OutScalingFactor) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566275)

Комментарий исходника

```
Returns the font to use from the typeface associated with the given codepoint

@param InFontInfo		A descriptor of the font to get the typeface for
@param InCodepoint		The codepoint to get the typeface associated with
@param OutScalingFactor	The scaling factor applied to characters rendered with the given font

@return The raw font data
```

<a id="sym-1569245"></a>

## FSlateFontCache::HasLoadedFontForCodepoint

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 908 · prototype

```
bool FSlateFontCache::HasLoadedFontForCodepoint(const FSlateFontInfo & InFontInfo,const UTF32CHAR InCodepoint) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566276)

Комментарий исходника

```
Returns true if the font to use from the typeface associated with the given codepoint is already loaded

@param InFontInfo		A descriptor of the font to get the typeface for
@param InCodepoint		The codepoint to get the typeface associated with

@return FontData is already loaded
```

<a id="sym-1569246"></a>

## FSlateFontCache::GetMaxCharacterHeight

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 918 · prototype

```
uint16 FSlateFontCache::GetMaxCharacterHeight(const FSlateFontInfo & InFontInfo,float FontScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566277)

Комментарий исходника

```
Returns the height of the largest character in the font. 

@param InFontInfo	A descriptor of the font to get character size for 
@param FontScale		The scale to apply to the font

@return The largest character height
```

<a id="sym-1569247"></a>

## FSlateFontCache::GetBaseline

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 928 · prototype

```
int16 FSlateFontCache::GetBaseline(const FSlateFontInfo & InFontInfo,float FontScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566278)

Комментарий исходника

```
Returns the baseline for the specified font.

@param InFontInfo	A descriptor of the font to get character size for 
@param FontScale		The scale to apply to the font

@return The offset from the bottom of the max character height to the baseline.
```

<a id="sym-1569248"></a>

## FSlateFontCache::GetUnderlineMetrics

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 938 · prototype

```
void FSlateFontCache::GetUnderlineMetrics(const FSlateFontInfo & InFontInfo,const float FontScale,int16 & OutUnderlinePos,int16 & OutUnderlineThickness) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566279)

Комментарий исходника

```
Get the underline metrics for the specified font.

@param InFontInfo			A descriptor of the font to get character size for
@param FontScale				The scale to apply to the font
@param OutUnderlinePos		The offset from the baseline to the center of the underline bar
@param OutUnderlineThickness	The thickness of the underline bar
```

<a id="sym-1569249"></a>

## FSlateFontCache::GetStrikeMetrics

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 948 · prototype

```
void FSlateFontCache::GetStrikeMetrics(const FSlateFontInfo & InFontInfo,const float FontScale,int16 & OutStrikeLinePos,int16 & OutStrikeLineThickness) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566280)

Комментарий исходника

```
Get the strike metrics for the specified font.

@param InFontInfo			A descriptor of the font to get character size for
@param FontScale				The scale to apply to the font
@param OutStrikeLinePos		The offset from the baseline to the center of the strike bar
@param OutStrikeLineThickness The thickness of the strike bar
```

<a id="sym-1569250"></a>

## FSlateFontCache::GetKerning

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 959 · prototype

```
int8 FSlateFontCache::GetKerning(const FFontData & InFontData,const float InSize,TCHAR First,TCHAR Second,float Scale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566281)

Комментарий исходника

```
Calculates the kerning amount for a pair of characters

@param InFontData	The font that used to draw the string with the first and second characters
@param InSize		The size of the font to draw
@param First			The first character in the pair
@param Second		The second character in the pair
@return The kerning amount, 0 if no kerning
```

<a id="sym-1569251"></a>

## FSlateFontCache::HasKerning

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 964 · prototype

```
bool FSlateFontCache::HasKerning(const FFontData & InFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566282)

Комментарий исходника

```
@return Whether or not the font used has kerning information
```

<a id="sym-1569252"></a>

## FSlateFontCache::CanLoadCodepoint

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 974 · prototype

```
bool FSlateFontCache::CanLoadCodepoint(const FFontData & InFontData,const UTF32CHAR InCodepoint,EFontFallback MaxFallbackLevel=EFontFallback::FF_NoFallback) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566283)

Комментарий исходника

```
Whether or not the specified character, within the specified font, can be loaded with the specified maximum font fallback level

@param InFontData		Information about the font to load
@param InCodepoint		The codepoint being loaded
@param MaxFallbackLevel	The maximum fallback level to try for the font
@return					Whether or not the character can be loaded
```

<a id="sym-1569253"></a>

## FSlateFontCache::GetFontAttributes

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 983 · prototype

```
const TSet<FName> & FSlateFontCache::GetFontAttributes(const FFontData & InFontData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566284)

Комментарий исходника

```
Returns the font attributes for the specified font.

@param InFontData	The font to get attributes for 

@return The font attributes for the specified font.
```

<a id="sym-1569254"></a>

## FSlateFontCache::GetAvailableFontSubFaces

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 990 · prototype

```
TArray<FString> FSlateFontCache::GetAvailableFontSubFaces(FFontFaceDataConstRef InMemory) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566285)

Комментарий исходника

```
Get the available sub-face data from the given font.
Typically there will only be one face unless this is a TTC/OTC font.
The index of the returned entry can be passed as InFaceIndex to the FFreeTypeFace constructor.
```

<a id="sym-1569255"></a>

## FSlateFontCache::GetAvailableFontSubFaces

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 991 · prototype

```
TArray<FString> FSlateFontCache::GetAvailableFontSubFaces(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566286)

<a id="sym-1569256"></a>

## FSlateFontCache::RequestFlushCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 996 · prototype

```
void FSlateFontCache::RequestFlushCache(const FString & FlushReason)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566287)

Комментарий исходника

```
Issues a request to clear all cached data from the cache
```

<a id="sym-1569257"></a>

## FSlateFontCache::FlushData

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1001 · prototype

```
void FSlateFontCache::FlushData()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566302)

Комментарий исходника

```
Clears just the cached font data, but leaves the atlases alone
```

<a id="sym-1569258"></a>

## FSlateFontCache::GetFontDataAssetResidentMemory

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1006 · prototype

```
SIZE_T FSlateFontCache::GetFontDataAssetResidentMemory(const UObject * FontDataAsset) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566303)

Комментарий исходника

```
Gets the allocated font face data for a font data asset
```

<a id="sym-1569259"></a>

## FSlateFontCache::EnsurePreprocessedFontGeometry

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1009 · prototype

```
bool FSlateFontCache::EnsurePreprocessedFontGeometry(FFontFaceDataRef FontFaceData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566304)

<a id="sym-1569260"></a>

## FSlateFontCache::FSlateFontCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1014 · prototype

```
FSlateFontCache::FSlateFontCache(const FSlateFontCache &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1569261"></a>

## FSlateFontCache::operator =

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1015 · prototype

```
FSlateFontCache & FSlateFontCache::operator =(const FSlateFontCache &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1569262"></a>

## FSlateFontCache::GetAllFontTexturesIndex

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1021 · prototype

```
int32 FSlateFontCache::GetAllFontTexturesIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566305)

Комментарий исходника

```
Returns the index for AllFontTextures array based on index in the concatenation of
GrayscaleFontAtlasIndices, ColorFontAtlasIndices, and MsdfFontAtlasIndices
```

<a id="sym-1569263"></a>

## FSlateFontCache::FlushCache

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1026 · prototype

```
bool FSlateFontCache::FlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566301)

Комментарий исходника

```
Clears all cached data from the cache
```

<a id="sym-1569264"></a>

## FSlateFontCache::FlushFontObjects

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1031 · prototype

```
void FSlateFontCache::FlushFontObjects()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566306)

Комментарий исходника

```
Clears out any pending UFont objects that were requested to be flushed
```

<a id="sym-1569265"></a>

## FSlateFontCache::HandleCultureChanged

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1034 · prototype

```
void FSlateFontCache::HandleCultureChanged()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566307)

Комментарий исходника

```
Called after the active culture has changed
```

<a id="sym-1569266"></a>

## FSlateFontCache::AddNewEntry

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1044 · prototype

```
bool FSlateFontCache::AddNewEntry(const FShapedGlyphEntry & InShapedGlyph,const FFontOutlineSettings & InOutlineSettings,FShapedGlyphFontAtlasData & OutAtlasData)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566258)

Комментарий исходника

```
Add a new entries into a cache atlas

@param InFontInfo	Information about the font being used for the characters
@param Characters	The characters to cache
@param FontScale		The font scale to use
@return true if the characters could be cached. false if the cache is full
```

<a id="sym-1569267"></a>

## FSlateFontCache::AddNewEntry

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1046 · prototype

```
bool FSlateFontCache::AddNewEntry(const FCharacterRenderData InRenderData,uint8 & OutTextureIndex,uint16 & OutGlyphX,uint16 & OutGlyphY,uint16 & OutGlyphWidth,uint16 & OutGlyphHeight,uint8 & OutPaddingOffset)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566259)

<a id="sym-1569268"></a>

## FSlateFontCache::ConditionalDumpFontCacheStats

Source/Runtime/SlateCore/Public/Fonts/FontCache.h, строка 1050 · prototype

```
void FSlateFontCache::ConditionalDumpFontCacheStats() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566294)

Комментарий исходника

```
Dump statistics about Font cache usage if needed
```

<a id="sym-1569269"></a>

## IFontFaceInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 25 · prototype

```
IFontFaceInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1569270"></a>

## IFontFaceInterface::GetFontFilename

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 33 · prototype

```
const FString & IFontFaceInterface::GetFontFilename() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569271"></a>

## IFontFaceInterface::GetHinting

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 36 · prototype

```
EFontHinting IFontFaceInterface::GetHinting() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569272"></a>

## IFontFaceInterface::GetLoadingPolicy

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 39 · prototype

```
EFontLoadingPolicy IFontFaceInterface::GetLoadingPolicy() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569273"></a>

## IFontFaceInterface::GetLayoutMethod

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 42 · prototype

```
EFontLayoutMethod IFontFaceInterface::GetLayoutMethod() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569274"></a>

## IFontFaceInterface::IsAscendOverridden

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 45 · prototype

```
bool IFontFaceInterface::IsAscendOverridden() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569275"></a>

## IFontFaceInterface::GetAscendOverriddenValue

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 48 · prototype

```
int32 IFontFaceInterface::GetAscendOverriddenValue() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569276"></a>

## IFontFaceInterface::IsDescendOverridden

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 51 · prototype

```
bool IFontFaceInterface::IsDescendOverridden() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569277"></a>

## IFontFaceInterface::GetDescendOverriddenValue

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 54 · prototype

```
int32 IFontFaceInterface::GetDescendOverriddenValue() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569278"></a>

## IFontFaceInterface::GetStrikeBrushHeightPercentage

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 57 · function

```
int32 IFontFaceInterface::GetStrikeBrushHeightPercentage() const
```

AST · строки 57–57

```
57 Возвращает 60
```

<a id="sym-1569279"></a>

## IFontFaceInterface::GetFontFaceData

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 60 · prototype

```
FFontFaceDataConstRef IFontFaceInterface::GetFontFaceData() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569280"></a>

## IFontFaceInterface::GetRasterizationSettings

Source/Runtime/SlateCore/Public/Fonts/FontFaceInterface.h, строка 63 · prototype

```
FFontRasterizationSettings IFontFaceInterface::GetRasterizationSettings() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569281"></a>

## FSlateFontMeasure::Create

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 17 · prototype

```
TSharedRef<FSlateFontMeasure> FSlateFontMeasure::Create(const TSharedRef<class FSlateFontCache> & FontCache)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566594)

<a id="sym-1569282"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 29 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(FStringView Text,const FSlateFontInfo & InFontInfo,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566596)

Комментарий исходника

```
Measures the width and height of a passed in string.  The height is the maximum height of the largest character in the font/size pair

@param Text			The string to measure
@param InFontInfo	Information about the font that the string is drawn with
@param FontScale	The scale to apply to the font
@return The width and height of the string.
```

<a id="sym-1569283"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 39 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(const FText & Text,const FSlateFontInfo & InFontInfo,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566597)

Комментарий исходника

```
Measures the width and height of a passed in text.  The height is the maximum height of the largest character in the font/size pair

@param Text			The text to measure
@param InFontInfo	Information about the font that the text is drawn with
@param FontScale	The scale to apply to the font
@return The width and height of the text.
```

<a id="sym-1569284"></a>

## FSlateFontMeasure::Measure

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 51 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateFontMeasure::Measure(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,bool IncludeKerningWithPrecedingChar=true,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566598)

Комментарий исходника

```
Measures the width and height of a passed in string.  The height is the maximum height of the largest character in the font/size pair

@param Text			The string to measure
@param StartIndex	The inclusive index to start measuring the string at
@param EndIndex		The inclusive index to stop measuring the string at
@param InFontInfo	Information about the font that the string is drawn with
@param FontScale	The scale to apply to the font
@return The width and height of the string.
```

<a id="sym-1569285"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 62 · prototype

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566599)

Комментарий исходника

```
Finds the last whole character index before the specified position in pixels along the string horizontally

@param String				The string to measure
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the last whole character before the specified horizontal offset
```

<a id="sym-1569286"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 73 · prototype

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566600)

Комментарий исходника

```
Finds the last whole character index before the specified position in pixels along the string horizontally

@param String				The string to measure
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the last whole character before the specified horizontal offset
```

<a id="sym-1569287"></a>

## FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 86 · prototype

```
int32 FSlateFontMeasure::FindLastWholeCharacterIndexBeforeOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar=true,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566601)

Комментарий исходника

```
Finds the last whole character index before the specified position in pixels along the text horizontally

@param Text			The text to measure
@param StartIndex	The inclusive index to start measuring the string at
@param EndIndex		The inclusive index to stop measuring the string at
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the last whole character before the specified horizontal offset
```

<a id="sym-1569288"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 97 · prototype

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566603)

Комментарий исходника

```
Finds the first whole character index after the specified position in pixels along the string horizontally

@param String				The string to measure
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the first whole character after the specified horizontal offset
```

<a id="sym-1569289"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 108 · prototype

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566602)

Комментарий исходника

```
Finds the first whole character index after the specified position in pixels along the string horizontally

@param String				The string to measure
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the first whole character after the specified horizontal offset
```

<a id="sym-1569290"></a>

## FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 121 · prototype

```
int32 FSlateFontMeasure::FindFirstWholeCharacterIndexAfterOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar=true,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566604)

Комментарий исходника

```
Finds the first whole character index after the specified position in pixels along the string horizontally

@param String				The string to measure
@param StartIndex	The inclusive index to start measuring the string at
@param EndIndex		The inclusive index to stop measuring the string at
@param InFontInfo	Information about the font used to draw the string
@param HorizontalOffset  Offset horizontally into the string, in pixels

@return The index of the first whole character after the specified horizontal offset
```

<a id="sym-1569291"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 134 · prototype

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(FStringView Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566605)

Комментарий исходника

```
Finds the character index at the specified position in pixels along the string horizontally

@param Text	The string to measure
@param FontName	The name of the font the string is drawn with
@param FontSize	The size of the font
@param HorizontalOffset  Offset horizontally into the string, in pixels
@param FontScale	The scale to apply to the font

@return The index of the character closest to the specified horizontal offset
```

<a id="sym-1569292"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 147 · prototype

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(const FText & Text,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566606)

Комментарий исходника

```
Finds the character index at the specified position in pixels along the text horizontally

@param Text	The text to measure
@param FontName	The name of the font the text is drawn with
@param FontSize	The size of the font
@param HorizontalOffset  Offset horizontally into the text, in pixels
@param FontScale	The scale to apply to the font

@return The index of the character closest to the specified horizontal offset
```

<a id="sym-1569293"></a>

## FSlateFontMeasure::FindCharacterIndexAtOffset

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 162 · prototype

```
int32 FSlateFontMeasure::FindCharacterIndexAtOffset(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,const int32 HorizontalOffset,bool IncludeKerningWithPrecedingChar=true,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566607)

Комментарий исходника

```
Finds the character index at the specified position in pixels along the string horizontally

@param Text	The string to measure
@param StartIndex	The inclusive index to start measuring the string at
@param EndIndex		The inclusive index to stop measuring the string at
@param FontName	The name of the font the string is drawn with
@param FontSize	The size of the font
@param HorizontalOffset  Offset horizontally into the string, in pixels
@param FontScale	The scale to apply to the font

@return The index of the character closest to the specified horizontal offset
```

<a id="sym-1569294"></a>

## FSlateFontMeasure::GetMaxCharacterHeight

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 172 · prototype

```
uint16 FSlateFontMeasure::GetMaxCharacterHeight(const FSlateFontInfo & InFontInfo,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566610)

Комментарий исходника

```
Returns the height of the largest character in the font. 

@param InFontInfo	A descriptor of the font to get character size for 
@param FontScale		The scale to apply to the font

@return The largest character height
```

<a id="sym-1569295"></a>

## FSlateFontMeasure::GetKerning

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 184 · prototype

```
int8 FSlateFontMeasure::GetKerning(const FSlateFontInfo & InFontInfo,float FontScale,TCHAR PreviousCharacter,TCHAR CurrentCharacter) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566611)

Комментарий исходника

```
Returns the kerning value for the specified pair of characters.

@param InFontInfo           A descriptor of the font to get kerning for
@param FontScale            The scale to apply to the font
@param PreviousCharacter    The character preceding the current character that you want to measure kerning for
@param CurrentCharacter     The current character to you to measure kerning for when precede by the specified PreviousCharacter

@return the kerning value used between the two specified characters
```

<a id="sym-1569296"></a>

## FSlateFontMeasure::GetBaseline

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 194 · prototype

```
int16 FSlateFontMeasure::GetBaseline(const FSlateFontInfo & InFontInfo,float FontScale=1.0f) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566612)

Комментарий исходника

```
Returns the baseline for the specified font.

@param InFontInfo	A descriptor of the font to get character size for 
@param FontScale		The scale to apply to the font

@return The offset from the bottom of the max character height to the baseline.
```

<a id="sym-1569297"></a>

## FSlateFontMeasure::FlushCache

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 196 · prototype

```
void FSlateFontMeasure::FlushCache()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566613)

<a id="sym-1569298"></a>

## FSlateFontMeasure::FSlateFontMeasure

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 201 · prototype

```
FSlateFontMeasure::FSlateFontMeasure(const TSharedRef<class FSlateFontCache> & InFontCache)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566595)

<a id="sym-1569299"></a>

## FSlateFontMeasure::MeasureStringInternal

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 228 · prototype

```
FVector2f FSlateFontMeasure::MeasureStringInternal(FStringView Text,int32 StartIndex,int32 EndIndex,const FSlateFontInfo & InFontInfo,bool IncludeKerningWithPrecedingChar,float FontScale,int32 StopAfterHorizontalOffset,ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566608)

Комментарий исходника

```
Measures a string, optionally stopped after the specified horizontal offset in pixels is reached

@param Text	The string to measure
@param StartIndex	The inclusive index to start measuring the string at
@param EndIndex	The inclusive index to stop measuring the string at
@param FontName	The name of the font the string is drawn with
@param FontSize	The size of the font
@param StopAfterHorizontalOffset  Offset horizontally into the string to stop measuring characters after, in pixels (or INDEX_NONE)
@param CharIndexFormat  Behavior to use for StopAfterHorizontalOffset
@param OutCharacterIndex  The index of the last character processed (used with StopAfterHorizontalOffset)
@param FontScale	The scale to apply when measuring the text

@return The width and height of the string.
```

<a id="sym-1569300"></a>

## FSlateFontMeasure::FindOrAddMeasureCache

Source/Runtime/SlateCore/Public/Fonts/FontMeasure.h, строка 233 · prototype

```
FMeasureCache * FSlateFontMeasure::FindOrAddMeasureCache(const FSlateFontInfo & InFontInfo,const float InFontScale) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566609)

Комментарий исходника

```
Check to see if there's an existing cached measurement, or failing that, add a new entry so that we can cache a new measurement
```

<a id="sym-1569301"></a>

## IFontProviderInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/SlateCore/Public/Fonts/FontProviderInterface.h, строка 25 · prototype

```
IFontProviderInterface::GENERATED_IINTERFACE_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1569302"></a>

## IsSdfFontRasterizationMode

Source/Runtime/SlateCore/Public/Fonts/FontRasterizationMode.h, строка 26 · function

```
bool IsSdfFontRasterizationMode(EFontRasterizationMode Mode)
```

AST · строки 26–38

```
28 Выбор ветви — switch (Mode)
30   Ветка EFontRasterizationMode::Msdf
31   Ветка EFontRasterizationMode::Sdf
32   Ветка EFontRasterizationMode::SdfApproximation
33     Возвращает true
34   Ветка EFontRasterizationMode::Bitmap
35   Ветка default
36     Возвращает false
```

<a id="sym-1569303"></a>

## FFontSdfSettings::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Fonts/FontSdfSettings.h, строка 15 · prototype

```
FFontSdfSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1569304"></a>

## FFontSdfSettings::GetClampedPpem

Source/Runtime/SlateCore/Public/Fonts/FontSdfSettings.h, строка 22 · function

```
int32 FFontSdfSettings::GetClampedPpem() const
```

AST · строки 22–25

```
24 Возвращает FMath::Clamp(AlignArbitrary(BasePpem, 4), 8, 256)
```

<a id="sym-1569305"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReleaseFontResources,const class FSlateFontCache &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReleaseFontResources,const class FSlateFontCache &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1569306"></a>

## FSlateFontKey::FSlateFontKey

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 24 · function

```
FSlateFontKey::FSlateFontKey(const FSlateFontInfo & InInfo,const FFontOutlineSettings & InFontOutlineSettings,const float InScale)
```

AST · строки 24–33

```
25 Инициализирует — : FontInfo( InInfo ) , OutlineSettings(InFontOutlineSettings) , Scale( InScale ) , KeyHash( 0 )
30 Записывает в KeyHash значение HashCombine(KeyHash, GetLegacyTypeHash(FontInfo))
31 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(OutlineSettings))
32 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Scale))
```

<a id="sym-1569307"></a>

## FSlateFontKey::GetFontInfo

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 35 · function

```
const FSlateFontInfo & FSlateFontKey::GetFontInfo() const
```

Границы Ctags · строки 35–38

```
37 Возвращает FontInfo
```

<a id="sym-1569308"></a>

## FSlateFontKey::GetScale

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 40 · function

```
float FSlateFontKey::GetScale() const
```

AST · строки 40–43

```
42 Возвращает Scale
```

<a id="sym-1569309"></a>

## FSlateFontKey::GetFontOutlineSettings

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 45 · function

```
const FFontOutlineSettings & FSlateFontKey::GetFontOutlineSettings() const
```

Границы Ctags · строки 45–48

```
47 Возвращает OutlineSettings
```

<a id="sym-1569310"></a>

## FSlateFontKey::IsIdenticalToForCaching

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 50 · function

```
bool FSlateFontKey::IsIdenticalToForCaching(const FSlateFontKey & Other) const
```

AST · строки 50–55

```
52 Возвращает FontInfo.IsLegacyIdenticalTo(Other.FontInfo) && OutlineSettings.IsIdenticalToForCaching(Other.OutlineSettings) && Scale == Other.Scale
```

<a id="sym-1569311"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 57 · function

```
uint32 GetTypeHash(const FSlateFontKey & Key)
```

AST · строки 57–60

```
59 Возвращает Key.KeyHash
```

<a id="sym-1569312"></a>

## FSlateFontKeyFuncs::GetSetKey

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 80 · function

```
const FSlateFontKey & FSlateFontKeyFuncs::GetSetKey(ElementInitType Element)
```

Границы Ctags · строки 80–83

```
82 Возвращает Element.Key
```

<a id="sym-1569313"></a>

## FSlateFontKeyFuncs::Matches

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 85 · function

```
bool FSlateFontKeyFuncs::Matches(const FSlateFontKey & A,const FSlateFontKey & B)
```

Возвращает результат A.IsIdenticalToForCaching с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает A.IsIdenticalToForCaching(B)
```

<a id="sym-1569314"></a>

## FSlateFontKeyFuncs::GetKeyHash

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 90 · function

```
uint32 FSlateFontKeyFuncs::GetKeyHash(const FSlateFontKey & Identifier)
```

Возвращает результат GetTypeHash с аргументами Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetTypeHash(Identifier)
```

<a id="sym-1569315"></a>

## ISlateFontTexture::~ISlateFontTexture

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 138 · prototype

```
ISlateFontTexture::~ISlateFontTexture()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569316"></a>

## ISlateFontTexture::GetSlateTexture

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 143 · prototype

```
class:FSlateShaderResource * ISlateFontTexture::GetSlateTexture() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569317"></a>

## ISlateFontTexture::GetEngineTexture

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 148 · prototype

```
class:FTextureResource * ISlateFontTexture::GetEngineTexture()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569318"></a>

## ISlateFontTexture::GetContentType

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 153 · prototype

```
ESlateFontAtlasContentType ISlateFontTexture::GetContentType() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569319"></a>

## ISlateFontTexture::ReleaseRenderingResources

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 158 · prototype

```
void ISlateFontTexture::ReleaseRenderingResources()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569320"></a>

## ISlateFontTexture::GetAtlasDataCopy

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 166 · prototype

```
void ISlateFontTexture::GetAtlasDataCopy(TArray<uint8> & OutData) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569321"></a>

## FSlateFontAtlas::FSlateFontAtlas

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 175 · prototype

```
FSlateFontAtlas::FSlateFontAtlas(uint32 InWidth,uint32 InHeight,ESlateFontAtlasContentType InContentType,ESlateTextureAtlasPaddingStyle InPaddingStyle)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566615)

<a id="sym-1569322"></a>

## FSlateFontAtlas::~FSlateFontAtlas

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 176 · prototype

```
FSlateFontAtlas::~FSlateFontAtlas()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566616)

<a id="sym-1569323"></a>

## FSlateFontAtlas::GetContentType

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 179 · prototype

```
ESlateFontAtlasContentType FSlateFontAtlas::GetContentType() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566617)

Комментарий исходника

```
~ Begin ISlateFontTexture interface
```

<a id="sym-1569324"></a>

## FSlateFontAtlas::GetAtlasTexture

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 180 · function

```
FSlateShaderResource * FSlateFontAtlas::GetAtlasTexture() const
```

Возвращает результат GetSlateTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает GetSlateTexture()
```

<a id="sym-1569325"></a>

## FSlateFontAtlas::ReleaseRenderingResources

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 181 · function

```
void FSlateFontAtlas::ReleaseRenderingResources()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–181

```
181 Вызывает ReleaseResources()
```

<a id="sym-1569326"></a>

## FSlateFontAtlas::GetAtlasDataCopy

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 182 · prototype

```
void FSlateFontAtlas::GetAtlasDataCopy(TArray<uint8> & OutData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566618)

<a id="sym-1569327"></a>

## FSlateFontAtlas::Flush

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 188 · prototype

```
void FSlateFontAtlas::Flush()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566622)

Комментарий исходника

```
Flushes all cached data.
```

<a id="sym-1569328"></a>

## FSlateFontAtlas::AddCharacter

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 195 · prototype

```
const struct FAtlasedTextureSlot * FSlateFontAtlas::AddCharacter(const FCharacterRenderData & CharInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566619)

Комментарий исходника

```
Adds a character to the texture.

@param CharInfo	Information about the size of the character
```

<a id="sym-1569329"></a>

## FSlateFontAtlas::BeginDeferredAddCharacter

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 203 · prototype

```
bool FSlateFontAtlas::BeginDeferredAddCharacter(const int16 InSizeX,const int16 InSizeY,FDeferredCharacterRenderData & OutCharInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566620)

Комментарий исходника

```
Reserve a slot for a character but dont't update the texture yet.

@param InSizeX	Width of the character
@param InSizeY	Height of the character
```

<a id="sym-1569330"></a>

## FSlateFontAtlas::EndDeferredAddCharacter

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 210 · prototype

```
void FSlateFontAtlas::EndDeferredAddCharacter(const FDeferredCharacterRenderData & CharInfo)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566621)

Комментарий исходника

```
Update a character in the texture for already reserved or added slot.

@param CharInfo	Information about the location and size of the character
```

<a id="sym-1569331"></a>

## ISlateFontAtlasFactory::~ISlateFontAtlasFactory

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 219 · prototype

```
ISlateFontAtlasFactory::~ISlateFontAtlasFactory()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569332"></a>

## ISlateFontAtlasFactory::GetAtlasSize

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 220 · prototype

```
FIntPoint ISlateFontAtlasFactory::GetAtlasSize(ESlateFontAtlasContentType InContentType) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569333"></a>

## ISlateFontAtlasFactory::CreateFontAtlas

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 221 · prototype

```
TSharedRef<FSlateFontAtlas> ISlateFontAtlasFactory::CreateFontAtlas(ESlateFontAtlasContentType InContentType) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569334"></a>

## ISlateFontAtlasFactory::CreateNonAtlasedTexture

Source/Runtime/SlateCore/Public/Fonts/FontTypes.h, строка 222 · prototype

```
TSharedPtr<ISlateFontTexture> ISlateFontAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569335"></a>

## FFontOutlineSettings::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 38 · prototype

```
FFontOutlineSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1569336"></a>

## FFontOutlineSettings::FFontOutlineSettings

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 69 · function

```
FFontOutlineSettings::FFontOutlineSettings()
```

AST · строки 69–76

```
70 Инициализирует — : OutlineSize(0) , bMiteredCorners(false) , bSeparateFillAlpha(false) , bApplyOutlineToDropShadows(false) , OutlineMaterial(nullptr) , OutlineColor(FLinearColor::Black)
76 Пустое тело функции.
```

<a id="sym-1569337"></a>

## FFontOutlineSettings::FFontOutlineSettings

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 78 · function

```
FFontOutlineSettings::FFontOutlineSettings(int32 InOutlineSize,FLinearColor InColor=FLinearColor::Black)
```

AST · строки 78–85

```
79 Инициализирует — : OutlineSize(InOutlineSize) , bMiteredCorners(false) , bSeparateFillAlpha(false) , bApplyOutlineToDropShadows(false) , OutlineMaterial(nullptr) , OutlineColor(InColor)
85 Пустое тело функции.
```

<a id="sym-1569338"></a>

## FFontOutlineSettings::IsIdenticalToForCaching

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 87 · function

```
bool FFontOutlineSettings::IsIdenticalToForCaching(const FFontOutlineSettings & Other) const
```

AST · строки 87–93

```
90 Возвращает OutlineSize == Other.OutlineSize && bMiteredCorners == Other.bMiteredCorners && bSeparateFillAlpha == Other.bSeparateFillAlpha
```

<a id="sym-1569339"></a>

## FFontOutlineSettings::IsIdenticalTo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 95 · function

```
bool FFontOutlineSettings::IsIdenticalTo(const FFontOutlineSettings & Other) const
```

AST · строки 95–104

```
97 Возвращает OutlineSize == Other.OutlineSize && bMiteredCorners == Other.bMiteredCorners && bSeparateFillAlpha == Other.bSeparateFillAlpha && bApplyOutlineToDropShadows == Other.bApplyOutlineToDropShadows && OutlineMaterial == Other.OutlineMaterial && OutlineColor == Other.OutlineColor
```

<a id="sym-1569340"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 106 · function

```
uint32 GetTypeHash(const FFontOutlineSettings & OutlineSettings)
```

AST · строки 106–114

```
108 Объявляет — uint32 Hash = 0;
110 Записывает в Hash значение HashCombine(Hash, GetTypeHash(OutlineSettings.OutlineSize))
111 Записывает в Hash значение HashCombine(Hash, GetTypeHash(OutlineSettings.bMiteredCorners))
112 Записывает в Hash значение HashCombine(Hash, GetTypeHash(OutlineSettings.bSeparateFillAlpha))
113 Возвращает Hash
```

<a id="sym-1569341"></a>

## FFontOutlineSettings::IsVisible

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 116 · function

```
bool FFontOutlineSettings::IsVisible() const
```

AST · строки 116–119

```
118 Возвращает OutlineSize > 0 && OutlineColor.A > 0
```

<a id="sym-1569342"></a>

## FFontOutlineSettings::Serialize

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 122 · prototype

```
bool FFontOutlineSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566703)

<a id="sym-1569343"></a>

## FFontOutlineSettings::PostSerialize

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 123 · prototype

```
void FFontOutlineSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566704)

<a id="sym-1569344"></a>

## FSlateFontInfo::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 148 · prototype

```
FSlateFontInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1569345"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 215 · prototype

```
FSlateFontInfo::FSlateFontInfo()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566705)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1569346"></a>

## FSlateFontInfo::~FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 218 · prototype

```
FSlateFontInfo::~FSlateFontInfo()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569347"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 227 · prototype

```
FSlateFontInfo::FSlateFontInfo(TSharedPtr<const FCompositeFont> InCompositeFont,const float InSize,const FName & InTypefaceFontName=NAME_None,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1567.md#sym-1566706)

Комментарий исходника

```
Creates and initializes a new instance with the specified font, size, and emphasis.

@param InCompositeFont The font instance to use.
@param InSize The size of the font.
@param InTypefaceFontName The name of the font to use from the default typeface (None will use the first entry)
```

<a id="sym-1569348"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 236 · prototype

```
FSlateFontInfo::FSlateFontInfo(const UObject * InFontObject,const float InSize,const FName & InTypefaceFontName=NAME_None,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1567.md#sym-1566707)

Комментарий исходника

```
Creates and initializes a new instance with the specified font, size, and emphasis.

@param InFontObject The font instance to use.
@param InSize The size of the font.
@param InFamilyFontName The name of the font to use from the default typeface (None will use the first entry)
```

<a id="sym-1569349"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 246 · prototype

```
FSlateFontInfo::FSlateFontInfo(const FString & InFontName,float InSize,EFontHinting InHinting=EFontHinting::Default,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1567.md#sym-1566708)

Комментарий исходника

```
Creates and initializes a new instance with the specified font name and size.

@param InFontName The name of the font.
@param InSize The size of the font.
@param InHinting The type of hinting to use for the font.
```

<a id="sym-1569350"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 256 · prototype

```
FSlateFontInfo::FSlateFontInfo(const FName & InFontName,float InSize,EFontHinting InHinting=EFontHinting::Default)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566709)

Комментарий исходника

```
Creates and initializes a new instance with the specified font name and size.

@param InFontName The name of the font.
@param InSize The size of the font.
@param InHinting The type of hinting to use for the font.
```

<a id="sym-1569351"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 266 · prototype

```
FSlateFontInfo::FSlateFontInfo(const ANSICHAR * InFontName,float InSize,EFontHinting InHinting=EFontHinting::Default)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566710)

Комментарий исходника

```
Creates and initializes a new instance with the specified font name and size.

@param InFontName The name of the font.
@param InSize The size of the font.
@param InHinting The type of hinting to use for the font.
```

<a id="sym-1569352"></a>

## FSlateFontInfo::FSlateFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 276 · prototype

```
FSlateFontInfo::FSlateFontInfo(const WIDECHAR * InFontName,float InSize,EFontHinting InHinting=EFontHinting::Default)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566711)

Комментарий исходника

```
Creates and initializes a new instance with the specified font name and size.

@param InFontName The name of the font.
@param InSize The size of the font.
@param InHinting The type of hinting to use for the font.
```

<a id="sym-1569353"></a>

## FSlateFontInfo::IsLegacyIdenticalTo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 283 · function

```
bool FSlateFontInfo::IsLegacyIdenticalTo(const FSlateFontInfo & Other) const
```

AST · строки 283–290

```
285 Возвращает FontObject == Other.FontObject && OutlineSettings.IsIdenticalToForCaching(Other.OutlineSettings) && CompositeFont == Other.CompositeFont && TypefaceFontName == Other.TypefaceFontName && GetClampSize() == Other.GetClampSize()
```

<a id="sym-1569354"></a>

## FSlateFontInfo::IsIdenticalTo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 292 · function

```
bool FSlateFontInfo::IsIdenticalTo(const FSlateFontInfo & Other) const
```

AST · строки 292–304

```
294 Возвращает FontObject == Other.FontObject && FontMaterial == Other.FontMaterial && OutlineSettings.IsIdenticalTo(Other.OutlineSettings) && CompositeFont == Other.CompositeFont && TypefaceFontName == Other.TypefaceFontName && Size == Other.Size && LetterSpacing == Other.LetterSpacing && SkewAmount == Other.SkewAmount && bForceMonospaced == Other.bForceMonospaced && (bForceMonospaced ? MonospacedWidth == Other.MonospacedWidth : true)
```

<a id="sym-1569355"></a>

## FSlateFontInfo::operator ==

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 306 · function

```
bool FSlateFontInfo::operator ==(const FSlateFontInfo & Other) const
```

Возвращает результат IsIdenticalTo с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает IsIdenticalTo(Other)
```

<a id="sym-1569356"></a>

## FSlateFontInfo::HasValidFont

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 314 · prototype

```
bool FSlateFontInfo::HasValidFont() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566712)

Комментарий исходника

```
Check to see whether this font info has a valid composite font pointer set (either directly or via a UFont)
```

<a id="sym-1569357"></a>

## FSlateFontInfo::GetCompositeFont

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 320 · prototype

```
const FCompositeFont * FSlateFontInfo::GetCompositeFont() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566713)

Комментарий исходника

```
Get the composite font pointer associated with this font info (either directly or via a UFont)
@note This function will return the fallback font if this font info itself does not contain a valid font. If you want to test whether this font info is empty, use HasValidFont
```

<a id="sym-1569358"></a>

## FSlateFontInfo::GetClampSize

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 323 · prototype

```
float FSlateFontInfo::GetClampSize() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566717)

Комментарий исходника

```
Get the font size clamp for the font renderer (on 16bits)
```

<a id="sym-1569359"></a>

## FSlateFontInfo::GetClampSkew

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 326 · prototype

```
float FSlateFontInfo::GetClampSkew() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566718)

Комментарий исходника

```
Get the skew amount clamp for the text shaper
```

<a id="sym-1569360"></a>

## GetLegacyTypeHash

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 332 · function

```
uint32 GetLegacyTypeHash(const FSlateFontInfo & FontInfo)
```

AST · строки 332–340

```
334 Объявляет — uint32 Hash = 0;
335 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.FontObject))
336 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.CompositeFont))
337 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.TypefaceFontName))
338 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.GetClampSize()))
339 Возвращает Hash
```

<a id="sym-1569361"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 350 · function

```
uint32 GetTypeHash(const FSlateFontInfo & FontInfo)
```

AST · строки 350–362

```
352 Объявляет — uint32 Hash = 0;
353 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.FontObject))
354 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.CompositeFont))
355 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.FontMaterial))
356 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.TypefaceFontName))
357 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.GetClampSize()))
358 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.LetterSpacing))
359 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.GetClampSkew()))
360 Записывает в Hash значение HashCombine(Hash, GetTypeHash(FontInfo.OutlineSettings))
361 Возвращает Hash
```

<a id="sym-1569362"></a>

## FSlateFontInfo::PostSerialize

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 368 · prototype

```
void FSlateFontInfo::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566714)

Комментарий исходника

```
Used to upgrade legacy font into so that it uses composite fonts
```

<a id="sym-1569363"></a>

## FSlateFontInfo::AddReferencedObjects

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 371 · prototype

```
void FSlateFontInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566715)

<a id="sym-1569364"></a>

## FSlateFontInfo::UpgradeLegacyFontInfo

Source/Runtime/SlateCore/Public/Fonts/SlateFontInfo.h, строка 378 · prototype

```
void FSlateFontInfo::UpgradeLegacyFontInfo(FName LegacyFontName,EFontHinting LegacyHinting)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566716)

Комментарий исходника

```
Used to upgrade legacy font into so that it uses composite fonts
```

<a id="sym-1569365"></a>

## FUnicodeBlockRange::GetUnicodeBlockRanges

Source/Runtime/SlateCore/Public/Fonts/UnicodeBlockRange.h, строка 40 · prototype

```
TArrayView<const FUnicodeBlockRange> FUnicodeBlockRange::GetUnicodeBlockRanges()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566856)

Комментарий исходника

```
Returns an array containing all of the pre-defined block ranges
```

<a id="sym-1569366"></a>

## FUnicodeBlockRange::GetUnicodeBlockRange

Source/Runtime/SlateCore/Public/Fonts/UnicodeBlockRange.h, строка 43 · prototype

```
FUnicodeBlockRange FUnicodeBlockRange::GetUnicodeBlockRange(const EUnicodeBlockRange InBlockIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566857)

Комментарий исходника

```
Returns the block corresponding to the given enum
```

<a id="sym-1569367"></a>

## FUnicodeBlockRange::GetDisplayName

Source/Runtime/SlateCore/Public/Fonts/UnicodeBlockRange.h, строка 46 · function

```
FText FUnicodeBlockRange::GetDisplayName() const
```

AST · строки 46–49

```
48 Возвращает FText::AsLocalizable_Advanced(TEXT("UnicodeBlock"), DisplayNameKey, DisplayNameLiteral)
```

<a id="sym-1569368"></a>

## FUnicodeBlockRange::GetRange

Source/Runtime/SlateCore/Public/Fonts/UnicodeBlockRange.h, строка 52 · function

```
FInt32Range FUnicodeBlockRange::GetRange() const
```

AST · строки 52–55

```
54 Возвращает FInt32Range(FInt32Range::BoundsType::Inclusive(RangeLower), FInt32Range::BoundsType::Inclusive(RangeUpper))
```

<a id="sym-1569369"></a>

## FCursorReply::Unhandled

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 24 · function

```
FCursorReply FCursorReply::Unhandled()
```

Возвращает результат FCursorReply без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FCursorReply()
```

<a id="sym-1569370"></a>

## FCursorReply::Cursor

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 33 · function

```
FCursorReply FCursorReply::Cursor(EMouseCursor::Type InCursor)
```

Возвращает результат FCursorReply с аргументами  InCursor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FCursorReply( InCursor )
```

<a id="sym-1569371"></a>

## FCursorReply::GetCursorWindow

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 39 · function

```
TSharedPtr<SWindow> FCursorReply::GetCursorWindow() const
```

AST · строки 39–39

```
39 Возвращает CursorWindow
```

<a id="sym-1569372"></a>

## FCursorReply::GetCursorWidget

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 42 · function

```
TSharedPtr<SWidget> FCursorReply::GetCursorWidget() const
```

AST · строки 42–42

```
42 Возвращает CursorWidget
```

<a id="sym-1569373"></a>

## FCursorReply::GetCursorType

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 45 · function

```
EMouseCursor::Type FCursorReply::GetCursorType() const
```

AST · строки 45–45

```
45 Возвращает MouseCursor
```

<a id="sym-1569374"></a>

## FCursorReply::SetCursorWidget

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 48 · function

```
void FCursorReply::SetCursorWidget(TSharedPtr<SWindow> InCursorWindow,TSharedPtr<SWidget> InCursorWidget)
```

AST · строки 48–48

```
48 Записывает в CursorWindow значение InCursorWindow
48 Записывает в CursorWidget значение InCursorWidget
```

<a id="sym-1569375"></a>

## FCursorReply::FCursorReply

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 53 · function

```
FCursorReply::FCursorReply()
```

AST · строки 53–56

```
54 Инициализирует — : TReplyBase<FCursorReply>(false) , MouseCursor( EMouseCursor::Default )
56 Пустое тело функции.
```

<a id="sym-1569376"></a>

## FCursorReply::FCursorReply

Source/Runtime/SlateCore/Public/Input/CursorReply.h, строка 59 · function

```
FCursorReply::FCursorReply(EMouseCursor::Type InCursorType)
```

AST · строки 59–62

```
60 Инициализирует — : TReplyBase<FCursorReply>(true) , MouseCursor( InCursorType )
62 Пустое тело функции.
```

<a id="sym-1569377"></a>

## FDragDropOperation::FDragDropOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 27 · prototype

```
FDragDropOperation::FDragDropOperation()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566858)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1569378"></a>

## FDragDropOperation::~FDragDropOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 32 · prototype

```
FDragDropOperation::~FDragDropOperation()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566859)

Комментарий исходника

```
Destructor.
```

<a id="sym-1569379"></a>

## FDragDropOperation::IsOfType

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 35 · function

```
bool FDragDropOperation::IsOfType() const
```

AST · строки 35–38

```
37 Возвращает IsOfTypeImpl(TType::GetTypeId())
```

<a id="sym-1569380"></a>

## FDragDropOperation::AffectedByPointerEvent

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 46 · function

```
bool FDragDropOperation::AffectedByPointerEvent(const FPointerEvent & PointerEvent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1569381"></a>

## FDragDropOperation::OnDrop

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 54 · prototype

```
void FDragDropOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566860)

Комментарий исходника

```
Invoked when the drag and drop operation has ended.

@param bDropWasHandled   true when the drop was handled by some widget; false otherwise
@param MouseEvent        The mouse event which caused the on drop to be called.
```

<a id="sym-1569382"></a>

## FDragDropOperation::OnDragged

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 61 · prototype

```
void FDragDropOperation::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566861)

Комментарий исходника

```
Called when the mouse was moved during a drag and drop operation

@param DragDropEvent    The event that describes this drag drop operation.
```

<a id="sym-1569383"></a>

## FDragDropOperation::OnCursorQuery

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 64 · prototype

```
FCursorReply FDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566862)

Комментарий исходника

```
Allows drag/drop operations to override the current cursor
```

<a id="sym-1569384"></a>

## FDragDropOperation::GetDefaultDecorator

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 70 · function

```
TSharedPtr<SWidget> FDragDropOperation::GetDefaultDecorator() const
```

AST · строки 70–70

```
70 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1569385"></a>

## FDragDropOperation::GetDecoratorPosition

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 73 · function

```
FVector2D FDragDropOperation::GetDecoratorPosition() const
```

Возвращает результат FVector2D с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает FVector2D(0, 0)
```

<a id="sym-1569386"></a>

## FDragDropOperation::SetDecoratorVisibility

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 76 · prototype

```
void FDragDropOperation::SetDecoratorVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566863)

Комментарий исходника

```
Alters the visibility of the window
```

<a id="sym-1569387"></a>

## FDragDropOperation::IsExternalOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 79 · function

```
bool FDragDropOperation::IsExternalOperation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1569388"></a>

## FDragDropOperation::IsWindowlessOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 82 · function

```
bool FDragDropOperation::IsWindowlessOperation() const
```

Результат определяет оператор == для левого операнда bCreateNewWindow и правого операнда false.

AST · строки 82–82

```
82 Возвращает bCreateNewWindow == false
```

<a id="sym-1569389"></a>

## FDragDropOperation::SetCursorOverride

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 89 · prototype

```
void FDragDropOperation::SetCursorOverride(TOptional<EMouseCursor::Type> CursorType)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566864)

Комментарий исходника

```
Sets the cursor to override the drag drop operations cursor with so that a 
control can give temporary feedback, for example - a slashed circle telling 
the user 'this can't be dropped here'.
```

<a id="sym-1569390"></a>

## FDragDropOperation::IsOfTypeImpl

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 94 · function

```
bool FDragDropOperation::IsOfTypeImpl(const FString & Type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-1569391"></a>

## FDragDropOperation::GetTypeIdString

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 99 · function

```
FStringView FDragDropOperation::GetTypeIdString() const
```

Возвращает результат FStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FStringView()
```

<a id="sym-1569392"></a>

## FDragDropOperation::Construct

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 108 · prototype

```
void FDragDropOperation::Construct()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566865)

Комментарий исходника

```
Constructs the window and widget if applicable.
```

<a id="sym-1569393"></a>

## FDragDropOperation::CreateCursorDecoratorWindow

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 113 · prototype

```
void FDragDropOperation::CreateCursorDecoratorWindow()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566866)

Комментарий исходника

```
Creates a window for the cursor decorator.
```

<a id="sym-1569394"></a>

## FDragDropOperation::DestroyCursorDecoratorWindow

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 118 · prototype

```
void FDragDropOperation::DestroyCursorDecoratorWindow()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566867)

Комментарий исходника

```
Destroys the cursor decorator window.
```

<a id="sym-1569395"></a>

## FDragDropOperation::ConvertTo

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 120 · function

```
TSharedPtr<FDragDropOperation> FDragDropOperation::ConvertTo(const FString & TypeId)
```

AST · строки 120–123

```
122 Возвращает IsOfTypeImpl(TypeId) ? AsShared() : TSharedPtr<FDragDropOperation>()
```

<a id="sym-1569396"></a>

## FDragDropEvent::FDragDropEvent

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 154 · function

```
FDragDropEvent::FDragDropEvent(const FPointerEvent & InMouseEvent,const TSharedPtr<FDragDropOperation> InContent)
```

AST · строки 154–158

```
155 Инициализирует — : FPointerEvent( InMouseEvent ) , Content( InContent )
157 Пустое тело функции.
```

<a id="sym-1569397"></a>

## FDragDropEvent::GetOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 161 · function

```
TSharedPtr<FDragDropOperation> FDragDropEvent::GetOperation() const
```

AST · строки 161–164

```
163 Возвращает Content
```

<a id="sym-1569398"></a>

## FDragDropEvent::GetOperationAs

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 168 · prototype

```
TSharedPtr<OperationType> FDragDropEvent::GetOperationAs() const
```

[Разбор связанной реализации](symbols-1570.md#sym-1569410)

Комментарий исходника

```
@return the content being dragged if it matched the 'OperationType'; invalid Ptr otherwise.
```

<a id="sym-1569399"></a>

## FExternalDragOperation::FExternalDragOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 226 · function

```
FExternalDragOperation::FExternalDragOperation()
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1569400"></a>

## FExternalDragOperation::IsExternalOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 228 · function

```
bool FExternalDragOperation::IsExternalOperation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–228

```
228 Возвращает true
```

<a id="sym-1569401"></a>

## FExternalDragOperation::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 231 · prototype

```
FExternalDragOperation::DRAG_DROP_OPERATOR_TYPE(FExternalDragOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1569402"></a>

## FExternalDragOperation::NewFiles

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 236 · prototype

```
TSharedRef<FExternalDragOperation> FExternalDragOperation::NewFiles(TArray<FString> InFileNames)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566869)

Комментарий исходника

```
Creates a new external file drag operation
```

<a id="sym-1569403"></a>

## FExternalDragOperation::NewOperation

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 238 · prototype

```
TSharedRef<FExternalDragOperation> FExternalDragOperation::NewOperation(FString InText,TArray<FString> InFileNames)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566870)

Комментарий исходника

```
Creates a new external combined drag operation
```

<a id="sym-1569404"></a>

## FExternalDragOperation::HasText

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 241 · function

```
bool FExternalDragOperation::HasText() const
```

AST · строки 241–241

```
241 Возвращает !!(DragType & DragText)
```

<a id="sym-1569405"></a>

## FExternalDragOperation::HasFiles

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 243 · function

```
bool FExternalDragOperation::HasFiles() const
```

AST · строки 243–243

```
243 Возвращает !!(DragType & DragFiles)
```

<a id="sym-1569406"></a>

## FExternalDragOperation::GetText

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 246 · function

```
const FString & FExternalDragOperation::GetText() const
```

Границы Ctags · строки 246–246

```
246 Вызывает ensure(HasText())
246 Возвращает DraggedText
```

<a id="sym-1569407"></a>

## FExternalDragOperation::GetFiles

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 248 · function

```
const TArray<FString> & FExternalDragOperation::GetFiles() const
```

Границы Ctags · строки 248–248

```
248 Вызывает ensure(HasFiles())
248 Возвращает DraggedFileNames
```

<a id="sym-1569408"></a>

## FGameDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 266 · prototype

```
FGameDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FGameDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1569409"></a>

## FGameDragDropOperation::GetDecoratorPosition

Source/Runtime/SlateCore/Public/Input/DragAndDrop.h, строка 273 · prototype

```
FVector2D FGameDragDropOperation::GetDecoratorPosition() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566872)

<a id="sym-1569410"></a>

## FDragDropEvent::GetOperationAs

Source/Runtime/SlateCore/Public/Input/DragAndDrop.inl, строка 9 · function

```
TSharedPtr<OperationType> FDragDropEvent::GetOperationAs() const
```

AST · строки 9–19

```
11 Если (Content.IsValid() && Content->IsOfType<OperationType>())
13   Возвращает StaticCastSharedPtr<OperationType>(Content)
15 Иначе
17   Возвращает TSharedPtr<OperationType>()
```

<a id="sym-1569411"></a>

## FFocusEvent::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Input/Events.h, строка 52 · function

```
FFocusEvent::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 52–62

```
62 Пустое тело функции.
```

<a id="sym-1569412"></a>

## FFocusEvent::FFocusEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 69 · function

```
FFocusEvent::FFocusEvent(const EFocusCause InCause,uint32 InUserIndex)
```

AST · строки 69–72

```
70 Инициализирует — : Cause(InCause) , UserIndex(InUserIndex)
72 Пустое тело функции.
```

<a id="sym-1569413"></a>

## FFocusEvent::GetCause

Source/Runtime/SlateCore/Public/Input/Events.h, строка 79 · function

```
EFocusCause FFocusEvent::GetCause() const
```

AST · строки 79–82

```
81 Возвращает Cause
```

<a id="sym-1569414"></a>

## FFocusEvent::GetUser

Source/Runtime/SlateCore/Public/Input/Events.h, строка 89 · function

```
uint32 FFocusEvent::GetUser() const
```

AST · строки 89–92

```
91 Возвращает UserIndex
```

<a id="sym-1569415"></a>

## FCaptureLostEvent::FCaptureLostEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 113 · function

```
FCaptureLostEvent::FCaptureLostEvent()
```

AST · строки 113–116

```
114 Инициализирует — : UserIndex(0) , PointerIndex(0)
116 Пустое тело функции.
```

<a id="sym-1569416"></a>

## FCaptureLostEvent::FCaptureLostEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 118 · function

```
FCaptureLostEvent::FCaptureLostEvent(int32 InUserIndex,int32 InPointerIndex)
```

AST · строки 118–121

```
119 Инициализирует — : UserIndex(InUserIndex) , PointerIndex(InPointerIndex)
121 Пустое тело функции.
```

<a id="sym-1569417"></a>

## FVirtualPointerPosition::FVirtualPointerPosition

Source/Runtime/SlateCore/Public/Input/Events.h, строка 136 · function

```
FVirtualPointerPosition::FVirtualPointerPosition()
```

AST · строки 136–139

```
137 Инициализирует — : CurrentCursorPosition(FVector2f::ZeroVector) , LastCursorPosition(FVector2f::ZeroVector)
139 Пустое тело функции.
```

<a id="sym-1569418"></a>

## FVirtualPointerPosition::FVirtualPointerPosition

Source/Runtime/SlateCore/Public/Input/Events.h, строка 141 · function

```
FVirtualPointerPosition::FVirtualPointerPosition(const UE::Slate::FDeprecateVector2DParameter & InCurrentCursorPosition,const UE::Slate::FDeprecateVector2DParameter & InLastCursorPosition)
```

AST · строки 141–144

```
142 Инициализирует — : CurrentCursorPosition(InCurrentCursorPosition) , LastCursorPosition(InLastCursorPosition)
144 Пустое тело функции.
```

<a id="sym-1569419"></a>

## FInputEvent::FInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 163 · function

```
FInputEvent::FInputEvent()
```

AST · строки 163–170

```
164 Инициализирует — : ModifierKeys(FModifierKeysState()) , bIsRepeat(false) , UserIndex(0) , InputDeviceId(INPUTDEVICEID_NONE) , EventPath(nullptr) , EventTimestamp(FPlatformTime::Cycles64())
170 Пустое тело функции.
```

<a id="sym-1569420"></a>

## FInputEvent::FInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 178 · function

```
FInputEvent::FInputEvent(const FModifierKeysState & InModifierKeys,const int32 InUserIndex,const bool bInIsRepeat)
```

AST · строки 178–185

```
179 Инициализирует — : ModifierKeys(InModifierKeys) , bIsRepeat(bInIsRepeat) , UserIndex(InUserIndex) , InputDeviceId(FInputDeviceId::CreateFromInternalId(InUserIndex)) , EventPath(nullptr) , EventTimestamp(FPlatformTime::Cycles64())
185 Пустое тело функции.
```

<a id="sym-1569421"></a>

## FInputEvent::FInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 187 · function

```
FInputEvent::FInputEvent(const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,const bool bInIsRepeat)
```

AST · строки 187–196

```
188 Инициализирует — : ModifierKeys(InModifierKeys) , bIsRepeat(bInIsRepeat) , InputDeviceId(InDeviceId) , EventPath(nullptr) , EventTimestamp(FPlatformTime::Cycles64())
195 Записывает в UserIndex значение GetPlatformUserId().GetInternalId()
```

<a id="sym-1569422"></a>

## FInputEvent::~FInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 201 · prototype

```
FInputEvent::~FInputEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566875)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1569423"></a>

## FInputEvent::IsRepeat

Source/Runtime/SlateCore/Public/Input/Events.h, строка 210 · function

```
bool FInputEvent::IsRepeat() const
```

AST · строки 210–213

```
212 Возвращает bIsRepeat
```

<a id="sym-1569424"></a>

## FInputEvent::IsShiftDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 220 · function

```
bool FInputEvent::IsShiftDown() const
```

Возвращает результат ModifierKeys.IsShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает ModifierKeys.IsShiftDown()
```

<a id="sym-1569425"></a>

## FInputEvent::IsLeftShiftDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 228 · function

```
bool FInputEvent::IsLeftShiftDown() const
```

Возвращает результат ModifierKeys.IsLeftShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает ModifierKeys.IsLeftShiftDown()
```

<a id="sym-1569426"></a>

## FInputEvent::IsRightShiftDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 236 · function

```
bool FInputEvent::IsRightShiftDown() const
```

Возвращает результат ModifierKeys.IsRightShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает ModifierKeys.IsRightShiftDown()
```

<a id="sym-1569427"></a>

## FInputEvent::IsControlDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 244 · function

```
bool FInputEvent::IsControlDown() const
```

Возвращает результат ModifierKeys.IsControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает ModifierKeys.IsControlDown()
```

<a id="sym-1569428"></a>

## FInputEvent::IsLeftControlDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 252 · function

```
bool FInputEvent::IsLeftControlDown() const
```

Возвращает результат ModifierKeys.IsLeftControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает ModifierKeys.IsLeftControlDown()
```

<a id="sym-1569429"></a>

## FInputEvent::IsRightControlDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 260 · function

```
bool FInputEvent::IsRightControlDown() const
```

Возвращает результат ModifierKeys.IsRightControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает ModifierKeys.IsRightControlDown()
```

<a id="sym-1569430"></a>

## FInputEvent::IsAltDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 268 · function

```
bool FInputEvent::IsAltDown() const
```

Возвращает результат ModifierKeys.IsAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает ModifierKeys.IsAltDown()
```

<a id="sym-1569431"></a>

## FInputEvent::IsLeftAltDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 276 · function

```
bool FInputEvent::IsLeftAltDown() const
```

Возвращает результат ModifierKeys.IsLeftAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает ModifierKeys.IsLeftAltDown()
```

<a id="sym-1569432"></a>

## FInputEvent::IsRightAltDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 284 · function

```
bool FInputEvent::IsRightAltDown() const
```

Возвращает результат ModifierKeys.IsRightAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает ModifierKeys.IsRightAltDown()
```

<a id="sym-1569433"></a>

## FInputEvent::IsCommandDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 292 · function

```
bool FInputEvent::IsCommandDown() const
```

Возвращает результат ModifierKeys.IsCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает ModifierKeys.IsCommandDown()
```

<a id="sym-1569434"></a>

## FInputEvent::IsLeftCommandDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 300 · function

```
bool FInputEvent::IsLeftCommandDown() const
```

Возвращает результат ModifierKeys.IsLeftCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает ModifierKeys.IsLeftCommandDown()
```

<a id="sym-1569435"></a>

## FInputEvent::IsRightCommandDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 308 · function

```
bool FInputEvent::IsRightCommandDown() const
```

Возвращает результат ModifierKeys.IsRightCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает ModifierKeys.IsRightCommandDown()
```

<a id="sym-1569436"></a>

## FInputEvent::AreCapsLocked

Source/Runtime/SlateCore/Public/Input/Events.h, строка 316 · function

```
bool FInputEvent::AreCapsLocked() const
```

Возвращает результат ModifierKeys.AreCapsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает ModifierKeys.AreCapsLocked()
```

<a id="sym-1569437"></a>

## FInputEvent::GetModifierKeys

Source/Runtime/SlateCore/Public/Input/Events.h, строка 324 · function

```
const FModifierKeysState & FInputEvent::GetModifierKeys() const
```

Границы Ctags · строки 324–327

```
326 Возвращает ModifierKeys
```

<a id="sym-1569438"></a>

## FInputEvent::GetUserIndex

Source/Runtime/SlateCore/Public/Input/Events.h, строка 332 · function

```
uint32 FInputEvent::GetUserIndex() const
```

AST · строки 332–335

```
334 Возвращает UserIndex
```

<a id="sym-1569439"></a>

## FInputEvent::GetInputDeviceId

Source/Runtime/SlateCore/Public/Input/Events.h, строка 340 · function

```
FInputDeviceId FInputEvent::GetInputDeviceId() const
```

AST · строки 340–343

```
342 Возвращает InputDeviceId
```

<a id="sym-1569440"></a>

## FInputEvent::GetPlatformUserId

Source/Runtime/SlateCore/Public/Input/Events.h, строка 348 · function

```
FPlatformUserId FInputEvent::GetPlatformUserId() const
```

AST · строки 348–351

```
350 Возвращает IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InputDeviceId)
```

<a id="sym-1569441"></a>

## FInputEvent::GetEventTimestamp

Source/Runtime/SlateCore/Public/Input/Events.h, строка 356 · function

```
uint64 FInputEvent::GetEventTimestamp() const
```

AST · строки 356–359

```
358 Возвращает EventTimestamp
```

<a id="sym-1569442"></a>

## FInputEvent::GetMillisecondsSinceEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 364 · function

```
double FInputEvent::GetMillisecondsSinceEvent() const
```

AST · строки 364–367

```
366 Возвращает FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - EventTimestamp)
```

<a id="sym-1569443"></a>

## FInputEvent::FindGeometry

Source/Runtime/SlateCore/Public/Input/Events.h, строка 370 · prototype

```
FGeometry FInputEvent::FindGeometry(const TSharedRef<SWidget> & WidgetToFind) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566876)

Комментарий исходника

```
The event path provides additional context for handling
```

<a id="sym-1569444"></a>

## FInputEvent::GetWindow

Source/Runtime/SlateCore/Public/Input/Events.h, строка 372 · prototype

```
TSharedRef<SWindow> FInputEvent::GetWindow() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566877)

<a id="sym-1569445"></a>

## FInputEvent::SetEventPath

Source/Runtime/SlateCore/Public/Input/Events.h, строка 375 · function

```
void FInputEvent::SetEventPath(const FWidgetPath & InEventPath)
```

AST · строки 375–378

```
377 Записывает в EventPath значение &InEventPath
```

<a id="sym-1569446"></a>

## FInputEvent::GetEventPath

Source/Runtime/SlateCore/Public/Input/Events.h, строка 380 · function

```
const FWidgetPath * FInputEvent::GetEventPath() const
```

AST · строки 380–383

```
382 Возвращает EventPath
```

<a id="sym-1569447"></a>

## FInputEvent::ToText

Source/Runtime/SlateCore/Public/Input/Events.h, строка 385 · prototype

```
FText FInputEvent::ToText() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566878)

<a id="sym-1569448"></a>

## FInputEvent::IsPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 388 · prototype

```
bool FInputEvent::IsPointerEvent() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566879)

Комментарий исходника

```
Is this event a pointer event (touch or cursor).
```

<a id="sym-1569449"></a>

## FInputEvent::IsKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 391 · prototype

```
bool FInputEvent::IsKeyEvent() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566880)

Комментарий исходника

```
Is this event a key event.
```

<a id="sym-1569450"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 438 · prototype

```
FKeyEvent::FKeyEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566883)

Комментарий исходника

```
UStruct Constructor.  Not meant for normal usage.
```

<a id="sym-1569451"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 447 · prototype

```
FKeyEvent::FKeyEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const uint32 InUserIndex,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566884)

Комментарий исходника

```
Constructor.  Events are immutable once constructed.

@param  InKeyName  Character name
@param  InModifierKeys  Modifier key state for this event
@param  bInIsRepeat  True if this key is an auto-repeated keystroke
```

<a id="sym-1569452"></a>

## FKeyEvent::FKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 455 · prototype

```
FKeyEvent::FKeyEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode,const TOptional<int32> InOptionalSlateUserIndex=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-1567.md#sym-1566885)

<a id="sym-1569453"></a>

## FKeyEvent::~FKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 464 · prototype

```
FKeyEvent::~FKeyEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566886)

<a id="sym-1569454"></a>

## FKeyEvent::GetKey

Source/Runtime/SlateCore/Public/Input/Events.h, строка 471 · function

```
FKey FKeyEvent::GetKey() const
```

AST · строки 471–474

```
473 Возвращает Key
```

<a id="sym-1569455"></a>

## FKeyEvent::GetCharacter

Source/Runtime/SlateCore/Public/Input/Events.h, строка 481 · function

```
uint32 FKeyEvent::GetCharacter() const
```

AST · строки 481–484

```
483 Возвращает CharacterCode
```

<a id="sym-1569456"></a>

## FKeyEvent::GetKeyCode

Source/Runtime/SlateCore/Public/Input/Events.h, строка 491 · function

```
uint32 FKeyEvent::GetKeyCode() const
```

AST · строки 491–494

```
493 Возвращает KeyCode
```

<a id="sym-1569457"></a>

## FKeyEvent::ToText

Source/Runtime/SlateCore/Public/Input/Events.h, строка 496 · prototype

```
FText FKeyEvent::ToText() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566887)

<a id="sym-1569458"></a>

## FKeyEvent::IsKeyEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 498 · prototype

```
bool FKeyEvent::IsKeyEvent() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566888)

<a id="sym-1569459"></a>

## FAnalogInputEvent::FAnalogInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 535 · function

```
FAnalogInputEvent::FAnalogInputEvent()
```

AST · строки 535–539

```
536 Инициализирует — : FKeyEvent(FKey(), FModifierKeysState(), false, 0, 0, 0) , AnalogValue(0.0f)
538 Пустое тело функции.
```

<a id="sym-1569460"></a>

## FAnalogInputEvent::FAnalogInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 548 · function

```
FAnalogInputEvent::FAnalogInputEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const uint32 InUserIndex,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode,const float InAnalogValue)
```

AST · строки 548–558

```
556 Инициализирует — : FKeyEvent(InKey, InModifierKeys, InUserIndex, bInIsRepeat, InCharacterCode, InKeyCode) , AnalogValue(InAnalogValue)
558 Пустое тело функции.
```

<a id="sym-1569461"></a>

## FAnalogInputEvent::FAnalogInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 560 · function

```
FAnalogInputEvent::FAnalogInputEvent(const FKey InKey,const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,const bool bInIsRepeat,const uint32 InCharacterCode,const uint32 InKeyCode,const float InAnalogValue,const TOptional<int32> InOptionalSlateUserIndex=TOptional<int32> ())
```

AST · строки 560–571

```
569 Инициализирует — : FKeyEvent(InKey, InModifierKeys, InDeviceId, bInIsRepeat, InCharacterCode, InKeyCode, InOptionalSlateUserIndex) , AnalogValue(InAnalogValue)
571 Пустое тело функции.
```

<a id="sym-1569462"></a>

## FAnalogInputEvent::~FAnalogInputEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 573 · prototype

```
FAnalogInputEvent::~FAnalogInputEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566889)

<a id="sym-1569463"></a>

## FAnalogInputEvent::GetAnalogValue

Source/Runtime/SlateCore/Public/Input/Events.h, строка 582 · function

```
float FAnalogInputEvent::GetAnalogValue() const
```

AST · строки 582–582

```
582 Возвращает AnalogValue
```

<a id="sym-1569464"></a>

## FAnalogInputEvent::ToText

Source/Runtime/SlateCore/Public/Input/Events.h, строка 584 · prototype

```
FText FAnalogInputEvent::ToText() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566890)

<a id="sym-1569465"></a>

## FCharacterEvent::FCharacterEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 613 · function

```
FCharacterEvent::FCharacterEvent()
```

AST · строки 613–617

```
614 Инициализирует — : FInputEvent(FModifierKeysState(), 0, false) , Character(0)
616 Пустое тело функции.
```

<a id="sym-1569466"></a>

## FCharacterEvent::FCharacterEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 619 · function

```
FCharacterEvent::FCharacterEvent(const TCHAR InCharacter,const FModifierKeysState & InModifierKeys,const uint32 InUserIndex,const bool bInIsRepeat)
```

AST · строки 619–622

```
620 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, bInIsRepeat) , Character(InCharacter)
622 Пустое тело функции.
```

<a id="sym-1569467"></a>

## FCharacterEvent::FCharacterEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 624 · function

```
FCharacterEvent::FCharacterEvent(const TCHAR InCharacter,const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,const bool bInIsRepeat)
```

AST · строки 624–627

```
625 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, bInIsRepeat) , Character(InCharacter)
627 Пустое тело функции.
```

<a id="sym-1569468"></a>

## FCharacterEvent::~FCharacterEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 629 · prototype

```
FCharacterEvent::~FCharacterEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566881)

<a id="sym-1569469"></a>

## FCharacterEvent::GetCharacter

Source/Runtime/SlateCore/Public/Input/Events.h, строка 636 · function

```
TCHAR FCharacterEvent::GetCharacter() const
```

AST · строки 636–639

```
638 Возвращает Character
```

<a id="sym-1569470"></a>

## FCharacterEvent::ToText

Source/Runtime/SlateCore/Public/Input/Events.h, строка 641 · prototype

```
FText FCharacterEvent::ToText() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566882)

<a id="sym-1569471"></a>

## FTouchKeySet::FTouchKeySet

Source/Runtime/SlateCore/Public/Input/Events.h, строка 672 · function

```
FTouchKeySet::FTouchKeySet(FKey Key)
```

Передаёт управление this->Add с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает this->Add(Key)
```

<a id="sym-1569472"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 702 · function

```
FPointerEvent::FPointerEvent()
```

AST · строки 702–718

```
703 Инициализирует — : ScreenSpacePosition(FVector2f(0.f, 0.f)) , LastScreenSpacePosition(FVector2f(0.f, 0.f)) , CursorDelta(FVector2f(0.f, 0.f)) , PressedButtons(FTouchKeySet::EmptySet) , EffectingButton() , PointerIndex(0) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, 0) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
718 Пустое тело функции.
```

<a id="sym-1569473"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 721 · function

```
FPointerEvent::FPointerEvent(uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const TSet<FKey> & InPressedButtons,FKey InEffectingButton,float InWheelDelta,const FModifierKeysState & InModifierKeys)
```

AST · строки 721–746

```
730 Инициализирует — : FInputEvent(InModifierKeys, 0, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(InPressedButtons) , EffectingButton(InEffectingButton) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, InWheelDelta) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
746 Пустое тело функции.
```

<a id="sym-1569474"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 748 · function

```
FPointerEvent::FPointerEvent(uint32 InUserIndex,uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const TSet<FKey> & InPressedButtons,FKey InEffectingButton,float InWheelDelta,const FModifierKeysState & InModifierKeys)
```

AST · строки 748–774

```
758 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(InPressedButtons) , EffectingButton(InEffectingButton) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, InWheelDelta) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
774 Пустое тело функции.
```

<a id="sym-1569475"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 776 · function

```
FPointerEvent::FPointerEvent(FInputDeviceId InDeviceId,uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const TSet<FKey> & InPressedButtons,FKey InEffectingButton,float InWheelDelta,const FModifierKeysState & InModifierKeys,const TOptional<int32> InOptionalSlateUserIndex=TOptional<int32> ())
```

AST · строки 776–808

```
787 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(InPressedButtons) , EffectingButton(InEffectingButton) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, InWheelDelta) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
804 Если (InOptionalSlateUserIndex.IsSet())
806   Записывает в UserIndex значение InOptionalSlateUserIndex.GetValue()
```

<a id="sym-1569476"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 810 · function

```
FPointerEvent::FPointerEvent(uint32 InUserIndex,uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InDelta,const TSet<FKey> & InPressedButtons,const FModifierKeysState & InModifierKeys)
```

AST · строки 810–834

```
819 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(InDelta) , PressedButtons(InPressedButtons) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
834 Пустое тело функции.
```

<a id="sym-1569477"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 837 · function

```
FPointerEvent::FPointerEvent(uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InDelta,const TSet<FKey> & InPressedButtons,const FModifierKeysState & InModifierKeys)
```

AST · строки 837–860

```
845 Инициализирует — : FInputEvent(InModifierKeys, 0, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(InDelta) , PressedButtons(InPressedButtons) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(false) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
860 Пустое тело функции.
```

<a id="sym-1569478"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 863 · function

```
FPointerEvent::FPointerEvent(const uint32 InUserIndex,const uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const float InForce,const bool bPressLeftMouseButton,const bool bInIsForceChanged,const bool bInIsFirstMove,const FModifierKeysState & InModifierKeys,const uint32 InTouchpadIndex)
```

AST · строки 863–891

```
875 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(bPressLeftMouseButton ? FTouchKeySet::StandardSet : FTouchKeySet::EmptySet) , EffectingButton(EKeys::LeftMouseButton) , PointerIndex(InPointerIndex) , TouchpadIndex(InTouchpadIndex) , Force(InForce) , bIsTouchEvent(true) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(bInIsForceChanged) , bIsTouchFirstMove(bInIsFirstMove)
891 Пустое тело функции.
```

<a id="sym-1569479"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 893 · function

```
FPointerEvent::FPointerEvent(const uint32 InUserIndex,const uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const float InForce,const bool bPressLeftMouseButton,const bool bInIsForceChanged=false,const bool bInIsFirstMove=false,const FModifierKeysState & InModifierKeys=FModifierKeysState ())
```

AST · строки 893–920

```
904 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(bPressLeftMouseButton ? FTouchKeySet::StandardSet : FTouchKeySet::EmptySet) , EffectingButton(EKeys::LeftMouseButton) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(InForce) , bIsTouchEvent(true) , GestureType(EGestureEvent::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(bInIsForceChanged) , bIsTouchFirstMove(bInIsFirstMove)
919 Пустое тело функции.
```

<a id="sym-1569480"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 922 · function

```
FPointerEvent::FPointerEvent(const FInputDeviceId InDeviceId,const uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const float InForce,const bool bPressLeftMouseButton,const bool bInIsForceChanged=false,const bool bInIsFirstMove=false,const FModifierKeysState & InModifierKeys=FModifierKeysState (),const TOptional<int32> InOptionalSlateUserIndex=TOptional<int32> ())
```

AST · строки 922–954

```
934 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(bPressLeftMouseButton ? FTouchKeySet::StandardSet : FTouchKeySet::EmptySet) , EffectingButton(EKeys::LeftMouseButton) , PointerIndex(InPointerIndex) , TouchpadIndex(0) , Force(InForce) , bIsTouchEvent(true) , GestureType(EGestureEvent::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(bInIsForceChanged) , bIsTouchFirstMove(bInIsFirstMove)
950 Если (InOptionalSlateUserIndex.IsSet())
952   Записывает в UserIndex значение InOptionalSlateUserIndex.GetValue()
```

<a id="sym-1569481"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 957 · function

```
FPointerEvent::FPointerEvent(const FInputDeviceId InDeviceId,const uint32 InPointerIndex,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const float InForce,const bool bPressLeftMouseButton,const bool bInIsForceChanged,const bool bInIsFirstMove,const FModifierKeysState & InModifierKeys,const uint32 InTouchpadIndex,const TOptional<int32> InOptionalSlateUserIndex=TOptional<int32> ())
```

AST · строки 957–991

```
970 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(InScreenSpacePosition) - FVector2f(InLastScreenSpacePosition)) , PressedButtons(bPressLeftMouseButton ? FTouchKeySet::StandardSet : FTouchKeySet::EmptySet) , EffectingButton(EKeys::LeftMouseButton) , PointerIndex(InPointerIndex) , TouchpadIndex(InTouchpadIndex) , Force(InForce) , bIsTouchEvent(true) , GestureType(EGestureEvent::None) , GesturePhase(EGesturePhase::None) , WheelOrGestureDelta(0.0f, 0.0f) , bIsDirectionInvertedFromDevice(false) , bIsTouchForceChanged(bInIsForceChanged) , bIsTouchFirstMove(bInIsFirstMove)
987 Если (InOptionalSlateUserIndex.IsSet())
989   Записывает в UserIndex значение InOptionalSlateUserIndex.GetValue()
```

<a id="sym-1569482"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 994 · function

```
FPointerEvent::FPointerEvent(const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const TSet<FKey> & InPressedButtons,const FModifierKeysState & InModifierKeys,EGestureEvent InGestureType,EGesturePhase InGesturePhase,const UE::Slate::FDeprecateVector2DParameter & InGestureDelta,bool bInIsDirectionInvertedFromDevice)
```

AST · строки 994–1019

```
1004 Инициализирует — : FInputEvent(InModifierKeys, 0, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(LastScreenSpacePosition) - FVector2f(ScreenSpacePosition)) , PressedButtons(InPressedButtons) , PointerIndex(0) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(InGestureType != EGestureEvent::None) , GestureType(InGestureType) , GesturePhase(InGesturePhase) , WheelOrGestureDelta(InGestureDelta) , bIsDirectionInvertedFromDevice(bInIsDirectionInvertedFromDevice) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
1019 Пустое тело функции.
```

<a id="sym-1569483"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1022 · function

```
FPointerEvent::FPointerEvent(FInputDeviceId InDeviceId,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition,const TSet<FKey> & InPressedButtons,const FModifierKeysState & InModifierKeys,EGestureEvent InGestureType,EGesturePhase InGesturePhase,const UE::Slate::FDeprecateVector2DParameter & InGestureDelta,bool bInIsDirectionInvertedFromDevice)
```

AST · строки 1022–1048

```
1033 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, false) , ScreenSpacePosition(InScreenSpacePosition) , LastScreenSpacePosition(InLastScreenSpacePosition) , CursorDelta(FVector2f(LastScreenSpacePosition) - FVector2f(ScreenSpacePosition)) , PressedButtons(InPressedButtons) , PointerIndex(0) , TouchpadIndex(0) , Force(1.0f) , bIsTouchEvent(InGestureType != EGestureEvent::None) , GestureType(InGestureType) , GesturePhase(InGesturePhase) , WheelOrGestureDelta(InGestureDelta) , bIsDirectionInvertedFromDevice(bInIsDirectionInvertedFromDevice) , bIsTouchForceChanged(false) , bIsTouchFirstMove(false)
1048 Пустое тело функции.
```

<a id="sym-1569484"></a>

## FPointerEvent::FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1051 · function

```
FPointerEvent::FPointerEvent(const FPointerEvent & Other,const UE::Slate::FDeprecateVector2DParameter & InScreenSpacePosition,const UE::Slate::FDeprecateVector2DParameter & InLastScreenSpacePosition)
```

AST · строки 1051–1059

```
1056 Записывает в *this значение Other
1057 Записывает в ScreenSpacePosition значение InScreenSpacePosition
1058 Записывает в LastScreenSpacePosition значение InLastScreenSpacePosition
```

<a id="sym-1569485"></a>

## FPointerEvent::~FPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1061 · prototype

```
FPointerEvent::~FPointerEvent()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566891)

<a id="sym-1569486"></a>

## FPointerEvent::GetScreenSpacePosition

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1066 · function

```
const UE::Slate::FDeprecateVector2DResult & FPointerEvent::GetScreenSpacePosition() const
```

Границы Ctags · строки 1066–1066

```
1066 Возвращает ScreenSpacePosition
```

<a id="sym-1569487"></a>

## FPointerEvent::GetLastScreenSpacePosition

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1069 · function

```
const UE::Slate::FDeprecateVector2DResult & FPointerEvent::GetLastScreenSpacePosition() const
```

Границы Ctags · строки 1069–1069

```
1069 Возвращает LastScreenSpacePosition
```

<a id="sym-1569488"></a>

## FPointerEvent::GetCursorDelta

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1072 · function

```
const UE::Slate::FDeprecateVector2DResult & FPointerEvent::GetCursorDelta() const
```

Границы Ctags · строки 1072–1072

```
1072 Возвращает CursorDelta
```

<a id="sym-1569489"></a>

## FPointerEvent::IsMouseButtonDown

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1075 · function

```
bool FPointerEvent::IsMouseButtonDown(FKey MouseButton) const
```

Возвращает результат PressedButtons.Contains с аргументами  MouseButton . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1075

```
1075 Возвращает PressedButtons.Contains( MouseButton )
```

<a id="sym-1569490"></a>

## FPointerEvent::GetEffectingButton

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1078 · function

```
FKey FPointerEvent::GetEffectingButton() const
```

AST · строки 1078–1078

```
1078 Возвращает EffectingButton
```

<a id="sym-1569491"></a>

## FPointerEvent::GetWheelDelta

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1081 · function

```
float FPointerEvent::GetWheelDelta() const
```

Возвращает результат UE_REAL_TO_FLOAT с аргументами WheelOrGestureDelta.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1081

```
1081 Возвращает UE_REAL_TO_FLOAT(WheelOrGestureDelta.Y)
```

<a id="sym-1569492"></a>

## FPointerEvent::GetPointerIndex

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1084 · function

```
uint32 FPointerEvent::GetPointerIndex() const
```

AST · строки 1084–1084

```
1084 Возвращает PointerIndex
```

<a id="sym-1569493"></a>

## FPointerEvent::GetTouchpadIndex

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1087 · function

```
uint32 FPointerEvent::GetTouchpadIndex() const
```

AST · строки 1087–1087

```
1087 Возвращает TouchpadIndex
```

<a id="sym-1569494"></a>

## FPointerEvent::GetTouchForce

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1090 · function

```
float FPointerEvent::GetTouchForce() const
```

AST · строки 1090–1090

```
1090 Возвращает Force
```

<a id="sym-1569495"></a>

## FPointerEvent::IsTouchEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1093 · function

```
bool FPointerEvent::IsTouchEvent() const
```

AST · строки 1093–1093

```
1093 Возвращает bIsTouchEvent
```

<a id="sym-1569496"></a>

## FPointerEvent::IsTouchForceChangedEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1096 · function

```
bool FPointerEvent::IsTouchForceChangedEvent() const
```

AST · строки 1096–1096

```
1096 Возвращает bIsTouchForceChanged
```

<a id="sym-1569497"></a>

## FPointerEvent::IsTouchFirstMoveEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1099 · function

```
bool FPointerEvent::IsTouchFirstMoveEvent() const
```

AST · строки 1099–1099

```
1099 Возвращает bIsTouchFirstMove
```

<a id="sym-1569498"></a>

## FPointerEvent::GetGestureType

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1102 · function

```
EGestureEvent FPointerEvent::GetGestureType() const
```

AST · строки 1102–1102

```
1102 Возвращает GestureType
```

<a id="sym-1569499"></a>

## FPointerEvent::GetGesturePhase

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1105 · function

```
EGesturePhase FPointerEvent::GetGesturePhase() const
```

AST · строки 1105–1105

```
1105 Возвращает GesturePhase
```

<a id="sym-1569500"></a>

## FPointerEvent::GetGestureDelta

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1108 · function

```
const UE::Slate::FDeprecateVector2DResult & FPointerEvent::GetGestureDelta() const
```

Границы Ctags · строки 1108–1108

```
1108 Возвращает WheelOrGestureDelta
```

<a id="sym-1569501"></a>

## FPointerEvent::IsDirectionInvertedFromDevice

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1111 · function

```
bool FPointerEvent::IsDirectionInvertedFromDevice() const
```

AST · строки 1111–1111

```
1111 Возвращает bIsDirectionInvertedFromDevice
```

<a id="sym-1569502"></a>

## FPointerEvent::GetPressedButtons

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1114 · function

```
const TSet<FKey> & FPointerEvent::GetPressedButtons() const
```

Границы Ctags · строки 1114–1114

```
1114 Возвращает PressedButtons
```

<a id="sym-1569503"></a>

## FPointerEvent::ToText

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1116 · prototype

```
FText FPointerEvent::ToText() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566892)

<a id="sym-1569504"></a>

## FPointerEvent::IsPointerEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1118 · prototype

```
bool FPointerEvent::IsPointerEvent() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566893)

<a id="sym-1569505"></a>

## FPointerEvent::MakeTranslatedEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1121 · function

```
PointerEventType FPointerEvent::MakeTranslatedEvent(const PointerEventType & InPointerEvent,const FVirtualPointerPosition & VirtualPosition)
```

AST · строки 1121–1128

```
1123 Объявляет — PointerEventType NewEvent = InPointerEvent;
1124 Записывает в NewEvent.ScreenSpacePosition значение VirtualPosition.CurrentCursorPosition
1125 Записывает в NewEvent.LastScreenSpacePosition значение VirtualPosition.LastCursorPosition
1127 Возвращает NewEvent
```

<a id="sym-1569506"></a>

## FMotionEvent::FMotionEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1175 · function

```
FMotionEvent::FMotionEvent()
```

AST · строки 1175–1180

```
1176 Инициализирует — : Tilt(FVector(0, 0, 0)) , RotationRate(FVector(0, 0, 0)) , Gravity(FVector(0, 0, 0)) , Acceleration(FVector(0, 0, 0))
1180 Пустое тело функции.
```

<a id="sym-1569507"></a>

## FMotionEvent::FMotionEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1182 · function

```
FMotionEvent::FMotionEvent(uint32 InUserIndex,const FVector & InTilt,const FVector & InRotationRate,const FVector & InGravity,const FVector & InAcceleration)
```

AST · строки 1182–1194

```
1189 Инициализирует — : FInputEvent(FModifierKeysState(), InUserIndex, false) , Tilt(InTilt) , RotationRate(InRotationRate) , Gravity(InGravity) , Acceleration(InAcceleration)
1194 Пустое тело функции.
```

<a id="sym-1569508"></a>

## FMotionEvent::FMotionEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1196 · function

```
FMotionEvent::FMotionEvent(const FInputDeviceId InDeviceId,const FVector & InTilt,const FVector & InRotationRate,const FVector & InGravity,const FVector & InAcceleration)
```

AST · строки 1196–1208

```
1203 Инициализирует — : FInputEvent(FModifierKeysState(), InDeviceId, false) , Tilt(InTilt) , RotationRate(InRotationRate) , Gravity(InGravity) , Acceleration(InAcceleration)
1208 Пустое тело функции.
```

<a id="sym-1569509"></a>

## FMotionEvent::GetTilt

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1213 · function

```
const FVector & FMotionEvent::GetTilt() const
```

Границы Ctags · строки 1213–1213

```
1213 Возвращает Tilt
```

<a id="sym-1569510"></a>

## FMotionEvent::GetRotationRate

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1216 · function

```
const FVector & FMotionEvent::GetRotationRate() const
```

Границы Ctags · строки 1216–1216

```
1216 Возвращает RotationRate
```

<a id="sym-1569511"></a>

## FMotionEvent::GetGravity

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1219 · function

```
const FVector & FMotionEvent::GetGravity() const
```

Границы Ctags · строки 1219–1219

```
1219 Возвращает Gravity
```

<a id="sym-1569512"></a>

## FMotionEvent::GetAcceleration

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1222 · function

```
const FVector & FMotionEvent::GetAcceleration() const
```

Границы Ctags · строки 1222–1222

```
1222 Возвращает Acceleration
```

<a id="sym-1569513"></a>

## FNavigationEvent::FNavigationEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1263 · function

```
FNavigationEvent::FNavigationEvent()
```

AST · строки 1263–1266

```
1264 Инициализирует — : NavigationType(EUINavigation::Invalid) , NavigationGenesis(ENavigationGenesis::User)
1266 Пустое тело функции.
```

<a id="sym-1569514"></a>

## FNavigationEvent::FNavigationEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1268 · function

```
FNavigationEvent::FNavigationEvent(const FModifierKeysState & InModifierKeys,const int32 InUserIndex,EUINavigation InNavigationType,ENavigationGenesis InNavigationGenesis)
```

AST · строки 1268–1272

```
1269 Инициализирует — : FInputEvent(InModifierKeys, InUserIndex, false) , NavigationType(InNavigationType) , NavigationGenesis(InNavigationGenesis)
1272 Пустое тело функции.
```

<a id="sym-1569515"></a>

## FNavigationEvent::FNavigationEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1274 · function

```
FNavigationEvent::FNavigationEvent(const FModifierKeysState & InModifierKeys,const FInputDeviceId InDeviceId,EUINavigation InNavigationType,ENavigationGenesis InNavigationGenesis)
```

AST · строки 1274–1278

```
1275 Инициализирует — : FInputEvent(InModifierKeys, InDeviceId, false) , NavigationType(InNavigationType) , NavigationGenesis(InNavigationGenesis)
1278 Пустое тело функции.
```

<a id="sym-1569516"></a>

## FNavigationEvent::GetNavigationType

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1283 · function

```
EUINavigation FNavigationEvent::GetNavigationType() const
```

AST · строки 1283–1283

```
1283 Возвращает NavigationType
```

<a id="sym-1569517"></a>

## FNavigationEvent::GetNavigationGenesis

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1286 · function

```
ENavigationGenesis FNavigationEvent::GetNavigationGenesis() const
```

AST · строки 1286–1286

```
1286 Возвращает NavigationGenesis
```

<a id="sym-1569518"></a>

## FWindowActivateEvent::FWindowActivateEvent

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1324 · function

```
FWindowActivateEvent::FWindowActivateEvent(EActivationType InActivationType,TSharedRef<SWindow> InAffectedWindow)
```

AST · строки 1324–1327

```
1325 Инициализирует — : ActivationType(InActivationType) , AffectedWindow(InAffectedWindow)
1327 Пустое тело функции.
```

<a id="sym-1569519"></a>

## FWindowActivateEvent::GetActivationType

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1332 · function

```
EActivationType FWindowActivateEvent::GetActivationType() const
```

AST · строки 1332–1335

```
1334 Возвращает ActivationType
```

<a id="sym-1569520"></a>

## FWindowActivateEvent::SetActivationType

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1338 · function

```
void FWindowActivateEvent::SetActivationType(EActivationType InActivationType)
```

Выполняет присваивание ActivationType из InActivationType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1338–1341

```
1340 Записывает в ActivationType значение InActivationType
```

<a id="sym-1569521"></a>

## FWindowActivateEvent::GetAffectedWindow

Source/Runtime/SlateCore/Public/Input/Events.h, строка 1344 · function

```
TSharedRef<SWindow> FWindowActivateEvent::GetAffectedWindow() const
```

AST · строки 1344–1347

```
1346 Возвращает AffectedWindow
```

<a id="sym-1569522"></a>

## ICustomHitTestPath::~ICustomHitTestPath

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 34 · prototype

```
ICustomHitTestPath::~ICustomHitTestPath()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569523"></a>

## ICustomHitTestPath::GetBubblePathAndVirtualCursors

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 36 · prototype

```
TArray<FWidgetAndPointer> ICustomHitTestPath::GetBubblePathAndVirtualCursors(const FGeometry & InGeometry,FVector2D DesktopSpaceCoordinate,bool bIgnoreEnabledStatus) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569524"></a>

## ICustomHitTestPath::ArrangeCustomHitTestChildren

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 38 · prototype

```
void ICustomHitTestPath::ArrangeCustomHitTestChildren(FArrangedChildren & ArrangedChildren) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569525"></a>

## ICustomHitTestPath::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 40 · prototype

```
TOptional<FVirtualPointerPosition> ICustomHitTestPath::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569526"></a>

## FHittestGrid::FHittestGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 51 · prototype

```
FHittestGrid::FHittestGrid()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566904)

<a id="sym-1569527"></a>

## FHittestGrid::GetBubblePath

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 58 · prototype

```
TArray<FWidgetAndPointer> FHittestGrid::GetBubblePath(UE::Slate::FDeprecateVector2DParameter DesktopSpaceCoordinate,float CursorRadius,bool bIgnoreEnabledStatus,int32 UserIndex=INDEX_NONE,TInterval<int32> LayerRange=TInterval<int32> (std::numeric_limits<int32>::min (),std::numeric_limits<int32>::max ()))
```

[Разбор связанной реализации](symbols-1567.md#sym-1566906)

Комментарий исходника

```
Given a Slate Units coordinate in virtual desktop space, perform a hittest
and return the path along which the corresponding event would be bubbled, optionally filtering
the hittest to widgets in a range of layers.
```

<a id="sym-1569528"></a>

## FHittestGrid::SetHittestArea

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 68 · prototype

```
bool FHittestGrid::SetHittestArea(const UE::Slate::FDeprecateVector2DParameter & HittestPositionInDesktop,const UE::Slate::FDeprecateVector2DParameter & HittestDimensions,const UE::Slate::FDeprecateVector2DParameter & HitestOffsetInWindow=FVector2f::ZeroVector)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566908)

Комментарий исходника

```
Set the position and size of the hittest area in desktop coordinates

@param HittestPositionInDesktop	The position of this hit testing area in desktop coordinates.
@param HittestDimensions			The dimensions of this hit testing area.

@return      Returns true if a clear of the hittest grid was required.
```

<a id="sym-1569529"></a>

## FHittestGrid::InsertCustomHitTestPath

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 71 · prototype

```
void FHittestGrid::InsertCustomHitTestPath(const SWidget * InWidget,const TSharedRef<ICustomHitTestPath> & CustomHitTestPath)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566948)

Комментарий исходника

```
Insert custom hit test data for a widget already in the grid
```

<a id="sym-1569530"></a>

## FHittestGrid::SetUserIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 74 · function

```
void FHittestGrid::SetUserIndex(int32 UserIndex)
```

Выполняет присваивание CurrentUserIndex из UserIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в CurrentUserIndex значение UserIndex
```

<a id="sym-1569531"></a>

## FHittestGrid::SetCullingRect

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 77 · function

```
void FHittestGrid::SetCullingRect(const FSlateRect & InCullingRect)
```

Выполняет присваивание CullingRect из InCullingRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в CullingRect значение InCullingRect
```

<a id="sym-1569532"></a>

## FHittestGrid::SetOwner

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 80 · function

```
void FHittestGrid::SetOwner(const SWidget * InOwner)
```

AST · строки 80–80

```
80 Вызывает check(Owner == nullptr || Owner == InOwner)
80 Записывает в Owner значение InOwner
```

<a id="sym-1569533"></a>

## FHittestGrid::GetUserIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 83 · function

```
int32 FHittestGrid::GetUserIndex() const
```

AST · строки 83–83

```
83 Возвращает CurrentUserIndex
```

<a id="sym-1569534"></a>

## FHittestGrid::FindNextFocusableWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 93 · prototype

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566911)

Комментарий исходника

```
Finds the next focusable widget by searching through the hit test grid

@param StartingWidget  This is the widget we are starting at, and navigating from.
@param Direction       The direction we should search in.
@param NavigationReply The Navigation Reply to specify a boundary rule for the search.
@param RuleWidget      The Widget that is applying the boundary rule, used to get the bounds of the Rule.
```

<a id="sym-1569535"></a>

## FHittestGrid::GetGridSize

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 95 · function

```
UE::Slate::FDeprecateVector2DResult FHittestGrid::GetGridSize() const
```

AST · строки 95–95

```
95 Возвращает GridSize
```

<a id="sym-1569536"></a>

## FHittestGrid::GetGridOrigin

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 96 · function

```
UE::Slate::FDeprecateVector2DResult FHittestGrid::GetGridOrigin() const
```

AST · строки 96–96

```
96 Возвращает GridOrigin
```

<a id="sym-1569537"></a>

## FHittestGrid::GetGridWindowOrigin

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 97 · function

```
UE::Slate::FDeprecateVector2DResult FHittestGrid::GetGridWindowOrigin() const
```

AST · строки 97–97

```
97 Возвращает GridWindowOrigin
```

<a id="sym-1569538"></a>

## FHittestGrid::GetWidgetRenderBoundingRect

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 100 · prototype

```
FSlateRect FHittestGrid::GetWidgetRenderBoundingRect(const TSharedPtr<SWidget> & Widget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566929)

Комментарий исходника

```
Get the screen space rectangle that corresponds to the painted area of the widget *
```

<a id="sym-1569539"></a>

## FHittestGrid::IsValidCellCoord

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 103 · prototype

```
bool FHittestGrid::IsValidCellCoord(const FIntPoint & CellCoord) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566931)

Комментарий исходника

```
Returns true if the CellCoordinates are within the grid *
```

<a id="sym-1569540"></a>

## FHittestGrid::IsValidCellCoord

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 104 · prototype

```
bool FHittestGrid::IsValidCellCoord(const int32 XCoord,const int32 YCoord) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566932)

<a id="sym-1569541"></a>

## FHittestGrid::GetCellSize

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 106 · function

```
const FVector2f & FHittestGrid::GetCellSize() const
```

Границы Ctags · строки 106–106

```
106 Возвращает CellSize
```

<a id="sym-1569542"></a>

## FHittestGrid::Clear

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 109 · prototype

```
void FHittestGrid::Clear()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566909)

Комментарий исходника

```
Clear the grid
```

<a id="sym-1569543"></a>

## FHittestGrid::AddWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 112 · prototype

```
void FHittestGrid::AddWidget(const SWidget * InWidget,int32 InBatchPriorityGroup,int32 InLayerId,FSlateInvalidationWidgetSortOrder InSecondarySort)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566944)

Комментарий исходника

```
Add SWidget from the HitTest Grid
```

<a id="sym-1569544"></a>

## FHittestGrid::RemoveWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 115 · prototype

```
void FHittestGrid::RemoveWidget(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566945)

Комментарий исходника

```
Remove SWidget from the HitTest Grid
```

<a id="sym-1569545"></a>

## FHittestGrid::UpdateWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 118 · prototype

```
void FHittestGrid::UpdateWidget(const SWidget * InWidget,FSlateInvalidationWidgetSortOrder InSecondarySort)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566946)

Комментарий исходника

```
Update the widget SecondarySort without removing it and readding it again.
```

<a id="sym-1569546"></a>

## FHittestGrid::ContainsWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 121 · prototype

```
bool FHittestGrid::ContainsWidget(const SWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566947)

Комментарий исходника

```
Check if SWidget is contained within the HitTest Grid
```

<a id="sym-1569547"></a>

## FHittestGrid::AddGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 127 · prototype

```
void FHittestGrid::AddGrid(const TSharedRef<const FHittestGrid> & OtherGrid)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566933)

Комментарий исходника

```
Add an already existing grid that occupy the same space.
The grid needs to have an owner, not be this grid and occupy the same space as this grid.
```

<a id="sym-1569548"></a>

## FHittestGrid::RemoveGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 130 · prototype

```
void FHittestGrid::RemoveGrid(const TSharedRef<const FHittestGrid> & OtherGrid)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566937)

Комментарий исходника

```
Remove a grid that was appended.
```

<a id="sym-1569549"></a>

## FHittestGrid::RemoveGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 133 · prototype

```
void FHittestGrid::RemoveGrid(const SWidget * OtherGridOwner)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566939)

Комментарий исходника

```
Remove a grid that was appended.
```

<a id="sym-1569550"></a>

## FHittestGrid::SetPaintToHitTestTransform

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 135 · prototype

```
void FHittestGrid::SetPaintToHitTestTransform(const FSlateRenderTransform & InTransform)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566941)

<a id="sym-1569551"></a>

## FHittestGrid::FDebuggingFindNextFocusableWidgetArgs::FWidgetResult::FWidgetResult

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 143 · function

```
FHittestGrid::FDebuggingFindNextFocusableWidgetArgs::FWidgetResult::FWidgetResult(const TSharedPtr<const SWidget> & InWidget,FText InResult)
```

AST · строки 143–144

```
144 Инициализирует — : Widget(InWidget), Result(InResult)
144 Пустое тело функции.
```

<a id="sym-1569552"></a>

## FHittestGrid::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 156 · prototype

```
FHittestGrid::DECLARE_MULTICAST_DELEGATE_TwoParams(FDebuggingFindNextFocusableWidget,const FHittestGrid *,const FDebuggingFindNextFocusableWidgetArgs &)
```

Явное объявление · строки 156–156

```
Объявляет многоадресный делегат. Аргументы объявления — (FDebuggingFindNextFocusableWidget,const FHittestGrid *,const FDebuggingFindNextFocusableWidgetArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1569553"></a>

## FHittestGrid::LogGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 161 · prototype

```
void FHittestGrid::LogGrid() const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566955)

<a id="sym-1569554"></a>

## FHittestGrid::DisplayGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 170 · prototype

```
void FHittestGrid::DisplayGrid(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList,EDisplayGridFlags DisplayFlags=EDisplayGridFlags::UseFocusBrush) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566957)

<a id="sym-1569555"></a>

## FHittestGrid::DisplayNavigation

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 172 · prototype

```
void FHittestGrid::DisplayNavigation(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566959)

<a id="sym-1569556"></a>

## FHittestGrid::GetAllWidgetSortDatas

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 180 · prototype

```
TArray<FWidgetSortData> FHittestGrid::GetAllWidgetSortDatas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1569557"></a>

## FHittestGrid::FWidgetData::FWidgetData

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 189 · function

```
FHittestGrid::FWidgetData::FWidgetData(const TWeakPtr<SWidget> & InWidget,const FIntPoint & InUpperLeftCell,const FIntPoint & InLowerRightCell,int64 InPrimarySort,FSlateInvalidationWidgetSortOrder InSecondarySort,int32 InUserIndex)
```

AST · строки 189–196

```
190 Инициализирует — : WeakWidget(InWidget) , UpperLeftCell(InUpperLeftCell) , LowerRightCell(InLowerRightCell) , PrimarySort(InPrimarySort) , SecondarySort(InSecondarySort) , UserIndex(InUserIndex)
196 Пустое тело функции.
```

<a id="sym-1569558"></a>

## FHittestGrid::FWidgetData::GetWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 205 · function

```
TSharedPtr<SWidget> FHittestGrid::FWidgetData::GetWidget() const
```

Возвращает результат WeakWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает WeakWidget.Pin()
```

<a id="sym-1569559"></a>

## FHittestGrid::FWidgetIndex::FWidgetIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 210 · function

```
FHittestGrid::FWidgetIndex::FWidgetIndex()
```

AST · строки 210–213

```
211 Инициализирует — : Grid(nullptr) , WidgetIndex(INDEX_NONE)
213 Пустое тело функции.
```

<a id="sym-1569560"></a>

## FHittestGrid::FWidgetIndex::FWidgetIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 214 · function

```
FHittestGrid::FWidgetIndex::FWidgetIndex(const FHittestGrid * InHittestGrid,int32 InIndex)
```

AST · строки 214–217

```
215 Инициализирует — : Grid(InHittestGrid) , WidgetIndex(InIndex)
217 Пустое тело функции.
```

<a id="sym-1569561"></a>

## FHittestGrid::FWidgetIndex::IsValid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 218 · function

```
bool FHittestGrid::FWidgetIndex::IsValid() const
```

AST · строки 218–218

```
218 Возвращает Grid != nullptr && Grid->WidgetArray.IsValidIndex(WidgetIndex)
```

<a id="sym-1569562"></a>

## FHittestGrid::FWidgetIndex::GetWidgetData

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 219 · prototype

```
const FWidgetData & FHittestGrid::FWidgetIndex::GetWidgetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1569563"></a>

## FHittestGrid::FWidgetIndex::GetCullingRect

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 220 · function

```
const FSlateRect & FHittestGrid::FWidgetIndex::GetCullingRect() const
```

Границы Ctags · строки 220–220

```
220 Возвращает Grid->CullingRect
```

<a id="sym-1569564"></a>

## FHittestGrid::FWidgetIndex::GetGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 221 · function

```
const FHittestGrid * FHittestGrid::FWidgetIndex::GetGrid() const
```

AST · строки 221–221

```
221 Возвращает Grid
```

<a id="sym-1569565"></a>

## FHittestGrid::FIndexAndDistance::FIndexAndDistance

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 230 · function

```
FHittestGrid::FIndexAndDistance::FIndexAndDistance()
```

AST · строки 230–233

```
231 Инициализирует — : FWidgetIndex() , DistanceSqToWidget(0)
233 Пустое тело функции.
```

<a id="sym-1569566"></a>

## FHittestGrid::FIndexAndDistance::FIndexAndDistance

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 234 · function

```
FHittestGrid::FIndexAndDistance::FIndexAndDistance(FWidgetIndex WidgetIndex,float InDistanceSq)
```

AST · строки 234–237

```
235 Инициализирует — : FWidgetIndex(WidgetIndex) , DistanceSqToWidget(InDistanceSq)
237 Пустое тело функции.
```

<a id="sym-1569567"></a>

## FHittestGrid::FIndexAndDistance::GetDistanceSqToWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 238 · function

```
float FHittestGrid::FIndexAndDistance::GetDistanceSqToWidget() const
```

AST · строки 238–238

```
238 Возвращает DistanceSqToWidget
```

<a id="sym-1569568"></a>

## FHittestGrid::FCell::FCell

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 254 · prototype

```
FHittestGrid::FCell::FCell()
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569569"></a>

## FHittestGrid::FCell::AddIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 256 · prototype

```
void FHittestGrid::FCell::AddIndex(int32 WidgetIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566901)

<a id="sym-1569570"></a>

## FHittestGrid::FCell::RemoveIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 257 · prototype

```
void FHittestGrid::FCell::RemoveIndex(int32 WidgetIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566902)

<a id="sym-1569571"></a>

## FHittestGrid::FCell::Reset

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 258 · prototype

```
void FHittestGrid::FCell::Reset()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566903)

<a id="sym-1569572"></a>

## FHittestGrid::FCell::GetWidgetIndexes

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 260 · function

```
const TArray<int32> & FHittestGrid::FCell::GetWidgetIndexes() const
```

Границы Ctags · строки 260–260

```
260 Возвращает WidgetIndexes
```

<a id="sym-1569573"></a>

## FHittestGrid::FAppendedGridData::FAppendedGridData

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 268 · function

```
FHittestGrid::FAppendedGridData::FAppendedGridData(const SWidget * InCachedOwner,const TWeakPtr<const FHittestGrid> & InGrid)
```

AST · строки 268–270

```
269 Инициализирует — : CachedOwner(InCachedOwner), Grid(InGrid)
270 Пустое тело функции.
```

<a id="sym-1569574"></a>

## FHittestGrid::ClearInternal

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 276 · prototype

```
void FHittestGrid::ClearInternal(int32 TotalCells)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566910)

Комментарий исходника

```
~ Helper functions
```

<a id="sym-1569575"></a>

## FHittestGrid::GetHitIndexFromCellIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 279 · prototype

```
FIndexAndDistance FHittestGrid::GetHitIndexFromCellIndex(const FGridTestingParams & Params) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566949)

Комментарий исходника

```
Return the Index and distance to a hit given the testing params
```

<a id="sym-1569576"></a>

## FHittestGrid::IsDescendantOf

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 282 · prototype

```
bool FHittestGrid::IsDescendantOf(const SWidget * Parent,const FWidgetData & ChildData) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566927)

Комментарий исходника

```
@returns true if the child is a paint descendant of the provided Parent.
```

<a id="sym-1569577"></a>

## FHittestGrid::FindFocusableWidget

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 286 · prototype

```
TSharedPtr<SWidget> FHittestGrid::FindFocusableWidget(const FSlateRect WidgetRect,const FSlateRect SweptRect,int32 AxisIndex,int32 Increment,const EUINavigation Direction,const FNavigationReply & NavigationReply,TCompareFunc CompareFunc,TSourceSideFunc SourceSideFunc,TDestSideFunc DestSideFunc,int32 UserIndex,TArray<FDebuggingFindNextFocusableWidgetArgs::FWidgetResult> * IntermediatedResultPtr,TSet<TSharedPtr<SWidget>> * DisabledDestinations) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566913)

Комментарий исходника

```
Utility function for searching for the next focusable widget.
```

<a id="sym-1569578"></a>

## FHittestGrid::GetCellCoordinate

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 289 · prototype

```
FIntPoint FHittestGrid::GetCellCoordinate(UE::Slate::FDeprecateVector2DParameter Position) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566930)

Комментарий исходника

```
Constrains a float position into the grid coordinate.
```

<a id="sym-1569579"></a>

## FHittestGrid::CellAt

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 292 · function

```
FCell & FHittestGrid::CellAt(const int32 X,const int32 Y)
```

Границы Ctags · строки 292–296

```
294 Вызывает checkfSlow((Y*NumCells.X + X) < Cells.Num(), TEXT("HitTestGrid CellAt() failed: X= %d Y= %d NumCells.X= %d NumCells.Y= %d Cells.Num()= %d"), X, Y, NumCells.X, NumCells.Y, Cells.Num())
295 Возвращает Cells[Y*NumCells.X + X]
```

<a id="sym-1569580"></a>

## FHittestGrid::CellAt

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 299 · function

```
const FCell & FHittestGrid::CellAt(const int32 X,const int32 Y) const
```

Границы Ctags · строки 299–303

```
301 Вызывает checkfSlow((Y*NumCells.X + X) < Cells.Num(), TEXT("HitTestGrid CellAt() failed: X= %d Y= %d NumCells.X= %d NumCells.Y= %d Cells.Num()= %d"), X, Y, NumCells.X, NumCells.Y, Cells.Num())
302 Возвращает Cells[Y*NumCells.X + X]
```

<a id="sym-1569581"></a>

## FHittestGrid::CanBeAppended

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 306 · prototype

```
bool FHittestGrid::CanBeAppended(const FHittestGrid * OtherGrid) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566942)

Комментарий исходника

```
Is the other grid compatible with this grid.
```

<a id="sym-1569582"></a>

## FHittestGrid::SameSize

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 309 · prototype

```
bool FHittestGrid::SameSize(const FHittestGrid * OtherGrid) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566943)

Комментарий исходника

```
Are both grid of the same size.
```

<a id="sym-1569583"></a>

## FHittestGrid::GetCollapsedHittestGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 313 · prototype

```
void FHittestGrid::GetCollapsedHittestGrid(FCollapsedHittestGridArray & OutResult) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566950)

Комментарий исходника

```
Get all the hittest grid appended to this grid.
```

<a id="sym-1569584"></a>

## FHittestGrid::GetCollapsedWidgets

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 317 · prototype

```
void FHittestGrid::GetCollapsedWidgets(FCollapsedWidgetsArray & Out,const int32 X,const int32 Y) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566951)

Комментарий исходника

```
Return the list of all the widget in that cell.
```

<a id="sym-1569585"></a>

## FHittestGrid::RemoveStaleAppendedHittestGrid

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 320 · prototype

```
void FHittestGrid::RemoveStaleAppendedHittestGrid()
```

[Разбор связанной реализации](symbols-1567.md#sym-1566953)

Комментарий исходника

```
Remove appended hittest grid that are not valid anymore.
```

<a id="sym-1569586"></a>

## FHittestGrid::IsCompatibleUserIndex

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 322 · function

```
bool FHittestGrid::IsCompatibleUserIndex(int32 RequestedUserIndex,int32 TestUserIndex)
```

AST · строки 322–326

```
325 Возвращает RequestedUserIndex == INDEX_NONE || TestUserIndex == INDEX_NONE|| RequestedUserIndex == TestUserIndex
```

<a id="sym-1569587"></a>

## FHittestGrid::GetNavigationMethod

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 328 · prototype

```
TInstancedStruct<FNavigationMethod> FHittestGrid::GetNavigationMethod(const FArrangedWidget & StartingWidget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566954)

<a id="sym-1569588"></a>

## FHittestGrid::FindNextFocusableWidgetDefault

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 329 · prototype

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidgetDefault(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566914)

<a id="sym-1569589"></a>

## FHittestGrid::FindNextFocusableWidgetExperimental

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 330 · prototype

```
TSharedPtr<SWidget> FHittestGrid::FindNextFocusableWidgetExperimental(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 UserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566928)

<a id="sym-1569590"></a>

## FHittestGrid::IsWidgetDataInLayerRange

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 332 · prototype

```
bool FHittestGrid::IsWidgetDataInLayerRange(const FWidgetData & WidgetData,const TInterval<int32> & LayerRange)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566905)

<a id="sym-1569591"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Input/HittestGrid.h, строка 383 · prototype

```
ENUM_CLASS_FLAGS(FHittestGrid::EDisplayGridFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1569592"></a>

## FNavigationTransition::FNavigationTransition

Source/Runtime/SlateCore/Public/Input/NavigationMetadata.h, строка 24 · function

```
FNavigationTransition::FNavigationTransition(EUINavigation Type,TWeakPtr<SWidget> OldFocusedWidget,TWeakPtr<SWidget> NewFocusedWidget,ENavigationTransitionDirection Direction)
```

AST · строки 24–29

```
25 Инициализирует — : Type(Type) , OldFocusedWidget(OldFocusedWidget) , NewFocusedWidget(NewFocusedWidget) , Direction(Direction)
29 Пустое тело функции.
```

<a id="sym-1569593"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Input/NavigationMetadata.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNavigationTransitionDelegate,const FNavigationTransition &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavigationTransitionDelegate,const FNavigationTransition &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1569594"></a>

## FNavigationTransitionMetadata::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Public/Input/NavigationMetadata.h, строка 44 · prototype

```
FNavigationTransitionMetadata::SLATE_METADATA_TYPE(FNavigationTransitionMetadata,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1569595"></a>

## FNavigationMethod::FNavigationMethod

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 18 · prototype

```
FNavigationMethod::FNavigationMethod()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569596"></a>

## FNavigationMethod::~FNavigationMethod

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 19 · prototype

```
FNavigationMethod::~FNavigationMethod()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569597"></a>

## FNavigationMethod::Initialize

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 20 · prototype

```
void FNavigationMethod::Initialize(const FHittestGrid * InHittestGrid,TArray<FDebugWidgetResult> * InIntermediateResultsPtr)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566961)

<a id="sym-1569598"></a>

## FNavigationMethod::FindNextFocusableWidget

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 21 · prototype

```
TSharedPtr<SWidget> FNavigationMethod::FindNextFocusableWidget(const FArrangedWidget & StartingWidget,const EUINavigation Direction,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget,int32 InUserIndex)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566962)

<a id="sym-1569599"></a>

## FNavigationMethod::GetCellCoordinate

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 24 · prototype

```
FIntPoint FNavigationMethod::GetCellCoordinate(FVector2f Position) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566963)

<a id="sym-1569600"></a>

## FNavigationMethod::IsValidCellCoordinate

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 25 · prototype

```
bool FNavigationMethod::IsValidCellCoordinate(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1567.md#sym-1566964)

<a id="sym-1569601"></a>

## FNavigationMethod::IsParentsEnabled

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 26 · prototype

```
bool FNavigationMethod::IsParentsEnabled(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566965)

<a id="sym-1569602"></a>

## FNavigationMethod::ForEachFocusableWidgetsInCell

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 29 · prototype

```
void FNavigationMethod::ForEachFocusableWidgetsInCell(int32 X,int32 Y,const FNavigationReply & NavigationReply,int32 UserIndex,FWidgetFunc WidgetFunc)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566966)

<a id="sym-1569603"></a>

## FNavigationMethod::DrawDebug

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 41 · prototype

```
void FNavigationMethod::DrawDebug(int32 InLayer,const FGeometry & AllottedGeometry,FSlateWindowElementList & WindowElementList)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566967)

<a id="sym-1569604"></a>

## FNavigationMethod::AddDebugIntermediateResult

Source/Runtime/SlateCore/Public/Input/NavigationMethod.h, строка 46 · prototype

```
void FNavigationMethod::AddDebugIntermediateResult(const TSharedPtr<const SWidget> & InWidget,const FText Result)
```

[Разбор связанной реализации](symbols-1567.md#sym-1566968)

<a id="sym-1569605"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FNavigationDelegate,EUINavigation)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FNavigationDelegate,EUINavigation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1569606"></a>

## FNavigationReply::GetHandler

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 47 · function

```
const TSharedPtr<SWidget> FNavigationReply::GetHandler() const
```

AST · строки 47–47

```
47 Возвращает EventHandler
```

<a id="sym-1569607"></a>

## FNavigationReply::GetBoundaryRule

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 50 · function

```
EUINavigationRule FNavigationReply::GetBoundaryRule() const
```

AST · строки 50–50

```
50 Возвращает BoundaryRule
```

<a id="sym-1569608"></a>

## FNavigationReply::GetFocusRecipient

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 53 · function

```
const TSharedPtr<SWidget> & FNavigationReply::GetFocusRecipient() const
```

Границы Ctags · строки 53–53

```
53 Возвращает FocusRecipient
```

<a id="sym-1569609"></a>

## FNavigationReply::GetFocusDelegate

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 56 · function

```
const FNavigationDelegate & FNavigationReply::GetFocusDelegate() const
```

Границы Ctags · строки 56–56

```
56 Возвращает FocusDelegate
```

<a id="sym-1569610"></a>

## FNavigationReply::Explicit

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 63 · function

```
FNavigationReply FNavigationReply::Explicit(TSharedPtr<SWidget> InFocusRecipient)
```

AST · строки 63–69

```
65 Объявляет — FNavigationReply NewReply;
66 Записывает в NewReply.BoundaryRule значение EUINavigationRule::Explicit
67 Записывает в NewReply.FocusRecipient значение InFocusRecipient
68 Возвращает NewReply
```

<a id="sym-1569611"></a>

## FNavigationReply::Custom

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 74 · function

```
FNavigationReply FNavigationReply::Custom(const FNavigationDelegate & InFocusDelegate)
```

AST · строки 74–80

```
76 Объявляет — FNavigationReply NewReply;
77 Записывает в NewReply.BoundaryRule значение EUINavigationRule::Custom
78 Записывает в NewReply.FocusDelegate значение InFocusDelegate
79 Возвращает NewReply
```

<a id="sym-1569612"></a>

## FNavigationReply::CustomBoundary

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 85 · function

```
FNavigationReply FNavigationReply::CustomBoundary(const FNavigationDelegate & InFocusDelegate)
```

AST · строки 85–91

```
87 Объявляет — FNavigationReply NewReply;
88 Записывает в NewReply.BoundaryRule значение EUINavigationRule::CustomBoundary
89 Записывает в NewReply.FocusDelegate значение InFocusDelegate
90 Возвращает NewReply
```

<a id="sym-1569613"></a>

## FNavigationReply::Wrap

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 96 · function

```
FNavigationReply FNavigationReply::Wrap()
```

AST · строки 96–101

```
98 Объявляет — FNavigationReply NewReply;
99 Записывает в NewReply.BoundaryRule значение EUINavigationRule::Wrap
100 Возвращает NewReply
```

<a id="sym-1569614"></a>

## FNavigationReply::Stop

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 106 · function

```
FNavigationReply FNavigationReply::Stop()
```

AST · строки 106–111

```
108 Объявляет — FNavigationReply NewReply;
109 Записывает в NewReply.BoundaryRule значение EUINavigationRule::Stop
110 Возвращает NewReply
```

<a id="sym-1569615"></a>

## FNavigationReply::Escape

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 116 · function

```
FNavigationReply FNavigationReply::Escape()
```

AST · строки 116–121

```
118 Объявляет — FNavigationReply NewReply;
119 Записывает в NewReply.BoundaryRule значение EUINavigationRule::Escape
120 Возвращает NewReply
```

<a id="sym-1569616"></a>

## FNavigationReply::SetHandler

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 126 · function

```
FNavigationReply & FNavigationReply::SetHandler(const TSharedRef<SWidget> & InHandler)
```

Границы Ctags · строки 126–130

```
128 Записывает в this->EventHandler значение InHandler
129 Возвращает *this
```

<a id="sym-1569617"></a>

## FNavigationReply::FNavigationReply

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 135 · function

```
FNavigationReply::FNavigationReply()
```

AST · строки 135–140

```
136 Инициализирует — : EventHandler(nullptr) , FocusRecipient(nullptr) , FocusDelegate() , BoundaryRule(EUINavigationRule::Escape)
140 Пустое тело функции.
```

<a id="sym-1569618"></a>

## FNavigationReply::FNavigationReply

Source/Runtime/SlateCore/Public/Input/NavigationReply.h, строка 145 · function

```
FNavigationReply::FNavigationReply(EUINavigationRule InBoundaryRule,TSharedPtr<SWidget> InFocusRecipient,const FNavigationDelegate & InFocusDelegate)
```

AST · строки 145–150

```
146 Инициализирует — : EventHandler(nullptr) , FocusRecipient(InFocusRecipient) , FocusDelegate(InFocusDelegate) , BoundaryRule(InBoundaryRule)
150 Пустое тело функции.
```

<a id="sym-1569619"></a>

## FNavigationRoutingParams::FNavigationRoutingParams

Source/Runtime/SlateCore/Public/Input/NavigationRouting.h, строка 32 · function

```
FNavigationRoutingParams::FNavigationRoutingParams(TSharedPtr<SWidget> StartingWidget,TSharedPtr<SWidget> FocusedWidget,const FHittestGrid * HittestGrid,const FNavigationReply & NavigationReply,int32 UserIndex)
```

AST · строки 32–38

```
33 Инициализирует — : StartingWidget(StartingWidget) , FocusedWidget(FocusedWidget) , HittestGrid(HittestGrid) , NavigationReply(NavigationReply) , UserIndex(UserIndex)
38 Пустое тело функции.
```

<a id="sym-1569620"></a>

## FNavigationRouting::RouteNavigationFocus

Source/Runtime/SlateCore/Public/Input/NavigationRouting.h, строка 48 · prototype

```
TSharedPtr<SWidget> FNavigationRouting::RouteNavigationFocus(const FNavigationRoutingParams & Params)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567022)

<a id="sym-1569621"></a>

## FNavigationRouting::RouteNavigationFocusToEdge

Source/Runtime/SlateCore/Public/Input/NavigationRouting.h, строка 52 · prototype

```
TSharedPtr<SWidget> FNavigationRouting::RouteNavigationFocusToEdge(const FNavigationRoutingParams & Params,int Direction,int AxisIndex,const FSlateRect & BoundaryRect,const FVector2f & StartingPoint,FGetEdgeFunc GetEdgeFunc)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567031)

<a id="sym-1569622"></a>

## FPopupMethodReply::Unhandled

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 27 · function

```
FPopupMethodReply FPopupMethodReply::Unhandled()
```

Возвращает результат FPopupMethodReply с аргументами false, EPopupMethod::CreateNewWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FPopupMethodReply(false, EPopupMethod::CreateNewWindow)
```

<a id="sym-1569623"></a>

## FPopupMethodReply::UseMethod

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 33 · function

```
FPopupMethodReply FPopupMethodReply::UseMethod(EPopupMethod WithMethod)
```

Возвращает результат FPopupMethodReply с аргументами true, WithMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FPopupMethodReply(true, WithMethod)
```

<a id="sym-1569624"></a>

## FPopupMethodReply::SetShouldThrottle

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 39 · function

```
FPopupMethodReply & FPopupMethodReply::SetShouldThrottle(EShouldThrottle InShouldThrottle)
```

Границы Ctags · строки 39–43

```
41 Записывает в ShouldThrottle значение InShouldThrottle
42 Возвращает Me()
```

<a id="sym-1569625"></a>

## FPopupMethodReply::GetShouldThrottle

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 46 · function

```
EShouldThrottle FPopupMethodReply::GetShouldThrottle() const
```

AST · строки 46–49

```
48 Возвращает ShouldThrottle
```

<a id="sym-1569626"></a>

## FPopupMethodReply::GetPopupMethod

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 52 · function

```
EPopupMethod FPopupMethodReply::GetPopupMethod() const
```

AST · строки 52–55

```
54 Возвращает PopupMethod
```

<a id="sym-1569627"></a>

## FPopupMethodReply::IsSet

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 58 · function

```
bool FPopupMethodReply::IsSet() const
```

Возвращает результат IsEventHandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает IsEventHandled()
```

<a id="sym-1569628"></a>

## FPopupMethodReply::FPopupMethodReply

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 65 · function

```
FPopupMethodReply::FPopupMethodReply()
```

AST · строки 65–69

```
66 Инициализирует — :TReplyBase<FPopupMethodReply>(false) , PopupMethod(EPopupMethod::CreateNewWindow) , ShouldThrottle(EShouldThrottle::Yes)
69 Пустое тело функции.
```

<a id="sym-1569629"></a>

## FPopupMethodReply::FPopupMethodReply

Source/Runtime/SlateCore/Public/Input/PopupMethodReply.h, строка 72 · function

```
FPopupMethodReply::FPopupMethodReply(bool bIsHandled,EPopupMethod InMethod)
```

AST · строки 72–77

```
73 Инициализирует — : TReplyBase<FPopupMethodReply>(bIsHandled) , PopupMethod(InMethod) , ShouldThrottle(EShouldThrottle::Yes)
76 Пустое тело функции.
```

<a id="sym-1569630"></a>

## FReply::CaptureMouse

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 28 · function

```
FReply & FReply::CaptureMouse(TSharedRef<SWidget> InMouseCaptor)
```

Границы Ctags · строки 28–32

```
30 Записывает в this->MouseCaptor значение InMouseCaptor
31 Возвращает Me()
```

<a id="sym-1569631"></a>

## FReply::UseHighPrecisionMouseMovement

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 38 · function

```
FReply & FReply::UseHighPrecisionMouseMovement(TSharedRef<SWidget> InMouseCaptor)
```

Границы Ctags · строки 38–43

```
40 Записывает в this->MouseCaptor значение InMouseCaptor
41 Записывает в this->bUseHighPrecisionMouse значение true
42 Возвращает Me()
```

<a id="sym-1569632"></a>

## FReply::SetMousePos

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 48 · prototype

```
FReply & FReply::SetMousePos(const FIntPoint & NewMousePos)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567035)

Комментарий исходника

```
An event should return FReply::Handled().SetMousePos to ask Slate to move the mouse cursor to a different location
```

<a id="sym-1569633"></a>

## FReply::SetUserFocus

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 51 · prototype

```
FReply & FReply::SetUserFocus(TSharedRef<SWidget> GiveMeFocus,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly,bool bInAllUsers=false)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567036)

Комментарий исходника

```
An event should return FReply::Handled().SetUserFocus( SomeWidget ) as a means of asking the system to set users focus to the provided widget
```

<a id="sym-1569634"></a>

## FReply::ClearUserFocus

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 54 · function

```
FReply & FReply::ClearUserFocus(bool bInAllUsers=false)
```

Возвращает результат ClearUserFocus с аргументами EFocusCause::SetDirectly, bInAllUsers. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–57

```
56 Возвращает ClearUserFocus(EFocusCause::SetDirectly, bInAllUsers)
```

<a id="sym-1569635"></a>

## FReply::ClearUserFocus

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 60 · prototype

```
FReply & FReply::ClearUserFocus(EFocusCause ReasonFocusIsChanging,bool bInAllUsers=false)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567037)

Комментарий исходника

```
An event should return a FReply::Handled().ClearUserFocus() to ask the system to clear user focus
```

<a id="sym-1569636"></a>

## FReply::CancelFocusRequest

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 67 · prototype

```
FReply & FReply::CancelFocusRequest()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567038)

Комментарий исходника

```
An event should rarely invoke FReply::CancelFocusRequest. This will change the reply
 so that it no longer contains a request for the system to set or clear focus. 
 This is most useful when a reply has been cached for use in async operations.
```

<a id="sym-1569637"></a>

## FReply::SetNavigation

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 70 · function

```
FReply & FReply::SetNavigation(EUINavigation InNavigationType,const ENavigationGenesis InNavigationGenesis,const ENavigationSource InNavigationSource=ENavigationSource::FocusedWidget)
```

Границы Ctags · строки 70–77

```
72 Записывает в this->NavigationType значение InNavigationType
73 Записывает в this->NavigationGenesis значение InNavigationGenesis
74 Записывает в this->NavigationSource значение InNavigationSource
75 Записывает в this->NavigationDestination значение nullptr
76 Возвращает Me()
```

<a id="sym-1569638"></a>

## FReply::SetNavigation

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 80 · function

```
FReply & FReply::SetNavigation(TSharedRef<SWidget> InNavigationDestination,const ENavigationGenesis InNavigationGenesis,const ENavigationSource InNavigationSource=ENavigationSource::FocusedWidget)
```

Границы Ctags · строки 80–87

```
82 Записывает в this->NavigationType значение EUINavigation::Invalid
83 Записывает в this->NavigationGenesis значение InNavigationGenesis
84 Записывает в this->NavigationSource значение InNavigationSource
85 Записывает в this->NavigationDestination значение InNavigationDestination
86 Возвращает Me()
```

<a id="sym-1569639"></a>

## FReply::LockMouseToWidget

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 93 · function

```
FReply & FReply::LockMouseToWidget(TSharedRef<SWidget> InWidget)
```

Границы Ctags · строки 93–98

```
95 Записывает в this->MouseLockWidget значение InWidget
96 Записывает в this->bShouldReleaseMouseLock значение false
97 Возвращает Me()
```

<a id="sym-1569640"></a>

## FReply::ReleaseMouseLock

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 103 · function

```
FReply & FReply::ReleaseMouseLock()
```

Границы Ctags · строки 103–108

```
105 Записывает в this->bShouldReleaseMouseLock значение true
106 Вызывает MouseLockWidget.Reset()
107 Возвращает Me()
```

<a id="sym-1569641"></a>

## FReply::ReleaseMouseCapture

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 114 · function

```
FReply & FReply::ReleaseMouseCapture()
```

Границы Ctags · строки 114–120

```
116 Вызывает this->MouseCaptor.Reset()
117 Записывает в this->bReleaseMouseCapture значение true
118 Записывает в this->bUseHighPrecisionMouse значение false
119 Возвращает Me()
```

<a id="sym-1569642"></a>

## FReply::DetectDrag

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 129 · function

```
FReply & FReply::DetectDrag(const TSharedRef<SWidget> & DetectDragInMe,FKey MouseButton)
```

Границы Ctags · строки 129–134

```
131 Записывает в this->DetectDragForWidget значение DetectDragInMe
132 Записывает в this->DetectDragForMouseButton значение MouseButton
133 Возвращает Me()
```

<a id="sym-1569643"></a>

## FReply::BeginDragDrop

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 143 · function

```
FReply & FReply::BeginDragDrop(TSharedRef<FDragDropOperation> InDragDropContent)
```

Границы Ctags · строки 143–147

```
145 Записывает в this->DragDropContent значение InDragDropContent
146 Возвращает Me()
```

<a id="sym-1569644"></a>

## FReply::EndDragDrop

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 150 · function

```
FReply & FReply::EndDragDrop()
```

Границы Ctags · строки 150–154

```
152 Записывает в this->bEndDragDrop значение true
153 Возвращает Me()
```

<a id="sym-1569645"></a>

## FReply::PreventThrottling

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 157 · function

```
FReply & FReply::PreventThrottling()
```

Границы Ctags · строки 157–161

```
159 Записывает в this->bPreventThrottling значение true
160 Возвращает Me()
```

<a id="sym-1569646"></a>

## FReply::ShouldReleaseMouse

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 166 · function

```
bool FReply::ShouldReleaseMouse() const
```

AST · строки 166–166

```
166 Возвращает bReleaseMouseCapture
```

<a id="sym-1569647"></a>

## FReply::ShouldSetUserFocus

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 169 · function

```
bool FReply::ShouldSetUserFocus() const
```

AST · строки 169–169

```
169 Возвращает bSetUserFocus
```

<a id="sym-1569648"></a>

## FReply::ShouldReleaseUserFocus

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 172 · function

```
bool FReply::ShouldReleaseUserFocus() const
```

AST · строки 172–172

```
172 Возвращает bReleaseUserFocus
```

<a id="sym-1569649"></a>

## FReply::AffectsAllUsers

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 175 · function

```
bool FReply::AffectsAllUsers() const
```

AST · строки 175–175

```
175 Возвращает bAllUsers
```

<a id="sym-1569650"></a>

## FReply::ShouldUseHighPrecisionMouse

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 178 · function

```
bool FReply::ShouldUseHighPrecisionMouse() const
```

AST · строки 178–178

```
178 Возвращает bUseHighPrecisionMouse
```

<a id="sym-1569651"></a>

## FReply::ShouldReleaseMouseLock

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 181 · function

```
bool FReply::ShouldReleaseMouseLock() const
```

AST · строки 181–181

```
181 Возвращает bShouldReleaseMouseLock
```

<a id="sym-1569652"></a>

## FReply::ShouldThrottle

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 184 · function

```
bool FReply::ShouldThrottle() const
```

Возвращает результат применения оператора ! к bPreventThrottling.

AST · строки 184–184

```
184 Возвращает !bPreventThrottling
```

<a id="sym-1569653"></a>

## FReply::GetMouseLockWidget

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 187 · function

```
TSharedPtr<SWidget> FReply::GetMouseLockWidget() const
```

Возвращает результат MouseLockWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает MouseLockWidget.Pin()
```

<a id="sym-1569654"></a>

## FReply::GetUserFocusRecepient

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 190 · function

```
TSharedPtr<SWidget> FReply::GetUserFocusRecepient() const
```

Возвращает результат FocusRecipient.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает FocusRecipient.Pin()
```

<a id="sym-1569655"></a>

## FReply::GetFocusCause

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 193 · function

```
EFocusCause FReply::GetFocusCause() const
```

AST · строки 193–193

```
193 Возвращает FocusChangeReason
```

<a id="sym-1569656"></a>

## FReply::GetMouseCaptor

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 196 · function

```
TSharedPtr<SWidget> FReply::GetMouseCaptor() const
```

Возвращает результат MouseCaptor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает MouseCaptor.Pin()
```

<a id="sym-1569657"></a>

## FReply::GetNavigationType

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 199 · function

```
EUINavigation FReply::GetNavigationType() const
```

AST · строки 199–199

```
199 Возвращает NavigationType
```

<a id="sym-1569658"></a>

## FReply::GetNavigationGenesis

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 202 · function

```
ENavigationGenesis FReply::GetNavigationGenesis() const
```

AST · строки 202–202

```
202 Возвращает NavigationGenesis
```

<a id="sym-1569659"></a>

## FReply::GetNavigationSource

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 205 · function

```
ENavigationSource FReply::GetNavigationSource() const
```

AST · строки 205–205

```
205 Возвращает NavigationSource
```

<a id="sym-1569660"></a>

## FReply::GetNavigationDestination

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 208 · function

```
TSharedPtr<SWidget> FReply::GetNavigationDestination() const
```

Возвращает результат NavigationDestination.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает NavigationDestination.Pin()
```

<a id="sym-1569661"></a>

## FReply::GetDragDropContent

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 211 · function

```
const TSharedPtr<FDragDropOperation> & FReply::GetDragDropContent() const
```

Границы Ctags · строки 211–211

```
211 Возвращает DragDropContent
```

<a id="sym-1569662"></a>

## FReply::ShouldEndDragDrop

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 214 · function

```
bool FReply::ShouldEndDragDrop() const
```

AST · строки 214–214

```
214 Возвращает bEndDragDrop
```

<a id="sym-1569663"></a>

## FReply::GetDetectDragRequest

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 217 · function

```
TSharedPtr<SWidget> FReply::GetDetectDragRequest() const
```

Возвращает результат DetectDragForWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает DetectDragForWidget.Pin()
```

<a id="sym-1569664"></a>

## FReply::GetDetectDragRequestButton

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 220 · function

```
FKey FReply::GetDetectDragRequestButton() const
```

AST · строки 220–220

```
220 Возвращает DetectDragForMouseButton
```

<a id="sym-1569665"></a>

## FReply::GetRequestedMousePos

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 223 · function

```
const TOptional<FIntPoint> & FReply::GetRequestedMousePos() const
```

Границы Ctags · строки 223–223

```
223 Возвращает RequestedMousePos
```

<a id="sym-1569666"></a>

## FReply::ToString

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 226 · prototype

```
FString FReply::ToString()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567039)

Комментарий исходника

```
Converts the reply into an string representation.
```

<a id="sym-1569667"></a>

## FReply::Handled

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 233 · function

```
FReply FReply::Handled()
```

Возвращает результат FReply с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FReply(true)
```

<a id="sym-1569668"></a>

## FReply::Unhandled

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 241 · function

```
FReply FReply::Unhandled()
```

Возвращает результат FReply с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FReply(false)
```

<a id="sym-1569669"></a>

## FReply::FReply

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 248 · prototype

```
FReply::FReply(const FReply &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567033)

Комментарий исходника

```
Default copy constructor.
```

<a id="sym-1569670"></a>

## FReply::operator =

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 251 · prototype

```
FReply & FReply::operator =(const FReply &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567034)

Комментарий исходника

```
Default copy-assignment operator.
```

<a id="sym-1569671"></a>

## FReply::FReply

Source/Runtime/SlateCore/Public/Input/Reply.h, строка 258 · prototype

```
FReply::FReply(bool bIsHandled)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567032)

Комментарий исходника

```
Hidden default constructor.
```

<a id="sym-1569672"></a>

## FReplyBase::IsEventHandled

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 19 · function

```
bool FReplyBase::IsEventHandled() const
```

AST · строки 19–19

```
19 Возвращает bIsHandled
```

<a id="sym-1569673"></a>

## FReplyBase::GetHandler

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 22 · function

```
const TSharedPtr<SWidget> FReplyBase::GetHandler() const
```

AST · строки 22–22

```
22 Возвращает EventHandler
```

<a id="sym-1569674"></a>

## FReplyBase::FReplyBase

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 27 · function

```
FReplyBase::FReplyBase(bool InIsHandled)
```

AST · строки 27–30

```
28 Инициализирует — : bIsHandled(InIsHandled)
29 Пустое тело функции.
```

<a id="sym-1569675"></a>

## TReplyBase::TReplyBase

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 43 · function

```
TReplyBase::TReplyBase(bool bIsHandled)
```

AST · строки 43–46

```
44 Инициализирует — : FReplyBase( bIsHandled )
45 Пустое тело функции.
```

<a id="sym-1569676"></a>

## TReplyBase::SetHandler

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 52 · function

```
ReplyType & TReplyBase::SetHandler(const TSharedRef<SWidget> & InHandler)
```

Границы Ctags · строки 52–56

```
54 Записывает в this->EventHandler значение InHandler
55 Возвращает Me()
```

<a id="sym-1569677"></a>

## TReplyBase::Me

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 59 · function

```
ReplyType & TReplyBase::Me()
```

Границы Ctags · строки 59–62

```
61 Возвращает static_cast<ReplyType&>(*this)
```

<a id="sym-1569678"></a>

## FNoReply::Unhandled

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 69 · function

```
FNoReply FNoReply::Unhandled()
```

Возвращает результат FNoReply без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FNoReply()
```

<a id="sym-1569679"></a>

## FNoReply::FNoReply

Source/Runtime/SlateCore/Public/Input/ReplyBase.h, строка 70 · function

```
FNoReply::FNoReply()
```

AST · строки 70–70

```
70 Инициализирует — : TReplyBase<FNoReply>(false)
70 Пустое тело функции.
```

<a id="sym-1569680"></a>

## FArrangedChildren::FArrangedChildren

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 31 · function

```
FArrangedChildren::FArrangedChildren(EVisibility InVisibilityFilter,bool bInAllow3DWidgets=false)
```

AST · строки 31–35

```
32 Инициализирует — : VisibilityFilter( InVisibilityFilter ) , bAllow3DWidgets( bInAllow3DWidgets )
34 Пустое тело функции.
```

<a id="sym-1569681"></a>

## FArrangedChildren::Hittest2_FromArray

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 38 · function

```
FArrangedChildren FArrangedChildren::Hittest2_FromArray(const TArrayView<FWidgetAndPointer> InWidgets)
```

AST · строки 38–47

```
40 Объявляет — FArrangedChildren Temp( EVisibility::All );
41 Вызывает Temp.Array.Reserve(InWidgets.Num())
42 Перебор — for (const FWidgetAndPointer& WidgetAndPointer : InWidgets)
44   Вызывает Temp.Array.Add(WidgetAndPointer)
46 Возвращает Temp
```

<a id="sym-1569682"></a>

## FArrangedChildren::Reverse

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 50 · function

```
void FArrangedChildren::Reverse()
```

AST · строки 50–57

```
52 Объявляет — int32 LastElementIndex = Array.Num() - 1;
53 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Array.Num()/2; ++WidgetIndex )
55   Вызывает Array.Swap( WidgetIndex, LastElementIndex - WidgetIndex )
```

<a id="sym-1569683"></a>

## FArrangedChildren::AddWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 66 · function

```
void FArrangedChildren::AddWidget(EVisibility VisibilityOverride,const FArrangedWidget & InWidgetGeometry)
```

AST · строки 66–72

```
68 Если ( Accepts(VisibilityOverride) )
70   Вызывает Array.Add(InWidgetGeometry)
```

<a id="sym-1569684"></a>

## FArrangedChildren::InsertWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 74 · function

```
void FArrangedChildren::InsertWidget(EVisibility VisibilityOverride,const FArrangedWidget & InWidgetGeometry,int32 Index)
```

AST · строки 74–80

```
76 Если (Accepts(VisibilityOverride))
78   Вызывает Array.Insert(InWidgetGeometry, Index)
```

<a id="sym-1569685"></a>

## FArrangedChildren::Reserve

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 83 · function

```
void FArrangedChildren::Reserve(FArrangedWidgetArray::SizeType Number)
```

Передаёт управление Array.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Array.Reserve(Number)
```

<a id="sym-1569686"></a>

## FArrangedChildren::AddWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 92 · prototype

```
void FArrangedChildren::AddWidget(const FArrangedWidget & InWidgetGeometry)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567040)

Комментарий исходника

```
Add an arranged widget (i.e. widget and its resulting geometry) to the list of Arranged children
based on the the visibility filter and the arranged widget's visibility
```

<a id="sym-1569687"></a>

## FArrangedChildren::InsertWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 94 · prototype

```
void FArrangedChildren::InsertWidget(const FArrangedWidget & InWidgetGeometry,int32 Index)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567041)

<a id="sym-1569688"></a>

## FArrangedChildren::SetFilter

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 96 · function

```
void FArrangedChildren::SetFilter(EVisibility InVisibility)
```

Выполняет присваивание VisibilityFilter из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в VisibilityFilter значение InVisibility
```

<a id="sym-1569689"></a>

## FArrangedChildren::GetFilter

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 101 · function

```
EVisibility FArrangedChildren::GetFilter() const
```

AST · строки 101–104

```
103 Возвращает VisibilityFilter
```

<a id="sym-1569690"></a>

## FArrangedChildren::Accepts

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 106 · function

```
bool FArrangedChildren::Accepts(EVisibility InVisibility) const
```

Возвращает результат EVisibility::DoesVisibilityPassFilter с аргументами InVisibility, VisibilityFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает EVisibility::DoesVisibilityPassFilter(InVisibility, VisibilityFilter)
```

<a id="sym-1569691"></a>

## FArrangedChildren::Allows3DWidgets

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 111 · function

```
bool FArrangedChildren::Allows3DWidgets() const
```

AST · строки 111–114

```
113 Возвращает bAllow3DWidgets
```

<a id="sym-1569692"></a>

## FArrangedChildren::GetInternalArray

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 128 · function

```
FArrangedWidgetArray & FArrangedChildren::GetInternalArray()
```

Границы Ctags · строки 128–131

```
130 Возвращает Array
```

<a id="sym-1569693"></a>

## FArrangedChildren::GetInternalArray

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 133 · function

```
const FArrangedWidgetArray & FArrangedChildren::GetInternalArray() const
```

Границы Ctags · строки 133–136

```
135 Возвращает Array
```

<a id="sym-1569694"></a>

## FArrangedChildren::Num

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 138 · function

```
int32 FArrangedChildren::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Array.Num()
```

<a id="sym-1569695"></a>

## FArrangedChildren::operator []

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 143 · function

```
const FArrangedWidget & FArrangedChildren::operator [](int32 Index) const
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 143–146

```
145 Возвращает Array[Index]
```

<a id="sym-1569696"></a>

## FArrangedChildren::operator []

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 148 · function

```
FArrangedWidget & FArrangedChildren::operator [](int32 Index)
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 148–151

```
150 Возвращает Array[Index]
```

<a id="sym-1569697"></a>

## FArrangedChildren::Last

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 153 · function

```
const FArrangedWidget & FArrangedChildren::Last() const
```

Возвращает результат Array.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–156

```
155 Возвращает Array.Last()
```

<a id="sym-1569698"></a>

## FArrangedChildren::Last

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 158 · function

```
FArrangedWidget & FArrangedChildren::Last()
```

Возвращает результат Array.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает Array.Last()
```

<a id="sym-1569699"></a>

## FArrangedChildren::FindItemIndex

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 163 · function

```
int32 FArrangedChildren::FindItemIndex(const FArrangedWidget & ItemToFind) const
```

Возвращает результат Array.Find с аргументами ItemToFind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает Array.Find(ItemToFind)
```

<a id="sym-1569700"></a>

## FArrangedChildren::IndexOfByPredicate

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 169 · function

```
int32 FArrangedChildren::IndexOfByPredicate(const PredicateType & Pred) const
```

Возвращает результат Array.IndexOfByPredicate с аргументами  Pred . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Array.IndexOfByPredicate( Pred )
```

<a id="sym-1569701"></a>

## FArrangedChildren::FindLastByPredicate

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 175 · function

```
int32 FArrangedChildren::FindLastByPredicate(const PredicateType & Pred) const
```

Возвращает результат Array.FindLastByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Array.FindLastByPredicate(Pred)
```

<a id="sym-1569702"></a>

## FArrangedChildren::Remove

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 180 · function

```
void FArrangedChildren::Remove(int32 Index,int32 Count=1)
```

Передаёт управление Array.RemoveAt с аргументами Index, Count. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Array.RemoveAt(Index, Count)
```

<a id="sym-1569703"></a>

## FArrangedChildren::Append

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 185 · function

```
void FArrangedChildren::Append(const FArrangedChildren & Source)
```

Передаёт управление Array.Append с аргументами  Source.Array . Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Array.Append( Source.Array )
```

<a id="sym-1569704"></a>

## FArrangedChildren::Empty

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 190 · function

```
void FArrangedChildren::Empty()
```

Передаёт управление Array.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает Array.Reset()
```

<a id="sym-1569705"></a>

## FArrangedChildren::IsValidIndex

Source/Runtime/SlateCore/Public/Layout/ArrangedChildren.h, строка 195 · function

```
bool FArrangedChildren::IsValidIndex(int32 Index)
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-1569706"></a>

## FArrangedWidget::FArrangedWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 21 · function

```
FArrangedWidget::FArrangedWidget(TSharedRef<SWidget> InWidget,const FGeometry & InGeometry)
```

AST · строки 21–24

```
22 Инициализирует — : Geometry(InGeometry) , Widget(InWidget)
24 Пустое тело функции.
```

<a id="sym-1569707"></a>

## FArrangedWidget::GetNullWidget

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 26 · prototype

```
const FArrangedWidget & FArrangedWidget::GetNullWidget()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567042)

<a id="sym-1569708"></a>

## FArrangedWidget::GetWidgetPtr

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 31 · function

```
SWidget * FArrangedWidget::GetWidgetPtr() const
```

AST · строки 31–34

```
33 Возвращает &Widget.Get()
```

<a id="sym-1569709"></a>

## FArrangedWidget::ToString

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 41 · prototype

```
FString FArrangedWidget::ToString() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567043)

Комментарий исходника

```
Gets the string representation of the Widget and corresponding Geometry.

@return String representation.
```

<a id="sym-1569710"></a>

## FArrangedWidget::operator ==

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 51 · function

```
bool FArrangedWidget::operator ==(const FArrangedWidget & Other) const
```

Результат определяет оператор == для левого операнда Widget и правого операнда Other.Widget.

AST · строки 51–54

```
53 Возвращает Widget == Other.Widget
```

<a id="sym-1569711"></a>

## FWidgetAndPointer::FWidgetAndPointer

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 68 · prototype

```
UE_API FWidgetAndPointer::FWidgetAndPointer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567044)

<a id="sym-1569712"></a>

## FWidgetAndPointer::FWidgetAndPointer

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 69 · prototype

```
UE_API FWidgetAndPointer::FWidgetAndPointer(const FArrangedWidget & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567045)

<a id="sym-1569713"></a>

## FWidgetAndPointer::FWidgetAndPointer

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 70 · prototype

```
UE_API FWidgetAndPointer::FWidgetAndPointer(const FArrangedWidget & InWidget,TOptional<FVirtualPointerPosition> InPosition)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567046)

<a id="sym-1569714"></a>

## FWidgetAndPointer::GetPointerPosition

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 72 · function

```
TOptional<FVirtualPointerPosition> FWidgetAndPointer::GetPointerPosition() const
```

AST · строки 72–75

```
74 Возвращает OptionalPointerPosition
```

<a id="sym-1569715"></a>

## FWidgetAndPointer::SetPointerPosition

Source/Runtime/SlateCore/Public/Layout/ArrangedWidget.h, строка 77 · function

```
void FWidgetAndPointer::SetPointerPosition(TOptional<FVirtualPointerPosition> InPosition)
```

Выполняет присваивание OptionalPointerPosition из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в OptionalPointerPosition значение InPosition
```

<a id="sym-1569716"></a>

## TAlignmentWidgetSlotMixin::TAlignmentWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 21 · function

```
TAlignmentWidgetSlotMixin::TAlignmentWidgetSlotMixin()
```

AST · строки 21–24

```
22 Инициализирует — : HAlignment(HAlign_Fill) , VAlignment(VAlign_Fill)
24 Пустое тело функции.
```

<a id="sym-1569717"></a>

## TAlignmentWidgetSlotMixin::TAlignmentWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 26 · function

```
TAlignmentWidgetSlotMixin::TAlignmentWidgetSlotMixin(const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

AST · строки 26–29

```
27 Инициализирует — : HAlignment(InHAlign) , VAlignment(InVAlign)
29 Пустое тело функции.
```

<a id="sym-1569718"></a>

## TAlignmentWidgetSlotMixin::FSlotArgumentsMixin::HAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 38 · function

```
MixedIntoType::FSlotArguments & TAlignmentWidgetSlotMixin::FSlotArgumentsMixin::HAlign(EHorizontalAlignment InHAlignment)
```

Границы Ctags · строки 38–42

```
40 Записывает в _HAlignment значение InHAlignment
41 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569719"></a>

## TAlignmentWidgetSlotMixin::FSlotArgumentsMixin::VAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 44 · function

```
MixedIntoType::FSlotArguments & TAlignmentWidgetSlotMixin::FSlotArgumentsMixin::VAlign(EVerticalAlignment InVAlignment)
```

Границы Ctags · строки 44–48

```
46 Записывает в _VAlignment значение InVAlignment
47 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569720"></a>

## TAlignmentWidgetSlotMixin::ConstructMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 56 · function

```
void TAlignmentWidgetSlotMixin::ConstructMixin(const FChildren & SlotOwner,FSlotArgumentsMixin && InArgs)
```

AST · строки 56–60

```
58 Записывает в HAlignment значение InArgs._HAlignment.Get(HAlignment)
59 Записывает в VAlignment значение InArgs._VAlignment.Get(VAlignment)
```

<a id="sym-1569721"></a>

## TAlignmentWidgetSlotMixin::SetHorizontalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 63 · function

```
void TAlignmentWidgetSlotMixin::SetHorizontalAlignment(EHorizontalAlignment Alignment)
```

AST · строки 63–70

```
65 Если (HAlignment != Alignment)
67   Записывает в HAlignment значение Alignment
68   Вызывает static_cast<MixedIntoType*>(this)->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1569722"></a>

## TAlignmentWidgetSlotMixin::GetHorizontalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 72 · function

```
EHorizontalAlignment TAlignmentWidgetSlotMixin::GetHorizontalAlignment() const
```

AST · строки 72–75

```
74 Возвращает HAlignment
```

<a id="sym-1569723"></a>

## TAlignmentWidgetSlotMixin::SetVerticalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 77 · function

```
void TAlignmentWidgetSlotMixin::SetVerticalAlignment(EVerticalAlignment Alignment)
```

AST · строки 77–84

```
79 Если (VAlignment != Alignment)
81   Записывает в VAlignment значение Alignment
82   Вызывает static_cast<MixedIntoType*>(this)->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1569724"></a>

## TAlignmentWidgetSlotMixin::GetVerticalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 86 · function

```
EVerticalAlignment TAlignmentWidgetSlotMixin::GetVerticalAlignment() const
```

AST · строки 86–89

```
88 Возвращает VAlignment
```

<a id="sym-1569725"></a>

## TAlignmentSingleWidgetSlotMixin::TAlignmentSingleWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 105 · function

```
TAlignmentSingleWidgetSlotMixin::TAlignmentSingleWidgetSlotMixin(WidgetType & InParent)
```

AST · строки 105–108

```
106 Инициализирует — : HAlignment(HAlign_Fill) , VAlignment(VAlign_Fill)
108 Пустое тело функции.
```

<a id="sym-1569726"></a>

## TAlignmentSingleWidgetSlotMixin::TAlignmentSingleWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 111 · function

```
TAlignmentSingleWidgetSlotMixin::TAlignmentSingleWidgetSlotMixin(WidgetType & InParent,const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

AST · строки 111–114

```
112 Инициализирует — : HAlignment(InHAlign) , VAlignment(InVAlign)
114 Пустое тело функции.
```

<a id="sym-1569727"></a>

## TAlignmentSingleWidgetSlotMixin::FSlotArgumentsMixin::HAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 123 · function

```
MixedIntoType::FSlotArguments & TAlignmentSingleWidgetSlotMixin::FSlotArgumentsMixin::HAlign(EHorizontalAlignment InHAlignment)
```

Границы Ctags · строки 123–127

```
125 Записывает в _HAlignment значение InHAlignment
126 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569728"></a>

## TAlignmentSingleWidgetSlotMixin::FSlotArgumentsMixin::VAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 129 · function

```
MixedIntoType::FSlotArguments & TAlignmentSingleWidgetSlotMixin::FSlotArgumentsMixin::VAlign(EVerticalAlignment InVAlignment)
```

Границы Ctags · строки 129–133

```
131 Записывает в _VAlignment значение InVAlignment
132 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569729"></a>

## TAlignmentSingleWidgetSlotMixin::ConstructMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 141 · function

```
void TAlignmentSingleWidgetSlotMixin::ConstructMixin(FSlotArgumentsMixin && InArgs)
```

AST · строки 141–145

```
143 Записывает в HAlignment значение InArgs._HAlignment.Get(HAlignment)
144 Записывает в VAlignment значение InArgs._VAlignment.Get(VAlignment)
```

<a id="sym-1569730"></a>

## TAlignmentSingleWidgetSlotMixin::HAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 149 · function

```
MixedIntoType & TAlignmentSingleWidgetSlotMixin::HAlign(EHorizontalAlignment InHAlignment)
```

Границы Ctags · строки 149–153

```
151 Записывает в HAlignment значение InHAlignment
152 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569731"></a>

## TAlignmentSingleWidgetSlotMixin::VAlign

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 156 · function

```
MixedIntoType & TAlignmentSingleWidgetSlotMixin::VAlign(EVerticalAlignment InVAlignment)
```

Границы Ctags · строки 156–160

```
158 Записывает в VAlignment значение InVAlignment
159 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569732"></a>

## TAlignmentSingleWidgetSlotMixin::SetHorizontalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 163 · function

```
void TAlignmentSingleWidgetSlotMixin::SetHorizontalAlignment(EHorizontalAlignment Alignment)
```

AST · строки 163–170

```
165 Если (HAlignment != Alignment)
167   Записывает в HAlignment значение Alignment
168   Вызывает static_cast<MixedIntoType*>(this)->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1569733"></a>

## TAlignmentSingleWidgetSlotMixin::GetHorizontalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 172 · function

```
EHorizontalAlignment TAlignmentSingleWidgetSlotMixin::GetHorizontalAlignment() const
```

AST · строки 172–175

```
174 Возвращает HAlignment
```

<a id="sym-1569734"></a>

## TAlignmentSingleWidgetSlotMixin::SetVerticalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 177 · function

```
void TAlignmentSingleWidgetSlotMixin::SetVerticalAlignment(EVerticalAlignment Alignment)
```

AST · строки 177–184

```
179 Если (VAlignment != Alignment)
181   Записывает в VAlignment значение Alignment
182   Вызывает static_cast<MixedIntoType*>(this)->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1569735"></a>

## TAlignmentSingleWidgetSlotMixin::GetVerticalAlignment

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 186 · function

```
EVerticalAlignment TAlignmentSingleWidgetSlotMixin::GetVerticalAlignment() const
```

AST · строки 186–189

```
188 Возвращает VAlignment
```

<a id="sym-1569736"></a>

## TPaddingWidgetSlotMixin::TPaddingWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 204 · function

```
TPaddingWidgetSlotMixin::TPaddingWidgetSlotMixin()
```

AST · строки 204–206

```
205 Инициализирует — : SlotPaddingAttribute(*static_cast<MixedIntoType*>(this))
206 Пустое тело функции.
```

<a id="sym-1569737"></a>

## TPaddingWidgetSlotMixin::TPaddingWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 207 · function

```
TPaddingWidgetSlotMixin::TPaddingWidgetSlotMixin(const FMargin & Margin)
```

AST · строки 207–209

```
208 Инициализирует — : SlotPaddingAttribute(*static_cast<MixedIntoType*>(this), Margin)
209 Пустое тело функции.
```

<a id="sym-1569738"></a>

## TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 219 · function

```
MixedIntoType::FSlotArguments & TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding(TAttribute<FMargin> InPadding)
```

Границы Ctags · строки 219–223

```
221 Записывает в _Padding значение MoveTemp(InPadding)
222 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569739"></a>

## TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 225 · function

```
MixedIntoType::FSlotArguments & TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Uniform)
```

Границы Ctags · строки 225–229

```
227 Записывает в _Padding значение FMargin(Uniform)
228 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569740"></a>

## TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 231 · function

```
MixedIntoType::FSlotArguments & TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 231–235

```
233 Записывает в _Padding значение FMargin(Horizontal, Vertical)
234 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569741"></a>

## TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 237 · function

```
MixedIntoType::FSlotArguments & TPaddingWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 237–241

```
239 Записывает в _Padding значение FMargin(Left, Top, Right, Bottom)
240 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569742"></a>

## TPaddingWidgetSlotMixin::ConstructMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 245 · function

```
void TPaddingWidgetSlotMixin::ConstructMixin(const FChildren & SlotOwner,FSlotArgumentsMixin && InArgs)
```

AST · строки 245–251

```
247 Если (InArgs._Padding.IsSet())
249   Вызывает SlotPaddingAttribute.Assign(*static_cast<MixedIntoType*>(this), MoveTemp(InArgs._Padding))
```

<a id="sym-1569743"></a>

## TPaddingWidgetSlotMixin::RegisterAttributesMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 253 · function

```
void TPaddingWidgetSlotMixin::RegisterAttributesMixin(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Передаёт управление SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME с аргументами MixedIntoType, AttributeInitializer, "Slot.Padding", SlotPaddingAttribute, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(MixedIntoType, AttributeInitializer, "Slot.Padding", SlotPaddingAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1569744"></a>

## TPaddingWidgetSlotMixin::SetPadding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 259 · function

```
void TPaddingWidgetSlotMixin::SetPadding(TAttribute<FMargin> InPadding)
```

AST · строки 259–262

```
261 Вызывает SlotPaddingAttribute.Assign(static_cast<MixedIntoType&>(*this), MoveTemp(InPadding))
```

<a id="sym-1569745"></a>

## TPaddingWidgetSlotMixin::GetPadding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 264 · function

```
FMargin TPaddingWidgetSlotMixin::GetPadding() const
```

Возвращает результат SlotPaddingAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает SlotPaddingAttribute.Get()
```

<a id="sym-1569746"></a>

## TPaddingSingleWidgetSlotMixin::TPaddingSingleWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 282 · function

```
TPaddingSingleWidgetSlotMixin::TPaddingSingleWidgetSlotMixin(WidgetType & InParent)
```

AST · строки 282–284

```
283 Инициализирует — : SlotPaddingAttribute(InParent)
284 Пустое тело функции.
```

<a id="sym-1569747"></a>

## TPaddingSingleWidgetSlotMixin::TPaddingSingleWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 287 · function

```
TPaddingSingleWidgetSlotMixin::TPaddingSingleWidgetSlotMixin(WidgetType & InParent,const FMargin & Margin)
```

AST · строки 287–289

```
288 Инициализирует — : SlotPaddingAttribute(InParent, Margin)
289 Пустое тело функции.
```

<a id="sym-1569748"></a>

## TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 299 · function

```
MixedIntoType::FSlotArguments & TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding(TAttribute<FMargin> InPadding)
```

Границы Ctags · строки 299–303

```
301 Записывает в _Padding значение MoveTemp(InPadding)
302 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569749"></a>

## TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 305 · function

```
MixedIntoType::FSlotArguments & TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Uniform)
```

Границы Ctags · строки 305–309

```
307 Записывает в _Padding значение FMargin(Uniform)
308 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569750"></a>

## TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 311 · function

```
MixedIntoType::FSlotArguments & TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 311–315

```
313 Записывает в _Padding значение FMargin(Horizontal, Vertical)
314 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569751"></a>

## TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 317 · function

```
MixedIntoType::FSlotArguments & TPaddingSingleWidgetSlotMixin::FSlotArgumentsMixin::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 317–321

```
319 Записывает в _Padding значение FMargin(Left, Top, Right, Bottom)
320 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569752"></a>

## TPaddingSingleWidgetSlotMixin::ConstructMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 325 · function

```
void TPaddingSingleWidgetSlotMixin::ConstructMixin(FSlotArgumentsMixin && InArgs)
```

AST · строки 325–333

```
327 Если (InArgs._Padding.IsSet())
329   Объявляет — SWidget* OwnerWidget = static_cast<MixedIntoType*>(this)->GetOwnerWidget();
330   Вызывает check(OwnerWidget)
331   Вызывает SlotPaddingAttribute.Assign(*OwnerWidget, MoveTemp(InArgs._Padding))
```

<a id="sym-1569753"></a>

## TPaddingSingleWidgetSlotMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 337 · function

```
MixedIntoType & TPaddingSingleWidgetSlotMixin::Padding(TAttribute<FMargin> InPadding)
```

Границы Ctags · строки 337–341

```
339 Вызывает SetPadding(MoveTemp(InPadding))
340 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569754"></a>

## TPaddingSingleWidgetSlotMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 344 · function

```
MixedIntoType & TPaddingSingleWidgetSlotMixin::Padding(float Uniform)
```

Границы Ctags · строки 344–348

```
346 Вызывает SetPadding(FMargin(Uniform))
347 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569755"></a>

## TPaddingSingleWidgetSlotMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 351 · function

```
MixedIntoType & TPaddingSingleWidgetSlotMixin::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 351–355

```
353 Вызывает SetPadding(FMargin(Horizontal, Vertical))
354 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569756"></a>

## TPaddingSingleWidgetSlotMixin::Padding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 358 · function

```
MixedIntoType & TPaddingSingleWidgetSlotMixin::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 358–362

```
360 Вызывает SetPadding(FMargin(Left, Top, Right, Bottom))
361 Возвращает *(static_cast<MixedIntoType*>(this))
```

<a id="sym-1569757"></a>

## TPaddingSingleWidgetSlotMixin::SetPadding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 365 · function

```
void TPaddingSingleWidgetSlotMixin::SetPadding(TAttribute<FMargin> InPadding)
```

AST · строки 365–370

```
367 Объявляет — SWidget* OwnerWidget = static_cast<MixedIntoType*>(this)->GetOwnerWidget();
368 Вызывает check(OwnerWidget)
369 Вызывает SlotPaddingAttribute.Assign(*OwnerWidget, MoveTemp(InPadding))
```

<a id="sym-1569758"></a>

## TPaddingSingleWidgetSlotMixin::GetPadding

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 372 · function

```
FMargin TPaddingSingleWidgetSlotMixin::GetPadding() const
```

Возвращает результат SlotPaddingAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает SlotPaddingAttribute.Get()
```

<a id="sym-1569759"></a>

## TPaddingSingleWidgetSlotMixin::GetSlotPaddingAttribute

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 383 · function

```
SlotPaddingAttributeRefType TPaddingSingleWidgetSlotMixin::GetSlotPaddingAttribute() const
```

AST · строки 383–388

```
385 Объявляет — WidgetType* Widget = static_cast<WidgetType*>(static_cast<MixedIntoType*>(this)->GetOwnerWidget());
386 Вызывает check(Widget)
387 Возвращает SlotPaddingAttributeRefType(Widget->template SharedThis<WidgetType>(Widget), SlotPaddingAttribute)
```

<a id="sym-1569760"></a>

## TResizingWidgetSlotMixin::TResizingWidgetSlotMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 400 · function

```
TResizingWidgetSlotMixin::TResizingWidgetSlotMixin()
```

AST · строки 400–406

```
401 Инициализирует — : SizeRule(FSizeParam::SizeRule_Stretch) , SizeValue(static_cast<MixedIntoType&>(*this), 1.f) , ShrinkSizeValue(static_cast<MixedIntoType&>(*this), 1.f) , MinSize(static_cast<MixedIntoType&>(*this), 0.0f) , MaxSize(static_cast<MixedIntoType&>(*this), 0.0f)
406 Пустое тело функции.
```

<a id="sym-1569761"></a>

## TResizingWidgetSlotMixin::FSlotArgumentsMixin::SizeParam

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 414 · function

```
MixedIntoType::FSlotArguments & TResizingWidgetSlotMixin::FSlotArgumentsMixin::SizeParam(TOptional<FSizeParam> InSizeParam)
```

Границы Ctags · строки 414–418

```
416 Записывает в _SizeParam значение InSizeParam
417 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569762"></a>

## TResizingWidgetSlotMixin::FSlotArgumentsMixin::MinSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 420 · function

```
MixedIntoType::FSlotArguments & TResizingWidgetSlotMixin::FSlotArgumentsMixin::MinSize(TAttribute<float> InMinSize)
```

Границы Ctags · строки 420–424

```
422 Записывает в _MinSize значение MoveTemp(InMinSize)
423 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569763"></a>

## TResizingWidgetSlotMixin::FSlotArgumentsMixin::MaxSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 426 · function

```
MixedIntoType::FSlotArguments & TResizingWidgetSlotMixin::FSlotArgumentsMixin::MaxSize(TAttribute<float> InMaxSize)
```

Границы Ctags · строки 426–430

```
428 Записывает в _MaxSize значение MoveTemp(InMaxSize)
429 Возвращает static_cast<typename MixedIntoType::FSlotArguments&>(*this)
```

<a id="sym-1569764"></a>

## TResizingWidgetSlotMixin::ConstructMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 439 · function

```
void TResizingWidgetSlotMixin::ConstructMixin(const FChildren & SlotOwner,FSlotArgumentsMixin && InArgs)
```

AST · строки 439–455

```
441 Если (InArgs._MinSize.IsSet())
443   Вызывает SetMinSize(MoveTemp(InArgs._MinSize))
446 Если (InArgs._MaxSize.IsSet())
448   Вызывает SetMaxSize(MoveTemp(InArgs._MaxSize))
451 Если (InArgs._SizeParam.IsSet())
453   Вызывает SetSizeParam(MoveTemp(InArgs._SizeParam.GetValue()))
```

<a id="sym-1569765"></a>

## TResizingWidgetSlotMixin::RegisterAttributesMixin

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 457 · function

```
void TResizingWidgetSlotMixin::RegisterAttributesMixin(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

AST · строки 457–467

```
459 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(MixedIntoType, AttributeInitializer, "Slot.MinSize", MinSize, EInvalidateWidgetReason::Layout)
460 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(MixedIntoType, AttributeInitializer, "Slot.MaxSize", MaxSize, EInvalidateWidgetReason::Layout)
461 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(MixedIntoType, AttributeInitializer, "Slot.SizeValue", SizeValue, EInvalidateWidgetReason::Layout) .UpdatePrerequisite("Slot.MinSize") .UpdatePrerequisite("Slot.MaxSize")
464 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(MixedIntoType, AttributeInitializer, "Slot.ShrinkSizeValue", ShrinkSizeValue, EInvalidateWidgetReason::Layout) .UpdatePrerequisite("Slot.MinSize") .UpdatePrerequisite("Slot.MaxSize")
```

<a id="sym-1569766"></a>

## TResizingWidgetSlotMixin::GetSizeRule

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 471 · function

```
FSizeParam::ESizeRule TResizingWidgetSlotMixin::GetSizeRule() const
```

AST · строки 471–474

```
473 Возвращает SizeRule
```

<a id="sym-1569767"></a>

## TResizingWidgetSlotMixin::GetSizeValue

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 480 · function

```
float TResizingWidgetSlotMixin::GetSizeValue() const
```

Возвращает результат SizeValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает SizeValue.Get()
```

<a id="sym-1569768"></a>

## TResizingWidgetSlotMixin::GetShrinkSizeValue

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 489 · function

```
float TResizingWidgetSlotMixin::GetShrinkSizeValue() const
```

Возвращает результат ShrinkSizeValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает ShrinkSizeValue.Get()
```

<a id="sym-1569769"></a>

## TResizingWidgetSlotMixin::SetSizeParam

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 495 · function

```
void TResizingWidgetSlotMixin::SetSizeParam(FSizeParam InSizeParam)
```

AST · строки 495–518

```
497 Записывает в SizeRule значение InSizeParam.SizeRule
501 Если (SizeRule == FSizeParam::SizeRule_StretchContent)
503   Если (InSizeParam.ShrinkValue.IsSet())
505     Вызывает ShrinkSizeValue.Assign(static_cast<MixedIntoType&>(*this), MoveTemp(InSizeParam.ShrinkValue))
507   Иначе
509     Вызывает ShrinkSizeValue.Assign(static_cast<MixedIntoType&>(*this), InSizeParam.Value)
512 Иначе
514   Вызывает ShrinkSizeValue.Set(static_cast<MixedIntoType&>(*this), 1.f)
517 Вызывает SizeValue.Assign(static_cast<MixedIntoType&>(*this), MoveTemp(InSizeParam.Value))
```

<a id="sym-1569770"></a>

## TResizingWidgetSlotMixin::SetSizeToAuto

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 523 · function

```
void TResizingWidgetSlotMixin::SetSizeToAuto()
```

AST · строки 523–526

```
525 Вызывает SetSizeParam(FAuto())
```

<a id="sym-1569771"></a>

## TResizingWidgetSlotMixin::SetSizeToStretch

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 533 · function

```
void TResizingWidgetSlotMixin::SetSizeToStretch(TAttribute<float> InStretchCoefficient)
```

AST · строки 533–536

```
535 Вызывает SetSizeParam(FStretch(MoveTemp(InStretchCoefficient)))
```

<a id="sym-1569772"></a>

## TResizingWidgetSlotMixin::SetSizeToStretchContent

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 544 · function

```
void TResizingWidgetSlotMixin::SetSizeToStretchContent(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

AST · строки 544–547

```
546 Вызывает SetSizeParam(FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient)))
```

<a id="sym-1569773"></a>

## TResizingWidgetSlotMixin::GetMinSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 550 · function

```
float TResizingWidgetSlotMixin::GetMinSize() const
```

Возвращает результат MinSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает MinSize.Get()
```

<a id="sym-1569774"></a>

## TResizingWidgetSlotMixin::SetMinSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 556 · function

```
void TResizingWidgetSlotMixin::SetMinSize(TAttribute<float> InMinSize)
```

AST · строки 556–559

```
558 Вызывает MinSize.Assign(static_cast<MixedIntoType&>(*this), MoveTemp(InMinSize))
```

<a id="sym-1569775"></a>

## TResizingWidgetSlotMixin::GetMaxSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 562 · function

```
float TResizingWidgetSlotMixin::GetMaxSize() const
```

Возвращает результат MaxSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает MaxSize.Get()
```

<a id="sym-1569776"></a>

## TResizingWidgetSlotMixin::SetMaxSize

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 568 · function

```
void TResizingWidgetSlotMixin::SetMaxSize(TAttribute<float> InMaxSize)
```

AST · строки 568–571

```
570 Вызывает MaxSize.Assign(static_cast<MixedIntoType&>(*this), MoveTemp(InMaxSize))
```

<a id="sym-1569777"></a>

## TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 601 · function

```
TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot()
```

AST · строки 601–605

```
602 Инициализирует — : TWidgetSlotWithAttributeSupport<SlotType>() , TPaddingWidgetSlotMixin<SlotType>() , TAlignmentWidgetSlotMixin<SlotType>()
605 Пустое тело функции.
```

<a id="sym-1569778"></a>

## TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 607 · function

```
TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot(FChildren & InOwner)
```

AST · строки 607–611

```
608 Инициализирует — : TWidgetSlotWithAttributeSupport<SlotType>(InOwner) , TPaddingWidgetSlotMixin<SlotType>() , TAlignmentWidgetSlotMixin<SlotType>()
611 Пустое тело функции.
```

<a id="sym-1569779"></a>

## TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 613 · function

```
TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot(const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

AST · строки 613–617

```
614 Инициализирует — : TWidgetSlotWithAttributeSupport<SlotType>() , TPaddingWidgetSlotMixin<SlotType>() , TAlignmentWidgetSlotMixin<SlotType>(InHAlign, InVAlign)
617 Пустое тело функции.
```

<a id="sym-1569780"></a>

## TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 619 · function

```
TBasicLayoutWidgetSlot::TBasicLayoutWidgetSlot(FChildren & InOwner,const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

AST · строки 619–623

```
620 Инициализирует — : TWidgetSlotWithAttributeSupport<SlotType>(InOwner) , TPaddingWidgetSlotMixin<SlotType>() , TAlignmentWidgetSlotMixin<SlotType>(InHAlign, InVAlign)
623 Пустое тело функции.
```

<a id="sym-1569781"></a>

## TBasicLayoutWidgetSlot::SLATE_SLOT_BEGIN_ARGS_TwoMixins

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 626 · function

```
TBasicLayoutWidgetSlot::SLATE_SLOT_BEGIN_ARGS_TwoMixins(TBasicLayoutWidgetSlot,TSlotBase<SlotType>,TPaddingWidgetSlotMixin<SlotType>,TAlignmentWidgetSlotMixin<SlotType>)
```

Границы Ctags · строки 626–634

```
631 Вызывает TWidgetSlotWithAttributeSupport<SlotType>::Construct(SlotOwner, MoveTemp(InArgs))
632 Вызывает TPaddingWidgetSlotMixin<SlotType>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
633 Вызывает TAlignmentWidgetSlotMixin<SlotType>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1569782"></a>

## TBasicLayoutWidgetSlot::RegisterAttributes

Source/Runtime/SlateCore/Public/Layout/BasicLayoutWidgetSlot.h, строка 636 · function

```
void TBasicLayoutWidgetSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

AST · строки 636–640

```
638 Вызывает TWidgetSlotWithAttributeSupport<SlotType>::RegisterAttributes(AttributeInitializer)
639 Вызывает TPaddingWidgetSlotMixin<SlotType>::RegisterAttributesMixin(AttributeInitializer)
```

<a id="sym-1569783"></a>

## FCombinedChildren::AddChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 23 · function

```
void FCombinedChildren::AddChildren(FChildren & InLinkedChildren)
```

Передаёт управление LinkedChildren.Add с аргументами &InLinkedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает LinkedChildren.Add(&InLinkedChildren)
```

<a id="sym-1569784"></a>

## FCombinedChildren::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 29 · function

```
int32 FCombinedChildren::Num() const
```

AST · строки 29–38

```
31 Объявляет — int32 TotalNum = 0;
32 Перебор — for (const FChildren* Children : LinkedChildren)
34   Обновляет TotalNum операцией += с Children->Num()
37 Возвращает TotalNum
```

<a id="sym-1569785"></a>

## FCombinedChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 40 · function

```
TSharedRef<SWidget> FCombinedChildren::GetChildAt(int32 Index)
```

AST · строки 40–55

```
42 Объявляет — int32 TotalNum = 0;
43 Перебор — for (FChildren* Children : LinkedChildren)
45   Объявляет — const int32 NewTotal = TotalNum + Children->Num();
46   Если (NewTotal > Index)
48     Возвращает Children->GetChildAt(Index - TotalNum)
50   Записывает в TotalNum значение NewTotal
53 Вызывает check(false)
54 Возвращает SNullWidget::NullWidget
```

<a id="sym-1569786"></a>

## FCombinedChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 57 · function

```
TSharedRef<const SWidget> FCombinedChildren::GetChildAt(int32 Index) const
```

AST · строки 57–72

```
59 Объявляет — int32 TotalNum = 0;
60 Перебор — for (const FChildren* Children : LinkedChildren)
62   Объявляет — const int32 NewTotal = TotalNum + Children->Num();
63   Если (NewTotal > Index)
65     Возвращает Children->GetChildAt(Index - TotalNum)
67   Записывает в TotalNum значение NewTotal
70 Вызывает check(false)
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-1569787"></a>

## FCombinedChildren::NumSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 75 · function

```
int32 FCombinedChildren::NumSlot() const
```

AST · строки 75–84

```
77 Объявляет — int32 TotalNum = 0;
78 Перебор — for (const FChildren* Children : LinkedChildren)
80   Обновляет TotalNum операцией += с Children->NumSlot()
83 Возвращает TotalNum
```

<a id="sym-1569788"></a>

## FCombinedChildren::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 86 · function

```
const FSlotBase & FCombinedChildren::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 86–103

```
88 Объявляет — int32 TotalNum = 0;
89 Перебор — for (const FChildren* Children : LinkedChildren)
91   Объявляет — const int32 NewTotal = TotalNum + Children->NumSlot();
92   Если (NewTotal > ChildIndex)
94     Возвращает Children->GetSlotAt(ChildIndex - TotalNum)
96   Записывает в TotalNum значение NewTotal
100 Вызывает check(false)
101 Объявляет — static FSlotBase NullSlot;
102 Возвращает NullSlot
```

<a id="sym-1569789"></a>

## FCombinedChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 105 · function

```
FWidgetRef FCombinedChildren::GetChildRefAt(int32 Index)
```

AST · строки 105–120

```
107 Объявляет — int32 TotalNum = 0;
108 Перебор — for (FChildren* Children : LinkedChildren)
110   Объявляет — const int32 NewTotal = TotalNum + Children->Num();
111   Если (NewTotal > Index)
113     Возвращает Children->GetChildRefAt(Index - TotalNum)
115   Записывает в TotalNum значение NewTotal
118 Вызывает check(false)
119 Возвращает FWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569790"></a>

## FCombinedChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 122 · function

```
FConstWidgetRef FCombinedChildren::GetChildRefAt(int32 Index) const
```

AST · строки 122–137

```
124 Объявляет — int32 TotalNum = 0;
125 Перебор — for (const FChildren* Children : LinkedChildren)
127   Объявляет — const int32 NewTotal = TotalNum + Children->Num();
128   Если (NewTotal > Index)
130     Возвращает Children->GetChildRefAt(Index - TotalNum)
132   Записывает в TotalNum значение NewTotal
135 Вызывает check(false)
136 Возвращает FConstWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569791"></a>

## FNoChildren::FNoChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 154 · function

```
FNoChildren::FNoChildren(SWidget * InOwner)
```

AST · строки 154–157

```
155 Инициализирует — : FChildren(InOwner)
156 Пустое тело функции.
```

<a id="sym-1569792"></a>

## FNoChildren::FNoChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 159 · function

```
FNoChildren::FNoChildren(SWidget * InOwner,FName InName)
```

AST · строки 159–162

```
160 Инициализирует — : FChildren(InOwner, InName)
161 Пустое тело функции.
```

<a id="sym-1569793"></a>

## FNoChildren::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 164 · function

```
int32 FNoChildren::Num() const
```

AST · строки 164–164

```
164 Возвращает 0
```

<a id="sym-1569794"></a>

## FNoChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 166 · function

```
TSharedRef<SWidget> FNoChildren::GetChildAt(int32)
```

AST · строки 166–172

```
170 Вызывает check( false )
171 Возвращает SNullWidget::NullWidget
```

<a id="sym-1569795"></a>

## FNoChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 174 · function

```
TSharedRef<const SWidget> FNoChildren::GetChildAt(int32) const
```

AST · строки 174–180

```
178 Вызывает check( false )
179 Возвращает SNullWidget::NullWidget
```

<a id="sym-1569796"></a>

## FNoChildren::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 184 · function

```
const FSlotBase & FNoChildren::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 184–189

```
186 Вызывает check(false)
187 Объявляет — static FSlotBase NullSlot;
188 Возвращает NullSlot
```

<a id="sym-1569797"></a>

## FNoChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 191 · function

```
FWidgetRef FNoChildren::GetChildRefAt(int32 Index)
```

AST · строки 191–195

```
193 Вызывает check(false)
194 Возвращает FWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569798"></a>

## FNoChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 197 · function

```
FConstWidgetRef FNoChildren::GetChildRefAt(int32 Index) const
```

AST · строки 197–201

```
199 Вызывает check(false)
200 Возвращает FConstWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569799"></a>

## TWeakChild::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 216 · function

```
int32 TWeakChild::Num() const
```

AST · строки 216–219

```
218 Возвращает WidgetPtr.IsValid() ? 1 : 0
```

<a id="sym-1569800"></a>

## TWeakChild::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 221 · function

```
TSharedRef<SWidget> TWeakChild::GetChildAt(int32 ChildIndex)
```

AST · строки 221–225

```
223 Вызывает check(ChildIndex == 0)
224 Возвращает GetWidget()
```

<a id="sym-1569801"></a>

## TWeakChild::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 227 · function

```
TSharedRef<const SWidget> TWeakChild::GetChildAt(int32 ChildIndex) const
```

AST · строки 227–231

```
229 Вызывает check(ChildIndex == 0)
230 Возвращает GetWidget()
```

<a id="sym-1569802"></a>

## TWeakChild::NumSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 234 · function

```
int32 TWeakChild::NumSlot() const
```

AST · строки 234–237

```
236 Возвращает 0
```

<a id="sym-1569803"></a>

## TWeakChild::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 239 · function

```
const FSlotBase & TWeakChild::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 239–244

```
241 Объявляет — static FSlotBase NullSlot;
242 Вызывает check(ChildIndex == 0)
243 Возвращает NullSlot
```

<a id="sym-1569804"></a>

## TWeakChild::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 246 · function

```
FWidgetRef TWeakChild::GetChildRefAt(int32 ChildIndex)
```

AST · строки 246–251

```
248 Вызывает check(ChildIndex == 0)
249 Объявляет — TSharedPtr<SWidget> Widget = WidgetPtr.Pin();
250 Возвращает (Widget.IsValid()) ? FWidgetRef(CopyConstruct, Widget.ToSharedRef()) : FWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569805"></a>

## TWeakChild::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 252 · function

```
FConstWidgetRef TWeakChild::GetChildRefAt(int32 ChildIndex) const
```

AST · строки 252–257

```
254 Вызывает check(ChildIndex == 0)
255 Объявляет — TSharedPtr<SWidget> Widget = WidgetPtr.Pin();
256 Возвращает (Widget.IsValid()) ? FConstWidgetRef(CopyConstruct, Widget.ToSharedRef()) : FConstWidgetRef(ReferenceConstruct, SNullWidget::NullWidget.Get())
```

<a id="sym-1569806"></a>

## TWeakChild::AttachWidget

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 260 · function

```
void TWeakChild::AttachWidget(const TSharedPtr<SWidget> & InWidget)
```

AST · строки 260–272

```
262 Если (WidgetPtr != InWidget)
264   Записывает в WidgetPtr значение InWidget
265   Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
267   Если (InWidget.IsValid() && InWidget != SNullWidget::NullWidget)
269     Вызывает InWidget->AssignParentWidget(GetOwner().AsShared())
```

<a id="sym-1569807"></a>

## TWeakChild::DetachWidget

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 274 · function

```
void TWeakChild::DetachWidget()
```

AST · строки 274–285

```
276 Если (TSharedPtr<SWidget> Widget = WidgetPtr.Pin())
278   Если (Widget != SNullWidget::NullWidget)
280     Вызывает Widget->ConditionallyDetatchParentWidget(&GetOwner())
283   Вызывает WidgetPtr.Reset()
```

<a id="sym-1569808"></a>

## TWeakChild::GetWidget

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 287 · function

```
TSharedRef<SWidget> TWeakChild::GetWidget() const
```

AST · строки 287–292

```
289 Вызывает ensure(Num() > 0)
290 Объявляет — TSharedPtr<SWidget> Widget = WidgetPtr.Pin();
291 Возвращает (Widget.IsValid()) ? Widget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1569809"></a>

## TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 304 · function

```
TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot(SWidget * InOwner)
```

AST · строки 304–308

```
305 Инициализирует — : FChildren(InOwner) , TSlotBase<SlotType>(static_cast<const FChildren&>(*this))
307 Пустое тело функции.
```

<a id="sym-1569810"></a>

## TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 310 · function

```
TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot(SWidget * InOwner,FName InName)
```

AST · строки 310–314

```
311 Инициализирует — : FChildren(InOwner, InName) , TSlotBase<SlotType>(static_cast<const FChildren&>(*this))
313 Пустое тело функции.
```

<a id="sym-1569811"></a>

## TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 316 · prototype

```
TSingleWidgetChildrenWithSlot::TSingleWidgetChildrenWithSlot(std::nullptr_t)
```

Явное объявление · строки 316–316

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569812"></a>

## TSingleWidgetChildrenWithSlot::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 319 · function

```
int32 TSingleWidgetChildrenWithSlot::Num() const
```

AST · строки 319–319

```
319 Возвращает 1
```

<a id="sym-1569813"></a>

## TSingleWidgetChildrenWithSlot::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 321 · function

```
TSharedRef<SWidget> TSingleWidgetChildrenWithSlot::GetChildAt(int32 ChildIndex)
```

AST · строки 321–325

```
323 Вызывает check(ChildIndex == 0)
324 Возвращает this->GetWidget()
```

<a id="sym-1569814"></a>

## TSingleWidgetChildrenWithSlot::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 327 · function

```
TSharedRef<const SWidget> TSingleWidgetChildrenWithSlot::GetChildAt(int32 ChildIndex) const
```

AST · строки 327–331

```
329 Вызывает check(ChildIndex == 0)
330 Возвращает this->GetWidget()
```

<a id="sym-1569815"></a>

## TSingleWidgetChildrenWithSlot::FSlotArguments::FSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 336 · function

```
TSingleWidgetChildrenWithSlot::FSlotArguments::FSlotArguments()
```

AST · строки 336–339

```
337 Инициализирует — : TSlotBase<SlotType>::FSlotArguments(TSlotBase<SlotType>::ConstructSlotIsFChildren)
338 Пустое тело функции.
```

<a id="sym-1569816"></a>

## TSingleWidgetChildrenWithSlot::FSlotArguments::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 343 · function

```
SlotType::FSlotArguments & TSingleWidgetChildrenWithSlot::FSlotArguments::operator [](const TSharedRef<SWidget> & InChildWidget)
```

Границы Ctags · строки 343–347

```
345 Вызывает TSlotBase<SlotType>::FSlotArguments::AttachWidget(InChildWidget)
346 Возвращает static_cast<typename SlotType::FSlotArguments&>(*this)
```

<a id="sym-1569817"></a>

## TSingleWidgetChildrenWithSlot::Construct

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 350 · function

```
void TSingleWidgetChildrenWithSlot::Construct(FSlotArguments && InArgs)
```

AST · строки 350–353

```
352 Вызывает TSlotBase<SlotType>::Construct(*this, MoveTemp(InArgs))
```

<a id="sym-1569818"></a>

## TSingleWidgetChildrenWithSlot::AsSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 356 · function

```
TSlotBase<SlotType> & TSingleWidgetChildrenWithSlot::AsSlot()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 356–356

```
356 Возвращает *this
```

<a id="sym-1569819"></a>

## TSingleWidgetChildrenWithSlot::AsSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 357 · function

```
const TSlotBase<SlotType> & TSingleWidgetChildrenWithSlot::AsSlot() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 357–357

```
357 Возвращает *this
```

<a id="sym-1569820"></a>

## TSingleWidgetChildrenWithSlot::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 364 · function

```
SlotType & TSingleWidgetChildrenWithSlot::operator [](const TSharedRef<SWidget> & InChildWidget)
```

Границы Ctags · строки 364–368

```
366 Вызывает this->AttachWidget(InChildWidget)
367 Возвращает static_cast<SlotType&>(*this)
```

<a id="sym-1569821"></a>

## TSingleWidgetChildrenWithSlot::Expose

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 370 · function

```
SlotType & TSingleWidgetChildrenWithSlot::Expose(SlotType * & OutVarToInit)
```

Границы Ctags · строки 370–374

```
372 Записывает в OutVarToInit значение static_cast<SlotType*>(this)
373 Возвращает static_cast<SlotType&>(*this)
```

<a id="sym-1569822"></a>

## TSingleWidgetChildrenWithSlot::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 377 · function

```
const FSlotBase & TSingleWidgetChildrenWithSlot::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 377–381

```
379 Вызывает check(ChildIndex == 0)
380 Возвращает *this
```

<a id="sym-1569823"></a>

## TSingleWidgetChildrenWithSlot::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 383 · function

```
FWidgetRef TSingleWidgetChildrenWithSlot::GetChildRefAt(int32 ChildIndex)
```

AST · строки 383–387

```
385 Вызывает check(ChildIndex == 0)
386 Возвращает FWidgetRef(ReferenceConstruct, this->GetWidget().Get())
```

<a id="sym-1569824"></a>

## TSingleWidgetChildrenWithSlot::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 388 · function

```
FConstWidgetRef TSingleWidgetChildrenWithSlot::GetChildRefAt(int32 ChildIndex) const
```

AST · строки 388–392

```
390 Вызывает check(ChildIndex == 0)
391 Возвращает FConstWidgetRef(ReferenceConstruct, this->GetWidget().Get())
```

<a id="sym-1569825"></a>

## TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 417 · function

```
TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot(WidgetType * InOwner)
```

AST · строки 417–422

```
418 Инициализирует — : ParentType(InOwner) , PaddingMixinType(*InOwner) , AlignmentMixinType(*InOwner, HAlign_Fill, VAlign_Fill)
421 Пустое тело функции.
```

<a id="sym-1569826"></a>

## TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 425 · function

```
TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot(WidgetType * InOwner,const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

AST · строки 425–430

```
426 Инициализирует — : ParentType(InOwner) , PaddingMixinType(*InOwner) , AlignmentMixinType(*InOwner, InHAlign, InVAlign)
429 Пустое тело функции.
```

<a id="sym-1569827"></a>

## TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 432 · prototype

```
TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot(std::nullptr_t)
```

Явное объявление · строки 432–432

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569828"></a>

## TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 433 · prototype

```
TSingleWidgetChildrenWithBasicLayoutSlot::TSingleWidgetChildrenWithBasicLayoutSlot(std::nullptr_t,const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign)
```

Явное объявление · строки 433–433

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569829"></a>

## TSingleWidgetChildrenWithBasicLayoutSlot::SLATE_SLOT_BEGIN_ARGS_TwoMixins

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 436 · function

```
TSingleWidgetChildrenWithBasicLayoutSlot::SLATE_SLOT_BEGIN_ARGS_TwoMixins(TSingleWidgetChildrenWithBasicLayoutSlot,ParentType,PaddingMixinType,AlignmentMixinType)
```

Границы Ctags · строки 436–444

```
441 Вызывает ParentType::Construct(MoveTemp(InArgs))
442 Вызывает PaddingMixinType::ConstructMixin(MoveTemp(InArgs))
443 Вызывает AlignmentMixinType::ConstructMixin( MoveTemp(InArgs))
```

<a id="sym-1569830"></a>

## TPanelChildren::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 467 · function

```
const FSlotBase & TPanelChildren::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 467–470

```
469 Возвращает *Children[ChildIndex]
```

<a id="sym-1569831"></a>

## TPanelChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 472 · function

```
FWidgetRef TPanelChildren::GetChildRefAt(int32 ChildIndex)
```

AST · строки 472–475

```
474 Возвращает FWidgetRef(ReferenceConstruct, Children[ChildIndex]->GetWidget().Get())
```

<a id="sym-1569832"></a>

## TPanelChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 477 · function

```
FConstWidgetRef TPanelChildren::GetChildRefAt(int32 ChildIndex) const
```

AST · строки 477–480

```
479 Возвращает FConstWidgetRef(ReferenceConstruct, Children[ChildIndex]->GetWidget().Get())
```

<a id="sym-1569833"></a>

## TPanelChildren::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 485 · function

```
int32 TPanelChildren::Num() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает Children.Num()
```

<a id="sym-1569834"></a>

## TPanelChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 490 · function

```
TSharedRef<SWidget> TPanelChildren::GetChildAt(int32 Index)
```

AST · строки 490–493

```
492 Возвращает Children[Index]->GetWidget()
```

<a id="sym-1569835"></a>

## TPanelChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 495 · function

```
TSharedRef<const SWidget> TPanelChildren::GetChildAt(int32 Index) const
```

AST · строки 495–498

```
497 Возвращает Children[Index]->GetWidget()
```

<a id="sym-1569836"></a>

## TPanelChildren::SupportSlotWithSlateAttribute

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 500 · function

```
bool TPanelChildren::SupportSlotWithSlateAttribute() const
```

AST · строки 500–503

```
502 Возвращает bSupportSlotWithSlateAttribute
```

<a id="sym-1569837"></a>

## TPanelChildren::AddSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 506 · function

```
int32 TPanelChildren::AddSlot(typename SlotType::FSlotArguments && SlotArgument)
```

AST · строки 506–513

```
508 Объявляет — TUniquePtr<SlotType> NewSlot = SlotArgument.StealSlot();
509 Вызывает check(NewSlot.Get())
510 Объявляет — int32 Result = Children.Add(MoveTemp(NewSlot));
511 Вызывает Children[Result]->Construct(*this, MoveTemp(SlotArgument))
512 Возвращает Result
```

<a id="sym-1569838"></a>

## TPanelChildren::AddSlots

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 515 · function

```
void TPanelChildren::AddSlots(TArray<typename SlotType::FSlotArguments> SlotArguments)
```

AST · строки 515–522

```
517 Вызывает Children.Reserve(Children.Num() + SlotArguments.Num())
518 Перебор — for (typename SlotType::FSlotArguments& Arg : SlotArguments)
520   Вызывает AddSlot(MoveTemp(Arg))
```

<a id="sym-1569839"></a>

## TPanelChildren::RemoveAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 524 · function

```
void TPanelChildren::RemoveAt(int32 Index)
```

AST · строки 524–534

```
531 Объявляет — TUniquePtr<SlotType> SlotToRemove = MoveTemp(Children[Index]);
532 Вызывает Children.RemoveAt(Index)
533 Вызывает SlotToRemove.Reset()
```

<a id="sym-1569840"></a>

## TPanelChildren::Remove

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 537 · function

```
int32 TPanelChildren::Remove(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 537–549

```
539 Цикл — for (int32 SlotIdx = 0; SlotIdx < Num(); ++SlotIdx)
541   Если (SlotWidget == Children[SlotIdx]->GetWidget())
543     Вызывает Children.RemoveAt(SlotIdx)
544     Возвращает SlotIdx
548 Возвращает INDEX_NONE
```

<a id="sym-1569841"></a>

## TPanelChildren::Empty

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 551 · function

```
void TPanelChildren::Empty(int32 Slack=0)
```

AST · строки 551–567

```
559 Объявляет — TArray<TUniquePtr<SlotType>> ChildrenCopy = MoveTemp(Children);
562 Вызывает Children.Empty()
565 Вызывает ChildrenCopy.Empty(Slack)
566 Записывает в Children значение MoveTemp(ChildrenCopy)
```

<a id="sym-1569842"></a>

## TPanelChildren::InsertSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 569 · function

```
void TPanelChildren::InsertSlot(typename SlotType::FSlotArguments && SlotArgument,int32 Index)
```

AST · строки 569–575

```
571 Объявляет — TUniquePtr<SlotType> NewSlot = SlotArgument.StealSlot();
572 Вызывает check(NewSlot.Get())
573 Вызывает Children.Insert(MoveTemp(NewSlot), Index)
574 Вызывает Children[Index]->Construct(*this, MoveTemp(SlotArgument))
```

<a id="sym-1569843"></a>

## TPanelChildren::Move

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 577 · function

```
void TPanelChildren::Move(int32 IndexToMove,int32 IndexToDestination)
```

AST · строки 577–591

```
580 Объявляет — TUniquePtr<SlotType> SlotToMove = MoveTemp(Children[IndexToMove]);
581 Вызывает Children.RemoveAt(IndexToMove)
582 Вызывает Children.Insert(MoveTemp(SlotToMove), IndexToDestination)
583 Если (bSupportSlotWithSlateAttribute)
585   Вызывает check(Children.Num() > 0)
586   Вызывает Children[0]->RequestSortAttribute()
590 Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569844"></a>

## TPanelChildren::Reserve

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 593 · function

```
void TPanelChildren::Reserve(int32 NumToReserve)
```

Передаёт управление Children.Reserve с аргументами NumToReserve. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает Children.Reserve(NumToReserve)
```

<a id="sym-1569845"></a>

## TPanelChildren::IsValidIndex

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 598 · function

```
bool TPanelChildren::IsValidIndex(int32 Index) const
```

Возвращает результат Children.IsValidIndex с аргументами  Index . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает Children.IsValidIndex( Index )
```

<a id="sym-1569846"></a>

## TPanelChildren::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 603 · function

```
const SlotType & TPanelChildren::operator [](int32 Index) const
```

Границы Ctags · строки 603–606

```
605 Возвращает *Children[Index]
```

<a id="sym-1569847"></a>

## TPanelChildren::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 607 · function

```
SlotType & TPanelChildren::operator [](int32 Index)
```

Границы Ctags · строки 607–610

```
609 Возвращает *Children[Index]
```

<a id="sym-1569848"></a>

## TPanelChildren::Sort

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 613 · function

```
void TPanelChildren::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 613–629

```
615 Если (Children.Num() > 0)
617   Вызывает Children.Sort([&Predicate](const TUniquePtr<SlotType>& One, const TUniquePtr<SlotType>& Two) { return Predicate(*One, *Two); })
622   Если (bSupportSlotWithSlateAttribute)
624     Вызывает Children[0]->RequestSortAttribute()
627   Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569849"></a>

## TPanelChildren::Sort::__anon38c0c7c30102

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 618 · function

```
TPanelChildren::Sort::__anon38c0c7c30102(const TUniquePtr<SlotType>& One, const TUniquePtr<SlotType>& Two)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [&Predicate]
619 Возвращает Predicate(*One, *Two)
```

<a id="sym-1569850"></a>

## TPanelChildren::StableSort

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 632 · function

```
void TPanelChildren::StableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 632–648

```
634 Если (Children.Num() > 0)
636   Вызывает Children.StableSort([&Predicate](const TUniquePtr<SlotType>& One, const TUniquePtr<SlotType>& Two) { return Predicate(*One, *Two); })
641   Если (bSupportSlotWithSlateAttribute)
643     Вызывает Children[0]->RequestSortAttribute()
646   Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569851"></a>

## TPanelChildren::StableSort::__anon38c0c7c30202

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 637 · function

```
TPanelChildren::StableSort::__anon38c0c7c30202(const TUniquePtr<SlotType>& One, const TUniquePtr<SlotType>& Two)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [&Predicate]
638 Возвращает Predicate(*One, *Two)
```

<a id="sym-1569852"></a>

## TPanelChildren::Swap

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 650 · function

```
void TPanelChildren::Swap(int32 IndexA,int32 IndexB)
```

AST · строки 650–661

```
652 Вызывает Children.Swap(IndexA, IndexB)
654 Если (bSupportSlotWithSlateAttribute)
656   Вызывает check(Children.Num() > 0)
657   Вызывает Children[0]->RequestSortAttribute()
660 Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569853"></a>

## TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 668 · function

```
TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(TUniquePtr<SlotType> InSlot,TPanelChildren<SlotType> & InChildren,int32 InIndex)
```

AST · строки 668–673

```
669 Инициализирует — : SlotType::FSlotArguments(MoveTemp(InSlot)) , Children(InChildren) , Index(InIndex)
672 Пустое тело функции.
```

<a id="sym-1569854"></a>

## TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 674 · function

```
TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(TUniquePtr<SlotType> InSlot,TPanelChildren<SlotType> & InChildren,int32 InIndex,TFunction<void (const SlotType *,int32)> OnAdded)
```

AST · строки 674–680

```
675 Инициализирует — : SlotType::FSlotArguments(MoveTemp(InSlot)) , Children(InChildren) , Index(InIndex) , Added(OnAdded)
679 Пустое тело функции.
```

<a id="sym-1569855"></a>

## TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 682 · prototype

```
TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(const FScopedWidgetSlotArguments &)
```

Явное объявление · строки 682–682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569856"></a>

## TPanelChildren::FScopedWidgetSlotArguments::operator =

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 683 · prototype

```
FScopedWidgetSlotArguments & TPanelChildren::FScopedWidgetSlotArguments::operator =(const FScopedWidgetSlotArguments &)
```

Явное объявление · строки 683–683

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1569857"></a>

## TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 684 · prototype

```
TPanelChildren::FScopedWidgetSlotArguments::FScopedWidgetSlotArguments(FScopedWidgetSlotArguments &&)
```

Явное объявление · строки 684–684

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569858"></a>

## TPanelChildren::FScopedWidgetSlotArguments::operator =

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 685 · prototype

```
FScopedWidgetSlotArguments & TPanelChildren::FScopedWidgetSlotArguments::operator =(FScopedWidgetSlotArguments &&)
```

Явное объявление · строки 685–685

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1569859"></a>

## TPanelChildren::FScopedWidgetSlotArguments::~FScopedWidgetSlotArguments

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 687 · function

```
TPanelChildren::FScopedWidgetSlotArguments::~FScopedWidgetSlotArguments()
```

AST · строки 687–704

```
689 Если (const SlotType* SlotPtr = this->GetSlot())
691   Если (Index == INDEX_NONE)
693     Записывает в Index значение Children.AddSlot(MoveTemp(*this))
695   Иначе
697     Вызывает Children.InsertSlot(MoveTemp(*this), Index)
699   Если (Added)
701     Вызывает Added(SlotPtr, Index)
```

<a id="sym-1569860"></a>

## TPanelChildrenConstIterator::TPanelChildrenConstIterator

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 718 · function

```
TPanelChildrenConstIterator::TPanelChildrenConstIterator(const TPanelChildren<SlotType> & InContainer,EFlowDirection InLayoutFlow)
```

AST · строки 718–723

```
719 Инициализирует — : Container(InContainer) , LayoutFlow(InLayoutFlow)
722 Вызывает Reset()
```

<a id="sym-1569861"></a>

## TPanelChildrenConstIterator::TPanelChildrenConstIterator

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 725 · function

```
TPanelChildrenConstIterator::TPanelChildrenConstIterator(const TPanelChildren<SlotType> & InContainer,EOrientation InOrientation,EFlowDirection InLayoutFlow)
```

AST · строки 725–730

```
726 Инициализирует — : Container(InContainer) , LayoutFlow(InOrientation == Orient_Vertical ? EFlowDirection::LeftToRight : InLayoutFlow)
729 Вызывает Reset()
```

<a id="sym-1569862"></a>

## TPanelChildrenConstIterator::operator ++

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 733 · function

```
TPanelChildrenConstIterator<SlotType> & TPanelChildrenConstIterator::operator ++()
```

Границы Ctags · строки 733–747

```
735 Выбор ветви — switch (LayoutFlow)
737   Ветка default
738   Ветка EFlowDirection::LeftToRight
739     Операция — ++Index
740     Выходит из ближайшего цикла или switch — break;
741   Ветка EFlowDirection::RightToLeft
742     Операция — --Index
743     Выходит из ближайшего цикла или switch — break;
746 Возвращает *this
```

<a id="sym-1569863"></a>

## TPanelChildrenConstIterator::operator --

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 750 · function

```
TPanelChildrenConstIterator<SlotType> & TPanelChildrenConstIterator::operator --()
```

Границы Ctags · строки 750–764

```
752 Выбор ветви — switch (LayoutFlow)
754   Ветка default
755   Ветка EFlowDirection::LeftToRight
756     Операция — --Index
757     Выходит из ближайшего цикла или switch — break;
758   Ветка EFlowDirection::RightToLeft
759     Операция — ++Index
760     Выходит из ближайшего цикла или switch — break;
763 Возвращает *this
```

<a id="sym-1569864"></a>

## TPanelChildrenConstIterator::operator *

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 766 · function

```
const SlotType & TPanelChildrenConstIterator::operator *() const
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 766–769

```
768 Возвращает Container[Index]
```

<a id="sym-1569865"></a>

## TPanelChildrenConstIterator::operator ->

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 771 · function

```
const SlotType * TPanelChildrenConstIterator::operator ->() const
```

AST · строки 771–774

```
773 Возвращает &Container[Index]
```

<a id="sym-1569866"></a>

## TPanelChildrenConstIterator::operator bool

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 777 · function

```
TPanelChildrenConstIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 777–780

```
779 Возвращает Container.IsValidIndex(Index)
```

<a id="sym-1569867"></a>

## TPanelChildrenConstIterator::GetIndex

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 783 · function

```
int32 TPanelChildrenConstIterator::GetIndex() const
```

AST · строки 783–786

```
785 Возвращает Index
```

<a id="sym-1569868"></a>

## TPanelChildrenConstIterator::Reset

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 789 · function

```
void TPanelChildrenConstIterator::Reset()
```

AST · строки 789–801

```
791 Выбор ветви — switch (LayoutFlow)
793   Ветка default
794   Ветка EFlowDirection::LeftToRight
795     Записывает в Index значение 0
796     Выходит из ближайшего цикла или switch — break;
797   Ветка EFlowDirection::RightToLeft
798     Записывает в Index значение Container.Num() - 1
799     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1569869"></a>

## TPanelChildrenConstIterator::SetToEnd

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 804 · function

```
void TPanelChildrenConstIterator::SetToEnd()
```

AST · строки 804–816

```
806 Выбор ветви — switch (LayoutFlow)
808   Ветка default
809   Ветка EFlowDirection::LeftToRight
810     Записывает в Index значение Container.Num() - 1
811     Выходит из ближайшего цикла или switch — break;
812   Ветка EFlowDirection::RightToLeft
813     Записывает в Index значение 0
814     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1569870"></a>

## TSlotlessChildren::NumSlot

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 842 · function

```
int32 TSlotlessChildren::NumSlot() const
```

AST · строки 842–845

```
844 Возвращает 0
```

<a id="sym-1569871"></a>

## TSlotlessChildren::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 847 · function

```
const FSlotBase & TSlotlessChildren::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 847–853

```
850 Объявляет — static FSlotBase NullSlot;
851 Вызывает check(false)
852 Возвращает NullSlot
```

<a id="sym-1569872"></a>

## TSlotlessChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 855 · function

```
FWidgetRef TSlotlessChildren::GetChildRefAt(int32 ChildIndex)
```

AST · строки 855–858

```
857 Возвращает FWidgetRef(ReferenceConstruct, Children[ChildIndex].Get())
```

<a id="sym-1569873"></a>

## TSlotlessChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 860 · function

```
FConstWidgetRef TSlotlessChildren::GetChildRefAt(int32 ChildIndex) const
```

AST · строки 860–863

```
862 Возвращает FConstWidgetRef(ReferenceConstruct, Children[ChildIndex].Get())
```

<a id="sym-1569874"></a>

## TSlotlessChildren::TSlotlessChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 866 · function

```
TSlotlessChildren::TSlotlessChildren(SWidget * InOwner,bool InbChangesInvalidatePrepass=true)
```

AST · строки 866–870

```
867 Инициализирует — : FChildren(InOwner) , bChangesInvalidatePrepass(InbChangesInvalidatePrepass)
869 Пустое тело функции.
```

<a id="sym-1569875"></a>

## TSlotlessChildren::TSlotlessChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 872 · function

```
TSlotlessChildren::TSlotlessChildren(SWidget * InOwner)
```

AST · строки 872–876

```
873 Инициализирует — : FChildren(InOwner) , bChangesInvalidatePrepass(false)
875 Пустое тело функции.
```

<a id="sym-1569876"></a>

## TSlotlessChildren::TSlotlessChildren

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 878 · prototype

```
TSlotlessChildren::TSlotlessChildren(std::nullptr_t,bool InbChangesInvalidatePrepass=true)
```

Явное объявление · строки 878–878

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569877"></a>

## TSlotlessChildren::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 880 · function

```
int32 TSlotlessChildren::Num() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает Children.Num()
```

<a id="sym-1569878"></a>

## TSlotlessChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 885 · function

```
TSharedRef<SWidget> TSlotlessChildren::GetChildAt(int32 Index)
```

Возвращает результат индексирования Children значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 885–888

```
887 Возвращает Children[Index]
```

<a id="sym-1569879"></a>

## TSlotlessChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 890 · function

```
TSharedRef<const SWidget> TSlotlessChildren::GetChildAt(int32 Index) const
```

Возвращает результат индексирования Children значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 890–893

```
892 Возвращает Children[Index]
```

<a id="sym-1569880"></a>

## TSlotlessChildren::Add

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 895 · function

```
int32 TSlotlessChildren::Add(const TSharedRef<ChildType> & Child)
```

AST · строки 895–916

```
897 Если (bManagedByWidget)
899   Если (bChangesInvalidatePrepass)
901     Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
905 Объявляет — int32 Index = Children.Add(Child);
907 Если (bManagedByWidget)
909   Если (Child != SNullWidget::NullWidget)
911     Вызывает Child->AssignParentWidget(GetOwner().AsShared())
915 Возвращает Index
```

<a id="sym-1569881"></a>

## TSlotlessChildren::Reset

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 918 · function

```
void TSlotlessChildren::Reset(int32 NewSize=0)
```

AST · строки 918–943

```
920 Если (bManagedByWidget)
922   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
924     Объявляет — TSharedRef<SWidget> Child = GetChildAt(ChildIndex);
925     Если (Child != SNullWidget::NullWidget)
927       Вызывает Child->ConditionallyDetatchParentWidget(&GetOwner())
935 Объявляет — TArray<TSharedRef<ChildType>> ChildrenCopy = MoveTemp(Children);
938 Вызывает Children.Reset()
941 Вызывает ChildrenCopy.Reset(NewSize)
942 Записывает в Children значение MoveTemp(ChildrenCopy)
```

<a id="sym-1569882"></a>

## TSlotlessChildren::Empty

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 945 · function

```
void TSlotlessChildren::Empty(int32 Slack=0)
```

AST · строки 945–970

```
947 Если (bManagedByWidget)
949   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
951     Объявляет — TSharedRef<SWidget> Child = GetChildAt(ChildIndex);
952     Если (Child != SNullWidget::NullWidget)
954       Вызывает Child->ConditionallyDetatchParentWidget(&GetOwner())
962 Объявляет — TArray<TSharedRef<ChildType>> ChildrenCopy = MoveTemp(Children);
965 Вызывает Children.Empty()
968 Вызывает ChildrenCopy.Empty(Slack)
969 Записывает в Children значение MoveTemp(ChildrenCopy)
```

<a id="sym-1569883"></a>

## TSlotlessChildren::Insert

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 972 · function

```
void TSlotlessChildren::Insert(const TSharedRef<ChildType> & Child,int32 Index)
```

AST · строки 972–991

```
974 Если (bManagedByWidget)
976   Если (bChangesInvalidatePrepass)
978     Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
982 Вызывает Children.Insert(Child, Index)
984 Если (bManagedByWidget)
986   Если (Child != SNullWidget::NullWidget)
988     Вызывает Child->AssignParentWidget(GetOwner().AsShared())
```

<a id="sym-1569884"></a>

## TSlotlessChildren::Remove

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 993 · function

```
int32 TSlotlessChildren::Remove(const TSharedRef<ChildType> & Child)
```

AST · строки 993–1004

```
995 Если (bManagedByWidget)
997   Если (Child != SNullWidget::NullWidget)
999     Вызывает Child->ConditionallyDetatchParentWidget(&GetOwner())
1003 Возвращает Children.Remove( Child )
```

<a id="sym-1569885"></a>

## TSlotlessChildren::RemoveAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1006 · function

```
void TSlotlessChildren::RemoveAt(int32 Index)
```

AST · строки 1006–1019

```
1008 Если (bManagedByWidget)
1010   Объявляет — TSharedRef<SWidget> Child = GetChildAt(Index);
1011   Если (Child != SNullWidget::NullWidget)
1013     Вызывает Child->ConditionallyDetatchParentWidget(&GetOwner())
1018 Вызывает Children.RemoveAt( Index )
```

<a id="sym-1569886"></a>

## TSlotlessChildren::Find

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1021 · function

```
int32 TSlotlessChildren::Find(const TSharedRef<ChildType> & Item) const
```

Возвращает результат Children.Find с аргументами  Item . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает Children.Find( Item )
```

<a id="sym-1569887"></a>

## TSlotlessChildren::AsArrayCopy

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1026 · function

```
TArray<TSharedRef<ChildType>> TSlotlessChildren::AsArrayCopy() const
```

AST · строки 1026–1029

```
1028 Возвращает TArray<TSharedRef<ChildType>>(Children)
```

<a id="sym-1569888"></a>

## TSlotlessChildren::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1031 · function

```
const TSharedRef<ChildType> & TSlotlessChildren::operator [](int32 Index) const
```

Возвращает результат индексирования Children значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 1031–1031

```
1031 Возвращает Children[Index]
```

<a id="sym-1569889"></a>

## TSlotlessChildren::operator []

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1032 · function

```
TSharedRef<ChildType> & TSlotlessChildren::operator [](int32 Index)
```

Возвращает результат индексирования Children значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 1032–1032

```
1032 Возвращает Children[Index]
```

<a id="sym-1569890"></a>

## TSlotlessChildren::Sort

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1035 · function

```
void TSlotlessChildren::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 1035–1045

```
1037 Вызывает Children.Sort( Predicate )
1038 Если (bManagedByWidget)
1040   Если (bChangesInvalidatePrepass)
1042     Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569891"></a>

## TSlotlessChildren::Swap

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1047 · function

```
void TSlotlessChildren::Swap(int32 IndexA,int32 IndexB)
```

AST · строки 1047–1057

```
1049 Вызывает Children.Swap(IndexA, IndexB)
1050 Если (bManagedByWidget)
1052   Если (bChangesInvalidatePrepass)
1054     Вызывает GetOwner().Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1569892"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1072 · function

```
TOneDynamicChildBase::TOneDynamicChildBase(SWidget * InOwner,TPanelChildren<SlotType> * InAllChildren,const Attr * InWidgetIndex)
```

AST · строки 1072–1079

```
1073 Инициализирует — : FChildren(InOwner) , AllChildren(InAllChildren) , WidgetIndex(InWidgetIndex)
1077 Вызывает check(InAllChildren)
1078 Вызывает check(WidgetIndex)
```

<a id="sym-1569893"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1081 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(SWidget * InOwner,TPanelChildren<SlotType> * InAllChildren,std::nullptr_t)
```

Явное объявление · строки 1081–1081

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569894"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1082 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(SWidget * InOwner,std::nullptr_t,const Attr * InWidgetIndex)
```

Явное объявление · строки 1082–1082

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569895"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1083 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(SWidget * InOwner,std::nullptr_t,std::nullptr_t)
```

Явное объявление · строки 1083–1083

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569896"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1084 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(std::nullptr_t,TPanelChildren<SlotType> * InAllChildren,std::nullptr_t)
```

Явное объявление · строки 1084–1084

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569897"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1085 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(std::nullptr_t,std::nullptr_t,const Attr * InWidgetIndex)
```

Явное объявление · строки 1085–1085

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569898"></a>

## TOneDynamicChildBase::TOneDynamicChildBase

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1086 · prototype

```
TOneDynamicChildBase::TOneDynamicChildBase(std::nullptr_t,std::nullptr_t,std::nullptr_t)
```

Явное объявление · строки 1086–1086

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569899"></a>

## TOneDynamicChildBase::Num

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1088 · function

```
int32 TOneDynamicChildBase::Num() const
```

AST · строки 1088–1088

```
1088 Возвращает AllChildren->Num() > 0 ? 1 : 0
```

<a id="sym-1569900"></a>

## TOneDynamicChildBase::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1090 · function

```
TSharedRef<SWidget> TOneDynamicChildBase::GetChildAt(int32 Index)
```

AST · строки 1090–1094

```
1092 Вызывает check(Index == 0)
1093 Возвращает AllChildren->GetChildAt(WidgetIndex->Get())
```

<a id="sym-1569901"></a>

## TOneDynamicChildBase::GetChildAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1096 · function

```
TSharedRef<const SWidget> TOneDynamicChildBase::GetChildAt(int32 Index) const
```

AST · строки 1096–1100

```
1098 Вызывает check(Index == 0)
1099 Возвращает AllChildren->GetChildAt(WidgetIndex->Get())
```

<a id="sym-1569902"></a>

## TOneDynamicChildBase::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1103 · function

```
const FSlotBase & TOneDynamicChildBase::GetSlotAt(int32 ChildIndex) const
```

Границы Ctags · строки 1103–1106

```
1105 Возвращает (*AllChildren)[ChildIndex]
```

<a id="sym-1569903"></a>

## TOneDynamicChildBase::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1108 · function

```
FWidgetRef TOneDynamicChildBase::GetChildRefAt(int32 ChildIndex)
```

AST · строки 1108–1112

```
1110 Вызывает check(ChildIndex == 0)
1111 Возвращает static_cast<FChildren*>(AllChildren)->GetChildRefAt(WidgetIndex->Get())
```

<a id="sym-1569904"></a>

## TOneDynamicChildBase::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/Children.h, строка 1114 · function

```
FConstWidgetRef TOneDynamicChildBase::GetChildRefAt(int32 ChildIndex) const
```

AST · строки 1114–1118

```
1116 Вызывает check(ChildIndex == 0)
1117 Возвращает static_cast<const FChildren*>(AllChildren)->GetChildRefAt(WidgetIndex->Get())
```

<a id="sym-1569905"></a>

## FChildren::FChildren

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 29 · function

```
FChildren::FChildren(SWidget * InOwner)
```

AST · строки 29–34

```
30 Инициализирует — : Owner(InOwner) , Name("Children")
33 Вызывает check(InOwner)
```

<a id="sym-1569906"></a>

## FChildren::FChildren

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 35 · function

```
FChildren::FChildren(SWidget * InOwner,FName InName)
```

AST · строки 35–41

```
36 Инициализирует — : Owner(InOwner) , Name(InName)
39 Вызывает check(InOwner)
40 Вызывает check(!Name.IsNone())
```

<a id="sym-1569907"></a>

## FChildren::FChildren

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 43 · prototype

```
FChildren::FChildren(std::nullptr_t)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569908"></a>

## FChildren::operator new

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 46 · prototype

```
void * FChildren::operator new(size_t)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569909"></a>

## FChildren::operator new[]

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 47 · prototype

```
void * FChildren::operator new[](size_t)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1569910"></a>

## FChildren::Num

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 50 · prototype

```
int32 FChildren::Num() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569911"></a>

## FChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 52 · prototype

```
TSharedRef<SWidget> FChildren::GetChildAt(int32 Index)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569912"></a>

## FChildren::GetChildAt

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 54 · prototype

```
TSharedRef<const SWidget> FChildren::GetChildAt(int32 Index) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569913"></a>

## FChildren::GetOwner

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 57 · function

```
SWidget & FChildren::GetOwner() const
```

Границы Ctags · строки 57–61

```
59 Вызывает Debug_TestDestroyTag()
60 Возвращает *Owner
```

<a id="sym-1569914"></a>

## FChildren::ForEachWidget

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 65 · function

```
void FChildren::ForEachWidget(Predicate && Pred)
```

AST · строки 65–78

```
67 Ветка препроцессора — #if UE_WITH_SLATE_CHILDREN_DEBUGGING
68   Вызывает Debug_TestDestroyTag()
69   Объявляет — TGuardValue<bool> IteratingGuard(Debug_bIsIteratingChildren, true);
72 Объявляет — int32 WidgetCount = Num();
73 Цикл — for (int32 Index = 0; Index < WidgetCount; ++Index)
75   Объявляет — FWidgetRef WidgetRef = GetChildRefAt(Index);
76   Вызывает Pred(WidgetRef.GetWidget())
```

<a id="sym-1569915"></a>

## FChildren::ForEachWidget

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 82 · function

```
void FChildren::ForEachWidget(Predicate && Pred) const
```

AST · строки 82–95

```
84 Ветка препроцессора — #if UE_WITH_SLATE_CHILDREN_DEBUGGING
85   Вызывает Debug_TestDestroyTag()
86   Объявляет — TGuardValue<bool> IteratingGuard(Debug_bIsIteratingChildren, true);
89 Объявляет — int32 WidgetCount = Num();
90 Цикл — for (int32 Index = 0; Index < WidgetCount; ++Index)
92   Объявляет — FConstWidgetRef WidgetRef = GetChildRefAt(Index);
93   Вызывает Pred(WidgetRef.GetWidget())
```

<a id="sym-1569916"></a>

## FChildren::NumSlot

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 98 · function

```
int32 FChildren::NumSlot() const
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Num()
```

<a id="sym-1569917"></a>

## FChildren::GetSlotAt

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 104 · prototype

```
const FSlotBase & FChildren::GetSlotAt(int32 ChildIndex) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569918"></a>

## FChildren::SupportSlotWithSlateAttribute

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 107 · function

```
bool FChildren::SupportSlotWithSlateAttribute() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-1569919"></a>

## FChildren::GetName

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 113 · function

```
FName FChildren::GetName() const
```

AST · строки 113–117

```
115 Вызывает Debug_TestDestroyTag()
116 Возвращает Name
```

<a id="sym-1569920"></a>

## FChildren::FWidgetRef::FWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 134 · function

```
FChildren::FWidgetRef::FWidgetRef(ECopyConstruct,TSharedRef<SWidget> InWidgetCopy)
```

AST · строки 134–137

```
135 Инициализирует — : WidgetCopy(MoveTemp(InWidgetCopy)) , WidgetReference(WidgetCopy.GetValue().Get())
137 Пустое тело функции.
```

<a id="sym-1569921"></a>

## FChildren::FWidgetRef::FWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 138 · function

```
FChildren::FWidgetRef::FWidgetRef(ERefConstruct,SWidget & InWidgetRef)
```

AST · строки 138–141

```
139 Инициализирует — : WidgetCopy() , WidgetReference(InWidgetRef)
141 Пустое тело функции.
```

<a id="sym-1569922"></a>

## FChildren::FWidgetRef::FWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 142 · function

```
FChildren::FWidgetRef::FWidgetRef(const FWidgetRef & Other)
```

AST · строки 142–145

```
143 Инициализирует — : WidgetCopy(Other.WidgetCopy) , WidgetReference(WidgetCopy.IsSet() ? WidgetCopy.GetValue().Get() : Other.WidgetReference)
145 Пустое тело функции.
```

<a id="sym-1569923"></a>

## FChildren::FWidgetRef::FWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 146 · function

```
FChildren::FWidgetRef::FWidgetRef(FWidgetRef && Other)
```

AST · строки 146–149

```
147 Инициализирует — : WidgetCopy(MoveTemp(Other.WidgetCopy)) , WidgetReference(WidgetCopy.IsSet() ? WidgetCopy.GetValue().Get() : Other.WidgetReference)
149 Пустое тело функции.
```

<a id="sym-1569924"></a>

## FChildren::FWidgetRef::operator =

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 150 · prototype

```
FWidgetRef & FChildren::FWidgetRef::operator =(const FWidgetRef &)
```

Явное объявление · строки 150–150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1569925"></a>

## FChildren::FWidgetRef::operator =

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 151 · prototype

```
FWidgetRef & FChildren::FWidgetRef::operator =(FWidgetRef &&)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1569926"></a>

## FChildren::FWidgetRef::GetWidget

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 152 · function

```
SWidget & FChildren::FWidgetRef::GetWidget() const
```

Границы Ctags · строки 152–155

```
154 Возвращает WidgetReference
```

<a id="sym-1569927"></a>

## FChildren::FConstWidgetRef::FConstWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 165 · function

```
FChildren::FConstWidgetRef::FConstWidgetRef(ECopyConstruct,TSharedRef<const SWidget> InWidgetCopy)
```

AST · строки 165–168

```
166 Инициализирует — : WidgetCopy(MoveTemp(InWidgetCopy)) , WidgetReference(WidgetCopy.GetValue().Get())
168 Пустое тело функции.
```

<a id="sym-1569928"></a>

## FChildren::FConstWidgetRef::FConstWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 169 · function

```
FChildren::FConstWidgetRef::FConstWidgetRef(ERefConstruct,const SWidget & InWidgetRef)
```

AST · строки 169–172

```
170 Инициализирует — : WidgetCopy() , WidgetReference(InWidgetRef)
172 Пустое тело функции.
```

<a id="sym-1569929"></a>

## FChildren::FConstWidgetRef::FConstWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 173 · function

```
FChildren::FConstWidgetRef::FConstWidgetRef(const FConstWidgetRef & Other)
```

AST · строки 173–176

```
174 Инициализирует — : WidgetCopy(Other.WidgetCopy) , WidgetReference(WidgetCopy.IsSet() ? WidgetCopy.GetValue().Get() : Other.WidgetReference)
176 Пустое тело функции.
```

<a id="sym-1569930"></a>

## FChildren::FConstWidgetRef::FConstWidgetRef

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 177 · function

```
FChildren::FConstWidgetRef::FConstWidgetRef(FConstWidgetRef && Other)
```

AST · строки 177–180

```
178 Инициализирует — : WidgetCopy(MoveTemp(Other.WidgetCopy)) , WidgetReference(WidgetCopy.IsSet() ? WidgetCopy.GetValue().Get() : Other.WidgetReference)
180 Пустое тело функции.
```

<a id="sym-1569931"></a>

## FChildren::FConstWidgetRef::operator =

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 181 · prototype

```
FConstWidgetRef & FChildren::FConstWidgetRef::operator =(const FConstWidgetRef &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1569932"></a>

## FChildren::FConstWidgetRef::operator =

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 182 · prototype

```
FConstWidgetRef & FChildren::FConstWidgetRef::operator =(FConstWidgetRef &&)
```

Явное объявление · строки 182–182

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1569933"></a>

## FChildren::FConstWidgetRef::GetWidget

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 183 · function

```
const SWidget & FChildren::FConstWidgetRef::GetWidget() const
```

Границы Ctags · строки 183–186

```
185 Возвращает WidgetReference
```

<a id="sym-1569934"></a>

## FChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 190 · prototype

```
FWidgetRef FChildren::GetChildRefAt(int32 Index)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569935"></a>

## FChildren::GetChildRefAt

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 192 · prototype

```
FConstWidgetRef FChildren::GetChildRefAt(int32 Index) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1569936"></a>

## FChildren::~FChildren

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 196 · function

```
FChildren::~FChildren()
```

AST · строки 196–204

```
198 Вызывает Debug_TestDestroyTag()
199 Записывает в Debug_DestroyedTag значение 0xA3
200 Вызывает UE_CLOGF(Debug_bIsIteratingChildren, LogSlate, Fatal, "Destroying widget while iterating children! Owner: %ls [%ls]", *FReflectionMetaData::GetWidgetDebugInfo(Owner), *Name.ToString())
```

<a id="sym-1569937"></a>

## FChildren::Debug_TestDestroyTag

Source/Runtime/SlateCore/Public/Layout/ChildrenBase.h, строка 206 · function

```
void FChildren::Debug_TestDestroyTag() const
```

Передаёт управление UE_CLOGF с аргументами Debug_DestroyedTag != 0xDC, LogSlate, Fatal, "The FChildren is destroyed. You probably have 1 widget owned by 2 different FChildren.". Сам вызов записан как отдельная инструкция.

AST · строки 206–210

```
209 Вызывает UE_CLOGF(Debug_DestroyedTag != 0xDC, LogSlate, Fatal, "The FChildren is destroyed. You probably have 1 widget owned by 2 different FChildren.")
```

<a id="sym-1569938"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 69 · prototype

```
FSlateClippingZone::FSlateClippingZone(const FShortRect & AxisAlignedRect)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567047)

<a id="sym-1569939"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 70 · prototype

```
FSlateClippingZone::FSlateClippingZone(const FSlateRect & AxisAlignedRect)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567048)

<a id="sym-1569940"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 71 · prototype

```
FSlateClippingZone::FSlateClippingZone(const FGeometry & BoundingGeometry)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567049)

<a id="sym-1569941"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 72 · prototype

```
FSlateClippingZone::FSlateClippingZone(const FPaintGeometry & PaintingGeometry)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567050)

<a id="sym-1569942"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 73 · prototype

```
FSlateClippingZone::FSlateClippingZone(const UE::Slate::FDeprecateVector2DParameter & InTopLeft,const UE::Slate::FDeprecateVector2DParameter & InTopRight,const UE::Slate::FDeprecateVector2DParameter & InBottomLeft,const UE::Slate::FDeprecateVector2DParameter & InBottomRight)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567051)

<a id="sym-1569943"></a>

## FSlateClippingZone::FSlateClippingZone

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 74 · function

```
FSlateClippingZone::FSlateClippingZone()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1569944"></a>

## FSlateClippingZone::GetShouldIntersectParent

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 77 · function

```
bool FSlateClippingZone::GetShouldIntersectParent() const
```

AST · строки 77–80

```
79 Возвращает bIntersect
```

<a id="sym-1569945"></a>

## FSlateClippingZone::SetShouldIntersectParent

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 83 · function

```
void FSlateClippingZone::SetShouldIntersectParent(bool bValue)
```

Выполняет присваивание bIntersect из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в bIntersect значение bValue
```

<a id="sym-1569946"></a>

## FSlateClippingZone::GetAlwaysClip

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 89 · function

```
bool FSlateClippingZone::GetAlwaysClip() const
```

AST · строки 89–92

```
91 Возвращает bAlwaysClip
```

<a id="sym-1569947"></a>

## FSlateClippingZone::SetAlwaysClip

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 95 · function

```
void FSlateClippingZone::SetAlwaysClip(bool bValue)
```

Выполняет присваивание bAlwaysClip из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bAlwaysClip значение bValue
```

<a id="sym-1569948"></a>

## FSlateClippingZone::IsAxisAligned

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 101 · function

```
bool FSlateClippingZone::IsAxisAligned() const
```

AST · строки 101–104

```
103 Возвращает bIsAxisAligned
```

<a id="sym-1569949"></a>

## FSlateClippingZone::HasZeroArea

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 110 · function

```
bool FSlateClippingZone::HasZeroArea() const
```

AST · строки 110–119

```
112 Если (bIsAxisAligned)
114   Объявляет — FVector2f Difference = TopLeft - BottomRight;
115   Возвращает FMath::IsNearlyZero(Difference.X) || FMath::IsNearlyZero(Difference.Y)
118 Возвращает false
```

<a id="sym-1569950"></a>

## FSlateClippingZone::IsPointInside

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 122 · prototype

```
bool FSlateClippingZone::IsPointInside(const UE::Slate::FDeprecateVector2DParameter & Point) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567057)

Комментарий исходника

```
Is a point inside the clipping zone?
```

<a id="sym-1569951"></a>

## FSlateClippingZone::Intersect

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 128 · prototype

```
FSlateClippingZone FSlateClippingZone::Intersect(const FSlateClippingZone & Other) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567053)

Комментарий исходника

```
Intersects two clipping zones and returns the new clipping zone that would need to be used.
This can only be called between two axis aligned clipping zones.
```

<a id="sym-1569952"></a>

## FSlateClippingZone::GetBoundingBox

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 133 · prototype

```
FSlateRect FSlateClippingZone::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567054)

Комментарий исходника

```
Gets the bounding box of the points making up this clipping zone.
```

<a id="sym-1569953"></a>

## FSlateClippingZone::operator ==

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 135 · function

```
bool FSlateClippingZone::operator ==(const FSlateClippingZone & Other) const
```

AST · строки 135–144

```
137 Возвращает bIsAxisAligned == Other.bIsAxisAligned && bIntersect == Other.bIntersect && bAlwaysClip == Other.bAlwaysClip && TopLeft == Other.TopLeft && TopRight == Other.TopRight && BottomLeft == Other.BottomLeft && BottomRight == Other.BottomRight
```

<a id="sym-1569954"></a>

## FSlateClippingZone::ComputeHash

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 146 · function

```
uint32 FSlateClippingZone::ComputeHash() const
```

AST · строки 146–152

```
148 Возвращает HashCombine( HashCombine(GetTypeHash(TopLeft), GetTypeHash(TopRight)), HashCombine(GetTypeHash(BottomLeft), GetTypeHash(BottomRight)) )
```

<a id="sym-1569955"></a>

## FSlateClippingZone::ConvertRelativeToAbsolute

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 154 · function

```
FSlateClippingZone FSlateClippingZone::ConvertRelativeToAbsolute(const UE::Slate::FDeprecateVector2DParameter & WindowOffset) const
```

AST · строки 154–162

```
156 Объявляет — FSlateClippingZone Absolute(TopLeft + WindowOffset, TopRight + WindowOffset, BottomLeft + WindowOffset, BottomRight + WindowOffset);
157 Записывает в Absolute.bIsAxisAligned значение bIsAxisAligned
158 Записывает в Absolute.bIntersect значение bIntersect
159 Записывает в Absolute.bAlwaysClip значение bAlwaysClip
161 Возвращает Absolute
```

<a id="sym-1569956"></a>

## FSlateClippingZone::InitializeFromArbitraryPoints

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 164 · prototype

```
void FSlateClippingZone::InitializeFromArbitraryPoints(const UE::Slate::FDeprecateVector2DParameter & InTopLeft,const UE::Slate::FDeprecateVector2DParameter & InTopRight,const UE::Slate::FDeprecateVector2DParameter & InBottomLeft,const UE::Slate::FDeprecateVector2DParameter & InBottomRight)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567052)

<a id="sym-1569957"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 174 · function

```
uint32 GetTypeHash(const FSlateClippingZone & Zone)
```

Возвращает результат Zone.ComputeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Zone.ComputeHash()
```

<a id="sym-1569958"></a>

## FSlateClippingState::FSlateClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 209 · prototype

```
FSlateClippingState::FSlateClippingState(EClippingFlags InFlags=EClippingFlags::None)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567058)

<a id="sym-1569959"></a>

## FSlateClippingState::IsPointInside

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 212 · prototype

```
bool FSlateClippingState::IsPointInside(const UE::Slate::FDeprecateVector2DParameter & Point) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567059)

Комментарий исходника

```
Is a point inside the clipping state?
```

<a id="sym-1569960"></a>

## FSlateClippingState::SetDebuggingStateIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 216 · function

```
void FSlateClippingState::SetDebuggingStateIndex(int32 InStateIndex) const
```

AST · строки 216–220

```
218 Записывает в Debugging_StateIndex значение InStateIndex
219 Записывает в Debugging_StateIndexFromFrame значение GFrameNumber
```

<a id="sym-1569961"></a>

## FSlateClippingState::GetAlwaysClip

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 223 · function

```
bool FSlateClippingState::GetAlwaysClip() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EClippingFlags::AlwaysClip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает EnumHasAllFlags(Flags, EClippingFlags::AlwaysClip)
```

<a id="sym-1569962"></a>

## FSlateClippingState::GetShouldIntersectParent

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 225 · function

```
bool FSlateClippingState::GetShouldIntersectParent() const
```

AST · строки 225–243

```
227 Если (GetClippingMethod() == EClippingMethod::Scissor)
229   Возвращает ScissorRect->GetShouldIntersectParent()
231 Иначе
233   Перебор — for (const FSlateClippingZone& Stencil : StencilQuads)
235     Если (!Stencil.GetShouldIntersectParent())
237       Возвращает false
242 Возвращает true
```

<a id="sym-1569963"></a>

## FSlateClippingState::GetClippingMethod

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 249 · function

```
EClippingMethod FSlateClippingState::GetClippingMethod() const
```

AST · строки 249–252

```
251 Возвращает ScissorRect.IsSet() ? EClippingMethod::Scissor : EClippingMethod::Stencil
```

<a id="sym-1569964"></a>

## FSlateClippingState::HasZeroArea

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 258 · function

```
bool FSlateClippingState::HasZeroArea() const
```

AST · строки 258–267

```
260 Если (ScissorRect.IsSet())
262   Возвращает ScissorRect->HasZeroArea()
266 Возвращает false
```

<a id="sym-1569965"></a>

## FSlateClippingState::operator ==

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 269 · function

```
bool FSlateClippingState::operator ==(const FSlateClippingState & Other) const
```

AST · строки 269–274

```
271 Возвращает Flags == Other.Flags && ScissorRect == Other.ScissorRect && StencilQuads == Other.StencilQuads
```

<a id="sym-1569966"></a>

## FClipStateHandle::FClipStateHandle

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 298 · function

```
FClipStateHandle::FClipStateHandle()
```

AST · строки 298–301

```
299 Инициализирует — : CachedClipState(nullptr) , PrecachedClipIndex(INDEX_NONE)
301 Пустое тело функции.
```

<a id="sym-1569967"></a>

## FClipStateHandle::GetPrecachedClipIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 303 · function

```
int32 FClipStateHandle::GetPrecachedClipIndex() const
```

AST · строки 303–303

```
303 Возвращает PrecachedClipIndex
```

<a id="sym-1569968"></a>

## FClipStateHandle::GetCachedClipState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 304 · function

```
const FSlateClippingState * FClipStateHandle::GetCachedClipState() const
```

AST · строки 304–304

```
304 Возвращает CachedClipState
```

<a id="sym-1569969"></a>

## FClipStateHandle::operator ==

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 306 · function

```
bool FClipStateHandle::operator ==(const FClipStateHandle & Other) const
```

AST · строки 306–309

```
308 Возвращает CachedClipState == Other.CachedClipState && PrecachedClipIndex == Other.PrecachedClipIndex
```

<a id="sym-1569970"></a>

## FClipStateHandle::SetPreCachedClipIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 311 · function

```
void FClipStateHandle::SetPreCachedClipIndex(int32 InClipIndex)
```

Выполняет присваивание PrecachedClipIndex из InClipIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в PrecachedClipIndex значение InClipIndex
```

<a id="sym-1569971"></a>

## FClipStateHandle::SetCachedClipState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 316 · function

```
void FClipStateHandle::SetCachedClipState(const FSlateClippingState * CachedState)
```

AST · строки 316–320

```
318 Записывает в CachedClipState значение CachedState
319 Записывает в PrecachedClipIndex значение INDEX_NONE
```

<a id="sym-1569972"></a>

## FSlateCachedClipState::FSlateCachedClipState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 331 · function

```
FSlateCachedClipState::FSlateCachedClipState(const FSlateClippingState & InState)
```

AST · строки 331–333

```
332 Инициализирует — : ClippingState(MakeShared<FSlateClippingState, ESPMode::ThreadSafe>(InState))
333 Пустое тело функции.
```

<a id="sym-1569973"></a>

## FSlateClippingManager::FSlateClippingManager

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 345 · prototype

```
FSlateClippingManager::FSlateClippingManager()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567060)

<a id="sym-1569974"></a>

## FSlateClippingManager::PushClip

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 347 · prototype

```
int32 FSlateClippingManager::PushClip(const FSlateClippingZone & InClippingZone)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567063)

<a id="sym-1569975"></a>

## FSlateClippingManager::PushClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 348 · prototype

```
int32 FSlateClippingManager::PushClippingState(const FSlateClippingState & InClipState)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567064)

<a id="sym-1569976"></a>

## FSlateClippingManager::GetClippingIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 349 · prototype

```
int32 FSlateClippingManager::GetClippingIndex() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567065)

<a id="sym-1569977"></a>

## FSlateClippingManager::GetActiveClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 350 · prototype

```
TOptional<FSlateClippingState> FSlateClippingManager::GetActiveClippingState() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567066)

<a id="sym-1569978"></a>

## FSlateClippingManager::GetClippingStack

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 351 · function

```
const TArray<int32> & FSlateClippingManager::GetClippingStack() const
```

Границы Ctags · строки 351–351

```
351 Возвращает ClippingStack
```

<a id="sym-1569979"></a>

## FSlateClippingManager::GetClippingStates

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 352 · prototype

```
const TArray<FSlateClippingState> & FSlateClippingManager::GetClippingStates() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567067)

<a id="sym-1569980"></a>

## FSlateClippingManager::PopClip

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 353 · prototype

```
void FSlateClippingManager::PopClip()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567068)

<a id="sym-1569981"></a>

## FSlateClippingManager::PopToStackIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 354 · prototype

```
void FSlateClippingManager::PopToStackIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567070)

<a id="sym-1569982"></a>

## FSlateClippingManager::GetClippingIndexAtStackIndex

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 355 · function

```
int32 FSlateClippingManager::GetClippingIndexAtStackIndex(int32 StackIndex) const
```

AST · строки 355–355

```
355 Возвращает ClippingStack.IsValidIndex(StackIndex) ? ClippingStack[StackIndex] : INDEX_NONE
```

<a id="sym-1569983"></a>

## FSlateClippingManager::GetStackDepth

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 356 · function

```
int32 FSlateClippingManager::GetStackDepth() const
```

Возвращает результат ClippingStack.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает ClippingStack.Num()
```

<a id="sym-1569984"></a>

## FSlateClippingManager::GetPreviousClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 357 · prototype

```
const FSlateClippingState * FSlateClippingManager::GetPreviousClippingState(bool bWillIntersectWithParent) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567061)

<a id="sym-1569985"></a>

## FSlateClippingManager::ResetClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 359 · prototype

```
void FSlateClippingManager::ResetClippingState()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567069)

<a id="sym-1569986"></a>

## FSlateClippingManager::CreateClippingState

Source/Runtime/SlateCore/Public/Layout/Clipping.h, строка 363 · prototype

```
FSlateClippingState FSlateClippingManager::CreateClippingState(const FSlateClippingZone & InClipRect) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567062)

<a id="sym-1569987"></a>

## FLayoutLocalization::GetLocalizedLayoutDirection

Source/Runtime/SlateCore/Public/Layout/FlowDirection.h, строка 52 · prototype

```
EFlowDirection FLayoutLocalization::GetLocalizedLayoutDirection()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567071)

Комментарий исходника

```
Gets the current expected flow direction based on localization.
```

<a id="sym-1569988"></a>

## FGeometry::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 41 · prototype

```
FGeometry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1569989"></a>

## FGeometry::FGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 53 · prototype

```
FGeometry::FGeometry(const FGeometry & RHS)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1569990"></a>

## FGeometry::operator =

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 59 · prototype

```
FGeometry & FGeometry::operator =(const FGeometry & RHS)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567073)

Комментарий исходника

```
!!! HACK!!! We're keeping members of FGeometry const to prevent mutability without making them private, for backward compatibility.
But this means the assignment operator no longer works. We implement one ourselves now and force a memcpy.
```

<a id="sym-1569991"></a>

## FGeometry::FGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 70 · function

```
FGeometry::FGeometry(const UE::Slate::FDeprecateVector2DParameter & OffsetFromParent,const UE::Slate::FDeprecateVector2DParameter & ParentAbsolutePosition,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,float InScale)
```

AST · строки 70–88

```
71 Инициализирует — : Size(InLocalSize) , Scale(1.0f) , AbsolutePosition(0.0f, 0.0f) , bHasRenderTransform(false)
78 Объявляет — FVector2f LayoutOffset = TransformPoint(InScale, UE::Slate::CastToVector2f(OffsetFromParent));
80 Объявляет — FSlateLayoutTransform ParentAccumulatedLayoutTransform(InScale, UE::Slate::CastToVector2f(ParentAbsolutePosition));
81 Объявляет — FSlateLayoutTransform LocalLayoutTransform(LayoutOffset);
82 Объявляет — FSlateLayoutTransform AccumulatedLayoutTransform = Concatenate(LocalLayoutTransform, ParentAccumulatedLayoutTransform);
83 Записывает в AccumulatedRenderTransform значение TransformCast<FSlateRenderTransform>(AccumulatedLayoutTransform)
85 Записывает в const_cast<FVector2f&>( AbsolutePosition ) значение FVector2f(AccumulatedLayoutTransform.GetTranslation())
86 Записывает в const_cast<float&>( Scale ) значение AccumulatedLayoutTransform.GetScale()
87 Записывает в const_cast<FVector2f&>( Position ) значение FVector2f(LocalLayoutTransform.GetTranslation())
```

<a id="sym-1569992"></a>

## FGeometry::FGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 101 · function

```
FGeometry::FGeometry(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & InLocalLayoutTransform,const FSlateRenderTransform & InLocalRenderTransform,const UE::Slate::FDeprecateVector2DParameter & InLocalRenderTransformPivot,const FSlateLayoutTransform & ParentAccumulatedLayoutTransform,const FSlateRenderTransform & ParentAccumulatedRenderTransform)
```

AST · строки 101–131

```
108 Инициализирует — : Size(InLocalSize) , Scale(1.0f) , AbsolutePosition(0.0f, 0.0f) , AccumulatedRenderTransform( Concatenate( // convert the pivot to local space and make it the origin Inverse(TransformPoint(FScale2D(UE::Slate::CastToVector2f(InLocalSize)), UE::Slate::CastToVector2f(InLocalRenderTransformPivot))), // apply the render transform in local space centered around the pivot InLocalRenderTransform, // translate the pivot point back. TransformPoint(FScale2D(UE::Slate::CastToVector2f(InLocalSize)), UE::Slate::CastToVector2f(InLocalRenderTransformPivot)), // apply the layout transform next. InLocalLayoutTransform, // finally apply the parent accumulated transform, which takes us to the root. ParentAccumulatedRenderTransform ) ), bHasRenderTransform(true)
126 Объявляет — FSlateLayoutTransform AccumulatedLayoutTransform = Concatenate(InLocalLayoutTransform, ParentAccumulatedLayoutTransform);
128 Записывает в const_cast<FVector2f&>( AbsolutePosition ) значение FVector2f(AccumulatedLayoutTransform.GetTranslation())
129 Записывает в const_cast<float&>( Scale ) значение AccumulatedLayoutTransform.GetScale()
130 Записывает в const_cast<FVector2f&>( Position ) значение FVector2f(InLocalLayoutTransform.GetTranslation())
```

<a id="sym-1569993"></a>

## FGeometry::FGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 141 · function

```
FGeometry::FGeometry(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & InLocalLayoutTransform,const FSlateLayoutTransform & ParentAccumulatedLayoutTransform,const FSlateRenderTransform & ParentAccumulatedRenderTransform,bool bParentHasRenderTransform)
```

AST · строки 141–158

```
147 Инициализирует — : Size(UE::Slate::CastToVector2f(InLocalSize)) , Scale(1.0f) , AbsolutePosition(0.0f, 0.0f) , AccumulatedRenderTransform(Concatenate(InLocalLayoutTransform, ParentAccumulatedRenderTransform)) , bHasRenderTransform(bParentHasRenderTransform)
153 Объявляет — FSlateLayoutTransform AccumulatedLayoutTransform = Concatenate(InLocalLayoutTransform, ParentAccumulatedLayoutTransform);
155 Записывает в const_cast<FVector2f&>( AbsolutePosition ) значение FVector2f(AccumulatedLayoutTransform.GetTranslation())
156 Записывает в const_cast<float&>( Scale ) значение AccumulatedLayoutTransform.GetScale()
157 Записывает в const_cast<FVector2f&>( Position ) значение FVector2f(InLocalLayoutTransform.GetTranslation())
```

<a id="sym-1569994"></a>

## FGeometry::operator ==

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 168 · function

```
bool FGeometry::operator ==(const FGeometry & Other) const
```

AST · строки 168–175

```
170 Возвращает this->Size == Other.Size && this->AbsolutePosition == Other.AbsolutePosition && this->Position == Other.Position && this->Scale == Other.Scale
```

<a id="sym-1569995"></a>

## FGeometry::operator !=

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 183 · function

```
bool FGeometry::operator !=(const FGeometry & Other) const
```

AST с фрагментами · строки 183–186

```
185 Возвращает !( this->operator==(Other) )
```

<a id="sym-1569996"></a>

## FGeometry::MakeRoot

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 197 · function

```
FGeometry FGeometry::MakeRoot(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform)
```

AST · строки 197–200

```
199 Возвращает FGeometry(InLocalSize, LayoutTransform, FSlateLayoutTransform(), FSlateRenderTransform(), false)
```

<a id="sym-1569997"></a>

## FGeometry::MakeRoot

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 209 · function

```
FGeometry FGeometry::MakeRoot(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform,const FSlateRenderTransform & RenderTransform)
```

AST · строки 209–212

```
211 Возвращает FGeometry(InLocalSize, LayoutTransform, FSlateLayoutTransform(), FSlateRenderTransform(), !RenderTransform.IsIdentity())
```

<a id="sym-1569998"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 225 · function

```
FGeometry FGeometry::MakeChild(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform,const FSlateRenderTransform & RenderTransform,const UE::Slate::FDeprecateVector2DParameter & RenderTransformPivot) const
```

AST · строки 225–228

```
227 Возвращает FGeometry(InLocalSize, LayoutTransform, RenderTransform, RenderTransformPivot, GetAccumulatedLayoutTransform(), GetAccumulatedRenderTransform())
```

<a id="sym-1569999"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 240 · function

```
FGeometry FGeometry::MakeChild(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform) const
```

AST · строки 240–243

```
242 Возвращает FGeometry(InLocalSize, LayoutTransform, GetAccumulatedLayoutTransform(), GetAccumulatedRenderTransform(), bHasRenderTransform)
```

<a id="sym-1570000"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 244 · function

```
FGeometry FGeometry::MakeChild(const FSlateRenderTransform & RenderTransform,const UE::Slate::FDeprecateVector2DParameter & RenderTransformPivot=FVector2f (0.5f,0.5f)) const
```

AST · строки 244–247

```
246 Возвращает FGeometry(GetLocalSize(), FSlateLayoutTransform(), RenderTransform, RenderTransformPivot, GetAccumulatedLayoutTransform(), GetAccumulatedRenderTransform())
```

