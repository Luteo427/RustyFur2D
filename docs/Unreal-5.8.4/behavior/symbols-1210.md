# Записи 1209001–1210000

[По модулям](README.md) · [Предыдущий том](symbols-1209.md) · [Следующий том](symbols-1211.md)

<a id="sym-1209001"></a>

## TIntrusiveDoubleLinkedListNode::IsInList

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 40 · function

```
UE_FORCEINLINE_HINT bool TIntrusiveDoubleLinkedListNode::IsInList() const
```

AST · строки 40–43

```
42 Возвращает Next != GetThisElement()
```

<a id="sym-1209002"></a>

## TIntrusiveDoubleLinkedListNode::GetNext

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 44 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedListNode::GetNext() const
```

AST · строки 44–47

```
46 Возвращает Next
```

<a id="sym-1209003"></a>

## TIntrusiveDoubleLinkedListNode::GetPrev

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 48 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedListNode::GetPrev() const
```

AST · строки 48–51

```
50 Возвращает Prev
```

<a id="sym-1209004"></a>

## TIntrusiveDoubleLinkedListNode::Remove

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 56 · function

```
void TIntrusiveDoubleLinkedListNode::Remove()
```

AST · строки 56–61

```
58 Записывает в static_cast<NodeType*>(Next)->Prev значение Prev
59 Записывает в static_cast<NodeType*>(Prev)->Next значение Next
60 Записывает в Next значение Prev = GetThisElement()
```

<a id="sym-1209005"></a>

## TIntrusiveDoubleLinkedListNode::InsertAfter

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 66 · function

```
void TIntrusiveDoubleLinkedListNode::InsertAfter(ElementType * NewPrev)
```

AST · строки 66–73

```
68 Объявляет — ElementType* NewNext = static_cast<NodeType*>(NewPrev)->Next;
69 Записывает в Next значение NewNext
70 Записывает в Prev значение NewPrev
71 Записывает в static_cast<NodeType*>(NewNext)->Prev значение GetThisElement()
72 Записывает в static_cast<NodeType*>(NewPrev)->Next значение GetThisElement()
```

<a id="sym-1209006"></a>

## TIntrusiveDoubleLinkedListNode::InsertBefore

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 78 · function

```
void TIntrusiveDoubleLinkedListNode::InsertBefore(ElementType * NewNext)
```

AST · строки 78–85

```
80 Объявляет — ElementType* NewPrev = static_cast<NodeType*>(NewNext)->Prev;
81 Записывает в Next значение NewNext
82 Записывает в Prev значение NewPrev
83 Записывает в static_cast<NodeType*>(NewNext)->Prev значение GetThisElement()
84 Записывает в static_cast<NodeType*>(NewPrev)->Next значение GetThisElement()
```

<a id="sym-1209007"></a>

## TIntrusiveDoubleLinkedListNode::GetThisElement

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 91 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedListNode::GetThisElement()
```

Границы Ctags · строки 91–91

```
91 Возвращает static_cast<ElementType*>(this)
```

<a id="sym-1209008"></a>

## TIntrusiveDoubleLinkedListNode::GetThisElement

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 92 · function

```
UE_FORCEINLINE_HINT const ElementType * TIntrusiveDoubleLinkedListNode::GetThisElement() const
```

AST · строки 92–92

```
92 Возвращает static_cast<const ElementType*>(this)
```

<a id="sym-1209009"></a>

## TIntrusiveDoubleLinkedListIterator::TIntrusiveDoubleLinkedListIterator

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 108 · function

```
UE_FORCEINLINE_HINT TIntrusiveDoubleLinkedListIterator::TIntrusiveDoubleLinkedListIterator(ElementType * Node)
```

Границы Ctags · строки 108–111

```
110 Пустое тело функции.
```

<a id="sym-1209010"></a>

## TIntrusiveDoubleLinkedListIterator::operator ++

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 113 · function

```
TIntrusiveDoubleLinkedListIterator & TIntrusiveDoubleLinkedListIterator::operator ++()
```

Границы Ctags · строки 113–118

```
115 Вызывает checkSlow(CurrentNode)
116 Записывает в CurrentNode значение CurrentNode->NodeType::Next
117 Возвращает *this
```

<a id="sym-1209011"></a>

## TIntrusiveDoubleLinkedListIterator::operator ++

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 120 · function

```
TIntrusiveDoubleLinkedListIterator TIntrusiveDoubleLinkedListIterator::operator ++(int)
```

AST · строки 120–125

```
122 Объявляет — auto Tmp = *this;
123 Операция — ++(*this)
124 Возвращает Tmp
```

<a id="sym-1209012"></a>

## TIntrusiveDoubleLinkedListIterator::operator --

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 127 · function

```
TIntrusiveDoubleLinkedListIterator & TIntrusiveDoubleLinkedListIterator::operator --()
```

Границы Ctags · строки 127–132

```
129 Вызывает checkSlow(CurrentNode)
130 Записывает в CurrentNode значение CurrentNode->NodeType::Prev
131 Возвращает *this
```

<a id="sym-1209013"></a>

## TIntrusiveDoubleLinkedListIterator::operator --

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 134 · function

```
TIntrusiveDoubleLinkedListIterator TIntrusiveDoubleLinkedListIterator::operator --(int)
```

AST · строки 134–139

```
136 Объявляет — auto Tmp = *this;
137 Операция — --(*this)
138 Возвращает Tmp
```

<a id="sym-1209014"></a>

## TIntrusiveDoubleLinkedListIterator::operator ->

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 142 · function

```
ElementType & TIntrusiveDoubleLinkedListIterator::operator ->() const
```

Границы Ctags · строки 142–146

```
144 Вызывает checkSlow(CurrentNode)
145 Возвращает *CurrentNode
```

<a id="sym-1209015"></a>

## TIntrusiveDoubleLinkedListIterator::operator *

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 148 · function

```
ElementType & TIntrusiveDoubleLinkedListIterator::operator *() const
```

Границы Ctags · строки 148–152

```
150 Вызывает checkSlow(CurrentNode)
151 Возвращает *CurrentNode
```

<a id="sym-1209016"></a>

## TIntrusiveDoubleLinkedListIterator::GetNode

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 154 · function

```
ElementType * TIntrusiveDoubleLinkedListIterator::GetNode() const
```

AST · строки 154–158

```
156 Вызывает checkSlow(CurrentNode)
157 Возвращает CurrentNode
```

<a id="sym-1209017"></a>

## TIntrusiveDoubleLinkedListIterator::operator ==

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 160 · function

```
UE_FORCEINLINE_HINT bool TIntrusiveDoubleLinkedListIterator::operator ==(const TIntrusiveDoubleLinkedListIterator & Other) const
```

Результат определяет оператор == для левого операнда CurrentNode и правого операнда Other.CurrentNode.

AST · строки 160–160

```
160 Возвращает CurrentNode == Other.CurrentNode
```

<a id="sym-1209018"></a>

## TIntrusiveDoubleLinkedListIterator::operator !=

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 161 · function

```
UE_FORCEINLINE_HINT bool TIntrusiveDoubleLinkedListIterator::operator !=(const TIntrusiveDoubleLinkedListIterator & Other) const
```

Результат определяет оператор != для левого операнда CurrentNode и правого операнда Other.CurrentNode.

AST · строки 161–161

```
161 Возвращает CurrentNode != Other.CurrentNode
```

<a id="sym-1209019"></a>

## TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 181 · function

```
UE_FORCEINLINE_HINT TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList()
```

AST · строки 181–183

```
182 Пустое тело функции.
```

<a id="sym-1209020"></a>

## TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 185 · prototype

```
UE_FORCEINLINE_HINT TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList(const TIntrusiveDoubleLinkedList &)
```

Явное объявление · строки 185–185

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1209021"></a>

## TIntrusiveDoubleLinkedList::operator =

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 186 · prototype

```
UE_FORCEINLINE_HINT TIntrusiveDoubleLinkedList & TIntrusiveDoubleLinkedList::operator =(const TIntrusiveDoubleLinkedList &)
```

Явное объявление · строки 186–186

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1209022"></a>

## TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 188 · function

```
TIntrusiveDoubleLinkedList::TIntrusiveDoubleLinkedList(TIntrusiveDoubleLinkedList && Other)
```

AST · строки 188–191

```
190 Вызывает AddHead(Forward<TIntrusiveDoubleLinkedList&&>(Other))
```

<a id="sym-1209023"></a>

## TIntrusiveDoubleLinkedList::Reset

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 198 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::Reset()
```

Передаёт управление Sentinel.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Sentinel.Reset()
```

<a id="sym-1209024"></a>

## TIntrusiveDoubleLinkedList::IsEmpty

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 205 · function

```
UE_FORCEINLINE_HINT bool TIntrusiveDoubleLinkedList::IsEmpty() const
```

AST · строки 205–208

```
207 Возвращает Sentinel.Next == GetSentinel()
```

<a id="sym-1209025"></a>

## TIntrusiveDoubleLinkedList::IsFilled

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 209 · function

```
UE_FORCEINLINE_HINT bool TIntrusiveDoubleLinkedList::IsFilled() const
```

AST · строки 209–212

```
211 Возвращает Sentinel.Next != GetSentinel()
```

<a id="sym-1209026"></a>

## TIntrusiveDoubleLinkedList::AddHead

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 216 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::AddHead(ElementType * Element)
```

AST · строки 216–220

```
218 Вызывает check(Element && !Element->IsInList())
219 Вызывает static_cast<NodeType*>(Element)->InsertAfter(GetSentinel())
```

<a id="sym-1209027"></a>

## TIntrusiveDoubleLinkedList::AddHead

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 222 · function

```
void TIntrusiveDoubleLinkedList::AddHead(TIntrusiveDoubleLinkedList && Other)
```

AST · строки 222–232

```
224 Если (Other.IsFilled())
226   Записывает в static_cast<NodeType*>(Other.Sentinel.Prev)->Next значение Sentinel.Next
227   Записывает в static_cast<NodeType*>(Other.Sentinel.Next)->Prev значение GetSentinel()
228   Записывает в static_cast<NodeType*>(Sentinel.Next)->Prev значение Other.Sentinel.Prev
229   Записывает в Sentinel.Next значение Other.Sentinel.Next
230   Записывает в Other.Sentinel.Next значение Other.Sentinel.Prev = Other.GetSentinel()
```

<a id="sym-1209028"></a>

## TIntrusiveDoubleLinkedList::AddTail

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 234 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::AddTail(ElementType * Element)
```

AST · строки 234–238

```
236 Вызывает check(Element && !Element->IsInList())
237 Вызывает static_cast<NodeType*>(Element)->InsertBefore(GetSentinel())
```

<a id="sym-1209029"></a>

## TIntrusiveDoubleLinkedList::AddTail

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 240 · function

```
void TIntrusiveDoubleLinkedList::AddTail(TIntrusiveDoubleLinkedList && Other)
```

AST · строки 240–250

```
242 Если (Other.IsFilled())
244   Записывает в static_cast<NodeType*>(Other.Sentinel.Next)->Prev значение Sentinel.Prev
245   Записывает в static_cast<NodeType*>(Other.Sentinel.Prev)->Next значение GetSentinel()
246   Записывает в static_cast<NodeType*>(Sentinel.Prev)->Next значение Other.Sentinel.Next
247   Записывает в Sentinel.Prev значение Other.Sentinel.Prev
248   Записывает в Other.Sentinel.Next значение Other.Sentinel.Prev = Other.GetSentinel()
```

<a id="sym-1209030"></a>

## TIntrusiveDoubleLinkedList::GetHead

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 252 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedList::GetHead()
```

Границы Ctags · строки 252–255

```
254 Возвращает IsFilled() ? Sentinel.Next : nullptr
```

<a id="sym-1209031"></a>

## TIntrusiveDoubleLinkedList::GetTail

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 257 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedList::GetTail()
```

Границы Ctags · строки 257–260

```
259 Возвращает IsFilled() ? Sentinel.Prev : nullptr
```

<a id="sym-1209032"></a>

## TIntrusiveDoubleLinkedList::PopHead

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 262 · function

```
ElementType * TIntrusiveDoubleLinkedList::PopHead()
```

AST · строки 262–272

```
264 Если (IsEmpty())
266   Возвращает nullptr
269 Объявляет — ElementType* Head = Sentinel.Next;
270 Вызывает static_cast<NodeType*>(Head)->Remove()
271 Возвращает Head
```

<a id="sym-1209033"></a>

## TIntrusiveDoubleLinkedList::PopTail

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 274 · function

```
ElementType * TIntrusiveDoubleLinkedList::PopTail()
```

AST · строки 274–284

```
276 Если (IsEmpty())
278   Возвращает nullptr
281 Объявляет — ElementType* Tail = Sentinel.Prev;
282 Вызывает static_cast<NodeType*>(Tail)->Remove()
283 Возвращает Tail
```

<a id="sym-1209034"></a>

## TIntrusiveDoubleLinkedList::Remove

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 286 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::Remove(ElementType * Element)
```

AST · строки 286–289

```
288 Вызывает static_cast<NodeType*>(Element)->Remove()
```

<a id="sym-1209035"></a>

## TIntrusiveDoubleLinkedList::InsertAfter

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 291 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::InsertAfter(ElementType * InsertThis,ElementType * AfterThis)
```

AST · строки 291–294

```
293 Вызывает static_cast<NodeType*>(InsertThis)->InsertAfter(AfterThis)
```

<a id="sym-1209036"></a>

## TIntrusiveDoubleLinkedList::InsertBefore

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 296 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedList::InsertBefore(ElementType * InsertThis,ElementType * BeforeThis)
```

AST · строки 296–299

```
298 Вызывает static_cast<NodeType*>(InsertThis)->InsertBefore(BeforeThis)
```

<a id="sym-1209037"></a>

## TIntrusiveDoubleLinkedList::begin

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 304 · function

```
UE_FORCEINLINE_HINT TIterator TIntrusiveDoubleLinkedList::begin()
```

Возвращает результат TIterator с аргументами Sentinel.Next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает TIterator(Sentinel.Next)
```

<a id="sym-1209038"></a>

## TIntrusiveDoubleLinkedList::begin

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 305 · function

```
UE_FORCEINLINE_HINT TConstIterator TIntrusiveDoubleLinkedList::begin() const
```

Возвращает результат TConstIterator с аргументами Sentinel.Next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает TConstIterator(Sentinel.Next)
```

<a id="sym-1209039"></a>

## TIntrusiveDoubleLinkedList::end

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 306 · function

```
UE_FORCEINLINE_HINT TIterator TIntrusiveDoubleLinkedList::end()
```

AST · строки 306–306

```
306 Возвращает TIterator(GetSentinel())
```

<a id="sym-1209040"></a>

## TIntrusiveDoubleLinkedList::end

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 307 · function

```
UE_FORCEINLINE_HINT TConstIterator TIntrusiveDoubleLinkedList::end() const
```

AST · строки 307–307

```
307 Возвращает TConstIterator(GetSentinel())
```

<a id="sym-1209041"></a>

## TIntrusiveDoubleLinkedList::GetSentinel

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 311 · function

```
UE_FORCEINLINE_HINT ElementType * TIntrusiveDoubleLinkedList::GetSentinel()
```

Границы Ctags · строки 311–311

```
311 Возвращает static_cast<ElementType*>(&Sentinel)
```

<a id="sym-1209042"></a>

## TIntrusiveDoubleLinkedList::GetSentinel

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 312 · function

```
UE_FORCEINLINE_HINT const ElementType * TIntrusiveDoubleLinkedList::GetSentinel() const
```

AST · строки 312–312

```
312 Возвращает static_cast<const ElementType*>(&Sentinel)
```

<a id="sym-1209043"></a>

## TIteratorAdapter::TIteratorAdapter

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 37 · prototype

```
TIteratorAdapter::TIteratorAdapter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209044"></a>

## TIteratorAdapter::TIteratorAdapter

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 43 · function

```
TIteratorAdapter::TIteratorAdapter(EInPlace,Args &&...InArgs)
```

AST · строки 43–45

```
43 Инициализирует — : BaseType(Forward<Args>(InArgs)...)
44 Пустое тело функции.
```

<a id="sym-1209045"></a>

## TIteratorAdapter::operator *

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 47 · function

```
ElementType & TIteratorAdapter::operator *() const
```

Возвращает результат this->Dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает this->Dereference()
```

<a id="sym-1209046"></a>

## TIteratorAdapter::operator ->

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 52 · function

```
ElementType * TIteratorAdapter::operator ->() const
```

AST · строки 52–55

```
54 Возвращает &this->Dereference()
```

<a id="sym-1209047"></a>

## TIteratorAdapter::operator ++

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 57 · function

```
ThisType & TIteratorAdapter::operator ++()
```

Границы Ctags · строки 57–61

```
59 Вызывает this->Increment()
60 Возвращает *this
```

<a id="sym-1209048"></a>

## TIteratorAdapter::operator ++

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 63 · function

```
ThisType TIteratorAdapter::operator ++(int)
```

AST · строки 63–68

```
65 Объявляет — ThisType Temp = *this;
66 Операция — ++*this
67 Возвращает Temp
```

<a id="sym-1209049"></a>

## TIteratorAdapter::operator --

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 70 · function

```
ThisType & TIteratorAdapter::operator --()
```

Границы Ctags · строки 70–74

```
72 Вызывает this->Decrement()
73 Возвращает *this
```

<a id="sym-1209050"></a>

## TIteratorAdapter::operator --

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 76 · function

```
ThisType TIteratorAdapter::operator --(int)
```

AST · строки 76–81

```
78 Объявляет — ThisType Temp = *this;
79 Операция — --*this
80 Возвращает Temp
```

<a id="sym-1209051"></a>

## TIteratorAdapter::operator +=

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 83 · function

```
ThisType & TIteratorAdapter::operator +=(SizeType Offset)
```

Границы Ctags · строки 83–87

```
85 Вызывает this->Increment(Offset)
86 Возвращает *this
```

<a id="sym-1209052"></a>

## TIteratorAdapter::operator -=

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 89 · function

```
ThisType & TIteratorAdapter::operator -=(SizeType Offset)
```

Границы Ctags · строки 89–93

```
91 Вызывает this->Decrement(Offset)
92 Возвращает *this
```

<a id="sym-1209053"></a>

## TIteratorAdapter::operator +

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 95 · function

```
ThisType TIteratorAdapter::operator +(SizeType Offset) const
```

AST · строки 95–99

```
97 Объявляет — ThisType Temp = *this;
98 Возвращает Temp += Offset
```

<a id="sym-1209054"></a>

## TIteratorAdapter::operator -

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 101 · function

```
ThisType TIteratorAdapter::operator -(SizeType Offset) const
```

AST · строки 101–105

```
103 Объявляет — ThisType Temp = *this;
104 Возвращает Temp -= Offset
```

<a id="sym-1209055"></a>

## TIteratorAdapter::operator ==

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 117 · function

```
bool TIteratorAdapter::operator ==(const TIteratorAdapter & Right) const
```

Возвращает результат Equals с аргументами Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Equals(Right)
```

<a id="sym-1209056"></a>

## TIteratorAdapter::operator !=

Source/Runtime/Core/Public/Containers/IteratorAdapter.h, строка 122 · function

```
bool TIteratorAdapter::operator !=(const TIteratorAdapter & Right) const
```

AST · строки 122–125

```
124 Возвращает !Equals(Right)
```

<a id="sym-1209057"></a>

## FLazyPrintf::FLazyPrintf

Source/Runtime/Core/Public/Containers/LazyPrintf.h, строка 14 · function

```
FLazyPrintf::FLazyPrintf(const TCHAR * InputWithPercentS)
```

AST · строки 14–19

```
15 Инициализирует — : CurrentInputPos(InputWithPercentS)
18 Вызывает CurrentState.Empty(50 * 1024)
```

<a id="sym-1209058"></a>

## FLazyPrintf::GetResultString

Source/Runtime/Core/Public/Containers/LazyPrintf.h, строка 21 · function

```
FString FLazyPrintf::GetResultString()
```

AST · строки 21–30

```
24 Вызывает check(!ProcessUntilPercentS())
27 Обновляет CurrentState операцией += с CurrentInputPos
29 Возвращает CurrentState
```

<a id="sym-1209059"></a>

## FLazyPrintf::PushParam

Source/Runtime/Core/Public/Containers/LazyPrintf.h, строка 33 · function

```
void FLazyPrintf::PushParam(const TCHAR * Data)
```

AST · строки 33–44

```
35 Если (ProcessUntilPercentS())
37   Обновляет CurrentState операцией += с Data
39 Иначе
42   Вызывает check(0)
```

<a id="sym-1209060"></a>

## FLazyPrintf::ProcessUntilPercentS

Source/Runtime/Core/Public/Containers/LazyPrintf.h, строка 49 · function

```
bool FLazyPrintf::ProcessUntilPercentS()
```

AST · строки 49–69

```
51 Объявляет — const TCHAR* Found = FCString::Strstr(CurrentInputPos, TEXT("%s"));
53 Если (Found == 0)
55   Возвращает false
59 Цикл с условием — while(CurrentInputPos < Found)
62   Обновляет CurrentState операцией += с *CurrentInputPos++
66 Обновляет CurrentInputPos операцией += с 2
68 Возвращает true
```

<a id="sym-1209061"></a>

## TLinkedListBuilderNextLink::GetNextPtr

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 13 · function

```
UE_FORCEINLINE_HINT ElementType ** TLinkedListBuilderNextLink::GetNextPtr(ElementType & Element)
```

Границы Ctags · строки 13–16

```
15 Возвращает &(Element.Next)
```

<a id="sym-1209062"></a>

## TLinkedListBuilderNextLinkMemberVar::GetNextPtr

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 24 · function

```
UE_FORCEINLINE_HINT ElementType ** TLinkedListBuilderNextLinkMemberVar::GetNextPtr(ElementType & Element)
```

Границы Ctags · строки 24–27

```
26 Возвращает &(Element.*NextLink)
```

<a id="sym-1209063"></a>

## TLinkedListBuilderBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 41 · prototype

```
TLinkedListBuilderBase::UE_NONCOPYABLE(TLinkedListBuilderBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1209064"></a>

## TLinkedListBuilderBase::WriteEndPtr

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 45 · function

```
void TLinkedListBuilderBase::WriteEndPtr(PointerType NewValue)
```

AST · строки 45–53

```
49 Если (*EndPtr != NewValue)
51   Записывает в *EndPtr значение NewValue
```

<a id="sym-1209065"></a>

## TLinkedListBuilderBase::TLinkedListBuilderBase

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 57 · function

```
TLinkedListBuilderBase::TLinkedListBuilderBase(PointerType * ListStartPtr)
```

AST · строки 57–62

```
57 Инициализирует — : StartPtr(ListStartPtr), EndPtr(ListStartPtr)
61 Вызывает check(ListStartPtr)
```

<a id="sym-1209066"></a>

## TLinkedListBuilderBase::Restart

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 66 · function

```
UE_FORCEINLINE_HINT void TLinkedListBuilderBase::Restart()
```

Выполняет присваивание EndPtr из StartPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в EndPtr значение StartPtr
```

<a id="sym-1209067"></a>

## TLinkedListBuilderBase::AppendNoTerminate

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 72 · function

```
void TLinkedListBuilderBase::AppendNoTerminate(ElementType & Element)
```

AST · строки 72–76

```
74 Вызывает WriteEndPtr(&Element)
75 Записывает в EndPtr значение LinkAccessor::GetNextPtr(Element)
```

<a id="sym-1209068"></a>

## TLinkedListBuilderBase::AppendTerminated

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 79 · function

```
void TLinkedListBuilderBase::AppendTerminated(ElementType & Element)
```

AST · строки 79–83

```
81 Вызывает AppendNoTerminate(Element)
82 Вызывает NullTerminate()
```

<a id="sym-1209069"></a>

## TLinkedListBuilderBase::RemoveImpl

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 90 · function

```
void TLinkedListBuilderBase::RemoveImpl(PointerType * CurrentLinkPtr)
```

AST · строки 90–108

```
94 Объявляет — PointerType* NextLinkPtr = LinkAccessor::GetNextPtr(**CurrentLinkPtr);
98 Если (EndPtr == NextLinkPtr)
100   Записывает в EndPtr значение CurrentLinkPtr
104 Записывает в *CurrentLinkPtr значение *NextLinkPtr
107 Записывает в *NextLinkPtr значение nullptr
```

<a id="sym-1209070"></a>

## TLinkedListBuilderBase::RemoveAll

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 114 · function

```
int32 TLinkedListBuilderBase::RemoveAll(const PREDICATE_CLASS & Predicate)
```

AST · строки 114–134

```
116 Объявляет — int32 Removed = 0;
120 Цикл — for (PointerType* CurrentLinkPtr = StartPtr; *CurrentLinkPtr;)
122   Если (Predicate(*CurrentLinkPtr))
124     Вызывает RemoveImpl(CurrentLinkPtr)
125     Операция — ++Removed
127   Иначе
129     Записывает в CurrentLinkPtr значение LinkAccessor::GetNextPtr(**CurrentLinkPtr)
133 Возвращает Removed
```

<a id="sym-1209071"></a>

## TLinkedListBuilderBase::Remove

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 136 · function

```
void TLinkedListBuilderBase::Remove(ElementType & Element)
```

AST · строки 136–148

```
140 Цикл — for (PointerType* CurrentLinkPtr = StartPtr; *CurrentLinkPtr; CurrentLinkPtr = LinkAccessor::GetNextPtr(**CurrentLinkPtr))
142   Если (*CurrentLinkPtr == &Element)
144     Вызывает RemoveImpl(CurrentLinkPtr)
145     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1209072"></a>

## TLinkedListBuilderBase::NullTerminate

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 151 · function

```
UE_FORCEINLINE_HINT void TLinkedListBuilderBase::NullTerminate()
```

Передаёт управление WriteEndPtr с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает WriteEndPtr(nullptr)
```

<a id="sym-1209073"></a>

## TLinkedListBuilderBase::MoveToEnd

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 156 · function

```
void TLinkedListBuilderBase::MoveToEnd()
```

AST · строки 156–162

```
158 Цикл — for (PointerType It = *StartPtr; It; It = GetNext(*It))
160   Записывает в EndPtr значение LinkAccessor::GetNextPtr(*It)
```

<a id="sym-1209074"></a>

## TLinkedListBuilderBase::MoveToNext

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 164 · function

```
bool TLinkedListBuilderBase::MoveToNext()
```

AST · строки 164–173

```
166 Если (*EndPtr)
168   Записывает в EndPtr значение LinkAccessor::GetNextPtr(**EndPtr)
169   Возвращает true
172 Возвращает false
```

<a id="sym-1209075"></a>

## TLinkedListBuilderBase::GetNext

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 175 · function

```
UE_FORCEINLINE_HINT PointerType TLinkedListBuilderBase::GetNext(ElementType & Element) const
```

Возвращает результат GetNextRef с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает GetNextRef(Element)
```

<a id="sym-1209076"></a>

## TLinkedListBuilderBase::GetListStart

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 180 · function

```
UE_FORCEINLINE_HINT PointerType TLinkedListBuilderBase::GetListStart() const
```

AST · строки 180–183

```
182 Возвращает *StartPtr
```

<a id="sym-1209077"></a>

## TLinkedListBuilderBase::GetListEnd

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 185 · function

```
UE_FORCEINLINE_HINT PointerType TLinkedListBuilderBase::GetListEnd() const
```

AST · строки 185–188

```
187 Возвращает *EndPtr
```

<a id="sym-1209078"></a>

## TLinkedListBuilderBase::GetNextRef

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 191 · function

```
UE_FORCEINLINE_HINT PointerType & TLinkedListBuilderBase::GetNextRef(ElementType & Element) const
```

Границы Ctags · строки 191–194

```
193 Возвращает *LinkAccessor::GetNextPtr(Element)
```

<a id="sym-1209079"></a>

## TLinkedListBuilder::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/LinkedListBuilder.h, строка 210 · prototype

```
TLinkedListBuilder::UE_NONCOPYABLE(TLinkedListBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1209080"></a>

## TLinkedListIteratorBase::TLinkedListIteratorBase

Source/Runtime/Core/Public/Containers/List.h, строка 13 · function

```
TLinkedListIteratorBase::TLinkedListIteratorBase(ContainerType * FirstLink)
```

AST · строки 13–16

```
14 Инициализирует — : CurrentLink(FirstLink)
15 Пустое тело функции.
```

<a id="sym-1209081"></a>

## TLinkedListIteratorBase::Next

Source/Runtime/Core/Public/Containers/List.h, строка 21 · function

```
void TLinkedListIteratorBase::Next()
```

AST · строки 21–25

```
23 Вызывает checkSlow(CurrentLink)
24 Записывает в CurrentLink значение (ContainerType*)CurrentLink->GetNextLink()
```

<a id="sym-1209082"></a>

## TLinkedListIteratorBase::operator ++

Source/Runtime/Core/Public/Containers/List.h, строка 27 · function

```
TLinkedListIteratorBase & TLinkedListIteratorBase::operator ++()
```

Границы Ctags · строки 27–31

```
29 Вызывает Next()
30 Возвращает *this
```

<a id="sym-1209083"></a>

## TLinkedListIteratorBase::operator ++

Source/Runtime/Core/Public/Containers/List.h, строка 33 · function

```
TLinkedListIteratorBase TLinkedListIteratorBase::operator ++(int)
```

AST · строки 33–38

```
35 Объявляет — auto Tmp = *this;
36 Вызывает Next()
37 Возвращает Tmp
```

<a id="sym-1209084"></a>

## TLinkedListIteratorBase::operator bool

Source/Runtime/Core/Public/Containers/List.h, строка 41 · function

```
UE_FORCEINLINE_HINT TLinkedListIteratorBase::operator bool() const
```

Результат определяет оператор != для левого операнда CurrentLink и правого операнда nullptr.

Границы Ctags · строки 41–44

```
43 Возвращает CurrentLink != nullptr
```

<a id="sym-1209085"></a>

## TLinkedListIteratorBase::operator ==

Source/Runtime/Core/Public/Containers/List.h, строка 46 · function

```
UE_FORCEINLINE_HINT bool TLinkedListIteratorBase::operator ==(const TLinkedListIteratorBase & Rhs) const
```

Результат определяет оператор == для левого операнда CurrentLink и правого операнда Rhs.CurrentLink.

AST · строки 46–46

```
46 Возвращает CurrentLink == Rhs.CurrentLink
```

<a id="sym-1209086"></a>

## TLinkedListIteratorBase::operator !=

Source/Runtime/Core/Public/Containers/List.h, строка 47 · function

```
UE_FORCEINLINE_HINT bool TLinkedListIteratorBase::operator !=(const TLinkedListIteratorBase & Rhs) const
```

Результат определяет оператор != для левого операнда CurrentLink и правого операнда Rhs.CurrentLink.

AST · строки 47–47

```
47 Возвращает CurrentLink != Rhs.CurrentLink
```

<a id="sym-1209087"></a>

## TLinkedListIterator::TLinkedListIterator

Source/Runtime/Core/Public/Containers/List.h, строка 59 · function

```
TLinkedListIterator::TLinkedListIterator(ContainerType * FirstLink)
```

AST · строки 59–62

```
60 Инициализирует — : Super(FirstLink)
61 Пустое тело функции.
```

<a id="sym-1209088"></a>

## TLinkedListIterator::operator ->

Source/Runtime/Core/Public/Containers/List.h, строка 65 · function

```
ElementType & TLinkedListIterator::operator ->() const
```

Границы Ctags · строки 65–69

```
67 Вызывает checkSlow(this->CurrentLink)
68 Возвращает **(this->CurrentLink)
```

<a id="sym-1209089"></a>

## TLinkedListIterator::operator *

Source/Runtime/Core/Public/Containers/List.h, строка 71 · function

```
ElementType & TLinkedListIterator::operator *() const
```

Границы Ctags · строки 71–75

```
73 Вызывает checkSlow(this->CurrentLink)
74 Возвращает **(this->CurrentLink)
```

<a id="sym-1209090"></a>

## TIntrusiveLinkedListIterator::TIntrusiveLinkedListIterator

Source/Runtime/Core/Public/Containers/List.h, строка 84 · function

```
TIntrusiveLinkedListIterator::TIntrusiveLinkedListIterator(ElementType * FirstLink)
```

AST · строки 84–87

```
85 Инициализирует — : Super(FirstLink)
86 Пустое тело функции.
```

<a id="sym-1209091"></a>

## TIntrusiveLinkedListIterator::operator ->

Source/Runtime/Core/Public/Containers/List.h, строка 90 · function

```
ElementType & TIntrusiveLinkedListIterator::operator ->() const
```

Границы Ctags · строки 90–94

```
92 Вызывает checkSlow(this->CurrentLink)
93 Возвращает *(this->CurrentLink)
```

<a id="sym-1209092"></a>

## TIntrusiveLinkedListIterator::operator *

Source/Runtime/Core/Public/Containers/List.h, строка 96 · function

```
ElementType & TIntrusiveLinkedListIterator::operator *() const
```

Границы Ctags · строки 96–100

```
98 Вызывает checkSlow(this->CurrentLink)
99 Возвращает *(this->CurrentLink)
```

<a id="sym-1209093"></a>

## TLinkedListBase::TLinkedListBase

Source/Runtime/Core/Public/Containers/List.h, строка 121 · function

```
TLinkedListBase::TLinkedListBase()
```

AST · строки 121–125

```
122 Инициализирует — : NextLink(NULL) , PrevLink(NULL)
124 Пустое тело функции.
```

<a id="sym-1209094"></a>

## TLinkedListBase::Unlink

Source/Runtime/Core/Public/Containers/List.h, строка 132 · function

```
void TLinkedListBase::Unlink()
```

AST · строки 132–145

```
134 Если ( NextLink )
136   Записывает в NextLink->PrevLink значение PrevLink
138 Если ( PrevLink )
140   Записывает в *PrevLink значение NextLink
143 Записывает в NextLink значение nullptr
144 Записывает в PrevLink значение nullptr
```

<a id="sym-1209095"></a>

## TLinkedListBase::LinkBefore

Source/Runtime/Core/Public/Containers/List.h, строка 153 · function

```
void TLinkedListBase::LinkBefore(ContainerType * Before)
```

AST · строки 153–166

```
155 Вызывает checkSlow(Before != NULL)
157 Записывает в PrevLink значение Before->PrevLink
158 Записывает в Before->PrevLink значение &NextLink
160 Записывает в NextLink значение Before
162 Если (PrevLink != NULL)
164   Записывает в *PrevLink значение (ContainerType*)this
```

<a id="sym-1209096"></a>

## TLinkedListBase::LinkAfter

Source/Runtime/Core/Public/Containers/List.h, строка 173 · function

```
void TLinkedListBase::LinkAfter(ContainerType * After)
```

AST · строки 173–185

```
175 Вызывает checkSlow(After != NULL)
177 Записывает в PrevLink значение &After->NextLink
178 Записывает в NextLink значение *PrevLink
179 Записывает в *PrevLink значение (ContainerType*)this
181 Если (NextLink != NULL)
183   Записывает в NextLink->PrevLink значение &NextLink
```

<a id="sym-1209097"></a>

## TLinkedListBase::LinkReplace

Source/Runtime/Core/Public/Containers/List.h, строка 193 · function

```
void TLinkedListBase::LinkReplace(ContainerType * Replace)
```

AST · строки 193–215

```
195 Вызывает checkSlow(Replace != NULL)
197 Объявляет — ContainerType**& ReplacePrev = Replace->PrevLink;
198 Объявляет — ContainerType*& ReplaceNext = Replace->NextLink;
200 Записывает в PrevLink значение ReplacePrev
201 Записывает в NextLink значение ReplaceNext
203 Если (PrevLink != NULL)
205   Записывает в *PrevLink значение (ContainerType*)this
208 Если (NextLink != NULL)
210   Записывает в NextLink->PrevLink значение &NextLink
213 Записывает в ReplacePrev значение NULL
214 Записывает в ReplaceNext значение NULL
```

<a id="sym-1209098"></a>

## TLinkedListBase::LinkHead

Source/Runtime/Core/Public/Containers/List.h, строка 226 · function

```
void TLinkedListBase::LinkHead(ContainerType * & Head)
```

AST · строки 226–236

```
228 Если (Head != NULL)
230   Записывает в Head->PrevLink значение &NextLink
233 Записывает в NextLink значение Head
234 Записывает в PrevLink значение &Head
235 Записывает в Head значение (ContainerType*)this
```

<a id="sym-1209099"></a>

## TLinkedListBase::IsLinked

Source/Runtime/Core/Public/Containers/List.h, строка 244 · function

```
UE_FORCEINLINE_HINT bool TLinkedListBase::IsLinked()
```

Результат определяет оператор != для левого операнда PrevLink и правого операнда nullptr.

AST · строки 244–247

```
246 Возвращает PrevLink != nullptr
```

<a id="sym-1209100"></a>

## TLinkedListBase::GetPrevLink

Source/Runtime/Core/Public/Containers/List.h, строка 249 · function

```
UE_FORCEINLINE_HINT ContainerType ** TLinkedListBase::GetPrevLink() const
```

AST · строки 249–252

```
251 Возвращает PrevLink
```

<a id="sym-1209101"></a>

## TLinkedListBase::GetNextLink

Source/Runtime/Core/Public/Containers/List.h, строка 254 · function

```
UE_FORCEINLINE_HINT ContainerType * TLinkedListBase::GetNextLink() const
```

AST · строки 254–257

```
256 Возвращает NextLink
```

<a id="sym-1209102"></a>

## TLinkedListBase::Next

Source/Runtime/Core/Public/Containers/List.h, строка 259 · function

```
UE_FORCEINLINE_HINT ContainerType * TLinkedListBase::Next()
```

Границы Ctags · строки 259–262

```
261 Возвращает NextLink
```

<a id="sym-1209103"></a>

## begin

Source/Runtime/Core/Public/Containers/List.h, строка 272 · function

```
UE_FORCEINLINE_HINT TIterator begin(ContainerType & List)
```

AST · строки 272–272

```
272 Возвращает TIterator (&List)
```

<a id="sym-1209104"></a>

## begin

Source/Runtime/Core/Public/Containers/List.h, строка 273 · function

```
UE_FORCEINLINE_HINT TConstIterator begin(const ContainerType & List)
```

AST · строки 273–273

```
273 Возвращает TConstIterator(const_cast<ContainerType*>(&List))
```

<a id="sym-1209105"></a>

## end

Source/Runtime/Core/Public/Containers/List.h, строка 274 · function

```
UE_FORCEINLINE_HINT TIterator end(ContainerType & List)
```

AST · строки 274–274

```
274 Возвращает TIterator (nullptr)
```

<a id="sym-1209106"></a>

## end

Source/Runtime/Core/Public/Containers/List.h, строка 275 · function

```
UE_FORCEINLINE_HINT TConstIterator end(const ContainerType & List)
```

Возвращает результат TConstIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–275

```
275 Возвращает TConstIterator(nullptr)
```

<a id="sym-1209107"></a>

## TLinkedList::TLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 290 · function

```
TLinkedList::TLinkedList()
```

AST · строки 290–293

```
291 Инициализирует — : Super()
292 Пустое тело функции.
```

<a id="sym-1209108"></a>

## TLinkedList::TLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 300 · function

```
TLinkedList::TLinkedList(const ElementType & InElement)
```

AST · строки 300–304

```
301 Инициализирует — : Super() , Element(InElement)
303 Пустое тело функции.
```

<a id="sym-1209109"></a>

## TLinkedList::operator ->

Source/Runtime/Core/Public/Containers/List.h, строка 308 · function

```
UE_FORCEINLINE_HINT ElementType * TLinkedList::operator ->()
```

Применяет унарный оператор & к Element и возвращает результат.

AST · строки 308–311

```
310 Возвращает &Element
```

<a id="sym-1209110"></a>

## TLinkedList::operator ->

Source/Runtime/Core/Public/Containers/List.h, строка 312 · function

```
UE_FORCEINLINE_HINT const ElementType * TLinkedList::operator ->() const
```

Применяет унарный оператор & к Element и возвращает результат.

AST · строки 312–315

```
314 Возвращает &Element
```

<a id="sym-1209111"></a>

## TLinkedList::operator *

Source/Runtime/Core/Public/Containers/List.h, строка 316 · function

```
UE_FORCEINLINE_HINT ElementType & TLinkedList::operator *()
```

Границы Ctags · строки 316–319

```
318 Возвращает Element
```

<a id="sym-1209112"></a>

## TLinkedList::operator *

Source/Runtime/Core/Public/Containers/List.h, строка 320 · function

```
UE_FORCEINLINE_HINT const ElementType & TLinkedList::operator *() const
```

Границы Ctags · строки 320–323

```
322 Возвращает Element
```

<a id="sym-1209113"></a>

## TIntrusiveLinkedList::TIntrusiveLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 354 · function

```
TIntrusiveLinkedList::TIntrusiveLinkedList()
```

AST · строки 354–357

```
355 Инициализирует — : Super()
356 Пустое тело функции.
```

<a id="sym-1209114"></a>

## TDoubleLinkedListIterator::TDoubleLinkedListIterator

Source/Runtime/Core/Public/Containers/List.h, строка 366 · function

```
TDoubleLinkedListIterator::TDoubleLinkedListIterator(NodeType * StartingNode)
```

AST · строки 366–369

```
367 Инициализирует — : CurrentNode(StartingNode)
368 Пустое тело функции.
```

<a id="sym-1209115"></a>

## TDoubleLinkedListIterator::operator bool

Source/Runtime/Core/Public/Containers/List.h, строка 372 · function

```
UE_FORCEINLINE_HINT TDoubleLinkedListIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurrentNode и правого операнда nullptr.

Границы Ctags · строки 372–375

```
374 Возвращает CurrentNode != nullptr
```

<a id="sym-1209116"></a>

## TDoubleLinkedListIterator::operator ++

Source/Runtime/Core/Public/Containers/List.h, строка 377 · function

```
TDoubleLinkedListIterator & TDoubleLinkedListIterator::operator ++()
```

Границы Ctags · строки 377–382

```
379 Вызывает checkSlow(CurrentNode)
380 Записывает в CurrentNode значение CurrentNode->GetNextNode()
381 Возвращает *this
```

<a id="sym-1209117"></a>

## TDoubleLinkedListIterator::operator ++

Source/Runtime/Core/Public/Containers/List.h, строка 384 · function

```
TDoubleLinkedListIterator TDoubleLinkedListIterator::operator ++(int)
```

AST · строки 384–389

```
386 Объявляет — auto Tmp = *this;
387 Операция — ++(*this)
388 Возвращает Tmp
```

<a id="sym-1209118"></a>

## TDoubleLinkedListIterator::operator --

Source/Runtime/Core/Public/Containers/List.h, строка 391 · function

```
TDoubleLinkedListIterator & TDoubleLinkedListIterator::operator --()
```

Границы Ctags · строки 391–396

```
393 Вызывает checkSlow(CurrentNode)
394 Записывает в CurrentNode значение CurrentNode->GetPrevNode()
395 Возвращает *this
```

<a id="sym-1209119"></a>

## TDoubleLinkedListIterator::operator --

Source/Runtime/Core/Public/Containers/List.h, строка 398 · function

```
TDoubleLinkedListIterator TDoubleLinkedListIterator::operator --(int)
```

AST · строки 398–403

```
400 Объявляет — auto Tmp = *this;
401 Операция — --(*this)
402 Возвращает Tmp
```

<a id="sym-1209120"></a>

## TDoubleLinkedListIterator::operator ->

Source/Runtime/Core/Public/Containers/List.h, строка 406 · function

```
ElementType & TDoubleLinkedListIterator::operator ->() const
```

Границы Ctags · строки 406–410

```
408 Вызывает checkSlow(CurrentNode)
409 Возвращает CurrentNode->GetValue()
```

<a id="sym-1209121"></a>

## TDoubleLinkedListIterator::operator *

Source/Runtime/Core/Public/Containers/List.h, строка 412 · function

```
ElementType & TDoubleLinkedListIterator::operator *() const
```

Границы Ctags · строки 412–416

```
414 Вызывает checkSlow(CurrentNode)
415 Возвращает CurrentNode->GetValue()
```

<a id="sym-1209122"></a>

## TDoubleLinkedListIterator::GetNode

Source/Runtime/Core/Public/Containers/List.h, строка 418 · function

```
NodeType * TDoubleLinkedListIterator::GetNode() const
```

AST · строки 418–422

```
420 Вызывает checkSlow(CurrentNode)
421 Возвращает CurrentNode
```

<a id="sym-1209123"></a>

## TDoubleLinkedListIterator::operator ==

Source/Runtime/Core/Public/Containers/List.h, строка 424 · function

```
bool TDoubleLinkedListIterator::operator ==(const TDoubleLinkedListIterator & Rhs) const
```

Результат определяет оператор == для левого операнда CurrentNode и правого операнда Rhs.CurrentNode.

AST · строки 424–424

```
424 Возвращает CurrentNode == Rhs.CurrentNode
```

<a id="sym-1209124"></a>

## TDoubleLinkedListIterator::operator !=

Source/Runtime/Core/Public/Containers/List.h, строка 425 · function

```
bool TDoubleLinkedListIterator::operator !=(const TDoubleLinkedListIterator & Rhs) const
```

Результат определяет оператор != для левого операнда CurrentNode и правого операнда Rhs.CurrentNode.

AST · строки 425–425

```
425 Возвращает CurrentNode != Rhs.CurrentNode
```

<a id="sym-1209125"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::TDoubleLinkedListNode

Source/Runtime/Core/Public/Containers/List.h, строка 447 · function

```
TDoubleLinkedList::TDoubleLinkedListNode::TDoubleLinkedListNode(const ElementType & InValue)
```

AST · строки 447–450

```
448 Инициализирует — : Value(InValue), NextNode(nullptr), PrevNode(nullptr)
449 Пустое тело функции.
```

<a id="sym-1209126"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetValue

Source/Runtime/Core/Public/Containers/List.h, строка 452 · function

```
const ElementType & TDoubleLinkedList::TDoubleLinkedListNode::GetValue() const
```

Границы Ctags · строки 452–455

```
454 Возвращает Value
```

<a id="sym-1209127"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetValue

Source/Runtime/Core/Public/Containers/List.h, строка 457 · function

```
ElementType & TDoubleLinkedList::TDoubleLinkedListNode::GetValue()
```

Границы Ctags · строки 457–460

```
459 Возвращает Value
```

<a id="sym-1209128"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetNextNode

Source/Runtime/Core/Public/Containers/List.h, строка 462 · function

```
TDoubleLinkedListNode * TDoubleLinkedList::TDoubleLinkedListNode::GetNextNode()
```

AST · строки 462–465

```
464 Возвращает NextNode
```

<a id="sym-1209129"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetNextNode

Source/Runtime/Core/Public/Containers/List.h, строка 467 · function

```
const TDoubleLinkedListNode * TDoubleLinkedList::TDoubleLinkedListNode::GetNextNode() const
```

AST · строки 467–470

```
469 Возвращает NextNode
```

<a id="sym-1209130"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetPrevNode

Source/Runtime/Core/Public/Containers/List.h, строка 472 · function

```
TDoubleLinkedListNode * TDoubleLinkedList::TDoubleLinkedListNode::GetPrevNode()
```

AST · строки 472–475

```
474 Возвращает PrevNode
```

<a id="sym-1209131"></a>

## TDoubleLinkedList::TDoubleLinkedListNode::GetPrevNode

Source/Runtime/Core/Public/Containers/List.h, строка 477 · function

```
const TDoubleLinkedListNode * TDoubleLinkedList::TDoubleLinkedListNode::GetPrevNode() const
```

AST · строки 477–480

```
479 Возвращает PrevNode
```

<a id="sym-1209132"></a>

## TDoubleLinkedList::TDoubleLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 495 · function

```
TDoubleLinkedList::TDoubleLinkedList()
```

AST · строки 495–500

```
496 Инициализирует — : HeadNode(nullptr) , TailNode(nullptr) , ListSize(0)
499 Пустое тело функции.
```

<a id="sym-1209133"></a>

## TDoubleLinkedList::~TDoubleLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 503 · function

```
TDoubleLinkedList::~TDoubleLinkedList()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает Empty()
```

<a id="sym-1209134"></a>

## TDoubleLinkedList::TDoubleLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 509 · prototype

```
TDoubleLinkedList::TDoubleLinkedList(const TDoubleLinkedList &)
```

Явное объявление · строки 509–509

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1209135"></a>

## TDoubleLinkedList::operator =

Source/Runtime/Core/Public/Containers/List.h, строка 510 · prototype

```
TDoubleLinkedList & TDoubleLinkedList::operator =(const TDoubleLinkedList &)
```

Явное объявление · строки 510–510

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1209136"></a>

## TDoubleLinkedList::TDoubleLinkedList

Source/Runtime/Core/Public/Containers/List.h, строка 513 · function

```
TDoubleLinkedList::TDoubleLinkedList(TDoubleLinkedList && Other)
```

AST · строки 513–519

```
514 Инициализирует — : TDoubleLinkedList()
516 Вызывает Swap(HeadNode, Other.HeadNode)
517 Вызывает Swap(TailNode, Other.TailNode)
518 Вызывает Swap(ListSize, Other.ListSize)
```

<a id="sym-1209137"></a>

## TDoubleLinkedList::operator =

Source/Runtime/Core/Public/Containers/List.h, строка 521 · function

```
TDoubleLinkedList & TDoubleLinkedList::operator =(TDoubleLinkedList && Other)
```

Границы Ctags · строки 521–527

```
523 Вызывает Swap(HeadNode, Other.HeadNode)
524 Вызывает Swap(TailNode, Other.TailNode)
525 Вызывает Swap(ListSize, Other.ListSize)
526 Возвращает *this
```

<a id="sym-1209138"></a>

## TDoubleLinkedList::AddHead

Source/Runtime/Core/Public/Containers/List.h, строка 538 · function

```
bool TDoubleLinkedList::AddHead(const ElementType & InElement)
```

AST · строки 538–541

```
540 Возвращает AddHead(new TDoubleLinkedListNode(InElement))
```

<a id="sym-1209139"></a>

## TDoubleLinkedList::AddHead

Source/Runtime/Core/Public/Containers/List.h, строка 543 · function

```
bool TDoubleLinkedList::AddHead(TDoubleLinkedListNode * NewNode)
```

AST · строки 543–564

```
545 Если (NewNode == nullptr)
547   Возвращает false
551 Если ( HeadNode != nullptr )
553   Записывает в NewNode->NextNode значение HeadNode
554   Записывает в HeadNode->PrevNode значение NewNode
555   Записывает в HeadNode значение NewNode
557 Иначе
559   Записывает в HeadNode значение TailNode = NewNode
562 Вызывает SetListSize(ListSize + 1)
563 Возвращает true
```

<a id="sym-1209140"></a>

## TDoubleLinkedList::AddTail

Source/Runtime/Core/Public/Containers/List.h, строка 573 · function

```
bool TDoubleLinkedList::AddTail(const ElementType & InElement)
```

AST · строки 573–576

```
575 Возвращает AddTail(new TDoubleLinkedListNode(InElement))
```

<a id="sym-1209141"></a>

## TDoubleLinkedList::AddTail

Source/Runtime/Core/Public/Containers/List.h, строка 578 · function

```
bool TDoubleLinkedList::AddTail(TDoubleLinkedListNode * NewNode)
```

AST · строки 578–598

```
580 Если ( NewNode == nullptr )
582   Возвращает false
585 Если ( TailNode != nullptr )
587   Записывает в TailNode->NextNode значение NewNode
588   Записывает в NewNode->PrevNode значение TailNode
589   Записывает в TailNode значение NewNode
591 Иначе
593   Записывает в HeadNode значение TailNode = NewNode
596 Вызывает SetListSize(ListSize + 1)
597 Возвращает true
```

<a id="sym-1209142"></a>

## TDoubleLinkedList::InsertNode

Source/Runtime/Core/Public/Containers/List.h, строка 609 · function

```
bool TDoubleLinkedList::InsertNode(const ElementType & InElement,TDoubleLinkedListNode * NodeToInsertBefore=nullptr)
```

AST · строки 609–612

```
611 Возвращает InsertNode(new TDoubleLinkedListNode(InElement), NodeToInsertBefore)
```

<a id="sym-1209143"></a>

## TDoubleLinkedList::InsertNode

Source/Runtime/Core/Public/Containers/List.h, строка 614 · function

```
bool TDoubleLinkedList::InsertNode(TDoubleLinkedListNode * NewNode,TDoubleLinkedListNode * NodeToInsertBefore=nullptr)
```

AST · строки 614–634

```
616 Если ( NewNode == nullptr )
618   Возвращает false
621 Если ( NodeToInsertBefore == nullptr || NodeToInsertBefore == HeadNode )
623   Возвращает AddHead(NewNode)
626 Записывает в NewNode->PrevNode значение NodeToInsertBefore->PrevNode
627 Записывает в NewNode->NextNode значение NodeToInsertBefore
629 Записывает в NodeToInsertBefore->PrevNode->NextNode значение NewNode
630 Записывает в NodeToInsertBefore->PrevNode значение NewNode
632 Вызывает SetListSize(ListSize + 1)
633 Возвращает true
```

<a id="sym-1209144"></a>

## TDoubleLinkedList::RemoveNode

Source/Runtime/Core/Public/Containers/List.h, строка 642 · function

```
void TDoubleLinkedList::RemoveNode(const ElementType & InElement)
```

AST · строки 642–646

```
644 Объявляет — TDoubleLinkedListNode* ExistingNode = FindNode(InElement);
645 Вызывает RemoveNode(ExistingNode)
```

<a id="sym-1209145"></a>

## TDoubleLinkedList::RemoveNode

Source/Runtime/Core/Public/Containers/List.h, строка 654 · function

```
void TDoubleLinkedList::RemoveNode(TDoubleLinkedListNode * NodeToRemove,bool bDeleteNode=true)
```

AST · строки 654–702

```
656 Если ( NodeToRemove != nullptr )
659   Если ( Num() == 1 )
661     Вызывает checkSlow(NodeToRemove == HeadNode)
662     Если (bDeleteNode)
664       Вызывает Empty()
666     Иначе
668       Записывает в NodeToRemove->NextNode значение NodeToRemove->PrevNode = nullptr
669       Записывает в HeadNode значение TailNode = nullptr
670       Вызывает SetListSize(0)
672     Завершает вызов без значения
675   Если ( NodeToRemove == HeadNode )
677     Записывает в HeadNode значение HeadNode->NextNode
678     Записывает в HeadNode->PrevNode значение nullptr
681   Иначе
681     Если ( NodeToRemove == TailNode )
683       Записывает в TailNode значение TailNode->PrevNode
684       Записывает в TailNode->NextNode значение nullptr
686     Иначе
688       Записывает в NodeToRemove->NextNode->PrevNode значение NodeToRemove->PrevNode
689       Записывает в NodeToRemove->PrevNode->NextNode значение NodeToRemove->NextNode
692   Если (bDeleteNode)
694     Операция — delete NodeToRemove
696   Иначе
698     Записывает в NodeToRemove->NextNode значение NodeToRemove->PrevNode = nullptr
700   Вызывает SetListSize(ListSize - 1)
```

<a id="sym-1209146"></a>

## TDoubleLinkedList::Empty

Source/Runtime/Core/Public/Containers/List.h, строка 705 · function

```
void TDoubleLinkedList::Empty()
```

AST · строки 705–717

```
707 Объявляет — TDoubleLinkedListNode* Node;
708 Цикл с условием — while ( HeadNode != nullptr )
710   Записывает в Node значение HeadNode->NextNode
711   Операция — delete HeadNode
712   Записывает в HeadNode значение Node
715 Записывает в HeadNode значение TailNode = nullptr
716 Вызывает SetListSize(0)
```

<a id="sym-1209147"></a>

## TDoubleLinkedList::GetHead

Source/Runtime/Core/Public/Containers/List.h, строка 727 · function

```
TDoubleLinkedListNode * TDoubleLinkedList::GetHead() const
```

AST · строки 727–730

```
729 Возвращает HeadNode
```

<a id="sym-1209148"></a>

## TDoubleLinkedList::GetTail

Source/Runtime/Core/Public/Containers/List.h, строка 738 · function

```
TDoubleLinkedListNode * TDoubleLinkedList::GetTail() const
```

AST · строки 738–741

```
740 Возвращает TailNode
```

<a id="sym-1209149"></a>

## TDoubleLinkedList::FindNode

Source/Runtime/Core/Public/Containers/List.h, строка 749 · function

```
TDoubleLinkedListNode * TDoubleLinkedList::FindNode(const ElementType & InElement)
```

AST · строки 749–763

```
751 Объявляет — TDoubleLinkedListNode* Node = HeadNode;
752 Цикл с условием — while ( Node != nullptr )
754   Если ( Node->GetValue() == InElement )
756     Выходит из ближайшего цикла или switch — break;
759   Записывает в Node значение Node->NextNode
762 Возвращает Node
```

<a id="sym-1209150"></a>

## TDoubleLinkedList::Contains

Source/Runtime/Core/Public/Containers/List.h, строка 765 · function

```
bool TDoubleLinkedList::Contains(const ElementType & InElement)
```

AST · строки 765–768

```
767 Возвращает (FindNode(InElement) != nullptr)
```

<a id="sym-1209151"></a>

## TDoubleLinkedList::IsEmpty

Source/Runtime/Core/Public/Containers/List.h, строка 776 · function

```
bool TDoubleLinkedList::IsEmpty() const
```

Результат определяет оператор == для левого операнда ListSize и правого операнда 0.

AST · строки 776–779

```
778 Возвращает ListSize == 0
```

<a id="sym-1209152"></a>

## TDoubleLinkedList::Num

Source/Runtime/Core/Public/Containers/List.h, строка 786 · function

```
int32 TDoubleLinkedList::Num() const
```

AST · строки 786–789

```
788 Возвращает ListSize
```

<a id="sym-1209153"></a>

## TDoubleLinkedList::SetListSize

Source/Runtime/Core/Public/Containers/List.h, строка 799 · function

```
void TDoubleLinkedList::SetListSize(int32 NewListSize)
```

Выполняет присваивание ListSize из NewListSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 799–802

```
801 Записывает в ListSize значение NewListSize
```

<a id="sym-1209154"></a>

## begin

Source/Runtime/Core/Public/Containers/List.h, строка 809 · function

```
TIterator begin(TDoubleLinkedList & List)
```

AST · строки 809–809

```
809 Возвращает TIterator (List.GetHead())
```

<a id="sym-1209155"></a>

## begin

Source/Runtime/Core/Public/Containers/List.h, строка 810 · function

```
TConstIterator begin(const TDoubleLinkedList & List)
```

AST · строки 810–810

```
810 Возвращает TConstIterator(List.GetHead())
```

<a id="sym-1209156"></a>

## end

Source/Runtime/Core/Public/Containers/List.h, строка 811 · function

```
TIterator end(TDoubleLinkedList & List)
```

Границы Ctags · строки 811–811

```
811 Возвращает TIterator (nullptr)
```

<a id="sym-1209157"></a>

## end

Source/Runtime/Core/Public/Containers/List.h, строка 812 · function

```
TConstIterator end(const TDoubleLinkedList & List)
```

Возвращает результат TConstIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 812–812

```
812 Возвращает TConstIterator(nullptr)
```

<a id="sym-1209158"></a>

## TList::TList

Source/Runtime/Core/Public/Containers/List.h, строка 832 · function

```
TList::TList(const ElementType & InElement,TList<ElementType> * InNext=nullptr)
```

AST · строки 832–836

```
834 Записывает в Element значение InElement
835 Записывает в Next значение InNext
```

<a id="sym-1209159"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::TLockFreeFixedSizeAllocator_TLSCacheBase

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 32 · function

```
TLockFreeFixedSizeAllocator_TLSCacheBase::TLockFreeFixedSizeAllocator_TLSCacheBase()
```

AST · строки 32–37

```
34 Операция — static_assert(SIZE >= sizeof(void*) && SIZE % sizeof(void*) == 0, "Blocks in TLockFreeFixedSizeAllocator must be at least the size of a pointer.");
35 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
36 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
```

<a id="sym-1209160"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::~TLockFreeFixedSizeAllocator_TLSCacheBase

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 39 · function

```
TLockFreeFixedSizeAllocator_TLSCacheBase::~TLockFreeFixedSizeAllocator_TLSCacheBase()
```

AST · строки 39–43

```
41 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
42 Записывает в TlsSlot значение FPlatformTLS::InvalidTlsSlot
```

<a id="sym-1209161"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::Allocate

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 51 · function

```
void * TLockFreeFixedSizeAllocator_TLSCacheBase::Allocate()
```

AST · строки 51–92

```
53 Ветка препроцессора — #if USE_NAIVE_TLockFreeFixedSizeAllocator_TLSCacheBase
54   Возвращает FMemory::Malloc(SIZE)
55   Ветка препроцессора — #else
56     Объявляет — FThreadLocalCache& TLS = GetTLS();
58     Если (!TLS.PartialBundle)
60       Если (TLS.FullBundle)
62         Записывает в TLS.PartialBundle значение TLS.FullBundle
63         Записывает в TLS.FullBundle значение nullptr
65       Иначе
67         Записывает в TLS.PartialBundle значение GlobalFreeListBundles.Pop()
68         Если (!TLS.PartialBundle)
70           Записывает в TLS.PartialBundle значение (void**)FMemory::Malloc(SIZE_PER_BUNDLE)
71           Объявляет — void **Next = TLS.PartialBundle;
72           Цикл — for (int32 Index = 0; Index < NUM_PER_BUNDLE - 1; Index++)
74             Объявляет — void* NextNext = (void*)(((uint8*)Next) + SIZE);
75             Записывает в *Next значение NextNext
76             Записывает в Next значение (void**)NextNext
78           Записывает в *Next значение nullptr
79           Вызывает NumFree.Add(NUM_PER_BUNDLE)
82       Записывает в TLS.NumPartial значение NUM_PER_BUNDLE
84     Вызывает NumUsed.Increment()
85     Вызывает NumFree.Decrement()
86     Объявляет — void* Result = (void*)TLS.PartialBundle;
87     Записывает в TLS.PartialBundle значение (void**)*TLS.PartialBundle
88     Операция — TLS.NumPartial--
89     Вызывает check(TLS.NumPartial >= 0 && ((!!TLS.NumPartial) == (!!TLS.PartialBundle)))
90     Возвращает Result
```

<a id="sym-1209162"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::Free

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 100 · function

```
void TLockFreeFixedSizeAllocator_TLSCacheBase::Free(void * Item)
```

AST · строки 100–123

```
102 Ветка препроцессора — #if USE_NAIVE_TLockFreeFixedSizeAllocator_TLSCacheBase
103   Возвращает FMemory::Free(Item)
104   Ветка препроцессора — #else
105     Вызывает NumUsed.Decrement()
106     Вызывает NumFree.Increment()
107     Объявляет — FThreadLocalCache& TLS = GetTLS();
108     Если (TLS.NumPartial >= NUM_PER_BUNDLE)
110       Если (TLS.FullBundle)
112         Вызывает GlobalFreeListBundles.Push(TLS.FullBundle)
115       Записывает в TLS.FullBundle значение TLS.PartialBundle
116       Записывает в TLS.PartialBundle значение nullptr
117       Записывает в TLS.NumPartial значение 0
119     Записывает в *(void**)Item значение (void*)TLS.PartialBundle
120     Записывает в TLS.PartialBundle значение (void**)Item
121     Операция — TLS.NumPartial++
```

<a id="sym-1209163"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::GetNumUsed

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 131 · function

```
const TTrackingCounter & TLockFreeFixedSizeAllocator_TLSCacheBase::GetNumUsed() const
```

Границы Ctags · строки 131–134

```
133 Возвращает NumUsed
```

<a id="sym-1209164"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::GetNumFree

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 142 · function

```
const TTrackingCounter & TLockFreeFixedSizeAllocator_TLSCacheBase::GetNumFree() const
```

Границы Ctags · строки 142–145

```
144 Возвращает NumFree
```

<a id="sym-1209165"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::FThreadLocalCache::FThreadLocalCache

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 156 · function

```
TLockFreeFixedSizeAllocator_TLSCacheBase::FThreadLocalCache::FThreadLocalCache()
```

AST · строки 156–161

```
157 Инициализирует — : FullBundle(nullptr) , PartialBundle(nullptr) , NumPartial(0)
160 Пустое тело функции.
```

<a id="sym-1209166"></a>

## TLockFreeFixedSizeAllocator_TLSCacheBase::GetTLS

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 164 · function

```
FThreadLocalCache & TLockFreeFixedSizeAllocator_TLSCacheBase::GetTLS()
```

Границы Ctags · строки 164–174

```
166 Вызывает checkSlow(FPlatformTLS::IsValidTlsSlot(TlsSlot))
167 Объявляет — FThreadLocalCache* TLS = (FThreadLocalCache*)FPlatformTLS::GetTlsValue(TlsSlot);
168 Если (!TLS)
170   Записывает в TLS значение new FThreadLocalCache()
171   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, TLS)
173 Возвращает *TLS
```

<a id="sym-1209167"></a>

## TLockFreeFixedSizeAllocator::TLockFreeFixedSizeAllocator

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 198 · function

```
TLockFreeFixedSizeAllocator::TLockFreeFixedSizeAllocator()
```

AST · строки 198–201

```
200 Вызывает checkf(!AutoRTFM::IsClosed() || !AutoRTFM::IsOnCurrentTransactionStack(this), TEXT("Not allowed to construct a stack local within a transaction."))
```

<a id="sym-1209168"></a>

## TLockFreeFixedSizeAllocator::~TLockFreeFixedSizeAllocator

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 204 · function

```
TLockFreeFixedSizeAllocator::~TLockFreeFixedSizeAllocator()
```

AST · строки 204–212

```
206 Вызывает AutoRTFM::PopAllOnAbortHandlers(this)
207 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
211 Операция — ;
```

<a id="sym-1209169"></a>

## TLockFreeFixedSizeAllocator::Allocate

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 220 · function

```
void * TLockFreeFixedSizeAllocator::Allocate(int32 Alignment=MIN_ALIGNMENT)
```

AST с фрагментами · строки 220–253

```
222 Объявляет — void* Memory = nullptr;
227 Операция — UE_AUTORTFM_OPEN { NumUsed.Increment()
230 Если (Alignment <= 4096)
233   Записывает в Memory значение FreeList.Pop()
234   Если (Memory)
236     Вызывает NumFree.Decrement()
239 Если (!Memory)
241   Записывает в Memory значение FMemory::Malloc(SIZE, Alignment)
```

<a id="sym-1209170"></a>

## TLockFreeFixedSizeAllocator::Free

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 261 · function

```
void TLockFreeFixedSizeAllocator::Free(void * Item)
```

AST · строки 261–272

```
266 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, Item)
271 Операция — ;
```

<a id="sym-1209171"></a>

## TLockFreeFixedSizeAllocator::Trim

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 277 · function

```
void TLockFreeFixedSizeAllocator::Trim()
```

AST · строки 277–290

```
282 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
289 Операция — ;
```

<a id="sym-1209172"></a>

## TLockFreeFixedSizeAllocator::GetNumUsed

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 298 · function

```
TTrackingCounter::IntegerType TLockFreeFixedSizeAllocator::GetNumUsed() const
```

AST с фрагментами · строки 298–301

```
300 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { return NumUsed.GetValue(); })
```

<a id="sym-1209173"></a>

## TLockFreeFixedSizeAllocator::GetNumFree

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 309 · function

```
TTrackingCounter::IntegerType TLockFreeFixedSizeAllocator::GetNumFree() const
```

AST с фрагментами · строки 309–312

```
311 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { return NumFree.GetValue(); })
```

<a id="sym-1209174"></a>

## TLockFreeFixedSizeAllocator::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 315 · prototype

```
TLockFreeFixedSizeAllocator::UE_NONCOPYABLE(TLockFreeFixedSizeAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1209175"></a>

## TLockFreeClassAllocator::Allocate

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 352 · function

```
void * TLockFreeClassAllocator::Allocate()
```

AST · строки 352–355

```
354 Возвращает TLockFreeFixedSizeAllocator<sizeof(T), TPaddingForCacheContention>::Allocate()
```

<a id="sym-1209176"></a>

## TLockFreeClassAllocator::New

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 363 · function

```
T * TLockFreeClassAllocator::New()
```

AST · строки 363–366

```
365 Возвращает ::new (Allocate()) T()
```

<a id="sym-1209177"></a>

## TLockFreeClassAllocator::Free

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 374 · function

```
void TLockFreeClassAllocator::Free(T * Item)
```

AST · строки 374–378

```
376 Вызывает Item->~T()
377 Вызывает TLockFreeFixedSizeAllocator<sizeof(T), TPaddingForCacheContention>::Free(Item)
```

<a id="sym-1209178"></a>

## TLockFreeClassAllocator_TLSCache::Allocate

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 396 · function

```
void * TLockFreeClassAllocator_TLSCache::Allocate()
```

AST · строки 396–399

```
398 Возвращает TLockFreeFixedSizeAllocator_TLSCache<sizeof(T), TPaddingForCacheContention>::Allocate()
```

<a id="sym-1209179"></a>

## TLockFreeClassAllocator_TLSCache::New

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 407 · function

```
T * TLockFreeClassAllocator_TLSCache::New()
```

AST · строки 407–410

```
409 Возвращает ::new (Allocate()) T()
```

<a id="sym-1209180"></a>

## TLockFreeClassAllocator_TLSCache::Free

Source/Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h, строка 418 · function

```
void TLockFreeClassAllocator_TLSCache::Free(T * Item)
```

AST · строки 418–422

```
420 Вызывает Item->~T()
421 Вызывает TLockFreeFixedSizeAllocator_TLSCache<sizeof(T), TPaddingForCacheContention>::Free(Item)
```

<a id="sym-1209181"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLockFreeList,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1209182"></a>

## DoTestCriticalStall

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 34 · prototype

```
void DoTestCriticalStall()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189267)

<a id="sym-1209183"></a>

## TestCriticalStall

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 37 · function

```
void TestCriticalStall()
```

AST · строки 37–43

```
39 Если (GTestCriticalStalls)
41   Вызывает DoTestCriticalStall()
```

<a id="sym-1209184"></a>

## TestCriticalStall

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 45 · function

```
UE_FORCEINLINE_HINT void TestCriticalStall()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1209185"></a>

## LockFreeTagCounterHasOverflowed

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 50 · prototype

```
void LockFreeTagCounterHasOverflowed()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189268)

<a id="sym-1209186"></a>

## LockFreeLinksExhausted

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 51 · prototype

```
void LockFreeLinksExhausted(uint32 TotalNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189269)

<a id="sym-1209187"></a>

## LockFreeAllocLinks

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 52 · prototype

```
void * LockFreeAllocLinks(SIZE_T AllocSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189271)

<a id="sym-1209188"></a>

## LockFreeFreeLinks

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 53 · prototype

```
void LockFreeFreeLinks(SIZE_T AllocSize,void * Ptr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189272)

<a id="sym-1209189"></a>

## TLockFreeAllocOnceIndexedAllocator::TLockFreeAllocOnceIndexedAllocator

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 67 · function

```
TLockFreeAllocOnceIndexedAllocator::TLockFreeAllocOnceIndexedAllocator()
```

AST · строки 67–74

```
69 Вызывает NextIndex.Increment()
70 Цикл — for (uint32 Index = 0; Index < MaxBlocks; Index++)
72   Записывает в Pages[Index] значение nullptr
```

<a id="sym-1209190"></a>

## TLockFreeAllocOnceIndexedAllocator::Alloc

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 76 · function

```
uint32 TLockFreeAllocOnceIndexedAllocator::Alloc(uint32 Count=1)
```

AST · строки 76–88

```
78 Объявляет — uint32 FirstItem = NextIndex.Add(Count);
79 Если (FirstItem + Count > MaxTotalItems)
81   Вызывает LockFreeLinksExhausted(MaxTotalItems)
83 Цикл — for (uint32 CurrentItem = FirstItem; CurrentItem < FirstItem + Count; CurrentItem++)
85   Операция — ::new (GetRawItem(CurrentItem)) T()
87 Возвращает FirstItem
```

<a id="sym-1209191"></a>

## TLockFreeAllocOnceIndexedAllocator::GetItem

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 89 · function

```
T * TLockFreeAllocOnceIndexedAllocator::GetItem(uint32 Index)
```

AST · строки 89–99

```
91 Если (!Index)
93   Возвращает nullptr
95 Объявляет — uint32 BlockIndex = Index / ItemsPerPage;
96 Объявляет — uint32 SubIndex = Index % ItemsPerPage;
97 Вызывает checkLockFreePointerList(Index < (uint32)NextIndex.GetValue() && Index < MaxTotalItems && BlockIndex < MaxBlocks && Pages[BlockIndex].load(std::memory_order_relaxed))
98 Возвращает Pages[BlockIndex].load(std::memory_order_relaxed) + SubIndex
```

<a id="sym-1209192"></a>

## TLockFreeAllocOnceIndexedAllocator::GetRawItem

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 102 · function

```
void * TLockFreeAllocOnceIndexedAllocator::GetRawItem(uint32 Index)
```

AST · строки 102–125

```
104 Объявляет — uint32 BlockIndex = Index / ItemsPerPage;
105 Объявляет — uint32 SubIndex = Index % ItemsPerPage;
106 Вызывает checkLockFreePointerList(Index && Index < (uint32)NextIndex.GetValue() && Index < MaxTotalItems && BlockIndex < MaxBlocks)
108 Если (!Pages[BlockIndex].load(std::memory_order_relaxed))
110   Объявляет — T* NewBlock = (T*)LockFreeAllocLinks(ItemsPerPage * sizeof(T));
111   Вызывает checkLockFreePointerList(IsAligned(NewBlock, alignof(T)))
112   Объявляет — T* ExpectedValue = nullptr;
113   Если (!Pages[BlockIndex].compare_exchange_strong(ExpectedValue, NewBlock))
116     Вызывает checkLockFreePointerList(Pages[BlockIndex].load(std::memory_order_relaxed) && Pages[BlockIndex].load(std::memory_order_relaxed) != NewBlock)
117     Вызывает LockFreeFreeLinks(ItemsPerPage * sizeof(T), NewBlock)
119   Иначе
121     Вызывает checkLockFreePointerList(Pages[BlockIndex].load(std::memory_order_relaxed))
124 Возвращает (void*)(Pages[BlockIndex].load(std::memory_order_relaxed) + SubIndex)
```

<a id="sym-1209193"></a>

## FIndexedPointer::Init

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 143 · function

```
void FIndexedPointer::Init()
```

AST · строки 143–147

```
145 Операция — static_assert(((MAX_LOCK_FREE_LINKS - 1) & MAX_LOCK_FREE_LINKS) == 0, "MAX_LOCK_FREE_LINKS must be a power of two");
146 Вызывает Ptrs.store(0, std::memory_order_relaxed)
```

<a id="sym-1209194"></a>

## FIndexedPointer::SetAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 148 · function

```
void FIndexedPointer::SetAll(uint32 Ptr,uint64 CounterAndState)
```

AST · строки 148–152

```
150 Вызывает checkLockFreePointerList(Ptr < MAX_LOCK_FREE_LINKS && CounterAndState < (uint64(1) << (64 - MAX_LOCK_FREE_LINKS_AS_BITS)))
151 Вызывает Ptrs.store(uint64(Ptr) | (CounterAndState << MAX_LOCK_FREE_LINKS_AS_BITS), std::memory_order_relaxed)
```

<a id="sym-1209195"></a>

## FIndexedPointer::GetPtr

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 154 · function

```
UE_FORCEINLINE_HINT uint32 FIndexedPointer::GetPtr() const
```

AST · строки 154–157

```
156 Возвращает uint32(Ptrs.load(std::memory_order_relaxed) & (MAX_LOCK_FREE_LINKS - 1))
```

<a id="sym-1209196"></a>

## FIndexedPointer::SetPtr

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 159 · function

```
UE_FORCEINLINE_HINT void FIndexedPointer::SetPtr(uint32 To)
```

AST · строки 159–162

```
161 Вызывает SetAll(To, GetCounterAndState())
```

<a id="sym-1209197"></a>

## FIndexedPointer::GetCounterAndState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 164 · function

```
UE_FORCEINLINE_HINT uint64 FIndexedPointer::GetCounterAndState() const
```

AST · строки 164–167

```
166 Возвращает (Ptrs.load(std::memory_order_relaxed) >> MAX_LOCK_FREE_LINKS_AS_BITS)
```

<a id="sym-1209198"></a>

## FIndexedPointer::SetCounterAndState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 169 · function

```
UE_FORCEINLINE_HINT void FIndexedPointer::SetCounterAndState(uint64 To)
```

AST · строки 169–172

```
171 Вызывает SetAll(GetPtr(), To)
```

<a id="sym-1209199"></a>

## FIndexedPointer::AdvanceCounterAndState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 174 · function

```
void FIndexedPointer::AdvanceCounterAndState(const FIndexedPointer & From,uint64 TABAInc)
```

AST · строки 174–182

```
176 Вызывает SetCounterAndState(From.GetCounterAndState() + TABAInc)
177 Если (UNLIKELY(GetCounterAndState() < From.GetCounterAndState()))
180   Вызывает LockFreeTagCounterHasOverflowed()
```

<a id="sym-1209200"></a>

## FIndexedPointer::GetState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 185 · function

```
UE_FORCEINLINE_HINT uint64 FIndexedPointer::GetState() const
```

AST · строки 185–188

```
187 Возвращает GetCounterAndState() & (TABAInc - 1)
```

<a id="sym-1209201"></a>

## FIndexedPointer::SetState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 191 · function

```
void FIndexedPointer::SetState(uint64 Value)
```

AST · строки 191–195

```
193 Вызывает checkLockFreePointerList(Value < TABAInc)
194 Вызывает SetCounterAndState((GetCounterAndState() & ~(TABAInc - 1)) | Value)
```

<a id="sym-1209202"></a>

## FIndexedPointer::AtomicRead

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 197 · function

```
void FIndexedPointer::AtomicRead(const FIndexedPointer & Other)
```

AST · строки 197–202

```
199 Вызывает checkLockFreePointerList(IsAligned(&Ptrs, 8) && IsAligned(&Other.Ptrs, 8))
200 Вызывает Ptrs.store(Other.Ptrs.load(std::memory_order_acquire), std::memory_order_relaxed)
201 Вызывает TestCriticalStall()
```

<a id="sym-1209203"></a>

## FIndexedPointer::InterlockedCompareExchange

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 204 · function

```
bool FIndexedPointer::InterlockedCompareExchange(const FIndexedPointer & Exchange,const FIndexedPointer & Comparand)
```

AST · строки 204–209

```
206 Вызывает TestCriticalStall()
207 Объявляет — uint64 Expected = Comparand.Ptrs.load(std::memory_order_relaxed);
208 Возвращает Ptrs.compare_exchange_strong(Expected, Exchange.Ptrs.load(std::memory_order_relaxed), std::memory_order_acq_rel, std::memory_order_relaxed)
```

<a id="sym-1209204"></a>

## FIndexedPointer::operator ==

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 211 · function

```
UE_FORCEINLINE_HINT bool FIndexedPointer::operator ==(const FIndexedPointer & Other) const
```

AST · строки 211–214

```
213 Возвращает Ptrs.load(std::memory_order_relaxed) == Other.Ptrs.load(std::memory_order_relaxed)
```

<a id="sym-1209205"></a>

## FIndexedPointer::operator !=

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 215 · function

```
UE_FORCEINLINE_HINT bool FIndexedPointer::operator !=(const FIndexedPointer & Other) const
```

AST · строки 215–218

```
217 Возвращает Ptrs.load(std::memory_order_relaxed) != Other.Ptrs.load(std::memory_order_relaxed)
```

<a id="sym-1209206"></a>

## FLockFreeLinkPolicy::DerefLink

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 244 · function

```
UE_FORCEINLINE_HINT FIndexedLockFreeLink * FLockFreeLinkPolicy::DerefLink(uint32 Ptr)
```

Возвращает результат LinkAllocator.GetItem с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает LinkAllocator.GetItem(Ptr)
```

<a id="sym-1209207"></a>

## FLockFreeLinkPolicy::IndexToLink

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 248 · function

```
UE_FORCEINLINE_HINT FIndexedLockFreeLink * FLockFreeLinkPolicy::IndexToLink(uint32 Index)
```

Возвращает результат LinkAllocator.GetItem с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–251

```
250 Возвращает LinkAllocator.GetItem(Index)
```

<a id="sym-1209208"></a>

## FLockFreeLinkPolicy::IndexToPtr

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 252 · function

```
UE_FORCEINLINE_HINT uint32 FLockFreeLinkPolicy::IndexToPtr(uint32 Index)
```

AST · строки 252–255

```
254 Возвращает Index
```

<a id="sym-1209209"></a>

## FLockFreeLinkPolicy::AllocLockFreeLink

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 257 · prototype

```
uint32 FLockFreeLinkPolicy::AllocLockFreeLink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1209210"></a>

## FLockFreeLinkPolicy::FreeLockFreeLink

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 258 · prototype

```
void FLockFreeLinkPolicy::FreeLockFreeLink(uint32 Item)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 467](symbols-1210.md#sym-1209224) · [строка 482](symbols-1210.md#sym-1209226) · [строка 497](symbols-1210.md#sym-1209227) · [строка 511](symbols-1210.md#sym-1209228)

<a id="sym-1209211"></a>

## FLockFreePointerListLIFORoot::FLockFreePointerListLIFORoot

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 272 · function

```
FLockFreePointerListLIFORoot::FLockFreePointerListLIFORoot()
```

AST · строки 272–279

```
276 Операция — static_assert(MAX_TagBitsValue / TABAInc >= (1 << 23), "risk of ABA problem");
277 Операция — static_assert((TABAInc & (TABAInc - 1)) == 0, "must be power of two");
278 Вызывает Reset()
```

<a id="sym-1209212"></a>

## FLockFreePointerListLIFORoot::Reset

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 281 · function

```
void FLockFreePointerListLIFORoot::Reset()
```

Передаёт управление Head.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает Head.Init()
```

<a id="sym-1209213"></a>

## FLockFreePointerListLIFORoot::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 286 · function

```
void FLockFreePointerListLIFORoot::Push(TLinkPtr Item)
```

AST · строки 286–301

```
288 Цикл с условием — while (true)
290   Объявляет — TDoublePtr LocalHead;
291   Вызывает LocalHead.AtomicRead(Head)
292   Объявляет — TDoublePtr NewHead;
293   Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
294   Вызывает NewHead.SetPtr(Item)
295   Вызывает FLockFreeLinkPolicy::DerefLink(Item)->SingleNext.store(LocalHead.GetPtr(), std::memory_order_relaxed)
296   Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
298     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1209214"></a>

## FLockFreePointerListLIFORoot::PushIf

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 303 · function

```
bool FLockFreePointerListLIFORoot::PushIf(TFunctionRef<TLinkPtr (uint64)> AllocateIfOkToPush)
```

AST · строки 303–327

```
305 Операция — static_assert(TABAInc > 1, "method should not be used for lists without state");
306 Цикл с условием — while (true)
308   Объявляет — TDoublePtr LocalHead;
309   Вызывает LocalHead.AtomicRead(Head)
310   Объявляет — uint64 LocalState = LocalHead.GetState<TABAInc>();
311   Объявляет — TLinkPtr Item = AllocateIfOkToPush(LocalState);
312   Если (!Item)
314     Возвращает false
317   Объявляет — TDoublePtr NewHead;
318   Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
319   Вызывает FLockFreeLinkPolicy::DerefLink(Item)->SingleNext.store(LocalHead.GetPtr(), std::memory_order_relaxed)
320   Вызывает NewHead.SetPtr(Item)
321   Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
323     Выходит из ближайшего цикла или switch — break;
326 Возвращает true
```

<a id="sym-1209215"></a>

## FLockFreePointerListLIFORoot::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 330 · function

```
TLinkPtr FLockFreePointerListLIFORoot::Pop()
```

AST · строки 330–353

```
332 Объявляет — TLinkPtr Item = 0;
333 Цикл с условием — while (true)
335   Объявляет — TDoublePtr LocalHead;
336   Вызывает LocalHead.AtomicRead(Head)
337   Записывает в Item значение LocalHead.GetPtr()
338   Если (!Item)
340     Выходит из ближайшего цикла или switch — break;
342   Объявляет — TDoublePtr NewHead;
343   Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
344   Объявляет — TLink* ItemP = FLockFreeLinkPolicy::DerefLink(Item);
345   Вызывает NewHead.SetPtr(ItemP->SingleNext.load(std::memory_order_relaxed))
346   Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
348     Вызывает ItemP->SingleNext.store(0, std::memory_order_relaxed)
349     Выходит из ближайшего цикла или switch — break;
352 Возвращает Item
```

<a id="sym-1209216"></a>

## FLockFreePointerListLIFORoot::PopAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 355 · function

```
TLinkPtr FLockFreePointerListLIFORoot::PopAll()
```

AST · строки 355–376

```
357 Объявляет — TLinkPtr Item = 0;
358 Цикл с условием — while (true)
360   Объявляет — TDoublePtr LocalHead;
361   Вызывает LocalHead.AtomicRead(Head)
362   Записывает в Item значение LocalHead.GetPtr()
363   Если (!Item)
365     Выходит из ближайшего цикла или switch — break;
367   Объявляет — TDoublePtr NewHead;
368   Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
369   Вызывает NewHead.SetPtr(0)
370   Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
372     Выходит из ближайшего цикла или switch — break;
375 Возвращает Item
```

<a id="sym-1209217"></a>

## FLockFreePointerListLIFORoot::PopAllAndChangeState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 378 · function

```
TLinkPtr FLockFreePointerListLIFORoot::PopAllAndChangeState(TFunctionRef<uint64 (uint64)> StateChange)
```

AST · строки 378–397

```
380 Операция — static_assert(TABAInc > 1, "method should not be used for lists without state");
381 Объявляет — TLinkPtr Item = 0;
382 Цикл с условием — while (true)
384   Объявляет — TDoublePtr LocalHead;
385   Вызывает LocalHead.AtomicRead(Head)
386   Записывает в Item значение LocalHead.GetPtr()
387   Объявляет — TDoublePtr NewHead;
388   Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
389   Вызывает NewHead.SetState<TABAInc>(StateChange(LocalHead.GetState<TABAInc>()))
390   Вызывает NewHead.SetPtr(0)
391   Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
393     Выходит из ближайшего цикла или switch — break;
396 Возвращает Item
```

<a id="sym-1209218"></a>

## FLockFreePointerListLIFORoot::IsEmpty

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 399 · function

```
UE_FORCEINLINE_HINT bool FLockFreePointerListLIFORoot::IsEmpty() const
```

AST · строки 399–402

```
401 Возвращает !Head.GetPtr()
```

<a id="sym-1209219"></a>

## FLockFreePointerListLIFORoot::GetState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 404 · function

```
uint64 FLockFreePointerListLIFORoot::GetState() const
```

AST · строки 404–409

```
406 Объявляет — TDoublePtr LocalHead;
407 Вызывает LocalHead.AtomicRead(Head)
408 Возвращает LocalHead.GetState<TABAInc>()
```

<a id="sym-1209220"></a>

## FLockFreePointerListLIFOBase::FLockFreePointerListLIFOBase

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 425 · prototype

```
FLockFreePointerListLIFOBase::FLockFreePointerListLIFOBase()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209221"></a>

## FLockFreePointerListLIFOBase::~FLockFreePointerListLIFOBase

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 427 · function

```
FLockFreePointerListLIFOBase::~FLockFreePointerListLIFOBase()
```

AST · строки 427–430

```
429 Цикл с условием — while (Pop())
429 Операция — ;
```

<a id="sym-1209222"></a>

## FLockFreePointerListLIFOBase::Reset

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 432 · function

```
void FLockFreePointerListLIFOBase::Reset()
```

AST · строки 432–436

```
434 Цикл с условием — while (Pop())
434 Операция — ;
435 Вызывает RootList.Reset()
```

<a id="sym-1209223"></a>

## FLockFreePointerListLIFOBase::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 438 · function

```
void FLockFreePointerListLIFOBase::Push(T * InPayload)
```

AST · строки 438–443

```
440 Объявляет — TLinkPtr Item = FLockFreeLinkPolicy::AllocLockFreeLink();
441 Вызывает FLockFreeLinkPolicy::DerefLink(Item)->Payload.store(InPayload, std::memory_order_relaxed)
442 Вызывает RootList.Push(Item)
```

<a id="sym-1209224"></a>

## FLockFreePointerListLIFOBase::PushIf

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 445 · function

```
bool FLockFreePointerListLIFOBase::PushIf(T * InPayload,TFunctionRef<bool (uint64)> OkToPush)
```

AST · строки 445–472

```
447 Объявляет — TLinkPtr Item = 0;
449 Объявляет — auto AllocateIfOkToPush = [&OkToPush, InPayload, &Item](uint64 State)->TLinkPtr { if (OkToPush(State)) { if (!Item) { Item = FLockFreeLinkPolicy::AllocLockFreeLink(); FLockFreeLinkPolicy::DerefLink(Item)->Payload.store(InPayload, std::memory_order_relaxed); } return Item; } return 0; };
462 Если (!RootList.PushIf(AllocateIfOkToPush))
464   Если (Item)
467     Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Item)
469   Возвращает false
471 Возвращает true
```

<a id="sym-1209225"></a>

## FLockFreePointerListLIFOBase::PushIf::__anon8ffffb800302

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 450 · function

```
TLinkPtr FLockFreePointerListLIFOBase::PushIf::__anon8ffffb800302(uint64 State)
```

Лямбда AST · строки 450–461

```
449 Захват лямбды — [&OkToPush, InPayload, &Item]
451 Если (OkToPush(State))
453   Если (!Item)
455     Записывает в Item значение FLockFreeLinkPolicy::AllocLockFreeLink()
456     Вызывает FLockFreeLinkPolicy::DerefLink(Item)->Payload.store(InPayload, std::memory_order_relaxed)
458   Возвращает Item
460 Возвращает 0
```

<a id="sym-1209226"></a>

## FLockFreePointerListLIFOBase::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 475 · function

```
T * FLockFreePointerListLIFOBase::Pop()
```

AST · строки 475–485

```
477 Объявляет — TLinkPtr Item = RootList.Pop();
478 Объявляет — T* Result = nullptr;
479 Если (Item)
481   Записывает в Result значение (T*)FLockFreeLinkPolicy::DerefLink(Item)->Payload.load(std::memory_order_relaxed)
482   Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Item)
484 Возвращает Result
```

<a id="sym-1209227"></a>

## FLockFreePointerListLIFOBase::PopAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 488 · function

```
void FLockFreePointerListLIFOBase::PopAll(ContainerType & OutContainer)
```

AST · строки 488–499

```
490 Объявляет — TLinkPtr Links = RootList.PopAll();
491 Цикл с условием — while (Links)
493   Объявляет — TLink* LinksP = FLockFreeLinkPolicy::DerefLink(Links);
494   Вызывает OutContainer.Add((T*)LinksP->Payload.load(std::memory_order_relaxed))
495   Объявляет — TLinkPtr Del = Links;
496   Записывает в Links значение LinksP->SingleNext.load(std::memory_order_relaxed)
497   Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Del)
```

<a id="sym-1209228"></a>

## FLockFreePointerListLIFOBase::PopAllAndApply

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 502 · function

```
void FLockFreePointerListLIFOBase::PopAllAndApply(FunctorType InFunctor)
```

AST · строки 502–513

```
504 Объявляет — TLinkPtr Links = RootList.PopAll();
505 Цикл с условием — while (Links)
507   Объявляет — TLink* LinksP = FLockFreeLinkPolicy::DerefLink(Links);
508   Вызывает InFunctor((T*)LinksP->Payload.load(std::memory_order_relaxed))
509   Объявляет — TLinkPtr Del = Links;
510   Записывает в Links значение LinksP->SingleNext.load(std::memory_order_relaxed)
511   Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Del)
```

<a id="sym-1209229"></a>

## FLockFreePointerListLIFOBase::PopAllAndChangeState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 516 · function

```
void FLockFreePointerListLIFOBase::PopAllAndChangeState(ContainerType & OutContainer,TFunctionRef<uint64 (uint64)> StateChange)
```

AST · строки 516–527

```
518 Объявляет — TLinkPtr Links = RootList.PopAllAndChangeState(StateChange);
519 Цикл с условием — while (Links)
521   Объявляет — TLink* LinksP = FLockFreeLinkPolicy::DerefLink(Links);
522   Вызывает OutContainer.Add((T*)LinksP->Payload.load(std::memory_order_relaxed))
523   Объявляет — TLinkPtr Del = Links;
524   Записывает в Links значение LinksP->SingleNext.load(std::memory_order_relaxed)
525   Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Del)
```

<a id="sym-1209230"></a>

## FLockFreePointerListLIFOBase::IsEmpty

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 529 · function

```
UE_FORCEINLINE_HINT bool FLockFreePointerListLIFOBase::IsEmpty() const
```

Возвращает результат RootList.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает RootList.IsEmpty()
```

<a id="sym-1209231"></a>

## FLockFreePointerListLIFOBase::GetState

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 534 · function

```
UE_FORCEINLINE_HINT uint64 FLockFreePointerListLIFOBase::GetState() const
```

Возвращает результат RootList.GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает RootList.GetState()
```

<a id="sym-1209232"></a>

## FLockFreePointerFIFOBase::FLockFreePointerFIFOBase

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 554 · function

```
FLockFreePointerFIFOBase::FLockFreePointerFIFOBase()
```

AST · строки 554–566

```
558 Операция — static_assert(TABAInc <= 65536, "risk of ABA problem");
559 Операция — static_assert((TABAInc & (TABAInc - 1)) == 0, "must be power of two");
561 Вызывает Head.Init()
562 Вызывает Tail.Init()
563 Объявляет — TLinkPtr Stub = FLockFreeLinkPolicy::AllocLockFreeLink();
564 Вызывает Head.SetPtr(Stub)
565 Вызывает Tail.SetPtr(Stub)
```

<a id="sym-1209233"></a>

## FLockFreePointerFIFOBase::~FLockFreePointerFIFOBase

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 568 · function

```
FLockFreePointerFIFOBase::~FLockFreePointerFIFOBase()
```

AST · строки 568–572

```
570 Цикл с условием — while (Pop())
570 Операция — ;
571 Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(Head.GetPtr())
```

<a id="sym-1209234"></a>

## FLockFreePointerFIFOBase::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 574 · function

```
void FLockFreePointerFIFOBase::Push(T * InPayload)
```

AST · строки 574–617

```
576 Объявляет — TLinkPtr Item = FLockFreeLinkPolicy::AllocLockFreeLink();
577 Вызывает FLockFreeLinkPolicy::DerefLink(Item)->Payload.store(InPayload, std::memory_order_relaxed)
578 Объявляет — TDoublePtr LocalTail;
579 Цикл с условием — while (true)
581   Вызывает LocalTail.AtomicRead(Tail)
582   Объявляет — TLink* LocalTailP = FLockFreeLinkPolicy::DerefLink(LocalTail.GetPtr());
583   Объявляет — TDoublePtr LocalNext;
584   Вызывает LocalNext.AtomicRead(LocalTailP->DoubleNext)
585   Объявляет — TDoublePtr TestLocalTail;
586   Вызывает TestLocalTail.AtomicRead(Tail)
587   Если (TestLocalTail == LocalTail)
589     Если (LocalNext.GetPtr())
591       Вызывает TestCriticalStall()
592       Объявляет — TDoublePtr NewTail;
593       Вызывает NewTail.AdvanceCounterAndState(LocalTail, TABAInc)
594       Вызывает NewTail.SetPtr(LocalNext.GetPtr())
595       Вызывает Tail.InterlockedCompareExchange(NewTail, LocalTail)
597     Иначе
599       Вызывает TestCriticalStall()
600       Объявляет — TDoublePtr NewNext;
601       Вызывает NewNext.AdvanceCounterAndState(LocalNext, TABAInc)
602       Вызывает NewNext.SetPtr(Item)
603       Если (LocalTailP->DoubleNext.InterlockedCompareExchange(NewNext, LocalNext))
605         Выходит из ближайшего цикла или switch — break;
611 Вызывает TestCriticalStall()
612 Объявляет — TDoublePtr NewTail;
613 Вызывает NewTail.AdvanceCounterAndState(LocalTail, TABAInc)
614 Вызывает NewTail.SetPtr(Item)
615 Вызывает Tail.InterlockedCompareExchange(NewTail, LocalTail)
```

<a id="sym-1209235"></a>

## FLockFreePointerFIFOBase::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 619 · function

```
T * FLockFreePointerFIFOBase::Pop()
```

AST · строки 619–662

```
621 Объявляет — T* Result = nullptr;
622 Объявляет — TDoublePtr LocalHead;
623 Цикл с условием — while (true)
625   Вызывает LocalHead.AtomicRead(Head)
626   Объявляет — TDoublePtr LocalTail;
627   Вызывает LocalTail.AtomicRead(Tail)
628   Объявляет — TDoublePtr LocalNext;
629   Вызывает LocalNext.AtomicRead(FLockFreeLinkPolicy::DerefLink(LocalHead.GetPtr())->DoubleNext)
630   Объявляет — TDoublePtr LocalHeadTest;
631   Вызывает LocalHeadTest.AtomicRead(Head)
632   Если (LocalHead == LocalHeadTest)
634     Если (LocalHead.GetPtr() == LocalTail.GetPtr())
636       Если (!LocalNext.GetPtr())
638         Возвращает nullptr
640       Вызывает TestCriticalStall()
641       Объявляет — TDoublePtr NewTail;
642       Вызывает NewTail.AdvanceCounterAndState(LocalTail, TABAInc)
643       Вызывает NewTail.SetPtr(LocalNext.GetPtr())
644       Вызывает Tail.InterlockedCompareExchange(NewTail, LocalTail)
646     Иначе
648       Вызывает TestCriticalStall()
649       Записывает в Result значение (T*)FLockFreeLinkPolicy::DerefLink(LocalNext.GetPtr())->Payload.load(std::memory_order_relaxed)
650       Объявляет — TDoublePtr NewHead;
651       Вызывает NewHead.AdvanceCounterAndState(LocalHead, TABAInc)
652       Вызывает NewHead.SetPtr(LocalNext.GetPtr())
653       Если (Head.InterlockedCompareExchange(NewHead, LocalHead))
655         Выходит из ближайшего цикла или switch — break;
660 Вызывает FLockFreeLinkPolicy::FreeLockFreeLink(LocalHead.GetPtr())
661 Возвращает Result
```

<a id="sym-1209236"></a>

## FLockFreePointerFIFOBase::PopAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 665 · function

```
void FLockFreePointerFIFOBase::PopAll(ContainerType & OutContainer)
```

AST · строки 665–671

```
667 Цикл с условием — while (T* Item = Pop())
669   Вызывает OutContainer.Add(Item)
```

<a id="sym-1209237"></a>

## FLockFreePointerFIFOBase::IsEmpty

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 674 · function

```
bool FLockFreePointerFIFOBase::IsEmpty() const
```

AST · строки 674–681

```
676 Объявляет — TDoublePtr LocalHead;
677 Вызывает LocalHead.AtomicRead(Head)
678 Объявляет — TDoublePtr LocalNext;
679 Вызывает LocalNext.AtomicRead(FLockFreeLinkPolicy::DerefLink(LocalHead.GetPtr())->DoubleNext)
680 Возвращает !LocalNext.GetPtr()
```

<a id="sym-1209238"></a>

## FStallingTaskQueue::FStallingTaskQueue

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 698 · function

```
FStallingTaskQueue::FStallingTaskQueue()
```

Передаёт управление MasterState.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает MasterState.Init()
```

<a id="sym-1209239"></a>

## FStallingTaskQueue::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 702 · function

```
int32 FStallingTaskQueue::Push(T * InPayload,uint32 Priority)
```

AST · строки 702–753

```
704 Вызывает checkLockFreePointerList(Priority < NumPriorities)
705 Объявляет — TDoublePtr LocalMasterState;
706 Вызывает LocalMasterState.AtomicRead(MasterState)
707 Вызывает PriorityQueues[Priority].Push(InPayload)
708 Объявляет — TDoublePtr NewMasterState;
709 Вызывает NewMasterState.AdvanceCounterAndState(LocalMasterState, 1)
710 Объявляет — int32 ThreadToWake = FindThreadToWake(LocalMasterState.GetPtr());
711 Если (ThreadToWake >= 0)
713   Вызывает NewMasterState.SetPtr(TurnOffBit(LocalMasterState.GetPtr(), ThreadToWake))
715 Иначе
717   Вызывает NewMasterState.SetPtr(LocalMasterState.GetPtr())
719 Цикл с условием — while (!MasterState.InterlockedCompareExchange(NewMasterState, LocalMasterState))
721   Вызывает LocalMasterState.AtomicRead(MasterState)
722   Вызывает NewMasterState.AdvanceCounterAndState(LocalMasterState, 1)
723   Записывает в ThreadToWake значение FindThreadToWake(LocalMasterState.GetPtr())
724   Ветка препроцессора — #if 0
730     Если (ThreadToWake >= 0)
732       Объявляет — bool bAny = false;
733       Цикл — for (int32 Index = 0; !bAny && Index < NumPriorities; Index++)
735         Записывает в bAny значение !PriorityQueues[Index].IsEmpty()
737       Если (!bAny)
739         Записывает в ThreadToWake значение -1
743   Если (ThreadToWake >= 0)
745     Вызывает NewMasterState.SetPtr(TurnOffBit(LocalMasterState.GetPtr(), ThreadToWake))
747   Иначе
749     Вызывает NewMasterState.SetPtr(LocalMasterState.GetPtr())
752 Возвращает ThreadToWake
```

<a id="sym-1209240"></a>

## FStallingTaskQueue::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 755 · function

```
T * FStallingTaskQueue::Pop(int32 MyThread,bool bAllowStall)
```

AST · строки 755–798

```
757 Вызывает check(MyThread >= 0 && MyThread < FLockFreeLinkPolicy::MAX_BITS_IN_TLinkPtr)
759 Цикл с условием — while (true)
761   Объявляет — TDoublePtr LocalMasterState;
762   Вызывает LocalMasterState.AtomicRead(MasterState)
764   Цикл — for (int32 Index = 0; Index < NumPriorities; Index++)
766     Объявляет — T *Result = PriorityQueues[Index].Pop();
767     Если (Result)
769       Цикл с условием — while (true)
771         Объявляет — TDoublePtr NewMasterState;
772         Вызывает NewMasterState.AdvanceCounterAndState(LocalMasterState, 1)
773         Вызывает NewMasterState.SetPtr(LocalMasterState.GetPtr())
774         Если (MasterState.InterlockedCompareExchange(NewMasterState, LocalMasterState))
776           Возвращает Result
778         Вызывает LocalMasterState.AtomicRead(MasterState)
779         Вызывает checkLockFreePointerList(!TestBit(LocalMasterState.GetPtr(), MyThread) || !FPlatformProcess::SupportsMultithreading())
783   Если (!bAllowStall)
785     Выходит из ближайшего цикла или switch — break;
788   Объявляет — TDoublePtr NewMasterState;
789   Вызывает NewMasterState.AdvanceCounterAndState(LocalMasterState, 1)
790   Вызывает NewMasterState.SetPtr(TurnOnBit(LocalMasterState.GetPtr(), MyThread))
791   Если (MasterState.InterlockedCompareExchange(NewMasterState, LocalMasterState))
793     Выходит из ближайшего цикла или switch — break;
797 Возвращает nullptr
```

<a id="sym-1209241"></a>

## FStallingTaskQueue::FindThreadToWake

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 802 · function

```
int32 FStallingTaskQueue::FindThreadToWake(TLinkPtr Ptr)
```

AST · строки 802–816

```
804 Объявляет — int32 Result = -1;
805 Объявляет — UPTRINT Test = UPTRINT(Ptr);
806 Если (Test)
808   Записывает в Result значение 0
809   Цикл с условием — while (!(Test & 1))
811     Обновляет Test операцией >>= с 1
812     Операция — Result++
815 Возвращает Result
```

<a id="sym-1209242"></a>

## FStallingTaskQueue::TurnOffBit

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 818 · function

```
TLinkPtr FStallingTaskQueue::TurnOffBit(TLinkPtr Ptr,int32 BitToTurnOff)
```

AST · строки 818–821

```
820 Возвращает (TLinkPtr)(UPTRINT(Ptr) & ~(UPTRINT(1) << BitToTurnOff))
```

<a id="sym-1209243"></a>

## FStallingTaskQueue::TurnOnBit

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 823 · function

```
TLinkPtr FStallingTaskQueue::TurnOnBit(TLinkPtr Ptr,int32 BitToTurnOn)
```

AST · строки 823–826

```
825 Возвращает (TLinkPtr)(UPTRINT(Ptr) | (UPTRINT(1) << BitToTurnOn))
```

<a id="sym-1209244"></a>

## FStallingTaskQueue::TestBit

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 828 · function

```
bool FStallingTaskQueue::TestBit(TLinkPtr Ptr,int32 BitToTest)
```

AST · строки 828–831

```
830 Возвращает !!(UPTRINT(Ptr) & (UPTRINT(1) << BitToTest))
```

<a id="sym-1209245"></a>

## TLockFreePointerListLIFOPad::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 851 · function

```
void TLockFreePointerListLIFOPad::Push(T * NewItem)
```

AST · строки 851–854

```
853 Вызывает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention>::Push(NewItem)
```

<a id="sym-1209246"></a>

## TLockFreePointerListLIFOPad::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 860 · function

```
T * TLockFreePointerListLIFOPad::Pop()
```

AST · строки 860–863

```
862 Возвращает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention>::Pop()
```

<a id="sym-1209247"></a>

## TLockFreePointerListLIFOPad::PopAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 871 · function

```
void TLockFreePointerListLIFOPad::PopAll(ContainerType & Output)
```

AST · строки 871–874

```
873 Вызывает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention>::PopAll(Output)
```

<a id="sym-1209248"></a>

## TLockFreePointerListLIFOPad::PopAllAndApply

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 880 · function

```
void TLockFreePointerListLIFOPad::PopAllAndApply(FunctorType InFunctor)
```

AST · строки 880–883

```
882 Вызывает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention>::PopAllAndApply(InFunctor)
```

<a id="sym-1209249"></a>

## TLockFreePointerListLIFOPad::IsEmpty

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 892 · function

```
UE_FORCEINLINE_HINT bool TLockFreePointerListLIFOPad::IsEmpty() const
```

AST · строки 892–895

```
894 Возвращает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention>::IsEmpty()
```

<a id="sym-1209250"></a>

## TLockFreePointerListFIFO::Push

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 920 · function

```
void TLockFreePointerListFIFO::Push(T * NewItem)
```

AST · строки 920–923

```
922 Вызывает FLockFreePointerFIFOBase<T, TPaddingForCacheContention>::Push(NewItem)
```

<a id="sym-1209251"></a>

## TLockFreePointerListFIFO::Pop

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 929 · function

```
T * TLockFreePointerListFIFO::Pop()
```

AST · строки 929–932

```
931 Возвращает FLockFreePointerFIFOBase<T, TPaddingForCacheContention>::Pop()
```

<a id="sym-1209252"></a>

## TLockFreePointerListFIFO::PopAll

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 940 · function

```
void TLockFreePointerListFIFO::PopAll(ContainerType & Output)
```

AST · строки 940–943

```
942 Вызывает FLockFreePointerFIFOBase<T, TPaddingForCacheContention>::PopAll(Output)
```

<a id="sym-1209253"></a>

## TLockFreePointerListFIFO::IsEmpty

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 952 · function

```
UE_FORCEINLINE_HINT bool TLockFreePointerListFIFO::IsEmpty() const
```

AST · строки 952–955

```
954 Возвращает FLockFreePointerFIFOBase<T, TPaddingForCacheContention>::IsEmpty()
```

<a id="sym-1209254"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::Reset

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 967 · function

```
void TClosableLockFreePointerListUnorderedSingleConsumer::Reset()
```

AST · строки 967–970

```
969 Вызывает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention, 2>::Reset()
```

<a id="sym-1209255"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::PushIfNotClosed

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 978 · function

```
bool TClosableLockFreePointerListUnorderedSingleConsumer::PushIfNotClosed(T * NewItem)
```

AST · строки 978–981

```
980 Возвращает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention, 2>::PushIf(NewItem, [](uint64 State)->bool {return !(State & 1); })
```

<a id="sym-1209256"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::PushIfNotClosed::__anon8ffffb800402

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 980 · function

```
bool TClosableLockFreePointerListUnorderedSingleConsumer::PushIfNotClosed::__anon8ffffb800402(uint64 State)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — []
980 Возвращает !(State & 1)
```

<a id="sym-1209257"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::PopAllAndClose

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 989 · function

```
void TClosableLockFreePointerListUnorderedSingleConsumer::PopAllAndClose(ContainerType & Output)
```

AST · строки 989–997

```
991 Объявляет — auto CheckOpenAndClose = [](uint64 State) -> uint64 { checkLockFreePointerList(!(State & 1)); return State | 1; };
996 Вызывает FLockFreePointerListLIFOBase<T, TPaddingForCacheContention, 2>::PopAllAndChangeState(Output, CheckOpenAndClose)
```

<a id="sym-1209258"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::PopAllAndClose::__anon8ffffb800502

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 992 · function

```
uint64 TClosableLockFreePointerListUnorderedSingleConsumer::PopAllAndClose::__anon8ffffb800502(uint64 State)
```

Лямбда AST · строки 992–995

```
991 Захват лямбды — []
993 Вызывает checkLockFreePointerList(!(State & 1))
994 Возвращает State | 1
```

<a id="sym-1209259"></a>

## TClosableLockFreePointerListUnorderedSingleConsumer::IsClosed

Source/Runtime/Core/Public/Containers/LockFreeList.h, строка 1004 · function

```
bool TClosableLockFreePointerListUnorderedSingleConsumer::IsClosed() const
```

AST · строки 1004–1007

```
1006 Возвращает !!(FLockFreePointerListLIFOBase<T, TPaddingForCacheContention, 2>::GetState() & 1)
```

<a id="sym-1209260"></a>

## DefaultKeyComparer::Matches

Source/Runtime/Core/Public/Containers/LruCache.h, строка 19 · function

```
UE_FORCEINLINE_HINT bool DefaultKeyComparer::Matches(KeyType A,KeyType B)
```

AST · строки 19–22

```
21 Возвращает (A == B)
```

<a id="sym-1209261"></a>

## DefaultKeyComparer::GetKeyHash

Source/Runtime/Core/Public/Containers/LruCache.h, строка 25 · function

```
UE_FORCEINLINE_HINT uint32 DefaultKeyComparer::GetKeyHash(KeyType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetTypeHash(Key)
```

<a id="sym-1209262"></a>

## TLruCache::FCacheEntry::FCacheEntry

Source/Runtime/Core/Public/Containers/LruCache.h, строка 63 · function

```
TLruCache::FCacheEntry::FCacheEntry(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 63–69

```
64 Инициализирует — : Key(InKey) , LessRecent(nullptr) , MoreRecent(nullptr) , Value(InValue)
68 Пустое тело функции.
```

<a id="sym-1209263"></a>

## TLruCache::FCacheEntry::FCacheEntry

Source/Runtime/Core/Public/Containers/LruCache.h, строка 76 · function

```
TLruCache::FCacheEntry::FCacheEntry(const KeyType & InKey)
```

AST · строки 76–81

```
77 Инициализирует — : Key(InKey) , LessRecent(nullptr) , MoreRecent(nullptr)
80 Пустое тело функции.
```

<a id="sym-1209264"></a>

## TLruCache::FCacheEntry::LinkBefore

Source/Runtime/Core/Public/Containers/LruCache.h, строка 85 · function

```
void TLruCache::FCacheEntry::LinkBefore(FCacheEntry * Other)
```

AST · строки 85–93

```
87 Записывает в LessRecent значение Other
89 Если (Other != nullptr)
91   Записывает в Other->MoreRecent значение this
```

<a id="sym-1209265"></a>

## TLruCache::FCacheEntry::Unlink

Source/Runtime/Core/Public/Containers/LruCache.h, строка 96 · function

```
void TLruCache::FCacheEntry::Unlink()
```

AST · строки 96–110

```
98 Если (LessRecent != nullptr)
100   Записывает в LessRecent->MoreRecent значение MoreRecent
103 Если (MoreRecent != nullptr)
105   Записывает в MoreRecent->LessRecent значение LessRecent
108 Записывает в LessRecent значение nullptr
109 Записывает в MoreRecent значение nullptr
```

<a id="sym-1209266"></a>

## TLruCache::FKeyFuncs::GetSetKey

Source/Runtime/Core/Public/Containers/LruCache.h, строка 116 · function

```
UE_FORCEINLINE_HINT const KeyType & TLruCache::FKeyFuncs::GetSetKey(const FCacheEntry * Entry)
```

Границы Ctags · строки 116–119

```
118 Возвращает Entry->Key
```

<a id="sym-1209267"></a>

## TLruCache::FKeyFuncs::Matches

Source/Runtime/Core/Public/Containers/LruCache.h, строка 121 · function

```
UE_FORCEINLINE_HINT bool TLruCache::FKeyFuncs::Matches(KeyType A,KeyType B)
```

Возвращает результат KeyComp::Matches с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает KeyComp::Matches(A, B)
```

<a id="sym-1209268"></a>

## TLruCache::FKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Containers/LruCache.h, строка 126 · function

```
UE_FORCEINLINE_HINT uint32 TLruCache::FKeyFuncs::GetKeyHash(KeyType Key)
```

Возвращает результат KeyComp::GetKeyHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает KeyComp::GetKeyHash(Key)
```

<a id="sym-1209269"></a>

## TLruCache::TLruCache

Source/Runtime/Core/Public/Containers/LruCache.h, строка 135 · function

```
TLruCache::TLruCache()
```

AST · строки 135–140

```
136 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(0)
139 Пустое тело функции.
```

<a id="sym-1209270"></a>

## TLruCache::TLruCache

Source/Runtime/Core/Public/Containers/LruCache.h, строка 147 · function

```
TLruCache::TLruCache(int32 InMaxNumElements)
```

AST · строки 147–153

```
148 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , MaxNumElements(InMaxNumElements)
152 Вызывает Empty(InMaxNumElements)
```

<a id="sym-1209271"></a>

## TLruCache::TLruCache

Source/Runtime/Core/Public/Containers/LruCache.h, строка 155 · function

```
TLruCache::TLruCache(const TLruCache & Other)
```

AST · строки 155–158

```
157 Записывает в *this значение Other
```

<a id="sym-1209272"></a>

## TLruCache::operator =

Source/Runtime/Core/Public/Containers/LruCache.h, строка 160 · function

```
TLruCache & TLruCache::operator =(const TLruCache & Other)
```

Границы Ctags · строки 160–173

```
162 Вызывает Empty(Other.MaxNumElements)
165 Объявляет — const FCacheEntry* CurrentEntry = Other.LeastRecent;
166 Цикл с условием — while (CurrentEntry)
168   Вызывает Add(CurrentEntry->Key, CurrentEntry->Value)
169   Записывает в CurrentEntry значение CurrentEntry->MoreRecent
172 Возвращает *this
```

<a id="sym-1209273"></a>

## TLruCache::TLruCache

Source/Runtime/Core/Public/Containers/LruCache.h, строка 175 · prototype

```
TLruCache::TLruCache(TLruCache && Other)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209274"></a>

## TLruCache::operator =

Source/Runtime/Core/Public/Containers/LruCache.h, строка 176 · prototype

```
TLruCache & TLruCache::operator =(TLruCache && Other)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209275"></a>

## TLruCache::~TLruCache

Source/Runtime/Core/Public/Containers/LruCache.h, строка 179 · function

```
TLruCache::~TLruCache()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Empty()
```

<a id="sym-1209276"></a>

## TLruCache::Add

Source/Runtime/Core/Public/Containers/LruCache.h, строка 197 · function

```
void TLruCache::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 197–231

```
199 Вызывает check(MaxNumElements != 0 && "Cannot add values to zero size TLruCache")
201 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
203 Если (EntryPtr != nullptr)
206   Объявляет — FCacheEntry* Entry = *EntryPtr;
207   Вызывает checkSlow(Entry->Key == Key)
209   Записывает в Entry->Value значение Value
210   Вызывает MarkAsRecent(*Entry)
212 Иначе
215   Если (LookupSet.Num() == MaxNumElements)
217     Вызывает Remove(LeastRecent)
220   Объявляет — FCacheEntry* NewEntry = new FCacheEntry(Key, Value);
221   Вызывает NewEntry->LinkBefore(MostRecent)
222   Записывает в MostRecent значение NewEntry
224   Если (LeastRecent == nullptr)
226     Записывает в LeastRecent значение NewEntry
229   Вызывает LookupSet.Add(NewEntry)
```

<a id="sym-1209277"></a>

## TLruCache::AddUninitialized_GetRef

Source/Runtime/Core/Public/Containers/LruCache.h, строка 244 · function

```
ValueType & TLruCache::AddUninitialized_GetRef(const KeyType & Key)
```

Границы Ctags · строки 244–279

```
246 Вызывает check(MaxNumElements != 0 && "Cannot add values to zero size TLruCache")
248 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
250 Если (EntryPtr != nullptr)
253   Объявляет — FCacheEntry* Entry = *EntryPtr;
254   Вызывает checkSlow(Entry->Key == Key)
256   Вызывает MarkAsRecent(*Entry)
257   Возвращает Entry->Value
259 Иначе
262   Если (LookupSet.Num() == MaxNumElements)
264     Вызывает Remove(LeastRecent)
267   Объявляет — FCacheEntry* NewEntry = new FCacheEntry(Key);
268   Вызывает NewEntry->LinkBefore(MostRecent)
269   Записывает в MostRecent значение NewEntry
271   Если (LeastRecent == nullptr)
273     Записывает в LeastRecent значение NewEntry
276   Вызывает LookupSet.Add(NewEntry)
277   Возвращает NewEntry->Value
```

<a id="sym-1209278"></a>

## TLruCache::Contains

Source/Runtime/Core/Public/Containers/LruCache.h, строка 290 · function

```
UE_FORCEINLINE_HINT bool TLruCache::Contains(const KeyType & Key) const
```

Возвращает результат LookupSet.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает LookupSet.Contains(Key)
```

<a id="sym-1209279"></a>

## TLruCache::ContainsByPredicate

Source/Runtime/Core/Public/Containers/LruCache.h, строка 303 · function

```
bool TLruCache::ContainsByPredicate(Predicate Pred) const
```

AST · строки 303–314

```
305 Перебор — for (const FCacheEntry* Entry : LookupSet)
307   Если (Pred(Entry->Key, Entry->Value))
309     Возвращает true
313 Возвращает false
```

<a id="sym-1209280"></a>

## TLruCache::Empty

Source/Runtime/Core/Public/Containers/LruCache.h, строка 322 · function

```
void TLruCache::Empty(int32 InMaxNumElements=0)
```

AST · строки 322–334

```
324 Перебор — for (FCacheEntry* Entry : LookupSet)
326   Операция — delete Entry
329 Записывает в MaxNumElements значение InMaxNumElements
330 Вызывает LookupSet.Empty(FMath::Max(MaxNumElements, 0))
332 Записывает в MostRecent значение nullptr
333 Записывает в LeastRecent значение nullptr
```

<a id="sym-1209281"></a>

## TLruCache::SetMaxNumElements

Source/Runtime/Core/Public/Containers/LruCache.h, строка 342 · function

```
void TLruCache::SetMaxNumElements(int32 InMaxNumElements,EAllowShrinking InAllowShrinking=EAllowShrinking::Default)
```

AST · строки 342–359

```
344 Если (InMaxNumElements < MaxNumElements)
346   Цикл с условием — while (LookupSet.Num() > InMaxNumElements)
348     Вызывает RemoveLeastRecent()
351   Если (InAllowShrinking == EAllowShrinking::Yes)
353     Вызывает LookupSet.Shrink()
357 Вызывает LookupSet.Reserve(InMaxNumElements)
358 Записывает в MaxNumElements значение InMaxNumElements
```

<a id="sym-1209282"></a>

## TLruCache::FilterByPredicate

Source/Runtime/Core/Public/Containers/LruCache.h, строка 369 · function

```
TArray<ValueType> TLruCache::FilterByPredicate(Predicate Pred) const
```

AST · строки 369–382

```
371 Объявляет — TArray<ValueType> Result;
373 Перебор — for (const FCacheEntry* Entry : LookupSet)
375   Если (Pred(Entry->Key, Entry->Value))
377     Вызывает Result.Add(Entry->Value)
381 Возвращает Result
```

<a id="sym-1209283"></a>

## TLruCache::Find

Source/Runtime/Core/Public/Containers/LruCache.h, строка 391 · function

```
const ValueType * TLruCache::Find(const KeyType & Key) const
```

AST · строки 391–401

```
393 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
395 Если (EntryPtr != nullptr)
397   Возвращает &(*EntryPtr)->Value
400 Возвращает nullptr
```

<a id="sym-1209284"></a>

## TLruCache::Find

Source/Runtime/Core/Public/Containers/LruCache.h, строка 410 · function

```
ValueType * TLruCache::Find(const KeyType & Key)
```

AST · строки 410–420

```
412 Объявляет — FCacheEntry* const* EntryPtr = LookupSet.Find(Key);
414 Если (EntryPtr != nullptr)
416   Возвращает &(*EntryPtr)->Value
419 Возвращает nullptr
```

<a id="sym-1209285"></a>

## TLruCache::FindChecked

Source/Runtime/Core/Public/Containers/LruCache.h, строка 428 · function

```
const ValueType & TLruCache::FindChecked(const KeyType & Key) const
```

Границы Ctags · строки 428–435

```
430 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
432 Вызывает check(EntryPtr)
434 Возвращает (*EntryPtr)->Value
```

<a id="sym-1209286"></a>

## TLruCache::FindChecked

Source/Runtime/Core/Public/Containers/LruCache.h, строка 443 · function

```
ValueType & TLruCache::FindChecked(const KeyType & Key)
```

Границы Ctags · строки 443–450

```
445 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
447 Вызывает check(EntryPtr)
449 Возвращает (*EntryPtr)->Value
```

<a id="sym-1209287"></a>

## TLruCache::FindRef

Source/Runtime/Core/Public/Containers/LruCache.h, строка 458 · function

```
ValueType TLruCache::FindRef(const KeyType & Key) const
```

AST · строки 458–468

```
460 Объявляет — FCacheEntry*const * EntryPtr = LookupSet.Find(Key);
462 Если (EntryPtr != nullptr)
464   Возвращает (*EntryPtr)->Value
467 Возвращает ValueType()
```

<a id="sym-1209288"></a>

## TLruCache::FindAndTouch

Source/Runtime/Core/Public/Containers/LruCache.h, строка 477 · function

```
ValueType * TLruCache::FindAndTouch(const KeyType & Key)
```

AST · строки 477–489

```
479 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
481 Если (EntryPtr == nullptr)
483   Возвращает nullptr
486 Вызывает MarkAsRecent(**EntryPtr)
488 Возвращает &(*EntryPtr)->Value
```

<a id="sym-1209289"></a>

## TLruCache::FindAndTouchChecked

Source/Runtime/Core/Public/Containers/LruCache.h, строка 497 · function

```
ValueType & TLruCache::FindAndTouchChecked(const KeyType & Key)
```

Границы Ctags · строки 497–506

```
499 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
501 Вызывает check(EntryPtr)
503 Вызывает MarkAsRecent(**EntryPtr)
505 Возвращает (*EntryPtr)->Value
```

<a id="sym-1209290"></a>

## TLruCache::FindAndTouchRef

Source/Runtime/Core/Public/Containers/LruCache.h, строка 514 · function

```
ValueType TLruCache::FindAndTouchRef(const KeyType & Key)
```

AST · строки 514–526

```
516 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
518 Если (EntryPtr == nullptr)
520   Возвращает ValueType()
523 Вызывает MarkAsRecent(**EntryPtr)
525 Возвращает (*EntryPtr)->Value
```

<a id="sym-1209291"></a>

## TLruCache::FindByPredicate

Source/Runtime/Core/Public/Containers/LruCache.h, строка 536 · function

```
const ValueType * TLruCache::FindByPredicate(Predicate Pred) const
```

AST · строки 536–547

```
538 Перебор — for (const FCacheEntry* Entry : LookupSet)
540   Если (Pred(Entry->Key, Entry->Value))
542     Возвращает &Entry->Value
546 Возвращает nullptr
```

<a id="sym-1209292"></a>

## TLruCache::GetKeys

Source/Runtime/Core/Public/Containers/LruCache.h, строка 555 · function

```
void TLruCache::GetKeys(TArray<KeyType> & OutKeys) const
```

AST · строки 555–561

```
557 Перебор — for (const FCacheEntry* Entry : LookupSet)
559   Вызывает OutKeys.Add(Entry->Key)
```

<a id="sym-1209293"></a>

## TLruCache::Max

Source/Runtime/Core/Public/Containers/LruCache.h, строка 569 · function

```
UE_FORCEINLINE_HINT int32 TLruCache::Max() const
```

AST · строки 569–572

```
571 Возвращает MaxNumElements
```

<a id="sym-1209294"></a>

## TLruCache::IsEmpty

Source/Runtime/Core/Public/Containers/LruCache.h, строка 580 · function

```
bool TLruCache::IsEmpty() const
```

Возвращает результат LookupSet.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает LookupSet.IsEmpty()
```

<a id="sym-1209295"></a>

## TLruCache::Num

Source/Runtime/Core/Public/Containers/LruCache.h, строка 591 · function

```
UE_FORCEINLINE_HINT int32 TLruCache::Num() const
```

Возвращает результат LookupSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает LookupSet.Num()
```

<a id="sym-1209296"></a>

## TLruCache::Remove

Source/Runtime/Core/Public/Containers/LruCache.h, строка 602 · function

```
void TLruCache::Remove(const KeyType & Key)
```

AST · строки 602–610

```
604 Объявляет — FCacheEntry** EntryPtr = LookupSet.Find(Key);
606 Если (EntryPtr != nullptr)
608   Вызывает Remove(*EntryPtr)
```

<a id="sym-1209297"></a>

## TLruCache::RemoveByPredicate

Source/Runtime/Core/Public/Containers/LruCache.h, строка 620 · function

```
int32 TLruCache::RemoveByPredicate(Predicate Pred)
```

AST · строки 620–649

```
622 Объявляет — int32 NumRemoved = 0;
624 Цикл — for (auto It = LookupSet.CreateIterator(); It; ++It)
626   Объявляет — FCacheEntry* Entry = *It;
627   Если (Pred(Entry->Key, Entry->Value))
629     Если (Entry == LeastRecent)
631       Записывает в LeastRecent значение Entry->MoreRecent
634     Если (Entry == MostRecent)
636       Записывает в MostRecent значение Entry->LessRecent
639     Вызывает It.RemoveCurrent()
641     Вызывает Entry->Unlink()
642     Операция — delete Entry
644     Операция — ++NumRemoved
648 Возвращает NumRemoved
```

<a id="sym-1209298"></a>

## TLruCache::RemoveLeastRecent

Source/Runtime/Core/Public/Containers/LruCache.h, строка 656 · function

```
ValueType TLruCache::RemoveLeastRecent()
```

AST · строки 656–662

```
658 Вызывает check(LeastRecent)
659 Объявляет — ValueType LeastRecentElement = MoveTemp(LeastRecent->Value);
660 Вызывает Remove(LeastRecent)
661 Возвращает LeastRecentElement
```

<a id="sym-1209299"></a>

## TLruCache::GetLeastRecentKey

Source/Runtime/Core/Public/Containers/LruCache.h, строка 669 · function

```
KeyType TLruCache::GetLeastRecentKey() const
```

AST · строки 669–673

```
671 Вызывает check(LeastRecent)
672 Возвращает LeastRecent->Key
```

<a id="sym-1209300"></a>

## TLruCache::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 687 · function

```
UE_FORCEINLINE_HINT TLruCache::TBaseIterator::TBaseIterator()
```

Границы Ctags · строки 687–690

```
689 Пустое тело функции.
```

<a id="sym-1209301"></a>

## TLruCache::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 692 · function

```
UE_FORCEINLINE_HINT TLruCache::TBaseIterator::TBaseIterator(const TLruCache & Cache)
```

Границы Ctags · строки 692–695

```
694 Пустое тело функции.
```

<a id="sym-1209302"></a>

## TLruCache::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/LruCache.h, строка 699 · function

```
TBaseIterator & TLruCache::TBaseIterator::operator ++()
```

Границы Ctags · строки 699–703

```
701 Вызывает Increment()
702 Возвращает *this
```

<a id="sym-1209303"></a>

## TLruCache::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/LruCache.h, строка 705 · function

```
UE_FORCEINLINE_HINT bool TLruCache::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 705–708

```
707 Возвращает CurrentEntry == Rhs.CurrentEntry
```

<a id="sym-1209304"></a>

## TLruCache::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/LruCache.h, строка 710 · function

```
UE_FORCEINLINE_HINT bool TLruCache::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

Результат определяет оператор != для левого операнда CurrentEntry и правого операнда Rhs.CurrentEntry.

AST · строки 710–713

```
712 Возвращает CurrentEntry != Rhs.CurrentEntry
```

<a id="sym-1209305"></a>

## TLruCache::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/LruCache.h, строка 715 · function

```
ValueType & TLruCache::TBaseIterator::operator ->() const
```

Границы Ctags · строки 715–719

```
717 Вызывает check(CurrentEntry != nullptr)
718 Возвращает CurrentEntry->Value
```

<a id="sym-1209306"></a>

## TLruCache::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/LruCache.h, строка 721 · function

```
ValueType & TLruCache::TBaseIterator::operator *() const
```

Границы Ctags · строки 721–725

```
723 Вызывает check(CurrentEntry != nullptr)
724 Возвращает CurrentEntry->Value
```

<a id="sym-1209307"></a>

## TLruCache::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/LruCache.h, строка 727 · function

```
UE_FORCEINLINE_HINT TLruCache::TBaseIterator::operator bool() const
```

Границы Ctags · строки 727–730

```
729 Возвращает (CurrentEntry != nullptr)
```

<a id="sym-1209308"></a>

## TLruCache::TBaseIterator::operator !

Source/Runtime/Core/Public/Containers/LruCache.h, строка 732 · function

```
UE_FORCEINLINE_HINT bool TLruCache::TBaseIterator::operator !() const
```

AST · строки 732–735

```
734 Возвращает !(bool)*this
```

<a id="sym-1209309"></a>

## TLruCache::TBaseIterator::Key

Source/Runtime/Core/Public/Containers/LruCache.h, строка 739 · function

```
KeyType & TLruCache::TBaseIterator::Key() const
```

Границы Ctags · строки 739–743

```
741 Вызывает check(CurrentEntry != nullptr)
742 Возвращает CurrentEntry->Key
```

<a id="sym-1209310"></a>

## TLruCache::TBaseIterator::Value

Source/Runtime/Core/Public/Containers/LruCache.h, строка 745 · function

```
ValueType & TLruCache::TBaseIterator::Value() const
```

Границы Ctags · строки 745–749

```
747 Вызывает check(CurrentEntry != nullptr)
748 Возвращает CurrentEntry->Value
```

<a id="sym-1209311"></a>

## TLruCache::TBaseIterator::GetCurrentEntry

Source/Runtime/Core/Public/Containers/LruCache.h, строка 753 · function

```
FCacheEntry * TLruCache::TBaseIterator::GetCurrentEntry()
```

AST · строки 753–756

```
755 Возвращает CurrentEntry
```

<a id="sym-1209312"></a>

## TLruCache::TBaseIterator::Increment

Source/Runtime/Core/Public/Containers/LruCache.h, строка 758 · function

```
void TLruCache::TBaseIterator::Increment()
```

AST · строки 758–762

```
760 Вызывает check(CurrentEntry != nullptr)
761 Записывает в CurrentEntry значение CurrentEntry->LessRecent
```

<a id="sym-1209313"></a>

## TLruCache::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 778 · function

```
UE_FORCEINLINE_HINT TLruCache::TConstIterator::TConstIterator()
```

Границы Ctags · строки 778–781

```
780 Пустое тело функции.
```

<a id="sym-1209314"></a>

## TLruCache::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 783 · function

```
UE_FORCEINLINE_HINT TLruCache::TConstIterator::TConstIterator(const TLruCache & Cache)
```

Границы Ctags · строки 783–786

```
785 Пустое тело функции.
```

<a id="sym-1209315"></a>

## TLruCache::TIterator::TIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 798 · function

```
TLruCache::TIterator::TIterator()
```

AST · строки 798–802

```
799 Инициализирует — : TBaseIterator<false>() , Cache(nullptr)
801 Пустое тело функции.
```

<a id="sym-1209316"></a>

## TLruCache::TIterator::TIterator

Source/Runtime/Core/Public/Containers/LruCache.h, строка 804 · function

```
TLruCache::TIterator::TIterator(TLruCache & InCache)
```

AST · строки 804–808

```
805 Инициализирует — : TBaseIterator<false>(InCache) , Cache(&InCache)
807 Пустое тело функции.
```

<a id="sym-1209317"></a>

## TLruCache::TIterator::RemoveCurrentAndIncrement

Source/Runtime/Core/Public/Containers/LruCache.h, строка 811 · function

```
void TLruCache::TIterator::RemoveCurrentAndIncrement()
```

AST · строки 811–818

```
813 Вызывает check(Cache != nullptr)
815 Объявляет — FCacheEntry* MoreRecentEntry = this->GetCurrentEntry();
816 Вызывает this->Increment()
817 Вызывает Cache->Remove(MoreRecentEntry)
```

<a id="sym-1209318"></a>

## TLruCache::MarkAsRecent

Source/Runtime/Core/Public/Containers/LruCache.h, строка 832 · function

```
void TLruCache::MarkAsRecent(FCacheEntry & Entry)
```

AST · строки 832–850

```
834 Вызывает check(LeastRecent != nullptr)
835 Вызывает check(MostRecent != nullptr)
838 Если ((&Entry == LeastRecent) && (LeastRecent->MoreRecent != nullptr))
840   Записывает в LeastRecent значение LeastRecent->MoreRecent
844 Если (&Entry != MostRecent)
846   Вызывает Entry.Unlink()
847   Вызывает Entry.LinkBefore(MostRecent)
848   Записывает в MostRecent значение &Entry
```

<a id="sym-1209319"></a>

## TLruCache::Remove

Source/Runtime/Core/Public/Containers/LruCache.h, строка 857 · function

```
void TLruCache::Remove(FCacheEntry * Entry)
```

AST · строки 857–878

```
859 Если (Entry == nullptr)
861   Завершает вызов без значения
864 Вызывает LookupSet.Remove(Entry->Key)
866 Если (Entry == LeastRecent)
868   Записывает в LeastRecent значение Entry->MoreRecent
871 Если (Entry == MostRecent)
873   Записывает в MostRecent значение Entry->LessRecent
876 Вызывает Entry->Unlink()
877 Операция — delete Entry
```

<a id="sym-1209320"></a>

## TLruCache::begin

Source/Runtime/Core/Public/Containers/LruCache.h, строка 882 · function

```
TIterator TLruCache::begin()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает TIterator(*this)
```

<a id="sym-1209321"></a>

## TLruCache::begin

Source/Runtime/Core/Public/Containers/LruCache.h, строка 883 · function

```
TConstIterator TLruCache::begin() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает TConstIterator(*this)
```

<a id="sym-1209322"></a>

## TLruCache::end

Source/Runtime/Core/Public/Containers/LruCache.h, строка 884 · function

```
TIterator TLruCache::end()
```

Возвращает результат TIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–884

```
884 Возвращает TIterator()
```

<a id="sym-1209323"></a>

## TLruCache::end

Source/Runtime/Core/Public/Containers/LruCache.h, строка 885 · function

```
TConstIterator TLruCache::end() const
```

Возвращает результат TConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает TConstIterator()
```

<a id="sym-1209324"></a>

## TMRUArray::TMRUArray

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 32 · function

```
TMRUArray::TMRUArray()
```

AST · строки 32–36

```
33 Инициализирует — : Super()
35 Записывает в MaxItems значение 0
```

<a id="sym-1209325"></a>

## TMRUArray::TMRUArray

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 38 · prototype

```
TMRUArray::TMRUArray(TMRUArray &&)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209326"></a>

## TMRUArray::TMRUArray

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 39 · prototype

```
TMRUArray::TMRUArray(const TMRUArray &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209327"></a>

## TMRUArray::operator =

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 40 · prototype

```
TMRUArray & TMRUArray::operator =(TMRUArray &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209328"></a>

## TMRUArray::operator =

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 41 · prototype

```
TMRUArray & TMRUArray::operator =(const TMRUArray &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209329"></a>

## TMRUArray::Add

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 50 · function

```
int32 TMRUArray::Add(const T & Item)
```

AST · строки 50–56

```
52 Объявляет — const int32 idx = Super::Add(Item);
53 Вызывает this->Swap(idx, 0)
54 Вызывает CullArray()
55 Возвращает 0
```

<a id="sym-1209330"></a>

## TMRUArray::AddZeroed

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 65 · function

```
int32 TMRUArray::AddZeroed(int32 Count=1)
```

AST · строки 65–71

```
67 Объявляет — const int32 idx = Super::AddZeroed(Count);
68 Вызывает this->Swap(idx, 0)
69 Вызывает CullArray()
70 Возвращает 0
```

<a id="sym-1209331"></a>

## TMRUArray::AddUnique

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 80 · function

```
int32 TMRUArray::AddUnique(const T & Item)
```

AST · строки 80–89

```
83 Вызывает this->Remove(Item)
84 Вызывает this->Insert(Item, 0)
86 Вызывает CullArray()
88 Возвращает 0
```

<a id="sym-1209332"></a>

## TMRUArray::CullArray

Source/Runtime/Core/Public/Containers/MRUArray.h, строка 94 · function

```
void TMRUArray::CullArray()
```

AST · строки 94–106

```
97 Если (!MaxItems)
99   Завершает вызов без значения
102 Цикл с условием — while (this->Num() > MaxItems)
104   Вызывает this->RemoveAt(this->Num() - 1, 1)
```

<a id="sym-1209333"></a>

## TPairInitializer::TPairInitializer

Source/Runtime/Core/Public/Containers/Map.h, строка 34 · function

```
TPairInitializer::TPairInitializer(KeyInitType InKey,ValueInitType InValue)
```

AST · строки 34–38

```
35 Инициализирует — : Key(InKey) , Value(InValue)
37 Пустое тело функции.
```

<a id="sym-1209334"></a>

## TPairInitializer::TPairInitializer

Source/Runtime/Core/Public/Containers/Map.h, строка 42 · function

```
TPairInitializer::TPairInitializer(const TPair<KeyType,ValueType> & Pair)
```

AST · строки 42–46

```
43 Инициализирует — : Key(Pair.Key) , Value(Pair.Value)
45 Пустое тело функции.
```

<a id="sym-1209335"></a>

## TPairInitializer::operator TPair<KeyType,ValueType>

Source/Runtime/Core/Public/Containers/Map.h, строка 49 · function

```
TPairInitializer::operator TPair<KeyType,ValueType>() const
```

Границы Ctags · строки 49–52

```
51 Возвращает TPair<KeyType, ValueType>(StaticCast<KeyInitType>(Key), StaticCast<ValueInitType>(Value))
```

<a id="sym-1209336"></a>

## TKeyInitializer::TKeyInitializer

Source/Runtime/Core/Public/Containers/Map.h, строка 64 · function

```
UE_FORCEINLINE_HINT TKeyInitializer::TKeyInitializer(KeyInitType InKey)
```

Границы Ctags · строки 64–67

```
66 Пустое тело функции.
```

<a id="sym-1209337"></a>

## TKeyInitializer::operator TPair<KeyType,ValueType>

Source/Runtime/Core/Public/Containers/Map.h, строка 70 · function

```
TKeyInitializer::operator TPair<KeyType,ValueType>() const
```

Границы Ctags · строки 70–73

```
72 Возвращает TPair<KeyType, ValueType>(StaticCast<KeyInitType>(Key), ValueType())
```

<a id="sym-1209338"></a>

## TDefaultMapKeyFuncs::GetSetKey

Source/Runtime/Core/Public/Containers/Map.h, строка 83 · function

```
UE_FORCEINLINE_HINT KeyInitType TDefaultMapKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 83–86

```
85 Возвращает Element.Key
```

<a id="sym-1209339"></a>

## TDefaultMapKeyFuncs::Matches

Source/Runtime/Core/Public/Containers/Map.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool TDefaultMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 88–91

```
90 Возвращает A == B
```

<a id="sym-1209340"></a>

## TDefaultMapKeyFuncs::Matches

Source/Runtime/Core/Public/Containers/Map.h, строка 94 · function

```
UE_FORCEINLINE_HINT bool TDefaultMapKeyFuncs::Matches(KeyInitType A,ComparableKey B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 94–97

```
96 Возвращает A == B
```

<a id="sym-1209341"></a>

## TDefaultMapKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Containers/Map.h, строка 99 · function

```
UE_FORCEINLINE_HINT uint32 TDefaultMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GetTypeHash(Key)
```

<a id="sym-1209342"></a>

## TDefaultMapKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Containers/Map.h, строка 105 · function

```
UE_FORCEINLINE_HINT uint32 TDefaultMapKeyFuncs::GetKeyHash(ComparableKey Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает GetTypeHash(Key)
```

<a id="sym-1209343"></a>

## TScriptMap::GetScriptLayout

Source/Runtime/Core/Public/Containers/Map.h, строка 169 · function

```
FScriptMapLayout TScriptMap::GetScriptLayout(int32 KeySize,int32 KeyAlignment,int32 ValueSize,int32 ValueAlignment)
```

AST · строки 169–182

```
171 Объявляет — FScriptMapLayout Result;
174 Объявляет — FStructBuilder PairStruct;
175 Объявляет — int32 KeyOffset = PairStruct.AddMember(KeySize, KeyAlignment);
176 Записывает в Result.ValueOffset значение PairStruct.AddMember(ValueSize, ValueAlignment)
177 Записывает в Result.SetLayout значение FScriptSet::GetScriptLayout(PairStruct.GetSize(), PairStruct.GetAlignment())
179 Вызывает checkf(KeyOffset == 0, TEXT("The key inside the TPair is expected to be at the start of the struct"))
181 Возвращает Result
```

<a id="sym-1209344"></a>

## TScriptMap::TScriptMap

Source/Runtime/Core/Public/Containers/Map.h, строка 184 · function

```
TScriptMap::TScriptMap()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-1209345"></a>

## TScriptMap::TScriptMap

Source/Runtime/Core/Public/Containers/Map.h, строка 194 · function

```
TScriptMap::TScriptMap(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 194–197

```
195 Инициализирует — : Pairs(Tag)
196 Пустое тело функции.
```

<a id="sym-1209346"></a>

## TScriptMap::operator ==

Source/Runtime/Core/Public/Containers/Map.h, строка 198 · function

```
bool TScriptMap::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Pairs и правого операнда Tag.

AST · строки 198–201

```
200 Возвращает Pairs == Tag
```

<a id="sym-1209347"></a>

## TScriptMap::IsValidIndex

Source/Runtime/Core/Public/Containers/Map.h, строка 206 · function

```
bool TScriptMap::IsValidIndex(int32 Index) const
```

Возвращает результат Pairs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Pairs.IsValidIndex(Index)
```

<a id="sym-1209348"></a>

## TScriptMap::IsEmpty

Source/Runtime/Core/Public/Containers/Map.h, строка 211 · function

```
bool TScriptMap::IsEmpty() const
```

Возвращает результат Pairs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Pairs.IsEmpty()
```

<a id="sym-1209349"></a>

## TScriptMap::Num

Source/Runtime/Core/Public/Containers/Map.h, строка 216 · function

```
int32 TScriptMap::Num() const
```

Возвращает результат Pairs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает Pairs.Num()
```

<a id="sym-1209350"></a>

## TScriptMap::Max

Source/Runtime/Core/Public/Containers/Map.h, строка 222 · function

```
int32 TScriptMap::Max() const
```

Возвращает результат Pairs.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает Pairs.Max()
```

<a id="sym-1209351"></a>

## TScriptMap::NumUnchecked

Source/Runtime/Core/Public/Containers/Map.h, строка 227 · function

```
int32 TScriptMap::NumUnchecked() const
```

Возвращает результат Pairs.NumUnchecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Pairs.NumUnchecked()
```

<a id="sym-1209352"></a>

## TScriptMap::GetMaxIndex

Source/Runtime/Core/Public/Containers/Map.h, строка 233 · function

```
int32 TScriptMap::GetMaxIndex() const
```

Возвращает результат Pairs.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Pairs.GetMaxIndex()
```

<a id="sym-1209353"></a>

## TScriptMap::GetData

Source/Runtime/Core/Public/Containers/Map.h, строка 238 · function

```
void * TScriptMap::GetData(int32 Index,const FScriptMapLayout & Layout)
```

Возвращает результат Pairs.GetData с аргументами Index, Layout.SetLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает Pairs.GetData(Index, Layout.SetLayout)
```

<a id="sym-1209354"></a>

## TScriptMap::GetData

Source/Runtime/Core/Public/Containers/Map.h, строка 243 · function

```
const void * TScriptMap::GetData(int32 Index,const FScriptMapLayout & Layout) const
```

Возвращает результат Pairs.GetData с аргументами Index, Layout.SetLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает Pairs.GetData(Index, Layout.SetLayout)
```

<a id="sym-1209355"></a>

## TScriptMap::MoveAssign

Source/Runtime/Core/Public/Containers/Map.h, строка 248 · function

```
void TScriptMap::MoveAssign(DerivedType & Other,const FScriptMapLayout & Layout)
```

AST · строки 248–255

```
250 Объявляет — TScriptMap* TypedOther = (TScriptMap*)&Other;
252 Вызывает checkSlow(this != TypedOther)
253 Вызывает Empty(0, Layout)
254 Вызывает Pairs.MoveAssign(TypedOther->Pairs, Layout.SetLayout)
```

<a id="sym-1209356"></a>

## TScriptMap::Empty

Source/Runtime/Core/Public/Containers/Map.h, строка 257 · function

```
void TScriptMap::Empty(int32 Slack,const FScriptMapLayout & Layout)
```

Передаёт управление Pairs.Empty с аргументами Slack, Layout.SetLayout. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает Pairs.Empty(Slack, Layout.SetLayout)
```

<a id="sym-1209357"></a>

## TScriptMap::RemoveAt

Source/Runtime/Core/Public/Containers/Map.h, строка 263 · function

```
void TScriptMap::RemoveAt(int32 Index,const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<void (void *)> DestructItem)
```

Передаёт управление Pairs.RemoveAt с аргументами Index, Layout.SetLayout, GetKeyHash, DestructItem. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает Pairs.RemoveAt(Index, Layout.SetLayout, GetKeyHash, DestructItem)
```

<a id="sym-1209358"></a>

## TScriptMap::RemoveAt

Source/Runtime/Core/Public/Containers/Map.h, строка 268 · function

```
void TScriptMap::RemoveAt(int32 Index,const FScriptMapLayout & Layout)
```

Передаёт управление Pairs.RemoveAt с аргументами Index, Layout.SetLayout. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Pairs.RemoveAt(Index, Layout.SetLayout)
```

<a id="sym-1209359"></a>

## TScriptMap::AddUninitialized

Source/Runtime/Core/Public/Containers/Map.h, строка 280 · function

```
int32 TScriptMap::AddUninitialized(const FScriptMapLayout & Layout)
```

Возвращает результат Pairs.AddUninitialized с аргументами Layout.SetLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Pairs.AddUninitialized(Layout.SetLayout)
```

<a id="sym-1209360"></a>

## TScriptMap::RemoveAtUninitialized

Source/Runtime/Core/Public/Containers/Map.h, строка 285 · function

```
void TScriptMap::RemoveAtUninitialized(const FScriptMapLayout & Layout,int32 Index)
```

Передаёт управление Pairs.RemoveAtUninitialized с аргументами Layout.SetLayout, Index. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает Pairs.RemoveAtUninitialized(Layout.SetLayout, Index)
```

<a id="sym-1209361"></a>

## TScriptMap::CommitLastUninitialized

Source/Runtime/Core/Public/Containers/Map.h, строка 290 · function

```
void TScriptMap::CommitLastUninitialized(const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

Передаёт управление Pairs.CommitLastUninitialized с аргументами Layout.SetLayout, GetKeyHash. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Pairs.CommitLastUninitialized(Layout.SetLayout, GetKeyHash)
```

<a id="sym-1209362"></a>

## TScriptMap::CommitAllUninitialized

Source/Runtime/Core/Public/Containers/Map.h, строка 295 · function

```
void TScriptMap::CommitAllUninitialized(const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

Передаёт управление Pairs.CommitAllUninitialized с аргументами Layout.SetLayout, GetKeyHash. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает Pairs.CommitAllUninitialized(Layout.SetLayout, GetKeyHash)
```

<a id="sym-1209363"></a>

## TScriptMap::Rehash

Source/Runtime/Core/Public/Containers/Map.h, строка 300 · function

```
void TScriptMap::Rehash(const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

Передаёт управление Pairs.Rehash с аргументами Layout.SetLayout, GetKeyHash. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает Pairs.Rehash(Layout.SetLayout, GetKeyHash)
```

<a id="sym-1209364"></a>

## TScriptMap::FindPairIndex

Source/Runtime/Core/Public/Containers/Map.h, строка 306 · function

```
int32 TScriptMap::FindPairIndex(const void * Key,const FScriptMapLayout & MapLayout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> KeyEqualityFn) const
```

AST · строки 306–325

```
308 Если (Pairs.Num())
313   Возвращает Pairs.FindIndex( Key, MapLayout.SetLayout, GetKeyHash, // We 'know' that the implementation of Find doesn't call GetKeyHash on anything except Key [KeyEqualityFn](const void* InKey, const void* InPair ) { return KeyEqualityFn(InKey, (uint8*)InPair); } )
324 Возвращает INDEX_NONE
```

<a id="sym-1209365"></a>

## TScriptMap::FindPairIndex::__anon5ce142970102

Source/Runtime/Core/Public/Containers/Map.h, строка 318 · function

```
TScriptMap::FindPairIndex::__anon5ce142970102(const void* InKey, const void* InPair )
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [KeyEqualityFn]
319 Возвращает KeyEqualityFn(InKey, (uint8*)InPair)
```

<a id="sym-1209366"></a>

## TScriptMap::FindValue

Source/Runtime/Core/Public/Containers/Map.h, строка 328 · function

```
uint8 * TScriptMap::FindValue(const void * Key,const FScriptMapLayout & MapLayout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> KeyEqualityFn)
```

AST · строки 328–338

```
330 Объявляет — int32 FoundIndex = FindPairIndex(Key, MapLayout, GetKeyHash, KeyEqualityFn);
331 Если (FoundIndex != INDEX_NONE)
333   Объявляет — uint8* Result = (uint8*)GetData(FoundIndex, MapLayout) + MapLayout.ValueOffset;
334   Возвращает Result
337 Возвращает nullptr
```

<a id="sym-1209367"></a>

## TScriptMap::Add

Source/Runtime/Core/Public/Containers/Map.h, строка 341 · function

```
void TScriptMap::Add(const void * Key,const void * Value,const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> KeyEqualityFn,TFunctionRef<void (void *)> KeyConstructAndAssignFn,TFunctionRef<void (void *)> ValueConstructAndAssignFn,TFunctionRef<void (void *)> ValueAssignFn,TFunctionRef<void (void *)> DestructKeyFn,TFunctionRef<void (void *)> DestructValueFn)
```

AST · строки 341–369

```
353 Вызывает Pairs.Add( Key, Layout.SetLayout, GetKeyHash, KeyEqualityFn, [KeyConstructAndAssignFn, ValueConstructAndAssignFn, Layout](void* NewPair) { KeyConstructAndAssignFn((uint8*)NewPair); ValueConstructAndAssignFn((uint8*)NewPair + Layout.ValueOffset); }, [DestructKeyFn, DestructValueFn, Layout](void* NewPair) { DestructValueFn((uint8*)NewPair + Layout.ValueOffset); DestructKeyFn((uint8*)NewPair); } )
```

<a id="sym-1209368"></a>

## TScriptMap::Add::__anon5ce142970202

Source/Runtime/Core/Public/Containers/Map.h, строка 359 · function

```
TScriptMap::Add::__anon5ce142970202(void* NewPair)
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [KeyConstructAndAssignFn, ValueConstructAndAssignFn, Layout]
360 Вызывает KeyConstructAndAssignFn((uint8*)NewPair)
361 Вызывает ValueConstructAndAssignFn((uint8*)NewPair + Layout.ValueOffset)
```

<a id="sym-1209369"></a>

## TScriptMap::Add::__anon5ce142970302

Source/Runtime/Core/Public/Containers/Map.h, строка 364 · function

```
TScriptMap::Add::__anon5ce142970302(void* NewPair)
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — [DestructKeyFn, DestructValueFn, Layout]
365 Вызывает DestructValueFn((uint8*)NewPair + Layout.ValueOffset)
366 Вызывает DestructKeyFn((uint8*)NewPair)
```

<a id="sym-1209370"></a>

## TScriptMap::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h, строка 378 · function

```
void * TScriptMap::FindOrAdd(const void * Key,const FScriptMapLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> KeyEqualityFn,TFunctionRef<void (void *,void *)> ConstructPairFn)
```

AST · строки 378–397

```
385 Объявляет — const int32 ValueOffset = Layout.ValueOffset;
386 Объявляет — int32 PairIndex = Pairs.FindOrAdd( Key, Layout.SetLayout, GetKeyHash, KeyEqualityFn, [ConstructPairFn, ValueOffset](void* NewPair) { ConstructPairFn(NewPair, (uint8*)NewPair + ValueOffset); });
396 Возвращает (uint8*)Pairs.GetData(PairIndex, Layout.SetLayout) + ValueOffset
```

<a id="sym-1209371"></a>

## TScriptMap::FindOrAdd::__anon5ce142970402

Source/Runtime/Core/Public/Containers/Map.h, строка 392 · function

```
TScriptMap::FindOrAdd::__anon5ce142970402(void* NewPair)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [ConstructPairFn, ValueOffset]
393 Вызывает ConstructPairFn(NewPair, (uint8*)NewPair + ValueOffset)
```

<a id="sym-1209372"></a>

## TScriptMap::CheckConstraints

Source/Runtime/Core/Public/Containers/Map.h, строка 403 · function

```
void TScriptMap::CheckConstraints()
```

AST · строки 403–417

```
405 Операция — typedef TScriptMap ScriptType;
406 Операция — typedef TMap<int32, int8> RealType;
409 Операция — static_assert(sizeof(ScriptType) == sizeof(RealType), "TScriptMap's size doesn't match TMap");
410 Операция — static_assert(alignof(ScriptType) == alignof(RealType), "TScriptMap's alignment doesn't match TMap");
413 Операция — static_assert(sizeof(DeclVal<ScriptType>().Pairs) == sizeof(DeclVal<RealType>().Pairs), "TScriptMap's Pairs member size does not match TMap's");
416 Операция — static_assert(STRUCT_OFFSET(ScriptType, Pairs) == STRUCT_OFFSET(RealType, Pairs), "TScriptMap's Pairs member offset does not match TMap's");
```

<a id="sym-1209373"></a>

## TScriptMap::TScriptMap

Source/Runtime/Core/Public/Containers/Map.h, строка 422 · function

```
TScriptMap::TScriptMap(const TScriptMap &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 422–422

```
422 Вызывает check(false)
```

<a id="sym-1209374"></a>

## TScriptMap::operator =

Source/Runtime/Core/Public/Containers/Map.h, строка 423 · function

```
void TScriptMap::operator =(const TScriptMap &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 423–423

```
423 Вызывает check(false)
```

<a id="sym-1209375"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 43 · prototype

```
TMAPBASE::TMAPBASE()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209376"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 44 · function

```
TMAPBASE::TMAPBASE(EConstEval)
```

AST · строки 44–47

```
45 Инициализирует — : Pairs(ConstEval)
46 Пустое тело функции.
```

<a id="sym-1209377"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 48 · prototype

```
TMAPBASE::TMAPBASE(TMAPBASE &&)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209378"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 49 · prototype

```
TMAPBASE::TMAPBASE(const TMAPBASE &)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209379"></a>

## TMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 50 · prototype

```
TMAPBASE & TMAPBASE::operator =(TMAPBASE &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209380"></a>

## TMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 51 · prototype

```
TMAPBASE & TMAPBASE::operator =(const TMAPBASE &)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209381"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 55 · function

```
TMAPBASE::TMAPBASE(TMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

AST · строки 55–58

```
56 Инициализирует — : Pairs(MoveTemp(Other.Pairs))
57 Пустое тело функции.
```

<a id="sym-1209382"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 62 · function

```
TMAPBASE::TMAPBASE(const TMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

AST · строки 62–65

```
63 Инициализирует — : Pairs(Other.Pairs)
64 Пустое тело функции.
```

<a id="sym-1209383"></a>

## TMAPBASE::~TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 67 · function

```
TMAPBASE::~TMAPBASE()
```

Передаёт управление UE_STATIC_ASSERT_WARN с аргументами TIsTriviallyRelocatable_V<KeyType> && TIsTriviallyRelocatable_V<ValueType>, "TMapBase can only be used with trivially relocatable types". Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<KeyType> && TIsTriviallyRelocatable_V<ValueType>, "TMapBase can only be used with trivially relocatable types")
```

<a id="sym-1209384"></a>

## TMAPBASE::TMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 78 · function

```
TMAPBASE::TMAPBASE(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 78–81

```
79 Инициализирует — : Pairs(Tag)
80 Пустое тело функции.
```

<a id="sym-1209385"></a>

## TMAPBASE::operator ==

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 82 · function

```
bool TMAPBASE::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Pairs и правого операнда Tag.

AST · строки 82–85

```
84 Возвращает Pairs == Tag
```

<a id="sym-1209386"></a>

## TMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 92 · function

```
TMAPBASE & TMAPBASE::operator =(TMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

Границы Ctags · строки 92–96

```
94 Записывает в Pairs значение MoveTemp(Other.Pairs)
95 Возвращает *this
```

<a id="sym-1209387"></a>

## TMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 100 · function

```
TMAPBASE & TMAPBASE::operator =(const TMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

Границы Ctags · строки 100–104

```
102 Записывает в Pairs значение Other.Pairs
103 Возвращает *this
```

<a id="sym-1209388"></a>

## TMAPBASE::OrderIndependentCompareEqual

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 116 · function

```
bool TMAPBASE::OrderIndependentCompareEqual(const TMAPBASE & Other) const
```

AST · строки 116–140

```
119 Если (Num() != Other.Num())
121   Возвращает false
125 Цикл — for (typename ElementSetType::TConstIterator It(Pairs); It; ++It)
127   Объявляет — const ValueType* BVal = Other.Find(It->Key);
128   Если (BVal == nullptr)
130     Возвращает false
132   Если (!(*BVal == It->Value))
134     Возвращает false
139 Возвращает true
```

<a id="sym-1209389"></a>

## TMAPBASE::Empty

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 150 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Empty(int32 ExpectedNumElements=0)
```

Передаёт управление Pairs.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Pairs.Empty(ExpectedNumElements)
```

<a id="sym-1209390"></a>

## TMAPBASE::Reset

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 156 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Reset()
```

Передаёт управление Pairs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Pairs.Reset()
```

<a id="sym-1209391"></a>

## TMAPBASE::Shrink

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 162 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Shrink()
```

Передаёт управление Pairs.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Pairs.Shrink()
```

<a id="sym-1209392"></a>

## TMAPBASE::Compact

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 168 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Compact()
```

Передаёт управление Pairs.Compact без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Pairs.Compact()
```

<a id="sym-1209393"></a>

## TMAPBASE::CompactStable

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 174 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::CompactStable()
```

Передаёт управление Pairs.CompactStable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Pairs.CompactStable()
```

<a id="sym-1209394"></a>

## TMAPBASE::Reserve

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 180 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Reserve(int32 Number)
```

Передаёт управление Pairs.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Pairs.Reserve(Number)
```

<a id="sym-1209395"></a>

## TMAPBASE::IsEmpty

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 191 · function

```
bool TMAPBASE::IsEmpty() const
```

Возвращает результат Pairs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Pairs.IsEmpty()
```

<a id="sym-1209396"></a>

## TMAPBASE::Num

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 197 · function

```
UE_FORCEINLINE_HINT int32 TMAPBASE::Num() const
```

Возвращает результат Pairs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Pairs.Num()
```

<a id="sym-1209397"></a>

## TMAPBASE::Max

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 203 · function

```
UE_FORCEINLINE_HINT int32 TMAPBASE::Max() const
```

Возвращает результат Pairs.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает Pairs.Max()
```

<a id="sym-1209398"></a>

## TMAPBASE::GetMaxIndex

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 209 · function

```
UE_FORCEINLINE_HINT int32 TMAPBASE::GetMaxIndex() const
```

Возвращает результат Pairs.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Pairs.GetMaxIndex()
```

<a id="sym-1209399"></a>

## TMAPBASE::IsValidId

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 219 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::IsValidId(FSetElementId Id) const
```

Возвращает результат Pairs.IsValidId с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Pairs.IsValidId(Id)
```

<a id="sym-1209400"></a>

## TMAPBASE::Get

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 225 · function

```
UE_FORCEINLINE_HINT ElementType & TMAPBASE::Get(FSetElementId Id)
```

Возвращает результат индексирования Pairs значением Id. Проверка допустимости индекса внутри оператора [] зависит от типа Pairs.

Границы Ctags · строки 225–228

```
227 Возвращает Pairs[Id]
```

<a id="sym-1209401"></a>

## TMAPBASE::Get

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 231 · function

```
UE_FORCEINLINE_HINT const ElementType & TMAPBASE::Get(FSetElementId Id) const
```

Возвращает результат индексирования Pairs значением Id. Проверка допустимости индекса внутри оператора [] зависит от типа Pairs.

Границы Ctags · строки 231–234

```
233 Возвращает Pairs[Id]
```

<a id="sym-1209402"></a>

## TMAPBASE::GetKeys

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 242 · function

```
int32 TMAPBASE::GetKeys(TArray<KeyType,Allocator> & OutKeys) const
```

AST · строки 242–267

```
244 Вызывает OutKeys.Reset()
246 Объявляет — TSet<KeyType> VisitedKeys;
247 Вызывает VisitedKeys.Reserve(Num())
250 Если (!KeyFuncs::bAllowDuplicateKeys)
252   Вызывает OutKeys.Reserve(Num())
255 Цикл — for (typename ElementSetType::TConstIterator It(Pairs); It; ++It)
259   Если (!VisitedKeys.Contains(It->Key))
261     Вызывает OutKeys.Add(It->Key)
262     Вызывает VisitedKeys.Add(It->Key)
266 Возвращает OutKeys.Num()
```

<a id="sym-1209403"></a>

## TMAPBASE::GetKeys

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 275 · function

```
int32 TMAPBASE::GetKeys(TSet<KeyType,InSetKeyFuncs,InSetAllocator> & OutKeys) const
```

AST · строки 275–291

```
277 Вызывает OutKeys.Reset()
280 Если (!KeyFuncs::bAllowDuplicateKeys)
282   Вызывает OutKeys.Reserve(Num())
285 Цикл — for (typename ElementSetType::TConstIterator It(Pairs); It; ++It)
287   Вызывает OutKeys.Add(It->Key)
290 Возвращает OutKeys.Num()
```

<a id="sym-1209404"></a>

## TMAPBASE::GetAllocatedSize

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 300 · function

```
UE_FORCEINLINE_HINT SIZE_T TMAPBASE::GetAllocatedSize() const
```

Возвращает результат Pairs.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Pairs.GetAllocatedSize()
```

<a id="sym-1209405"></a>

## TMAPBASE::CountBytes

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 311 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::CountBytes(FArchive & Ar) const
```

Передаёт управление Pairs.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает Pairs.CountBytes(Ar)
```

<a id="sym-1209406"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 323 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(const KeyType & InKey,const ValueType & InValue)
```

Возвращает результат Emplace с аргументами InKey, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 323–323

```
323 Возвращает Emplace(InKey, InValue)
```

<a id="sym-1209407"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 324 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 324–324

```
324 Возвращает Emplace(InKey, MoveTempIfPossible(InValue))
```

<a id="sym-1209408"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 325 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 325–325

```
325 Возвращает Emplace(MoveTempIfPossible(InKey), InValue)
```

<a id="sym-1209409"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 326 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 326–326

```
326 Возвращает Emplace(MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-1209410"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 329 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,const KeyType & InKey,const ValueType & InValue)
```

Возвращает результат EmplaceByHash с аргументами KeyHash, InKey, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 329–329

```
329 Возвращает EmplaceByHash(KeyHash, InKey, InValue)
```

<a id="sym-1209411"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 330 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 330–330

```
330 Возвращает EmplaceByHash(KeyHash, InKey, MoveTempIfPossible(InValue))
```

<a id="sym-1209412"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 331 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 331–331

```
331 Возвращает EmplaceByHash(KeyHash, MoveTempIfPossible(InKey), InValue)
```

<a id="sym-1209413"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 332 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 332–332

```
332 Возвращает EmplaceByHash(KeyHash, MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-1209414"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 340 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(const KeyType & InKey)
```

Возвращает результат Emplace с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 340–340

```
340 Возвращает Emplace(InKey)
```

<a id="sym-1209415"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 341 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(KeyType && InKey)
```

Границы Ctags · строки 341–341

```
341 Возвращает Emplace(MoveTempIfPossible(InKey))
```

<a id="sym-1209416"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 344 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,const KeyType & InKey)
```

Возвращает результат EmplaceByHash с аргументами KeyHash, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 344–344

```
344 Возвращает EmplaceByHash(KeyHash, InKey)
```

<a id="sym-1209417"></a>

## TMAPBASE::AddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 345 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::AddByHash(uint32 KeyHash,KeyType && InKey)
```

Границы Ctags · строки 345–345

```
345 Возвращает EmplaceByHash(KeyHash, MoveTempIfPossible(InKey))
```

<a id="sym-1209418"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 353 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(const TTuple<KeyType,ValueType> & InKeyValue)
```

Возвращает результат Emplace с аргументами InKeyValue.Key, InKeyValue.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–353

```
353 Возвращает Emplace(InKeyValue.Key, InKeyValue.Value)
```

<a id="sym-1209419"></a>

## TMAPBASE::Add

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 354 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::Add(TTuple<KeyType,ValueType> && InKeyValue)
```

Границы Ctags · строки 354–354

```
354 Возвращает Emplace(MoveTempIfPossible(InKeyValue.Key), MoveTempIfPossible(InKeyValue.Value))
```

<a id="sym-1209420"></a>

## TMAPBASE::Emplace

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 364 · function

```
ValueType & TMAPBASE::Emplace(InitKeyType && InKey,InitValueType && InValue)
```

Границы Ctags · строки 364–369

```
366 Объявляет — const FSetElementId PairId = Pairs.Emplace(TPairInitializer<InitKeyType&&, InitValueType&&>(Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue)));
368 Возвращает Pairs[PairId].Value
```

<a id="sym-1209421"></a>

## TMAPBASE::EmplaceByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 373 · function

```
ValueType & TMAPBASE::EmplaceByHash(uint32 KeyHash,InitKeyType && InKey,InitValueType && InValue)
```

Границы Ctags · строки 373–378

```
375 Объявляет — const FSetElementId PairId = Pairs.EmplaceByHash(KeyHash, TPairInitializer<InitKeyType&&, InitValueType&&>(Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue)));
377 Возвращает Pairs[PairId].Value
```

<a id="sym-1209422"></a>

## TMAPBASE::Emplace

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 387 · function

```
ValueType & TMAPBASE::Emplace(InitKeyType && InKey)
```

Границы Ctags · строки 387–392

```
389 Объявляет — const FSetElementId PairId = Pairs.Emplace(TKeyInitializer<InitKeyType&&>(Forward<InitKeyType>(InKey)));
391 Возвращает Pairs[PairId].Value
```

<a id="sym-1209423"></a>

## TMAPBASE::EmplaceByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 396 · function

```
ValueType & TMAPBASE::EmplaceByHash(uint32 KeyHash,InitKeyType && InKey)
```

Границы Ctags · строки 396–401

```
398 Объявляет — const FSetElementId PairId = Pairs.EmplaceByHash(KeyHash, TKeyInitializer<InitKeyType&&>(Forward<InitKeyType>(InKey)));
400 Возвращает Pairs[PairId].Value
```

<a id="sym-1209424"></a>

## TMAPBASE::Remove

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 409 · function

```
int32 TMAPBASE::Remove(KeyInitType InKey)
```

AST · строки 409–413

```
411 Объявляет — const int32 NumRemovedPairs = Pairs.Remove(InKey);
412 Возвращает NumRemovedPairs
```

<a id="sym-1209425"></a>

## TMAPBASE::RemoveStable

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 415 · function

```
int32 TMAPBASE::RemoveStable(KeyInitType InKey)
```

AST · строки 415–419

```
417 Объявляет — const int32 NumRemovedPairs = Pairs.RemoveStable(InKey);
418 Возвращает NumRemovedPairs
```

<a id="sym-1209426"></a>

## TMAPBASE::RemoveByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 423 · function

```
int32 TMAPBASE::RemoveByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 423–427

```
425 Объявляет — const int32 NumRemovedPairs = Pairs.RemoveByHash(KeyHash, Key);
426 Возвращает NumRemovedPairs
```

<a id="sym-1209427"></a>

## TMAPBASE::Remove

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 433 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::Remove(FSetElementId Id)
```

Передаёт управление Pairs.Remove с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает Pairs.Remove(Id)
```

<a id="sym-1209428"></a>

## TMAPBASE::FindKey

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 448 · function

```
const KeyType * TMAPBASE::FindKey(ValueInitType Value) const
```

AST · строки 448–458

```
450 Цикл — for (typename ElementSetType::TConstIterator PairIt(Pairs); PairIt; ++PairIt)
452   Если (PairIt->Value == Value)
454     Возвращает &PairIt->Key
457 Возвращает nullptr
```

<a id="sym-1209429"></a>

## TMAPBASE::FilterByPredicate

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 468 · function

```
TMAP<KeyType,ValueType,SetAllocator,KeyFuncs> TMAPBASE::FilterByPredicate(Predicate Pred) const
```

AST · строки 468–480

```
470 Объявляет — TMAP<KeyType, ValueType, SetAllocator, KeyFuncs> FilterResults;
471 Вызывает FilterResults.Reserve(Pairs.Num())
472 Перебор — for (const ElementType& Pair : Pairs)
474   Если (Pred(Pair))
476     Вызывает FilterResults.Add(Pair)
479 Возвращает FilterResults
```

<a id="sym-1209430"></a>

## TMAPBASE::Find

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 489 · function

```
ValueType * TMAPBASE::Find(KeyInitType Key)
```

AST · строки 489–497

```
491 Если (auto* Pair = Pairs.Find(Key))
493   Возвращает &Pair->Value
496 Возвращает nullptr
```

<a id="sym-1209431"></a>

## TMAPBASE::Find

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 498 · function

```
UE_FORCEINLINE_HINT const ValueType * TMAPBASE::Find(KeyInitType Key) const
```

AST · строки 498–501

```
500 Возвращает const_cast<TMAPBASE*>(this)->Find(Key)
```

<a id="sym-1209432"></a>

## TMAPBASE::FindByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 505 · function

```
ValueType * TMAPBASE::FindByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 505–513

```
507 Если (auto* Pair = Pairs.FindByHash(KeyHash, Key))
509   Возвращает &Pair->Value
512 Возвращает nullptr
```

<a id="sym-1209433"></a>

## TMAPBASE::FindByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 515 · function

```
UE_FORCEINLINE_HINT const ValueType * TMAPBASE::FindByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 515–518

```
517 Возвращает const_cast<TMAPBASE*>(this)->FindByHash(KeyHash, Key)
```

<a id="sym-1209434"></a>

## TMAPBASE::FindByHashChecked

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 521 · function

```
ValueType & TMAPBASE::FindByHashChecked(uint32 KeyHash,const ComparableKey & Key)
```

Границы Ctags · строки 521–526

```
523 Объявляет — auto* Pair = Pairs.FindByHash(KeyHash, Key);
524 Вызывает check(Pair != nullptr)
525 Возвращает Pair->Value
```

<a id="sym-1209435"></a>

## TMAPBASE::FindByHashChecked

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 528 · function

```
UE_FORCEINLINE_HINT const ValueType & TMAPBASE::FindByHashChecked(uint32 KeyHash,const ComparableKey & Key) const
```

Границы Ctags · строки 528–531

```
530 Возвращает const_cast<TMAPBASE*>(this)->FindByHashChecked(KeyHash, Key)
```

<a id="sym-1209436"></a>

## TMAPBASE::FindId

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 539 · function

```
UE_FORCEINLINE_HINT FSetElementId TMAPBASE::FindId(KeyInitType Key) const
```

Возвращает результат Pairs.FindId с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает Pairs.FindId(Key)
```

<a id="sym-1209437"></a>

## TMAPBASE::FindIdByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 546 · function

```
UE_FORCEINLINE_HINT FSetElementId TMAPBASE::FindIdByHash(uint32 KeyHash,const ComparableKey & Key) const
```

Возвращает результат Pairs.FindIdByHash с аргументами KeyHash, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает Pairs.FindIdByHash(KeyHash, Key)
```

<a id="sym-1209438"></a>

## TMAPBASE::HashKey

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 552 · function

```
UE_FORCEINLINE_HINT uint32 TMAPBASE::HashKey(const KeyType & Key)
```

Возвращает результат KeyFuncs::GetKeyHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает KeyFuncs::GetKeyHash(Key)
```

<a id="sym-1209439"></a>

## TMAPBASE::FindOrAddImpl

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 565 · function

```
ValueType & TMAPBASE::FindOrAddImpl(uint32 KeyHash,InitKeyType && Key)
```

Границы Ctags · строки 565–573

```
567 Если (auto* Pair = Pairs.FindByHash(KeyHash, Key))
569   Возвращает Pair->Value
572 Возвращает AddByHash(KeyHash, Forward<InitKeyType>(Key))
```

<a id="sym-1209440"></a>

## TMAPBASE::FindOrAddImpl

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 584 · function

```
ValueType & TMAPBASE::FindOrAddImpl(uint32 KeyHash,InitKeyType && Key,InitValueType && Value)
```

Границы Ctags · строки 584–592

```
586 Если (auto* Pair = Pairs.FindByHash(KeyHash, Key))
588   Возвращает Pair->Value
591 Возвращает AddByHash(KeyHash, Forward<InitKeyType>(Key), Forward<InitValueType>(Value))
```

<a id="sym-1209441"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 603 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(const KeyType & Key)
```

Границы Ctags · строки 603–603

```
603 Возвращает FindOrAddImpl(HashKey(Key), Key)
```

<a id="sym-1209442"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 604 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(KeyType && Key)
```

Границы Ctags · строки 604–604

```
604 Возвращает FindOrAddImpl(HashKey(Key), MoveTempIfPossible(Key))
```

<a id="sym-1209443"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 607 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,const KeyType & Key)
```

Возвращает результат FindOrAddImpl с аргументами KeyHash, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 607–607

```
607 Возвращает FindOrAddImpl(KeyHash, Key)
```

<a id="sym-1209444"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 608 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,KeyType && Key)
```

Границы Ctags · строки 608–608

```
608 Возвращает FindOrAddImpl(KeyHash, MoveTempIfPossible(Key))
```

<a id="sym-1209445"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 618 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(const KeyType & Key,const ValueType & Value)
```

Границы Ctags · строки 618–618

```
618 Возвращает FindOrAddImpl(HashKey(Key), Key, Value )
```

<a id="sym-1209446"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 619 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(const KeyType & Key,ValueType && Value)
```

Границы Ctags · строки 619–619

```
619 Возвращает FindOrAddImpl(HashKey(Key), Key, MoveTempIfPossible(Value) )
```

<a id="sym-1209447"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 620 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(KeyType && Key,const ValueType & Value)
```

Границы Ctags · строки 620–620

```
620 Возвращает FindOrAddImpl(HashKey(Key), MoveTempIfPossible(Key), Value )
```

<a id="sym-1209448"></a>

## TMAPBASE::FindOrAdd

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 621 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAdd(KeyType && Key,ValueType && Value)
```

Границы Ctags · строки 621–621

```
621 Возвращает FindOrAddImpl(HashKey(Key), MoveTempIfPossible(Key), MoveTempIfPossible(Value) )
```

<a id="sym-1209449"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 624 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,const KeyType & Key,const ValueType & Value)
```

Возвращает результат FindOrAddImpl с аргументами KeyHash, Key, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 624–624

```
624 Возвращает FindOrAddImpl(KeyHash, Key, Value)
```

<a id="sym-1209450"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 625 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,const KeyType & Key,ValueType && Value)
```

Границы Ctags · строки 625–625

```
625 Возвращает FindOrAddImpl(KeyHash, Key, MoveTempIfPossible(Value))
```

<a id="sym-1209451"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 626 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,KeyType && Key,const ValueType & Value)
```

Границы Ctags · строки 626–626

```
626 Возвращает FindOrAddImpl(KeyHash, MoveTempIfPossible(Key), Value)
```

<a id="sym-1209452"></a>

## TMAPBASE::FindOrAddByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 627 · function

```
UE_FORCEINLINE_HINT ValueType & TMAPBASE::FindOrAddByHash(uint32 KeyHash,KeyType && Key,ValueType && Value)
```

Границы Ctags · строки 627–627

```
627 Возвращает FindOrAddImpl(KeyHash, MoveTempIfPossible(Key), MoveTempIfPossible(Value))
```

<a id="sym-1209453"></a>

## TMAPBASE::FindChecked

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 635 · function

```
const ValueType & TMAPBASE::FindChecked(KeyInitType Key) const
```

Границы Ctags · строки 635–640

```
637 Объявляет — const auto* Pair = Pairs.Find(Key);
638 Вызывает check(Pair != nullptr)
639 Возвращает Pair->Value
```

<a id="sym-1209454"></a>

## TMAPBASE::FindChecked

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 648 · function

```
ValueType & TMAPBASE::FindChecked(KeyInitType Key)
```

Границы Ctags · строки 648–653

```
650 Объявляет — auto* Pair = Pairs.Find(Key);
651 Вызывает check(Pair != nullptr)
652 Возвращает Pair->Value
```

<a id="sym-1209455"></a>

## TMAPBASE::FindRef

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 661 · function

```
ValueType TMAPBASE::FindRef(KeyInitType Key) const
```

AST · строки 661–669

```
663 Если (const auto* Pair = Pairs.Find(Key))
665   Возвращает Pair->Value
668 Возвращает ValueType()
```

<a id="sym-1209456"></a>

## TMAPBASE::FindRef

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 678 · function

```
ValueType TMAPBASE::FindRef(KeyInitType Key,ValueType DefaultValue) const
```

AST · строки 678–686

```
680 Если (const auto* Pair = Pairs.Find(Key))
682   Возвращает Pair->Value
685 Возвращает DefaultValue
```

<a id="sym-1209457"></a>

## TMAPBASE::FindArbitraryElement

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 693 · function

```
ElementType * TMAPBASE::FindArbitraryElement()
```

Возвращает результат Pairs.FindArbitraryElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–698

```
697 Возвращает Pairs.FindArbitraryElement()
```

<a id="sym-1209458"></a>

## TMAPBASE::FindArbitraryElement

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 699 · function

```
const ElementType * TMAPBASE::FindArbitraryElement() const
```

AST · строки 699–702

```
701 Возвращает const_cast<TMAPBASE*>(this)->FindArbitraryElement()
```

<a id="sym-1209459"></a>

## TMAPBASE::Contains

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 710 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::Contains(KeyInitType Key) const
```

Возвращает результат Pairs.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает Pairs.Contains(Key)
```

<a id="sym-1209460"></a>

## TMAPBASE::ContainsByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 717 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::ContainsByHash(uint32 KeyHash,const ComparableKey & Key) const
```

Возвращает результат Pairs.ContainsByHash с аргументами KeyHash, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает Pairs.ContainsByHash(KeyHash, Key)
```

<a id="sym-1209461"></a>

## TMAPBASE::Array

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 723 · function

```
TArray<ElementType> TMAPBASE::Array() const
```

Возвращает результат Pairs.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает Pairs.Array()
```

<a id="sym-1209462"></a>

## TMAPBASE::GenerateKeyArray

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 733 · function

```
void TMAPBASE::GenerateKeyArray(TArray<KeyType,Allocator> & OutArray) const
```

AST · строки 733–740

```
735 Вызывает OutArray.Empty(Pairs.Num())
736 Цикл — for (typename ElementSetType::TConstIterator PairIt(Pairs); PairIt; ++PairIt)
738   Вызывает OutArray.Add(PairIt->Key)
```

<a id="sym-1209463"></a>

## TMAPBASE::GenerateValueArray

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 747 · function

```
void TMAPBASE::GenerateValueArray(TArray<ValueType,Allocator> & OutArray) const
```

AST · строки 747–754

```
749 Вызывает OutArray.Empty(Pairs.Num())
750 Цикл — for (typename ElementSetType::TConstIterator PairIt(Pairs); PairIt; ++PairIt)
752   Вызывает OutArray.Add(PairIt->Value)
```

<a id="sym-1209464"></a>

## TMAPBASE::Dump

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 761 · function

```
void TMAPBASE::Dump(FOutputDevice & Ar)
```

Передаёт управление Pairs.Dump с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 761–764

```
763 Вызывает Pairs.Dump(Ar)
```

<a id="sym-1209465"></a>

## TMAPBASE::TCommonBaseIterator::TCommonBaseIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 785 · function

```
UE_FORCEINLINE_HINT TMAPBASE::TCommonBaseIterator::TCommonBaseIterator(const PairItType & InElementIt)
```

AST · строки 785–788

```
786 Инициализирует — : PairIt(InElementIt)
787 Пустое тело функции.
```

<a id="sym-1209466"></a>

## TMAPBASE::TCommonBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 792 · function

```
UE_FORCEINLINE_HINT TCommonBaseIterator & TMAPBASE::TCommonBaseIterator::operator ++()
```

Границы Ctags · строки 792–796

```
794 Операция — ++PairIt
795 Возвращает *this
```

<a id="sym-1209467"></a>

## TMAPBASE::TCommonBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 799 · function

```
UE_FORCEINLINE_HINT TMAPBASE::TCommonBaseIterator::operator bool() const
```

Границы Ctags · строки 799–802

```
801 Возвращает !!PairIt
```

<a id="sym-1209468"></a>

## TMAPBASE::TCommonBaseIterator::operator !

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 804 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::TCommonBaseIterator::operator !() const
```

AST · строки 804–807

```
806 Возвращает !(bool)*this
```

<a id="sym-1209469"></a>

## TMAPBASE::TCommonBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 809 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::TCommonBaseIterator::operator ==(const TCommonBaseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда PairIt и правого операнда Rhs.PairIt.

AST · строки 809–812

```
811 Возвращает PairIt == Rhs.PairIt
```

<a id="sym-1209470"></a>

## TMAPBASE::TCommonBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 813 · function

```
UE_FORCEINLINE_HINT bool TMAPBASE::TCommonBaseIterator::operator !=(const TCommonBaseIterator & Rhs) const
```

Результат определяет оператор != для левого операнда PairIt и правого операнда Rhs.PairIt.

AST · строки 813–816

```
815 Возвращает PairIt != Rhs.PairIt
```

<a id="sym-1209471"></a>

## TMAPBASE::TCommonBaseIterator::Key

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 818 · function

```
UE_FORCEINLINE_HINT ItKeyType & TMAPBASE::TCommonBaseIterator::Key() const
```

Границы Ctags · строки 818–821

```
820 Возвращает PairIt->Key
```

<a id="sym-1209472"></a>

## TMAPBASE::TCommonBaseIterator::Value

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 822 · function

```
UE_FORCEINLINE_HINT ItValueType & TMAPBASE::TCommonBaseIterator::Value() const
```

Границы Ctags · строки 822–825

```
824 Возвращает PairIt->Value
```

<a id="sym-1209473"></a>

## TMAPBASE::TCommonBaseIterator::GetId

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 827 · function

```
UE_FORCEINLINE_HINT FSetElementId TMAPBASE::TCommonBaseIterator::GetId() const
```

Возвращает результат PairIt.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает PairIt.GetId()
```

<a id="sym-1209474"></a>

## TMAPBASE::TCommonBaseIterator::operator *

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 832 · function

```
UE_FORCEINLINE_HINT PairType & TMAPBASE::TCommonBaseIterator::operator *() const
```

Границы Ctags · строки 832–835

```
834 Возвращает *PairIt
```

<a id="sym-1209475"></a>

## TMAPBASE::TCommonBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 836 · function

```
UE_FORCEINLINE_HINT PairType * TMAPBASE::TCommonBaseIterator::operator ->() const
```

AST · строки 836–839

```
838 Возвращает &*PairIt
```

<a id="sym-1209476"></a>

## TMAPBASE::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 856 · function

```
UE_FORCEINLINE_HINT TMAPBASE::TBaseIterator::TBaseIterator(MapType & Map)
```

AST · строки 856–859

```
857 Инициализирует — : Super(PairItType(Map.Pairs))
858 Пустое тело функции.
```

<a id="sym-1209477"></a>

## TMAPBASE::TBaseKeyIterator::TBaseKeyIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 875 · function

```
UE_FORCEINLINE_HINT TMAPBASE::TBaseKeyIterator::TBaseKeyIterator(MapType & Map,KeyArgumentType InKey)
```

AST · строки 875–878

```
876 Инициализирует — : Super(PairItType(Map.Pairs, InKey))
877 Пустое тело функции.
```

<a id="sym-1209478"></a>

## TMAPBASE::WriteMemoryImage

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 885 · function

```
void TMAPBASE::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

Передаёт управление Pairs.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 885–888

```
887 Вызывает Pairs.WriteMemoryImage(Writer)
```

<a id="sym-1209479"></a>

## TMAPBASE::CopyUnfrozen

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 890 · function

```
void TMAPBASE::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

Передаёт управление Pairs.CopyUnfrozen с аргументами Context, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 890–893

```
892 Вызывает Pairs.CopyUnfrozen(Context, Dst)
```

<a id="sym-1209480"></a>

## TMAPBASE::AppendHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 895 · function

```
void TMAPBASE::AppendHash(const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

Передаёт управление ElementSetType::AppendHash с аргументами LayoutParams, Hasher. Сам вызов записан как отдельная инструкция.

AST · строки 895–898

```
897 Вызывает ElementSetType::AppendHash(LayoutParams, Hasher)
```

<a id="sym-1209481"></a>

## TMAPBASE::TIterator::TIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 908 · function

```
TMAPBASE::TIterator::TIterator(TMAPBASE & InMap)
```

AST · строки 908–914

```
909 Инициализирует — : Super(InMap) , Map(InMap) , bElementsHaveBeenRemoved(false) , bRequiresRehashOnRemoval(false)
913 Пустое тело функции.
```

<a id="sym-1209482"></a>

## TMAPBASE::TIterator::TIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 917 · function

```
TMAPBASE::TIterator::TIterator(TMAPBASE & InMap,bool bInRequiresRehashOnRemoval)
```

AST · строки 917–923

```
918 Инициализирует — : Super(InMap.Pairs.CreateIterator()) , Map(InMap) , bElementsHaveBeenRemoved(false) , bRequiresRehashOnRemoval(bInRequiresRehashOnRemoval)
922 Пустое тело функции.
```

<a id="sym-1209483"></a>

## TMAPBASE::TIterator::~TIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 926 · function

```
TMAPBASE::TIterator::~TIterator()
```

AST с фрагментами · строки 926–937

```
928 Если (requires { Map.Pairs.Relax(); })
930   Если (bElementsHaveBeenRemoved && bRequiresRehashOnRemoval)
932     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Map.Pairs.Relax();
934     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1209484"></a>

## TMAPBASE::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 943 · function

```
void TMAPBASE::TIterator::RemoveCurrent()
```

AST · строки 943–947

```
945 Вызывает this->PairIt.RemoveCurrent()
946 Записывает в bElementsHaveBeenRemoved значение true
```

<a id="sym-1209485"></a>

## TMAPBASE::TKeyIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 965 · function

```
UE_FORCEINLINE_HINT void TMAPBASE::TKeyIterator::RemoveCurrent()
```

Передаёт управление this->PairIt.RemoveCurrent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 965–968

```
967 Вызывает this->PairIt.RemoveCurrent()
```

<a id="sym-1209486"></a>

## TMAPBASE::CreateIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 979 · function

```
UE_FORCEINLINE_HINT TIterator TMAPBASE::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает TIterator(*this)
```

<a id="sym-1209487"></a>

## TMAPBASE::CreateConstIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 985 · function

```
UE_FORCEINLINE_HINT TConstIterator TMAPBASE::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает TConstIterator(*this)
```

<a id="sym-1209488"></a>

## TMAPBASE::CreateKeyIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 991 · function

```
UE_FORCEINLINE_HINT TKeyIterator TMAPBASE::CreateKeyIterator(typename TKeyIterator::KeyArgumentType InKey)
```

Возвращает результат TKeyIterator с аргументами *this, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–994

```
993 Возвращает TKeyIterator(*this, InKey)
```

<a id="sym-1209489"></a>

## TMAPBASE::CreateConstKeyIterator

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 997 · function

```
UE_FORCEINLINE_HINT TConstKeyIterator TMAPBASE::CreateConstKeyIterator(typename TConstKeyIterator::KeyArgumentType InKey) const
```

Возвращает результат TConstKeyIterator с аргументами *this, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 997–1000

```
999 Возвращает TConstKeyIterator(*this, InKey)
```

<a id="sym-1209490"></a>

## TMAPBASE::begin

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1009 · function

```
UE_FORCEINLINE_HINT TRangedForIterator TMAPBASE::begin()
```

AST · строки 1009–1009

```
1009 Возвращает TRangedForIterator(Pairs.begin())
```

<a id="sym-1209491"></a>

## TMAPBASE::begin

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1010 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator TMAPBASE::begin() const
```

AST · строки 1010–1010

```
1010 Возвращает TRangedForConstIterator(Pairs.begin())
```

<a id="sym-1209492"></a>

## TMAPBASE::end

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1011 · function

```
UE_FORCEINLINE_HINT TRangedForIterator TMAPBASE::end()
```

AST · строки 1011–1011

```
1011 Возвращает TRangedForIterator(Pairs.end())
```

<a id="sym-1209493"></a>

## TMAPBASE::end

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1012 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator TMAPBASE::end() const
```

AST · строки 1012–1012

```
1012 Возвращает TRangedForConstIterator(Pairs.end())
```

<a id="sym-1209494"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1027 · prototype

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE()
```

Явное объявление · строки 1027–1027

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209495"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1028 · function

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(EConstEval)
```

AST · строки 1028–1031

```
1029 Инициализирует — : Super(ConstEval)
1030 Пустое тело функции.
```

<a id="sym-1209496"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1032 · prototype

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(TSORTABLEMAPBASE &&)
```

Явное объявление · строки 1032–1032

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209497"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1033 · prototype

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(const TSORTABLEMAPBASE &)
```

Явное объявление · строки 1033–1033

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209498"></a>

## TSORTABLEMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1034 · prototype

```
TSORTABLEMAPBASE & TSORTABLEMAPBASE::operator =(TSORTABLEMAPBASE &&)
```

Явное объявление · строки 1034–1034

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209499"></a>

## TSORTABLEMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1035 · prototype

```
TSORTABLEMAPBASE & TSORTABLEMAPBASE::operator =(const TSORTABLEMAPBASE &)
```

Явное объявление · строки 1035–1035

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209500"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1039 · function

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(TSORTABLEMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

AST · строки 1039–1042

```
1040 Инициализирует — : Super(MoveTemp(Other))
1041 Пустое тело функции.
```

<a id="sym-1209501"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1046 · function

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(const TSORTABLEMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

AST · строки 1046–1049

```
1047 Инициализирует — : Super(Other)
1048 Пустое тело функции.
```

<a id="sym-1209502"></a>

## TSORTABLEMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1053 · function

```
TSORTABLEMAPBASE & TSORTABLEMAPBASE::operator =(TSORTABLEMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

Границы Ctags · строки 1053–1057

```
1055 Операция — (Super&)*this = MoveTemp(Other)
1056 Возвращает *this
```

<a id="sym-1209503"></a>

## TSORTABLEMAPBASE::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1061 · function

```
TSORTABLEMAPBASE & TSORTABLEMAPBASE::operator =(const TSORTABLEMAPBASE<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

Границы Ctags · строки 1061–1065

```
1063 Операция — (Super&)*this = Other
1064 Возвращает *this
```

<a id="sym-1209504"></a>

## TSORTABLEMAPBASE::TSORTABLEMAPBASE

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1073 · function

```
TSORTABLEMAPBASE::TSORTABLEMAPBASE(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 1073–1076

```
1074 Инициализирует — : Super(Tag)
1075 Пустое тело функции.
```

<a id="sym-1209505"></a>

## TSORTABLEMAPBASE::operator ==

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1077 · function

```
bool TSORTABLEMAPBASE::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

AST · строки 1077–1080

```
1079 Возвращает Super::operator==(Tag)
```

<a id="sym-1209506"></a>

## TSORTABLEMAPBASE::KeySort

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1091 · function

```
UE_FORCEINLINE_HINT void TSORTABLEMAPBASE::KeySort(const PREDICATE_CLASS & Predicate)
```

AST · строки 1091–1094

```
1093 Вызывает Super::Pairs.Sort(FKeyComparisonClass<PREDICATE_CLASS>(Predicate))
```

<a id="sym-1209507"></a>

## TSORTABLEMAPBASE::KeyStableSort

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1101 · function

```
UE_FORCEINLINE_HINT void TSORTABLEMAPBASE::KeyStableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 1101–1104

```
1103 Вызывает Super::Pairs.StableSort(FKeyComparisonClass<PREDICATE_CLASS>(Predicate))
```

<a id="sym-1209508"></a>

## TSORTABLEMAPBASE::ValueSort

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1111 · function

```
UE_FORCEINLINE_HINT void TSORTABLEMAPBASE::ValueSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 1111–1114

```
1113 Вызывает Super::Pairs.Sort(FValueComparisonClass<PREDICATE_CLASS>(Predicate))
```

<a id="sym-1209509"></a>

## TSORTABLEMAPBASE::ValueStableSort

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1121 · function

```
UE_FORCEINLINE_HINT void TSORTABLEMAPBASE::ValueStableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 1121–1124

```
1123 Вызывает Super::Pairs.StableSort(FValueComparisonClass<PREDICATE_CLASS>(Predicate))
```

<a id="sym-1209510"></a>

## TSORTABLEMAPBASE::SortFreeList

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1131 · function

```
void TSORTABLEMAPBASE::SortFreeList()
```

Передаёт управление Super::Pairs.SortFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1131–1134

```
1133 Вызывает Super::Pairs.SortFreeList()
```

<a id="sym-1209511"></a>

## TSORTABLEMAPBASE::FKeyComparisonClass::FKeyComparisonClass

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1146 · function

```
UE_FORCEINLINE_HINT TSORTABLEMAPBASE::FKeyComparisonClass::FKeyComparisonClass(const PREDICATE_CLASS & InPredicate)
```

Границы Ctags · строки 1146–1149

```
1148 Пустое тело функции.
```

<a id="sym-1209512"></a>

## TSORTABLEMAPBASE::FKeyComparisonClass::operator ()

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1151 · function

```
bool TSORTABLEMAPBASE::FKeyComparisonClass::operator ()(const typename Super::ElementType & A,const typename Super::ElementType & B) const
```

Возвращает результат Predicate с аргументами A.Key, B.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1154

```
1153 Возвращает Predicate(A.Key, B.Key)
```

<a id="sym-1209513"></a>

## TSORTABLEMAPBASE::FValueComparisonClass::FValueComparisonClass

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1165 · function

```
UE_FORCEINLINE_HINT TSORTABLEMAPBASE::FValueComparisonClass::FValueComparisonClass(const PREDICATE_CLASS & InPredicate)
```

Границы Ctags · строки 1165–1168

```
1167 Пустое тело функции.
```

<a id="sym-1209514"></a>

## TSORTABLEMAPBASE::FValueComparisonClass::operator ()

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1170 · function

```
bool TSORTABLEMAPBASE::FValueComparisonClass::operator ()(const typename Super::ElementType & A,const typename Super::ElementType & B) const
```

Возвращает результат Predicate с аргументами A.Value, B.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает Predicate(A.Value, B.Value)
```

<a id="sym-1209515"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1195 · prototype

```
TMAP::TMAP()
```

Явное объявление · строки 1195–1195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209516"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1196 · function

```
TMAP::TMAP(EConstEval)
```

AST · строки 1196–1199

```
1197 Инициализирует — : Super(ConstEval)
1198 Пустое тело функции.
```

<a id="sym-1209517"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1200 · prototype

```
TMAP::TMAP(TMAP &&)
```

Явное объявление · строки 1200–1200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209518"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1201 · prototype

```
TMAP::TMAP(const TMAP &)
```

Явное объявление · строки 1201–1201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209519"></a>

## TMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1202 · prototype

```
TMAP & TMAP::operator =(TMAP &&)
```

Явное объявление · строки 1202–1202

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209520"></a>

## TMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1203 · prototype

```
TMAP & TMAP::operator =(const TMAP &)
```

Явное объявление · строки 1203–1203

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209521"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1207 · function

```
TMAP::TMAP(TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

AST · строки 1207–1210

```
1208 Инициализирует — : Super(MoveTemp(Other))
1209 Пустое тело функции.
```

<a id="sym-1209522"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1214 · function

```
TMAP::TMAP(const TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

AST · строки 1214–1217

```
1215 Инициализирует — : Super(Other)
1216 Пустое тело функции.
```

<a id="sym-1209523"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1220 · function

```
TMAP::TMAP(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

AST · строки 1220–1227

```
1222 Вызывает this->Reserve((int32)InitList.size())
1223 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
1225   Вызывает this->Add(Element.Key, Element.Value)
```

<a id="sym-1209524"></a>

## TMAP::TMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1235 · function

```
TMAP::TMAP(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 1235–1238

```
1236 Инициализирует — : Super(Tag)
1237 Пустое тело функции.
```

<a id="sym-1209525"></a>

## TMAP::operator ==

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1239 · function

```
bool TMAP::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

AST · строки 1239–1242

```
1241 Возвращает Super::operator==(Tag)
```

<a id="sym-1209526"></a>

## TMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1249 · function

```
TMAP & TMAP::operator =(TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

Границы Ctags · строки 1249–1253

```
1251 Операция — (Super&)*this = MoveTemp(Other)
1252 Возвращает *this
```

<a id="sym-1209527"></a>

## TMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1257 · function

```
TMAP & TMAP::operator =(const TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

Границы Ctags · строки 1257–1261

```
1259 Операция — (Super&)*this = Other
1260 Возвращает *this
```

<a id="sym-1209528"></a>

## TMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1264 · function

```
TMAP & TMAP::operator =(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

Границы Ctags · строки 1264–1272

```
1266 Вызывает this->Empty((int32)InitList.size())
1267 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
1269   Вызывает this->Add(Element.Key, Element.Value)
1271 Возвращает *this
```

<a id="sym-1209529"></a>

## TMAP::RemoveAndCopyValue

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1282 · function

```
bool TMAP::RemoveAndCopyValue(KeyInitType Key,ValueType & OutRemovedValue)
```

AST · строки 1282–1293

```
1284 Объявляет — const FSetElementId PairId = Super::Pairs.FindId(Key);
1285 Если (!PairId.IsValidId())
1287   Возвращает false
1290 Записывает в OutRemovedValue значение MoveTempIfPossible(Super::Pairs[PairId].Value)
1291 Вызывает Super::Pairs.Remove(PairId)
1292 Возвращает true
```

<a id="sym-1209530"></a>

## TMAP::RemoveAndCopyValueStable

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1296 · function

```
bool TMAP::RemoveAndCopyValueStable(KeyInitType Key,ValueType & OutRemovedValue)
```

AST · строки 1296–1307

```
1298 Объявляет — const FSetElementId PairId = Super::Pairs.FindId(Key);
1299 Если (!PairId.IsValidId())
1301   Возвращает false
1304 Записывает в OutRemovedValue значение MoveTempIfPossible(Super::Pairs[PairId].Value)
1305 Вызывает Super::Pairs.RemoveStable(PairId)
1306 Возвращает true
```

<a id="sym-1209531"></a>

## TMAP::RemoveAndCopyValueByHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1311 · function

```
bool TMAP::RemoveAndCopyValueByHash(uint32 KeyHash,const ComparableKey & Key,ValueType & OutRemovedValue)
```

AST · строки 1311–1322

```
1313 Объявляет — const FSetElementId PairId = Super::Pairs.FindIdByHash(KeyHash, Key);
1314 Если (!PairId.IsValidId())
1316   Возвращает false
1319 Записывает в OutRemovedValue значение MoveTempIfPossible(Super::Pairs[PairId].Value)
1320 Вызывает Super::Pairs.Remove(PairId)
1321 Возвращает true
```

<a id="sym-1209532"></a>

## TMAP::FindAndRemoveChecked

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1332 · function

```
ValueType TMAP::FindAndRemoveChecked(KeyInitType Key)
```

AST · строки 1332–1339

```
1334 Объявляет — const FSetElementId PairId = Super::Pairs.FindId(Key);
1335 Вызывает check(PairId.IsValidId())
1336 Объявляет — ValueType Result = MoveTempIfPossible(Super::Pairs[PairId].Value);
1337 Вызывает Super::Pairs.Remove(PairId)
1338 Возвращает Result
```

<a id="sym-1209533"></a>

## TMAP::Append

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1348 · function

```
void TMAP::Append(TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && OtherMap)
```

AST · строки 1348–1357

```
1350 Вызывает this->Reserve(this->Num() + OtherMap.Num())
1351 Перебор — for (auto& Pair : OtherMap)
1353   Вызывает this->Add(MoveTempIfPossible(Pair.Key), MoveTempIfPossible(Pair.Value))
1356 Вызывает OtherMap.Reset()
```

<a id="sym-1209534"></a>

## TMAP::Append

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1366 · function

```
void TMAP::Append(const TMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & OtherMap)
```

AST · строки 1366–1373

```
1368 Вызывает this->Reserve(this->Num() + OtherMap.Num())
1369 Перебор — for (auto& Pair : OtherMap)
1371   Вызывает this->Add(Pair.Key, Pair.Value)
```

<a id="sym-1209535"></a>

## TMAP::operator []

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1375 · function

```
UE_FORCEINLINE_HINT ValueType & TMAP::operator [](KeyInitType Key)
```

Возвращает результат this->FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1375–1378

```
1377 Возвращает this->FindChecked(Key)
```

<a id="sym-1209536"></a>

## TMAP::operator []

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1379 · function

```
UE_FORCEINLINE_HINT const ValueType & TMAP::operator [](KeyInitType Key) const
```

Возвращает результат this->FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1379–1382

```
1381 Возвращает this->FindChecked(Key)
```

<a id="sym-1209537"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1388 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TMAP<KeyType,ValueType,SetAllocator,KeyFuncs> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1209538"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1394 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TMAP<KeyType,ValueType,SetAllocator,KeyFuncs> & Object,void * OutDst)
```

AST · строки 1394–1398

```
1396 Вызывает Object.CopyUnfrozen(Context, OutDst)
1397 Возвращает sizeof(Object)
```

<a id="sym-1209539"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1401 · function

```
uint32 Freeze::IntrinsicAppendHash(const TMAP<KeyType,ValueType,SetAllocator,KeyFuncs> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1401–1405

```
1403 Вызывает TMAP<KeyType, ValueType, SetAllocator, KeyFuncs>::AppendHash(LayoutParams, Hasher)
1404 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1209540"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1421 · prototype

```
TMULTIMAP::TMULTIMAP()
```

Явное объявление · строки 1421–1421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209541"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1422 · prototype

```
TMULTIMAP::TMULTIMAP(TMULTIMAP &&)
```

Явное объявление · строки 1422–1422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209542"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1423 · prototype

```
TMULTIMAP::TMULTIMAP(const TMULTIMAP &)
```

Явное объявление · строки 1423–1423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209543"></a>

## TMULTIMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1424 · prototype

```
TMULTIMAP & TMULTIMAP::operator =(TMULTIMAP &&)
```

Явное объявление · строки 1424–1424

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209544"></a>

## TMULTIMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1425 · prototype

```
TMULTIMAP & TMULTIMAP::operator =(const TMULTIMAP &)
```

Явное объявление · строки 1425–1425

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209545"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1429 · function

```
TMULTIMAP::TMULTIMAP(TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

AST · строки 1429–1432

```
1430 Инициализирует — : Super(MoveTemp(Other))
1431 Пустое тело функции.
```

<a id="sym-1209546"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1436 · function

```
TMULTIMAP::TMULTIMAP(const TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

AST · строки 1436–1439

```
1437 Инициализирует — : Super(Other)
1438 Пустое тело функции.
```

<a id="sym-1209547"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1442 · function

```
TMULTIMAP::TMULTIMAP(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

AST · строки 1442–1449

```
1444 Вызывает this->Reserve((int32)InitList.size())
1445 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
1447   Вызывает this->Add(Element.Key, Element.Value)
```

<a id="sym-1209548"></a>

## TMULTIMAP::TMULTIMAP

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1457 · function

```
TMULTIMAP::TMULTIMAP(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 1457–1460

```
1458 Инициализирует — : Super(Tag)
1459 Пустое тело функции.
```

<a id="sym-1209549"></a>

## TMULTIMAP::operator ==

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1461 · function

```
bool TMULTIMAP::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

AST · строки 1461–1464

```
1463 Возвращает Super::operator==(Tag)
```

<a id="sym-1209550"></a>

## TMULTIMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1471 · function

```
TMULTIMAP & TMULTIMAP::operator =(TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && Other)
```

Границы Ctags · строки 1471–1475

```
1473 Операция — (Super&)*this = MoveTemp(Other)
1474 Возвращает *this
```

<a id="sym-1209551"></a>

## TMULTIMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1479 · function

```
TMULTIMAP & TMULTIMAP::operator =(const TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & Other)
```

Границы Ctags · строки 1479–1483

```
1481 Операция — (Super&)*this = Other
1482 Возвращает *this
```

<a id="sym-1209552"></a>

## TMULTIMAP::operator =

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1486 · function

```
TMULTIMAP & TMULTIMAP::operator =(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

Границы Ctags · строки 1486–1494

```
1488 Вызывает this->Empty((int32)InitList.size())
1489 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
1491   Вызывает this->Add(Element.Key, Element.Value)
1493 Возвращает *this
```

<a id="sym-1209553"></a>

## TMULTIMAP::MultiFind

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1503 · function

```
void TMULTIMAP::MultiFind(KeyInitType Key,TArray<ValueType,Allocator> & OutValues,bool bMaintainOrder=false) const
```

AST · строки 1503–1514

```
1505 Цикл — for (typename Super::ElementSetType::TConstKeyIterator It(Super::Pairs, Key); It; ++It)
1507   Вызывает OutValues.Add(It->Value)
1510 Если (bMaintainOrder)
1512   Вызывает Algo::Reverse(OutValues)
```

<a id="sym-1209554"></a>

## TMULTIMAP::MultiFindPointer

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1524 · function

```
void TMULTIMAP::MultiFindPointer(KeyInitType Key,TArray<const ValueType *,Allocator> & OutValues,bool bMaintainOrder=false) const
```

AST · строки 1524–1535

```
1526 Цикл — for (typename Super::ElementSetType::TConstKeyIterator It(Super::Pairs, Key); It; ++It)
1528   Вызывает OutValues.Add(&It->Value)
1531 Если (bMaintainOrder)
1533   Вызывает Algo::Reverse(OutValues)
```

<a id="sym-1209555"></a>

## TMULTIMAP::MultiFindPointer

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1536 · function

```
void TMULTIMAP::MultiFindPointer(KeyInitType Key,TArray<ValueType *,Allocator> & OutValues,bool bMaintainOrder=false)
```

AST · строки 1536–1547

```
1538 Цикл — for (typename Super::ElementSetType::TKeyIterator It(Super::Pairs, Key); It; ++It)
1540   Вызывает OutValues.Add(&It->Value)
1543 Если (bMaintainOrder)
1545   Вызывает Algo::Reverse(OutValues)
```

<a id="sym-1209556"></a>

## TMULTIMAP::AddUnique

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1558 · function

```
UE_FORCEINLINE_HINT ValueType & TMULTIMAP::AddUnique(const KeyType & InKey,const ValueType & InValue)
```

Возвращает результат EmplaceUnique с аргументами InKey, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1558–1558

```
1558 Возвращает EmplaceUnique(InKey, InValue)
```

<a id="sym-1209557"></a>

## TMULTIMAP::AddUnique

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1559 · function

```
UE_FORCEINLINE_HINT ValueType & TMULTIMAP::AddUnique(const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 1559–1559

```
1559 Возвращает EmplaceUnique(InKey, MoveTempIfPossible(InValue))
```

<a id="sym-1209558"></a>

## TMULTIMAP::AddUnique

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1560 · function

```
UE_FORCEINLINE_HINT ValueType & TMULTIMAP::AddUnique(KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 1560–1560

```
1560 Возвращает EmplaceUnique(MoveTempIfPossible(InKey), InValue)
```

<a id="sym-1209559"></a>

## TMULTIMAP::AddUnique

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1561 · function

```
UE_FORCEINLINE_HINT ValueType & TMULTIMAP::AddUnique(KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 1561–1561

```
1561 Возвращает EmplaceUnique(MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-1209560"></a>

## TMULTIMAP::EmplaceUnique

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1575 · function

```
ValueType & TMULTIMAP::EmplaceUnique(InitKeyType && InKey,InitValueType && InValue)
```

Границы Ctags · строки 1575–1584

```
1577 Если (ValueType* Found = FindPair(InKey, InValue))
1579   Возвращает *Found
1583 Возвращает Super::Add(Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue))
```

<a id="sym-1209561"></a>

## TMULTIMAP::Remove

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1592 · function

```
UE_FORCEINLINE_HINT int32 TMULTIMAP::Remove(KeyInitType InKey)
```

Возвращает результат Super::Remove с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1592–1595

```
1594 Возвращает Super::Remove(InKey)
```

<a id="sym-1209562"></a>

## TMULTIMAP::Remove

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1604 · function

```
int32 TMULTIMAP::Remove(KeyInitType InKey,ValueInitType InValue)
```

AST · строки 1604–1618

```
1607 Объявляет — int32 NumRemovedPairs = 0;
1608 Цикл — for (typename Super::ElementSetType::TKeyIterator It(Super::Pairs, InKey); It; ++It)
1611   Если (It->Value == InValue)
1613     Вызывает It.RemoveCurrent()
1614     Операция — ++NumRemovedPairs
1617 Возвращает NumRemovedPairs
```

<a id="sym-1209563"></a>

## TMULTIMAP::RemoveSingle

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1627 · function

```
int32 TMULTIMAP::RemoveSingle(KeyInitType InKey,ValueInitType InValue)
```

AST · строки 1627–1644

```
1630 Объявляет — int32 NumRemovedPairs = 0;
1631 Цикл — for (typename Super::ElementSetType::TKeyIterator It(Super::Pairs, InKey); It; ++It)
1634   Если (It->Value == InValue)
1636     Вызывает It.RemoveCurrent()
1637     Операция — ++NumRemovedPairs
1640     Выходит из ближайшего цикла или switch — break;
1643 Возвращает NumRemovedPairs
```

<a id="sym-1209564"></a>

## TMULTIMAP::RemoveSingleStable

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1653 · function

```
bool TMULTIMAP::RemoveSingleStable(KeyInitType InKey,ValueInitType InValue)
```

AST · строки 1653–1664

```
1655 Цикл — for (typename Super::ElementSetType::TKeyIterator It(Super::Pairs, InKey); It; ++It)
1657   Если (It->Value == InValue)
1659     Вызывает Super::Pairs.RemoveStable(It.GetId())
1660     Возвращает true
1663 Возвращает false
```

<a id="sym-1209565"></a>

## TMULTIMAP::FindPair

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1674 · function

```
UE_FORCEINLINE_HINT const ValueType * TMULTIMAP::FindPair(KeyInitType Key,ValueInitType Value) const
```

AST · строки 1674–1677

```
1676 Возвращает const_cast<TMULTIMAP*>(this)->FindPair(Key, Value)
```

<a id="sym-1209566"></a>

## TMULTIMAP::FindPair

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1687 · function

```
ValueType * TMULTIMAP::FindPair(KeyInitType Key,ValueInitType Value)
```

AST · строки 1687–1700

```
1690 Цикл — for (typename Super::ElementSetType::TKeyIterator It(Super::Pairs, Key); It; ++It)
1693   Если (It->Value == Value)
1695     Возвращает &It->Value
1699 Возвращает nullptr
```

<a id="sym-1209567"></a>

## TMULTIMAP::Num

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1703 · function

```
int32 TMULTIMAP::Num(KeyInitType Key) const
```

AST · строки 1703–1712

```
1706 Объявляет — int32 NumMatchingPairs = 0;
1707 Цикл — for (typename Super::ElementSetType::TConstKeyIterator It(Super::Pairs, Key); It; ++It)
1709   Операция — ++NumMatchingPairs
1711 Возвращает NumMatchingPairs
```

<a id="sym-1209568"></a>

## TMULTIMAP::Num

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1715 · function

```
UE_FORCEINLINE_HINT int32 TMULTIMAP::Num() const
```

Возвращает результат Super::Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1715–1718

```
1717 Возвращает Super::Num()
```

<a id="sym-1209569"></a>

## TMULTIMAP::Append

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1727 · function

```
void TMULTIMAP::Append(TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> && OtherMultiMap)
```

AST · строки 1727–1736

```
1729 Вызывает this->Reserve(this->Num() + OtherMultiMap.Num())
1730 Перебор — for (auto& Pair : OtherMultiMap)
1732   Вызывает this->Add(MoveTempIfPossible(Pair.Key), MoveTempIfPossible(Pair.Value))
1735 Вызывает OtherMultiMap.Reset()
```

<a id="sym-1209570"></a>

## TMULTIMAP::Append

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1745 · function

```
void TMULTIMAP::Append(const TMULTIMAP<KeyType,ValueType,OtherSetAllocator,KeyFuncs> & OtherMultiMap)
```

AST · строки 1745–1752

```
1747 Вызывает this->Reserve(this->Num() + OtherMultiMap.Num())
1748 Перебор — for (auto& Pair : OtherMultiMap)
1750   Вызывает this->Add(Pair.Key, Pair.Value)
```

<a id="sym-1209571"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1758 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TMULTIMAP<KeyType,ValueType,SetAllocator,KeyFuncs> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1758–1761

```
1760 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1209572"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1764 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TMULTIMAP<KeyType,ValueType,SetAllocator,KeyFuncs> & Object,void * OutDst)
```

AST · строки 1764–1768

```
1766 Вызывает Object.CopyUnfrozen(Context, OutDst)
1767 Возвращает sizeof(Object)
```

<a id="sym-1209573"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1771 · function

```
uint32 Freeze::IntrinsicAppendHash(const TMULTIMAP<KeyType,ValueType,SetAllocator,KeyFuncs> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1771–1775

```
1773 Вызывает TMULTIMAP<KeyType, ValueType, SetAllocator, KeyFuncs>::AppendHash(LayoutParams, Hasher)
1774 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1209574"></a>

## TMAPPRIVATEFRIEND::Serialize

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1786 · function

```
FArchive & TMAPPRIVATEFRIEND::Serialize(FArchive & Ar,TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & Map)
```

Границы Ctags · строки 1786–1790

```
1788 Операция — Ar << Map.Pairs
1789 Возвращает Ar
```

<a id="sym-1209575"></a>

## TMAPPRIVATEFRIEND::SerializeStructured

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1793 · function

```
UE_FORCEINLINE_HINT void TMAPPRIVATEFRIEND::SerializeStructured(FStructuredArchive::FSlot Slot,TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & InMap)
```

AST · строки 1793–1829

```
1827 Операция — Slot << InMap.Pairs
```

<a id="sym-1209576"></a>

## TMAPPRIVATEFRIEND::LegacyCompareEqual

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1832 · function

```
bool TMAPPRIVATEFRIEND::LegacyCompareEqual(const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & A,const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & B)
```

Возвращает результат TSetPrivateFriend::LegacyCompareEqual с аргументами A.Pairs, B.Pairs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1832–1835

```
1834 Возвращает TSetPrivateFriend::LegacyCompareEqual(A.Pairs, B.Pairs)
```

<a id="sym-1209577"></a>

## operator <<

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1840 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & Map)
```

Возвращает результат TMAPPRIVATEFRIEND::Serialize с аргументами Ar, Map. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1840–1843

```
1842 Возвращает TMAPPRIVATEFRIEND::Serialize(Ar, Map)
```

<a id="sym-1209578"></a>

## operator <<

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1847 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchive::FSlot Slot,TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & InMap)
```

Передаёт управление TMAPPRIVATEFRIEND::SerializeStructured с аргументами Slot, InMap. Сам вызов записан как отдельная инструкция.

AST · строки 1847–1850

```
1849 Вызывает TMAPPRIVATEFRIEND::SerializeStructured(Slot, InMap)
```

<a id="sym-1209579"></a>

## LegacyCompareEqual

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1854 · function

```
bool LegacyCompareEqual(const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & A,const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & B)
```

Возвращает результат TMAPPRIVATEFRIEND::LegacyCompareEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает TMAPPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1209580"></a>

## LegacyCompareNotEqual

Source/Runtime/Core/Public/Containers/Map.h.inl, строка 1859 · function

```
bool LegacyCompareNotEqual(const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & A,const TMAPBASE<KeyType,ValueType,SetAllocator,KeyFuncs> & B)
```

AST · строки 1859–1862

```
1861 Возвращает !TMAPPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1209581"></a>

## TMapBuilder::TMapBuilder

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 21 · function

```
TMapBuilder::TMapBuilder()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1209582"></a>

## TMapBuilder::TMapBuilder

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 31 · function

```
TMapBuilder::TMapBuilder(const TMap<KeyType,ValueType,OtherAllocator> & InMap)
```

AST · строки 31–34

```
32 Инициализирует — : Map(InMap)
33 Пустое тело функции.
```

<a id="sym-1209583"></a>

## TMapBuilder::Add

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 45 · function

```
TMapBuilder & TMapBuilder::Add(KeyType InKey,ValueType InValue)
```

Границы Ctags · строки 45–50

```
47 Вызывает Map.Add(InKey, InValue)
49 Возвращает *this
```

<a id="sym-1209584"></a>

## TMapBuilder::Append

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 58 · function

```
TMapBuilder & TMapBuilder::Append(const TMap<KeyType,ValueType,SetAllocator> & OtherMap)
```

Границы Ctags · строки 58–63

```
60 Вызывает Map.Append(OtherMap)
62 Возвращает *this
```

<a id="sym-1209585"></a>

## TMapBuilder::Build

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 72 · function

```
TMap<KeyType,ValueType,SetAllocator> TMapBuilder::Build()
```

AST · строки 72–75

```
74 Возвращает Map
```

<a id="sym-1209586"></a>

## TMapBuilder::operator TMap<KeyType,ValueType,SetAllocator>

Source/Runtime/Core/Public/Containers/MapBuilder.h, строка 82 · function

```
TMapBuilder::operator TMap<KeyType,ValueType,SetAllocator>()
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает Build()
```

<a id="sym-1209587"></a>

## TMpscQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 23 · prototype

```
TMpscQueue::UE_NONCOPYABLE(TMpscQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1209588"></a>

## TMpscQueue::TMpscQueue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 25 · function

```
TMpscQueue::TMpscQueue()
```

AST · строки 25–27

```
25 Инициализирует — : TMpscQueue(::new(AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode)
26 Пустое тело функции.
```

<a id="sym-1209589"></a>

## TMpscQueue::~TMpscQueue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 29 · function

```
TMpscQueue::~TMpscQueue()
```

AST · строки 29–44

```
31 Объявляет — FNode* Next = Tail->Next.load(std::memory_order_relaxed);
34 Вызывает AllocatorType::Free(Tail)
36 Цикл с условием — while (Next != nullptr)
38   Записывает в Tail значение Next
39   Записывает в Next значение Tail->Next.load(std::memory_order_relaxed)
41   Вызывает DestructItem((ElementType*)&Tail->Value)
42   Вызывает AllocatorType::Free(Tail)
```

<a id="sym-1209590"></a>

## TMpscQueue::Enqueue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 47 · function

```
void TMpscQueue::Enqueue(ArgTypes &&...Args)
```

AST · строки 47–56

```
49 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(MpscQueue)
51 Объявляет — FNode* New = ::new(AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode;
52 Операция — ::new ((void*)&New->Value) ElementType(Forward<ArgTypes>(Args)...)
54 Объявляет — FNode* Prev = Head.exchange(New, std::memory_order_acq_rel);
55 Вызывает Prev->Next.store(New, std::memory_order_release)
```

<a id="sym-1209591"></a>

## TMpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 58 · function

```
TOptional<ElementType> TMpscQueue::Dequeue()
```

AST · строки 58–77

```
60 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(MpscQueue)
62 Объявляет — FNode* Next = Tail->Next.load(std::memory_order_acquire);
64 Если (Next == nullptr)
66   Возвращает {}
69 Объявляет — ElementType* ValuePtr = (ElementType*)&Next->Value;
70 Объявляет — TOptional<ElementType> Res{ MoveTemp(*ValuePtr) };
71 Вызывает DestructItem(ValuePtr)
73 Вызывает AllocatorType::Free(Tail)
75 Записывает в Tail значение Next
76 Возвращает Res
```

<a id="sym-1209592"></a>

## TMpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 79 · function

```
bool TMpscQueue::Dequeue(ElementType & OutElem)
```

AST · строки 79–91

```
81 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(MpscQueue)
83 Объявляет — TOptional<ElementType> LocalElement = Dequeue();
84 Если (LocalElement.IsSet())
86   Записывает в OutElem значение MoveTempIfPossible(LocalElement.GetValue())
87   Возвращает true
90 Возвращает false
```

<a id="sym-1209593"></a>

## TMpscQueue::Peek

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 96 · function

```
ElementType * TMpscQueue::Peek() const
```

AST · строки 96–108

```
98 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(MpscQueue)
100 Объявляет — FNode* Next = Tail->Next.load(std::memory_order_acquire);
102 Если (Next == nullptr)
104   Возвращает nullptr
107 Возвращает (ElementType*)&Next->Value
```

<a id="sym-1209594"></a>

## TMpscQueue::IsEmpty

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 110 · function

```
bool TMpscQueue::IsEmpty() const
```

AST · строки 110–115

```
112 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(MpscQueue)
114 Возвращает Tail->Next.load(std::memory_order_acquire) == nullptr
```

<a id="sym-1209595"></a>

## TMpscQueue::TMpscQueue

Source/Runtime/Core/Public/Containers/MpscQueue.h, строка 124 · function

```
TMpscQueue::TMpscQueue(FNode * Sentinel)
```

AST · строки 124–126

```
124 Инициализирует — : Head(Sentinel), Tail(Sentinel)
125 Пустое тело функции.
```

<a id="sym-1209596"></a>

## UE::Core::PagedArray::Private::TIteratorBase::TIteratorBase

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 51 · prototype

```
UE::Core::PagedArray::Private::TIteratorBase::TIteratorBase()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209597"></a>

## UE::Core::PagedArray::Private::TIteratorBase::TIteratorBase

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 57 · function

```
UE::Core::PagedArray::Private::TIteratorBase::TIteratorBase(InPageType * Data,SizeType Offset)
```

AST · строки 57–60

```
58 Инициализирует — : Data(Data), PageIndex(Offset / PageTraits::Capacity), PageOffset(Offset % PageTraits::Capacity)
59 Пустое тело функции.
```

<a id="sym-1209598"></a>

## UE::Core::PagedArray::Private::TIteratorBase::Dereference

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 62 · function

```
UE_FORCEINLINE_HINT ElementType & UE::Core::PagedArray::Private::TIteratorBase::Dereference() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Data[PageIndex][PageOffset]
```

<a id="sym-1209599"></a>

## UE::Core::PagedArray::Private::TIteratorBase::Increment

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 67 · function

```
void UE::Core::PagedArray::Private::TIteratorBase::Increment()
```

AST · строки 67–74

```
69 Если (++PageOffset == PageTraits::Capacity)
71   Записывает в PageOffset значение 0
72   Операция — ++PageIndex
```

<a id="sym-1209600"></a>

## UE::Core::PagedArray::Private::TIteratorBase::Equals

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 76 · function

```
UE_FORCEINLINE_HINT bool UE::Core::PagedArray::Private::TIteratorBase::Equals(const TIteratorBase & Other) const
```

AST · строки 76–79

```
78 Возвращает Data == Other.Data && PageIndex == Other.PageIndex && PageOffset == Other.PageOffset
```

<a id="sym-1209601"></a>

## UE::Core::PagedArray::Private::Serialize

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 92 · function

```
FArchive & UE::Core::PagedArray::Private::Serialize(FArchive & Ar,TPagedArray<ElementType,PageSizeInBytes,AllocatorType> & InOutPagedArray)
```

Границы Ctags · строки 92–118

```
94 Операция — using SizeType = typename AllocatorType::SizeType;
96 Вызывает InOutPagedArray.CountBytes(Ar)
98 Объявляет — SizeType NumElements = InOutPagedArray.Num();
99 Операция — Ar << NumElements
101 Если (Ar.IsLoading())
103   Вызывает InOutPagedArray.Empty(NumElements)
105   Цикл — for (SizeType ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
107     Операция — Ar << InOutPagedArray.Emplace_GetRef()
110 Иначе
112   Перебор — for (ElementType& Element : InOutPagedArray)
114     Операция — Ar << Element
117 Возвращает Ar
```

<a id="sym-1209602"></a>

## UE::Core::PagedArray::Private::SerializeStructured

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 122 · function

```
void UE::Core::PagedArray::Private::SerializeStructured(FStructuredArchive::FSlot Slot,TPagedArray<ElementType,PageSizeInBytes,AllocatorType> & InOutPagedArray)
```

AST · строки 122–144

```
124 Объявляет — int32 NumElements = InOutPagedArray.Num();
125 Объявляет — FStructuredArchive::FArray Array = Slot.EnterArray(NumElements);
126 Если (Slot.GetUnderlyingArchive().IsLoading())
128   Вызывает InOutPagedArray.Empty(NumElements)
130   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
132     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
133     Операция — ElementSlot << InOutPagedArray.Emplace_GetRef()
136 Иначе
138   Перебор — for (ElementType& Element : InOutPagedArray)
140     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
141     Операция — ElementSlot << Element
```

<a id="sym-1209603"></a>

## TPagedArray::GetPageIndex

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 177 · function

```
SizeType TPagedArray::GetPageIndex(SizeType Index)
```

AST · строки 177–180

```
179 Возвращает Index / PageTraits::Capacity
```

<a id="sym-1209604"></a>

## TPagedArray::GetPageOffset

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 182 · function

```
SizeType TPagedArray::GetPageOffset(SizeType Index)
```

AST · строки 182–185

```
184 Возвращает Index % PageTraits::Capacity
```

<a id="sym-1209605"></a>

## TPagedArray::NumRequiredPages

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 187 · function

```
SizeType TPagedArray::NumRequiredPages(SizeType Count)
```

AST · строки 187–191

```
189 Объявляет — const SizeType Div = Count / PageTraits::Capacity;
190 Возвращает Count % PageTraits::Capacity == 0 ? Div : Div + 1
```

<a id="sym-1209606"></a>

## TPagedArray::MaxPerPage

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 197 · function

```
SizeType TPagedArray::MaxPerPage()
```

AST · строки 197–200

```
199 Возвращает PageTraits::Capacity
```

<a id="sym-1209607"></a>

## TPagedArray::TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 202 · prototype

```
TPagedArray::TPagedArray()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209608"></a>

## TPagedArray::TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 204 · function

```
TPagedArray::TPagedArray(TPagedArray && Other)
```

AST · строки 204–207

```
204 Инициализирует — : Pages(MoveTemp(Other.Pages)), Count(Other.Count)
206 Записывает в Other.Count значение 0
```

<a id="sym-1209609"></a>

## TPagedArray::TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 209 · prototype

```
TPagedArray::TPagedArray(const TPagedArray & Other)
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209610"></a>

## TPagedArray::TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 211 · function

```
TPagedArray::TPagedArray(std::initializer_list<ElementType> InList)
```

AST · строки 211–214

```
213 Вызывает CopyToEmpty(InList.begin(), static_cast<SizeType>(InList.size()))
```

<a id="sym-1209611"></a>

## TPagedArray::TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 216 · function

```
TPagedArray::TPagedArray(const ElementType * InSource,SizeType InSize)
```

AST · строки 216–220

```
218 Вызывает check(InSource || !InSize)
219 Вызывает CopyToEmpty(InSource, InSize)
```

<a id="sym-1209612"></a>

## TPagedArray::~TPagedArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 222 · function

```
TPagedArray::~TPagedArray()
```

Передаёт управление UE_STATIC_ASSERT_WARN с аргументами TIsTriviallyRelocatable_V<InElementType>, "TArray can only be used with trivially relocatable types". Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TArray can only be used with trivially relocatable types")
```

<a id="sym-1209613"></a>

## TPagedArray::operator =

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 227 · function

```
TPagedArray & TPagedArray::operator =(TPagedArray && Other)
```

Границы Ctags · строки 227–236

```
229 Если (this != &Other)
231   Записывает в Pages значение MoveTemp(Other.Pages)
232   Записывает в Count значение Other.Count
233   Записывает в Other.Count значение 0
235 Возвращает *this
```

<a id="sym-1209614"></a>

## TPagedArray::operator =

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 238 · prototype

```
TPagedArray & TPagedArray::operator =(const TPagedArray & Other)
```

Явное объявление · строки 238–238

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209615"></a>

## TPagedArray::operator =

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 240 · function

```
TPagedArray & TPagedArray::operator =(std::initializer_list<ElementType> InList)
```

Границы Ctags · строки 240–244

```
242 Вызывает Assign(InList)
243 Возвращает *this
```

<a id="sym-1209616"></a>

## TPagedArray::operator []

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 246 · function

```
const ElementType & TPagedArray::operator [](SizeType Index) const
```

Границы Ctags · строки 246–250

```
248 Вызывает CheckValidIndex(Index)
249 Возвращает Pages[GetPageIndex(Index)][GetPageOffset(Index)]
```

<a id="sym-1209617"></a>

## TPagedArray::operator []

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 252 · function

```
ElementType & TPagedArray::operator [](SizeType Index)
```

Границы Ctags · строки 252–256

```
254 Вызывает CheckValidIndex(Index)
255 Возвращает Pages[GetPageIndex(Index)][GetPageOffset(Index)]
```

<a id="sym-1209618"></a>

## TPagedArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 264 · function

```
SIZE_T TPagedArray::GetAllocatedSize() const
```

AST · строки 264–273

```
266 Объявляет — SIZE_T Size = 0;
267 Обновляет Size операцией += с Pages.GetAllocatedSize()
268 Перебор — for (const PageType& Page : Pages)
270   Обновляет Size операцией += с Page.GetAllocatedSize()
272 Возвращает Size
```

<a id="sym-1209619"></a>

## TPagedArray::CountBytes

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 280 · function

```
void TPagedArray::CountBytes(FArchive & Ar) const
```

AST · строки 280–283

```
282 Вызывает Ar.CountBytes(Num() * sizeof(ElementType), Max() * sizeof(ElementType))
```

<a id="sym-1209620"></a>

## TPagedArray::Max

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 290 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::Max() const
```

AST · строки 290–293

```
292 Возвращает Pages.Num() * PageTraits::Capacity
```

<a id="sym-1209621"></a>

## TPagedArray::Num

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 300 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::Num() const
```

AST · строки 300–303

```
302 Возвращает Count
```

<a id="sym-1209622"></a>

## TPagedArray::MaxPages

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 310 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::MaxPages() const
```

Возвращает результат Pages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает Pages.Num()
```

<a id="sym-1209623"></a>

## TPagedArray::NumPages

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 320 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::NumPages() const
```

AST · строки 320–325

```
322 Объявляет — SizeType NumPages = NumRequiredPages(Count);
323 Вызывает checkSlow(static_cast<int32>(NumPages) <= Pages.Num())
324 Возвращает NumPages
```

<a id="sym-1209624"></a>

## TPagedArray::IsValidIndex

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 327 · function

```
UE_FORCEINLINE_HINT bool TPagedArray::IsValidIndex(SizeType Index) const
```

AST · строки 327–330

```
329 Возвращает Index >= 0 && Index < Count
```

<a id="sym-1209625"></a>

## TPagedArray::IsEmpty

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 332 · function

```
UE_FORCEINLINE_HINT bool TPagedArray::IsEmpty() const
```

Возвращает результат применения оператора ! к Count.

AST · строки 332–335

```
334 Возвращает !Count
```

<a id="sym-1209626"></a>

## TPagedArray::Last

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 337 · function

```
const ElementType & TPagedArray::Last() const
```

Границы Ctags · строки 337–342

```
339 Вызывает CheckValidIndex(0)
340 Объявляет — const SizeType LastIndex = Num() - 1;
341 Возвращает Pages[GetPageIndex(LastIndex)][GetPageOffset(LastIndex)]
```

<a id="sym-1209627"></a>

## TPagedArray::Last

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 344 · function

```
ElementType & TPagedArray::Last()
```

Границы Ctags · строки 344–349

```
346 Вызывает CheckValidIndex(0)
347 Объявляет — const SizeType LastIndex = Num() - 1;
348 Возвращает Pages[GetPageIndex(LastIndex)][GetPageOffset(LastIndex)]
```

<a id="sym-1209628"></a>

## TPagedArray::SetNum

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 355 · function

```
void TPagedArray::SetNum(SizeType NewNum,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 355–384

```
357 Объявляет — const SizeType RequiredPageCount = NumRequiredPages(NewNum);
358 Если (NewNum > Num())
360   Вызывает Pages.SetNum(RequiredPageCount)
361   Объявляет — SizeType PageIndex = 0;
362   Объявляет — SizeType PendingCount = NewNum;
363   Цикл с условием — while (PendingCount >= PageTraits::Capacity)
365     Вызывает Pages[PageIndex++].SetNum(PageTraits::Capacity)
366     Обновляет PendingCount операцией -= с PageTraits::Capacity
368   Если (PendingCount)
370     Вызывает Pages[PageIndex].Reserve(PageTraits::Capacity)
371     Вызывает Pages[PageIndex].SetNum(PendingCount, EAllowShrinking::No)
374 Иначе
374   Если (NewNum < Num())
376     Объявляет — SizeType PendingCount = Num() - NewNum;
377     Вызывает Pages.SetNum(RequiredPageCount, AllowShrinking)
378     Если (const SizeType Mod = NewNum % PageTraits::Capacity)
380       Вызывает Pages.Last().SetNum(Mod, EAllowShrinking::No)
383 Записывает в Count значение NewNum
```

<a id="sym-1209629"></a>

## TPagedArray::SetMem

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 389 · function

```
void TPagedArray::SetMem(uint8 ByteValue)
```

AST · строки 389–399

```
391 Перебор — for (PageType& Page : Pages)
393   Если (Page.IsEmpty())
395     Выходит из ближайшего цикла или switch — break;
397   Вызывает std::memset((void*)Page.GetData(), ByteValue, Page.Num() * sizeof(ElementType))
```

<a id="sym-1209630"></a>

## TPagedArray::SetZero

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 404 · function

```
UE_FORCEINLINE_HINT void TPagedArray::SetZero()
```

Передаёт управление SetMem с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает SetMem(0)
```

<a id="sym-1209631"></a>

## TPagedArray::Append

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 412 · function

```
void TPagedArray::Append(const ElementType * InSource,SizeType InSize)
```

AST · строки 412–417

```
414 Вызывает check(InSource || !InSize)
415 Вызывает GrowIfRequired(Count + InSize)
416 Вызывает CopyUnchecked(InSource, InSize)
```

<a id="sym-1209632"></a>

## TPagedArray::Append

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 419 · function

```
void TPagedArray::Append(std::initializer_list<ElementType> InList)
```

AST · строки 419–422

```
421 Вызывает Append(InList.begin(), static_cast<SizeType>(InList.size()))
```

<a id="sym-1209633"></a>

## TPagedArray::Append

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 428 · function

```
UE_FORCEINLINE_HINT void TPagedArray::Append(ContainerType && Container)
```

AST · строки 428–431

```
430 Вызывает Append(GetData(Container), GetNum(Container))
```

<a id="sym-1209634"></a>

## TPagedArray::Append

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 438 · function

```
void TPagedArray::Append(const TPagedArray<ElementType,OtherPageSizeInBytes,OtherAllocator> & Other)
```

AST · строки 438–447

```
440 Операция — using OtherType = TPagedArray<ElementType, OtherPageSizeInBytes, OtherAllocator>;
441 Операция — using OtherPageType = typename OtherType::PageType;
442 Вызывает GrowIfRequired(Count + Other.Count)
443 Перебор — for (const OtherPageType& Page : Other.Pages)
445   Вызывает CopyUnchecked(Page.GetData(), Page.Num())
```

<a id="sym-1209635"></a>

## TPagedArray::Assign

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 453 · function

```
void TPagedArray::Assign(const ElementType * InSource,SizeType InSize)
```

AST · строки 453–457

```
455 Вызывает Reset()
456 Вызывает Append(InSource, InSize)
```

<a id="sym-1209636"></a>

## TPagedArray::Assign

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 459 · function

```
void TPagedArray::Assign(std::initializer_list<ElementType> InList)
```

AST · строки 459–463

```
461 Вызывает Reset()
462 Вызывает Append(InList.begin(), static_cast<SizeType>(InList.size()))
```

<a id="sym-1209637"></a>

## TPagedArray::Assign

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 469 · function

```
void TPagedArray::Assign(ContainerType && Container)
```

AST · строки 469–473

```
471 Вызывает Reset()
472 Вызывает Append(GetData(Container), GetNum(Container))
```

<a id="sym-1209638"></a>

## TPagedArray::Assign

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 481 · function

```
void TPagedArray::Assign(const TPagedArray<ElementType,OtherPageSizeInBytes,OtherAllocator> & Other)
```

AST · строки 481–485

```
483 Вызывает Reset()
484 Вызывает Append(Other)
```

<a id="sym-1209639"></a>

## TPagedArray::Emplace

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 492 · function

```
SizeType TPagedArray::Emplace(ArgsType &&...Args)
```

AST · строки 492–500

```
494 Вызывает GrowIfRequired()
495 Объявляет — const SizeType ElementIndex = Num();
496 Объявляет — const SizeType PageIndex = GetPageIndex(ElementIndex);
497 Вызывает Pages[PageIndex].Emplace(Forward<ArgsType>(Args)...)
498 Операция — ++Count
499 Возвращает ElementIndex
```

<a id="sym-1209640"></a>

## TPagedArray::Emplace_GetRef

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 507 · function

```
ElementType & TPagedArray::Emplace_GetRef(ArgsType &&...Args)
```

Границы Ctags · строки 507–514

```
509 Вызывает GrowIfRequired()
510 Объявляет — const SizeType PageIndex = GetPageIndex(Num());
511 Объявляет — ElementType& Result = Pages[PageIndex].Emplace_GetRef(Forward<ArgsType>(Args)...);
512 Операция — ++Count
513 Возвращает Result
```

<a id="sym-1209641"></a>

## TPagedArray::Add

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 519 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::Add(const ElementType & Element)
```

Возвращает результат Emplace с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Emplace(Element)
```

<a id="sym-1209642"></a>

## TPagedArray::Add

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 524 · function

```
UE_FORCEINLINE_HINT SizeType TPagedArray::Add(ElementType && Element)
```

AST · строки 524–527

```
526 Возвращает Emplace(MoveTempIfPossible(Element))
```

<a id="sym-1209643"></a>

## TPagedArray::Add_GetRef

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 529 · function

```
UE_FORCEINLINE_HINT ElementType & TPagedArray::Add_GetRef(const ElementType & Element)
```

Возвращает результат Emplace_GetRef с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 529–532

```
531 Возвращает Emplace_GetRef(Element)
```

<a id="sym-1209644"></a>

## TPagedArray::Add_GetRef

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 534 · function

```
UE_FORCEINLINE_HINT ElementType & TPagedArray::Add_GetRef(ElementType && Element)
```

Границы Ctags · строки 534–537

```
536 Возвращает Emplace_GetRef(MoveTempIfPossible(Element))
```

<a id="sym-1209645"></a>

## TPagedArray::Push

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 539 · function

```
UE_FORCEINLINE_HINT void TPagedArray::Push(const ElementType & Element)
```

Передаёт управление Emplace с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает Emplace(Element)
```

<a id="sym-1209646"></a>

## TPagedArray::Push

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 544 · function

```
UE_FORCEINLINE_HINT void TPagedArray::Push(ElementType && Element)
```

AST · строки 544–547

```
546 Вызывает Emplace(MoveTempIfPossible(Element))
```

<a id="sym-1209647"></a>

## TPagedArray::Pop

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 552 · function

```
void TPagedArray::Pop(EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 552–564

```
554 Вызывает CheckValidIndex(0)
555 Объявляет — const SizeType LastIndex = Num() - 1;
556 Объявляет — const SizeType LastPageIndex = GetPageIndex(LastIndex);
557 Объявляет — const SizeType LastIndexInPage = GetPageOffset(LastIndex);
558 Вызывает Pages[LastPageIndex].RemoveAt(LastIndexInPage, EAllowShrinking::No)
559 Если (AllowShrinking == EAllowShrinking::Yes && LastIndexInPage == 0)
561   Вызывает Pages.SetNum(LastPageIndex)
563 Операция — --Count
```

<a id="sym-1209648"></a>

## TPagedArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 571 · function

```
void TPagedArray::RemoveAtSwap(SizeType Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 571–593

```
573 Вызывает CheckValidIndex(Index)
574 Объявляет — const SizeType TargetPageIndex = GetPageIndex(Index);
575 Объявляет — const SizeType TargetIndexInPage = GetPageOffset(Index);
576 Объявляет — const SizeType LastIndex = Num() - 1;
577 Объявляет — const SizeType LastPageIndex = GetPageIndex(LastIndex);
578 Если (TargetPageIndex == LastPageIndex)
580   Вызывает Pages[TargetPageIndex].RemoveAtSwap(TargetIndexInPage, EAllowShrinking::No)
581   Если (AllowShrinking == EAllowShrinking::Yes && Pages[TargetPageIndex].IsEmpty())
583     Вызывает Pages.SetNum(TargetPageIndex)
586 Иначе
588   Объявляет — const SizeType LastIndexInPage = GetPageOffset(LastIndex);
589   Записывает в Pages[TargetPageIndex][TargetIndexInPage] значение MoveTempIfPossible(Pages[LastPageIndex][LastIndexInPage])
590   Вызывает Pages[LastPageIndex].RemoveAt(LastIndexInPage, EAllowShrinking::No)
592 Операция — --Count
```

<a id="sym-1209649"></a>

## TPagedArray::Empty

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 598 · function

```
void TPagedArray::Empty()
```

AST · строки 598–602

```
600 Вызывает Pages.Empty()
601 Записывает в Count значение 0
```

<a id="sym-1209650"></a>

## TPagedArray::Empty

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 608 · function

```
void TPagedArray::Empty(SizeType InCapacity)
```

AST · строки 608–619

```
610 Вызывает Reset()
612 Объявляет — const SizeType PageCount = Pages.Num();
613 Объявляет — const SizeType RequiredPageCount = NumRequiredPages(InCapacity);
614 Вызывает Pages.SetNum(RequiredPageCount)
615 Цикл — for (SizeType Index = PageCount; Index < RequiredPageCount; ++Index)
617   Вызывает Pages[Index].Reserve(PageTraits::Capacity)
```

<a id="sym-1209651"></a>

## TPagedArray::Reset

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 624 · function

```
void TPagedArray::Reset()
```

AST · строки 624–631

```
626 Перебор — for (PageType& Page : Pages)
628   Вызывает Page.Reset()
630 Записывает в Count значение 0
```

<a id="sym-1209652"></a>

## TPagedArray::Reset

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 637 · function

```
void TPagedArray::Reset(SizeType InCapacity)
```

AST · строки 637–641

```
639 Вызывает Reset()
640 Вызывает Reserve(InCapacity)
```

<a id="sym-1209653"></a>

## TPagedArray::Reserve

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 646 · function

```
void TPagedArray::Reserve(SizeType InCount)
```

AST · строки 646–650

```
648 Вызывает check(InCount >= 0)
649 Вызывает GrowIfRequired(InCount)
```

<a id="sym-1209654"></a>

## TPagedArray::ToArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 656 · function

```
void TPagedArray::ToArray(TArray<ElementType,AnyAllocator> & OutDestination) const
```

AST · строки 656–668

```
658 Вызывает OutDestination.Reset()
659 Вызывает OutDestination.Reserve(Count)
660 Перебор — for (const PageType& Page : Pages)
662   Если (Page.IsEmpty())
664     Выходит из ближайшего цикла или switch — break;
666   Вызывает OutDestination.Append(Page)
```

<a id="sym-1209655"></a>

## TPagedArray::ToArray

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 674 · function

```
void TPagedArray::ToArray(TArray<ElementType,AnyAllocator> & OutDestination)
```

AST · строки 674–687

```
676 Вызывает OutDestination.Reset()
677 Вызывает OutDestination.Reserve(Count)
678 Перебор — for (PageType& Page : Pages)
680   Если (Page.IsEmpty())
682     Выходит из ближайшего цикла или switch — break;
684   Вызывает OutDestination.Append(MoveTemp(Page))
686 Записывает в Count значение 0
```

<a id="sym-1209656"></a>

## TPagedArray::begin

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 690 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TPagedArray::begin() const
```

Возвращает результат GetIterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает GetIterator(0)
```

<a id="sym-1209657"></a>

## TPagedArray::begin

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 694 · function

```
UE_FORCEINLINE_HINT IteratorType TPagedArray::begin()
```

Возвращает результат GetIterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает GetIterator(0)
```

<a id="sym-1209658"></a>

## TPagedArray::end

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 698 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TPagedArray::end() const
```

Возвращает результат GetIterator с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает GetIterator(Count)
```

<a id="sym-1209659"></a>

## TPagedArray::end

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 702 · function

```
UE_FORCEINLINE_HINT IteratorType TPagedArray::end()
```

Возвращает результат GetIterator с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает GetIterator(Count)
```

<a id="sym-1209660"></a>

## TPagedArray::operator ==

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 708 · function

```
bool TPagedArray::operator ==(const TPagedArray & Right) const
```

AST · строки 708–723

```
710 Если (Num() != Right.Num())
712   Возвращает false
714 Объявляет — const SizeType MinPageCount = NumRequiredPages(Count);
715 Цикл — for (SizeType PageIndex = 0; PageIndex < MinPageCount; ++PageIndex)
717   Если (Pages[PageIndex] != Right.Pages[PageIndex])
719     Возвращает false
722 Возвращает true
```

<a id="sym-1209661"></a>

## TPagedArray::operator !=

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 725 · function

```
UE_FORCEINLINE_HINT bool TPagedArray::operator !=(const TPagedArray & Right) const
```

AST · строки 725–728

```
727 Возвращает !(*this == Right)
```

<a id="sym-1209662"></a>

## TPagedArray::GetIterator

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 734 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TPagedArray::GetIterator(SizeType Offset) const
```

AST · строки 734–737

```
736 Возвращает ConstIteratorType(InPlace, Pages.GetData(), Offset)
```

<a id="sym-1209663"></a>

## TPagedArray::GetIterator

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 739 · function

```
UE_FORCEINLINE_HINT IteratorType TPagedArray::GetIterator(SizeType Offset)
```

AST · строки 739–742

```
741 Возвращает IteratorType(InPlace, Pages.GetData(), Offset)
```

<a id="sym-1209664"></a>

## TPagedArray::AddPage

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 747 · function

```
PageType & TPagedArray::AddPage()
```

Границы Ctags · строки 747–752

```
749 Объявляет — PageType& Page = Pages.Emplace_GetRef();
750 Вызывает Page.Reserve(PageTraits::Capacity)
751 Возвращает Page
```

<a id="sym-1209665"></a>

## TPagedArray::CopyToEmpty

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 758 · function

```
void TPagedArray::CopyToEmpty(const ElementType * InSource,SizeType InSize)
```

AST · строки 758–766

```
760 Вызывает checkSlow(!Count)
761 Если (InSize)
763   Вызывает Grow(InSize)
764   Вызывает CopyUnchecked(InSource, InSize)
```

<a id="sym-1209666"></a>

## TPagedArray::CopyUnchecked

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 771 · function

```
void TPagedArray::CopyUnchecked(const ElementType * InSource,SizeType InSize)
```

AST · строки 771–796

```
773 Если (InSize)
775   Объявляет — SizeType PageIndex = GetPageIndex(Count);
776   Объявляет — SizeType PendingCount = InSize;
777   Если (const SizeType PageOffset = GetPageOffset(Count))
779     Объявляет — const SizeType AppendCount = FMath::Min(PageTraits::Capacity - PageOffset, PendingCount);
780     Вызывает Pages[PageIndex++].Append(InSource, AppendCount)
781     Обновляет InSource операцией += с AppendCount
782     Обновляет PendingCount операцией -= с AppendCount
784   Цикл с условием — while (PendingCount >= PageTraits::Capacity)
786     Вызывает Pages[PageIndex++].Append(InSource, PageTraits::Capacity)
787     Обновляет InSource операцией += с PageTraits::Capacity
788     Обновляет PendingCount операцией -= с PageTraits::Capacity
790   Если (PendingCount)
792     Вызывает Pages[PageIndex].Append(InSource, PendingCount)
794   Обновляет Count операцией += с InSize
```

<a id="sym-1209667"></a>

## TPagedArray::Grow

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 803 · function

```
void TPagedArray::Grow(SizeType InCapacity)
```

AST · строки 803–812

```
805 Вызывает checkSlow(Max() < InCapacity)
806 Объявляет — const SizeType RequiredPageCount = NumRequiredPages(InCapacity);
807 Вызывает Pages.Reserve(RequiredPageCount)
808 Цикл — for (SizeType Index = Pages.Num(); Index < RequiredPageCount; ++Index)
810   Вызывает AddPage()
```

<a id="sym-1209668"></a>

## TPagedArray::GrowIfRequired

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 818 · function

```
void TPagedArray::GrowIfRequired()
```

AST · строки 818–824

```
820 Если (Count == Max())
822   Вызывает AddPage()
```

<a id="sym-1209669"></a>

## TPagedArray::GrowIfRequired

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 830 · function

```
void TPagedArray::GrowIfRequired(SizeType InCapacity)
```

AST · строки 830–836

```
832 Если (Max() < InCapacity)
834   Вызывает Grow(InCapacity)
```

<a id="sym-1209670"></a>

## TPagedArray::CheckValidIndex

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 838 · function

```
UE_FORCEINLINE_HINT void TPagedArray::CheckValidIndex(SizeType Index) const
```

AST · строки 838–841

```
840 Вызывает checkf((Index >= 0) & (Index < Count), TEXT("Parameter index %d exceeds container size %d"), Index, Count)
```

<a id="sym-1209671"></a>

## operator <<

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 846 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,TPagedArray<ElementType,PageSizeInBytes,AllocatorType> & InOutPagedArray)
```

Возвращает результат UE::Core::PagedArray::Private::Serialize с аргументами Ar, InOutPagedArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 846–849

```
848 Возвращает UE::Core::PagedArray::Private::Serialize(Ar, InOutPagedArray)
```

<a id="sym-1209672"></a>

## operator <<

Source/Runtime/Core/Public/Containers/PagedArray.h, строка 853 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchive::FSlot Slot,TPagedArray<ElementType,PageSizeInBytes,AllocatorType> & InOutPagedArray)
```

Передаёт управление UE::Core::PagedArray::Private::SerializeStructured с аргументами Slot, InOutPagedArray. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает UE::Core::PagedArray::Private::SerializeStructured(Slot, InOutPagedArray)
```

<a id="sym-1209673"></a>

## TQueue::TQueue

Source/Runtime/Core/Public/Containers/Queue.h, строка 53 · function

```
TQueue::TQueue()
```

AST · строки 53–56

```
55 Записывает в Head значение Tail = new TNode()
```

<a id="sym-1209674"></a>

## TQueue::~TQueue

Source/Runtime/Core/Public/Containers/Queue.h, строка 59 · function

```
TQueue::~TQueue()
```

AST · строки 59–68

```
61 Цикл с условием — while (Tail != nullptr)
63   Объявляет — TNode* Node = Tail;
64   Записывает в Tail значение Tail->NextNode
66   Операция — delete Node
```

<a id="sym-1209675"></a>

## TQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/Queue.h, строка 70 · prototype

```
TQueue::UE_NONCOPYABLE(TQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1209676"></a>

## TQueue::Dequeue

Source/Runtime/Core/Public/Containers/Queue.h, строка 80 · function

```
bool TQueue::Dequeue(FElementType & OutItem)
```

AST · строки 80–102

```
82 Объявляет — TNode* Popped = Tail->NextNode;
84 Если (Popped == nullptr)
86   Возвращает false
89 Если (Mode != EQueueMode::SingleThreaded)
91   Вызывает TSAN_AFTER(&Tail->NextNode)
94 Записывает в OutItem значение MoveTemp(Popped->Item)
96 Объявляет — TNode* OldTail = Tail;
97 Записывает в Tail значение Popped
98 Записывает в Tail->Item значение FElementType()
99 Операция — delete OldTail
101 Возвращает true
```

<a id="sym-1209677"></a>

## TQueue::Empty

Source/Runtime/Core/Public/Containers/Queue.h, строка 110 · function

```
void TQueue::Empty()
```

AST · строки 110–113

```
112 Цикл с условием — while (Pop())
112   Операция — ;
```

<a id="sym-1209678"></a>

## TQueue::Enqueue

Source/Runtime/Core/Public/Containers/Queue.h, строка 123 · function

```
bool TQueue::Enqueue(const FElementType & Item)
```

AST · строки 123–155

```
125 Объявляет — TNode* NewNode = new TNode(Item);
127 Если (NewNode == nullptr)
129   Возвращает false
132 Объявляет — TNode* OldHead;
134 Если (Mode == EQueueMode::Mpsc)
136   Записывает в OldHead значение (TNode*)FPlatformAtomics::InterlockedExchangePtr((void**)&Head, NewNode)
137   Вызывает TSAN_BEFORE(&OldHead->NextNode)
138   Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&OldHead->NextNode, NewNode)
140 Иначе
142   Записывает в OldHead значение Head
143   Записывает в Head значение NewNode
145   Если (Mode == EQueueMode::Spsc)
147     Вызывает TSAN_BEFORE(&OldHead->NextNode)
148     Вызывает FPlatformMisc::MemoryBarrier()
151   Записывает в OldHead->NextNode значение NewNode
154 Возвращает true
```

<a id="sym-1209679"></a>

## TQueue::Enqueue

Source/Runtime/Core/Public/Containers/Queue.h, строка 165 · function

```
bool TQueue::Enqueue(FElementType && Item)
```

AST · строки 165–197

```
167 Объявляет — TNode* NewNode = new TNode(MoveTemp(Item));
169 Если (NewNode == nullptr)
171   Возвращает false
174 Объявляет — TNode* OldHead;
176 Если (Mode == EQueueMode::Mpsc)
178   Записывает в OldHead значение (TNode*)FPlatformAtomics::InterlockedExchangePtr((void**)&Head, NewNode)
179   Вызывает TSAN_BEFORE(&OldHead->NextNode)
180   Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&OldHead->NextNode, NewNode)
182 Иначе
184   Записывает в OldHead значение Head
185   Записывает в Head значение NewNode
187   Если (Mode == EQueueMode::Spsc)
189     Вызывает TSAN_BEFORE(&OldHead->NextNode)
190     Вызывает FPlatformMisc::MemoryBarrier()
193   Записывает в OldHead->NextNode значение NewNode
196 Возвращает true
```

<a id="sym-1209680"></a>

## TQueue::IsEmpty

Source/Runtime/Core/Public/Containers/Queue.h, строка 206 · function

```
bool TQueue::IsEmpty() const
```

AST · строки 206–209

```
208 Возвращает (Tail->NextNode == nullptr)
```

<a id="sym-1209681"></a>

## TQueue::Peek

Source/Runtime/Core/Public/Containers/Queue.h, строка 219 · function

```
bool TQueue::Peek(FElementType & OutItem) const
```

AST · строки 219–229

```
221 Если (Tail->NextNode == nullptr)
223   Возвращает false
226 Записывает в OutItem значение Tail->NextNode->Item
228 Возвращает true
```

<a id="sym-1209682"></a>

## TQueue::Peek

Source/Runtime/Core/Public/Containers/Queue.h, строка 239 · function

```
FElementType * TQueue::Peek()
```

AST · строки 239–247

```
241 Если (Tail->NextNode == nullptr)
243   Возвращает nullptr
246 Возвращает &Tail->NextNode->Item
```

<a id="sym-1209683"></a>

## TQueue::Peek

Source/Runtime/Core/Public/Containers/Queue.h, строка 249 · function

```
UE_FORCEINLINE_HINT const FElementType * TQueue::Peek() const
```

AST · строки 249–252

```
251 Возвращает const_cast<TQueue*>(this)->Peek()
```

<a id="sym-1209684"></a>

## TQueue::Pop

Source/Runtime/Core/Public/Containers/Queue.h, строка 261 · function

```
bool TQueue::Pop()
```

AST · строки 261–281

```
263 Объявляет — TNode* Popped = Tail->NextNode;
265 Если (Popped == nullptr)
267   Возвращает false
270 Если (Mode != EQueueMode::SingleThreaded)
272   Вызывает TSAN_AFTER(&Tail->NextNode)
275 Объявляет — TNode* OldTail = Tail;
276 Записывает в Tail значение Popped
277 Записывает в Tail->Item значение FElementType()
278 Операция — delete OldTail
280 Возвращает true
```

<a id="sym-1209685"></a>

## TQueue::TNode::TNode

Source/Runtime/Core/Public/Containers/Queue.h, строка 298 · prototype

```
TQueue::TNode::TNode()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209686"></a>

## TQueue::TNode::TNode

Source/Runtime/Core/Public/Containers/Queue.h, строка 301 · function

```
TQueue::TNode::TNode(const FElementType & InItem)
```

AST · строки 301–304

```
302 Инициализирует — : Item(InItem)
303 Пустое тело функции.
```

<a id="sym-1209687"></a>

## TQueue::TNode::TNode

Source/Runtime/Core/Public/Containers/Queue.h, строка 307 · function

```
TQueue::TNode::TNode(FElementType && InItem)
```

AST · строки 307–310

```
308 Инициализирует — : Item(MoveTemp(InItem))
309 Пустое тело функции.
```

<a id="sym-1209688"></a>

## FResourceArrayUploadInterface::~FResourceArrayUploadInterface

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 11 · prototype

```
FResourceArrayUploadInterface::~FResourceArrayUploadInterface()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209689"></a>

## FResourceArrayUploadInterface::GetResourceData

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 14 · prototype

```
const void * FResourceArrayUploadInterface::GetResourceData() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209690"></a>

## FResourceArrayUploadInterface::GetResourceDataSize

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 17 · prototype

```
uint32 FResourceArrayUploadInterface::GetResourceDataSize() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209691"></a>

## FResourceArrayUploadInterface::GetResourceDataView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 20 · function

```
TConstArrayView<TElement> FResourceArrayUploadInterface::GetResourceDataView() const
```

AST · строки 20–23

```
22 Возвращает TConstArrayView<TElement>(reinterpret_cast<const TElement*>(GetResourceData()), GetResourceDataSize())
```

<a id="sym-1209692"></a>

## FResourceArrayUploadInterface::Discard

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 26 · prototype

```
void FResourceArrayUploadInterface::Discard()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209693"></a>

## FResourceArrayUploadArrayView::FResourceArrayUploadArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 35 · prototype

```
FResourceArrayUploadArrayView::FResourceArrayUploadArrayView()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1209694"></a>

## FResourceArrayUploadArrayView::FResourceArrayUploadArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 37 · function

```
FResourceArrayUploadArrayView::FResourceArrayUploadArrayView(const void * InData,uint32 InSizeInBytes)
```

AST · строки 37–41

```
38 Инициализирует — : Data(InData) , SizeInBytes(InSizeInBytes)
40 Пустое тело функции.
```

<a id="sym-1209695"></a>

## FResourceArrayUploadArrayView::FResourceArrayUploadArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 44 · function

```
FResourceArrayUploadArrayView::FResourceArrayUploadArrayView(TConstArrayView<ElementType> View)
```

AST · строки 44–48

```
45 Инициализирует — : Data(View.GetData()) , SizeInBytes(View.Num() * View.GetTypeSize())
47 Пустое тело функции.
```

<a id="sym-1209696"></a>

## FResourceArrayUploadArrayView::FResourceArrayUploadArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 51 · function

```
FResourceArrayUploadArrayView::FResourceArrayUploadArrayView(const TArray<ElementType,AllocatorType> & InArray)
```

AST · строки 51–54

```
52 Инициализирует — : FResourceArrayUploadArrayView(MakeArrayView(InArray))
53 Пустое тело функции.
```

<a id="sym-1209697"></a>

## FResourceArrayUploadArrayView::GetResourceData

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 57 · function

```
const void * FResourceArrayUploadArrayView::GetResourceData() const
```

AST · строки 57–60

```
59 Возвращает Data
```

<a id="sym-1209698"></a>

## FResourceArrayUploadArrayView::GetResourceDataSize

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 62 · function

```
uint32 FResourceArrayUploadArrayView::GetResourceDataSize() const
```

AST · строки 62–65

```
64 Возвращает SizeInBytes
```

<a id="sym-1209699"></a>

## FResourceArrayUploadArrayView::Discard

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 67 · function

```
void FResourceArrayUploadArrayView::Discard()
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-1209700"></a>

## FResourceArrayInterface::IsStatic

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 84 · prototype

```
bool FResourceArrayInterface::IsStatic() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209701"></a>

## FResourceArrayInterface::GetAllowCPUAccess

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 89 · prototype

```
bool FResourceArrayInterface::GetAllowCPUAccess() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209702"></a>

## FResourceArrayInterface::SetAllowCPUAccess

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 94 · prototype

```
void FResourceArrayInterface::SetAllowCPUAccess(bool bInNeedsCPUAccess)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209703"></a>

## FResourceBulkDataInterface::~FResourceBulkDataInterface

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 105 · prototype

```
FResourceBulkDataInterface::~FResourceBulkDataInterface()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209704"></a>

## FResourceBulkDataInterface::GetResourceBulkData

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 110 · prototype

```
const void * FResourceBulkDataInterface::GetResourceBulkData() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209705"></a>

## FResourceBulkDataInterface::GetResourceBulkDataSize

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 115 · prototype

```
uint32 FResourceBulkDataInterface::GetResourceBulkDataSize() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209706"></a>

## FResourceBulkDataInterface::GetBulkDataView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 118 · function

```
TConstArrayView<TElement> FResourceBulkDataInterface::GetBulkDataView() const
```

AST · строки 118–121

```
120 Возвращает TConstArrayView<TElement>(reinterpret_cast<const TElement*>(GetResourceBulkData()), GetResourceBulkDataSize())
```

<a id="sym-1209707"></a>

## FResourceBulkDataInterface::Discard

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 126 · prototype

```
void FResourceBulkDataInterface::Discard()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209708"></a>

## FResourceBulkDataArrayView::FResourceBulkDataArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 135 · prototype

```
FResourceBulkDataArrayView::FResourceBulkDataArrayView()
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1209709"></a>

## FResourceBulkDataArrayView::FResourceBulkDataArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 137 · function

```
FResourceBulkDataArrayView::FResourceBulkDataArrayView(const void * InData,uint32 InSizeInBytes)
```

AST · строки 137–141

```
138 Инициализирует — : Data(InData) , SizeInBytes(InSizeInBytes)
140 Пустое тело функции.
```

<a id="sym-1209710"></a>

## FResourceBulkDataArrayView::FResourceBulkDataArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 144 · function

```
FResourceBulkDataArrayView::FResourceBulkDataArrayView(TConstArrayView<ElementType> View)
```

AST · строки 144–148

```
145 Инициализирует — : Data(View.GetData()) , SizeInBytes(View.Num()* View.GetTypeSize())
147 Пустое тело функции.
```

<a id="sym-1209711"></a>

## FResourceBulkDataArrayView::FResourceBulkDataArrayView

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 151 · function

```
FResourceBulkDataArrayView::FResourceBulkDataArrayView(const TArray<ElementType,AllocatorType> & InArray)
```

AST · строки 151–154

```
152 Инициализирует — : FResourceBulkDataArrayView(MakeArrayView(InArray))
153 Пустое тело функции.
```

<a id="sym-1209712"></a>

## FResourceBulkDataArrayView::GetResourceBulkData

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 157 · function

```
const void * FResourceBulkDataArrayView::GetResourceBulkData() const
```

AST · строки 157–160

```
159 Возвращает Data
```

<a id="sym-1209713"></a>

## FResourceBulkDataArrayView::GetResourceBulkDataSize

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 162 · function

```
uint32 FResourceBulkDataArrayView::GetResourceBulkDataSize() const
```

AST · строки 162–165

```
164 Возвращает SizeInBytes
```

<a id="sym-1209714"></a>

## FResourceBulkDataArrayView::Discard

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 167 · function

```
void FResourceBulkDataArrayView::Discard()
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-1209715"></a>

## FTexture2DResourceMem::GetMipData

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 185 · prototype

```
void * FTexture2DResourceMem::GetMipData(int32 MipIdx)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209716"></a>

## FTexture2DResourceMem::GetNumMips

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 190 · prototype

```
int32 FTexture2DResourceMem::GetNumMips()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209717"></a>

## FTexture2DResourceMem::GetSizeX

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 195 · prototype

```
int32 FTexture2DResourceMem::GetSizeX()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209718"></a>

## FTexture2DResourceMem::GetSizeY

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 200 · prototype

```
int32 FTexture2DResourceMem::GetSizeY()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209719"></a>

## FTexture2DResourceMem::IsValid

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 205 · prototype

```
bool FTexture2DResourceMem::IsValid()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209720"></a>

## FTexture2DResourceMem::HasAsyncAllocationCompleted

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 210 · prototype

```
bool FTexture2DResourceMem::HasAsyncAllocationCompleted() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209721"></a>

## FTexture2DResourceMem::FinishAsyncAllocation

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 213 · prototype

```
void FTexture2DResourceMem::FinishAsyncAllocation()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209722"></a>

## FTexture2DResourceMem::CancelAsyncAllocation

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 216 · prototype

```
void FTexture2DResourceMem::CancelAsyncAllocation()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1209723"></a>

## FTexture2DResourceMem::~FTexture2DResourceMem

Source/Runtime/Core/Public/Containers/ResourceArray.h, строка 218 · prototype

```
FTexture2DResourceMem::~FTexture2DResourceMem()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209724"></a>

## TRingBufferIterator::TRingBufferIterator

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 18 · function

```
TRingBufferIterator::TRingBufferIterator(ContainerType & InContainer,SizeType StartIndex=0)
```

AST · строки 18–22

```
19 Инициализирует — : Container(InContainer) , Index(StartIndex)
21 Пустое тело функции.
```

<a id="sym-1209725"></a>

## TRingBufferIterator::operator ++

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 25 · function

```
TRingBufferIterator & TRingBufferIterator::operator ++()
```

Границы Ctags · строки 25–29

```
27 Операция — ++Index
28 Возвращает *this
```

<a id="sym-1209726"></a>

## TRingBufferIterator::operator ++

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 30 · function

```
TRingBufferIterator TRingBufferIterator::operator ++(int)
```

AST · строки 30–35

```
32 Объявляет — TRingBufferIterator Tmp(*this);
33 Операция — ++Index
34 Возвращает Tmp
```

<a id="sym-1209727"></a>

## TRingBufferIterator::operator --

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 38 · function

```
TRingBufferIterator & TRingBufferIterator::operator --()
```

Границы Ctags · строки 38–42

```
40 Операция — --Index
41 Возвращает *this
```

<a id="sym-1209728"></a>

## TRingBufferIterator::operator --

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 43 · function

```
TRingBufferIterator TRingBufferIterator::operator --(int)
```

AST · строки 43–48

```
45 Объявляет — TRingBufferIterator Tmp(*this);
46 Операция — --Index
47 Возвращает Tmp
```

<a id="sym-1209729"></a>

## TRingBufferIterator::operator +=

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 51 · function

```
TRingBufferIterator & TRingBufferIterator::operator +=(SizeType Offset)
```

Границы Ctags · строки 51–55

```
53 Обновляет Index операцией += с Offset
54 Возвращает *this
```

<a id="sym-1209730"></a>

## TRingBufferIterator::operator +

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 57 · function

```
TRingBufferIterator TRingBufferIterator::operator +(SizeType Offset) const
```

AST · строки 57–61

```
59 Объявляет — TRingBufferIterator Tmp(*this);
60 Возвращает Tmp += Offset
```

<a id="sym-1209731"></a>

## TRingBufferIterator::operator -=

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 63 · function

```
TRingBufferIterator & TRingBufferIterator::operator -=(SizeType Offset)
```

Границы Ctags · строки 63–66

```
65 Возвращает *this += -Offset
```

<a id="sym-1209732"></a>

## TRingBufferIterator::operator -

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 68 · function

```
TRingBufferIterator TRingBufferIterator::operator -(SizeType Offset) const
```

AST · строки 68–72

```
70 Объявляет — TRingBufferIterator Tmp(*this);
71 Возвращает Tmp -= Offset
```

<a id="sym-1209733"></a>

## TRingBufferIterator::operator *

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 74 · function

```
UE_FORCEINLINE_HINT ElementType & TRingBufferIterator::operator *() const
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 74–77

```
76 Возвращает Container[Index]
```

<a id="sym-1209734"></a>

## TRingBufferIterator::operator ->

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 79 · function

```
UE_FORCEINLINE_HINT ElementType * TRingBufferIterator::operator ->() const
```

AST · строки 79–82

```
81 Возвращает &Container[Index]
```

<a id="sym-1209735"></a>

## TRingBufferIterator::operator bool

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 85 · function

```
UE_FORCEINLINE_HINT TRingBufferIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–88

```
87 Возвращает Container.IsValidIndex(Index)
```

<a id="sym-1209736"></a>

## TRingBufferIterator::GetIndex

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 91 · function

```
SizeType TRingBufferIterator::GetIndex() const
```

AST · строки 91–94

```
93 Возвращает Index
```

<a id="sym-1209737"></a>

## TRingBufferIterator::Reset

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 97 · function

```
void TRingBufferIterator::Reset()
```

Выполняет присваивание Index из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в Index значение 0
```

<a id="sym-1209738"></a>

## TRingBufferIterator::SetToEnd

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 103 · function

```
void TRingBufferIterator::SetToEnd()
```

AST · строки 103–106

```
105 Записывает в Index значение Container.Num()
```

<a id="sym-1209739"></a>

## TRingBufferIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 109 · function

```
void TRingBufferIterator::RemoveCurrent()
```

AST · строки 109–113

```
111 Вызывает Container.RemoveAt(Index)
112 Операция — --Index
```

<a id="sym-1209740"></a>

## TRingBufferIterator::operator ==

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 115 · function

```
UE_FORCEINLINE_HINT bool TRingBufferIterator::operator ==(const TRingBufferIterator & Rhs) const
```

AST · строки 115–115

```
115 Возвращает &Container == &Rhs.Container && Index == Rhs.Index
```

<a id="sym-1209741"></a>

## TRingBufferIterator::operator !=

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 116 · function

```
UE_FORCEINLINE_HINT bool TRingBufferIterator::operator !=(const TRingBufferIterator & Rhs) const
```

AST · строки 116–116

```
116 Возвращает &Container != &Rhs.Container || Index != Rhs.Index
```

<a id="sym-1209742"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 164 · function

```
TRingBuffer::TRingBuffer()
```

AST · строки 164–169

```
165 Инициализирует — : IndexMask(static_cast<StorageModuloType>(-1)) , Front(0u) , AfterBack(0u)
168 Пустое тело функции.
```

<a id="sym-1209743"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 172 · function

```
TRingBuffer::TRingBuffer(SizeType InitialCapacity)
```

AST · строки 172–176

```
173 Инициализирует — : TRingBuffer()
175 Вызывает Reserve(InitialCapacity)
```

<a id="sym-1209744"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 179 · function

```
TRingBuffer::TRingBuffer(std::initializer_list<ElementType> InitList)
```

AST · строки 179–186

```
180 Инициализирует — : TRingBuffer(static_cast<SizeType>(InitList.size()))
182 Перебор — for (const ElementType& Element : InitList)
184   Вызывает Add(Element)
```

<a id="sym-1209745"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 188 · function

```
TRingBuffer::TRingBuffer(TRingBuffer && Other)
```

AST · строки 188–192

```
189 Инициализирует — : TRingBuffer()
191 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1209746"></a>

## TRingBuffer::operator =

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 194 · function

```
TRingBuffer & TRingBuffer::operator =(TRingBuffer && Other)
```

Границы Ctags · строки 194–206

```
196 Если (this == &Other)
198   Возвращает *this
200 Вызывает Empty()
201 Вызывает AllocatorInstance.MoveToEmpty(Other.AllocatorInstance)
202 Вызывает Swap(IndexMask, Other.IndexMask)
203 Вызывает Swap(Front, Other.Front)
204 Вызывает Swap(AfterBack, Other.AfterBack)
205 Возвращает *this
```

<a id="sym-1209747"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 208 · function

```
TRingBuffer::TRingBuffer(const TRingBuffer & Other)
```

AST · строки 208–212

```
209 Инициализирует — :TRingBuffer()
211 Записывает в *this значение Other
```

<a id="sym-1209748"></a>

## TRingBuffer::operator =

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 214 · function

```
TRingBuffer & TRingBuffer::operator =(const TRingBuffer & Other)
```

Границы Ctags · строки 214–222

```
216 Вызывает Empty(Other.Max())
217 Перебор — for (const ElementType& Element : Other)
219   Вызывает Add(Element)
221 Возвращает *this
```

<a id="sym-1209749"></a>

## TRingBuffer::~TRingBuffer

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 224 · function

```
TRingBuffer::~TRingBuffer()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Empty()
```

<a id="sym-1209750"></a>

## TRingBuffer::IsEmpty

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 230 · function

```
bool TRingBuffer::IsEmpty() const
```

Результат определяет оператор == для левого операнда AfterBack и правого операнда Front.

AST · строки 230–233

```
232 Возвращает AfterBack == Front
```

<a id="sym-1209751"></a>

## TRingBuffer::Num

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 236 · function

```
IndexType TRingBuffer::Num() const
```

AST · строки 236–239

```
238 Возвращает AfterBack - Front
```

<a id="sym-1209752"></a>

## TRingBuffer::Max

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 242 · function

```
IndexType TRingBuffer::Max() const
```

AST · строки 242–245

```
244 Возвращает static_cast<SizeType>(IndexMask + 1)
```

<a id="sym-1209753"></a>

## TRingBuffer::Reserve

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 248 · function

```
void TRingBuffer::Reserve(SizeType RequiredCapacity)
```

AST · строки 248–256

```
250 Объявляет — SizeType NewCapacity = NormalizeCapacity(RequiredCapacity);
251 Если (NewCapacity <= static_cast<SizeType>(Max()))
253   Завершает вызов без значения
255 Вызывает Reallocate(NewCapacity)
```

<a id="sym-1209754"></a>

## TRingBuffer::Trim

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 259 · function

```
void TRingBuffer::Trim()
```

AST · строки 259–263

```
261 Объявляет — SizeType NewCapacity = NormalizeCapacity(Num());
262 Вызывает Reallocate(NewCapacity)
```

<a id="sym-1209755"></a>

## TRingBuffer::Reset

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 266 · function

```
void TRingBuffer::Reset()
```

AST · строки 266–271

```
268 Вызывает PopFrontNoCheck(Num())
269 Записывает в AfterBack значение 0
270 Записывает в Front значение 0
```

<a id="sym-1209756"></a>

## TRingBuffer::Empty

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 274 · function

```
void TRingBuffer::Empty(SizeType Capacity=0)
```

AST · строки 274–279

```
276 Вызывает Reset()
277 Объявляет — SizeType NewCapacity = NormalizeCapacity(Capacity);
278 Вызывает Reallocate(NewCapacity)
```

<a id="sym-1209757"></a>

## TRingBuffer::Add

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 282 · function

```
IndexType TRingBuffer::Add(ElementType && Element)
```

AST · строки 282–288

```
284 Объявляет — IndexType ResultIndex = AddUninitialized();
285 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
286 Операция — ::new ((void*)&Result) ElementType(MoveTempIfPossible(Element))
287 Возвращает ResultIndex
```

<a id="sym-1209758"></a>

## TRingBuffer::Add_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 291 · function

```
ElementType & TRingBuffer::Add_GetRef(ElementType && Element)
```

Границы Ctags · строки 291–296

```
293 Объявляет — ElementType& Result = AddUninitialized_GetRef();
294 Операция — ::new ((void*)&Result) ElementType(MoveTempIfPossible(Element))
295 Возвращает Result
```

<a id="sym-1209759"></a>

## TRingBuffer::Add

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 299 · function

```
IndexType TRingBuffer::Add(const ElementType & Element)
```

AST · строки 299–305

```
301 Объявляет — IndexType ResultIndex = AddUninitialized();
302 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
303 Операция — ::new ((void*)&Result) ElementType(Element)
304 Возвращает ResultIndex
```

<a id="sym-1209760"></a>

## TRingBuffer::Add_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 308 · function

```
ElementType & TRingBuffer::Add_GetRef(const ElementType & Element)
```

Границы Ctags · строки 308–314

```
310 Объявляет — IndexType ResultIndex = AddUninitialized();
311 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
312 Операция — ::new ((void*)&Result) ElementType(Element)
313 Возвращает Result
```

<a id="sym-1209761"></a>

## TRingBuffer::Emplace

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 318 · function

```
IndexType TRingBuffer::Emplace(ArgsType &&...Args)
```

AST · строки 318–324

```
320 Объявляет — IndexType ResultIndex = AddUninitialized();
321 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
322 Операция — ::new ((void*)&Result) ElementType(Forward<ArgsType>(Args)...)
323 Возвращает ResultIndex
```

<a id="sym-1209762"></a>

## TRingBuffer::Emplace_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 328 · function

```
ElementType & TRingBuffer::Emplace_GetRef(ArgsType &&...Args)
```

Границы Ctags · строки 328–333

```
330 Объявляет — ElementType& Result = AddUninitialized_GetRef();
331 Операция — ::new ((void*)&Result) ElementType(Forward<ArgsType>(Args)...)
332 Возвращает Result
```

<a id="sym-1209763"></a>

## TRingBuffer::AddUninitialized

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 336 · function

```
IndexType TRingBuffer::AddUninitialized()
```

AST · строки 336–345

```
338 Вызывает ConditionalIncrementCapacity()
342 Объявляет — IndexType Result = static_cast<IndexType>(AfterBack++ - Front);
343 Вызывает SlackTrackerNumChanged()
344 Возвращает Result
```

<a id="sym-1209764"></a>

## TRingBuffer::AddUninitialized_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 348 · function

```
ElementType & TRingBuffer::AddUninitialized_GetRef()
```

Границы Ctags · строки 348–351

```
350 Возвращает GetAtIndexNoCheck(AddUninitialized())
```

<a id="sym-1209765"></a>

## TRingBuffer::MoveAppendRange

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 357 · function

```
void TRingBuffer::MoveAppendRange(ElementType * OtherData,SizeType OtherNum)
```

AST · строки 357–391

```
359 Если (OtherNum == 0)
361   Завершает вызов без значения
363 Вызывает check(OtherData)
364 Объявляет — const SizeType OldNum = static_cast<SizeType>(Num());
365 Объявляет — const SizeType NewNum = OldNum + OtherNum;
366 Вызывает checkf(NewNum > OldNum, TEXT("Overflow: Num() == %d, OtherNum == %d, NewNum == %d"), OldNum, OtherNum, NewNum)
367 Вызывает Reserve(NewNum)
368 Объявляет — const SizeType LocalIndexMask = IndexMask;
370 Объявляет — const SizeType MoveRangeStart = AfterBack;
371 Объявляет — const SizeType MoveRangeEnd = AfterBack + OtherNum;
372 Объявляет — const StorageModuloType MaskedMoveRangeStart = MoveRangeStart & LocalIndexMask;
373 Объявляет — const StorageModuloType MaskedMoveRangeEnd = MoveRangeEnd & LocalIndexMask;
374 Объявляет — ElementType* const Data = GetStorage();
375 Если (MaskedMoveRangeStart >= MaskedMoveRangeEnd)
378   Вызывает check(MaskedMoveRangeEnd <= (Front & LocalIndexMask) && (Front & LocalIndexMask) <= MaskedMoveRangeStart)
379   Объявляет — const SizeType FirstMoveCount = (LocalIndexMask + 1 - MaskedMoveRangeStart);
380   Вызывает MoveConstructItems(Data + MaskedMoveRangeStart, OtherData, FirstMoveCount)
381   Вызывает MoveConstructItems(Data, OtherData + FirstMoveCount, MaskedMoveRangeEnd)
383 Иначе
386   Вызывает check((Front & LocalIndexMask) <= MaskedMoveRangeStart || MaskedMoveRangeEnd <= (Front & LocalIndexMask))
387   Вызывает MoveConstructItems(Data + MaskedMoveRangeStart, OtherData, OtherNum)
389 Обновляет AfterBack операцией += с OtherNum
390 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1209766"></a>

## TRingBuffer::AddFront

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 394 · function

```
IndexType TRingBuffer::AddFront(ElementType && Element)
```

AST · строки 394–400

```
396 Объявляет — IndexType ResultIndex = AddFrontUninitialized();
397 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
398 Операция — ::new ((void*)&Result) ElementType(MoveTempIfPossible(Element))
399 Возвращает ResultIndex
```

<a id="sym-1209767"></a>

## TRingBuffer::AddFront_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 403 · function

```
ElementType & TRingBuffer::AddFront_GetRef(ElementType && Element)
```

Границы Ctags · строки 403–408

```
405 Объявляет — ElementType& Result = AddFrontUninitialized_GetRef();
406 Операция — ::new ((void*)&Result) ElementType(MoveTempIfPossible(Element))
407 Возвращает Result
```

<a id="sym-1209768"></a>

## TRingBuffer::AddFront

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 411 · function

```
IndexType TRingBuffer::AddFront(const ElementType & Element)
```

AST · строки 411–417

```
413 Объявляет — IndexType ResultIndex = AddFrontUninitialized();
414 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
415 Операция — ::new ((void*)&Result) ElementType(Element)
416 Возвращает ResultIndex
```

<a id="sym-1209769"></a>

## TRingBuffer::AddFront_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 420 · function

```
ElementType & TRingBuffer::AddFront_GetRef(const ElementType & Element)
```

Границы Ctags · строки 420–426

```
422 Объявляет — IndexType ResultIndex = AddFrontUninitialized();
423 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
424 Операция — ::new ((void*)&Result) ElementType(Element)
425 Возвращает Result
```

<a id="sym-1209770"></a>

## TRingBuffer::EmplaceFront

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 430 · function

```
IndexType TRingBuffer::EmplaceFront(ArgsType &&...Args)
```

AST · строки 430–436

```
432 Объявляет — IndexType ResultIndex = AddFrontUninitialized();
433 Объявляет — ElementType& Result = GetAtIndexNoCheck(ResultIndex);
434 Операция — ::new ((void*)&Result) ElementType(Forward<ArgsType>(Args)...)
435 Возвращает ResultIndex
```

<a id="sym-1209771"></a>

## TRingBuffer::EmplaceFront_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 440 · function

```
ElementType & TRingBuffer::EmplaceFront_GetRef(ArgsType &&...Args)
```

Границы Ctags · строки 440–445

```
442 Объявляет — ElementType& Result = AddFrontUninitialized_GetRef();
443 Операция — ::new ((void*)&Result) ElementType(Forward<ArgsType>(Args)...)
444 Возвращает Result
```

<a id="sym-1209772"></a>

## TRingBuffer::AddFrontUninitialized

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 448 · function

```
IndexType TRingBuffer::AddFrontUninitialized()
```

AST · строки 448–457

```
450 Вызывает ConditionalIncrementCapacity()
454 Операция — --Front
455 Вызывает SlackTrackerNumChanged()
456 Возвращает 0
```

<a id="sym-1209773"></a>

## TRingBuffer::AddFrontUninitialized_GetRef

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 460 · function

```
ElementType & TRingBuffer::AddFrontUninitialized_GetRef()
```

Границы Ctags · строки 460–463

```
462 Возвращает GetAtIndexNoCheck(AddFrontUninitialized())
```

<a id="sym-1209774"></a>

## TRingBuffer::First

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 466 · function

```
ElementType & TRingBuffer::First()
```

Границы Ctags · строки 466–469

```
468 Возвращает (*this)[0]
```

<a id="sym-1209775"></a>

## TRingBuffer::First

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 472 · function

```
const ElementType & TRingBuffer::First() const
```

Границы Ctags · строки 472–475

```
474 Возвращает (*this)[0]
```

<a id="sym-1209776"></a>

## TRingBuffer::Last

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 478 · function

```
ElementType & TRingBuffer::Last()
```

Границы Ctags · строки 478–481

```
480 Возвращает (*this)[Num() - 1]
```

<a id="sym-1209777"></a>

## TRingBuffer::Last

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 484 · function

```
const ElementType & TRingBuffer::Last() const
```

Границы Ctags · строки 484–487

```
486 Возвращает (*this)[Num() - 1]
```

<a id="sym-1209778"></a>

## TRingBuffer::PopFront

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 490 · function

```
void TRingBuffer::PopFront(SizeType PopCount=1)
```

AST · строки 490–494

```
492 Вызывает PopRangeCheck(PopCount)
493 Вызывает PopFrontNoCheck(PopCount)
```

<a id="sym-1209779"></a>

## TRingBuffer::PopFrontNoCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 497 · function

```
void TRingBuffer::PopFrontNoCheck(SizeType PopCount=1)
```

AST · строки 497–503

```
499 Вызывает DestructRange(Front, Front + PopCount)
501 Обновляет Front операцией += с PopCount
502 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1209780"></a>

## TRingBuffer::PopFrontValue

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 506 · function

```
ElementType TRingBuffer::PopFrontValue()
```

AST · строки 506–512

```
508 Вызывает PopRangeCheck(1)
509 Объявляет — ElementType Result(MoveTemp(First()));
510 Вызывает PopFrontNoCheck(1)
511 Возвращает Result
```

<a id="sym-1209781"></a>

## TRingBuffer::Pop

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 515 · function

```
void TRingBuffer::Pop(SizeType PopCount=1)
```

AST · строки 515–519

```
517 Вызывает PopRangeCheck(PopCount)
518 Вызывает PopNoCheck(PopCount)
```

<a id="sym-1209782"></a>

## TRingBuffer::PopNoCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 522 · function

```
void TRingBuffer::PopNoCheck(SizeType PopCount=1)
```

AST · строки 522–528

```
524 Вызывает DestructRange(AfterBack - PopCount, AfterBack)
526 Обновляет AfterBack операцией -= с PopCount
527 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1209783"></a>

## TRingBuffer::PopValue

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 531 · function

```
ElementType TRingBuffer::PopValue()
```

AST · строки 531–537

```
533 Вызывает PopRangeCheck(1)
534 Объявляет — ElementType Result(MoveTemp(Last()));
535 Вызывает PopNoCheck(1)
536 Возвращает Result
```

<a id="sym-1209784"></a>

## TRingBuffer::ShiftIndexToFront

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 540 · function

```
void TRingBuffer::ShiftIndexToFront(IndexType Index)
```

AST · строки 540–549

```
542 Вызывает RangeCheck(Index)
543 Если (Index == 0)
545   Завершает вызов без значения
548 Вызывает ShiftLastToFirst(Front, Front + Index, -1)
```

<a id="sym-1209785"></a>

## TRingBuffer::ShiftIndexToBack

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 552 · function

```
void TRingBuffer::ShiftIndexToBack(IndexType Index)
```

AST · строки 552–562

```
554 Объявляет — IndexType LocalNum = Num();
555 Вызывает RangeCheck(Index)
556 Если (Index == LocalNum - 1)
558   Завершает вызов без значения
561 Вызывает ShiftLastToFirst(AfterBack - 1, Front + Index, 1)
```

<a id="sym-1209786"></a>

## TRingBuffer::begin

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 565 · function

```
TIterator TRingBuffer::begin()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает TIterator(*this)
```

<a id="sym-1209787"></a>

## TRingBuffer::begin

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 571 · function

```
TConstIterator TRingBuffer::begin() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает TConstIterator(*this)
```

<a id="sym-1209788"></a>

## TRingBuffer::end

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 577 · function

```
TIterator TRingBuffer::end()
```

AST · строки 577–580

```
579 Возвращает TIterator(*this, Num())
```

<a id="sym-1209789"></a>

## TRingBuffer::end

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 583 · function

```
TConstIterator TRingBuffer::end() const
```

AST · строки 583–586

```
585 Возвращает TConstIterator(*this, Num())
```

<a id="sym-1209790"></a>

## TRingBuffer::IsValidIndex

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 589 · function

```
bool TRingBuffer::IsValidIndex(IndexType Index) const
```

AST · строки 589–592

```
591 Возвращает Index >= 0 && Index < Num()
```

<a id="sym-1209791"></a>

## TRingBuffer::operator []

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 595 · function

```
ElementType & TRingBuffer::operator [](IndexType Index)
```

Границы Ctags · строки 595–599

```
597 Вызывает RangeCheck(Index)
598 Возвращает GetAtIndexNoCheck(Index)
```

<a id="sym-1209792"></a>

## TRingBuffer::operator []

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 602 · function

```
const ElementType & TRingBuffer::operator [](IndexType Index) const
```

Границы Ctags · строки 602–606

```
604 Вызывает RangeCheck(Index)
605 Возвращает GetAtIndexNoCheck(Index)
```

<a id="sym-1209793"></a>

## TRingBuffer::GetAtIndexNoCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 609 · function

```
ElementType & TRingBuffer::GetAtIndexNoCheck(IndexType Index)
```

Границы Ctags · строки 609–612

```
611 Возвращает GetStorage()[(Front + Index) & IndexMask]
```

<a id="sym-1209794"></a>

## TRingBuffer::GetAtIndexNoCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 615 · function

```
const ElementType & TRingBuffer::GetAtIndexNoCheck(IndexType Index) const
```

Границы Ctags · строки 615–618

```
617 Возвращает GetStorage()[(Front + Index) & IndexMask]
```

<a id="sym-1209795"></a>

## TRingBuffer::ConvertPointerToIndex

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 621 · function

```
IndexType TRingBuffer::ConvertPointerToIndex(const ElementType * Ptr) const
```

AST · строки 621–648

```
623 Объявляет — const ElementType* const Data = GetStorage();
624 Объявляет — const ElementType* const DataEnd = Data + Max();
625 Объявляет — const ElementType* const FrontPtr = Data + (Front & IndexMask);
626 Объявляет — IndexType Index;
627 Если (Ptr >= FrontPtr)
629   Если (Ptr >= DataEnd)
631     Возвращает INDEX_NONE
633   Записывает в Index значение static_cast<IndexType>(Ptr - FrontPtr)
635 Иначе
637   Если (Ptr < Data)
639     Возвращает INDEX_NONE
641   Записывает в Index значение static_cast<IndexType>(Ptr - Data) + static_cast<IndexType>(DataEnd - FrontPtr)
643 Если (Index >= Num())
645   Возвращает INDEX_NONE
647 Возвращает Index
```

<a id="sym-1209796"></a>

## TRingBuffer::RemoveAt

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 651 · function

```
void TRingBuffer::RemoveAt(IndexType Index)
```

AST · строки 651–670

```
653 Вызывает RangeCheck(Index)
654 Объявляет — const IndexType Capacity = Max();
655 Объявляет — const StorageModuloType MaskedFront = Front & IndexMask;
656 Объявляет — const StorageModuloType MaskedIndex = (Front + Index) & IndexMask;
657 Объявляет — const StorageModuloType MaskedAfterBack = AfterBack & IndexMask;
658 Объявляет — StorageModuloType OrderedIndex = MaskedIndex >= MaskedFront ? MaskedIndex : MaskedIndex + Capacity;
659 Объявляет — StorageModuloType OrderedAfterBack = MaskedAfterBack >= OrderedIndex ? MaskedAfterBack : MaskedAfterBack + Capacity;
660 Если (OrderedIndex - MaskedFront <= OrderedAfterBack - OrderedIndex)
662   Вызывает ShiftIndexToFront(Index)
663   Вызывает PopFront()
665 Иначе
667   Вызывает ShiftIndexToBack(Index)
668   Вызывает Pop()
```

<a id="sym-1209797"></a>

## TRingBuffer::Remove

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 678 · function

```
SizeType TRingBuffer::Remove(const ElementType & Item)
```

AST · строки 678–681

```
680 Возвращает RemoveAll([&Item](const ElementType& ExistingItem) { return ExistingItem == Item; })
```

<a id="sym-1209798"></a>

## TRingBuffer::Remove::__anon62b382830102

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 680 · function

```
TRingBuffer::Remove::__anon62b382830102(const ElementType& ExistingItem)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [&Item]
680 Возвращает ExistingItem == Item
```

<a id="sym-1209799"></a>

## TRingBuffer::RemoveAll

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 690 · function

```
SizeType TRingBuffer::RemoveAll(PredicateType Predicate)
```

AST · строки 690–739

```
692 Если (AfterBack == Front)
694   Возвращает 0
697 Объявляет — StorageModuloType FirstRemoval;
698 Объявляет — ElementType* Data = GetStorage();
699 Цикл — for (FirstRemoval = Front; FirstRemoval != AfterBack; ++FirstRemoval)
701   Если (Predicate(Data[FirstRemoval & IndexMask]))
703     Выходит из ближайшего цикла или switch — break;
706 Если (FirstRemoval == AfterBack)
708   Возвращает 0
711 Объявляет — StorageModuloType WriteIndex = FirstRemoval;
712 Объявляет — StorageModuloType ReadIndex = FirstRemoval + 1;
713 Цикл с условием — while (ReadIndex != AfterBack)
715   Если (!Predicate(Data[ReadIndex & IndexMask]))
717     Если (NeedsDestructElements())
719       Вызывает DestructItem(&Data[WriteIndex & IndexMask])
721     Операция — ::new ((void*)&Data[WriteIndex & IndexMask]) ElementType(MoveTemp(Data[ReadIndex & IndexMask]))
722     Операция — ++WriteIndex
724   Операция — ++ReadIndex
726 Записывает в AfterBack значение WriteIndex
728 Объявляет — SizeType NumDeleted = static_cast<SizeType>(ReadIndex - WriteIndex);
729 Если (NeedsDestructElements())
731   Цикл с условием — while (WriteIndex != ReadIndex)
733     Вызывает DestructItem(&Data[WriteIndex & IndexMask])
734     Операция — ++WriteIndex
737 Вызывает SlackTrackerNumChanged()
738 Возвращает NumDeleted
```

<a id="sym-1209800"></a>

## TRingBuffer::operator ==

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 742 · function

```
bool TRingBuffer::operator ==(const TRingBuffer<ElementType,OtherAllocator> & Other) const
```

AST · строки 742–757

```
744 Объявляет — const IndexType LocalNum = Num();
745 Если (Other.Num() != LocalNum)
747   Возвращает false
749 Цикл — for (IndexType Index = 0; Index < LocalNum; ++Index)
751   Если (!(GetAtIndexNoCheck(Index) == Other.GetAtIndexNoCheck(Index)))
753     Возвращает false
756 Возвращает true
```

<a id="sym-1209801"></a>

## TRingBuffer::operator !=

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 760 · function

```
bool TRingBuffer::operator !=(const TRingBuffer<ElementType,OtherAllocator> & Other) const
```

AST · строки 760–763

```
762 Возвращает !(*this == Other)
```

<a id="sym-1209802"></a>

## TRingBuffer::Compact

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 769 · function

```
TArrayView<T> TRingBuffer::Compact()
```

AST · строки 769–780

```
771 Объявляет — StorageModuloType MaskedFront = Front & IndexMask;
772 Объявляет — const StorageModuloType MaskedAfterBack = AfterBack & IndexMask;
773 Если ((MaskedFront > MaskedAfterBack) | // Non-empty, non-full RingBuffer, and back pointer wraps around to be before front ((MaskedFront == MaskedAfterBack) & (AfterBack != Front) & (MaskedFront != 0)))
776   Вызывает Reallocate(Max())
777   Записывает в MaskedFront значение Front & IndexMask
779 Возвращает TArrayView<T>(GetStorage() + MaskedFront, Num())
```

<a id="sym-1209803"></a>

## TRingBuffer::GetAllocatedSize

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 789 · function

```
SIZE_T TRingBuffer::GetAllocatedSize(void) const
```

AST · строки 789–792

```
791 Возвращает Max() * sizeof(ElementType)
```

<a id="sym-1209804"></a>

## TRingBuffer::NeedsDestructElements

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 795 · function

```
bool TRingBuffer::NeedsDestructElements()
```

AST · строки 795–798

```
797 Возвращает !std::is_trivially_destructible_v<T>
```

<a id="sym-1209805"></a>

## TRingBuffer::Reallocate

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 801 · function

```
void TRingBuffer::Reallocate(SizeType NewCapacity)
```

AST · строки 801–860

```
803 Объявляет — ElementType* SrcData = GetStorage();
804 Объявляет — const SizeType SrcCapacity = static_cast<SizeType>(Max());
805 Объявляет — const SizeType SrcNum = static_cast<SizeType>(Num());
807 Вызывает check(NormalizeCapacity(NewCapacity) == NewCapacity)
808 Вызывает check(NewCapacity >= SrcNum)
810 Объявляет — StorageModuloType NewIndexMask;
811 Если (NewCapacity > 0 && SrcNum > 0)
814   Объявляет — ElementAllocatorType SwapStorageBuffer;
815   Вызывает AllocatorResizeAllocation(SwapStorageBuffer, 0, NewCapacity)
816   Объявляет — ElementType* SwapStorage = (ElementType*)SwapStorageBuffer.GetAllocation();
819   Объявляет — const StorageModuloType MaskedFront = Front & IndexMask;
820   Объявляет — const StorageModuloType MaskedAfterBack = AfterBack & IndexMask;
823   Если (MaskedFront >= MaskedAfterBack)
825     Объявляет — StorageModuloType WriteIndex = 0;
826     Цикл — for (StorageModuloType ReadIndex = MaskedFront; ReadIndex < SrcCapacity; ++ReadIndex)
828       Операция — ::new ((void*)&SwapStorage[WriteIndex++]) ElementType(MoveTemp(SrcData[ReadIndex]))
830     Вызывает DestructRange(MaskedFront, SrcCapacity)
831     Цикл — for (StorageModuloType ReadIndex = 0; ReadIndex < MaskedAfterBack; ++ReadIndex)
833       Операция — ::new ((void*)&SwapStorage[WriteIndex++]) ElementType(MoveTemp(SrcData[ReadIndex]))
835     Вызывает DestructRange(0, MaskedAfterBack)
837   Иначе
839     Объявляет — StorageModuloType WriteIndex = 0;
840     Цикл — for (StorageModuloType ReadIndex = MaskedFront; ReadIndex < MaskedAfterBack; ++ReadIndex)
842       Операция — ::new((void*)&SwapStorage[WriteIndex++]) ElementType(MoveTemp(SrcData[ReadIndex]))
844     Вызывает DestructRange(MaskedFront, MaskedAfterBack)
848   Вызывает AllocatorInstance.MoveToEmpty(SwapStorageBuffer)
849   Записывает в NewIndexMask значение NewCapacity - 1
851 Иначе
853   Вызывает AllocatorResizeAllocation(AllocatorInstance, 0, NewCapacity)
854   Записывает в NewIndexMask значение static_cast<StorageModuloType>(NewCapacity - 1)
857 Записывает в IndexMask значение NewIndexMask
858 Записывает в Front значение 0u
859 Записывает в AfterBack значение SrcNum
```

<a id="sym-1209806"></a>

## TRingBuffer::AllocatorResizeAllocation

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 862 · function

```
void TRingBuffer::AllocatorResizeAllocation(ElementAllocatorType & InAllocatorInstance,SizeType CurrentNum,SizeType NewArrayMax)
```

AST · строки 862–872

```
864 Если (TAllocatorTraits<Allocator>::SupportsElementAlignment)
866   Вызывает InAllocatorInstance.ResizeAllocation(CurrentNum, NewArrayMax, sizeof(ElementType), alignof(ElementType))
868 Иначе
870   Вызывает InAllocatorInstance.ResizeAllocation(CurrentNum, NewArrayMax, sizeof(ElementType))
```

<a id="sym-1209807"></a>

## TRingBuffer::SlackTrackerNumChanged

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 874 · function

```
void TRingBuffer::SlackTrackerNumChanged()
```

AST · строки 874–882

```
876 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
877   Если (TAllocatorTraits<Allocator>::SupportsSlackTracking)
879     Вызывает AllocatorInstance.SlackTrackerLogNum(Num())
```

<a id="sym-1209808"></a>

## TRingBuffer::DestructRange

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 890 · function

```
void TRingBuffer::DestructRange(StorageModuloType RangeStart,StorageModuloType RangeEnd)
```

AST · строки 890–915

```
892 Объявляет — const IndexType Capacity = Max();
893 Если (RangeEnd - RangeStart > static_cast<StorageModuloType>(Capacity))
895   Вызывает check(false)
896   Завершает вызов без значения
898 Объявляет — const StorageModuloType DestructCount = RangeEnd - RangeStart;
899 Если (NeedsDestructElements() && DestructCount > 0)
901   Объявляет — ElementType* Data = GetStorage();
902   Объявляет — const StorageModuloType MaskedRangeStart = RangeStart & IndexMask;
903   Объявляет — const StorageModuloType MaskedRangeEnd = RangeEnd & IndexMask;
904   Если (MaskedRangeStart >= MaskedRangeEnd)
906     Объявляет — const SizeType FirstDestructCount = (Capacity - MaskedRangeStart);
907     Вызывает DestructItems(Data + MaskedRangeStart, FirstDestructCount)
908     Вызывает DestructItems(Data, MaskedRangeEnd)
910   Иначе
912     Вызывает DestructItems(Data + MaskedRangeStart, DestructCount)
```

<a id="sym-1209809"></a>

## TRingBuffer::NormalizeCapacity

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 918 · function

```
SizeType TRingBuffer::NormalizeCapacity(SizeType InCapacity)
```

AST · строки 918–929

```
923 Объявляет — SizeType ResultCapacity = (InCapacity != 0)*FMath::RoundUpToPowerOfTwo(InCapacity);
927 Вызывает checkf(((static_cast<StorageModuloType>(ResultCapacity) <= (TNumericLimits<StorageModuloType>::Max() >> 1)) & (InCapacity <= ResultCapacity)), TEXT("Integer overflow in TRingBuffer capacity"))
928 Возвращает ResultCapacity
```

<a id="sym-1209810"></a>

## TRingBuffer::ConditionalIncrementCapacity

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 932 · function

```
void TRingBuffer::ConditionalIncrementCapacity()
```

AST · строки 932–935

```
934 Вызывает Reserve(Num() + 1)
```

<a id="sym-1209811"></a>

## TRingBuffer::ShiftLastToFirst

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 944 · function

```
void TRingBuffer::ShiftLastToFirst(StorageModuloType RangeFirst,StorageModuloType RangeLast,int RangeDirection)
```

AST · строки 944–976

```
948 Вызывает check((RangeLast - RangeFirst) * (RangeDirection == 1) + (RangeFirst - RangeLast) * (RangeDirection != -1) <= static_cast<StorageModuloType>(Max()))
950 Объявляет — ElementType* Data = GetStorage();
951 Объявляет — ElementType Copy(MoveTemp(Data[RangeLast & IndexMask]));
952 Если (NeedsDestructElements())
954   Цикл — for (StorageModuloType Index = RangeLast; Index != RangeFirst; Index += RangeDirection)
956     Объявляет — StorageModuloType OldValueIndex = Index & IndexMask;
957     Объявляет — StorageModuloType NewValueIndex = (Index + RangeDirection) & IndexMask;
958     Вызывает DestructItems(Data + OldValueIndex, 1)
959     Операция — ::new ((void*)(Data + OldValueIndex)) ElementType(MoveTemp(Data[NewValueIndex]))
961   Объявляет — StorageModuloType OldValueIndex = RangeFirst & IndexMask;
962   Вызывает DestructItems(Data + OldValueIndex, 1)
963   Операция — ::new ((void*)(Data + OldValueIndex)) ElementType(MoveTemp(Copy))
965 Иначе
967   Цикл — for (StorageModuloType Index = RangeLast; Index != RangeFirst; Index += RangeDirection)
969     Объявляет — StorageModuloType OldValueIndex = Index & IndexMask;
970     Объявляет — StorageModuloType NewValueIndex = (Index + RangeDirection) & IndexMask;
971     Операция — ::new ((void*)(Data + OldValueIndex)) ElementType(MoveTemp(Data[NewValueIndex]))
973   Объявляет — StorageModuloType OldValueIndex = RangeFirst & IndexMask;
974   Операция — ::new ((void*)(Data + OldValueIndex)) ElementType(MoveTemp(Copy))
```

<a id="sym-1209812"></a>

## TRingBuffer::GetStorage

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 979 · function

```
UE_FORCEINLINE_HINT const ElementType * TRingBuffer::GetStorage() const
```

AST · строки 979–982

```
981 Возвращает const_cast<TRingBuffer*>(this)->GetStorage()
```

<a id="sym-1209813"></a>

## TRingBuffer::GetStorage

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 985 · function

```
ElementType * TRingBuffer::GetStorage()
```

AST · строки 985–988

```
987 Возвращает (ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-1209814"></a>

## TRingBuffer::RangeCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 991 · function

```
void TRingBuffer::RangeCheck(IndexType Index) const
```

AST · строки 991–997

```
993 Если (Allocator::RequireRangeCheck)
995   Вызывает checkf((Index >= 0) & (Index < Num()), TEXT("RingBuffer index out of bounds: %i from a RingBuffer of size %i"), Index, Num())
```

<a id="sym-1209815"></a>

## TRingBuffer::PopRangeCheck

Source/Runtime/Core/Public/Containers/RingBuffer.h, строка 1000 · function

```
void TRingBuffer::PopRangeCheck(SizeType PopCount) const
```

AST · строки 1000–1006

```
1002 Если (Allocator::RequireRangeCheck)
1004   Вызывает checkf(PopCount <= static_cast<SizeType>(Num()), TEXT("RingBuffer PopCount out of bounds: %i from a RingBuffer of size %i"), PopCount, Num())
```

<a id="sym-1209816"></a>

## TScriptArray::GetData

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 24 · function

```
void * TScriptArray::GetData()
```

Возвращает результат this->GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает this->GetAllocation()
```

<a id="sym-1209817"></a>

## TScriptArray::GetData

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 28 · function

```
const void * TScriptArray::GetData() const
```

Возвращает результат this->GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает this->GetAllocation()
```

<a id="sym-1209818"></a>

## TScriptArray::IsValidIndex

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 32 · function

```
bool TScriptArray::IsValidIndex(int32 i) const
```

AST · строки 32–35

```
34 Возвращает i>=0 && i<ArrayNum
```

<a id="sym-1209819"></a>

## TScriptArray::IsEmpty

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 36 · function

```
bool TScriptArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 36–39

```
38 Возвращает ArrayNum == 0
```

<a id="sym-1209820"></a>

## TScriptArray::Num

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 40 · function

```
int32 TScriptArray::Num() const
```

AST · строки 40–45

```
42 Вызывает checkSlow(ArrayNum>=0)
43 Вызывает checkSlow(ArrayMax>=ArrayNum)
44 Возвращает ArrayNum
```

<a id="sym-1209821"></a>

## TScriptArray::NumUnchecked

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 46 · function

```
int32 TScriptArray::NumUnchecked() const
```

AST · строки 46–49

```
48 Возвращает ArrayNum
```

<a id="sym-1209822"></a>

## TScriptArray::Max

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 51 · function

```
int32 TScriptArray::Max() const
```

AST · строки 51–54

```
53 Возвращает ArrayMax
```

<a id="sym-1209823"></a>

## TScriptArray::InsertZeroed

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 55 · function

```
void TScriptArray::InsertZeroed(int32 Index,int32 Count,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 55–59

```
57 Вызывает Insert( Index, Count, NumBytesPerElement, AlignmentOfElement )
58 Вызывает FMemory::Memzero( (uint8*)this->GetAllocation()+(SIZE_T)Index*NumBytesPerElement, (SIZE_T)Count*NumBytesPerElement )
```

<a id="sym-1209824"></a>

## TScriptArray::Insert

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 60 · function

```
void TScriptArray::Insert(int32 Index,int32 Count,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 60–81

```
62 Вызывает check(Count>=0)
63 Вызывает check(ArrayNum>=0)
64 Вызывает check(ArrayMax>=ArrayNum)
65 Вызывает check(Index>=0)
66 Вызывает check(Index<=ArrayNum)
68 Объявляет — const int32 OldNum = ArrayNum;
69 Если ( (ArrayNum+=Count)>ArrayMax )
71   Вызывает ResizeGrow(OldNum, NumBytesPerElement, AlignmentOfElement)
73 Вызывает FMemory::Memmove ( (uint8*)this->GetAllocation() + ((SIZE_T)Index+Count )*NumBytesPerElement, (uint8*)this->GetAllocation() + ((SIZE_T)Index )*NumBytesPerElement, ((SIZE_T)OldNum-Index)*NumBytesPerElement )
80 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1209825"></a>

## TScriptArray::Add

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 82 · function

```
int32 TScriptArray::Add(int32 Count,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 82–97

```
84 Вызывает check(Count>=0)
85 Вызывает checkSlow(ArrayNum>=0)
86 Вызывает checkSlow(ArrayMax>=ArrayNum)
88 Объявляет — const int32 OldNum = ArrayNum;
89 Если ( (ArrayNum+=Count)>ArrayMax )
91   Вызывает ResizeGrow(OldNum, NumBytesPerElement, AlignmentOfElement)
94 Вызывает SlackTrackerNumChanged()
96 Возвращает OldNum
```

<a id="sym-1209826"></a>

## TScriptArray::AddZeroed

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 98 · function

```
int32 TScriptArray::AddZeroed(int32 Count,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 98–103

```
100 Объявляет — const int32 Index = Add( Count, NumBytesPerElement, AlignmentOfElement );
101 Вызывает FMemory::Memzero( (uint8*)this->GetAllocation()+ (SIZE_T)Index*NumBytesPerElement, (SIZE_T)Count*NumBytesPerElement )
102 Возвращает Index
```

<a id="sym-1209827"></a>

## TScriptArray::Shrink

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 104 · function

```
void TScriptArray::Shrink(int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 104–112

```
106 Вызывает checkSlow(ArrayNum>=0)
107 Вызывает checkSlow(ArrayMax>=ArrayNum)
108 Если (ArrayNum != ArrayMax)
110   Вызывает ResizeTo(ArrayNum, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209828"></a>

## TScriptArray::SetNumUninitialized

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 113 · function

```
void TScriptArray::SetNumUninitialized(int32 NewNum,int32 NumBytesPerElement,uint32 AlignmentOfElement,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 113–125

```
115 Вызывает checkSlow(NewNum >= 0)
116 Объявляет — int32 OldNum = Num();
117 Если (NewNum > OldNum)
119   Вызывает Add(NewNum - OldNum, NumBytesPerElement, AlignmentOfElement)
121 Иначе
121   Если (NewNum < OldNum)
123     Вызывает Remove(NewNum, OldNum - NewNum, NumBytesPerElement, AlignmentOfElement, AllowShrinking)
```

<a id="sym-1209829"></a>

## TScriptArray::MoveAssign

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 126 · function

```
void TScriptArray::MoveAssign(TScriptArray & Other,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 126–136

```
128 Вызывает checkSlow(this != &Other)
129 Вызывает Empty(0, NumBytesPerElement, AlignmentOfElement)
130 Вызывает this->MoveToEmpty(Other)
131 Записывает в ArrayNum значение Other.ArrayNum
131 Записывает в Other.ArrayNum значение 0
132 Записывает в ArrayMax значение Other.ArrayMax
132 Записывает в Other.ArrayMax значение 0
134 Вызывает this->SlackTrackerNumChanged()
135 Вызывает Other.SlackTrackerNumChanged()
```

<a id="sym-1209830"></a>

## TScriptArray::Empty

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 137 · function

```
void TScriptArray::Empty(int32 Slack,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 137–148

```
139 Вызывает checkSlow(Slack>=0)
140 Записывает в ArrayNum значение 0
142 Вызывает SlackTrackerNumChanged()
144 Если (Slack != ArrayMax)
146   Вызывает ResizeTo(Slack, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209831"></a>

## TScriptArray::Reset

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 149 · function

```
void TScriptArray::Reset(int32 NewSize,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 149–161

```
151 Если (NewSize <= ArrayMax)
153   Записывает в ArrayNum значение 0
155   Вызывает SlackTrackerNumChanged()
157 Иначе
159   Вызывает Empty(NewSize, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209832"></a>

## TScriptArray::SwapMemory

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 162 · function

```
void TScriptArray::SwapMemory(int32 A,int32 B,int32 NumBytesPerElement)
```

AST · строки 162–169

```
164 Вызывает FMemory::Memswap( (uint8*)this->GetAllocation()+((SIZE_T)NumBytesPerElement*A), (uint8*)this->GetAllocation()+((SIZE_T)NumBytesPerElement*B), NumBytesPerElement )
```

<a id="sym-1209833"></a>

## TScriptArray::TScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 170 · function

```
TScriptArray::TScriptArray()
```

AST · строки 170–174

```
171 Инициализирует — : ArrayNum( 0 ) , ArrayMax( 0 )
173 Пустое тело функции.
```

<a id="sym-1209834"></a>

## TScriptArray::CountBytes

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 175 · function

```
void TScriptArray::CountBytes(FArchive & Ar,int32 NumBytesPerElement) const
```

AST · строки 175–178

```
177 Вызывает Ar.CountBytes( (SIZE_T)ArrayNum*NumBytesPerElement, (SIZE_T)ArrayMax*NumBytesPerElement )
```

<a id="sym-1209835"></a>

## TScriptArray::CheckAddress

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 179 · function

```
void TScriptArray::CheckAddress(const void * Addr,int32 NumBytesPerElement) const
```

AST · строки 179–182

```
181 Вызывает checkf((const char*)Addr < (const char*)GetData() || (const char*)Addr >= ((const char*)GetData() + (SIZE_T)ArrayMax * NumBytesPerElement), TEXT("Attempting to use a container element (%p) which already comes from the container being modified (%p, ArrayMax: %lld, ArrayNum: %lld, SizeofElement: %d)!"), Addr, GetData(), (long long)ArrayMax, (long long)ArrayNum, NumBytesPerElement)
```

<a id="sym-1209836"></a>

## TScriptArray::GetSlack

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 186 · function

```
int32 TScriptArray::GetSlack() const
```

AST · строки 186–189

```
188 Возвращает ArrayMax - ArrayNum
```

<a id="sym-1209837"></a>

## TScriptArray::Remove

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 191 · function

```
void TScriptArray::Remove(int32 Index,int32 Count,int32 NumBytesPerElement,uint32 AlignmentOfElement,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 191–222

```
193 Если (Count)
195   Вызывает checkSlow(Count >= 0)
196   Вызывает checkSlow(Index >= 0)
197   Вызывает checkSlow(Index <= ArrayNum)
198   Вызывает checkSlow(Index + Count <= ArrayNum)
201   Объявляет — int32 NumToMove = ArrayNum - Index - Count;
202   Если (NumToMove)
204     Вызывает FMemory::Memmove ( (uint8*)this->GetAllocation() + ((SIZE_T)Index)* NumBytesPerElement, (uint8*)this->GetAllocation() + ((SIZE_T)Index + Count) * NumBytesPerElement, (SIZE_T)NumToMove * NumBytesPerElement )
211   Обновляет ArrayNum операцией -= с Count
213   Вызывает SlackTrackerNumChanged()
215   Если (AllowShrinking == EAllowShrinking::Yes)
217     Вызывает ResizeShrink(NumBytesPerElement, AlignmentOfElement)
219   Вызывает checkSlow(ArrayNum >= 0)
220   Вызывает checkSlow(ArrayMax >= ArrayNum)
```

<a id="sym-1209838"></a>

## TScriptArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 223 · function

```
SIZE_T TScriptArray::GetAllocatedSize(int32 NumBytesPerElement) const
```

AST · строки 223–226

```
225 Возвращает ((const typename AllocatorType::ForAnyElementType*)this)->GetAllocatedSize(ArrayMax, NumBytesPerElement)
```

<a id="sym-1209839"></a>

## TScriptArray::TScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 230 · function

```
TScriptArray::TScriptArray(int32 InNum,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 230–241

```
231 Инициализирует — : ArrayNum( 0 ) , ArrayMax( InNum )
234 Если (ArrayMax)
236   Вызывает ResizeInit(NumBytesPerElement, AlignmentOfElement)
238 Записывает в ArrayNum значение InNum
240 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1209840"></a>

## TScriptArray::ResizeInit

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 245 · function

```
FORCENOINLINE void TScriptArray::ResizeInit(int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 245–249

```
247 Записывает в ArrayMax значение this->CalculateSlackReserve(ArrayMax, NumBytesPerElement, AlignmentOfElement)
248 Вызывает this->ResizeAllocation(ArrayNum, ArrayMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209841"></a>

## TScriptArray::ResizeGrow

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 250 · function

```
FORCENOINLINE void TScriptArray::ResizeGrow(int32 OldNum,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 250–254

```
252 Записывает в ArrayMax значение this->CalculateSlackGrow(ArrayNum, ArrayMax, NumBytesPerElement, AlignmentOfElement)
253 Вызывает this->ResizeAllocation(OldNum, ArrayMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209842"></a>

## TScriptArray::ResizeShrink

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 255 · function

```
FORCENOINLINE void TScriptArray::ResizeShrink(int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 255–263

```
257 Объявляет — const int32 NewArrayMax = this->CalculateSlackShrink(ArrayNum, ArrayMax, NumBytesPerElement, AlignmentOfElement);
258 Если (NewArrayMax != ArrayMax)
260   Записывает в ArrayMax значение NewArrayMax
261   Вызывает this->ResizeAllocation(ArrayNum, ArrayMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209843"></a>

## TScriptArray::ResizeTo

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 264 · function

```
FORCENOINLINE void TScriptArray::ResizeTo(int32 NewMax,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 264–275

```
266 Если (NewMax)
268   Записывает в NewMax значение this->CalculateSlackReserve(NewMax, NumBytesPerElement)
270 Если (NewMax != ArrayMax)
272   Записывает в ArrayMax значение NewMax
273   Вызывает this->ResizeAllocation(ArrayNum, ArrayMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209844"></a>

## TScriptArray::SlackTrackerNumChanged

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 278 · function

```
void TScriptArray::SlackTrackerNumChanged()
```

AST · строки 278–286

```
280 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
281   Если (TAllocatorTraits<AllocatorType>::SupportsSlackTracking)
283     Вызывает ((typename AllocatorType::ForAnyElementType*)this)->SlackTrackerLogNum(ArrayNum)
```

<a id="sym-1209845"></a>

## TScriptArray::TScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 295 · function

```
TScriptArray::TScriptArray(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 295–300

```
296 Инициализирует — : ArrayNum(0) , ArrayMax(-1)
298 Пустое тело функции.
```

<a id="sym-1209846"></a>

## TScriptArray::operator ==

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 301 · function

```
bool TScriptArray::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда ArrayMax и правого операнда -1.

AST · строки 301–304

```
303 Возвращает ArrayMax == -1
```

<a id="sym-1209847"></a>

## TScriptArray::TScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 311 · function

```
TScriptArray::TScriptArray(const TScriptArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 311–311

```
311 Вызывает check(false)
```

<a id="sym-1209848"></a>

## TScriptArray::operator =

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 312 · function

```
void TScriptArray::operator =(const TScriptArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 312–312

```
312 Вызывает check(false)
```

<a id="sym-1209849"></a>

## FScriptArray::FScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 322 · prototype

```
FScriptArray::FScriptArray()
```

Явное объявление · строки 322–322

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209850"></a>

## FScriptArray::MoveAssign

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 324 · function

```
void FScriptArray::MoveAssign(FScriptArray & Other,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

Передаёт управление Super::MoveAssign с аргументами Other, NumBytesPerElement, AlignmentOfElement. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает Super::MoveAssign(Other, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1209851"></a>

## FScriptArray::FScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 330 · function

```
FScriptArray::FScriptArray(int32 InNum,int32 NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 330–333

```
331 Инициализирует — : TScriptArray<FHeapAllocator>(InNum, NumBytesPerElement, AlignmentOfElement)
332 Пустое тело функции.
```

<a id="sym-1209852"></a>

## FScriptArray::FScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 340 · function

```
FScriptArray::FScriptArray(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 340–343

```
341 Инициализирует — : TScriptArray(Tag)
342 Пустое тело функции.
```

<a id="sym-1209853"></a>

## FScriptArray::FScriptArray

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 350 · function

```
FScriptArray::FScriptArray(const FScriptArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 350–350

```
350 Вызывает check(false)
```

<a id="sym-1209854"></a>

## FScriptArray::operator =

Source/Runtime/Core/Public/Containers/ScriptArray.h, строка 351 · function

```
void FScriptArray::operator =(const FScriptArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 351–351

```
351 Вызывает check(false)
```

<a id="sym-1209855"></a>

## TScriptCompactSet::GetScriptLayout

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 20 · function

```
FScriptCompactSetLayout TScriptCompactSet::GetScriptLayout(int32 ElementSize,int32 ElementAlignment)
```

AST · строки 20–23

```
22 Возвращает { ElementSize, FGenericPlatformMath::Max<int32>(ElementAlignment, UE::Core::CompactHashTable::GetMemoryAlignment()) }
```

<a id="sym-1209856"></a>

## TScriptCompactSet::TScriptCompactSet

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 31 · function

```
TScriptCompactSet::TScriptCompactSet(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 31–33

```
31 Инициализирует — : Super(Tag)
32 Пустое тело функции.
```

<a id="sym-1209857"></a>

## TScriptCompactSet::TScriptCompactSet

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 38 · prototype

```
TScriptCompactSet::TScriptCompactSet()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209858"></a>

## TScriptCompactSet::IsValidIndex

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 40 · function

```
bool TScriptCompactSet::IsValidIndex(int32 Index) const
```

AST · строки 40–43

```
42 Возвращает Index >= 0 && Index < this->NumElements
```

<a id="sym-1209859"></a>

## TScriptCompactSet::NumUnchecked

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 45 · function

```
int32 TScriptCompactSet::NumUnchecked() const
```

AST · строки 45–48

```
47 Возвращает this->NumElements
```

<a id="sym-1209860"></a>

## TScriptCompactSet::GetData

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 50 · function

```
void * TScriptCompactSet::GetData(int32 Index,const FScriptCompactSetLayout & Layout)
```

AST · строки 50–53

```
52 Возвращает (uint8*)this->Elements.GetAllocation() + (Layout.Size * Index)
```

<a id="sym-1209861"></a>

## TScriptCompactSet::GetData

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 55 · function

```
const void * TScriptCompactSet::GetData(int32 Index,const FScriptCompactSetLayout & Layout) const
```

AST · строки 55–58

```
57 Возвращает (const uint8 *)this->Elements.GetAllocation() + (Layout.Size * Index)
```

<a id="sym-1209862"></a>

## TScriptCompactSet::MoveAssign

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 60 · function

```
void TScriptCompactSet::MoveAssign(TScriptCompactSet & Other,const FScriptCompactSetLayout & Layout)
```

AST · строки 60–70

```
62 Вызывает checkSlow(this != &Other)
64 Вызывает this->Elements.MoveToEmpty(Other.Elements)
65 Записывает в this->NumElements значение Other.NumElements
66 Записывает в this->MaxElements значение Other.MaxElements
68 Записывает в Other.NumElements значение 0
69 Записывает в Other.MaxElements значение 0
```

<a id="sym-1209863"></a>

## TScriptCompactSet::Empty

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 72 · function

```
void TScriptCompactSet::Empty(int32 Slack,const FScriptCompactSetLayout & Layout)
```

AST · строки 72–80

```
74 Вызывает this->ResizeAllocation(Slack, Layout)
75 Если (this->MaxElements)
77   Вызывает this->GetHashTableView(Layout).Reset()
79 Записывает в this->NumElements значение 0
```

<a id="sym-1209864"></a>

## TScriptCompactSet::RemoveAt

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 82 · function

```
void TScriptCompactSet::RemoveAt(int32 Index,const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<void (void *)> DestructItem)
```

AST · строки 82–117

```
84 Вызывает check(IsValidIndex(Index))
86 Объявляет — FCompactHashTableView HashTable = this->GetHashTableView(Layout);
88 Объявляет — void* Dst = GetData(Index, Layout);
89 Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
90   Объявляет — const uint32 DstKeyHash = HashTable.GetStoredKey(Index, this->NumElements);
91   Ветка препроцессора — #else
92     Объявляет — const uint32 DstKeyHash = GetKeyHash(Dst);
95 Объявляет — const int32 LastElementIndex = this->NumElements - 1;
96 Если (Index == LastElementIndex)
98   Вызывает HashTable.Remove(Index, DstKeyHash, Index, 0)
99   Вызывает DestructItem(Dst)
101 Иначе
103   Объявляет — void* Src = GetData(LastElementIndex, Layout);
104   Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
105     Объявляет — const uint32 SrcKeyHash = HashTable.GetStoredKey(LastElementIndex, this->NumElements);
106     Ветка препроцессора — #else
107       Объявляет — const uint32 SrcKeyHash = GetKeyHash(Src);
109   Вызывает HashTable.Remove(Index, DstKeyHash, LastElementIndex, SrcKeyHash)
110   Вызывает DestructItem(Dst)
113   Вызывает FMemory::Memmove(Dst, Src, Layout.Size)
116 Операция — --this->NumElements
```

<a id="sym-1209865"></a>

## TScriptCompactSet::AddUninitialized

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 125 · function

```
int32 TScriptCompactSet::AddUninitialized(const FScriptCompactSetLayout & Layout)
```

AST · строки 125–134

```
127 Вызывает checkSlow(this->NumElements >= 0 && this->MaxElements >= INDEX_NONE)
128 Если (this->NumElements == this->MaxElements)
130   Вызывает this->ResizeAllocation(this->AllocatorCalculateSlackGrow(this->NumElements + 1, Layout), Layout)
132 Операция — ++this->NumElements
133 Возвращает this->NumElements - 1
```

<a id="sym-1209866"></a>

## TScriptCompactSet::RemoveAtUninitialized

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 136 · function

```
void TScriptCompactSet::RemoveAtUninitialized(const FScriptCompactSetLayout & Layout,int32 Index)
```

AST · строки 136–141

```
139 Вызывает check(Index == this->NumElements - 1)
140 Операция — --this->NumElements
```

<a id="sym-1209867"></a>

## TScriptCompactSet::CommitLastUninitialized

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 143 · function

```
void TScriptCompactSet::CommitLastUninitialized(const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

AST · строки 143–147

```
145 Объявляет — const uint32 KeyHash = GetKeyHash(GetData(this->NumElements - 1, Layout));
146 Вызывает this->GetHashTableView(Layout).Add(this->NumElements - 1, KeyHash)
```

<a id="sym-1209868"></a>

## TScriptCompactSet::CommitAllUninitialized

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 149 · function

```
void TScriptCompactSet::CommitAllUninitialized(const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

AST · строки 149–152

```
150 Пустое тело функции.
```

<a id="sym-1209869"></a>

## TScriptCompactSet::Rehash

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 154 · function

```
void TScriptCompactSet::Rehash(const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

AST · строки 154–168

```
156 Если (this->MaxElements > 0)
158   Объявляет — const uint8* ElementData = this->Elements.GetAllocation();
159   Объявляет — FCompactHashTableView HashTable = this->GetHashTableView(Layout);
161   Вызывает HashTable.Reset()
163   Цикл — for (int32 Index = 0; Index < this->NumElements; ++Index)
165     Вызывает HashTable.Add(Index, GetKeyHash(ElementData + Layout.Size * Index))
```

<a id="sym-1209870"></a>

## TScriptCompactSet::FindIndex

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 170 · function

```
int32 TScriptCompactSet::FindIndex(const void * Element,const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 170–178

```
172 Если (this->NumElements)
174   Возвращает FindIndexImpl(Element, Layout, GetKeyHash(Element), EqualityFn)
177 Возвращает INDEX_NONE
```

<a id="sym-1209871"></a>

## TScriptCompactSet::FindIndexByHash

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 180 · function

```
int32 TScriptCompactSet::FindIndexByHash(const void * Element,const FScriptCompactSetLayout & Layout,uint32 KeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 180–188

```
182 Если (this->NumElements)
184   Возвращает FindIndexImpl(Element, Layout, KeyHash, EqualityFn)
187 Возвращает INDEX_NONE
```

<a id="sym-1209872"></a>

## TScriptCompactSet::FindOrAdd

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 190 · function

```
int32 TScriptCompactSet::FindOrAdd(const void * Element,const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn,TFunctionRef<void (void *)> ConstructFn)
```

AST · строки 190–200

```
192 Объявляет — uint32 KeyHash = GetKeyHash(Element);
193 Объявляет — int32 OldElementIndex = FindIndexByHash(Element, Layout, KeyHash, EqualityFn);
194 Если (OldElementIndex != INDEX_NONE)
196   Возвращает OldElementIndex
199 Возвращает AddNewElement(Layout, GetKeyHash, KeyHash, ConstructFn)
```

<a id="sym-1209873"></a>

## TScriptCompactSet::Add

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 202 · function

```
void TScriptCompactSet::Add(const void * Element,const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn,TFunctionRef<void (void *)> ConstructFn,TFunctionRef<void (void *)> DestructFn)
```

AST с фрагментами · строки 202–224

```
204 Объявляет — uint32 KeyHash = GetKeyHash(Element);
205 Объявляет — int32 OldElementIndex = FindIndexByHash(Element, Layout, KeyHash, EqualityFn);
206 Если (OldElementIndex != INDEX_NONE)
208   Объявляет — void* ElementPtr = GetData(OldElementIndex, Layout);
210   Вызывает DestructFn(ElementPtr)
211   Вызывает ConstructFn(ElementPtr)
215   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations warnings to stop warnings being thrown by our check macro. checkSlow(KeyHash == GetKeyHash(ElementPtr));
218   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
220 Иначе
222   Вызывает AddNewElement(Layout, GetKeyHash, KeyHash, ConstructFn)
```

<a id="sym-1209874"></a>

## TScriptCompactSet::FindIndexImpl

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 227 · function

```
int32 TScriptCompactSet::FindIndexImpl(const void * Element,const FScriptCompactSetLayout & Layout,uint32 KeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 227–230

```
229 Возвращает this->GetConstHashTableView(Layout).Find(KeyHash, this->NumElements, [Element, &Layout, &EqualityFn, this](uint32 Index) { return EqualityFn(Element, GetData(Index, Layout)); })
```

<a id="sym-1209875"></a>

## TScriptCompactSet::FindIndexImpl::__anonf9a3df410102

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 229 · function

```
TScriptCompactSet::FindIndexImpl::__anonf9a3df410102(uint32 Index)
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [Element, &Layout, &EqualityFn, this]
229 Возвращает EqualityFn(Element, GetData(Index, Layout))
```

<a id="sym-1209876"></a>

## TScriptCompactSet::AddNewElement

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 232 · function

```
int32 TScriptCompactSet::AddNewElement(const FScriptCompactSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,uint32 KeyHash,TFunctionRef<void (void *)> ConstructFn)
```

AST · строки 232–247

```
234 Вызывает checkSlow(this->NumElements >= 0 && this->MaxElements >= 0)
235 Если (this->NumElements == this->MaxElements)
237   Если (this->ResizeAllocationPreserveData(this->AllocatorCalculateSlackGrow(this->NumElements + 1, Layout), Layout))
239     Вызывает Rehash(Layout, GetKeyHash)
243 Вызывает this->GetHashTableView(Layout).Add(this->NumElements, KeyHash)
245 Вызывает ConstructFn(GetData(this->NumElements, Layout))
246 Возвращает this->NumElements++
```

<a id="sym-1209877"></a>

## TScriptCompactSet::TScriptCompactSet

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 252 · function

```
TScriptCompactSet::TScriptCompactSet(const TScriptCompactSet &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает check(false)
```

<a id="sym-1209878"></a>

## TScriptCompactSet::operator =

Source/Runtime/Core/Public/Containers/ScriptCompactSet.h, строка 253 · function

```
void TScriptCompactSet::operator =(const TScriptCompactSet &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 253–253

```
253 Вызывает check(false)
```

<a id="sym-1209879"></a>

## TScriptSparseSet::GetScriptLayout

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 28 · function

```
FScriptSparseSetLayout TScriptSparseSet::GetScriptLayout(int32 ElementSize,int32 ElementAlignment)
```

AST · строки 28–43

```
30 Объявляет — FScriptSparseSetLayout Result;
33 Объявляет — FStructBuilder SetElementStruct;
34 Объявляет — int32 ElementOffset = SetElementStruct.AddMember(ElementSize, ElementAlignment);
35 Записывает в Result.HashNextIdOffset значение SetElementStruct.AddMember(sizeof(FSetElementId), alignof(FSetElementId))
36 Записывает в Result.HashIndexOffset значение SetElementStruct.AddMember(sizeof(int32), alignof(int32))
37 Записывает в Result.Size значение SetElementStruct.GetSize()
38 Записывает в Result.SparseArrayLayout значение FScriptSparseArray::GetScriptLayout(SetElementStruct.GetSize(), SetElementStruct.GetAlignment())
40 Вызывает checkf(ElementOffset == 0, TEXT("The element inside the TSparseSetElement is expected to be at the start of the struct"))
42 Возвращает Result
```

<a id="sym-1209880"></a>

## TScriptSparseSet::TScriptSparseSet

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 45 · function

```
TScriptSparseSet::TScriptSparseSet()
```

AST · строки 45–48

```
46 Инициализирует — : HashSize(0)
47 Пустое тело функции.
```

<a id="sym-1209881"></a>

## TScriptSparseSet::TScriptSparseSet

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 56 · function

```
TScriptSparseSet::TScriptSparseSet(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 56–59

```
57 Инициализирует — : Elements(Tag)
58 Пустое тело функции.
```

<a id="sym-1209882"></a>

## TScriptSparseSet::operator ==

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 60 · function

```
bool TScriptSparseSet::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Elements и правого операнда Tag.

AST · строки 60–63

```
62 Возвращает Elements == Tag
```

<a id="sym-1209883"></a>

## TScriptSparseSet::IsValidIndex

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 68 · function

```
bool TScriptSparseSet::IsValidIndex(int32 Index) const
```

Возвращает результат Elements.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Elements.IsValidIndex(Index)
```

<a id="sym-1209884"></a>

## TScriptSparseSet::IsEmpty

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 73 · function

```
bool TScriptSparseSet::IsEmpty() const
```

Возвращает результат Elements.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Elements.IsEmpty()
```

<a id="sym-1209885"></a>

## TScriptSparseSet::IsCompact

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 78 · function

```
bool TScriptSparseSet::IsCompact() const
```

Возвращает результат Elements.IsCompact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Elements.IsCompact()
```

<a id="sym-1209886"></a>

## TScriptSparseSet::Num

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 83 · function

```
int32 TScriptSparseSet::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Elements.Num()
```

<a id="sym-1209887"></a>

## TScriptSparseSet::NumUnchecked

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 88 · function

```
int32 TScriptSparseSet::NumUnchecked() const
```

Возвращает результат Elements.NumUnchecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Elements.NumUnchecked()
```

<a id="sym-1209888"></a>

## TScriptSparseSet::Max

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 94 · function

```
int32 TScriptSparseSet::Max() const
```

Возвращает результат Elements.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Elements.Max()
```

<a id="sym-1209889"></a>

## TScriptSparseSet::GetMaxIndex

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 99 · function

```
int32 TScriptSparseSet::GetMaxIndex() const
```

Возвращает результат Elements.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Elements.GetMaxIndex()
```

<a id="sym-1209890"></a>

## TScriptSparseSet::GetData

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 104 · function

```
void * TScriptSparseSet::GetData(int32 Index,const FScriptSparseSetLayout & Layout)
```

Возвращает результат Elements.GetData с аргументами Index, Layout.SparseArrayLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Elements.GetData(Index, Layout.SparseArrayLayout)
```

<a id="sym-1209891"></a>

## TScriptSparseSet::GetData

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 109 · function

```
const void * TScriptSparseSet::GetData(int32 Index,const FScriptSparseSetLayout & Layout) const
```

Возвращает результат Elements.GetData с аргументами Index, Layout.SparseArrayLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Elements.GetData(Index, Layout.SparseArrayLayout)
```

<a id="sym-1209892"></a>

## TScriptSparseSet::MoveAssign

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 114 · function

```
void TScriptSparseSet::MoveAssign(TScriptSparseSet & Other,const FScriptSparseSetLayout & Layout)
```

AST · строки 114–121

```
116 Вызывает checkSlow(this != &Other)
117 Вызывает Empty(0, Layout)
118 Вызывает Elements.MoveAssign(Other.Elements, Layout.SparseArrayLayout)
119 Вызывает Hash.MoveToEmpty(Other.Hash)
120 Записывает в HashSize значение Other.HashSize
120 Записывает в Other.HashSize значение 0
```

<a id="sym-1209893"></a>

## TScriptSparseSet::Empty

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 123 · function

```
void TScriptSparseSet::Empty(int32 Slack,const FScriptSparseSetLayout & Layout)
```

AST · строки 123–145

```
126 Вызывает Elements.Empty(Slack, Layout.SparseArrayLayout)
129 Объявляет — const int32 DesiredHashSize = Allocator::GetNumberOfHashBuckets(Slack);
132 Если (Slack != 0 && (HashSize == 0 || HashSize != DesiredHashSize))
134   Записывает в HashSize значение DesiredHashSize
137   Вызывает Hash.ResizeAllocation(0, HashSize, sizeof(FSetElementId))
140 Объявляет — FSetElementId* HashPtr = Hash.GetAllocation();
141 Цикл — for (int32 I = 0; I < HashSize; ++I)
143   Записывает в HashPtr[I] значение FSetElementId()
```

<a id="sym-1209894"></a>

## TScriptSparseSet::RemoveAt

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 147 · function

```
void TScriptSparseSet::RemoveAt(int32 Index,const FScriptSparseSetLayout & Layout)
```

AST · строки 147–165

```
149 Вызывает check(IsValidIndex(Index))
151 Объявляет — void* ElementBeingRemoved = Elements.GetData(Index, Layout.SparseArrayLayout);
154 Цикл — for (FSetElementId* NextElementId = &GetTypedHash(GetHashIndexRef(ElementBeingRemoved, Layout)); NextElementId->IsValidId(); NextElementId = &GetHashNextIdRef(Elements.GetData(NextElementId->AsInteger(), Layout.SparseArrayLayout), Layout))
156   Если (NextElementId->AsInteger() == Index)
158     Записывает в *NextElementId значение GetHashNextIdRef(ElementBeingRemoved, Layout)
159     Выходит из ближайшего цикла или switch — break;
164 Вызывает Elements.RemoveAtUninitialized(Layout.SparseArrayLayout, Index)
```

<a id="sym-1209895"></a>

## TScriptSparseSet::AddUninitialized

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 173 · function

```
int32 TScriptSparseSet::AddUninitialized(const FScriptSparseSetLayout & Layout)
```

Возвращает результат Elements.AddUninitialized с аргументами Layout.SparseArrayLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Elements.AddUninitialized(Layout.SparseArrayLayout)
```

<a id="sym-1209896"></a>

## TScriptSparseSet::RemoveAtUninitialized

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 178 · function

```
void TScriptSparseSet::RemoveAtUninitialized(const FScriptSparseSetLayout & Layout,int32 Index)
```

Передаёт управление Elements.RemoveAtUninitialized с аргументами Layout.SparseArrayLayout, Index. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает Elements.RemoveAtUninitialized(Layout.SparseArrayLayout, Index)
```

<a id="sym-1209897"></a>

## TScriptSparseSet::CommitLastUninitialized

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 183 · function

```
void TScriptSparseSet::CommitLastUninitialized(const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

AST · строки 183–186

```
184 Пустое тело функции.
```

<a id="sym-1209898"></a>

## TScriptSparseSet::CommitAllUninitialized

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 188 · function

```
void TScriptSparseSet::CommitAllUninitialized(const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

Передаёт управление Rehash с аргументами Layout, GetKeyHash. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает Rehash(Layout, GetKeyHash)
```

<a id="sym-1209899"></a>

## TScriptSparseSet::Rehash

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 193 · function

```
void TScriptSparseSet::Rehash(const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash)
```

AST · строки 193–235

```
196 Вызывает Hash.ResizeAllocation(0,0,sizeof(FSetElementId))
198 Записывает в HashSize значение Allocator::GetNumberOfHashBuckets(Elements.Num())
199 Если (HashSize)
202   Вызывает checkSlow(FMath::IsPowerOfTwo(HashSize))
203   Вызывает Hash.ResizeAllocation(0, HashSize, sizeof(FSetElementId))
204   Цикл — for (int32 HashIndex = 0; HashIndex < HashSize; ++HashIndex)
206     Записывает в GetTypedHash(HashIndex) значение FSetElementId()
210   Объявляет — int32 Index = 0;
211   Объявляет — int32 Count = Elements.Num();
212   Цикл с условием — while (Count)
214     Если (Elements.IsValidIndex(Index))
216       Объявляет — FSetElementId ElementId = FSetElementId::FromInteger(Index);
218       Объявляет — void* Element = (uint8*)Elements.GetData(Index, Layout.SparseArrayLayout);
221       Объявляет — uint32 KeyHash = GetKeyHash(Element);
222       Объявляет — int32 HashIndex = KeyHash & (HashSize - 1);
223       Записывает в GetHashIndexRef(Element, Layout) значение KeyHash & (HashSize - 1)
226       Записывает в GetHashNextIdRef(Element, Layout) значение GetTypedHash(HashIndex)
227       Записывает в GetTypedHash(HashIndex) значение ElementId
229       Операция — --Count
232     Операция — ++Index
```

<a id="sym-1209900"></a>

## TScriptSparseSet::FindIndexImpl

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 238 · function

```
int32 TScriptSparseSet::FindIndexImpl(const void * Element,const FScriptSparseSetLayout & Layout,uint32 KeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 238–255

```
240 Объявляет — const int32 HashIndex = KeyHash & (HashSize - 1);
242 Объявляет — uint8* CurrentElement = nullptr;
243 Цикл — for (FSetElementId ElementId = GetTypedHash(HashIndex); ElementId.IsValidId(); ElementId = GetHashNextIdRef(CurrentElement, Layout))
247   Записывает в CurrentElement значение (uint8*)Elements.GetData(ElementId.AsInteger(), Layout.SparseArrayLayout)
248   Если (EqualityFn(Element, CurrentElement))
250     Возвращает ElementId.AsInteger()
254 Возвращает INDEX_NONE
```

<a id="sym-1209901"></a>

## TScriptSparseSet::FindIndex

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 258 · function

```
int32 TScriptSparseSet::FindIndex(const void * Element,const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 258–266

```
260 Если (Elements.Num())
262   Возвращает FindIndexImpl(Element, Layout, GetKeyHash(Element), EqualityFn)
265 Возвращает INDEX_NONE
```

<a id="sym-1209902"></a>

## TScriptSparseSet::FindIndexByHash

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 269 · function

```
int32 TScriptSparseSet::FindIndexByHash(const void * Element,const FScriptSparseSetLayout & Layout,uint32 KeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn) const
```

AST · строки 269–277

```
271 Если (Elements.Num())
273   Возвращает FindIndexImpl(Element, Layout, KeyHash, EqualityFn)
276 Возвращает INDEX_NONE
```

<a id="sym-1209903"></a>

## TScriptSparseSet::FindOrAdd

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 279 · function

```
int32 TScriptSparseSet::FindOrAdd(const void * Element,const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn,TFunctionRef<void (void *)> ConstructFn)
```

AST · строки 279–289

```
281 Объявляет — uint32 KeyHash = GetKeyHash(Element);
282 Объявляет — int32 OldElementIndex = FindIndexByHash(Element, Layout, KeyHash, EqualityFn);
283 Если (OldElementIndex != INDEX_NONE)
285   Возвращает OldElementIndex
288 Возвращает AddNewElement(Layout, GetKeyHash, KeyHash, ConstructFn)
```

<a id="sym-1209904"></a>

## TScriptSparseSet::Add

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 291 · function

```
void TScriptSparseSet::Add(const void * Element,const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,TFunctionRef<bool (const void *,const void *)> EqualityFn,TFunctionRef<void (void *)> ConstructFn,TFunctionRef<void (void *)> DestructFn)
```

AST с фрагментами · строки 291–313

```
293 Объявляет — uint32 KeyHash = GetKeyHash(Element);
294 Объявляет — int32 OldElementIndex = FindIndexByHash(Element, Layout, KeyHash, EqualityFn);
295 Если (OldElementIndex != INDEX_NONE)
297   Объявляет — void* ElementPtr = Elements.GetData(OldElementIndex, Layout.SparseArrayLayout);
299   Вызывает DestructFn(ElementPtr)
300   Вызывает ConstructFn(ElementPtr)
304   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations warnings to stop warnings being thrown by our check macro. checkSlow(KeyHash == GetKeyHash(ElementPtr));
307   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
309 Иначе
311   Вызывает AddNewElement(Layout, GetKeyHash, KeyHash, ConstructFn)
```

<a id="sym-1209905"></a>

## TScriptSparseSet::AddNewElement

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 316 · function

```
int32 TScriptSparseSet::AddNewElement(const FScriptSparseSetLayout & Layout,TFunctionRef<uint32 (const void *)> GetKeyHash,uint32 KeyHash,TFunctionRef<void (void *)> ConstructFn)
```

AST · строки 316–340

```
318 Объявляет — int32 NewElementIndex = Elements.AddUninitialized(Layout.SparseArrayLayout);
320 Объявляет — void* ElementPtr = Elements.GetData(NewElementIndex, Layout.SparseArrayLayout);
321 Вызывает ConstructFn(ElementPtr)
323 Объявляет — const int32 DesiredHashSize = FDefaultSparseSetAllocator::GetNumberOfHashBuckets(Num());
324 Если (!HashSize || HashSize < DesiredHashSize)
327   Вызывает Rehash(Layout, GetKeyHash)
329 Иначе
332   Объявляет — int32 HashIndex = KeyHash & (HashSize - 1);
333   Объявляет — FSetElementId& TypedHash = GetTypedHash(HashIndex);
334   Записывает в GetHashIndexRef(ElementPtr, Layout) значение HashIndex
335   Записывает в GetHashNextIdRef(ElementPtr, Layout) значение TypedHash
336   Записывает в TypedHash значение FSetElementId::FromInteger(NewElementIndex)
339 Возвращает NewElementIndex
```

<a id="sym-1209906"></a>

## TScriptSparseSet::GetTypedHash

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 360 · function

```
UE_FORCEINLINE_HINT FSetElementId & TScriptSparseSet::GetTypedHash(int32 HashIndex) const
```

Границы Ctags · строки 360–363

```
362 Возвращает ((FSetElementId*)Hash.GetAllocation())[HashIndex & (HashSize - 1)]
```

<a id="sym-1209907"></a>

## TScriptSparseSet::GetHashNextIdRef

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 365 · function

```
FSetElementId & TScriptSparseSet::GetHashNextIdRef(const void * Element,const FScriptSparseSetLayout & Layout)
```

Границы Ctags · строки 365–368

```
367 Возвращает *(FSetElementId*)((uint8*)Element + Layout.HashNextIdOffset)
```

<a id="sym-1209908"></a>

## TScriptSparseSet::GetHashIndexRef

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 370 · function

```
int32 & TScriptSparseSet::GetHashIndexRef(const void * Element,const FScriptSparseSetLayout & Layout)
```

Границы Ctags · строки 370–373

```
372 Возвращает *(int32*)((uint8*)Element + Layout.HashIndexOffset)
```

<a id="sym-1209909"></a>

## TScriptSparseSet::CheckConstraints

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 376 · function

```
void TScriptSparseSet::CheckConstraints()
```

AST · строки 376–394

```
378 Операция — typedef TScriptSparseSet ScriptType;
379 Операция — typedef TSparseSet<int32> RealType;
382 Операция — static_assert(sizeof (ScriptType) == sizeof (RealType), "TScriptSparseSet's size doesn't match TSparseSet");
383 Операция — static_assert(alignof(ScriptType) == alignof(RealType), "TScriptSparseSet's alignment doesn't match TSparseSet");
386 Операция — static_assert(sizeof(DeclVal<ScriptType>().Elements) == sizeof(DeclVal<RealType>().Elements), "TScriptSparseSet's Elements member size does not match TSparseSet's");
387 Операция — static_assert(sizeof(DeclVal<ScriptType>().Hash) == sizeof(DeclVal<RealType>().Hash), "TScriptSparseSet's Hash member size does not match TSparseSet's");
388 Операция — static_assert(sizeof(DeclVal<ScriptType>().HashSize) == sizeof(DeclVal<RealType>().HashSize), "TScriptSparseSet's HashSize member size does not match TSparseSet's");
391 Операция — static_assert(STRUCT_OFFSET(ScriptType, Elements) == STRUCT_OFFSET(RealType, Elements), "TScriptSparseSet's Elements member offset does not match TSparseSet's");
392 Операция — static_assert(STRUCT_OFFSET(ScriptType, Hash) == STRUCT_OFFSET(RealType, Hash), "TScriptSparseSet's Hash member offset does not match TSparseSet's");
393 Операция — static_assert(STRUCT_OFFSET(ScriptType, HashSize) == STRUCT_OFFSET(RealType, HashSize), "TScriptSparseSet's FirstFreeIndex member offset does not match TSparseSet's");
```

<a id="sym-1209910"></a>

## TScriptSparseSet::TScriptSparseSet

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 399 · function

```
TScriptSparseSet::TScriptSparseSet(const TScriptSparseSet &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 399–399

```
399 Вызывает check(false)
```

<a id="sym-1209911"></a>

## TScriptSparseSet::operator =

Source/Runtime/Core/Public/Containers/ScriptSparseSet.h, строка 400 · function

```
void TScriptSparseSet::operator =(const TScriptSparseSet &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 400–400

```
400 Вызывает check(false)
```

<a id="sym-1209912"></a>

## DefaultKeyFuncs::GetSetKey

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 59 · function

```
UE_FORCEINLINE_HINT KeyInitType DefaultKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 59–62

```
61 Возвращает Element
```

<a id="sym-1209913"></a>

## DefaultKeyFuncs::Matches

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 67 · function

```
UE_FORCEINLINE_HINT bool DefaultKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 67–70

```
69 Возвращает A == B
```

<a id="sym-1209914"></a>

## DefaultKeyFuncs::Matches

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 76 · function

```
UE_FORCEINLINE_HINT bool DefaultKeyFuncs::Matches(KeyInitType A,ComparableKey B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 76–79

```
78 Возвращает A == B
```

<a id="sym-1209915"></a>

## DefaultKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 82 · function

```
UE_FORCEINLINE_HINT uint32 DefaultKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetTypeHash(Key)
```

<a id="sym-1209916"></a>

## DefaultKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 89 · function

```
UE_FORCEINLINE_HINT uint32 DefaultKeyFuncs::GetKeyHash(ComparableKey Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GetTypeHash(Key)
```

<a id="sym-1209917"></a>

## MoveByRelocate

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 98 · function

```
void MoveByRelocate(T & A,T & B)
```

AST · строки 98–105

```
101 Вызывает A.~T()
104 Вызывает RelocateConstructItems<T>(&A, &B, 1)
```

<a id="sym-1209918"></a>

## FSetElementId::FSetElementId

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 114 · prototype

```
UE_FORCEINLINE_HINT FSetElementId::FSetElementId()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209919"></a>

## FSetElementId::IsValidId

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 117 · function

```
UE_FORCEINLINE_HINT bool FSetElementId::IsValidId() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 117–120

```
119 Возвращает Index != INDEX_NONE
```

<a id="sym-1209920"></a>

## operator ==

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 123 · function

```
UE_FORCEINLINE_HINT bool operator ==(const FSetElementId & A,const FSetElementId & B)
```

Результат определяет оператор == для левого операнда A.Index и правого операнда B.Index.

AST · строки 123–126

```
125 Возвращает A.Index == B.Index
```

<a id="sym-1209921"></a>

## operator !=

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 127 · function

```
UE_FORCEINLINE_HINT bool operator !=(const FSetElementId & A,const FSetElementId & B)
```

Результат определяет оператор != для левого операнда A.Index и правого операнда B.Index.

AST · строки 127–130

```
129 Возвращает A.Index != B.Index
```

<a id="sym-1209922"></a>

## FSetElementId::AsInteger

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 132 · function

```
UE_FORCEINLINE_HINT int32 FSetElementId::AsInteger() const
```

AST · строки 132–135

```
134 Возвращает Index
```

<a id="sym-1209923"></a>

## FSetElementId::FromInteger

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 137 · function

```
UE_FORCEINLINE_HINT FSetElementId FSetElementId::FromInteger(int32 Integer)
```

Возвращает результат FSetElementId с аргументами Integer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FSetElementId(Integer)
```

<a id="sym-1209924"></a>

## FSetElementId::FSetElementId

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 147 · function

```
UE_FORCEINLINE_HINT FSetElementId::FSetElementId(int32 InIndex)
```

Границы Ctags · строки 147–150

```
149 Пустое тело функции.
```

<a id="sym-1209925"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Containers/SetUtilities.h, строка 154 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FSetElementId)
```

[Одноимённые определения макроса](macros.md#macro-325)

Комментарий исходника

```
This is just an int32
```

<a id="sym-1209926"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 35 · prototype

```
UE::TSharedString::TSharedString()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209927"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 36 · prototype

```
UE::TSharedString::TSharedString(TSharedString && String)
```

[Разбор связанной реализации](symbols-1210.md#sym-1209952)

<a id="sym-1209928"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 37 · prototype

```
UE::TSharedString::TSharedString(const TSharedString & String)
```

[Разбор связанной реализации](symbols-1210.md#sym-1209953)

<a id="sym-1209929"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 38 · prototype

```
TSharedString & UE::TSharedString::operator =(TSharedString && String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1209930"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 39 · prototype

```
TSharedString & UE::TSharedString::operator =(const TSharedString & String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1209931"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 42 · prototype

```
UE::TSharedString::TSharedString(TStringView<CharType> String)
```

[Разбор связанной реализации](symbols-1210.md#sym-1209956)

Комментарий исходника

```
Allocates a copy of the string and constructs this as a reference to it.
```

<a id="sym-1209932"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 43 · function

```
UE_REWRITE UE::TSharedString::TSharedString(const CharType * String)
```

AST · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-1209933"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 49 · prototype

```
TSharedString & UE::TSharedString::operator =(TStringView<CharType> String)
```

Комментарий исходника

```
Allocates a copy of the string and assigns this as a reference to it.
```

<a id="sym-1209934"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 50 · function

```
UE_REWRITE TSharedString & UE::TSharedString::operator =(const CharType * String)
```

Границы Ctags · строки 50–53

```
52 Возвращает operator=(TStringView<CharType>(String))
```

<a id="sym-1209935"></a>

## UE::TSharedString::~TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 55 · function

```
UE::TSharedString::~TSharedString()
```

Передаёт управление Release с аргументами Chars. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Release(Chars)
```

<a id="sym-1209936"></a>

## UE::TSharedString::Reset

Source/Runtime/Core/Public/Containers/SharedString.h, строка 61 · function

```
void UE::TSharedString::Reset()
```

AST · строки 61–65

```
63 Вызывает Release(Chars)
64 Записывает в Chars значение nullptr
```

<a id="sym-1209937"></a>

## UE::TSharedString::IsEmpty

Source/Runtime/Core/Public/Containers/SharedString.h, строка 68 · function

```
bool UE::TSharedString::IsEmpty() const
```

Возвращает результат применения оператора ! к Chars.

AST · строки 68–71

```
70 Возвращает !Chars
```

<a id="sym-1209938"></a>

## UE::TSharedString::Len

Source/Runtime/Core/Public/Containers/SharedString.h, строка 74 · function

```
int32 UE::TSharedString::Len() const
```

AST · строки 74–77

```
76 Возвращает Chars ? reinterpret_cast<const int32*>(Chars)[-1] : 0
```

<a id="sym-1209939"></a>

## UE::TSharedString::operator *

Source/Runtime/Core/Public/Containers/SharedString.h, строка 80 · function

```
const CharType * UE::TSharedString::operator *() const
```

AST · строки 80–83

```
82 Возвращает Chars ? Chars : &NullChar
```

<a id="sym-1209940"></a>

## UE::TSharedString::GetAllocatedSize

Source/Runtime/Core/Public/Containers/SharedString.h, строка 86 · function

```
SIZE_T UE::TSharedString::GetAllocatedSize() const
```

AST · строки 86–89

```
88 Возвращает sizeof(int32) + sizeof(int32) + sizeof(CharType) + sizeof(CharType) * Len()
```

<a id="sym-1209941"></a>

## UE::TSharedString::ToView

Source/Runtime/Core/Public/Containers/SharedString.h, строка 92 · function

```
TStringView<CharType> UE::TSharedString::ToView() const
```

AST с фрагментами · строки 92–95

```
94 Возвращает {operator*(), Len()}
```

<a id="sym-1209942"></a>

## UE::TSharedString::UEOpEquals

Source/Runtime/Core/Public/Containers/SharedString.h, строка 100 · function

```
bool UE::TSharedString::UEOpEquals(const TSharedString & Rhs) const
```

AST · строки 100–103

```
102 Возвращает MakeStringView(*this).Equals(MakeStringView(Rhs), ESearchCase::IgnoreCase)
```

<a id="sym-1209943"></a>

## UE::TSharedString::UEOpEquals

Source/Runtime/Core/Public/Containers/SharedString.h, строка 104 · function

```
bool UE::TSharedString::UEOpEquals(const CharType * Rhs) const
```

AST · строки 104–107

```
106 Возвращает MakeStringView(*this).Equals(Rhs, ESearchCase::IgnoreCase)
```

<a id="sym-1209944"></a>

## UE::TSharedString::UEOpLessThan

Source/Runtime/Core/Public/Containers/SharedString.h, строка 108 · function

```
bool UE::TSharedString::UEOpLessThan(const TSharedString & Rhs) const
```

AST · строки 108–111

```
110 Возвращает MakeStringView(*this).Compare(MakeStringView(Rhs), ESearchCase::IgnoreCase) < 0
```

<a id="sym-1209945"></a>

## UE::TSharedString::UEOpLessThan

Source/Runtime/Core/Public/Containers/SharedString.h, строка 112 · function

```
bool UE::TSharedString::UEOpLessThan(const CharType * Rhs) const
```

AST · строки 112–115

```
114 Возвращает MakeStringView(*this).Compare(Rhs, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1209946"></a>

## UE::TSharedString::UEOpGreaterThan

Source/Runtime/Core/Public/Containers/SharedString.h, строка 116 · function

```
bool UE::TSharedString::UEOpGreaterThan(const CharType * Rhs) const
```

AST · строки 116–119

```
118 Возвращает MakeStringView(*this).Compare(Rhs, ESearchCase::IgnoreCase) > 0
```

<a id="sym-1209947"></a>

## UE::GetData

Source/Runtime/Core/Public/Containers/SharedString.h, строка 122 · function

```
const CharType * UE::GetData(const TSharedString String)
```

AST · строки 122–125

```
124 Возвращает *String
```

<a id="sym-1209948"></a>

## UE::GetNum

Source/Runtime/Core/Public/Containers/SharedString.h, строка 127 · function

```
auto UE::GetNum(const TSharedString String)
```

Возвращает результат String.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает String.Len()
```

<a id="sym-1209949"></a>

## UE::GetTypeHash

Source/Runtime/Core/Public/Containers/SharedString.h, строка 132 · function

```
uint32 UE::GetTypeHash(const TSharedString & String)
```

AST · строки 132–135

```
134 Возвращает GetTypeHash(MakeStringView(String))
```

<a id="sym-1209950"></a>

## UE::TSharedString::AddRef

Source/Runtime/Core/Public/Containers/SharedString.h, строка 137 · prototype

```
void UE::TSharedString::AddRef(CharType * Chars)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1210.md#sym-1209953) · [строка 182](symbols-1210.md#sym-1209955)

<a id="sym-1209951"></a>

## UE::TSharedString::Release

Source/Runtime/Core/Public/Containers/SharedString.h, строка 138 · prototype

```
void UE::TSharedString::Release(CharType * Chars)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 57](symbols-1210.md#sym-1209935) · [строка 63](symbols-1210.md#sym-1209936) · [строка 170](symbols-1210.md#sym-1209954) · [строка 183](symbols-1210.md#sym-1209955)

<a id="sym-1209952"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 152 · function

```
UE::TSharedString::TSharedString(TSharedString && String)
```

AST · строки 152–156

```
153 Инициализирует — : Chars(String.Chars)
155 Записывает в String.Chars значение nullptr
```

<a id="sym-1209953"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 159 · function

```
UE::TSharedString::TSharedString(const TSharedString & String)
```

AST · строки 159–163

```
160 Инициализирует — : Chars(String.Chars)
162 Вызывает AddRef(Chars)
```

<a id="sym-1209954"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 166 · function

```
TSharedString<CharType> & UE::TSharedString::operator =(TSharedString && String)
```

Границы Ctags · строки 166–175

```
168 Если (this != &String)
170   Вызывает Release(Chars)
171   Записывает в Chars значение String.Chars
172   Записывает в String.Chars значение nullptr
174 Возвращает *this
```

<a id="sym-1209955"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 178 · function

```
TSharedString<CharType> & UE::TSharedString::operator =(const TSharedString & String)
```

Границы Ctags · строки 178–186

```
180 Объявляет — CharType* OldChars = Chars;
181 Объявляет — CharType* NewChars = String.Chars;
182 Вызывает AddRef(NewChars)
183 Вызывает Release(OldChars)
184 Записывает в Chars значение NewChars
185 Возвращает *this
```

<a id="sym-1209956"></a>

## UE::TSharedString::TSharedString

Source/Runtime/Core/Public/Containers/SharedString.h, строка 189 · function

```
UE::TSharedString::TSharedString(const TStringView<CharType> String)
```

AST · строки 189–204

```
191 Если (const int32 Length = String.Len())
193   Операция — static_assert(alignof(int32) <= MIN_ALIGNMENT);
194   Операция — static_assert(alignof(int32) >= alignof(CharType));
195   Объявляет — const SIZE_T Size = sizeof(int32) + sizeof(int32) + sizeof(CharType) + sizeof(CharType) * Length;
196   Объявляет — int32* const Header = static_cast<int32*>(FMemory::Malloc(Size));
198   Операция — new((void*)&Header[0]) FRefCountType(1)
199   Операция — new((void*)&Header[1]) int32(Length)
200   Записывает в Chars значение reinterpret_cast<CharType*>(&Header[2])
201   Вызывает String.CopyString(Chars, Length)
202   Записывает в Chars[Length] значение CharType(0)
```

<a id="sym-1209957"></a>

## UE::TSharedString::operator =

Source/Runtime/Core/Public/Containers/SharedString.h, строка 207 · function

```
TSharedString<CharType> & UE::TSharedString::operator =(const TStringView<CharType> String)
```

Границы Ctags · строки 207–210

```
209 Возвращает *this = TSharedString(String)
```

<a id="sym-1209958"></a>

## UE::TSharedString::AddRef

Source/Runtime/Core/Public/Containers/SharedString.h, строка 213 · function

```
void UE::TSharedString::AddRef(CharType * const MaybeNullChars)
```

AST · строки 213–222

```
215 Если (MaybeNullChars)
217   Операция — static_assert(sizeof(int32) == sizeof(std::atomic<int32>));
218   Объявляет — int32* const Header = reinterpret_cast<int32*>(MaybeNullChars) - 2;
219   Объявляет — FRefCountType& RefCount = reinterpret_cast<FRefCountType&>(Header[0]);
220   Вызывает RefCount.AddRef<FMemory::Free>()
```

<a id="sym-1209959"></a>

## UE::TSharedString::Release

Source/Runtime/Core/Public/Containers/SharedString.h, строка 225 · function

```
void UE::TSharedString::Release(CharType * const MaybeNullChars)
```

AST · строки 225–234

```
227 Если (MaybeNullChars)
229   Операция — static_assert(sizeof(int32) == sizeof(std::atomic<int32>));
230   Объявляет — int32* const Header = reinterpret_cast<int32*>(MaybeNullChars) - 2;
231   Объявляет — FRefCountType& RefCount = reinterpret_cast<FRefCountType&>(Header[0]);
232   Вызывает RefCount.Release<FMemory::Free>()
```

<a id="sym-1209960"></a>

## UE::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/Core/Public/Containers/SharedString.h, строка 236 · prototype

```
UE::UE_OPS_NAMESPACE_VISIBLE(FSharedString)
```

[Одноимённые определения макроса](macros.md#macro-1970)

<a id="sym-1209961"></a>

## UE::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/Core/Public/Containers/SharedString.h, строка 237 · prototype

```
UE::UE_OPS_NAMESPACE_VISIBLE(FAnsiSharedString)
```

[Одноимённые определения макроса](macros.md#macro-1970)

<a id="sym-1209962"></a>

## UE::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/Core/Public/Containers/SharedString.h, строка 238 · prototype

```
UE::UE_OPS_NAMESPACE_VISIBLE(FWideSharedString)
```

[Одноимённые определения макроса](macros.md#macro-1970)

<a id="sym-1209963"></a>

## UE::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/Core/Public/Containers/SharedString.h, строка 239 · prototype

```
UE::UE_OPS_NAMESPACE_VISIBLE(FUtf8SharedString)
```

[Одноимённые определения макроса](macros.md#macro-1970)

<a id="sym-1209964"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 33 · prototype

```
TSortedMap::TSortedMap()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209965"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 34 · prototype

```
TSortedMap::TSortedMap(TSortedMap &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209966"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 35 · prototype

```
TSortedMap::TSortedMap(const TSortedMap &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1209967"></a>

## TSortedMap::operator =

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 36 · prototype

```
TSortedMap & TSortedMap::operator =(TSortedMap &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209968"></a>

## TSortedMap::operator =

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 37 · prototype

```
TSortedMap & TSortedMap::operator =(const TSortedMap &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1209969"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 41 · function

```
TSortedMap::TSortedMap(TSortedMap<KeyType,ValueType,OtherArrayAllocator,SortPredicate> && Other)
```

AST · строки 41–44

```
42 Инициализирует — : Pairs(MoveTemp(Other.Pairs))
43 Пустое тело функции.
```

<a id="sym-1209970"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 48 · function

```
TSortedMap::TSortedMap(const TSortedMap<KeyType,ValueType,OtherArrayAllocator,SortPredicate> & Other)
```

AST · строки 48–51

```
49 Инициализирует — : Pairs(Other.Pairs)
50 Пустое тело функции.
```

<a id="sym-1209971"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 54 · function

```
TSortedMap::TSortedMap(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

AST · строки 54–61

```
56 Вызывает this->Reserve((int32)InitList.size())
57 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
59   Вызывает this->Add(Element.Key, Element.Value)
```

<a id="sym-1209972"></a>

## TSortedMap::TSortedMap

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 69 · function

```
TSortedMap::TSortedMap(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 69–72

```
70 Инициализирует — : Pairs(Tag)
71 Пустое тело функции.
```

<a id="sym-1209973"></a>

## TSortedMap::operator ==

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 73 · function

```
bool TSortedMap::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Pairs и правого операнда Tag.

AST · строки 73–76

```
75 Возвращает Pairs == Tag
```

<a id="sym-1209974"></a>

## TSortedMap::operator =

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 83 · function

```
TSortedMap & TSortedMap::operator =(TSortedMap<KeyType,ValueType,OtherArrayAllocator,SortPredicate> && Other)
```

Границы Ctags · строки 83–87

```
85 Записывает в Pairs значение MoveTemp(Other.Pairs)
86 Возвращает *this
```

<a id="sym-1209975"></a>

## TSortedMap::operator =

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 91 · function

```
TSortedMap & TSortedMap::operator =(const TSortedMap<KeyType,ValueType,OtherArrayAllocator,SortPredicate> & Other)
```

Границы Ctags · строки 91–95

```
93 Записывает в Pairs значение Other.Pairs
94 Возвращает *this
```

<a id="sym-1209976"></a>

## TSortedMap::operator =

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 98 · function

```
TSortedMap & TSortedMap::operator =(std::initializer_list<TPairInitializer<const KeyType &,const ValueType &>> InitList)
```

Границы Ctags · строки 98–106

```
100 Вызывает this->Empty((int32)InitList.size())
101 Перебор — for (const TPairInitializer<const KeyType&, const ValueType&>& Element : InitList)
103   Вызывает this->Add(Element.Key, Element.Value)
105 Возвращает *this
```

<a id="sym-1209977"></a>

## TSortedMap::operator ==

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 109 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::operator ==(const TSortedMap & Other) const
```

Результат определяет оператор == для левого операнда Pairs и правого операнда Other.Pairs.

AST · строки 109–112

```
111 Возвращает Pairs == Other.Pairs
```

<a id="sym-1209978"></a>

## TSortedMap::operator !=

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 115 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::operator !=(const TSortedMap & Other) const
```

Результат определяет оператор != для левого операнда Pairs и правого операнда Other.Pairs.

AST · строки 115–118

```
117 Возвращает Pairs != Other.Pairs
```

<a id="sym-1209979"></a>

## TSortedMap::Empty

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 125 · function

```
UE_FORCEINLINE_HINT void TSortedMap::Empty(int32 ExpectedNumElements=0)
```

Передаёт управление Pairs.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Pairs.Empty(ExpectedNumElements)
```

<a id="sym-1209980"></a>

## TSortedMap::Reset

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 131 · function

```
UE_FORCEINLINE_HINT void TSortedMap::Reset()
```

Передаёт управление Pairs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает Pairs.Reset()
```

<a id="sym-1209981"></a>

## TSortedMap::Shrink

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 137 · function

```
UE_FORCEINLINE_HINT void TSortedMap::Shrink()
```

Передаёт управление Pairs.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Pairs.Shrink()
```

<a id="sym-1209982"></a>

## TSortedMap::Reserve

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 143 · function

```
UE_FORCEINLINE_HINT void TSortedMap::Reserve(int32 Number)
```

Передаёт управление Pairs.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Pairs.Reserve(Number)
```

<a id="sym-1209983"></a>

## TSortedMap::IsEmpty

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 154 · function

```
bool TSortedMap::IsEmpty() const
```

Возвращает результат Pairs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Pairs.IsEmpty()
```

<a id="sym-1209984"></a>

## TSortedMap::Num

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 160 · function

```
UE_FORCEINLINE_HINT int32 TSortedMap::Num() const
```

Возвращает результат Pairs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает Pairs.Num()
```

<a id="sym-1209985"></a>

## TSortedMap::Max

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 166 · function

```
UE_FORCEINLINE_HINT int32 TSortedMap::Max() const
```

Возвращает результат Pairs.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Pairs.Max()
```

<a id="sym-1209986"></a>

## TSortedMap::GetAllocatedSize

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 177 · function

```
UE_FORCEINLINE_HINT SIZE_T TSortedMap::GetAllocatedSize() const
```

Возвращает результат Pairs.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Pairs.GetAllocatedSize()
```

<a id="sym-1209987"></a>

## TSortedMap::CountBytes

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 183 · function

```
UE_FORCEINLINE_HINT void TSortedMap::CountBytes(FArchive & Ar) const
```

Передаёт управление Pairs.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Pairs.CountBytes(Ar)
```

<a id="sym-1209988"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 195 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(const KeyType & InKey,const ValueType & InValue)
```

Возвращает результат Emplace с аргументами  InKey , InValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–195

```
195 Возвращает Emplace( InKey , InValue )
```

<a id="sym-1209989"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 196 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(const KeyType & InKey,ValueType && InValue)
```

Границы Ctags · строки 196–196

```
196 Возвращает Emplace( InKey , MoveTemp(InValue))
```

<a id="sym-1209990"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 197 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(KeyType && InKey,const ValueType & InValue)
```

Границы Ctags · строки 197–197

```
197 Возвращает Emplace(MoveTemp(InKey), InValue )
```

<a id="sym-1209991"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 198 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(KeyType && InKey,ValueType && InValue)
```

Границы Ctags · строки 198–198

```
198 Возвращает Emplace(MoveTemp(InKey), MoveTemp(InValue))
```

<a id="sym-1209992"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 206 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(const KeyType & InKey)
```

Возвращает результат Emplace с аргументами  InKey . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–206

```
206 Возвращает Emplace( InKey )
```

<a id="sym-1209993"></a>

## TSortedMap::Add

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 207 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::Add(KeyType && InKey)
```

Границы Ctags · строки 207–207

```
207 Возвращает Emplace(MoveTemp(InKey))
```

<a id="sym-1209994"></a>

## TSortedMap::Emplace

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 217 · function

```
ValueType & TSortedMap::Emplace(InitKeyType && InKey,InitValueType && InValue)
```

Границы Ctags · строки 217–224

```
219 Объявляет — ElementType* DataPtr = AllocateMemoryForEmplace(InKey);
221 Операция — ::new((void*)DataPtr) ElementType(TPairInitializer<InitKeyType&&, InitValueType&&>(Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue)))
223 Возвращает DataPtr->Value
```

<a id="sym-1209995"></a>

## TSortedMap::Emplace

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 233 · function

```
ValueType & TSortedMap::Emplace(InitKeyType && InKey)
```

Границы Ctags · строки 233–240

```
235 Объявляет — ElementType* DataPtr = AllocateMemoryForEmplace(InKey);
237 Операция — ::new((void*)DataPtr) ElementType(TKeyInitializer<InitKeyType&&>(Forward<InitKeyType>(InKey)))
239 Возвращает DataPtr->Value
```

<a id="sym-1209996"></a>

## TSortedMap::Remove

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 248 · function

```
int32 TSortedMap::Remove(KeyInitType InKey,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ArrayAllocator> ())
```

AST · строки 248–260

```
250 Объявляет — int32 RemoveIndex = FindIndex(InKey);
252 Если (RemoveIndex == INDEX_NONE)
254   Возвращает 0
257 Вызывает Pairs.RemoveAt(RemoveIndex, AllowShrinking)
259 Возвращает 1
```

<a id="sym-1209997"></a>

## TSortedMap::FindKey

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 268 · function

```
const KeyType * TSortedMap::FindKey(ValueInitType Value) const
```

AST · строки 268–278

```
270 Цикл — for(typename ElementArrayType::TConstIterator PairIt(Pairs);PairIt;++PairIt)
272   Если (PairIt->Value == Value)
274     Возвращает &PairIt->Key
277 Возвращает nullptr
```

<a id="sym-1209998"></a>

## TSortedMap::Find

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 286 · function

```
ValueType * TSortedMap::Find(KeyInitType Key)
```

AST · строки 286–296

```
288 Объявляет — int32 FoundIndex = FindIndex(Key);
290 Если (FoundIndex != INDEX_NONE)
292   Возвращает &Pairs[FoundIndex].Value
295 Возвращает nullptr
```

<a id="sym-1209999"></a>

## TSortedMap::Find

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 298 · function

```
UE_FORCEINLINE_HINT const ValueType * TSortedMap::Find(KeyInitType Key) const
```

AST · строки 298–301

```
300 Возвращает const_cast<TSortedMap*>(this)->Find(Key)
```

<a id="sym-1210000"></a>

## TSortedMap::FindOrAdd

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 310 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::FindOrAdd(const KeyType & Key)
```

Возвращает результат FindOrAddImpl с аргументами  Key . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 310–310

```
310 Возвращает FindOrAddImpl( Key )
```

