# Записи 1575001–1576000

[По модулям](README.md) · [Предыдущий том](symbols-1575.md) · [Следующий том](symbols-1577.md)

<a id="sym-1575001"></a>

## uLang::TArrayG::RemoveAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1890 · function

```
int32_t uLang::TArrayG::RemoveAll(const PREDICATE_CLASS & Predicate)
```

AST · строки 1890–1929

```
1892 Объявляет — const int32_t OriginalNum = _ArrayNum;
1893 Если (!OriginalNum)
1895   Возвращает 0
1898 Объявляет — int32_t WriteIndex = 0;
1899 Объявляет — int32_t ReadIndex = 0;
1900 Объявляет — bool NotMatch = !Predicate(GetData()[ReadIndex]);
1901 Тело цикла — do
1903   Объявляет — int32_t RunStartIndex = ReadIndex++;
1904   Цикл с условием — while (ReadIndex < OriginalNum && NotMatch == !Predicate(GetData()[ReadIndex]))
1906     Операция — ReadIndex++
1908   Объявляет — int32_t RunLength = ReadIndex - RunStartIndex;
1909   Вызывает ULANG_ASSERTF(RunLength > 0, "RunLength must be positive here.")
1910   Если (NotMatch)
1913     Если (WriteIndex != RunStartIndex)
1915       Вызывает RelocateConstructElements<ElementType>(&GetData()[WriteIndex], &GetData()[RunStartIndex], RunLength)
1917     Обновляет WriteIndex операцией += с RunLength
1919   Иначе
1922     Вызывает DestructElements(GetData() + RunStartIndex, RunLength)
1924   Записывает в NotMatch значение !NotMatch
1901 Условие продолжения — (ReadIndex < OriginalNum)
1927 Записывает в _ArrayNum значение WriteIndex
1928 Возвращает OriginalNum - _ArrayNum
```

<a id="sym-1575002"></a>

## uLang::TArrayG::RemoveAllSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1938 · function

```
void uLang::TArrayG::RemoveAllSwap(const PREDICATE_CLASS & Predicate,bool bAllowShrinking=true)
```

AST · строки 1938–1951

```
1940 Цикл — for (int32_t ItemIndex = 0; ItemIndex < Num();)
1942   Если (Predicate((*this)[ItemIndex]))
1944     Вызывает RemoveAtSwap(ItemIndex, 1, bAllowShrinking)
1946   Иначе
1948     Операция — ++ItemIndex
```

<a id="sym-1575003"></a>

## uLang::TArrayG::RemoveSingleSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1962 · function

```
int32_t uLang::TArrayG::RemoveSingleSwap(const ElementType & Item,bool bAllowShrinking=true)
```

AST · строки 1962–1974

```
1964 Объявляет — int32_t Index = Find(Item);
1965 Если (Index == IndexNone)
1967   Возвращает 0
1970 Вызывает RemoveAtSwap(Index, 1, bAllowShrinking)
1973 Возвращает 1
```

<a id="sym-1575004"></a>

## uLang::TArrayG::RemoveSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 1986 · function

```
int32_t uLang::TArrayG::RemoveSwap(const ElementType & Item)
```

AST · строки 1986–1999

```
1988 Вызывает CheckAddress(&Item)
1990 Объявляет — const int32_t OriginalNum = _ArrayNum;
1991 Цикл — for (int32_t Index = 0; Index < _ArrayNum; Index++)
1993   Если ((*this)[Index] == Item)
1995     Вызывает RemoveAtSwap(Index--)
1998 Возвращает OriginalNum - _ArrayNum
```

<a id="sym-1575005"></a>

## uLang::TArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2007 · function

```
ElementType * uLang::TArrayG::begin()
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2007–2007

```
2007 Возвращает GetData()
```

<a id="sym-1575006"></a>

## uLang::TArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2008 · function

```
const ElementType * uLang::TArrayG::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2008

```
2008 Возвращает GetData()
```

<a id="sym-1575007"></a>

## uLang::TArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2009 · function

```
ElementType * uLang::TArrayG::end()
```

AST · строки 2009–2009

```
2009 Возвращает GetData() + Num()
```

<a id="sym-1575008"></a>

## uLang::TArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2010 · function

```
const ElementType * uLang::TArrayG::end() const
```

AST · строки 2010–2010

```
2010 Возвращает GetData() + Num()
```

<a id="sym-1575009"></a>

## uLang::TArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2022 · function

```
void uLang::TArrayG::Sort()
```

AST · строки 2022–2025

```
2024 Вызывает Algo::Sort( *this, TDereferenceWrapper<TLess<ElementType>>( TLess<ElementType>() ) )
```

<a id="sym-1575010"></a>

## uLang::TArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2038 · function

```
void uLang::TArrayG::Sort(const PredicateType & Predicate)
```

AST · строки 2038–2041

```
2040 Вызывает Algo::Sort( *this, TDereferenceWrapper<PredicateType>( Predicate ) )
```

<a id="sym-1575011"></a>

## uLang::TArrayG::StableSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2044 · function

```
void uLang::TArrayG::StableSort(const PredicateType & Predicate)
```

AST · строки 2044–2047

```
2046 Вызывает Algo::StableSort(*this, TDereferenceWrapper<PredicateType>( Predicate ) )
```

<a id="sym-1575012"></a>

## uLang::TArrayG::RemoveSuccessiveDuplicates

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2052 · function

```
void uLang::TArrayG::RemoveSuccessiveDuplicates()
```

AST · строки 2052–2067

```
2054 Объявляет — ElementType* LastEntry = nullptr;
2055 Объявляет — int32_t ToIndex = 0;
2056 Объявляет — int32_t FromIndex = 0;
2057 Цикл с условием — while (FromIndex < Num())
2059   Объявляет — ElementType ThisEntry = Move((*this)[FromIndex++]);
2060   Если (!LastEntry || !(*LastEntry == ThisEntry))
2062     Записывает в LastEntry значение &(*this)[ToIndex]
2063     Записывает в (*this)[ToIndex++] значение Move(ThisEntry)
2066 Вызывает RemoveAt(ToIndex, Num() - ToIndex)
```

<a id="sym-1575013"></a>

## uLang::TArrayG::ResizeGrow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2071 · function

```
ULANG_FORCENOINLINE void uLang::TArrayG::ResizeGrow(int32_t OldNum)
```

AST · строки 2071–2075

```
2073 Записывает в _ArrayMax значение _ElementStorage.CalculateSlackGrow(_ArrayNum, _ArrayMax, sizeof(ElementType))
2074 Вызывает _ElementStorage.ResizeAllocation(OldNum, _ArrayMax, sizeof(ElementType))
```

<a id="sym-1575014"></a>

## uLang::TArrayG::ResizeShrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2076 · function

```
ULANG_FORCENOINLINE void uLang::TArrayG::ResizeShrink()
```

AST · строки 2076–2085

```
2078 Объявляет — const int32_t NewArrayMax = _ElementStorage.CalculateSlackShrink(_ArrayNum, _ArrayMax, sizeof(ElementType));
2079 Если (NewArrayMax != _ArrayMax)
2081   Записывает в _ArrayMax значение NewArrayMax
2082   Вызывает ULANG_ASSERTF(_ArrayMax >= _ArrayNum, "Attempted to shrink array to less than its count.")
2083   Вызывает _ElementStorage.ResizeAllocation(_ArrayNum, _ArrayMax, sizeof(ElementType))
```

<a id="sym-1575015"></a>

## uLang::TArrayG::ResizeTo

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2086 · function

```
ULANG_FORCENOINLINE void uLang::TArrayG::ResizeTo(int32_t NewMax)
```

AST · строки 2086–2097

```
2088 Если (NewMax)
2090   Записывает в NewMax значение _ElementStorage.CalculateSlackReserve(NewMax, sizeof(ElementType))
2092 Если (NewMax != _ArrayMax)
2094   Записывает в _ArrayMax значение NewMax
2095   Вызывает _ElementStorage.ResizeAllocation(_ArrayNum, _ArrayMax, sizeof(ElementType))
```

<a id="sym-1575016"></a>

## uLang::TArrayG::ResizeForCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2098 · function

```
ULANG_FORCENOINLINE void uLang::TArrayG::ResizeForCopy(int32_t NewMax,int32_t PrevMax)
```

AST · строки 2098–2109

```
2100 Если (NewMax)
2102   Записывает в NewMax значение _ElementStorage.CalculateSlackReserve(NewMax, sizeof(ElementType))
2104 Если (NewMax != PrevMax)
2106   Вызывает _ElementStorage.ResizeAllocation(0, NewMax, sizeof(ElementType))
2108 Записывает в _ArrayMax значение NewMax
```

<a id="sym-1575017"></a>

## uLang::TArrayG::CopyToEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2123 · function

```
void uLang::TArrayG::CopyToEmpty(const OtherElementType * OtherData,int32_t OtherNum,int32_t PrevMax,int32_t ExtraSlack)
```

AST · строки 2123–2136

```
2125 Вызывает ULANG_ASSERTF(ExtraSlack >= 0, "Array slack must be positive.")
2126 Записывает в _ArrayNum значение OtherNum
2127 Если (OtherNum || ExtraSlack || PrevMax)
2129   Вызывает ResizeForCopy(OtherNum + ExtraSlack, PrevMax)
2130   Вызывает ConstructElements<ElementType>(GetData(), OtherData, OtherNum)
2132 Иначе
2134   Записывает в _ArrayMax значение 0
```

<a id="sym-1575018"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Array.h, строка 2190 · function

```
uint32_t uLang::GetTypeHash(const TArray<T> Array)
```

AST · строки 2190–2198

```
2192 Объявляет — uint32_t Result = 0;
2193 Перебор — for (const T& Element : Array)
2195   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Element))
2197 Возвращает Result
```

<a id="sym-1575019"></a>

## uLang::TDirectedGraph::AddNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 19 · function

```
NodeId uLang::TDirectedGraph::AddNode(const InElementType & Item)
```

Возвращает результат _Nodes.Emplace с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает _Nodes.Emplace(Item)
```

<a id="sym-1575020"></a>

## uLang::TDirectedGraph::AddNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 24 · function

```
NodeId uLang::TDirectedGraph::AddNode(InElementType && Item)
```

AST · строки 24–27

```
26 Возвращает _Nodes.Emplace(uLang::MoveIfPossible(Item))
```

<a id="sym-1575021"></a>

## uLang::TDirectedGraph::AddDirectedEdge

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 29 · function

```
bool uLang::TDirectedGraph::AddDirectedEdge(const NodeId From,const NodeId To)
```

AST · строки 29–38

```
31 Если (ULANG_ENSUREF(_Nodes.IsValidIndex(From) && _Nodes.IsValidIndex(To), "Invalid edge indices."))
33   Вызывает _Nodes[From]._Successors.Add(To)
34   Операция — ++_Nodes[To]._InDegree
35   Возвращает true
37 Возвращает false
```

<a id="sym-1575022"></a>

## uLang::TDirectedGraph::AddDirectedEdgeUnique

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 40 · function

```
bool uLang::TDirectedGraph::AddDirectedEdgeUnique(const NodeId From,const NodeId To)
```

AST · строки 40–54

```
42 Если (ULANG_ENSUREF(_Nodes.IsValidIndex(From) && _Nodes.IsValidIndex(To), "Invalid edge indices."))
44   Объявляет — TArrayG<int32_t, TInlineElementAllocator<4>>& FromSuccessors = _Nodes[From]._Successors;
45   Объявляет — int32_t PrevNumSuccessors = FromSuccessors.Num();
46   Вызывает FromSuccessors.AddUnique(To)
47   Если (FromSuccessors.Num() > PrevNumSuccessors)
49     Операция — ++_Nodes[To]._InDegree
50     Возвращает true
53 Возвращает false
```

<a id="sym-1575023"></a>

## uLang::TDirectedGraph::Reserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 56 · function

```
void uLang::TDirectedGraph::Reserve(int32_t NodesSlack,int32_t EdgesSlack=0)
```

Передаёт управление _Nodes.Reserve с аргументами NodesSlack. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает _Nodes.Reserve(NodesSlack)
```

<a id="sym-1575024"></a>

## uLang::TDirectedGraph::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 61 · function

```
void uLang::TDirectedGraph::Empty(int32_t NodesSlack=0,int32_t EdgesSlack=0)
```

Передаёт управление _Nodes.Empty с аргументами NodesSlack. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает _Nodes.Empty(NodesSlack)
```

<a id="sym-1575025"></a>

## uLang::TDirectedGraph::NumNodes

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 66 · function

```
int32_t uLang::TDirectedGraph::NumNodes() const
```

Возвращает результат _Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает _Nodes.Num()
```

<a id="sym-1575026"></a>

## uLang::TDirectedGraph::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 71 · function

```
const InElementType & uLang::TDirectedGraph::operator [](NodeId Index) const
```

Границы Ctags · строки 71–74

```
73 Возвращает _Nodes[Index]._Item
```

<a id="sym-1575027"></a>

## uLang::TDirectedGraph::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 76 · function

```
InElementType & uLang::TDirectedGraph::operator [](NodeId Index)
```

Границы Ctags · строки 76–79

```
78 Возвращает _Nodes[Index]._Item
```

<a id="sym-1575028"></a>

## uLang::TDirectedGraph::TopologicalSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 81 · prototype

```
bool uLang::TDirectedGraph::TopologicalSort(TArray<InElementType> & OutItems) const
```

[Разбор связанной реализации](symbols-1576.md#sym-1575051)

<a id="sym-1575029"></a>

## uLang::TDirectedGraph::TopologicalSort_Pointers

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 82 · prototype

```
bool uLang::TDirectedGraph::TopologicalSort_Pointers(TArray<const InElementType * > & OutItems) const
```

[Разбор связанной реализации](symbols-1576.md#sym-1575052)

<a id="sym-1575030"></a>

## uLang::TDirectedGraph::TopologicalSort_Pointers

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 83 · prototype

```
bool uLang::TDirectedGraph::TopologicalSort_Pointers(TArray<InElementType * > & OutItems)
```

[Разбор связанной реализации](symbols-1576.md#sym-1575053)

<a id="sym-1575031"></a>

## uLang::TDirectedGraph::FindCycles

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 85 · prototype

```
TArray<TArray<NodeId>> uLang::TDirectedGraph::FindCycles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1575032"></a>

## uLang::TDirectedGraph::SNode::SNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 92 · function

```
uLang::TDirectedGraph::SNode::SNode(const InElementType & Item)
```

AST · строки 92–92

```
92 Инициализирует — : _Item(Item)
92 Пустое тело функции.
```

<a id="sym-1575033"></a>

## uLang::TDirectedGraph::SNode::SNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 93 · function

```
uLang::TDirectedGraph::SNode::SNode(InElementType && Item)
```

AST · строки 93–93

```
93 Инициализирует — : _Item(Move(Item))
93 Пустое тело функции.
```

<a id="sym-1575034"></a>

## uLang::TDiGraphTopologicalIterator_Base::TDiGraphTopologicalIterator_Base

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 111 · function

```
uLang::TDiGraphTopologicalIterator_Base::TDiGraphTopologicalIterator_Base(const DiGraphType & InContainer)
```

Передаёт управление Reset с аргументами InContainer. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Reset(InContainer)
```

<a id="sym-1575035"></a>

## uLang::TDiGraphTopologicalIterator_Base::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 116 · function

```
uLang::TDiGraphTopologicalIterator_Base::operator bool() const
```

Границы Ctags · строки 116–119

```
118 Возвращает !_NodesToVisit.IsEmpty()
```

<a id="sym-1575036"></a>

## uLang::TDiGraphTopologicalIterator_Base::SkipCurrent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 122 · function

```
DiGraphType::NodeId uLang::TDiGraphTopologicalIterator_Base::SkipCurrent()
```

Возвращает результат _NodesToVisit.Pop с аргументами /*bAllowShrinking =*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает _NodesToVisit.Pop(/*bAllowShrinking =*/false)
```

<a id="sym-1575037"></a>

## uLang::TDiGraphTopologicalIterator_Base::Enqueue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 127 · function

```
void uLang::TDiGraphTopologicalIterator_Base::Enqueue(TArray<typename DiGraphType::NodeId> && NodesToVisit)
```

Передаёт управление _NodesToVisit.Append с аргументами NodesToVisit. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает _NodesToVisit.Append(NodesToVisit)
```

<a id="sym-1575038"></a>

## uLang::TDiGraphTopologicalIterator_Base::Increment

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 133 · function

```
void uLang::TDiGraphTopologicalIterator_Base::Increment(const DiGraphType & Container)
```

AST · строки 133–151

```
135 Если (_NodesToVisit.Num() > 0)
137   Объявляет — const int32_t NodeIndex = _NodesToVisit.Pop(/*bAllowShrinking =*/false);
139   Объявляет — const typename DiGraphType::SNode& Node = Container._Nodes[NodeIndex];
141   Перебор — for (int32_t SuccessorIndex : Node._Successors)
144     Если (++_VisitCounters[SuccessorIndex] == Container._Nodes[SuccessorIndex]._InDegree)
147       Вызывает _NodesToVisit.Push(SuccessorIndex)
```

<a id="sym-1575039"></a>

## uLang::TDiGraphTopologicalIterator_Base::CurrentNodeIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 153 · function

```
DiGraphType::NodeId uLang::TDiGraphTopologicalIterator_Base::CurrentNodeIndex() const
```

Возвращает результат _NodesToVisit.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает _NodesToVisit.Top()
```

<a id="sym-1575040"></a>

## uLang::TDiGraphTopologicalIterator_Base::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 158 · function

```
void uLang::TDiGraphTopologicalIterator_Base::Reset(const DiGraphType & Container)
```

AST · строки 158–172

```
160 Вызывает _NodesToVisit.Empty(Container._Nodes.Num())
162 Цикл — for (int32_t NodeIndex = 0; NodeIndex < Container._Nodes.Num(); ++NodeIndex)
164   Если (Container._Nodes[NodeIndex]._InDegree == 0)
166     Вызывает _NodesToVisit.Add(NodeIndex)
170 Вызывает _VisitCounters.Reset()
171 Вызывает _VisitCounters.AddDefaulted(Container._Nodes.Num())
```

<a id="sym-1575041"></a>

## uLang::TDiGraphTopologicalIterator::TDiGraphTopologicalIterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 186 · function

```
uLang::TDiGraphTopologicalIterator::TDiGraphTopologicalIterator(DiGraphType & InContainer)
```

AST · строки 186–189

```
187 Инициализирует — : TDiGraphTopologicalIterator_Base<InElementType>(InContainer) , _Container(InContainer)
189 Пустое тело функции.
```

<a id="sym-1575042"></a>

## uLang::TDiGraphTopologicalIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 191 · function

```
TDiGraphTopologicalIterator & uLang::TDiGraphTopologicalIterator::operator ++()
```

Границы Ctags · строки 191–195

```
193 Вызывает Super::Increment(_Container)
194 Возвращает *this
```

<a id="sym-1575043"></a>

## uLang::TDiGraphTopologicalIterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 197 · function

```
InElementType & uLang::TDiGraphTopologicalIterator::operator *()
```

Границы Ctags · строки 197–200

```
199 Возвращает _Container[Super::CurrentNodeIndex()]
```

<a id="sym-1575044"></a>

## uLang::TDiGraphTopologicalIterator::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 202 · function

```
InElementType * uLang::TDiGraphTopologicalIterator::operator ->() const
```

AST · строки 202–205

```
204 Возвращает &_Container[Super::CurrentNodeIndex()]
```

<a id="sym-1575045"></a>

## uLang::TDiGraphTopologicalIterator::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 207 · function

```
void uLang::TDiGraphTopologicalIterator::Reset()
```

Передаёт управление Super::Reset с аргументами _Container. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Super::Reset(_Container)
```

<a id="sym-1575046"></a>

## uLang::TDiGraphConstTopologicalIterator::TDiGraphConstTopologicalIterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 223 · function

```
uLang::TDiGraphConstTopologicalIterator::TDiGraphConstTopologicalIterator(const DiGraphType & InContainer)
```

AST · строки 223–226

```
224 Инициализирует — : TDiGraphTopologicalIterator_Base<InElementType>(InContainer) , _Container(InContainer)
226 Пустое тело функции.
```

<a id="sym-1575047"></a>

## uLang::TDiGraphConstTopologicalIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 228 · function

```
TDiGraphConstTopologicalIterator & uLang::TDiGraphConstTopologicalIterator::operator ++()
```

Границы Ctags · строки 228–232

```
230 Вызывает Super::Increment(_Container)
231 Возвращает *this
```

<a id="sym-1575048"></a>

## uLang::TDiGraphConstTopologicalIterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 234 · function

```
const InElementType & uLang::TDiGraphConstTopologicalIterator::operator *()
```

Границы Ctags · строки 234–237

```
236 Возвращает _Container[Super::CurrentNodeIndex()]
```

<a id="sym-1575049"></a>

## uLang::TDiGraphConstTopologicalIterator::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 239 · function

```
const InElementType * uLang::TDiGraphConstTopologicalIterator::operator ->() const
```

AST · строки 239–242

```
241 Возвращает &_Container[Super::CurrentNodeIndex()]
```

<a id="sym-1575050"></a>

## uLang::TDiGraphConstTopologicalIterator::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 244 · function

```
void uLang::TDiGraphConstTopologicalIterator::Reset()
```

Передаёт управление Super::Reset с аргументами _Container. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает Super::Reset(_Container)
```

<a id="sym-1575051"></a>

## uLang::TDirectedGraph::TopologicalSort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 254 · function

```
bool uLang::TDirectedGraph::TopologicalSort(TArray<InElementType> & OutItems) const
```

AST · строки 254–264

```
256 Объявляет — const int32_t ExpectedSize = OutItems.Num() + _Nodes.Num();
257 Вызывает OutItems.Reserve(ExpectedSize)
259 Цикл — for (TDiGraphConstTopologicalIterator<InElementType> It(*this); It; ++It)
261   Вызывает OutItems.Add(*It)
263 Возвращает OutItems.Num() == ExpectedSize
```

<a id="sym-1575052"></a>

## uLang::TDirectedGraph::TopologicalSort_Pointers

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 267 · function

```
bool uLang::TDirectedGraph::TopologicalSort_Pointers(TArray<const InElementType * > & OutItems) const
```

AST · строки 267–277

```
269 Объявляет — const int32_t ExpectedSize = OutItems.Num() + _Nodes.Num();
270 Вызывает OutItems.Reserve(ExpectedSize)
272 Цикл — for (TDiGraphConstTopologicalIterator<InElementType> It(*this); It; ++It)
274   Вызывает OutItems.Add(&(*It))
276 Возвращает OutItems.Num() == ExpectedSize
```

<a id="sym-1575053"></a>

## uLang::TDirectedGraph::TopologicalSort_Pointers

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 280 · function

```
bool uLang::TDirectedGraph::TopologicalSort_Pointers(TArray<InElementType * > & OutItems)
```

AST · строки 280–290

```
282 Объявляет — const int32_t ExpectedSize = OutItems.Num() + _Nodes.Num();
283 Вызывает OutItems.Reserve(ExpectedSize)
285 Цикл — for (TDiGraphTopologicalIterator<InElementType> It(*this); It; ++It)
287   Вызывает OutItems.Add(&(*It))
289 Возвращает OutItems.Num() == ExpectedSize
```

<a id="sym-1575054"></a>

## uLang::TDirectedGraph::FindCycles

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 293 · function

```
TArray<TArray<typename TDirectedGraph<InElementType>::NodeId>> uLang::TDirectedGraph::FindCycles() const
```

AST · строки 293–367

```
295 Объявляет — TArray<bool> NodeVisitedMap;
296 Вызывает NodeVisitedMap.Reset(_Nodes.Num())
297 Вызывает NodeVisitedMap.AddZeroed(_Nodes.Num())
299 Операция — struct SStackEntry { int32_t _NodeIndex; int32_t _NextSuccessorIndex; }
304 Объявляет — TArray<SStackEntry> Stack;
306 Объявляет — TArray<TArray<NodeId>> Cycles;
310 Цикл — for (int32_t RootNodeIndex = 0; RootNodeIndex < _Nodes.Num(); ++RootNodeIndex)
312   Если (!NodeVisitedMap[RootNodeIndex])
314     Записывает в NodeVisitedMap[RootNodeIndex] значение true
315     Вызывает Stack.Add(SStackEntry{RootNodeIndex,0})
316     Цикл с условием — while (Stack.Num())
320       Объявляет — SStackEntry& StackTop = Stack.Top();
321       Объявляет — const SNode& Node = _Nodes[StackTop._NodeIndex];
322       Если (StackTop._NextSuccessorIndex < Node._Successors.Num())
325         Объявляет — const int32_t SuccessorNodeIndex = Node._Successors[StackTop._NextSuccessorIndex];
326         Операция — ++StackTop._NextSuccessorIndex
329         Если (!NodeVisitedMap[SuccessorNodeIndex])
331           Записывает в NodeVisitedMap[SuccessorNodeIndex] значение true
332           Вызывает Stack.Add(SStackEntry{SuccessorNodeIndex, 0})
334         Иначе
338           Цикл — for (int32_t StackIndex = 0; StackIndex < Stack.Num(); ++StackIndex)
340             Если (Stack[StackIndex]._NodeIndex == SuccessorNodeIndex)
344               Объявляет — TArray<NodeId> CycleNodeIds;
345               Цикл — for (int32_t CycleStackIndex = StackIndex; CycleStackIndex < Stack.Num(); ++CycleStackIndex)
347                 Вызывает CycleNodeIds.Add(Stack[CycleStackIndex]._NodeIndex)
349               Вызывает Cycles.Add(CycleNodeIds)
351               Выходит из ближайшего цикла или switch — break;
356       Иначе
360         Вызывает Stack.Pop()
362     Операция — ;
366 Возвращает Cycles
```

<a id="sym-1575055"></a>

## uLang::TDiGraphVisitor::TDiGraphVisitor

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 379 · function

```
uLang::TDiGraphVisitor::TDiGraphVisitor(DiGraphType & DiGraph)
```

AST · строки 379–382

```
380 Инициализирует — : _GraphIterator(DiGraph)
381 Пустое тело функции.
```

<a id="sym-1575056"></a>

## uLang::TDiGraphVisitor::Iterate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 395 · function

```
bool uLang::TDiGraphVisitor::Iterate(VisitorType Visitor)
```

AST · строки 395–415

```
397 Объявляет — TArray<typename DiGraphType::NodeId> SkippedNodes;
399 Цикл с условием — while (_GraphIterator)
401   Если (Visitor(*_GraphIterator))
403     Операция — ++_GraphIterator
405   Иначе
409     Вызывает SkippedNodes.Add(_GraphIterator.SkipCurrent())
413 Вызывает _GraphIterator.Enqueue(Move(SkippedNodes))
414 Возвращает (IsComplete())
```

<a id="sym-1575057"></a>

## uLang::TDiGraphVisitor::IsComplete

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 417 · function

```
bool uLang::TDiGraphVisitor::IsComplete() const
```

AST · строки 417–420

```
419 Возвращает !(bool)_GraphIterator
```

<a id="sym-1575058"></a>

## uLang::TDiGraphVisitor::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/DirectedGraph.h, строка 422 · function

```
void uLang::TDiGraphVisitor::Reset()
```

Передаёт управление _GraphIterator.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает _GraphIterator.Reset()
```

<a id="sym-1575059"></a>

## uLang::Private::IFunction_OwnedObject::CloneToEmptyStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 107 · prototype

```
void * uLang::Private::IFunction_OwnedObject::CloneToEmptyStorage(void * Storage) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1575060"></a>

## uLang::Private::IFunction_OwnedObject::GetAddress

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 112 · prototype

```
void * uLang::Private::IFunction_OwnedObject::GetAddress()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1575061"></a>

## uLang::Private::IFunction_OwnedObject::Destroy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 117 · prototype

```
void uLang::Private::IFunction_OwnedObject::Destroy()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1575062"></a>

## uLang::Private::IFunction_OwnedObject::~IFunction_OwnedObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 122 · prototype

```
uLang::Private::IFunction_OwnedObject::~IFunction_OwnedObject()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575063"></a>

## uLang::Private::IFunction_OwnedObject_OnHeap::Destroy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 134 · function

```
void uLang::Private::IFunction_OwnedObject_OnHeap::Destroy()
```

AST · строки 134–139

```
136 Объявляет — void* This = this;
137 Вызывает this->~IFunction_OwnedObject_OnHeap()
138 Вызывает GetSystemParams()._HeapFree(This)
```

<a id="sym-1575064"></a>

## uLang::Private::IFunction_OwnedObject_OnHeap::~IFunction_OwnedObject_OnHeap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 141 · prototype

```
uLang::Private::IFunction_OwnedObject_OnHeap::~IFunction_OwnedObject_OnHeap()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575065"></a>

## uLang::Private::IFunction_OwnedObject_Inline::Destroy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 153 · function

```
void uLang::Private::IFunction_OwnedObject_Inline::Destroy()
```

AST · строки 153–156

```
155 Вызывает this->~IFunction_OwnedObject_Inline()
```

<a id="sym-1575066"></a>

## uLang::Private::IFunction_OwnedObject_Inline::~IFunction_OwnedObject_Inline

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 158 · prototype

```
uLang::Private::IFunction_OwnedObject_Inline::~IFunction_OwnedObject_Inline()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575067"></a>

## uLang::Private::TFunction_OwnedObject::TFunction_OwnedObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 170 · function

```
uLang::Private::TFunction_OwnedObject::TFunction_OwnedObject(ArgTypes &&...Args)
```

AST · строки 170–173

```
171 Инициализирует — : Obj(ForwardArg<ArgTypes>(Args)...)
172 Пустое тело функции.
```

<a id="sym-1575068"></a>

## uLang::Private::TFunction_OwnedObject::GetAddress

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 175 · function

```
void * uLang::Private::TFunction_OwnedObject::GetAddress()
```

Применяет унарный оператор & к Obj и возвращает результат.

AST · строки 175–178

```
177 Возвращает &Obj
```

<a id="sym-1575069"></a>

## uLang::Private::TFunction_CopyableOwnedObject::TFunction_CopyableOwnedObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 192 · function

```
uLang::Private::TFunction_CopyableOwnedObject::TFunction_CopyableOwnedObject(const T & InObj)
```

AST · строки 192–195

```
193 Инициализирует — : TFunction_OwnedObject<T, bOnHeap>(InObj)
194 Пустое тело функции.
```

<a id="sym-1575070"></a>

## uLang::Private::TFunction_CopyableOwnedObject::TFunction_CopyableOwnedObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 200 · function

```
uLang::Private::TFunction_CopyableOwnedObject::TFunction_CopyableOwnedObject(T && InObj)
```

AST · строки 200–203

```
201 Инициализирует — : TFunction_OwnedObject<T, bOnHeap>(Move(InObj))
202 Пустое тело функции.
```

<a id="sym-1575071"></a>

## uLang::Private::TFunction_CopyableOwnedObject::CloneToEmptyStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 205 · prototype

```
void * uLang::Private::TFunction_CopyableOwnedObject::CloneToEmptyStorage(void * UntypedStorage) const
```

[Разбор связанной реализации](symbols-1576.md#sym-1575088)

<a id="sym-1575072"></a>

## uLang::Private::TFunction_UniqueOwnedObject::TFunction_UniqueOwnedObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 217 · function

```
uLang::Private::TFunction_UniqueOwnedObject::TFunction_UniqueOwnedObject(T && InObj)
```

AST · строки 217–220

```
218 Инициализирует — : TFunction_OwnedObject<T, bOnHeap>(Move(InObj))
219 Пустое тело функции.
```

<a id="sym-1575073"></a>

## uLang::Private::TFunction_UniqueOwnedObject::CloneToEmptyStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 222 · function

```
void * uLang::Private::TFunction_UniqueOwnedObject::CloneToEmptyStorage(void * Storage) const
```

AST · строки 222–227

```
225 Вызывает ULANG_ERRORF("Should never get here.")
226 Возвращает nullptr
```

<a id="sym-1575074"></a>

## uLang::Private::IsBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 240 · function

```
requires (TIsNullableBinding<T>::Value)bool uLang::Private::IsBound(const T & Func)
```

AST · строки 240–245

```
244 Возвращает !!Func
```

<a id="sym-1575075"></a>

## uLang::Private::IsBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 249 · function

```
requires (!TIsNullableBinding<T>::Value)bool uLang::Private::IsBound(const T & Func)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–253

```
252 Возвращает true
```

<a id="sym-1575076"></a>

## uLang::Private::FFunctionStorage::FFunctionStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 275 · function

```
uLang::Private::FFunctionStorage::FFunctionStorage()
```

AST · строки 275–278

```
276 Инициализирует — : HeapAllocation(nullptr)
277 Пустое тело функции.
```

<a id="sym-1575077"></a>

## uLang::Private::FFunctionStorage::FFunctionStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 280 · function

```
uLang::Private::FFunctionStorage::FFunctionStorage(FFunctionStorage && Other)
```

AST · строки 280–287

```
281 Инициализирует — : HeapAllocation(Other.HeapAllocation)
283 Записывает в Other.HeapAllocation значение nullptr
284 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
285   Вызывает memcpy(&InlineAllocation, &Other.InlineAllocation, sizeof(InlineAllocation))
```

<a id="sym-1575078"></a>

## uLang::Private::FFunctionStorage::FFunctionStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 289 · prototype

```
uLang::Private::FFunctionStorage::FFunctionStorage(const FFunctionStorage & Other)
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575079"></a>

## uLang::Private::FFunctionStorage::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 290 · prototype

```
FFunctionStorage & uLang::Private::FFunctionStorage::operator =(FFunctionStorage && Other)
```

Явное объявление · строки 290–290

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575080"></a>

## uLang::Private::FFunctionStorage::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 291 · prototype

```
FFunctionStorage & uLang::Private::FFunctionStorage::operator =(const FFunctionStorage & Other)
```

Явное объявление · строки 291–291

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575081"></a>

## uLang::Private::FFunctionStorage::BindCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 293 · function

```
void * uLang::Private::FFunctionStorage::BindCopy(const FFunctionStorage & Other)
```

AST · строки 293–297

```
295 Объявляет — void* NewObj = Other.GetBoundObject()->CloneToEmptyStorage(this);
296 Возвращает NewObj
```

<a id="sym-1575082"></a>

## uLang::Private::FFunctionStorage::GetBoundObject

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 299 · function

```
IFunction_OwnedObject * uLang::Private::FFunctionStorage::GetBoundObject() const
```

AST · строки 299–310

```
301 Объявляет — IFunction_OwnedObject* Result = (IFunction_OwnedObject*)HeapAllocation;
302 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
303   Если (!Result)
305     Записывает в Result значение (IFunction_OwnedObject*)&InlineAllocation
309 Возвращает Result
```

<a id="sym-1575083"></a>

## uLang::Private::FFunctionStorage::GetPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 315 · function

```
void * uLang::Private::FFunctionStorage::GetPtr() const
```

AST · строки 315–328

```
317 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
318   Объявляет — IFunction_OwnedObject* Owned = (IFunction_OwnedObject*)HeapAllocation;
319   Если (Owned)
321     Возвращает Owned->GetAddress()
324   Возвращает ((IFunction_OwnedObject*)&InlineAllocation)->GetAddress()
325   Ветка препроцессора — #else
326     Возвращает ((IFunction_OwnedObject*)HeapAllocation)->GetAddress()
```

<a id="sym-1575084"></a>

## uLang::Private::FFunctionStorage::Unbind

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 333 · function

```
void uLang::Private::FFunctionStorage::Unbind()
```

AST · строки 333–337

```
335 Объявляет — IFunction_OwnedObject* Owned = GetBoundObject();
336 Вызывает Owned->Destroy()
```

<a id="sym-1575085"></a>

## uLang::Private::TFunctionStorage::TFunctionStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 349 · prototype

```
uLang::Private::TFunctionStorage::TFunctionStorage()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575086"></a>

## uLang::Private::TFunctionStorage::TFunctionStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 351 · function

```
uLang::Private::TFunctionStorage::TFunctionStorage(FFunctionStorage && Other)
```

AST · строки 351–354

```
352 Инициализирует — : FFunctionStorage(Move(Other))
353 Пустое тело функции.
```

<a id="sym-1575087"></a>

## uLang::Private::TFunctionStorage::Bind

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 357 · function

```
TDecay<FunctorType>::Type * uLang::Private::TFunctionStorage::Bind(FunctorType && InFunc)
```

AST с фрагментами · строки 357–388

```
359 Если (!IsBound(InFunc))
361   Возвращает nullptr
364 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
365   Объявляет — constexpr bool bUseInline = sizeof(TStorageOwnerTypeT<FunctorType, bUnique, false>) <= ULANG_FUNCTION_INLINE_SIZE;
366   Ветка препроцессора — #else
367     Объявляет — constexpr bool bUseInline = false;
370 Операция — using OwnedType = TStorageOwnerTypeT<FunctorType, bUnique, !bUseInline>;
372 Объявляет — void* NewAlloc;
373 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
374   Если (bUseInline)
376     Записывает в NewAlloc значение &InlineAllocation
378   Фрагмент с неоднозначным синтаксисом — else
381 Записывает в NewAlloc значение GetSystemParams()._HeapMalloc(sizeof(OwnedType))
382 Записывает в HeapAllocation значение NewAlloc
385 Вызывает ULANG_CA_ASSUME(NewAlloc)
386 Объявляет — auto* NewOwned = new (NewAlloc) OwnedType(ForwardArg<FunctorType>(InFunc));
387 Возвращает &NewOwned->Obj
```

<a id="sym-1575088"></a>

## uLang::Private::TFunction_CopyableOwnedObject::CloneToEmptyStorage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 392 · function

```
void * uLang::Private::TFunction_CopyableOwnedObject::CloneToEmptyStorage(void * UntypedStorage) const
```

AST с фрагментами · строки 392–413

```
394 Объявляет — TFunctionStorage<false>& Storage = *(TFunctionStorage<false>*)UntypedStorage;
396 Объявляет — void* NewAlloc;
397 Ветка препроцессора — #if ULANG_FUNCTION_USES_INLINE_STORAGE
398   Если (!bOnHeap)
400     Записывает в NewAlloc значение &Storage.InlineAllocation
402   Фрагмент с неоднозначным синтаксисом — else
405 Записывает в NewAlloc значение GetSystemParams()._HeapMalloc(sizeof(TFunction_CopyableOwnedObject))
406 Записывает в Storage.HeapAllocation значение NewAlloc
407 Вызывает ULANG_CA_ASSUME(NewAlloc)
410 Объявляет — auto* NewOwned = new (NewAlloc) TFunction_CopyableOwnedObject(this->Obj);
412 Возвращает &NewOwned->Obj
```

<a id="sym-1575089"></a>

## uLang::Private::IDebugHelper::~IDebugHelper

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 421 · prototype

```
uLang::Private::IDebugHelper::~IDebugHelper()
```

[Разбор связанной реализации](symbols-1576.md#sym-1575090)

<a id="sym-1575090"></a>

## uLang::Private::IDebugHelper::~IDebugHelper

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 424 · function

```
uLang::Private::IDebugHelper::~IDebugHelper()
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-1575091"></a>

## uLang::Private::TFunctionRefCaller::Call

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 444 · function

```
AUTORTFM_INFER Ret uLang::Private::TFunctionRefCaller::Call(void * Obj,ParamTypes &...Params)
```

AST · строки 444–447

```
446 Возвращает uLang::Invoke(*(Functor*)Obj, ForwardArg<ParamTypes>(Params)...)
```

<a id="sym-1575092"></a>

## uLang::Private::TFunctionRefCaller::Call

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 453 · function

```
AUTORTFM_INFER void uLang::Private::TFunctionRefCaller::Call(void * Obj,ParamTypes &...Params)
```

AST · строки 453–456

```
455 Вызывает uLang::Invoke(*(Functor*)Obj, ForwardArg<ParamTypes>(Params)...)
```

<a id="sym-1575093"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 471 · function

```
uLang::Private::TFunctionRefBase::TFunctionRefBase()
```

AST · строки 471–474

```
472 Инициализирует — : Callable(nullptr)
473 Пустое тело функции.
```

<a id="sym-1575094"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 476 · function

```
uLang::Private::TFunctionRefBase::TFunctionRefBase(TFunctionRefBase && Other)
```

AST с фрагментами · строки 476–493

```
477 Инициализирует — : Callable(Other.Callable) , Storage (Move(Other.Storage))
480 Если (Callable)
482   Ветка препроцессора — #if ULANG_ENABLE_TFUNCTIONREF_VISUALIZATION
485     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_START memcpy(&DebugPtrStorage, &Other.DebugPtrStorage, sizeof(DebugPtrStorage));
487     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_END DebugPtrStorage.Ptr = Storage.GetPtr();
491   Записывает в Other.Callable значение nullptr
```

<a id="sym-1575095"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 496 · function

```
uLang::Private::TFunctionRefBase::TFunctionRefBase(TFunctionRefBase<OtherStorage,Ret (ParamTypes...)> && Other)
```

AST с фрагментами · строки 496–513

```
497 Инициализирует — : Callable(Other.Callable) , Storage (Move(Other.Storage))
500 Если (Callable)
502   Ветка препроцессора — #if ULANG_ENABLE_TFUNCTIONREF_VISUALIZATION
505     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_START memcpy(&DebugPtrStorage, &Other.DebugPtrStorage, sizeof(DebugPtrStorage));
507     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_END DebugPtrStorage.Ptr = Storage.GetPtr();
511   Записывает в Other.Callable значение nullptr
```

<a id="sym-1575096"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 516 · function

```
uLang::Private::TFunctionRefBase::TFunctionRefBase(const TFunctionRefBase<OtherStorage,Ret (ParamTypes...)> & Other)
```

AST с фрагментами · строки 516–533

```
517 Инициализирует — : Callable(Other.Callable)
519 Если (Callable)
521   Объявляет — void* NewPtr = Storage.BindCopy(Other.Storage);
522   Вызывает VERSE_SUPPRESS_UNUSED(NewPtr)
524   Ветка препроцессора — #if ULANG_ENABLE_TFUNCTIONREF_VISUALIZATION
527     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_START memcpy(&DebugPtrStorage, &Other.DebugPtrStorage, sizeof(DebugPtrStorage));
529     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_END DebugPtrStorage.Ptr = NewPtr;
```

<a id="sym-1575097"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 535 · function

```
uLang::Private::TFunctionRefBase::TFunctionRefBase(const TFunctionRefBase & Other)
```

AST с фрагментами · строки 535–552

```
536 Инициализирует — : Callable(Other.Callable)
538 Если (Callable)
540   Объявляет — void* NewPtr = Storage.BindCopy(Other.Storage);
541   Вызывает VERSE_SUPPRESS_UNUSED(NewPtr)
543   Ветка препроцессора — #if ULANG_ENABLE_TFUNCTIONREF_VISUALIZATION
546     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_START memcpy(&DebugPtrStorage, &Other.DebugPtrStorage, sizeof(DebugPtrStorage));
548     Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_END DebugPtrStorage.Ptr = NewPtr;
```

<a id="sym-1575098"></a>

## uLang::Private::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 556 · function

```
requires (!std::is_same_v<TFunctionRefBase,typename TDecay<FunctorType>::Type>) uLang::Private::TFunctionRefBase::TFunctionRefBase(FunctorType && InFunc)
```

AST · строки 556–573

```
558 Если (auto* Binding = Storage.Bind(ForwardArg<FunctorType>(InFunc)))
560   Операция — using DecayedFunctorType = typename TRemovePointer<decltype(Binding)>::Type;
562   Записывает в Callable значение &TFunctionRefCaller<DecayedFunctorType, Ret (ParamTypes...)>::Call
564   Ветка препроцессора — #if ULANG_ENABLE_TFUNCTIONREF_VISUALIZATION
569     Операция — new ((void*)&DebugPtrStorage) TDebugHelper<DecayedFunctorType>
570     Записывает в DebugPtrStorage.Ptr значение (void*)Binding
```

<a id="sym-1575099"></a>

## uLang::Private::TFunctionRefBase::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 575 · prototype

```
TFunctionRefBase & uLang::Private::TFunctionRefBase::operator =(TFunctionRefBase &&)
```

Явное объявление · строки 575–575

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575100"></a>

## uLang::Private::TFunctionRefBase::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 576 · prototype

```
TFunctionRefBase & uLang::Private::TFunctionRefBase::operator =(const TFunctionRefBase &)
```

Явное объявление · строки 576–576

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575101"></a>

## uLang::Private::TFunctionRefBase::CheckCallable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 579 · function

```
void uLang::Private::TFunctionRefBase::CheckCallable() const
```

Передаёт управление ULANG_ASSERTF с аргументами Callable, "Attempting to call an unbound TFunction!". Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает ULANG_ASSERTF(Callable, "Attempting to call an unbound TFunction!")
```

<a id="sym-1575102"></a>

## uLang::Private::TFunctionRefBase::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 584 · function

```
Ret uLang::Private::TFunctionRefBase::operator ()(ParamTypes...Params) const
```

AST · строки 584–588

```
586 Вызывает CheckCallable()
587 Возвращает Callable(Storage.GetPtr(), Params...)
```

<a id="sym-1575103"></a>

## uLang::Private::TFunctionRefBase::~TFunctionRefBase

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 590 · function

```
uLang::Private::TFunctionRefBase::~TFunctionRefBase()
```

AST · строки 590–596

```
592 Если (Callable)
594   Вызывает Storage.Unbind()
```

<a id="sym-1575104"></a>

## uLang::Private::TFunctionRefBase::IsSet

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 599 · function

```
bool uLang::Private::TFunctionRefBase::IsSet() const
```

AST · строки 599–602

```
601 Возвращает !!Callable
```

<a id="sym-1575105"></a>

## uLang::Private::FFunctionRefStoragePolicy::Bind

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 665 · function

```
std::remove_reference_t<FunctorType> * uLang::Private::FFunctionRefStoragePolicy::Bind(FunctorType && InFunc)
```

AST · строки 665–671

```
667 Вызывает ULANG_ASSERTF(IsBound(InFunc), "Cannot bind a null/unbound callable to a TFunctionRef")
669 Записывает в Ptr значение (void*)&InFunc
670 Возвращает &InFunc
```

<a id="sym-1575106"></a>

## uLang::Private::FFunctionRefStoragePolicy::BindCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 673 · function

```
void * uLang::Private::FFunctionRefStoragePolicy::BindCopy(const FFunctionRefStoragePolicy & Other)
```

AST · строки 673–678

```
675 Объявляет — void* OtherPtr = Other.Ptr;
676 Записывает в Ptr значение OtherPtr
677 Возвращает OtherPtr
```

<a id="sym-1575107"></a>

## uLang::Private::FFunctionRefStoragePolicy::GetPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 683 · function

```
void * uLang::Private::FFunctionRefStoragePolicy::GetPtr() const
```

AST · строки 683–686

```
685 Возвращает Ptr
```

<a id="sym-1575108"></a>

## uLang::Private::FFunctionRefStoragePolicy::Unbind

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 691 · function

```
void uLang::Private::FFunctionRefStoragePolicy::Unbind() const
```

AST · строки 691–694

```
692 Пустое тело функции.
```

<a id="sym-1575109"></a>

## uLang::TFunctionRef::TFunctionRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 764 · function

```
requires (!TIsTFunctionRef<typename TDecay<FunctorType>::Type>::Value && Private::TFuncCanBindToFunctor<FuncType,typename TDecay<FunctorType>::Type>::Value) uLang::TFunctionRef::TFunctionRef(FunctorType && InFunc)
```

AST · строки 764–768

```
765 Инициализирует — : Super(ForwardArg<FunctorType>(InFunc))
766 Пустое тело функции.
```

<a id="sym-1575110"></a>

## uLang::TFunctionRef::TFunctionRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 770 · prototype

```
uLang::TFunctionRef::TFunctionRef(const TFunctionRef &)
```

Явное объявление · строки 770–770

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575111"></a>

## uLang::TFunctionRef::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 775 · prototype

```
TFunctionRef & uLang::TFunctionRef::operator =(const TFunctionRef &) const
```

Явное объявление · строки 775–775

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575112"></a>

## uLang::TFunctionRef::~TFunctionRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 776 · prototype

```
uLang::TFunctionRef::~TFunctionRef()
```

Явное объявление · строки 776–776

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575113"></a>

## uLang::TFunction::TFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 825 · function

```
uLang::TFunction::TFunction(NullPtrType=nullptr)
```

AST · строки 825–827

```
826 Пустое тело функции.
```

<a id="sym-1575114"></a>

## uLang::TFunction::TFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 834 · function

```
requires (!TIsTFunction<typename TDecay<FunctorType>::Type>::Value && Private::TFuncCanBindToFunctor<FuncType,FunctorType>::Value) uLang::TFunction::TFunction(FunctorType && InFunc)
```

AST · строки 834–848

```
835 Инициализирует — : Super(ForwardArg<FunctorType>(InFunc))
847 Операция — static_assert(!TIsTFunctionRef<typename TDecay<FunctorType>::Type>::Value, "Cannot construct a TFunction from a TFunctionRef");
```

<a id="sym-1575115"></a>

## uLang::TFunction::TFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 850 · prototype

```
uLang::TFunction::TFunction(TFunction &&)
```

Явное объявление · строки 850–850

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575116"></a>

## uLang::TFunction::TFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 851 · prototype

```
uLang::TFunction::TFunction(const TFunction & Other)
```

Явное объявление · строки 851–851

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575117"></a>

## uLang::TFunction::~TFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 852 · prototype

```
uLang::TFunction::~TFunction()
```

Явное объявление · строки 852–852

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575118"></a>

## uLang::TFunction::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 857 · function

```
TFunction & uLang::TFunction::operator =(TFunction && Other)
```

Границы Ctags · строки 857–861

```
859 Вызывает Swap(*this, Other)
860 Возвращает *this
```

<a id="sym-1575119"></a>

## uLang::TFunction::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 866 · function

```
TFunction & uLang::TFunction::operator =(const TFunction & Other)
```

Границы Ctags · строки 866–871

```
868 Объявляет — TFunction Temp = Other;
869 Вызывает Swap(*this, Temp)
870 Возвращает *this
```

<a id="sym-1575120"></a>

## uLang::TFunction::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 876 · function

```
void uLang::TFunction::Reset()
```

AST · строки 876–879

```
878 Записывает в *this значение nullptr
```

<a id="sym-1575121"></a>

## uLang::TFunction::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 884 · function

```
uLang::TFunction::operator bool() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 884–887

```
886 Возвращает Super::IsSet()
```

<a id="sym-1575122"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 915 · function

```
uLang::TUniqueFunction::TUniqueFunction(NullPtrType=nullptr)
```

AST · строки 915–917

```
916 Пустое тело функции.
```

<a id="sym-1575123"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 925 · function

```
requires (Private::TFuncCanBindToFunctor<FuncType,FunctorType>::Value &&!(TIsTUniqueFunction<typename TDecay<FunctorType>::Type>::Value||TIsTFunction<typename TDecay<FunctorType>::Type>::Value)) uLang::TUniqueFunction::TUniqueFunction(FunctorType && InFunc)
```

AST · строки 925–939

```
926 Инициализирует — : Super(ForwardArg<FunctorType>(InFunc))
938 Операция — static_assert(!TIsTFunctionRef<typename TDecay<FunctorType>::Type>::Value, "Cannot construct a TUniqueFunction from a TFunctionRef");
```

<a id="sym-1575124"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 944 · function

```
uLang::TUniqueFunction::TUniqueFunction(TFunction<FuncType> && Other)
```

AST · строки 944–947

```
945 Инициализирует — : Super(Move(*(Private::TFunctionRefBase<Private::TFunctionStorage<false>, FuncType>*)&Other))
946 Пустое тело функции.
```

<a id="sym-1575125"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 952 · function

```
uLang::TUniqueFunction::TUniqueFunction(const TFunction<FuncType> & Other)
```

AST · строки 952–955

```
953 Инициализирует — : Super(*(const Private::TFunctionRefBase<Private::TFunctionStorage<false>, FuncType>*)&Other)
954 Пустое тело функции.
```

<a id="sym-1575126"></a>

## uLang::TUniqueFunction::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 960 · function

```
TUniqueFunction & uLang::TUniqueFunction::operator =(TUniqueFunction && Other)
```

Границы Ctags · строки 960–964

```
962 Вызывает Swap(*this, Other)
963 Возвращает *this
```

<a id="sym-1575127"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 966 · prototype

```
uLang::TUniqueFunction::TUniqueFunction(TUniqueFunction &&)
```

Явное объявление · строки 966–966

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575128"></a>

## uLang::TUniqueFunction::TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 967 · prototype

```
uLang::TUniqueFunction::TUniqueFunction(const TUniqueFunction & Other)
```

Явное объявление · строки 967–967

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575129"></a>

## uLang::TUniqueFunction::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 968 · prototype

```
TUniqueFunction & uLang::TUniqueFunction::operator =(const TUniqueFunction & Other)
```

Явное объявление · строки 968–968

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575130"></a>

## uLang::TUniqueFunction::~TUniqueFunction

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 969 · prototype

```
uLang::TUniqueFunction::~TUniqueFunction()
```

Явное объявление · строки 969–969

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575131"></a>

## uLang::TUniqueFunction::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 974 · function

```
void uLang::TUniqueFunction::Reset()
```

AST · строки 974–977

```
976 Записывает в *this значение nullptr
```

<a id="sym-1575132"></a>

## uLang::TUniqueFunction::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 982 · function

```
uLang::TUniqueFunction::operator bool() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 982–985

```
984 Возвращает Super::IsSet()
```

<a id="sym-1575133"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 992 · function

```
bool uLang::operator ==(NullPtrType,const TFunction<FuncType> & Func)
```

Возвращает результат применения оператора ! к Func.

AST · строки 992–995

```
994 Возвращает !Func
```

<a id="sym-1575134"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 1001 · function

```
bool uLang::operator ==(const TFunction<FuncType> & Func,NullPtrType)
```

Возвращает результат применения оператора ! к Func.

AST · строки 1001–1004

```
1003 Возвращает !Func
```

<a id="sym-1575135"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 1010 · function

```
bool uLang::operator !=(NullPtrType,const TFunction<FuncType> & Func)
```

AST · строки 1010–1013

```
1012 Возвращает (bool)Func
```

<a id="sym-1575136"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Function.h, строка 1019 · function

```
bool uLang::operator !=(const TFunction<FuncType> & Func,NullPtrType)
```

AST · строки 1019–1022

```
1021 Возвращает (bool)Func
```

<a id="sym-1575137"></a>

## uLang::TKeyValuePair::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 23 · function

```
bool uLang::TKeyValuePair::operator ==(const KeyType & Key) const
```

Результат определяет оператор == для левого операнда _Key и правого операнда Key.

AST · строки 23–23

```
23 Возвращает _Key == Key
```

<a id="sym-1575138"></a>

## uLang::TKeyValuePair::operator const KeyType&

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 24 · function

```
uLang::TKeyValuePair::operator const KeyType&() const
```

Границы Ctags · строки 24–24

```
24 Возвращает _Key
```

<a id="sym-1575139"></a>

## uLang::THashTable::THashTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 34 · function

```
uLang::THashTable::THashTable(AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 34–37

```
35 Инициализирует — : _Allocator(ForwardArg<AllocatorArgsType>(AllocatorArgs)...)
36 Пустое тело функции.
```

<a id="sym-1575140"></a>

## uLang::THashTable::THashTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 39 · prototype

```
uLang::THashTable::THashTable(const THashTable & Other)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575141"></a>

## uLang::THashTable::THashTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 41 · function

```
uLang::THashTable::THashTable(THashTable && Other)
```

Передаёт управление Swap с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Swap(Other)
```

<a id="sym-1575142"></a>

## uLang::THashTable::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 46 · function

```
THashTable & uLang::THashTable::operator =(THashTable Other)
```

Границы Ctags · строки 46–50

```
48 Вызывает Swap(Other)
49 Возвращает *this
```

<a id="sym-1575143"></a>

## uLang::THashTable::Swap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 52 · function

```
void uLang::THashTable::Swap(THashTable & Other)
```

AST · строки 52–58

```
54 Вызывает uLang::Swap(_Entries, Other._Entries)
55 Вызывает uLang::Swap(_NumEntries, Other._NumEntries)
56 Вызывает uLang::Swap(_NumOccupied, Other._NumOccupied)
57 Вызывает uLang::Swap(_Allocator, Other._Allocator)
```

<a id="sym-1575144"></a>

## uLang::THashTable::~THashTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 60 · function

```
uLang::THashTable::~THashTable()
```

AST · строки 60–67

```
62 Вызывает Empty()
63 Если (_Entries)
65   Вызывает _Allocator.Deallocate(_Entries)
```

<a id="sym-1575145"></a>

## uLang::THashTable::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 69 · function

```
uint32_t uLang::THashTable::Num() const
```

AST · строки 69–72

```
71 Возвращает _NumOccupied
```

<a id="sym-1575146"></a>

## uLang::THashTable::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 74 · function

```
bool uLang::THashTable::Contains(const KeyType & Key) const
```

AST · строки 74–77

```
76 Возвращает Lookup(Key) != uint32_t(IndexNone)
```

<a id="sym-1575147"></a>

## uLang::THashTable::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 79 · function

```
KeyValueType * uLang::THashTable::Find(const KeyType & Key)
```

AST · строки 79–83

```
81 Объявляет — uint32_t Pos = Lookup(Key);
82 Возвращает Pos == uint32_t(IndexNone) ? nullptr : &_Entries[Pos]._KeyValue
```

<a id="sym-1575148"></a>

## uLang::THashTable::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 85 · function

```
const KeyValueType * uLang::THashTable::Find(const KeyType & Key) const
```

AST · строки 85–89

```
87 Объявляет — uint32_t Pos = Lookup(Key);
88 Возвращает Pos == uint32_t(IndexNone) ? nullptr : &_Entries[Pos]._KeyValue
```

<a id="sym-1575149"></a>

## uLang::THashTable::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 100 · function

```
const KeyValueType * uLang::THashTable::FindByPredicate(Predicate Pred) const
```

AST · строки 100–111

```
102 Цикл — for (uint32_t Index = 0; Index < _NumEntries; ++Index)
105   Если (_Entries[Index]._Hash != 0 && Pred(_Entries[Index]._KeyValue))
107     Возвращает &_Entries[Index]._KeyValue
110 Возвращает nullptr
```

<a id="sym-1575150"></a>

## uLang::THashTable::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 122 · function

```
KeyValueType * uLang::THashTable::FindByPredicate(Predicate Pred)
```

AST · строки 122–133

```
124 Цикл — for (uint32_t Index = 0; Index < _NumEntries; ++Index)
127   Если (_Entries[Index]._Hash != 0 && Pred(_Entries[Index]._KeyValue))
129     Возвращает &_Entries[Index]._KeyValue
132 Возвращает nullptr
```

<a id="sym-1575151"></a>

## uLang::THashTable::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 135 · function

```
KeyValueType & uLang::THashTable::Insert(const KeyValueType & KeyValue)
```

Границы Ctags · строки 135–138

```
137 Возвращает InsertInternal(KeyValueType(KeyValue))
```

<a id="sym-1575152"></a>

## uLang::THashTable::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 140 · function

```
KeyValueType & uLang::THashTable::Insert(KeyValueType && KeyValue)
```

Границы Ctags · строки 140–143

```
142 Возвращает InsertInternal(Move(KeyValue))
```

<a id="sym-1575153"></a>

## uLang::THashTable::FindOrInsert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 145 · function

```
KeyValueType & uLang::THashTable::FindOrInsert(KeyValueType && KeyValue)
```

Границы Ctags · строки 145–155

```
147 Если (KeyValueType* Entry = Find(KeyValue))
149   Возвращает *Entry
151 Иначе
153   Возвращает Insert(Move(KeyValue))
```

<a id="sym-1575154"></a>

## uLang::THashTable::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 157 · function

```
bool uLang::THashTable::Remove(const KeyType & Key)
```

AST · строки 157–225

```
159 Объявляет — auto MoveAndDestruct = [](SEntry& Dest, SEntry& Source) { new (&Dest) SEntry(Move(Source)); Source.~SEntry(); };
165 Объявляет — uint32_t Pos = Lookup(Key);
166 Если (Pos == uint32_t(IndexNone))
168   Возвращает false
178 Вызывает _Entries[Pos]._KeyValue.~KeyValueType()
181 Объявляет — uint32_t StopPos = (Pos + 1) & (_NumEntries - 1);
182 Цикл — for (;;)
184   Объявляет — SEntry& Entry = _Entries[StopPos];
185   Если (Entry._Hash == 0 || ProbeDistance(Entry._Hash, StopPos) == 0)
187     Выходит из ближайшего цикла или switch — break;
190   Записывает в StopPos значение (StopPos + 1) & (_NumEntries - 1)
194 Если (Pos < StopPos)
196   Цикл — for (uint32_t Index = Pos; Index + 1 < StopPos; ++Index)
198     Вызывает MoveAndDestruct(_Entries[Index], _Entries[Index + 1])
201 Иначе
204   Цикл — for (uint32_t Index = Pos; Index + 1 < _NumEntries; ++Index)
206     Вызывает MoveAndDestruct(_Entries[Index], _Entries[Index + 1])
208   Если (StopPos > 0)
210     Вызывает MoveAndDestruct(_Entries[_NumEntries - 1], _Entries[0])
211     Цикл — for (uint32_t Index = 0; Index + 1 < StopPos; ++Index)
213       Вызывает MoveAndDestruct(_Entries[Index], _Entries[Index + 1])
219 Записывает в _Entries[(StopPos + _NumEntries - 1) & (_NumEntries - 1)]._Hash значение 0
222 Операция — --_NumOccupied
224 Возвращает true
```

<a id="sym-1575155"></a>

## uLang::THashTable::Remove::__anon4b91bac60102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 160 · function

```
uLang::THashTable::Remove::__anon4b91bac60102(SEntry& Dest, SEntry& Source)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — []
161 Операция — new (&Dest) SEntry(Move(Source))
162 Вызывает Source.~SEntry()
```

<a id="sym-1575156"></a>

## uLang::THashTable::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 227 · function

```
bool uLang::THashTable::IsEmpty() const
```

Результат определяет оператор == для левого операнда _NumOccupied и правого операнда 0.

AST · строки 227–230

```
229 Возвращает _NumOccupied == 0
```

<a id="sym-1575157"></a>

## uLang::THashTable::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 232 · function

```
void uLang::THashTable::Empty()
```

AST · строки 232–247

```
234 Если (_Entries)
236   Цикл — for (uint32_t Pos = 0; Pos < _NumEntries; ++Pos)
238     Объявляет — SEntry& Entry = _Entries[Pos];
239     Если (Entry._Hash)
241       Вызывает Entry._KeyValue.~KeyValueType()
245 Записывает в _NumOccupied значение 0
246 Записывает в _NumEntries значение 0
```

<a id="sym-1575158"></a>

## uLang::THashTable::Iterator::Iterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 266 · function

```
uLang::THashTable::Iterator::Iterator(SEntry * InEntry,SEntry * InEnd)
```

AST · строки 266–269

```
266 Инициализирует — : _CurrentEntry(InEntry), _End(InEnd)
268 Вызывает EnsureOccupiedOrEnd()
```

<a id="sym-1575159"></a>

## uLang::THashTable::Iterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 273 · function

```
Iterator & uLang::THashTable::Iterator::operator ++()
```

Границы Ctags · строки 273–281

```
275 Если (_CurrentEntry < _End)
277   Операция — ++_CurrentEntry
278   Вызывает EnsureOccupiedOrEnd()
280 Возвращает *this
```

<a id="sym-1575160"></a>

## uLang::THashTable::Iterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 284 · function

```
Iterator uLang::THashTable::Iterator::operator ++(int)
```

AST · строки 284–289

```
286 Объявляет — Iterator tmp = *this;
287 Операция — ++(*this)
288 Возвращает tmp
```

<a id="sym-1575161"></a>

## uLang::THashTable::Iterator::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 291 · function

```
bool uLang::THashTable::Iterator::operator !=(const Iterator & Other) const
```

AST · строки 291–295

```
293 Вызывает ULANG_ASSERTF(_End == Other._End, "Iterator ends were mismatched!")
294 Возвращает _CurrentEntry != Other._CurrentEntry
```

<a id="sym-1575162"></a>

## uLang::THashTable::Iterator::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 297 · function

```
bool uLang::THashTable::Iterator::operator ==(const Iterator & Other) const
```

AST · строки 297–300

```
299 Возвращает !(*this != Other)
```

<a id="sym-1575163"></a>

## uLang::THashTable::Iterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 303 · function

```
std::enable_if_t<!_bConst,reference> uLang::THashTable::Iterator::operator *()
```

AST · строки 303–306

```
305 Возвращает _CurrentEntry->_KeyValue
```

<a id="sym-1575164"></a>

## uLang::THashTable::Iterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 309 · function

```
std::enable_if_t<_bConst,reference> uLang::THashTable::Iterator::operator *() const
```

AST · строки 309–312

```
311 Возвращает _CurrentEntry->_KeyValue
```

<a id="sym-1575165"></a>

## uLang::THashTable::Iterator::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 315 · function

```
std::enable_if_t<!_bConst,pointer> uLang::THashTable::Iterator::operator ->()
```

AST · строки 315–318

```
317 Возвращает _CurrentEntry->_KeyValue
```

<a id="sym-1575166"></a>

## uLang::THashTable::Iterator::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 321 · function

```
std::enable_if_t<_bConst,pointer> uLang::THashTable::Iterator::operator ->() const
```

AST · строки 321–324

```
323 Возвращает _CurrentEntry->_KeyValue
```

<a id="sym-1575167"></a>

## uLang::THashTable::Iterator::EnsureOccupiedOrEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 327 · function

```
void uLang::THashTable::Iterator::EnsureOccupiedOrEnd()
```

AST · строки 327–334

```
330 Цикл с условием — while (_CurrentEntry < _End && _CurrentEntry->_Hash == 0)
332   Операция — ++_CurrentEntry
```

<a id="sym-1575168"></a>

## uLang::THashTable::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 342 · function

```
Iterator<false> uLang::THashTable::begin()
```

AST · строки 342–349

```
344 Если (_Entries != nullptr && _NumEntries != 0)
346   Возвращает Iterator<false>{_Entries, _Entries + _NumEntries}
348 Возвращает end()
```

<a id="sym-1575169"></a>

## uLang::THashTable::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 351 · function

```
Iterator<false> uLang::THashTable::end()
```

AST · строки 351–354

```
353 Возвращает Iterator<false>{_Entries + _NumEntries, _Entries + _NumEntries}
```

<a id="sym-1575170"></a>

## uLang::THashTable::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 356 · function

```
Iterator<true> uLang::THashTable::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает cbegin()
```

<a id="sym-1575171"></a>

## uLang::THashTable::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 361 · function

```
Iterator<false> uLang::THashTable::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает cend()
```

<a id="sym-1575172"></a>

## uLang::THashTable::cbegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 366 · function

```
Iterator<true> uLang::THashTable::cbegin() const
```

AST · строки 366–373

```
368 Если (_Entries != nullptr && _NumEntries != 0)
370   Возвращает Iterator<true>{_Entries, _Entries + _NumEntries}
372 Возвращает cend()
```

<a id="sym-1575173"></a>

## uLang::THashTable::cend

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 375 · function

```
Iterator<true> uLang::THashTable::cend() const
```

AST · строки 375–378

```
377 Возвращает Iterator<true>{_Entries + _NumEntries, _Entries + _NumEntries}
```

<a id="sym-1575174"></a>

## uLang::THashTable::ComputeNonZeroHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 392 · function

```
uint32_t uLang::THashTable::ComputeNonZeroHash(const KeyType & Key)
```

AST · строки 392–396

```
394 Объявляет — uint32_t Hash = HashTraits::GetKeyHash(Key);
395 Возвращает Hash + uint32_t(Hash == 0)
```

<a id="sym-1575175"></a>

## uLang::THashTable::DesiredPos

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 399 · function

```
uint32_t uLang::THashTable::DesiredPos(uint32_t Hash) const
```

AST · строки 399–402

```
401 Возвращает Hash & (_NumEntries - 1)
```

<a id="sym-1575176"></a>

## uLang::THashTable::ProbeDistance

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 405 · function

```
uint32_t uLang::THashTable::ProbeDistance(uint32_t Hash,uint32_t Pos) const
```

AST · строки 405–408

```
407 Возвращает (Pos + _NumEntries - Hash) & (_NumEntries - 1)
```

<a id="sym-1575177"></a>

## uLang::THashTable::InsertInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 410 · function

```
KeyValueType & uLang::THashTable::InsertInternal(KeyValueType && KeyValue)
```

Границы Ctags · строки 410–423

```
412 Если ((_NumOccupied + 1) * MaxLoadFactorDenominator >= _NumEntries * MaxLoadFactorNumerator)
414   Вызывает Grow()
416 Объявляет — bool bAlreadyExists{};
417 Объявляет — const uint32_t NewPos = InsertInternal(ComputeNonZeroHash(KeyValue), Move(KeyValue), &bAlreadyExists);
418 Если (!bAlreadyExists)
420   Операция — ++_NumOccupied
422 Возвращает _Entries[NewPos]._KeyValue
```

<a id="sym-1575178"></a>

## uLang::THashTable::InsertInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 428 · function

```
uint32_t uLang::THashTable::InsertInternal(uint32_t Hash,KeyValueType && Value,bool * bAlreadyExists)
```

AST · строки 428–482

```
430 Объявляет — uint32_t Pos = DesiredPos(Hash);
431 Объявляет — uint32_t Distance = 0;
432 Объявляет — bool bPreviouslyInserted = false;
433 Объявляет — uint32_t InsertedPos = 0;
434 Цикл — for (;;)
436   Объявляет — SEntry& Entry = _Entries[Pos];
438   Если (Entry._Hash == Hash)
440     Объявляет — const KeyType& Key = Value;
441     Если (Entry._KeyValue == Key)
443       Вызывает ULANG_ASSERT(!bPreviouslyInserted)
444       Если (bAlreadyExists)
446         Записывает в *bAlreadyExists значение true
448       Если (!std::is_same_v<KeyType, KeyValueType>)
450         Записывает в Entry._KeyValue значение Move(Value)
452       Возвращает Pos
456   Если (Entry._Hash == 0)
458     Записывает в Entry._Hash значение Hash
459     Операция — new (&Entry._KeyValue) KeyValueType(Move(Value))
460     Возвращает bPreviouslyInserted ? InsertedPos : Pos
466   Объявляет — uint32_t ExistingDistance = ProbeDistance(Entry._Hash, Pos);
467   Если (ExistingDistance < Distance)
469     Если (!bPreviouslyInserted)
471       Записывает в bPreviouslyInserted значение true
472       Записывает в InsertedPos значение Pos
474     Вызывает uLang::Swap(Entry._Hash, Hash)
475     Вызывает uLang::Swap(Entry._KeyValue, Value)
476     Записывает в Distance значение ExistingDistance
479   Записывает в Pos значение DesiredPos(Pos + 1)
480   Операция — ++Distance
```

<a id="sym-1575179"></a>

## uLang::THashTable::Lookup

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 485 · function

```
uint32_t uLang::THashTable::Lookup(const KeyType & Key) const
```

AST · строки 485–516

```
487 Если (!_NumEntries)
489   Возвращает uint32_t(IndexNone)
492 Объявляет — uint32_t Hash = ComputeNonZeroHash(Key);
493 Объявляет — uint32_t Pos = DesiredPos(Hash);
494 Объявляет — uint32_t Distance = 0;
495 Цикл — for (;;)
497   Объявляет — const SEntry& Entry = _Entries[Pos];
501   Если (Entry._Hash == 0 || Distance > ProbeDistance(Entry._Hash, Pos))
503     Возвращает uint32_t(IndexNone)
508   Если (Entry._Hash == Hash && Entry._KeyValue == Key)
510     Возвращает Pos
513   Записывает в Pos значение (Pos + 1) & (_NumEntries - 1)
514   Операция — ++Distance
```

<a id="sym-1575180"></a>

## uLang::THashTable::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 519 · function

```
void uLang::THashTable::Allocate()
```

AST · строки 519–532

```
521 Если (_NumEntries)
523   Вызывает ULANG_ASSERTF(CMath::IsPowerOf2(_NumEntries), "_NumEntries must be a power of 2.")
525   Объявляет — size_t BytesToAllocate = _NumEntries * sizeof(SEntry);
526   Записывает в _Entries значение (SEntry*)_Allocator.Allocate(BytesToAllocate)
527   Цикл — for (uint32_t Pos = 0; Pos < _NumEntries; ++Pos)
529     Записывает в _Entries[Pos]._Hash значение 0
```

<a id="sym-1575181"></a>

## uLang::THashTable::Grow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTable.h, строка 535 · function

```
void uLang::THashTable::Grow()
```

AST · строки 535–555

```
537 Объявляет — SEntry* PrevEntries = _Entries;
538 Объявляет — uint32_t PrevNumEntries = _NumEntries;
539 Записывает в _NumEntries значение PrevNumEntries ? _NumEntries * 2 : 4
540 Вызывает Allocate()
541 Если (PrevEntries)
543   Цикл — for (uint32_t Pos = 0; Pos < PrevNumEntries; ++Pos)
545     Объявляет — SEntry& PrevEntry = PrevEntries[Pos];
546     Объявляет — uint32_t Hash = PrevEntry._Hash;
547     Если (Hash)
549       Вызывает InsertInternal(Hash, Move(PrevEntry._KeyValue), nullptr)
550       Вызывает PrevEntry._KeyValue.~KeyValueType()
553   Вызывает _Allocator.Deallocate(PrevEntries)
```

<a id="sym-1575182"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 10 · function

```
uint32_t uLang::GetTypeHash(const void * Key)
```

AST · строки 10–20

```
12 Объявляет — const uintptr_t PtrInt = reinterpret_cast<uintptr_t>(Key) >> 4;
13 Объявляет — uint32_t Hash = static_cast<uint32_t>(PtrInt);
14 Обновляет Hash операцией ^= с Hash >> 16
15 Обновляет Hash операцией *= с 0x85ebca6b
16 Обновляет Hash операцией ^= с Hash >> 13
17 Обновляет Hash операцией *= с 0xc2b2ae35
18 Обновляет Hash операцией ^= с Hash >> 16
19 Возвращает Hash
```

<a id="sym-1575183"></a>

## uLang::MurmurFinalize32

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 22 · function

```
uint32_t uLang::MurmurFinalize32(uint32_t Hash)
```

AST · строки 22–30

```
24 Обновляет Hash операцией ^= с Hash >> 16
25 Обновляет Hash операцией *= с 0x85ebca6b
26 Обновляет Hash операцией ^= с Hash >> 13
27 Обновляет Hash операцией *= с 0xc2b2ae35
28 Обновляет Hash операцией ^= с Hash >> 16
29 Возвращает Hash
```

<a id="sym-1575184"></a>

## uLang::HashCombineFast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 40 · function

```
uint32_t uLang::HashCombineFast(uint32_t A,uint32_t B)
```

AST · строки 40–43

```
42 Возвращает A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2))
```

<a id="sym-1575185"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 45 · function

```
uint32_t uLang::GetTypeHash(uint32_t I)
```

Возвращает результат MurmurFinalize32 с аргументами I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MurmurFinalize32(I)
```

<a id="sym-1575186"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 50 · function

```
uint32_t uLang::GetTypeHash(int32_t I)
```

AST · строки 50–53

```
52 Возвращает MurmurFinalize32(static_cast<uint32_t>(I))
```

<a id="sym-1575187"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 55 · function

```
uint32_t uLang::GetTypeHash(uint64_t I)
```

AST · строки 55–58

```
57 Возвращает HashCombineFast(MurmurFinalize32(static_cast<uint32_t>(I)), MurmurFinalize32(static_cast<uint32_t>(I >> 32)))
```

<a id="sym-1575188"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 60 · function

```
uint32_t uLang::GetTypeHash(int64_t I)
```

AST · строки 60–63

```
62 Возвращает HashCombineFast(MurmurFinalize32(static_cast<uint32_t>(I)), MurmurFinalize32(static_cast<uint32_t>(static_cast<uint64_t>(I) >> 32)))
```

<a id="sym-1575189"></a>

## uLang::TDefaultHashTraits::GetKeyHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/HashTraits.h, строка 68 · function

```
uint32_t uLang::TDefaultHashTraits::GetKeyHash(const KeyType & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает GetTypeHash(Key)
```

<a id="sym-1575190"></a>

## uLang::TMapG::TMapG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 16 · function

```
uLang::TMapG::TMapG(AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 16–16

```
16 Инициализирует — : _HashTable(ForwardArg<AllocatorArgsType>(AllocatorArgs)...)
16 Пустое тело функции.
```

<a id="sym-1575191"></a>

## uLang::TMapG::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 18 · function

```
uint32_t uLang::TMapG::Num() const
```

Возвращает результат _HashTable.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает _HashTable.Num()
```

<a id="sym-1575192"></a>

## uLang::TMapG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 19 · function

```
bool uLang::TMapG::Contains(const KeyType & Key) const
```

Возвращает результат _HashTable.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает _HashTable.Contains(Key)
```

<a id="sym-1575193"></a>

## uLang::TMapG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 20 · function

```
ValueType * uLang::TMapG::Find(const KeyType & Key)
```

AST · строки 20–20

```
20 Объявляет — PairType* Pair = _HashTable.Find(Key);
20 Возвращает Pair ? &Pair->_Value : nullptr
```

<a id="sym-1575194"></a>

## uLang::TMapG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 21 · function

```
const ValueType * uLang::TMapG::Find(const KeyType & Key) const
```

AST · строки 21–21

```
21 Объявляет — const PairType* Pair = _HashTable.Find(Key);
21 Возвращает Pair ? &Pair->_Value : nullptr
```

<a id="sym-1575195"></a>

## uLang::TMapG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 24 · function

```
const PairType * uLang::TMapG::FindByPredicate(Predicate Pred) const
```

Возвращает результат _HashTable.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает _HashTable.FindByPredicate(Pred)
```

<a id="sym-1575196"></a>

## uLang::TMapG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 30 · function

```
PairType * uLang::TMapG::FindByPredicate(Predicate Pred)
```

Возвращает результат _HashTable.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает _HashTable.FindByPredicate(Pred)
```

<a id="sym-1575197"></a>

## uLang::TMapG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 35 · function

```
PairType & uLang::TMapG::Insert(const KeyType & Key,ValueType && Value)
```

Границы Ctags · строки 35–35

```
35 Возвращает _HashTable.Insert({ Key, Move(Value) })
```

<a id="sym-1575198"></a>

## uLang::TMapG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 36 · function

```
PairType & uLang::TMapG::Insert(KeyType && Key,const ValueType & Value)
```

Границы Ctags · строки 36–36

```
36 Возвращает _HashTable.Insert({ Move(Key), Value })
```

<a id="sym-1575199"></a>

## uLang::TMapG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 37 · function

```
PairType & uLang::TMapG::Insert(const KeyType & Key,const ValueType & Value)
```

Границы Ctags · строки 37–37

```
37 Возвращает _HashTable.Insert({ Key, ValueType(Value) })
```

<a id="sym-1575200"></a>

## uLang::TMapG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 38 · function

```
PairType & uLang::TMapG::Insert(KeyType && Key,ValueType && Value)
```

Границы Ctags · строки 38–38

```
38 Возвращает _HashTable.Insert({ Move(Key), Move(Value) })
```

<a id="sym-1575201"></a>

## uLang::TMapG::FindOrInsert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 41 · function

```
PairType & uLang::TMapG::FindOrInsert(OtherKeyType && Key,OtherValueType && Value)
```

Границы Ctags · строки 41–44

```
43 Возвращает _HashTable.FindOrInsert({ForwardArg<OtherKeyType>(Key), ForwardArg<OtherValueType>(Value)})
```

<a id="sym-1575202"></a>

## uLang::TMapG::FindOrInsert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 47 · function

```
PairType & uLang::TMapG::FindOrInsert(OtherKeyType && Key)
```

Границы Ctags · строки 47–50

```
49 Возвращает FindOrInsert(ForwardArg<OtherKeyType>(Key), ValueType{})
```

<a id="sym-1575203"></a>

## uLang::TMapG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 52 · function

```
bool uLang::TMapG::Remove(const KeyType & Key)
```

Возвращает результат _HashTable.Remove с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает _HashTable.Remove(Key)
```

<a id="sym-1575204"></a>

## uLang::TMapG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 53 · function

```
void uLang::TMapG::Empty()
```

Возвращает результат _HashTable.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает _HashTable.Empty()
```

<a id="sym-1575205"></a>

## uLang::TMapG::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 55 · function

```
ValueType & uLang::TMapG::operator [](const KeyType & Key)
```

Границы Ctags · строки 55–69

```
57 Объявляет — PairType* Pair = _HashTable.Find(Key);
58 Если (Pair)
60   Возвращает Pair->_Value
62 Иначе
64   Объявляет — ValueType DefaultValue{};
65   Объявляет — KeyType NewKey(Key);
66   Вызывает Insert(Move(NewKey), Move(DefaultValue))
67   Возвращает _HashTable.Find(Key)->_Value
```

<a id="sym-1575206"></a>

## uLang::TMapG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 75 · function

```
Iterator uLang::TMapG::begin()
```

Возвращает результат _HashTable.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает _HashTable.begin()
```

<a id="sym-1575207"></a>

## uLang::TMapG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 80 · function

```
Iterator uLang::TMapG::end()
```

Возвращает результат _HashTable.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает _HashTable.end()
```

<a id="sym-1575208"></a>

## uLang::TMapG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 85 · function

```
ConstIterator uLang::TMapG::begin() const
```

Возвращает результат _HashTable.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает _HashTable.cbegin()
```

<a id="sym-1575209"></a>

## uLang::TMapG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 90 · function

```
ConstIterator uLang::TMapG::end() const
```

Возвращает результат _HashTable.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает _HashTable.cend()
```

<a id="sym-1575210"></a>

## uLang::TMapG::cbegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 95 · function

```
ConstIterator uLang::TMapG::cbegin() const
```

Возвращает результат _HashTable.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает _HashTable.cbegin()
```

<a id="sym-1575211"></a>

## uLang::TMapG::cend

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Map.h, строка 100 · function

```
ConstIterator uLang::TMapG::cend() const
```

Возвращает результат _HashTable.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает _HashTable.cend()
```

<a id="sym-1575212"></a>

## uLang::CObservedMix::CObservedMix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 27 · function

```
uLang::CObservedMix::CObservedMix()
```

AST · строки 27–27

```
27 Инициализирует — : _ObserverId(ObserverId_Null)
27 Пустое тело функции.
```

<a id="sym-1575213"></a>

## uLang::CObservedMix::~CObservedMix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 28 · function

```
uLang::CObservedMix::~CObservedMix()
```

Выполняет присваивание _ObserverId из ObserverId_Null. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в _ObserverId значение ObserverId_Null
```

<a id="sym-1575214"></a>

## uLang::TOPtr::TOPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 48 · function

```
uLang::TOPtr::TOPtr()
```

AST · строки 48–48

```
48 Инициализирует — : _Object(nullptr), _ObserverId(ObserverId_Null)
48 Пустое тело функции.
```

<a id="sym-1575215"></a>

## uLang::TOPtr::TOPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 49 · function

```
uLang::TOPtr::TOPtr(const TOPtr & Other)
```

AST · строки 49–49

```
49 Инициализирует — : _Object(Other._Object), _ObserverId(Other._ObserverId)
49 Пустое тело функции.
```

<a id="sym-1575216"></a>

## uLang::TOPtr::TOPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 52 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >) uLang::TOPtr::TOPtr(const TOPtr<OtherObjectType> & Other)
```

AST · строки 52–52

```
52 Инициализирует — : _Object(Other._Object), _ObserverId(Other._ObserverId)
52 Пустое тело функции.
```

<a id="sym-1575217"></a>

## uLang::TOPtr::TOPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 55 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >) uLang::TOPtr::TOPtr(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & SharedPtr)
```

AST · строки 55–55

```
55 Инициализирует — : _Object(SharedPtr.Get()), _ObserverId(GetId(SharedPtr.Get(), SharedPtr.GetAllocator()))
55 Пустое тело функции.
```

<a id="sym-1575218"></a>

## uLang::TOPtr::TOPtr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 58 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >) uLang::TOPtr::TOPtr(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & UniquePtr)
```

AST · строки 58–58

```
58 Инициализирует — : _Object(UniquePtr.Get()), _ObserverId(GetId(UniquePtr.Get(), UniquePtr.GetAllocator()))
58 Пустое тело функции.
```

<a id="sym-1575219"></a>

## uLang::TOPtr::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 62 · function

```
TOPtr & uLang::TOPtr::operator =(const TOPtr & Other)
```

Границы Ctags · строки 62–62

```
62 Записывает в _Object значение Other._Object
62 Записывает в _ObserverId значение Other._ObserverId
62 Возвращает *this
```

<a id="sym-1575220"></a>

## uLang::TOPtr::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 65 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >)TOPtr & uLang::TOPtr::operator =(const TOPtr<OtherObjectType> & Other)
```

Границы Ctags · строки 65–65

```
65 Записывает в _Object значение Other._Object
65 Записывает в _ObserverId значение Other._ObserverId
65 Возвращает *this
```

<a id="sym-1575221"></a>

## uLang::TOPtr::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 68 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >)TOPtr & uLang::TOPtr::operator =(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & SharedPtr)
```

Границы Ctags · строки 68–68

```
68 Записывает в _Object значение SharedPtr.Get()
68 Записывает в _ObserverId значение GetId(SharedPtr.Get(), SharedPtr.GetAllocator())
68 Возвращает *this
```

<a id="sym-1575222"></a>

## uLang::TOPtr::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 71 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >)TOPtr & uLang::TOPtr::operator =(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & UniquePtr)
```

Границы Ctags · строки 71–71

```
71 Записывает в _Object значение UniquePtr.Get()
71 Записывает в _ObserverId значение GetId(UniquePtr.Get(), UniquePtr.GetAllocator())
71 Возвращает *this
```

<a id="sym-1575223"></a>

## uLang::TOPtr::operator ObjectType*

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 75 · function

```
uLang::TOPtr::operator ObjectType*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает Get()
```

<a id="sym-1575224"></a>

## uLang::TOPtr::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 76 · function

```
ObjectType & uLang::TOPtr::operator *() const
```

Границы Ctags · строки 76–76

```
76 Возвращает *Get()
```

<a id="sym-1575225"></a>

## uLang::TOPtr::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 77 · function

```
ObjectType * uLang::TOPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Get()
```

<a id="sym-1575226"></a>

## uLang::TOPtr::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 78 · function

```
ObjectType * uLang::TOPtr::Get() const
```

AST · строки 78–78

```
78 Вызывает ULANG_ASSERTF(!_Object || _ObserverId == _Object->_ObserverId, "Observed object has been deleted!")
78 Возвращает _Object
```

<a id="sym-1575227"></a>

## uLang::TOPtr::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 79 · function

```
void uLang::TOPtr::Reset()
```

AST · строки 79–79

```
79 Записывает в _Object значение nullptr
79 Записывает в _ObserverId значение ObserverId_Null
```

<a id="sym-1575228"></a>

## uLang::TOPtr::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 83 · function

```
bool uLang::TOPtr::operator ==(const TOPtr & Other) const
```

AST · строки 83–83

```
83 Возвращает (_Object == Other._Object)
```

<a id="sym-1575229"></a>

## uLang::TOPtr::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 84 · function

```
bool uLang::TOPtr::operator !=(const TOPtr & Other) const
```

AST · строки 84–84

```
84 Возвращает (_Object != Other._Object)
```

<a id="sym-1575230"></a>

## uLang::TOPtr::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 86 · function

```
bool uLang::TOPtr::operator ==(const TOPtr<OtherObjectType> & Other) const
```

AST · строки 86–86

```
86 Возвращает (_Object == Other._Object)
```

<a id="sym-1575231"></a>

## uLang::TOPtr::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 88 · function

```
bool uLang::TOPtr::operator !=(const TOPtr<OtherObjectType> & Other) const
```

AST · строки 88–88

```
88 Возвращает (_Object != Other._Object)
```

<a id="sym-1575232"></a>

## uLang::TOPtr::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 90 · function

```
bool uLang::TOPtr::operator ==(OtherObjectType * Object) const
```

AST · строки 90–90

```
90 Возвращает (_Object == Object)
```

<a id="sym-1575233"></a>

## uLang::TOPtr::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 92 · function

```
bool uLang::TOPtr::operator !=(OtherObjectType * Object) const
```

AST · строки 92–92

```
92 Возвращает (_Object != Object)
```

<a id="sym-1575234"></a>

## uLang::TOPtr::IsValid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 96 · function

```
bool uLang::TOPtr::IsValid() const
```

AST · строки 96–96

```
96 Возвращает (_Object && (_ObserverId == _Object->_ObserverId))
```

<a id="sym-1575235"></a>

## uLang::TOPtr::IsStale

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 97 · function

```
bool uLang::TOPtr::IsStale() const
```

AST · строки 97–97

```
97 Возвращает (_Object && (_ObserverId != _Object->_ObserverId))
```

<a id="sym-1575236"></a>

## uLang::TOPtr::IsNull

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 98 · function

```
bool uLang::TOPtr::IsNull() const
```

Возвращает результат применения оператора ! к _Object.

AST · строки 98–98

```
98 Возвращает !_Object
```

<a id="sym-1575237"></a>

## uLang::TOPtr::IsSet

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 99 · function

```
bool uLang::TOPtr::IsSet() const
```

AST · строки 99–99

```
99 Возвращает (_Object != nullptr)
```

<a id="sym-1575238"></a>

## uLang::TOPtr::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 100 · function

```
uLang::TOPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает IsValid()
```

<a id="sym-1575239"></a>

## uLang::TOPtr::operator !

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 101 · function

```
bool uLang::TOPtr::operator !() const
```

Возвращает результат IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает IsNull()
```

<a id="sym-1575240"></a>

## uLang::TOPtr::GetObserverId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 105 · function

```
EObserverId uLang::TOPtr::GetObserverId() const
```

AST · строки 105–105

```
105 Возвращает _ObserverId
```

<a id="sym-1575241"></a>

## uLang::TOPtr::GetId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ObserverPointer.h, строка 111 · function

```
EObserverId uLang::TOPtr::GetId(const ObjectType * Object,const AllocatorType & Allocator)
```

AST · строки 111–119

```
113 Объявляет — EObserverId ObserverId = Object->_ObserverId;
114 Если (ObserverId == ObserverId_Null)
116   Записывает в Object->_ObserverId значение ObserverId = Allocator.GenerateObserverId()
118 Возвращает ObserverId
```

<a id="sym-1575242"></a>

## uLang::TPointerSetHelper::GetUpperBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/PointerSetHelper.h, строка 21 · function

```
int32_t uLang::TPointerSetHelper::GetUpperBound(const PointerStorageType & This,const KeyType & Key)
```

AST · строки 21–44

```
23 Объявляет — int32_t Lo = 0;
24 Объявляет — int32_t Hi = This.Num();
25 Объявляет — ElementType const * const * Elements = This.GetData();
26 Если (Hi > 0)
28   Цикл с условием — while (true)
30     Объявляет — int32_t Mid = (Lo + Hi) >> 1;
31     Если (KeyType(*Elements[Mid]) < Key)
33       Если (Mid == Lo)
33         Выходит из ближайшего цикла или switch — break;
34       Записывает в Lo значение Mid
36     Иначе
38       Записывает в Hi значение Mid
39       Если (Mid == Lo)
39         Выходит из ближайшего цикла или switch — break;
43 Возвращает Hi
```

<a id="sym-1575243"></a>

## uLang::TPointerSetHelper::Merge

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/PointerSetHelper.h, строка 47 · function

```
void uLang::TPointerSetHelper::Merge(PointerStorageType & This,const PointerStorageType & Other)
```

AST · строки 47–72

```
50 Объявляет — int32_t SrcIndexThis = This.Num() - 1;
51 Объявляет — int32_t SrcIndexOther = Other.Num() - 1;
52 Вызывает This.ResizeTo(This.Num() + Other.Num())
53 Объявляет — ElementType* ItemThis = SrcIndexThis >= 0 ? This[SrcIndexThis] : nullptr;
54 Объявляет — ElementType* ItemOther = SrcIndexOther >= 0 ? Other[SrcIndexOther] : nullptr;
55 Цикл — for (int32_t DstIndex = This.Num() - 1; DstIndex >= 0; --DstIndex)
57   Объявляет — ElementType* Item;
58   Если (ItemThis && (!ItemOther || KeyType(*ItemThis) > KeyType(*ItemOther)))
60     Записывает в Item значение ItemThis
61     Операция — --SrcIndexThis
62     Записывает в ItemThis значение SrcIndexThis >= 0 ? This[SrcIndexThis] : nullptr
64   Иначе
66     Записывает в Item значение ItemOther
67     Операция — --SrcIndexOther
68     Записывает в ItemOther значение SrcIndexOther >= 0 ? Other[SrcIndexOther] : nullptr
70   Записывает в This[DstIndex] значение Item
```

<a id="sym-1575244"></a>

## uLang::TQueueG::TQueueG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 30 · function

```
uLang::TQueueG::TQueueG()
```

AST · строки 30–33

```
32 Записывает в Head значение Tail = new TNode()
```

<a id="sym-1575245"></a>

## uLang::TQueueG::~TQueueG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 35 · function

```
uLang::TQueueG::~TQueueG()
```

AST · строки 35–43

```
37 Цикл с условием — while (Tail != nullptr)
39   Объявляет — TNode* Node = Tail;
40   Записывает в Tail значение Tail->Next
41   Операция — delete Node
```

<a id="sym-1575246"></a>

## uLang::TQueueG::Enqueue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 52 · function

```
bool uLang::TQueueG::Enqueue(const InElementType & InElement)
```

AST · строки 52–74

```
54 Объявляет — TNode* NewNode = new TNode(InElement);
55 Если (NewNode == nullptr)
57   Возвращает false
59 Объявляет — TNode* OldHead;
60 Если (Mode == EQueueMode::MultipleProducersSingleConsumer)
62   Записывает в OldHead значение std::atomic_exchange_explicit(&Head, NewNode, std::memory_order_seq_cst)
63   Вызывает std::atomic_exchange_explicit(&OldHead->Next, NewNode, std::memory_order_seq_cst)
65 Иначе
67   Записывает в OldHead значение Head
68   Записывает в Head значение NewNode
69   Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
70   Записывает в OldHead->Next значение NewNode
73 Возвращает true
```

<a id="sym-1575247"></a>

## uLang::TQueueG::Enqueue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 76 · function

```
bool uLang::TQueueG::Enqueue(const InElementType && InElement)
```

AST · строки 76–98

```
78 Объявляет — TNode* NewNode = new TNode(InElement);
79 Если (NewNode == nullptr)
81   Возвращает false
83 Объявляет — TNode* OldHead;
84 Если (Mode == EQueueMode::MultipleProducersSingleConsumer)
86   Записывает в OldHead значение std::atomic_exchange_explicit(&Head, NewNode, std::memory_order_seq_cst)
87   Вызывает std::atomic_exchange_explicit(&OldHead->Next, NewNode, std::memory_order_seq_cst)
89 Иначе
91   Записывает в OldHead значение Head
92   Записывает в Head значение NewNode
93   Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
94   Записывает в OldHead->Next значение NewNode
97 Возвращает true
```

<a id="sym-1575248"></a>

## uLang::TQueueG::Dequeue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 107 · function

```
bool uLang::TQueueG::Dequeue(InElementType & OutElement)
```

AST · строки 107–121

```
109 Объявляет — TNode* Popped = Tail->Next;
110 Если (Popped == nullptr)
112   Возвращает false
114 Записывает в OutElement значение std::move(Popped->Element)
115 Объявляет — TNode* OldTail = Tail;
116 Записывает в Tail значение Popped
117 Записывает в Tail->Element значение InElementType()
118 Операция — delete OldTail
120 Возвращает true
```

<a id="sym-1575249"></a>

## uLang::TQueueG::Pop

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 127 · function

```
bool uLang::TQueueG::Pop()
```

AST · строки 127–140

```
129 Объявляет — TNode* Popped = Tail->Next;
130 Если (Popped == nullptr)
132   Возвращает false
134 Объявляет — TNode* OldTail = Tail;
135 Записывает в Tail значение Popped
136 Записывает в Tail->Element значение InElementType()
137 Операция — delete OldTail
139 Возвращает true
```

<a id="sym-1575250"></a>

## uLang::TQueueG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 145 · function

```
void uLang::TQueueG::Empty()
```

AST · строки 145–151

```
147 Цикл с условием — while (Pop())
149   Операция — ;
```

<a id="sym-1575251"></a>

## uLang::TQueueG::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 158 · function

```
bool uLang::TQueueG::IsEmpty()
```

AST · строки 158–161

```
160 Возвращает (Tail->Next.load() == nullptr)
```

<a id="sym-1575252"></a>

## uLang::TQueueG::TNode::TNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 167 · function

```
uLang::TQueueG::TNode::TNode()
```

AST · строки 167–168

```
167 Инициализирует — : Next(nullptr)
168 Пустое тело функции.
```

<a id="sym-1575253"></a>

## uLang::TQueueG::TNode::TNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 170 · function

```
uLang::TQueueG::TNode::TNode(const InElementType & InElement)
```

AST · строки 170–171

```
170 Инициализирует — : Next(nullptr), Element(InElement)
171 Пустое тело функции.
```

<a id="sym-1575254"></a>

## uLang::TQueueG::TNode::TNode

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 174 · function

```
uLang::TQueueG::TNode::TNode(const InElementType && InElement)
```

AST · строки 174–175

```
174 Инициализирует — : Next(nullptr), Element(std::move(InElement))
175 Пустое тело функции.
```

<a id="sym-1575255"></a>

## uLang::TQueueG::TQueueG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 189 · prototype

```
uLang::TQueueG::TQueueG(const TQueueG &)
```

Явное объявление · строки 189–189

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575256"></a>

## uLang::TQueueG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Queue.h, строка 192 · prototype

```
TQueueG & uLang::TQueueG::operator =(const TQueueG &)
```

Явное объявление · строки 192–192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575257"></a>

## uLang::TRangeView::TRangeView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 13 · function

```
uLang::TRangeView::TRangeView()
```

AST · строки 13–16

```
14 Инициализирует — : First() , Last()
16 Пустое тело функции.
```

<a id="sym-1575258"></a>

## uLang::TRangeView::TRangeView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 19 · function

```
uLang::TRangeView::TRangeView(TRange && Arg)
```

AST · строки 19–21

```
20 Инициализирует — : TRangeView(Arg.begin(), Arg.end())
21 Пустое тело функции.
```

<a id="sym-1575259"></a>

## uLang::TRangeView::TRangeView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 23 · function

```
uLang::TRangeView::TRangeView(TFirst InFirst,TLast InLast)
```

AST · строки 23–26

```
24 Инициализирует — : First(InFirst) , Last(InLast)
26 Пустое тело функции.
```

<a id="sym-1575260"></a>

## uLang::TRangeView::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 28 · function

```
TFirst uLang::TRangeView::begin() const
```

AST · строки 28–31

```
30 Возвращает First
```

<a id="sym-1575261"></a>

## uLang::TRangeView::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 33 · function

```
TLast uLang::TRangeView::end() const
```

AST · строки 33–36

```
35 Возвращает Last
```

<a id="sym-1575262"></a>

## uLang::TRangeView::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 38 · function

```
bool uLang::TRangeView::IsEmpty() const
```

Результат определяет оператор == для левого операнда First и правого операнда Last.

AST · строки 38–41

```
40 Возвращает First == Last
```

<a id="sym-1575263"></a>

## uLang::TRangeView::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 43 · function

```
int32_t uLang::TRangeView::Num() const
```

AST · строки 43–46

```
45 Возвращает static_cast<int32_t>(Last - First)
```

<a id="sym-1575264"></a>

## uLang::TRangeView::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 49 · function

```
decltype(auto) uLang::TRangeView::operator [](TArg && Arg)
```

AST · строки 49–52

```
51 Возвращает First[uLang::ForwardArg<decltype(Arg)>(Arg)]
```

<a id="sym-1575265"></a>

## uLang::TRangeView::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 55 · function

```
decltype(auto) uLang::TRangeView::operator [](TArg && Arg) const
```

AST · строки 55–58

```
57 Возвращает First[uLang::ForwardArg<decltype(Arg)>(Arg)]
```

<a id="sym-1575266"></a>

## uLang::TRangeView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 62 · prototype

```
uLang::TRangeView(T && Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575267"></a>

## uLang::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 65 · function

```
TFirst uLang::begin(TRangeView<TFirst,TLast> const & Range)
```

Возвращает результат Range.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Range.begin()
```

<a id="sym-1575268"></a>

## uLang::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 71 · function

```
TLast uLang::end(TRangeView<TFirst,TLast> const & Range)
```

Возвращает результат Range.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Range.end()
```

<a id="sym-1575269"></a>

## uLang::SingletonRangeView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/RangeView.h, строка 77 · function

```
TRangeView<T *,T * > uLang::SingletonRangeView(T & Arg)
```

AST · строки 77–80

```
79 Возвращает {&Arg, &Arg + 1}
```

<a id="sym-1575270"></a>

## uLang::TSetG::TSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 14 · function

```
uLang::TSetG::TSetG(AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 14–14

```
14 Инициализирует — : _HashTable(Move(AllocatorArgs)...)
14 Пустое тело функции.
```

<a id="sym-1575271"></a>

## uLang::TSetG::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 16 · function

```
uint32_t uLang::TSetG::Num() const
```

Возвращает результат _HashTable.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает _HashTable.Num()
```

<a id="sym-1575272"></a>

## uLang::TSetG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 17 · function

```
bool uLang::TSetG::Contains(const ElementType & Element) const
```

Возвращает результат _HashTable.Contains с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает _HashTable.Contains(Element)
```

<a id="sym-1575273"></a>

## uLang::TSetG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 18 · function

```
ElementType * uLang::TSetG::Find(const KeyType & Key)
```

Возвращает результат _HashTable.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает _HashTable.Find(Key)
```

<a id="sym-1575274"></a>

## uLang::TSetG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 19 · function

```
const ElementType * uLang::TSetG::Find(const KeyType & Key) const
```

Возвращает результат _HashTable.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает _HashTable.Find(Key)
```

<a id="sym-1575275"></a>

## uLang::TSetG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 22 · function

```
const ElementType * uLang::TSetG::FindByPredicate(Predicate Pred) const
```

Возвращает результат _HashTable.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает _HashTable.FindByPredicate(Pred)
```

<a id="sym-1575276"></a>

## uLang::TSetG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 28 · function

```
ElementType * uLang::TSetG::FindByPredicate(Predicate Pred)
```

Возвращает результат _HashTable.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает _HashTable.FindByPredicate(Pred)
```

<a id="sym-1575277"></a>

## uLang::TSetG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 34 · function

```
ElementType & uLang::TSetG::Insert(ArgType && Arg)
```

Границы Ctags · строки 34–37

```
36 Возвращает _HashTable.Insert(ForwardArg<ArgType>(Arg))
```

<a id="sym-1575278"></a>

## uLang::TSetG::FindOrInsert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 39 · function

```
ElementType & uLang::TSetG::FindOrInsert(ElementType && Element)
```

Границы Ctags · строки 39–39

```
39 Возвращает _HashTable.FindOrInsert(ForwardArg<ElementType>(Element))
```

<a id="sym-1575279"></a>

## uLang::TSetG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 40 · function

```
bool uLang::TSetG::Remove(const ElementType & Element)
```

Возвращает результат _HashTable.Remove с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает _HashTable.Remove(Element)
```

<a id="sym-1575280"></a>

## uLang::TSetG::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 42 · function

```
bool uLang::TSetG::IsEmpty() const
```

Возвращает результат _HashTable.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает _HashTable.IsEmpty()
```

<a id="sym-1575281"></a>

## uLang::TSetG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 44 · function

```
void uLang::TSetG::Empty()
```

Передаёт управление _HashTable.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает _HashTable.Empty()
```

<a id="sym-1575282"></a>

## uLang::TSetG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 50 · function

```
Iterator uLang::TSetG::begin()
```

Возвращает результат _HashTable.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает _HashTable.begin()
```

<a id="sym-1575283"></a>

## uLang::TSetG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 55 · function

```
Iterator uLang::TSetG::end()
```

Возвращает результат _HashTable.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает _HashTable.end()
```

<a id="sym-1575284"></a>

## uLang::TSetG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 60 · function

```
ConstIterator uLang::TSetG::begin() const
```

Возвращает результат _HashTable.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает _HashTable.cbegin()
```

<a id="sym-1575285"></a>

## uLang::TSetG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 65 · function

```
ConstIterator uLang::TSetG::end() const
```

Возвращает результат _HashTable.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает _HashTable.cend()
```

<a id="sym-1575286"></a>

## uLang::TSetG::cbegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 70 · function

```
ConstIterator uLang::TSetG::cbegin() const
```

Возвращает результат _HashTable.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает _HashTable.cbegin()
```

<a id="sym-1575287"></a>

## uLang::TSetG::cend

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/Set.h, строка 75 · function

```
ConstIterator uLang::TSetG::cend() const
```

Возвращает результат _HashTable.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает _HashTable.cend()
```

<a id="sym-1575288"></a>

## uLang::CSharedMix::CSharedMix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 31 · function

```
uLang::CSharedMix::CSharedMix()
```

AST · строки 31–31

```
31 Инициализирует — : _RefCount(0)
31 Пустое тело функции.
```

<a id="sym-1575289"></a>

## uLang::CSharedMix::~CSharedMix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 32 · prototype

```
UE_API uLang::CSharedMix::~CSharedMix()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574744)

<a id="sym-1575290"></a>

## uLang::CSharedMix::CSharedMix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 34 · prototype

```
uLang::CSharedMix::CSharedMix(const CSharedMix & Other)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575291"></a>

## uLang::CSharedMix::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 35 · prototype

```
CSharedMix & uLang::CSharedMix::operator =(const CSharedMix & Other)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575292"></a>

## uLang::CSharedMix::GetRefCount

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 37 · function

```
uint32_t uLang::CSharedMix::GetRefCount() const
```

AST · строки 37–37

```
37 Возвращает _RefCount
```

<a id="sym-1575293"></a>

## uLang::CSharedMix::SharedThis

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 41 · function

```
TSPtrG<ObjectType,false,CHeapRawAllocator> uLang::CSharedMix::SharedThis(ObjectType * This)
```

AST · строки 41–44

```
43 Возвращает TSPtrG<ObjectType, false, CHeapRawAllocator>(This, CHeapRawAllocator())
```

<a id="sym-1575294"></a>

## uLang::CSharedMix::SharedThis

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 47 · function

```
TSPtrG<const ObjectType,false,CHeapRawAllocator> uLang::CSharedMix::SharedThis(const ObjectType * This)
```

AST · строки 47–50

```
49 Возвращает TSPtrG<const ObjectType, false, CHeapRawAllocator>(This, CHeapRawAllocator())
```

<a id="sym-1575295"></a>

## uLang::CSharedMix::Reference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 57 · function

```
void uLang::CSharedMix::Reference() const
```

AST · строки 57–57

```
57 Операция — ++_RefCount
```

<a id="sym-1575296"></a>

## uLang::CSharedMix::Dereference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 58 · prototype

```
bool uLang::CSharedMix::Dereference() const
```

[Разбор связанной реализации](symbols-1576.md#sym-1575349)

<a id="sym-1575297"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 78 · function

```
uLang::TSPtrG::TSPtrG(NullPtrType NullPtr=nullptr)
```

AST · строки 78–78

```
78 Инициализирует — : _Object(nullptr), _Allocator(DefaultInit), _ReleaseFunc(nullptr)
78 Операция — static_assert(AllowNull, "Cannot default construct a shared reference, as it is not allowed to be null.");
```

<a id="sym-1575298"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 79 · function

```
uLang::TSPtrG::TSPtrG(const TSPtrG & Other)
```

AST · строки 79–79

```
79 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
79 Вызывает EnableRelease()
79 Если (Other._Object)
79   Вызывает Other._Object->Reference()
```

<a id="sym-1575299"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 82 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrG::TSPtrG(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

AST · строки 82–82

```
82 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
82 Вызывает EnableRelease()
82 Если (Other._Object)
82   Вызывает Other._Object->Reference()
```

<a id="sym-1575300"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 83 · function

```
uLang::TSPtrG::TSPtrG(TSPtrG && Other)
```

AST · строки 83–83

```
83 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
83 Вызывает EnableRelease()
83 Записывает в Other._Object значение nullptr
```

<a id="sym-1575301"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 86 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrG::TSPtrG(TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

AST · строки 86–86

```
86 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
86 Вызывает EnableRelease()
86 Записывает в Other._Object значение nullptr
```

<a id="sym-1575302"></a>

## uLang::TSPtrG::~TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 87 · function

```
uLang::TSPtrG::~TSPtrG()
```

AST · строки 87–87

```
87 Если (_Object)
87   Вызывает Release()
```

<a id="sym-1575303"></a>

## uLang::TSPtrG::SetNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 90 · function

```
TSPtrG & uLang::TSPtrG::SetNew(CtorArgsType &&...CtorArgs)
```

Границы Ctags · строки 90–90

```
90 Вызывает EnableRelease()
90 Если (_Object)
90   Вызывает Release()
90 Объявляет — ObjectType * Object = new(_Allocator) ObjectType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
90 Вызывает ULANG_ASSERT(Object)
90 Вызывает Object->Reference()
90 Записывает в _Object значение Object
90 Возвращает *this
```

<a id="sym-1575304"></a>

## uLang::TSPtrG::New

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 92 · function

```
TSPtrG uLang::TSPtrG::New(AllocatorArgsType &&...AllocatorArgs,CtorArgsType &&...CtorArgs)
```

AST · строки 92–92

```
92 Объявляет — AllocatorType Allocator(AllocatorArgs...);
92 Объявляет — ObjectType* Object = new(Allocator) ObjectType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
92 Вызывает ULANG_ASSERT(Object)
92 Возвращает TSPtrG(Object, uLang::Move(Allocator))
```

<a id="sym-1575305"></a>

## uLang::TSPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 96 · function

```
TSPtrG & uLang::TSPtrG::operator =(NullPtrType)
```

Границы Ctags · строки 96–96

```
96 Операция — static_assert(AllowNull, "Cannot assign null to shared reference, as it is not allowed to be null.");
96 Если (_Object)
96   Вызывает Release()
96 Записывает в _Object значение nullptr
96 Возвращает *this
```

<a id="sym-1575306"></a>

## uLang::TSPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 97 · function

```
TSPtrG & uLang::TSPtrG::operator =(const TSPtrG & Other)
```

Возвращает результат AssignCopy с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает AssignCopy(Other)
```

<a id="sym-1575307"></a>

## uLang::TSPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 100 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * > && (AllowNull||!OtherAllowNull))TSPtrG & uLang::TSPtrG::operator =(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

Возвращает результат AssignCopy с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает AssignCopy(Other)
```

<a id="sym-1575308"></a>

## uLang::TSPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 101 · function

```
TSPtrG & uLang::TSPtrG::operator =(TSPtrG && Other)
```

Границы Ctags · строки 101–101

```
101 Возвращает AssignMove(ForwardArg<TSPtrG>(Other))
```

<a id="sym-1575309"></a>

## uLang::TSPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 104 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >)TSPtrG & uLang::TSPtrG::operator =(TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

Границы Ctags · строки 104–104

```
104 Возвращает AssignMove(uLang::ForwardArg<TSPtrG<OtherObjectType, OtherAllowNull, AllocatorType, AllocatorArgsType...>>(Other))
```

<a id="sym-1575310"></a>

## uLang::TSPtrG::operator ObjectType*

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 108 · function

```
uLang::TSPtrG::operator ObjectType*() const
```

Границы Ctags · строки 108–108

```
108 Возвращает _Object
```

<a id="sym-1575311"></a>

## uLang::TSPtrG::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 109 · function

```
ObjectType & uLang::TSPtrG::operator *() const
```

Границы Ctags · строки 109–109

```
109 Вызывает ULANG_ASSERT(_Object)
109 Возвращает *_Object
```

<a id="sym-1575312"></a>

## uLang::TSPtrG::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 110 · function

```
ObjectType * uLang::TSPtrG::operator ->() const
```

AST · строки 110–110

```
110 Вызывает ULANG_ASSERT(AllowNull || _Object)
110 Возвращает _Object
```

<a id="sym-1575313"></a>

## uLang::TSPtrG::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 111 · function

```
ObjectType * uLang::TSPtrG::Get() const
```

AST · строки 111–111

```
111 Вызывает ULANG_ASSERT(AllowNull || _Object)
111 Возвращает _Object
```

<a id="sym-1575314"></a>

## uLang::TSPtrG::GetAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 112 · function

```
const AllocatorType & uLang::TSPtrG::GetAllocator() const
```

Границы Ctags · строки 112–112

```
112 Возвращает _Allocator
```

<a id="sym-1575315"></a>

## uLang::TSPtrG::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 113 · function

```
void uLang::TSPtrG::Reset()
```

AST · строки 113–113

```
113 Если (_Object)
113   Вызывает Release()
113   Записывает в _Object значение nullptr
```

<a id="sym-1575316"></a>

## uLang::TSPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 115 · function

```
TSPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> & uLang::TSPtrG::AsRef()
```

Границы Ctags · строки 115–120

```
117 Операция — static_assert(AllowNull, "Unnecessary conversion!");
118 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
119 Возвращает *reinterpret_cast<TSPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575317"></a>

## uLang::TSPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 121 · function

```
TSPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> uLang::TSPtrG::AsRef()
```

AST · строки 121–126

```
123 Операция — static_assert(AllowNull, "Unnecessary conversion!");
124 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
125 Возвращает *reinterpret_cast<TSPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575318"></a>

## uLang::TSPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 127 · function

```
const TSPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> & uLang::TSPtrG::AsRef() const
```

Границы Ctags · строки 127–132

```
129 Операция — static_assert(AllowNull, "Unnecessary conversion!");
130 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
131 Возвращает *reinterpret_cast<const TSPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575319"></a>

## uLang::TSPtrG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 136 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >||std::is_convertible_v<ObjectType *,OtherObjectType * >)TSPtrG<OtherObjectType,AllowNull,AllocatorType,AllocatorArgsType...> & uLang::TSPtrG::As()
```

Границы Ctags · строки 136–136

```
136 Возвращает *reinterpret_cast<TSPtrG<OtherObjectType, AllowNull, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575320"></a>

## uLang::TSPtrG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 139 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >||std::is_convertible_v<ObjectType *,OtherObjectType * >)const TSPtrG<OtherObjectType,AllowNull,AllocatorType,AllocatorArgsType...> & uLang::TSPtrG::As() const
```

Границы Ctags · строки 139–139

```
139 Возвращает *reinterpret_cast<const TSPtrG<OtherObjectType, AllowNull, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575321"></a>

## uLang::TSPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 143 · function

```
bool uLang::TSPtrG::operator ==(NullPtrType) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда nullptr.

AST · строки 143–143

```
143 Возвращает _Object == nullptr
```

<a id="sym-1575322"></a>

## uLang::TSPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 144 · function

```
bool uLang::TSPtrG::operator !=(NullPtrType) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда nullptr.

AST · строки 144–144

```
144 Возвращает _Object != nullptr
```

<a id="sym-1575323"></a>

## uLang::TSPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 145 · function

```
bool uLang::TSPtrG::operator ==(const TSPtrG & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 145–145

```
145 Возвращает _Object == Other._Object
```

<a id="sym-1575324"></a>

## uLang::TSPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 147 · function

```
bool uLang::TSPtrG::operator ==(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 147–147

```
147 Возвращает _Object == Other._Object
```

<a id="sym-1575325"></a>

## uLang::TSPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 149 · function

```
bool uLang::TSPtrG::operator ==(OtherObjectType * Object) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Object.

AST · строки 149–149

```
149 Возвращает _Object == Object
```

<a id="sym-1575326"></a>

## uLang::TSPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 150 · function

```
bool uLang::TSPtrG::operator !=(const TSPtrG & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 150–150

```
150 Возвращает _Object != Other._Object
```

<a id="sym-1575327"></a>

## uLang::TSPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 152 · function

```
bool uLang::TSPtrG::operator !=(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 152–152

```
152 Возвращает _Object != Other._Object
```

<a id="sym-1575328"></a>

## uLang::TSPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 154 · function

```
bool uLang::TSPtrG::operator !=(OtherObjectType * Object) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Object.

AST · строки 154–154

```
154 Возвращает _Object != Object
```

<a id="sym-1575329"></a>

## uLang::TSPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 155 · function

```
bool uLang::TSPtrG::operator <(const TSPtrG & Other) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Other._Object.

AST · строки 155–155

```
155 Возвращает _Object < Other._Object
```

<a id="sym-1575330"></a>

## uLang::TSPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 157 · function

```
bool uLang::TSPtrG::operator <(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Other._Object.

AST · строки 157–157

```
157 Возвращает _Object < Other._Object
```

<a id="sym-1575331"></a>

## uLang::TSPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 159 · function

```
bool uLang::TSPtrG::operator <(OtherObjectType * Object) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Object.

AST · строки 159–159

```
159 Возвращает _Object < Object
```

<a id="sym-1575332"></a>

## uLang::TSPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 160 · function

```
bool uLang::TSPtrG::operator >(const TSPtrG & Other) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Other._Object.

AST · строки 160–160

```
160 Возвращает _Object > Other._Object
```

<a id="sym-1575333"></a>

## uLang::TSPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 162 · function

```
bool uLang::TSPtrG::operator >(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Other._Object.

AST · строки 162–162

```
162 Возвращает _Object > Other._Object
```

<a id="sym-1575334"></a>

## uLang::TSPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 164 · function

```
bool uLang::TSPtrG::operator >(OtherObjectType * Object) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Object.

AST · строки 164–164

```
164 Возвращает _Object > Object
```

<a id="sym-1575335"></a>

## uLang::TSPtrG::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 168 · function

```
uLang::TSPtrG::operator bool()
```

Границы Ctags · строки 168–168

```
168 Возвращает (_Object != nullptr)
```

<a id="sym-1575336"></a>

## uLang::TSPtrG::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 169 · function

```
uLang::TSPtrG::operator bool() const
```

Границы Ctags · строки 169–169

```
169 Возвращает (_Object != nullptr)
```

<a id="sym-1575337"></a>

## uLang::TSPtrG::operator !

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 170 · function

```
bool uLang::TSPtrG::operator !() const
```

AST · строки 170–170

```
170 Возвращает (_Object == nullptr)
```

<a id="sym-1575338"></a>

## uLang::TSPtrG::IsValid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 171 · function

```
bool uLang::TSPtrG::IsValid() const
```

AST · строки 171–171

```
171 Возвращает (_Object != nullptr)
```

<a id="sym-1575339"></a>

## uLang::Swap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 175 · function

```
void uLang::Swap(TSPtrG & A,TSPtrG & B)
```

Передаёт управление uLang::Swap с аргументами A, B. Сам вызов записан как отдельная инструкция.

AST · строки 175–175

```
175 Вызывает uLang::Swap(A, B)
```

<a id="sym-1575340"></a>

## uLang::TSPtrG::Map

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 179 · function

```
TSPtrG uLang::TSPtrG::Map(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 179–184

```
181 Объявляет — TSPtrG Result{*this};
182 Вызывает Invoke(uLang::ForwardArg<FuncType>(Func), Result, uLang::ForwardArg<ArgTypes>(Args)...)
183 Возвращает Result
```

<a id="sym-1575341"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 186 · function

```
uLang::TSPtrG::TSPtrG(ObjectType & Object,const AllocatorType & Allocator)
```

AST · строки 186–193

```
187 Инициализирует — : _Object(&Object) , _Allocator(Allocator) , _ReleaseFunc(nullptr)
191 Вызывает Object.Reference()
192 Вызывает EnableRelease()
```

<a id="sym-1575342"></a>

## uLang::TSPtrG::TSPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 200 · function

```
uLang::TSPtrG::TSPtrG(ObjectType * Object,const AllocatorType & Allocator)
```

AST · строки 200–210

```
201 Инициализирует — : _Object(Object) , _Allocator(Allocator) , _ReleaseFunc(nullptr)
205 Если (Object)
207   Вызывает Object->Reference()
208   Вызывает EnableRelease()
```

<a id="sym-1575343"></a>

## uLang::TSPtrG::AssignCopy

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 217 · function

```
TSPtrG & uLang::TSPtrG::AssignCopy(const TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

Границы Ctags · строки 217–237

```
219 Если (_Object != Other._Object)
221   Если (Other._Object)
223     Вызывает Other._Object->Reference()
224     Вызывает EnableRelease()
227   Если (_Object)
229     Вызывает Release()
232   Записывает в _Object значение Other._Object
233   Записывает в _Allocator значение Other._Allocator
236 Возвращает *this
```

<a id="sym-1575344"></a>

## uLang::TSPtrG::AssignMove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 240 · function

```
TSPtrG & uLang::TSPtrG::AssignMove(TSPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

Границы Ctags · строки 240–254

```
242 Вызывает EnableRelease()
244 Если (_Object)
246   Вызывает Release()
249 Записывает в _Object значение Other._Object
250 Записывает в _Allocator значение Other._Allocator
251 Записывает в Other._Object значение nullptr
253 Возвращает *this
```

<a id="sym-1575345"></a>

## uLang::TSPtrG::EnableRelease

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 257 · function

```
void uLang::TSPtrG::EnableRelease()
```

AST · строки 257–268

```
259 Записывает в _ReleaseFunc значение [](ObjectType * Object, const AllocatorType & Allocator) { if (Object->Dereference()) { // No references left: Delete the object Object->~ObjectType(); Allocator.Deallocate(Object); } }
```

<a id="sym-1575346"></a>

## uLang::TSPtrG::EnableRelease::__anon1d16cb520102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 260 · function

```
uLang::TSPtrG::EnableRelease::__anon1d16cb520102(ObjectType * Object, const AllocatorType & Allocator)
```

Лямбда AST · строки 260–267

```
259 Захват лямбды — []
261 Если (Object->Dereference())
264   Вызывает Object->~ObjectType()
265   Вызывает Allocator.Deallocate(Object)
```

<a id="sym-1575347"></a>

## uLang::TSPtrG::Release

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 271 · function

```
void uLang::TSPtrG::Release()
```

AST · строки 271–275

```
274 Вызывает (_ReleaseFunc)(_Object, _Allocator)
```

<a id="sym-1575348"></a>

## uLang::SharedThis

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 293 · function

```
decltype(auto) uLang::SharedThis(ObjectType && This)
```

AST · строки 293–296

```
295 Возвращает TSPtrG<std::remove_reference_t<ObjectType>, false, CHeapRawAllocator>(This, {})
```

<a id="sym-1575349"></a>

## uLang::CSharedMix::Dereference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointer.h, строка 322 · function

```
bool uLang::CSharedMix::Dereference() const
```

AST · строки 322–326

```
324 Вызывает ULANG_ASSERTF(_RefCount > 0, "Tried to dereference an object that has no references!")
325 Возвращает (--_RefCount == 0)
```

<a id="sym-1575350"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 35 · function

```
uLang::TSPtrArrayG::TSPtrArrayG(RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 35–38

```
36 Инициализирует — : _PointerStorage(uLang::ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...) , _DereferenceFunc(nullptr)
38 Пустое тело функции.
```

<a id="sym-1575351"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 45 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrArrayG::TSPtrArrayG(std::initializer_list<TSPtrG<OtherElementType,OtherAllowNull,typename InElementAllocatorType::RawAllocatorType,RawAllocatorArgsType...>> InitList,RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 45–53

```
46 Инициализирует — : _PointerStorage(uLang::ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...) , _DereferenceFunc(nullptr)
49 Перебор — for(const TSPtrG<OtherElementType, OtherAllowNull, typename InElementAllocatorType::RawAllocatorType, RawAllocatorArgsType...>& Element : InitList)
51   Вызывает Add(Element)
```

<a id="sym-1575352"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 62 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrArrayG::TSPtrArrayG(const TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> & Other)
```

AST · строки 62–67

```
63 Инициализирует — : _PointerStorage(Other._PointerStorage)
65 Вызывает ReferenceAll()
66 Вызывает EnableDereference()
```

<a id="sym-1575353"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 74 · function

```
uLang::TSPtrArrayG::TSPtrArrayG(const TSPtrArrayG & Other)
```

AST · строки 74–79

```
75 Инициализирует — : _PointerStorage(Other._PointerStorage)
77 Вызывает ReferenceAll()
78 Вызывает EnableDereference()
```

<a id="sym-1575354"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 90 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrArrayG::TSPtrArrayG(const TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> & Other,int32_t ExtraSlack)
```

AST · строки 90–95

```
91 Инициализирует — : _PointerStorage(Other._PointerStorage, ExtraSlack)
93 Вызывает ReferenceAll()
94 Вызывает EnableDereference()
```

<a id="sym-1575355"></a>

## uLang::TSPtrArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 105 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull))TSPtrArrayG & uLang::TSPtrArrayG::operator =(const TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> & Other)
```

Границы Ctags · строки 105–114

```
107 Если (this != &Other)
109   Записывает в _PointerStorage значение Other._PointerStorage
110   Вызывает ReferenceAll()
111   Вызывает EnableDereference()
113 Возвращает *this
```

<a id="sym-1575356"></a>

## uLang::TSPtrArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 122 · function

```
TSPtrArrayG & uLang::TSPtrArrayG::operator =(const TSPtrArrayG & Other)
```

Границы Ctags · строки 122–131

```
124 Если (this != &Other)
126   Записывает в _PointerStorage значение Other._PointerStorage
127   Вызывает ReferenceAll()
128   Вызывает EnableDereference()
130 Возвращает *this
```

<a id="sym-1575357"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 140 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrArrayG::TSPtrArrayG(TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> && Other)
```

AST · строки 140–144

```
141 Инициализирует — : _PointerStorage(ForwardArg<PointerStorageType>(Other._PointerStorage))
143 Вызывает EnableDereference()
```

<a id="sym-1575358"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 151 · function

```
uLang::TSPtrArrayG::TSPtrArrayG(TSPtrArrayG && Other)
```

AST · строки 151–155

```
152 Инициализирует — : _PointerStorage(ForwardArg<PointerStorageType>(Other._PointerStorage))
154 Вызывает EnableDereference()
```

<a id="sym-1575359"></a>

## uLang::TSPtrArrayG::TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 166 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull)) uLang::TSPtrArrayG::TSPtrArrayG(TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> && Other,int32_t ExtraSlack)
```

AST · строки 166–170

```
167 Инициализирует — : _PointerStorage(ForwardArg<PointerStorageType>(Other._PointerStorage), ExtraSlack)
169 Вызывает EnableDereference()
```

<a id="sym-1575360"></a>

## uLang::TSPtrArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 179 · function

```
requires (std::is_convertible_v<OtherElementType *,InElementType * > && (AllowNull||!OtherAllowNull))TSPtrArrayG & uLang::TSPtrArrayG::operator =(TSPtrArrayG<OtherElementType,OtherAllowNull,InElementAllocatorType,RawAllocatorArgsType...> && Other)
```

Границы Ctags · строки 179–188

```
181 Если (this != &Other)
183   Вызывает DereferenceAll()
184   Записывает в _PointerStorage значение ForwardArg<PointerStorageType>(Other._PointerStorage)
185   Вызывает EnableDereference()
187 Возвращает *this
```

<a id="sym-1575361"></a>

## uLang::TSPtrArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 195 · function

```
TSPtrArrayG & uLang::TSPtrArrayG::operator =(TSPtrArrayG && Other)
```

Границы Ctags · строки 195–204

```
197 Если (this != &Other)
199   Вызывает DereferenceAll()
200   Записывает в _PointerStorage значение ForwardArg<PointerStorageType>(Other._PointerStorage)
201   Вызывает EnableDereference()
203 Возвращает *this
```

<a id="sym-1575362"></a>

## uLang::TSPtrArrayG::~TSPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 207 · function

```
uLang::TSPtrArrayG::~TSPtrArrayG()
```

Передаёт управление DereferenceAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает DereferenceAll()
```

<a id="sym-1575363"></a>

## uLang::TSPtrArrayG::GetSlack

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 217 · function

```
int32_t uLang::TSPtrArrayG::GetSlack() const
```

Возвращает результат _PointerStorage.GetSlack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает _PointerStorage.GetSlack()
```

<a id="sym-1575364"></a>

## uLang::TSPtrArrayG::IsValidIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 228 · function

```
bool uLang::TSPtrArrayG::IsValidIndex(int32_t Index) const
```

Возвращает результат _PointerStorage.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает _PointerStorage.IsValidIndex(Index)
```

<a id="sym-1575365"></a>

## uLang::TSPtrArrayG::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 239 · function

```
int32_t uLang::TSPtrArrayG::Num() const
```

Возвращает результат _PointerStorage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает _PointerStorage.Num()
```

<a id="sym-1575366"></a>

## uLang::TSPtrArrayG::Max

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 250 · function

```
int32_t uLang::TSPtrArrayG::Max() const
```

Возвращает результат _PointerStorage.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает _PointerStorage.Max()
```

<a id="sym-1575367"></a>

## uLang::TSPtrArrayG::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 261 · function

```
bool uLang::TSPtrArrayG::IsEmpty() const
```

Возвращает результат _PointerStorage.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает _PointerStorage.IsEmpty()
```

<a id="sym-1575368"></a>

## uLang::TSPtrArrayG::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 272 · function

```
bool uLang::TSPtrArrayG::IsFilled() const
```

Возвращает результат _PointerStorage.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает _PointerStorage.IsFilled()
```

<a id="sym-1575369"></a>

## uLang::TSPtrArrayG::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 280 · function

```
PointerType uLang::TSPtrArrayG::operator [](int32_t Index) const
```

AST · строки 280–283

```
282 Возвращает PointerType(_PointerStorage[Index], _PointerStorage.GetRawAllocator())
```

<a id="sym-1575370"></a>

## uLang::TSPtrArrayG::Pop

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 291 · function

```
PointerType uLang::TSPtrArrayG::Pop(bool bAllowShrinking=true)
```

AST · строки 291–299

```
293 Объявляет — PointerType Item(_PointerStorage.Pop(bAllowShrinking), _PointerStorage.GetRawAllocator());
294 Если (Item)
296   Вызывает Item->Dereference()
298 Возвращает Item
```

<a id="sym-1575371"></a>

## uLang::TSPtrArrayG::Push

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 306 · function

```
void uLang::TSPtrArrayG::Push(const PointerType & Item)
```

AST · строки 306–314

```
308 Если (Item)
310   Вызывает Item->Reference()
312 Вызывает _PointerStorage.Push(Item.Get())
313 Вызывает EnableDereference()
```

<a id="sym-1575372"></a>

## uLang::TSPtrArrayG::First

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 322 · function

```
PointerType uLang::TSPtrArrayG::First() const
```

AST · строки 322–325

```
324 Возвращает PointerType(*_PointerStorage.GetData(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575373"></a>

## uLang::TSPtrArrayG::Top

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 333 · function

```
PointerType uLang::TSPtrArrayG::Top() const
```

AST · строки 333–336

```
335 Возвращает PointerType(_PointerStorage.Top(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575374"></a>

## uLang::TSPtrArrayG::Last

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 344 · function

```
PointerType uLang::TSPtrArrayG::Last(int32_t IndexFromTheEnd=0) const
```

AST · строки 344–347

```
346 Возвращает PointerType(_PointerStorage.Last(IndexFromTheEnd), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575375"></a>

## uLang::TSPtrArrayG::Shrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 354 · function

```
void uLang::TSPtrArrayG::Shrink()
```

Передаёт управление _PointerStorage.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает _PointerStorage.Shrink()
```

<a id="sym-1575376"></a>

## uLang::TSPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 367 · function

```
bool uLang::TSPtrArrayG::Find(const ElementType * Item,int32_t & Index) const
```

AST · строки 367–370

```
369 Возвращает _PointerStorage.Find(const_cast<ElementType*>(Item), Index)
```

<a id="sym-1575377"></a>

## uLang::TSPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 371 · function

```
bool uLang::TSPtrArrayG::Find(const PointerType & Item,int32_t & Index) const
```

AST · строки 371–374

```
373 Возвращает Find(Item.Get(), Index)
```

<a id="sym-1575378"></a>

## uLang::TSPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 384 · function

```
int32_t uLang::TSPtrArrayG::Find(const ElementType * Item) const
```

AST · строки 384–387

```
386 Возвращает _PointerStorage.Find(const_cast<ElementType*>(Item))
```

<a id="sym-1575379"></a>

## uLang::TSPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 388 · function

```
int32_t uLang::TSPtrArrayG::Find(const PointerType & Item) const
```

AST · строки 388–391

```
390 Возвращает Find(Item.Get())
```

<a id="sym-1575380"></a>

## uLang::TSPtrArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 401 · function

```
bool uLang::TSPtrArrayG::FindLast(const PointerType & Item,int32_t & Index) const
```

AST · строки 401–404

```
403 Возвращает _PointerStorage.FindLast(Item.Get(), Index)
```

<a id="sym-1575381"></a>

## uLang::TSPtrArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 412 · function

```
int32_t uLang::TSPtrArrayG::FindLast(const PointerType & Item) const
```

AST · строки 412–415

```
414 Возвращает _PointerStorage.FindLast(Item.Get())
```

<a id="sym-1575382"></a>

## uLang::TSPtrArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 425 · function

```
int32_t uLang::TSPtrArrayG::FindLastByPredicate(Predicate Pred,int32_t Count) const
```

Возвращает результат _PointerStorage.FindLastByPredicate с аргументами Pred, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает _PointerStorage.FindLastByPredicate(Pred, Count)
```

<a id="sym-1575383"></a>

## uLang::TSPtrArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 437 · function

```
int32_t uLang::TSPtrArrayG::FindLastByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.FindLastByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает _PointerStorage.FindLastByPredicate(Pred)
```

<a id="sym-1575384"></a>

## uLang::TSPtrArrayG::IndexOfByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 450 · function

```
int32_t uLang::TSPtrArrayG::IndexOfByKey(const KeyType & Key) const
```

AST · строки 450–453

```
452 Возвращает _PointerStorage.IndexOfByPredicate([=](ElementType * Item) -> bool { return *Item == Key; })
```

<a id="sym-1575385"></a>

## uLang::TSPtrArrayG::IndexOfByKey::__anond780ea710102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 452 · function

```
bool uLang::TSPtrArrayG::IndexOfByKey::__anond780ea710102(ElementType * Item)
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — [=]
452 Возвращает *Item == Key
```

<a id="sym-1575386"></a>

## uLang::TSPtrArrayG::IndexOfByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 462 · function

```
int32_t uLang::TSPtrArrayG::IndexOfByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает _PointerStorage.IndexOfByPredicate(Pred)
```

<a id="sym-1575387"></a>

## uLang::TSPtrArrayG::FindByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 476 · function

```
TOptional<PointerType> uLang::TSPtrArrayG::FindByKey(const KeyType & Key) const
```

AST · строки 476–485

```
478 Объявляет — ElementType * const * Element = _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return *Item == Key; });
479 Если (Element)
481   Возвращает PointerType(*Element, _PointerStorage.GetRawAllocator())
484 Возвращает EResult::Unspecified
```

<a id="sym-1575388"></a>

## uLang::TSPtrArrayG::FindByKey::__anond780ea710202

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 478 · function

```
bool uLang::TSPtrArrayG::FindByKey::__anond780ea710202(ElementType * Item)
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [=]
478 Возвращает *Item == Key
```

<a id="sym-1575389"></a>

## uLang::TSPtrArrayG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 495 · function

```
TOptional<PointerType> uLang::TSPtrArrayG::FindByPredicate(Predicate Pred) const
```

AST · строки 495–504

```
497 Объявляет — ElementType * const * Element = _PointerStorage.FindByPredicate(Pred);
498 Если (Element)
500   Возвращает PointerType(*Element, _PointerStorage.GetRawAllocator())
503 Возвращает EResult::Unspecified
```

<a id="sym-1575390"></a>

## uLang::TSPtrArrayG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 512 · function

```
bool uLang::TSPtrArrayG::Contains(const PointerType & Pointer) const
```

AST · строки 512–515

```
514 Возвращает _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return Item == Pointer.Get(); }) != nullptr
```

<a id="sym-1575391"></a>

## uLang::TSPtrArrayG::Contains::__anond780ea710302

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 514 · function

```
bool uLang::TSPtrArrayG::Contains::__anond780ea710302(ElementType * Item)
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — [=]
514 Возвращает Item == Pointer.Get()
```

<a id="sym-1575392"></a>

## uLang::TSPtrArrayG::ContainsByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 524 · function

```
bool uLang::TSPtrArrayG::ContainsByKey(const ComparisonType & Key) const
```

AST · строки 524–527

```
526 Возвращает _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return *Item == Key; }) != nullptr
```

<a id="sym-1575393"></a>

## uLang::TSPtrArrayG::ContainsByKey::__anond780ea710402

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 526 · function

```
bool uLang::TSPtrArrayG::ContainsByKey::__anond780ea710402(ElementType * Item)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [=]
526 Возвращает *Item == Key
```

<a id="sym-1575394"></a>

## uLang::TSPtrArrayG::ContainsByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 537 · function

```
bool uLang::TSPtrArrayG::ContainsByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.ContainsByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает _PointerStorage.ContainsByPredicate(Pred)
```

<a id="sym-1575395"></a>

## uLang::TSPtrArrayG::InsertZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 554 · function

```
void uLang::TSPtrArrayG::InsertZeroed(int32_t Index,int32_t Count=1)
```

AST · строки 554–558

```
556 Вызывает _PointerStorage.InsertZeroed(Index, Count)
557 Вызывает EnableDereference()
```

<a id="sym-1575396"></a>

## uLang::TSPtrArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 567 · function

```
int32_t uLang::TSPtrArrayG::Insert(const TSPtrArrayG & Items,const int32_t InIndex)
```

AST · строки 567–573

```
569 Вызывает _PointerStorage.Insert(Items._PointerStorage, InIndex)
570 Вызывает ReferenceRange(InIndex, InIndex + Items.Num())
571 Вызывает EnableDereference()
572 Возвращает InIndex
```

<a id="sym-1575397"></a>

## uLang::TSPtrArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 582 · function

```
int32_t uLang::TSPtrArrayG::Insert(TSPtrArrayG && Items,const int32_t InIndex)
```

AST · строки 582–586

```
584 Вызывает EnableDereference()
585 Возвращает _PointerStorage.Insert(ForwardArg<PointerStorageType>(Items._PointerStorage), InIndex)
```

<a id="sym-1575398"></a>

## uLang::TSPtrArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 596 · function

```
int32_t uLang::TSPtrArrayG::Insert(const PointerType & Item,int32_t Index)
```

AST · строки 596–604

```
598 Если (Item)
600   Вызывает Item->Reference()
602 Вызывает EnableDereference()
603 Возвращает _PointerStorage.Insert(Item.Get(), Index)
```

<a id="sym-1575399"></a>

## uLang::TSPtrArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 615 · function

```
PointerType uLang::TSPtrArrayG::RemoveAt(int32_t Index)
```

AST · строки 615–625

```
617 Объявляет — PointerType RemovedItem(_PointerStorage[Index], _PointerStorage.GetRawAllocator());
618 Вызывает _PointerStorage.RemoveAt(Index)
619 Если (RemovedItem)
622   Вызывает RemovedItem->Dereference()
624 Возвращает uLang::Move(RemovedItem)
```

<a id="sym-1575400"></a>

## uLang::TSPtrArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 636 · function

```
void uLang::TSPtrArrayG::RemoveAt(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 636–640

```
638 Вызывает DereferenceRange(Index, Index + int32_t(Count))
639 Вызывает _PointerStorage.RemoveAt(Index, Count, bAllowShrinking)
```

<a id="sym-1575401"></a>

## uLang::TSPtrArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 654 · function

```
void uLang::TSPtrArrayG::RemoveAtSwap(int32_t Index)
```

AST · строки 654–658

```
656 Вызывает Dereference(Index)
657 Вызывает _PointerStorage.RemoveAtSwap(Index)
```

<a id="sym-1575402"></a>

## uLang::TSPtrArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 673 · function

```
void uLang::TSPtrArrayG::RemoveAtSwap(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 673–677

```
675 Вызывает DereferenceRange(Index, Index + int32_t(Count))
676 Вызывает _PointerStorage.RemoveAtSwap(Index, Count, bAllowShrinking)
```

<a id="sym-1575403"></a>

## uLang::TSPtrArrayG::ReplaceAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 687 · function

```
int32_t uLang::TSPtrArrayG::ReplaceAt(const PointerType & Item,int32_t Index)
```

AST · строки 687–697

```
689 Если (Item)
691   Вызывает Item->Reference()
693 Вызывает EnableDereference()
694 Вызывает Dereference(Index)
695 Записывает в _PointerStorage[Index] значение Item.Get()
696 Возвращает Index
```

<a id="sym-1575404"></a>

## uLang::TSPtrArrayG::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 705 · function

```
void uLang::TSPtrArrayG::Reset(int32_t NewSize=0)
```

AST · строки 705–709

```
707 Вызывает DereferenceAll()
708 Вызывает _PointerStorage.Reset(NewSize)
```

<a id="sym-1575405"></a>

## uLang::TSPtrArrayG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 716 · function

```
void uLang::TSPtrArrayG::Empty(int32_t Slack=0)
```

AST · строки 716–720

```
718 Вызывает DereferenceAll()
719 Вызывает _PointerStorage.Empty(Slack)
```

<a id="sym-1575406"></a>

## uLang::TSPtrArrayG::SetNumZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 727 · function

```
void uLang::TSPtrArrayG::SetNumZeroed(int32_t NewNum,bool bAllowShrinking=true)
```

AST · строки 727–734

```
729 Если (NewNum < Num())
731   Вызывает DereferenceRange(NewNum, Num())
733 Вызывает _PointerStorage.SetNumZeroed(NewNum, bAllowShrinking)
```

<a id="sym-1575407"></a>

## uLang::TSPtrArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 744 · function

```
void uLang::TSPtrArrayG::Append(TSPtrArrayG & Source)
```

AST · строки 744–749

```
746 Вызывает Source.ReferenceAll()
747 Вызывает _PointerStorage.Append(Source._PointerStorage)
748 Вызывает EnableDereference()
```

<a id="sym-1575408"></a>

## uLang::TSPtrArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 757 · function

```
void uLang::TSPtrArrayG::Append(TSPtrArrayG && Source)
```

AST · строки 757–761

```
759 Вызывает _PointerStorage.Append(ForwardArg<PointerStorageType>(Source._PointerStorage))
760 Вызывает EnableDereference()
```

<a id="sym-1575409"></a>

## uLang::TSPtrArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 771 · function

```
TSPtrArrayG & uLang::TSPtrArrayG::operator +=(TSPtrArrayG && Other)
```

Границы Ctags · строки 771–775

```
773 Вызывает Append(ForwardArg<TSPtrArrayG>(Other))
774 Возвращает *this
```

<a id="sym-1575410"></a>

## uLang::TSPtrArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 783 · function

```
TSPtrArrayG & uLang::TSPtrArrayG::operator +=(const TSPtrArrayG & Other)
```

Границы Ctags · строки 783–787

```
785 Вызывает Append(Other)
786 Возвращает *this
```

<a id="sym-1575411"></a>

## uLang::TSPtrArrayG::AddNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 796 · function

```
int32_t uLang::TSPtrArrayG::AddNew(CtorArgsType &&...CtorArgs)
```

AST · строки 796–802

```
798 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
799 Вызывает Item->Reference()
800 Вызывает EnableDereference()
801 Возвращает _PointerStorage.Emplace(Item)
```

<a id="sym-1575412"></a>

## uLang::TSPtrArrayG::InsertNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 811 · function

```
void uLang::TSPtrArrayG::InsertNew(int32_t Index,CtorArgsType &&...CtorArgs)
```

AST · строки 811–817

```
813 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
814 Вызывает Item->Reference()
815 Вызывает EnableDereference()
816 Вызывает _PointerStorage.EmplaceAt(Index, Item)
```

<a id="sym-1575413"></a>

## uLang::TSPtrArrayG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 828 · function

```
int32_t uLang::TSPtrArrayG::Add(const PointerType & Item)
```

AST · строки 828–836

```
830 Если (Item)
832   Вызывает Item->Reference()
834 Вызывает EnableDereference()
835 Возвращает _PointerStorage.Emplace(Item.Get())
```

<a id="sym-1575414"></a>

## uLang::TSPtrArrayG::AddZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 849 · function

```
int32_t uLang::TSPtrArrayG::AddZeroed()
```

AST · строки 849–853

```
851 Вызывает EnableDereference()
852 Возвращает _PointerStorage.AddZeroed()
```

<a id="sym-1575415"></a>

## uLang::TSPtrArrayG::AddUnique

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 862 · function

```
int32_t uLang::TSPtrArrayG::AddUnique(const PointerType & Item)
```

AST · строки 862–872

```
864 Объявляет — int32_t NumPrev = _PointerStorage.Num();
865 Объявляет — int32_t Index = _PointerStorage.AddUnique(Item.Get());
866 Если (Item && _PointerStorage.Num() > NumPrev)
868   Вызывает Item->Reference()
870 Вызывает EnableDereference()
871 Возвращает Index
```

<a id="sym-1575416"></a>

## uLang::TSPtrArrayG::Reserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 880 · function

```
void uLang::TSPtrArrayG::Reserve(int32_t Number)
```

Передаёт управление _PointerStorage.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 880–883

```
882 Вызывает _PointerStorage.Reserve(Number)
```

<a id="sym-1575417"></a>

## uLang::TSPtrArrayG::RemoveSingle

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 893 · function

```
int32_t uLang::TSPtrArrayG::RemoveSingle(const PointerType & Item)
```

AST · строки 893–901

```
895 Объявляет — int32_t Num = _PointerStorage.RemoveSingle(Item.Get());
896 Если (Num)
898   Вызывает ULANG_ENSUREF(!Item->Dereference(), "Item was passed in so there must be at least one reference left after this.")
900 Возвращает Num
```

<a id="sym-1575418"></a>

## uLang::TSPtrArrayG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 911 · function

```
int32_t uLang::TSPtrArrayG::Remove(const PointerType & Item)
```

AST · строки 911–919

```
913 Объявляет — int32_t Num = _PointerStorage.Remove(Item.Get());
914 Цикл — for (int32_t Count = Num; Count; --Count)
916   Вызывает ULANG_ENSUREF(!Item->Dereference(), "Item was passed in so there must be at least one reference left after this.")
918 Возвращает Num
```

<a id="sym-1575419"></a>

## uLang::TSPtrArrayG::RemoveAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 930 · function

```
int32_t uLang::TSPtrArrayG::RemoveAll(const Predicate & Pred)
```

AST · строки 930–942

```
932 Объявляет — const typename ElementAllocatorType::RawAllocatorType & RawAllocator = _PointerStorage.GetRawAllocator();
933 Возвращает _PointerStorage.RemoveAll([&](ElementType* Item) -> bool { bool RemoveIt = Pred(Item); if (RemoveIt && Item->Dereference()) { Item->~ElementType(); RawAllocator.Deallocate(Item); } return RemoveIt; })
```

<a id="sym-1575420"></a>

## uLang::TSPtrArrayG::RemoveAll::__anond780ea710502

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 933 · function

```
bool uLang::TSPtrArrayG::RemoveAll::__anond780ea710502(ElementType* Item)
```

Лямбда AST · строки 933–941

```
933 Захват лямбды — [&]
934 Объявляет — bool RemoveIt = Pred(Item);
935 Если (RemoveIt && Item->Dereference())
937   Вызывает Item->~ElementType()
938   Вызывает RawAllocator.Deallocate(Item)
940 Возвращает RemoveIt
```

<a id="sym-1575421"></a>

## uLang::TSPtrArrayG::RemoveAllSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 951 · function

```
void uLang::TSPtrArrayG::RemoveAllSwap(const Predicate & Pred,bool bAllowShrinking=true)
```

AST · строки 951–963

```
953 Объявляет — const typename ElementAllocatorType::RawAllocatorType & RawAllocator = _PointerStorage.GetRawAllocator();
954 Возвращает _PointerStorage.RemoveAllSwap([&](ElementType* Item) -> bool { bool RemoveIt = Pred(Item); if (RemoveIt && Item->Dereference()) { Item->~ElementType(); RawAllocator.Deallocate(Item); } return RemoveIt; })
```

<a id="sym-1575422"></a>

## uLang::TSPtrArrayG::RemoveAllSwap::__anond780ea710602

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 954 · function

```
bool uLang::TSPtrArrayG::RemoveAllSwap::__anond780ea710602(ElementType* Item)
```

Лямбда AST · строки 954–962

```
954 Захват лямбды — [&]
955 Объявляет — bool RemoveIt = Pred(Item);
956 Если (RemoveIt && Item->Dereference())
958   Вызывает Item->~ElementType()
959   Вызывает RawAllocator.Deallocate(Item)
961 Возвращает RemoveIt
```

<a id="sym-1575423"></a>

## uLang::TSPtrArrayG::RemoveSingleSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 974 · function

```
int32_t uLang::TSPtrArrayG::RemoveSingleSwap(const PointerType & Item,bool bAllowShrinking=true)
```

AST · строки 974–982

```
976 Объявляет — int32_t Num = _PointerStorage.RemoveSingleSwap(Item.Get());
977 Если (Num)
979   Вызывает ULANG_ENSUREF(!Item->Dereference(), "Item was passed in so there must be at least one reference left after this.")
981 Возвращает Num
```

<a id="sym-1575424"></a>

## uLang::TSPtrArrayG::RemoveSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 994 · function

```
int32_t uLang::TSPtrArrayG::RemoveSwap(const PointerType & Item)
```

AST · строки 994–1002

```
996 Объявляет — int32_t Num = _PointerStorage.RemoveSwap(Item.Get());
997 Цикл — for (int32_t Count = Num; Count; --Count)
999   Вызывает ULANG_ENSUREF(!Item->Dereference(), "Item was passed in so there must be at least one reference left after this.")
1001 Возвращает Num
```

<a id="sym-1575425"></a>

## uLang::TSPtrArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1007 · function

```
void uLang::TSPtrArrayG::Sort()
```

AST · строки 1007–1010

```
1009 Вызывает Algo::Sort( _PointerStorage, TDereferenceWrapper<TLess<ElementType>>( TLess<ElementType>() ) )
```

<a id="sym-1575426"></a>

## uLang::TSPtrArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1018 · function

```
void uLang::TSPtrArrayG::Sort(const PredicateType & Predicate)
```

Передаёт управление Algo::Sort с аргументами  _PointerStorage, Predicate . Сам вызов записан как отдельная инструкция.

AST · строки 1018–1021

```
1020 Вызывает Algo::Sort( _PointerStorage, Predicate )
```

<a id="sym-1575427"></a>

## uLang::TSPtrArrayG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1028 · function

```
requires ((std::is_convertible_v<OtherElementType *,ElementType * >||std::is_convertible_v<ElementType *,OtherElementType * >)&& (AllowNull==OtherAllowNull||OtherAllowNull))TSPtrArrayG<OtherElementType,OtherAllowNull,ElementAllocatorType,RawAllocatorArgsType...> & uLang::TSPtrArrayG::As()
```

Границы Ctags · строки 1028–1028

```
1028 Возвращает *reinterpret_cast<TSPtrArrayG<OtherElementType, OtherAllowNull, ElementAllocatorType, RawAllocatorArgsType...> *>(this)
```

<a id="sym-1575428"></a>

## uLang::TSPtrArrayG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1031 · function

```
requires ((std::is_convertible_v<OtherElementType *,ElementType * >||std::is_convertible_v<ElementType *,OtherElementType * >)&& (AllowNull==OtherAllowNull||OtherAllowNull))const TSPtrArrayG<OtherElementType,OtherAllowNull,ElementAllocatorType,RawAllocatorArgsType...> & uLang::TSPtrArrayG::As() const
```

Границы Ctags · строки 1031–1031

```
1031 Возвращает *reinterpret_cast<const TSPtrArrayG<OtherElementType, OtherAllowNull, ElementAllocatorType, RawAllocatorArgsType...> *>(this)
```

<a id="sym-1575429"></a>

## uLang::TSPtrArrayG::Iterator::Iterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1042 · function

```
uLang::TSPtrArrayG::Iterator::Iterator()
```

AST · строки 1042–1042

```
1042 Инициализирует — : _Item(nullptr)
1042 Пустое тело функции.
```

<a id="sym-1575430"></a>

## uLang::TSPtrArrayG::Iterator::Iterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1043 · function

```
uLang::TSPtrArrayG::Iterator::Iterator(ElementType * const * Item,const typename InElementAllocatorType::RawAllocatorType & Allocator)
```

AST · строки 1043–1043

```
1043 Инициализирует — : _Item(Item)
1043 Записывает в Ptr()._Allocator значение Allocator
```

<a id="sym-1575431"></a>

## uLang::TSPtrArrayG::Iterator::~Iterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1044 · prototype

```
uLang::TSPtrArrayG::Iterator::~Iterator()
```

Явное объявление · строки 1044–1044

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575432"></a>

## uLang::TSPtrArrayG::Iterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1045 · function

```
const PointerType & uLang::TSPtrArrayG::Iterator::operator *() const
```

Границы Ctags · строки 1045–1045

```
1045 Вызывает ULANG_ASSERT(_Item)
1045 Записывает в Ptr()._Object значение *_Item
1045 Вызывает Ptr().EnableRelease()
1045 Возвращает Ptr()
```

<a id="sym-1575433"></a>

## uLang::TSPtrArrayG::Iterator::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1046 · function

```
const ElementType * uLang::TSPtrArrayG::Iterator::operator ->() const
```

AST · строки 1046–1046

```
1046 Вызывает ULANG_ASSERT(_Item)
1046 Возвращает *_Item
```

<a id="sym-1575434"></a>

## uLang::TSPtrArrayG::Iterator::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1047 · function

```
bool uLang::TSPtrArrayG::Iterator::operator ==(const Iterator & Other) const
```

Результат определяет оператор == для левого операнда _Item и правого операнда Other._Item.

AST · строки 1047–1047

```
1047 Возвращает _Item == Other._Item
```

<a id="sym-1575435"></a>

## uLang::TSPtrArrayG::Iterator::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1048 · function

```
bool uLang::TSPtrArrayG::Iterator::operator !=(const Iterator & Other) const
```

Результат определяет оператор != для левого операнда _Item и правого операнда Other._Item.

AST · строки 1048–1048

```
1048 Возвращает _Item != Other._Item
```

<a id="sym-1575436"></a>

## uLang::TSPtrArrayG::Iterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1049 · function

```
Iterator & uLang::TSPtrArrayG::Iterator::operator ++()
```

Границы Ctags · строки 1049–1049

```
1049 Операция — ++_Item
1049 Возвращает *this
```

<a id="sym-1575437"></a>

## uLang::TSPtrArrayG::Iterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1050 · function

```
Iterator uLang::TSPtrArrayG::Iterator::operator ++(int)
```

AST · строки 1050–1050

```
1050 Объявляет — Iterator Temp = *this;
1050 Операция — ++*this
1050 Возвращает Temp
```

<a id="sym-1575438"></a>

## uLang::TSPtrArrayG::Iterator::operator --

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1051 · function

```
Iterator & uLang::TSPtrArrayG::Iterator::operator --()
```

Границы Ctags · строки 1051–1051

```
1051 Операция — --_Item
1051 Возвращает *this
```

<a id="sym-1575439"></a>

## uLang::TSPtrArrayG::Iterator::operator --

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1052 · function

```
Iterator uLang::TSPtrArrayG::Iterator::operator --(int)
```

AST · строки 1052–1052

```
1052 Объявляет — Iterator Temp = *this;
1052 Операция — --*this
1052 Возвращает Temp
```

<a id="sym-1575440"></a>

## uLang::TSPtrArrayG::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1053 · function

```
Iterator uLang::TSPtrArrayG::operator +(const Iterator & Left,int32_t Right)
```

AST · строки 1053–1053

```
1053 Объявляет — Iterator Temp = Left;
1053 Обновляет Temp._Item операцией += с Right
1053 Возвращает Temp
```

<a id="sym-1575441"></a>

## uLang::TSPtrArrayG::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1054 · function

```
Iterator uLang::TSPtrArrayG::operator +(int32_t Left,const Iterator & Right)
```

AST · строки 1054–1054

```
1054 Объявляет — Iterator Temp = Right;
1054 Обновляет Temp._Item операцией += с Left
1054 Возвращает Temp
```

<a id="sym-1575442"></a>

## uLang::TSPtrArrayG::operator -

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1055 · function

```
int32_t uLang::TSPtrArrayG::operator -(const Iterator & Left,const Iterator & Right)
```

AST · строки 1055–1055

```
1055 Возвращает static_cast<int32_t>(Left._Item - Right._Item)
```

<a id="sym-1575443"></a>

## uLang::TSPtrArrayG::Iterator::Ptr

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1058 · function

```
PointerType & uLang::TSPtrArrayG::Iterator::Ptr() const
```

Границы Ctags · строки 1058–1058

```
1058 Возвращает *(PointerType*)&_DummyPtr
```

<a id="sym-1575444"></a>

## uLang::TSPtrArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1064 · function

```
Iterator uLang::TSPtrArrayG::begin()
```

AST · строки 1064–1064

```
1064 Возвращает Iterator(_PointerStorage.begin(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575445"></a>

## uLang::TSPtrArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1065 · function

```
Iterator uLang::TSPtrArrayG::begin() const
```

AST · строки 1065–1065

```
1065 Возвращает Iterator(_PointerStorage.begin(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575446"></a>

## uLang::TSPtrArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1066 · function

```
Iterator uLang::TSPtrArrayG::end()
```

AST · строки 1066–1066

```
1066 Возвращает Iterator(_PointerStorage.end(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575447"></a>

## uLang::TSPtrArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1067 · function

```
Iterator uLang::TSPtrArrayG::end() const
```

AST · строки 1067–1067

```
1067 Возвращает Iterator(_PointerStorage.end(), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575448"></a>

## uLang::TSPtrArrayG::EnableDereference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1072 · function

```
void uLang::TSPtrArrayG::EnableDereference()
```

AST · строки 1072–1083

```
1074 Записывает в _DereferenceFunc значение [](ElementType * Item, const typename ElementAllocatorType::RawAllocatorType & Allocator) { if (Item && Item->Dereference()) { // No references left: Delete the element Item->~ElementType(); Allocator.Deallocate(Item); } }
```

<a id="sym-1575449"></a>

## uLang::TSPtrArrayG::EnableDereference::__anond780ea710702

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1075 · function

```
uLang::TSPtrArrayG::EnableDereference::__anond780ea710702(ElementType * Item, const typename ElementAllocatorType::RawAllocatorType & Allocator)
```

Лямбда AST · строки 1075–1082

```
1074 Захват лямбды — []
1076 Если (Item && Item->Dereference())
1079   Вызывает Item->~ElementType()
1080   Вызывает Allocator.Deallocate(Item)
```

<a id="sym-1575450"></a>

## uLang::TSPtrArrayG::Dereference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1086 · function

```
void uLang::TSPtrArrayG::Dereference(int32_t Index)
```

AST · строки 1086–1090

```
1089 Вызывает (*_DereferenceFunc)(_PointerStorage[Index], _PointerStorage.GetRawAllocator())
```

<a id="sym-1575451"></a>

## uLang::TSPtrArrayG::ReferenceRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1093 · function

```
void uLang::TSPtrArrayG::ReferenceRange(int32_t BeginIndex,int32_t EndIndex)
```

AST · строки 1093–1103

```
1095 Цикл — for (int32_t Index = BeginIndex; Index < EndIndex; ++Index)
1097   Объявляет — ElementType * Item = _PointerStorage[Index];
1098   Если (Item)
1100     Вызывает Item->Reference()
```

<a id="sym-1575452"></a>

## uLang::TSPtrArrayG::DereferenceRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1106 · function

```
void uLang::TSPtrArrayG::DereferenceRange(int32_t BeginIndex,int32_t EndIndex)
```

AST · строки 1106–1112

```
1108 Цикл — for (int32_t Index = BeginIndex; Index < EndIndex; ++Index)
1110   Вызывает Dereference(Index)
```

<a id="sym-1575453"></a>

## uLang::TSPtrArrayG::ReferenceAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1115 · function

```
void uLang::TSPtrArrayG::ReferenceAll()
```

AST · строки 1115–1118

```
1117 Вызывает ReferenceRange(0, _PointerStorage.Num())
```

<a id="sym-1575454"></a>

## uLang::TSPtrArrayG::DereferenceAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerArray.h, строка 1121 · function

```
void uLang::TSPtrArrayG::DereferenceAll()
```

AST · строки 1121–1124

```
1123 Вызывает DereferenceRange(0, _PointerStorage.Num())
```

<a id="sym-1575455"></a>

## uLang::TSPtrSetG::TSPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 37 · function

```
uLang::TSPtrSetG::TSPtrSetG(RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 37–39

```
38 Инициализирует — : Super(uLang::ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
39 Пустое тело функции.
```

<a id="sym-1575456"></a>

## uLang::TSPtrSetG::TSPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 46 · function

```
uLang::TSPtrSetG::TSPtrSetG(const TSPtrSetG & Other)
```

AST · строки 46–49

```
47 Инициализирует — : Super(Other)
48 Пустое тело функции.
```

<a id="sym-1575457"></a>

## uLang::TSPtrSetG::TSPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 58 · function

```
uLang::TSPtrSetG::TSPtrSetG(const TSPtrSetG & Other,int32_t ExtraSlack)
```

AST · строки 58–61

```
59 Инициализирует — : Super(Other, ExtraSlack)
60 Пустое тело функции.
```

<a id="sym-1575458"></a>

## uLang::TSPtrSetG::TSPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 68 · function

```
uLang::TSPtrSetG::TSPtrSetG(TSPtrSetG && Other)
```

AST · строки 68–71

```
69 Инициализирует — : Super(ForwardArg<Super>(Other))
70 Пустое тело функции.
```

<a id="sym-1575459"></a>

## uLang::TSPtrSetG::TSPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 80 · function

```
uLang::TSPtrSetG::TSPtrSetG(TSPtrSetG && Other,int32_t ExtraSlack)
```

AST · строки 80–83

```
81 Инициализирует — : Super(ForwardArg<Super>(Other), ExtraSlack)
82 Пустое тело функции.
```

<a id="sym-1575460"></a>

## uLang::TSPtrSetG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 88 · function

```
TSPtrSetG & uLang::TSPtrSetG::operator =(const TSPtrSetG & Other)
```

Границы Ctags · строки 88–88

```
88 Вызывает Super::operator=(Other)
88 Возвращает *this
```

<a id="sym-1575461"></a>

## uLang::TSPtrSetG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 89 · function

```
TSPtrSetG & uLang::TSPtrSetG::operator =(TSPtrSetG && Other)
```

Границы Ctags · строки 89–89

```
89 Вызывает Super::operator=(Move(Other))
89 Возвращает *this
```

<a id="sym-1575462"></a>

## uLang::TSPtrSetG::IndexOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 118 · function

```
int32_t uLang::TSPtrSetG::IndexOf(const KeyType & Key) const
```

AST · строки 118–122

```
120 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
121 Возвращает (UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key) ? UpperBound : IndexNone
```

<a id="sym-1575463"></a>

## uLang::TSPtrSetG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 132 · function

```
TOptional<PointerType> uLang::TSPtrSetG::Find(const KeyType & Key) const
```

AST · строки 132–144

```
134 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
135 Если (UpperBound < Num())
137   Объявляет — ElementType* Item = _PointerStorage[UpperBound];
138   Если (KeyType(*Item) == Key)
140     Возвращает PointerType(Item, _PointerStorage.GetRawAllocator())
143 Возвращает TOptional<PointerType>()
```

<a id="sym-1575464"></a>

## uLang::TSPtrSetG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 152 · function

```
bool uLang::TSPtrSetG::Contains(const KeyType & Key) const
```

AST · строки 152–156

```
154 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
155 Возвращает UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key
```

<a id="sym-1575465"></a>

## uLang::TSPtrSetG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 166 · function

```
void uLang::TSPtrSetG::Append(const TSPtrSetG & Other)
```

AST · строки 166–171

```
168 Вызывает Other.ReferenceAll()
169 Вызывает Merge(_PointerStorage, Other._PointerStorage)
170 Вызывает EnableDereference()
```

<a id="sym-1575466"></a>

## uLang::TSPtrSetG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 179 · function

```
void uLang::TSPtrSetG::Append(TSPtrSetG && Other)
```

AST · строки 179–184

```
181 Вызывает Merge(_PointerStorage, Other._PointerStorage)
182 Вызывает Other.Empty()
183 Вызывает EnableDereference()
```

<a id="sym-1575467"></a>

## uLang::TSPtrSetG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 194 · function

```
TSPtrSetG & uLang::TSPtrSetG::operator +=(TSPtrSetG && Other)
```

Границы Ctags · строки 194–198

```
196 Вызывает Append(ForwardArg<TSPtrSetG>(Other))
197 Возвращает *this
```

<a id="sym-1575468"></a>

## uLang::TSPtrSetG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 206 · function

```
TSPtrSetG & uLang::TSPtrSetG::operator +=(const TSPtrSetG & Other)
```

Границы Ctags · строки 206–210

```
208 Вызывает Append(Other)
209 Возвращает *this
```

<a id="sym-1575469"></a>

## uLang::TSPtrSetG::AddNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 219 · function

```
int32_t uLang::TSPtrSetG::AddNew(CtorArgsType &&...CtorArgs)
```

AST · строки 219–228

```
221 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
222 Вызывает Item->Reference()
223 Вызывает EnableDereference()
224 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, *Item);
225 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != KeyType(*Item), "Tried to add duplicate item!")
226 Вызывает _PointerStorage.EmplaceAt(UpperBound, Item)
227 Возвращает UpperBound
```

<a id="sym-1575470"></a>

## uLang::TSPtrSetG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 239 · function

```
int32_t uLang::TSPtrSetG::Add(const PointerType & Item)
```

AST · строки 239–244

```
241 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, *Item);
242 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != KeyType(*Item), "Tried to add duplicate item!")
243 Возвращает Super::Insert(Item, UpperBound)
```

<a id="sym-1575471"></a>

## uLang::TSPtrSetG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/SharedPointerSet.h, строка 254 · function

```
int32_t uLang::TSPtrSetG::Remove(const KeyType & Key)
```

AST · строки 254–265

```
256 Объявляет — int32_t Count = 0;
257 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
258 Если (UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key)
260   Вызывает Super::RemoveAt(UpperBound)
261   Операция — ++Count
263 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != Key, "Matching item still present after Remove()!")
264 Возвращает Count
```

<a id="sym-1575472"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 20 · function

```
uLang::TUPtrG::TUPtrG(NullPtrType NullPtr=nullptr)
```

AST · строки 20–20

```
20 Инициализирует — : _Object(nullptr), _Allocator(DefaultInit)
20 Операция — static_assert(AllowNull, "Cannot default construct a unique reference, as it is not allowed to be null.");
```

<a id="sym-1575473"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 21 · function

```
uLang::TUPtrG::TUPtrG(TUPtrG && Other)
```

AST · строки 21–21

```
21 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
21 Записывает в Other._Object значение nullptr
```

<a id="sym-1575474"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 24 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * > && (AllowNull||!OtherAllowNull)) uLang::TUPtrG::TUPtrG(TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

AST · строки 24–24

```
24 Инициализирует — : _Object(Other._Object), _Allocator(Other._Allocator)
24 Записывает в Other._Object значение nullptr
```

<a id="sym-1575475"></a>

## uLang::TUPtrG::~TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 25 · function

```
uLang::TUPtrG::~TUPtrG()
```

AST · строки 25–25

```
25 Если (_Object)
25   Вызывает Release()
```

<a id="sym-1575476"></a>

## uLang::TUPtrG::SetNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 28 · function

```
TUPtrG & uLang::TUPtrG::SetNew(CtorArgsType &&...CtorArgs)
```

Границы Ctags · строки 28–28

```
28 Если (_Object)
28   Вызывает Release()
28 Записывает в _Object значение new(_Allocator) ObjectType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...)
28 Возвращает *this
```

<a id="sym-1575477"></a>

## uLang::TUPtrG::New

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 30 · function

```
TUPtrG uLang::TUPtrG::New(AllocatorArgsType &&...AllocatorArgs,CtorArgsType &&...CtorArgs)
```

AST · строки 30–30

```
30 Объявляет — AllocatorType Allocator(AllocatorArgs...);
30 Объявляет — ObjectType * Object = new(Allocator) ObjectType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
30 Возвращает TUPtrG(Object, uLang::Move(Allocator))
```

<a id="sym-1575478"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 34 · prototype

```
uLang::TUPtrG::TUPtrG(const TUPtrG &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575479"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 35 · prototype

```
uLang::TUPtrG::TUPtrG(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575480"></a>

## uLang::TUPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 36 · prototype

```
TUPtrG & uLang::TUPtrG::operator =(const TUPtrG &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575481"></a>

## uLang::TUPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 37 · prototype

```
TUPtrG & uLang::TUPtrG::operator =(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575482"></a>

## uLang::TUPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 41 · function

```
TUPtrG & uLang::TUPtrG::operator =(NullPtrType)
```

Границы Ctags · строки 41–41

```
41 Вызывает Reset()
41 Возвращает *this
```

<a id="sym-1575483"></a>

## uLang::TUPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 42 · function

```
TUPtrG & uLang::TUPtrG::operator =(TUPtrG && Other)
```

Границы Ctags · строки 42–42

```
42 Возвращает AssignMove(ForwardArg<TUPtrG>(Other))
```

<a id="sym-1575484"></a>

## uLang::TUPtrG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 45 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * > && (AllowNull||!OtherAllowNull))TUPtrG & uLang::TUPtrG::operator =(TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

Границы Ctags · строки 45–45

```
45 Возвращает AssignMove(ForwardArg<TUPtrG<OtherObjectType, OtherAllowNull, AllocatorType, AllocatorArgsType...>>(Other))
```

<a id="sym-1575485"></a>

## uLang::TUPtrG::operator ObjectType*

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 49 · function

```
uLang::TUPtrG::operator ObjectType*() const
```

Границы Ctags · строки 49–49

```
49 Возвращает _Object
```

<a id="sym-1575486"></a>

## uLang::TUPtrG::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 50 · function

```
ObjectType & uLang::TUPtrG::operator *() const
```

Границы Ctags · строки 50–50

```
50 Возвращает *_Object
```

<a id="sym-1575487"></a>

## uLang::TUPtrG::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 51 · function

```
ObjectType * uLang::TUPtrG::operator ->() const
```

AST · строки 51–51

```
51 Возвращает _Object
```

<a id="sym-1575488"></a>

## uLang::TUPtrG::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 52 · function

```
ObjectType * uLang::TUPtrG::Get() const
```

AST · строки 52–52

```
52 Возвращает _Object
```

<a id="sym-1575489"></a>

## uLang::TUPtrG::GetAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 53 · function

```
const AllocatorType & uLang::TUPtrG::GetAllocator() const
```

Границы Ctags · строки 53–53

```
53 Возвращает _Allocator
```

<a id="sym-1575490"></a>

## uLang::TUPtrG::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 54 · function

```
void uLang::TUPtrG::Reset()
```

AST · строки 54–54

```
54 Если (_Object)
54   Вызывает Release()
54   Записывает в _Object значение nullptr
```

<a id="sym-1575491"></a>

## uLang::TUPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 56 · function

```
TUPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> & uLang::TUPtrG::AsRef()
```

Границы Ctags · строки 56–61

```
58 Операция — static_assert(AllowNull, "Unnecessary conversion!");
59 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
60 Возвращает reinterpret_cast<TUPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1575492"></a>

## uLang::TUPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 62 · function

```
const TUPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> && uLang::TUPtrG::AsRef()
```

Границы Ctags · строки 62–67

```
64 Операция — static_assert(AllowNull, "Unnecessary conversion!");
65 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
66 Возвращает reinterpret_cast<const TUPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...>&&>(*this)
```

<a id="sym-1575493"></a>

## uLang::TUPtrG::AsRef

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 68 · function

```
const TUPtrG<ObjectType,false,AllocatorType,AllocatorArgsType...> & uLang::TUPtrG::AsRef() const
```

Границы Ctags · строки 68–73

```
70 Операция — static_assert(AllowNull, "Unnecessary conversion!");
71 Вызывает ULANG_ASSERTF(_Object, "Converting null pointer to reference!")
72 Возвращает reinterpret_cast<const TUPtrG<ObjectType, false, AllocatorType, AllocatorArgsType...>&>(*this)
```

<a id="sym-1575494"></a>

## uLang::TUPtrG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 76 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >||std::is_convertible_v<ObjectType *,OtherObjectType * >)TUPtrG<OtherObjectType,AllowNull,AllocatorType,AllocatorArgsType...> & uLang::TUPtrG::As()
```

Границы Ctags · строки 76–76

```
76 Возвращает *reinterpret_cast<TUPtrG<OtherObjectType, AllowNull, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575495"></a>

## uLang::TUPtrG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 79 · function

```
requires (std::is_convertible_v<OtherObjectType *,ObjectType * >||std::is_convertible_v<ObjectType *,OtherObjectType * >)const TUPtrG<OtherObjectType,AllowNull,AllocatorType,AllocatorArgsType...> & uLang::TUPtrG::As() const
```

Границы Ctags · строки 79–79

```
79 Возвращает *reinterpret_cast<const TUPtrG<OtherObjectType, AllowNull, AllocatorType, AllocatorArgsType...> *>(this)
```

<a id="sym-1575496"></a>

## uLang::TUPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 83 · function

```
bool uLang::TUPtrG::operator ==(NullPtrType) const
```

Возвращает результат применения оператора ! к _Object.

AST · строки 83–83

```
83 Возвращает !_Object
```

<a id="sym-1575497"></a>

## uLang::TUPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 84 · function

```
bool uLang::TUPtrG::operator ==(const TUPtrG & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 84–84

```
84 Возвращает _Object == Other._Object
```

<a id="sym-1575498"></a>

## uLang::TUPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 86 · function

```
bool uLang::TUPtrG::operator ==(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Other._Object.

AST · строки 86–86

```
86 Возвращает _Object == Other._Object
```

<a id="sym-1575499"></a>

## uLang::TUPtrG::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 88 · function

```
bool uLang::TUPtrG::operator ==(OtherObjectType * Object) const
```

Результат определяет оператор == для левого операнда _Object и правого операнда Object.

AST · строки 88–88

```
88 Возвращает _Object == Object
```

<a id="sym-1575500"></a>

## uLang::TUPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 89 · function

```
bool uLang::TUPtrG::operator !=(const TUPtrG & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 89–89

```
89 Возвращает _Object != Other._Object
```

<a id="sym-1575501"></a>

## uLang::TUPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 91 · function

```
bool uLang::TUPtrG::operator !=(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Other._Object.

AST · строки 91–91

```
91 Возвращает _Object != Other._Object
```

<a id="sym-1575502"></a>

## uLang::TUPtrG::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 93 · function

```
bool uLang::TUPtrG::operator !=(OtherObjectType * Object) const
```

Результат определяет оператор != для левого операнда _Object и правого операнда Object.

AST · строки 93–93

```
93 Возвращает _Object != Object
```

<a id="sym-1575503"></a>

## uLang::TUPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 94 · function

```
bool uLang::TUPtrG::operator <(const TUPtrG & Other) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Other._Object.

AST · строки 94–94

```
94 Возвращает _Object < Other._Object
```

<a id="sym-1575504"></a>

## uLang::TUPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 96 · function

```
bool uLang::TUPtrG::operator <(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Other._Object.

AST · строки 96–96

```
96 Возвращает _Object < Other._Object
```

<a id="sym-1575505"></a>

## uLang::TUPtrG::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 98 · function

```
bool uLang::TUPtrG::operator <(OtherObjectType * Object) const
```

Результат определяет оператор < для левого операнда _Object и правого операнда Object.

AST · строки 98–98

```
98 Возвращает _Object < Object
```

<a id="sym-1575506"></a>

## uLang::TUPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 99 · function

```
bool uLang::TUPtrG::operator >(const TUPtrG & Other) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Other._Object.

AST · строки 99–99

```
99 Возвращает _Object > Other._Object
```

<a id="sym-1575507"></a>

## uLang::TUPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 101 · function

```
bool uLang::TUPtrG::operator >(const TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> & Other) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Other._Object.

AST · строки 101–101

```
101 Возвращает _Object > Other._Object
```

<a id="sym-1575508"></a>

## uLang::TUPtrG::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 103 · function

```
bool uLang::TUPtrG::operator >(OtherObjectType * Object) const
```

Результат определяет оператор > для левого операнда _Object и правого операнда Object.

AST · строки 103–103

```
103 Возвращает _Object > Object
```

<a id="sym-1575509"></a>

## uLang::TUPtrG::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 107 · function

```
uLang::TUPtrG::operator bool()
```

Границы Ctags · строки 107–107

```
107 Возвращает (_Object != nullptr)
```

<a id="sym-1575510"></a>

## uLang::TUPtrG::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 108 · function

```
uLang::TUPtrG::operator bool() const
```

Границы Ctags · строки 108–108

```
108 Возвращает (_Object != nullptr)
```

<a id="sym-1575511"></a>

## uLang::TUPtrG::operator !

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 109 · function

```
bool uLang::TUPtrG::operator !() const
```

AST · строки 109–109

```
109 Возвращает (_Object == nullptr)
```

<a id="sym-1575512"></a>

## uLang::TUPtrG::IsValid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 110 · function

```
bool uLang::TUPtrG::IsValid() const
```

AST · строки 110–110

```
110 Возвращает (_Object != nullptr)
```

<a id="sym-1575513"></a>

## uLang::TUPtrG::TUPtrG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 116 · function

```
uLang::TUPtrG::TUPtrG(ObjectType * Object,const AllocatorType & Allocator)
```

AST · строки 116–120

```
117 Инициализирует — : _Object(Object) , _Allocator(Allocator)
119 Пустое тело функции.
```

<a id="sym-1575514"></a>

## uLang::TUPtrG::AssignMove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 123 · function

```
TUPtrG & uLang::TUPtrG::AssignMove(TUPtrG<OtherObjectType,OtherAllowNull,AllocatorType,AllocatorArgsType...> && Other)
```

Границы Ctags · строки 123–135

```
125 Если (_Object)
127   Вызывает Release()
130 Записывает в _Object значение Other._Object
131 Записывает в _Allocator значение Other._Allocator
132 Записывает в Other._Object значение nullptr
134 Возвращает *this
```

<a id="sym-1575515"></a>

## uLang::TUPtrG::Release

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointer.h, строка 138 · function

```
void uLang::TUPtrG::Release()
```

AST · строки 138–142

```
140 Вызывает _Object->~ObjectType()
141 Вызывает _Allocator.Deallocate(_Object)
```

<a id="sym-1575516"></a>

## uLang::TUPtrArrayG::TUPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 30 · function

```
uLang::TUPtrArrayG::TUPtrArrayG(RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 30–32

```
31 Инициализирует — : _PointerStorage(uLang::ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
32 Пустое тело функции.
```

<a id="sym-1575517"></a>

## uLang::TUPtrArrayG::TUPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 39 · function

```
uLang::TUPtrArrayG::TUPtrArrayG(TUPtrArrayG && Other)
```

AST · строки 39–42

```
40 Инициализирует — : _PointerStorage(ForwardArg<PointerStorageType>(Other._PointerStorage))
41 Пустое тело функции.
```

<a id="sym-1575518"></a>

## uLang::TUPtrArrayG::TUPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 51 · function

```
uLang::TUPtrArrayG::TUPtrArrayG(TUPtrArrayG && Other,int32_t ExtraSlack)
```

AST · строки 51–54

```
52 Инициализирует — : _PointerStorage(ForwardArg<PointerStorageType>(Other._PointerStorage), ExtraSlack)
53 Пустое тело функции.
```

<a id="sym-1575519"></a>

## uLang::TUPtrArrayG::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 61 · function

```
TUPtrArrayG & uLang::TUPtrArrayG::operator =(TUPtrArrayG && Other)
```

Границы Ctags · строки 61–69

```
63 Если (this != &Other)
65   Вызывает DeleteAll()
66   Записывает в _PointerStorage значение ForwardArg<PointerStorageType>(Other._PointerStorage)
68 Возвращает *this
```

<a id="sym-1575520"></a>

## uLang::TUPtrArrayG::~TUPtrArrayG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 72 · function

```
uLang::TUPtrArrayG::~TUPtrArrayG()
```

Передаёт управление DeleteAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает DeleteAll()
```

<a id="sym-1575521"></a>

## uLang::TUPtrArrayG::GetSlack

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 82 · function

```
int32_t uLang::TUPtrArrayG::GetSlack() const
```

Возвращает результат _PointerStorage.GetSlack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает _PointerStorage.GetSlack()
```

<a id="sym-1575522"></a>

## uLang::TUPtrArrayG::IsValidIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 93 · function

```
bool uLang::TUPtrArrayG::IsValidIndex(int32_t Index) const
```

Возвращает результат _PointerStorage.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает _PointerStorage.IsValidIndex(Index)
```

<a id="sym-1575523"></a>

## uLang::TUPtrArrayG::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 104 · function

```
int32_t uLang::TUPtrArrayG::Num() const
```

Возвращает результат _PointerStorage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает _PointerStorage.Num()
```

<a id="sym-1575524"></a>

## uLang::TUPtrArrayG::Max

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 115 · function

```
int32_t uLang::TUPtrArrayG::Max() const
```

Возвращает результат _PointerStorage.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает _PointerStorage.Max()
```

<a id="sym-1575525"></a>

## uLang::TUPtrArrayG::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 126 · function

```
bool uLang::TUPtrArrayG::IsEmpty() const
```

Возвращает результат _PointerStorage.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает _PointerStorage.IsEmpty()
```

<a id="sym-1575526"></a>

## uLang::TUPtrArrayG::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 137 · function

```
bool uLang::TUPtrArrayG::IsFilled() const
```

Возвращает результат _PointerStorage.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает _PointerStorage.IsFilled()
```

<a id="sym-1575527"></a>

## uLang::TUPtrArrayG::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 145 · function

```
ElementType * uLang::TUPtrArrayG::operator [](int32_t Index) const
```

Возвращает результат индексирования _PointerStorage значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа _PointerStorage.

AST · строки 145–148

```
147 Возвращает _PointerStorage[Index]
```

<a id="sym-1575528"></a>

## uLang::TUPtrArrayG::Pop

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 156 · function

```
PointerType uLang::TUPtrArrayG::Pop(bool bAllowShrinking=true)
```

AST · строки 156–159

```
158 Возвращает PointerType(_PointerStorage.Pop(bAllowShrinking), _PointerStorage.GetRawAllocator())
```

<a id="sym-1575529"></a>

## uLang::TUPtrArrayG::Push

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 166 · function

```
void uLang::TUPtrArrayG::Push(PointerType && Item)
```

AST · строки 166–171

```
168 Вызывает ULANG_ASSERTF(_PointerStorage.GetRawAllocator() == Item.GetAllocator(), "Allocators must be compatible.")
169 Вызывает _PointerStorage.Push(Item.Get())
170 Записывает в Item._Object значение nullptr
```

<a id="sym-1575530"></a>

## uLang::TUPtrArrayG::Top

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 179 · function

```
ElementType * uLang::TUPtrArrayG::Top() const
```

Возвращает результат _PointerStorage.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает _PointerStorage.Top()
```

<a id="sym-1575531"></a>

## uLang::TUPtrArrayG::Last

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 190 · function

```
ElementType * uLang::TUPtrArrayG::Last(int32_t IndexFromTheEnd=0) const
```

Возвращает результат _PointerStorage.Last с аргументами IndexFromTheEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает _PointerStorage.Last(IndexFromTheEnd)
```

<a id="sym-1575532"></a>

## uLang::TUPtrArrayG::Shrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 200 · function

```
void uLang::TUPtrArrayG::Shrink()
```

Передаёт управление _PointerStorage.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает _PointerStorage.Shrink()
```

<a id="sym-1575533"></a>

## uLang::TUPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 213 · function

```
bool uLang::TUPtrArrayG::Find(ElementType * Item,int32_t & Index) const
```

Возвращает результат _PointerStorage.Find с аргументами Item, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает _PointerStorage.Find(Item, Index)
```

<a id="sym-1575534"></a>

## uLang::TUPtrArrayG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 225 · function

```
int32_t uLang::TUPtrArrayG::Find(ElementType * Item) const
```

Возвращает результат _PointerStorage.Find с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает _PointerStorage.Find(Item)
```

<a id="sym-1575535"></a>

## uLang::TUPtrArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 238 · function

```
bool uLang::TUPtrArrayG::FindLast(const PointerType & Item,int32_t & Index) const
```

AST · строки 238–241

```
240 Возвращает _PointerStorage.FindLast(Item.Get(), Index)
```

<a id="sym-1575536"></a>

## uLang::TUPtrArrayG::FindLast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 249 · function

```
int32_t uLang::TUPtrArrayG::FindLast(const PointerType & Item) const
```

AST · строки 249–252

```
251 Возвращает _PointerStorage.FindLast(Item.Get())
```

<a id="sym-1575537"></a>

## uLang::TUPtrArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 262 · function

```
int32_t uLang::TUPtrArrayG::FindLastByPredicate(Predicate Pred,int32_t Count) const
```

Возвращает результат _PointerStorage.FindLastByPredicate с аргументами Pred, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает _PointerStorage.FindLastByPredicate(Pred, Count)
```

<a id="sym-1575538"></a>

## uLang::TUPtrArrayG::FindLastByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 274 · function

```
int32_t uLang::TUPtrArrayG::FindLastByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.FindLastByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает _PointerStorage.FindLastByPredicate(Pred)
```

<a id="sym-1575539"></a>

## uLang::TUPtrArrayG::IndexOfByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 287 · function

```
int32_t uLang::TUPtrArrayG::IndexOfByKey(const KeyType & Key) const
```

AST · строки 287–290

```
289 Возвращает _PointerStorage.IndexOfByPredicate([=](ElementType * Item) -> bool { return *Item == Key; })
```

<a id="sym-1575540"></a>

## uLang::TUPtrArrayG::IndexOfByKey::__anond95ea7910102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 289 · function

```
bool uLang::TUPtrArrayG::IndexOfByKey::__anond95ea7910102(ElementType * Item)
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [=]
289 Возвращает *Item == Key
```

<a id="sym-1575541"></a>

## uLang::TUPtrArrayG::IndexOfByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 299 · function

```
int32_t uLang::TUPtrArrayG::IndexOfByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает _PointerStorage.IndexOfByPredicate(Pred)
```

<a id="sym-1575542"></a>

## uLang::TUPtrArrayG::FindByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 313 · function

```
ElementType * uLang::TUPtrArrayG::FindByKey(const KeyType & Key) const
```

AST · строки 313–317

```
315 Объявляет — ElementType * const * Element = _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return *Item == Key; });
316 Возвращает Element ? *Element : nullptr
```

<a id="sym-1575543"></a>

## uLang::TUPtrArrayG::FindByKey::__anond95ea7910202

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 315 · function

```
bool uLang::TUPtrArrayG::FindByKey::__anond95ea7910202(ElementType * Item)
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [=]
315 Возвращает *Item == Key
```

<a id="sym-1575544"></a>

## uLang::TUPtrArrayG::FindByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 327 · function

```
ElementType * uLang::TUPtrArrayG::FindByPredicate(Predicate Pred) const
```

AST · строки 327–331

```
329 Объявляет — ElementType * const * Element = _PointerStorage.FindByPredicate(Pred);
330 Возвращает Element ? *Element : nullptr
```

<a id="sym-1575545"></a>

## uLang::TUPtrArrayG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 339 · function

```
bool uLang::TUPtrArrayG::Contains(const ElementType * Pointer) const
```

AST · строки 339–342

```
341 Возвращает _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return Item == Pointer; }) != nullptr
```

<a id="sym-1575546"></a>

## uLang::TUPtrArrayG::Contains::__anond95ea7910302

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 341 · function

```
bool uLang::TUPtrArrayG::Contains::__anond95ea7910302(ElementType * Item)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [=]
341 Возвращает Item == Pointer
```

<a id="sym-1575547"></a>

## uLang::TUPtrArrayG::ContainsByKey

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 351 · function

```
bool uLang::TUPtrArrayG::ContainsByKey(const ComparisonType & Key) const
```

AST · строки 351–354

```
353 Возвращает _PointerStorage.FindByPredicate([=](ElementType * Item) -> bool { return *Item == Key; }) != nullptr
```

<a id="sym-1575548"></a>

## uLang::TUPtrArrayG::ContainsByKey::__anond95ea7910402

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 353 · function

```
bool uLang::TUPtrArrayG::ContainsByKey::__anond95ea7910402(ElementType * Item)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [=]
353 Возвращает *Item == Key
```

<a id="sym-1575549"></a>

## uLang::TUPtrArrayG::ContainsByPredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 364 · function

```
bool uLang::TUPtrArrayG::ContainsByPredicate(Predicate Pred) const
```

Возвращает результат _PointerStorage.ContainsByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает _PointerStorage.ContainsByPredicate(Pred)
```

<a id="sym-1575550"></a>

## uLang::TUPtrArrayG::InsertZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 381 · function

```
void uLang::TUPtrArrayG::InsertZeroed(int32_t Index,int32_t Count=1)
```

Передаёт управление _PointerStorage.InsertZeroed с аргументами Index, Count. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает _PointerStorage.InsertZeroed(Index, Count)
```

<a id="sym-1575551"></a>

## uLang::TUPtrArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 393 · function

```
int32_t uLang::TUPtrArrayG::Insert(TUPtrArrayG && Items,const int32_t InIndex)
```

AST · строки 393–396

```
395 Возвращает _PointerStorage.Insert(ForwardArg<PointerStorageType>(Items._PointerStorage), InIndex)
```

<a id="sym-1575552"></a>

## uLang::TUPtrArrayG::Insert

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 406 · function

```
int32_t uLang::TUPtrArrayG::Insert(PointerType && Item,int32_t Index)
```

AST · строки 406–411

```
408 Объявляет — ElementType* ItemPtr = Item.Get();
409 Записывает в Item._Object значение nullptr
410 Возвращает _PointerStorage.Insert(ItemPtr, Index)
```

<a id="sym-1575553"></a>

## uLang::TUPtrArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 419 · function

```
PointerType uLang::TUPtrArrayG::RemoveAt(int32_t Index)
```

AST · строки 419–424

```
421 Объявляет — PointerType RemovedItem(_PointerStorage[Index], _PointerStorage.GetRawAllocator());
422 Вызывает _PointerStorage.RemoveAt(Index)
423 Возвращает uLang::Move(RemovedItem)
```

<a id="sym-1575554"></a>

## uLang::TUPtrArrayG::RemoveAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 435 · function

```
void uLang::TUPtrArrayG::RemoveAt(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 435–439

```
437 Вызывает DeleteRange(Index, Index + int32_t(Count))
438 Вызывает _PointerStorage.RemoveAt(Index, Count, bAllowShrinking)
```

<a id="sym-1575555"></a>

## uLang::TUPtrArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 453 · function

```
PointerType uLang::TUPtrArrayG::RemoveAtSwap(int32_t Index)
```

AST · строки 453–458

```
455 Объявляет — PointerType RemovedItem(_PointerStorage[Index], _PointerStorage.GetRawAllocator());
456 Вызывает _PointerStorage.RemoveAtSwap(Index)
457 Возвращает uLang::Move(RemovedItem)
```

<a id="sym-1575556"></a>

## uLang::TUPtrArrayG::RemoveAtSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 473 · function

```
void uLang::TUPtrArrayG::RemoveAtSwap(int32_t Index,CountType Count,bool bAllowShrinking=true)
```

AST · строки 473–477

```
475 Вызывает DeleteRange(Index, Index + int32_t(Count))
476 Вызывает _PointerStorage.RemoveAtSwap(Index, Count, bAllowShrinking)
```

<a id="sym-1575557"></a>

## uLang::TUPtrArrayG::ReplaceAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 487 · function

```
int32_t uLang::TUPtrArrayG::ReplaceAt(PointerType && Item,int32_t Index)
```

AST · строки 487–494

```
489 Вызывает Delete(Index)
490 Объявляет — ElementType* ItemPtr = Item.Get();
491 Записывает в Item._Object значение nullptr
492 Записывает в _PointerStorage[Index] значение ItemPtr
493 Возвращает Index
```

<a id="sym-1575558"></a>

## uLang::TUPtrArrayG::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 502 · function

```
void uLang::TUPtrArrayG::Reset(int32_t NewSize=0)
```

AST · строки 502–506

```
504 Вызывает DeleteAll()
505 Вызывает _PointerStorage.Reset(NewSize)
```

<a id="sym-1575559"></a>

## uLang::TUPtrArrayG::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 513 · function

```
void uLang::TUPtrArrayG::Empty(int32_t Slack=0)
```

AST · строки 513–517

```
515 Вызывает DeleteAll()
516 Вызывает _PointerStorage.Empty(Slack)
```

<a id="sym-1575560"></a>

## uLang::TUPtrArrayG::SetNumZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 524 · function

```
void uLang::TUPtrArrayG::SetNumZeroed(int32_t NewNum,bool bAllowShrinking=true)
```

AST · строки 524–531

```
526 Если (NewNum < Num())
528   Вызывает DeleteRange(NewNum, Num())
530 Вызывает _PointerStorage.SetNumZeroed(NewNum, bAllowShrinking)
```

<a id="sym-1575561"></a>

## uLang::TUPtrArrayG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 539 · function

```
void uLang::TUPtrArrayG::Append(TUPtrArrayG && Source)
```

AST · строки 539–542

```
541 Вызывает _PointerStorage.Append(ForwardArg<PointerStorageType>(Source._PointerStorage))
```

<a id="sym-1575562"></a>

## uLang::TUPtrArrayG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 552 · function

```
TUPtrArrayG & uLang::TUPtrArrayG::operator +=(TUPtrArrayG && Other)
```

Границы Ctags · строки 552–556

```
554 Вызывает Append(ForwardArg<TUPtrArrayG>(Other))
555 Возвращает *this
```

<a id="sym-1575563"></a>

## uLang::TUPtrArrayG::AddNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 565 · function

```
int32_t uLang::TUPtrArrayG::AddNew(CtorArgsType &&...CtorArgs)
```

AST · строки 565–569

```
567 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
568 Возвращает _PointerStorage.Emplace(Item)
```

<a id="sym-1575564"></a>

## uLang::TUPtrArrayG::InsertNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 578 · function

```
void uLang::TUPtrArrayG::InsertNew(int32_t Index,CtorArgsType &&...CtorArgs)
```

AST · строки 578–582

```
580 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
581 Вызывает _PointerStorage.EmplaceAt(Index, Item)
```

<a id="sym-1575565"></a>

## uLang::TUPtrArrayG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 593 · function

```
int32_t uLang::TUPtrArrayG::Add(PointerType && Item)
```

AST · строки 593–598

```
595 Объявляет — ElementType* ItemPtr = Item.Get();
596 Записывает в Item._Object значение nullptr
597 Возвращает _PointerStorage.Emplace(ItemPtr)
```

<a id="sym-1575566"></a>

## uLang::TUPtrArrayG::AddZeroed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 611 · function

```
int32_t uLang::TUPtrArrayG::AddZeroed()
```

Возвращает результат _PointerStorage.AddZeroed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает _PointerStorage.AddZeroed()
```

<a id="sym-1575567"></a>

## uLang::TUPtrArrayG::AddUnique

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 623 · function

```
int32_t uLang::TUPtrArrayG::AddUnique(PointerType && Item)
```

AST · строки 623–632

```
625 Объявляет — int32_t NumPrev = _PointerStorage.Num();
626 Объявляет — int32_t Index = _PointerStorage.AddUnique(Item.Get());
627 Если (_PointerStorage.Num() > NumPrev)
629   Записывает в Item._Object значение nullptr
631 Возвращает Index
```

<a id="sym-1575568"></a>

## uLang::TUPtrArrayG::Reserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 640 · function

```
void uLang::TUPtrArrayG::Reserve(int32_t Number)
```

Передаёт управление _PointerStorage.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 640–643

```
642 Вызывает _PointerStorage.Reserve(Number)
```

<a id="sym-1575569"></a>

## uLang::TUPtrArrayG::RemoveAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 654 · function

```
int32_t uLang::TUPtrArrayG::RemoveAll(const Predicate & Pred)
```

AST · строки 654–666

```
656 Объявляет — const typename ElementAllocatorType::RawAllocatorType & RawAllocator = _PointerStorage.GetRawAllocator();
657 Возвращает _PointerStorage.RemoveAll([&](ElementType* Item) -> bool { bool RemoveIt = Pred(Item); if (RemoveIt) { Item->~ElementType(); RawAllocator.Deallocate(Item); } return RemoveIt; })
```

<a id="sym-1575570"></a>

## uLang::TUPtrArrayG::RemoveAll::__anond95ea7910502

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 657 · function

```
bool uLang::TUPtrArrayG::RemoveAll::__anond95ea7910502(ElementType* Item)
```

Лямбда AST · строки 657–665

```
657 Захват лямбды — [&]
658 Объявляет — bool RemoveIt = Pred(Item);
659 Если (RemoveIt)
661   Вызывает Item->~ElementType()
662   Вызывает RawAllocator.Deallocate(Item)
664 Возвращает RemoveIt
```

<a id="sym-1575571"></a>

## uLang::TUPtrArrayG::RemoveAllSwap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 675 · function

```
void uLang::TUPtrArrayG::RemoveAllSwap(const Predicate & Pred,bool bAllowShrinking=true)
```

AST · строки 675–687

```
677 Объявляет — const typename ElementAllocatorType::RawAllocatorType & RawAllocator = _PointerStorage.GetRawAllocator();
678 Возвращает _PointerStorage.RemoveAllSwap([&](ElementType* Item) -> bool { bool RemoveIt = Pred(Item); if (RemoveIt) { Item->~ElementType(); RawAllocator.Deallocate(Item); } return RemoveIt; })
```

<a id="sym-1575572"></a>

## uLang::TUPtrArrayG::RemoveAllSwap::__anond95ea7910602

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 678 · function

```
bool uLang::TUPtrArrayG::RemoveAllSwap::__anond95ea7910602(ElementType* Item)
```

Лямбда AST · строки 678–686

```
678 Захват лямбды — [&]
679 Объявляет — bool RemoveIt = Pred(Item);
680 Если (RemoveIt)
682   Вызывает Item->~ElementType()
683   Вызывает RawAllocator.Deallocate(Item)
685 Возвращает RemoveIt
```

<a id="sym-1575573"></a>

## uLang::TUPtrArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 692 · function

```
void uLang::TUPtrArrayG::Sort()
```

AST · строки 692–695

```
694 Вызывает Algo::Sort( _PointerStorage, TDereferenceWrapper<TLess<ElementType>>( TLess<ElementType>() ) )
```

<a id="sym-1575574"></a>

## uLang::TUPtrArrayG::Sort

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 703 · function

```
void uLang::TUPtrArrayG::Sort(const PredicateType & Predicate)
```

Передаёт управление Algo::Sort с аргументами  _PointerStorage, Predicate . Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает Algo::Sort( _PointerStorage, Predicate )
```

<a id="sym-1575575"></a>

## uLang::TUPtrArrayG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 713 · function

```
requires ((std::is_convertible_v<OtherElementType *,ElementType * >||std::is_convertible_v<ElementType *,OtherElementType * >)&& (AllowNull==OtherAllowNull||OtherAllowNull))TUPtrArrayG<OtherElementType,OtherAllowNull,ElementAllocatorType,RawAllocatorArgsType...> & uLang::TUPtrArrayG::As()
```

Границы Ctags · строки 713–713

```
713 Возвращает *reinterpret_cast<TUPtrArrayG<OtherElementType, OtherAllowNull, ElementAllocatorType, RawAllocatorArgsType...> *>(this)
```

<a id="sym-1575576"></a>

## uLang::TUPtrArrayG::As

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 716 · function

```
requires ((std::is_convertible_v<OtherElementType *,ElementType * >||std::is_convertible_v<ElementType *,OtherElementType * >)&& (AllowNull==OtherAllowNull||OtherAllowNull))const TUPtrArrayG<OtherElementType,OtherAllowNull,ElementAllocatorType,RawAllocatorArgsType...> & uLang::TUPtrArrayG::As() const
```

Границы Ctags · строки 716–716

```
716 Возвращает *reinterpret_cast<const TUPtrArrayG<OtherElementType, OtherAllowNull, ElementAllocatorType, RawAllocatorArgsType...> *>(this)
```

<a id="sym-1575577"></a>

## uLang::TUPtrArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 724 · function

```
ElementType ** uLang::TUPtrArrayG::begin()
```

Возвращает результат _PointerStorage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает _PointerStorage.begin()
```

<a id="sym-1575578"></a>

## uLang::TUPtrArrayG::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 725 · function

```
ElementType * const * uLang::TUPtrArrayG::begin() const
```

Возвращает результат _PointerStorage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–725

```
725 Возвращает _PointerStorage.begin()
```

<a id="sym-1575579"></a>

## uLang::TUPtrArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 726 · function

```
ElementType ** uLang::TUPtrArrayG::end()
```

Возвращает результат _PointerStorage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает _PointerStorage.end()
```

<a id="sym-1575580"></a>

## uLang::TUPtrArrayG::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 727 · function

```
ElementType * const * uLang::TUPtrArrayG::end() const
```

Возвращает результат _PointerStorage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает _PointerStorage.end()
```

<a id="sym-1575581"></a>

## uLang::TUPtrArrayG::Delete

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 732 · function

```
void uLang::TUPtrArrayG::Delete(int32_t Index)
```

AST · строки 732–740

```
734 Объявляет — ElementType * Item = _PointerStorage[Index];
735 Если (Item)
737   Вызывает Item->~ElementType()
738   Вызывает _PointerStorage.GetRawAllocator().Deallocate(Item)
```

<a id="sym-1575582"></a>

## uLang::TUPtrArrayG::DeleteRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 743 · function

```
void uLang::TUPtrArrayG::DeleteRange(int32_t BeginIndex,int32_t EndIndex)
```

AST · строки 743–749

```
745 Цикл — for (int32_t Index = BeginIndex; Index < EndIndex; ++Index)
747   Вызывает Delete(Index)
```

<a id="sym-1575583"></a>

## uLang::TUPtrArrayG::DeleteAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerArray.h, строка 752 · function

```
void uLang::TUPtrArrayG::DeleteAll()
```

AST · строки 752–755

```
754 Вызывает DeleteRange(0, _PointerStorage.Num())
```

<a id="sym-1575584"></a>

## uLang::TUPtrSetG::TUPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 35 · function

```
uLang::TUPtrSetG::TUPtrSetG(RawAllocatorArgsType &&...RawAllocatorArgs)
```

AST · строки 35–37

```
36 Инициализирует — : Super(uLang::ForwardArg<RawAllocatorArgsType>(RawAllocatorArgs)...)
37 Пустое тело функции.
```

<a id="sym-1575585"></a>

## uLang::TUPtrSetG::TUPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 44 · function

```
uLang::TUPtrSetG::TUPtrSetG(TUPtrSetG && Other)
```

AST · строки 44–47

```
45 Инициализирует — : Super(ForwardArg<Super>(Other))
46 Пустое тело функции.
```

<a id="sym-1575586"></a>

## uLang::TUPtrSetG::TUPtrSetG

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 56 · function

```
uLang::TUPtrSetG::TUPtrSetG(TUPtrSetG && Other,int32_t ExtraSlack)
```

AST · строки 56–59

```
57 Инициализирует — : Super(ForwardArg<Super>(Other), ExtraSlack)
58 Пустое тело функции.
```

<a id="sym-1575587"></a>

## uLang::TUPtrSetG::IndexOf

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 86 · function

```
int32_t uLang::TUPtrSetG::IndexOf(const KeyType & Key) const
```

AST · строки 86–90

```
88 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
89 Возвращает (UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key) ? UpperBound : IndexNone
```

<a id="sym-1575588"></a>

## uLang::TUPtrSetG::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 100 · function

```
ElementType * uLang::TUPtrSetG::Find(const KeyType & Key) const
```

AST · строки 100–112

```
102 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
103 Если (UpperBound < Num())
105   Объявляет — ElementType* Item = _PointerStorage[UpperBound];
106   Если (KeyType(*Item) == Key)
108     Возвращает Item
111 Возвращает nullptr
```

<a id="sym-1575589"></a>

## uLang::TUPtrSetG::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 120 · function

```
bool uLang::TUPtrSetG::Contains(const KeyType & Key) const
```

AST · строки 120–124

```
122 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
123 Возвращает UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key
```

<a id="sym-1575590"></a>

## uLang::TUPtrSetG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 134 · function

```
void uLang::TUPtrSetG::Append(const TUPtrSetG & Other)
```

AST · строки 134–138

```
136 Вызывает Other.ReferenceAll()
137 Вызывает Merge(_PointerStorage, Other._PointerStorage)
```

<a id="sym-1575591"></a>

## uLang::TUPtrSetG::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 146 · function

```
void uLang::TUPtrSetG::Append(TUPtrSetG && Other)
```

AST · строки 146–150

```
148 Вызывает Merge(_PointerStorage, Other._PointerStorage)
149 Вызывает Other.Empty()
```

<a id="sym-1575592"></a>

## uLang::TUPtrSetG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 160 · function

```
TUPtrSetG & uLang::TUPtrSetG::operator +=(TUPtrSetG && Other)
```

Границы Ctags · строки 160–164

```
162 Вызывает Append(ForwardArg<TUPtrSetG>(Other))
163 Возвращает *this
```

<a id="sym-1575593"></a>

## uLang::TUPtrSetG::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 172 · function

```
TUPtrSetG & uLang::TUPtrSetG::operator +=(const TUPtrSetG & Other)
```

Границы Ctags · строки 172–176

```
174 Вызывает Append(Other)
175 Возвращает *this
```

<a id="sym-1575594"></a>

## uLang::TUPtrSetG::AddNew

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 185 · function

```
int32_t uLang::TUPtrSetG::AddNew(CtorArgsType &&...CtorArgs)
```

AST · строки 185–192

```
187 Объявляет — ElementType * Item = new(_PointerStorage.GetRawAllocator()) ElementType(uLang::ForwardArg<CtorArgsType>(CtorArgs)...);
188 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, *Item);
189 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != KeyType(*Item), "Tried to add duplicate item!")
190 Вызывает _PointerStorage.EmplaceAt(UpperBound, Item)
191 Возвращает UpperBound
```

<a id="sym-1575595"></a>

## uLang::TUPtrSetG::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 203 · function

```
int32_t uLang::TUPtrSetG::Add(PointerType && Item)
```

AST · строки 203–208

```
205 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, *Item);
206 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != KeyType(*Item), "Tried to add duplicate item!")
207 Возвращает Super::Insert(ForwardArg<PointerType>(Item), UpperBound)
```

<a id="sym-1575596"></a>

## uLang::TUPtrSetG::Remove

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/UniquePointerSet.h, строка 218 · function

```
int32_t uLang::TUPtrSetG::Remove(const KeyType & Key)
```

AST · строки 218–229

```
220 Объявляет — int32_t Count = 0;
221 Объявляет — int32_t UpperBound = Helper::GetUpperBound(_PointerStorage, Key);
222 Если (UpperBound < Num() && KeyType(*_PointerStorage[UpperBound]) == Key)
224   Вызывает Super::RemoveAt(UpperBound)
225   Операция — ++Count
227 Вызывает ULANG_ASSERTF(UpperBound == Num() || KeyType(*_PointerStorage[UpperBound]) != Key, "Matching item still present after Remove()!")
228 Возвращает Count
```

<a id="sym-1575597"></a>

## uLang::TValueIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 11 · function

```
TValueIterator & uLang::TValueIterator::operator ++()
```

Границы Ctags · строки 11–15

```
13 Операция — ++_Value
14 Возвращает *this
```

<a id="sym-1575598"></a>

## uLang::TValueIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 17 · function

```
TValueIterator uLang::TValueIterator::operator ++(int)
```

AST · строки 17–22

```
19 Объявляет — TValueIterator result = *this;
20 Операция — ++* this
21 Возвращает result
```

<a id="sym-1575599"></a>

## uLang::TValueIterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 24 · function

```
T const & uLang::TValueIterator::operator *() const
```

Границы Ctags · строки 24–27

```
26 Возвращает _Value
```

<a id="sym-1575600"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 29 · function

```
bool uLang::operator ==(const TValueIterator & Left,const TValueIterator & Right)
```

Результат определяет оператор == для левого операнда Left._Value и правого операнда Right._Value.

AST · строки 29–32

```
31 Возвращает Left._Value == Right._Value
```

<a id="sym-1575601"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 34 · function

```
bool uLang::operator !=(const TValueIterator & Left,const TValueIterator & Right)
```

Результат определяет оператор != для левого операнда Left._Value и правого операнда Right._Value.

AST · строки 34–37

```
36 Возвращает Left._Value != Right._Value
```

<a id="sym-1575602"></a>

## uLang::TValueIterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 43 · prototype

```
uLang::TValueIterator(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575603"></a>

## uLang::TUntil::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 48 · function

```
TValueIterator<T> uLang::TUntil::begin() const
```

AST · строки 48–51

```
50 Возвращает TValueIterator{0}
```

<a id="sym-1575604"></a>

## uLang::TUntil::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 53 · function

```
TValueIterator<T> uLang::TUntil::end() const
```

AST · строки 53–56

```
55 Возвращает TValueIterator{_Last}
```

<a id="sym-1575605"></a>

## uLang::TUntil

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Containers/ValueRange.h, строка 62 · prototype

```
uLang::TUntil(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575606"></a>

## uLang::RotateCRC32

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 21 · function

```
uint32_t uLang::RotateCRC32(uint32_t CRC)
```

AST · строки 21–26

```
23 Объявляет — constexpr uint32_t ReversedPolynomial = 0xedb88320u;
24 Объявляет — uint32_t CRCShifted = CRC >> 1;
25 Возвращает (CRC & 1) ? CRCShifted ^ ReversedPolynomial : CRCShifted
```

<a id="sym-1575607"></a>

## uLang::CAllocatorInstance::CAllocatorInstance

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 42 · function

```
uLang::CAllocatorInstance::CAllocatorInstance(FAllocate Allocate,FReallocate Reallocate,FDeallocate Deallocate)
```

AST · строки 42–43

```
43 Инициализирует — : _Allocate(Allocate), _Reallocate(Reallocate), _Deallocate(Deallocate), _ObserverIdGenerator(EObserverId(uintptr_t(this) | 1))
43 Пустое тело функции.
```

<a id="sym-1575608"></a>

## uLang::CAllocatorInstance::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 45 · function

```
void * uLang::CAllocatorInstance::Allocate(size_t NumBytes) const
```

AST · строки 45–45

```
45 Возвращает (*_Allocate)(this, NumBytes)
```

<a id="sym-1575609"></a>

## uLang::CAllocatorInstance::Reallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 46 · function

```
void * uLang::CAllocatorInstance::Reallocate(void * Memory,size_t NumBytes) const
```

AST · строки 46–46

```
46 Возвращает (*_Reallocate)(this, Memory, NumBytes)
```

<a id="sym-1575610"></a>

## uLang::CAllocatorInstance::Deallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 47 · function

```
void uLang::CAllocatorInstance::Deallocate(void * Memory) const
```

AST · строки 47–47

```
47 Вызывает (*_Deallocate)(this, Memory)
```

<a id="sym-1575611"></a>

## uLang::CAllocatorInstance::GenerateObserverId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 49 · function

```
EObserverId uLang::CAllocatorInstance::GenerateObserverId()
```

AST · строки 49–49

```
49 Возвращает EObserverId(_ObserverIdGenerator = RotateCRC32(_ObserverIdGenerator))
```

<a id="sym-1575612"></a>

## uLang::CHeapRawAllocator::CHeapRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 66 · function

```
uLang::CHeapRawAllocator::CHeapRawAllocator()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1575613"></a>

## uLang::CHeapRawAllocator::CHeapRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 67 · function

```
uLang::CHeapRawAllocator::CHeapRawAllocator(EDefaultInit)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1575614"></a>

## uLang::CHeapRawAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 69 · function

```
void * uLang::CHeapRawAllocator::Allocate(size_t NumBytes)
```

AST · строки 69–69

```
69 Возвращает GetSystemParams()._HeapMalloc(NumBytes)
```

<a id="sym-1575615"></a>

## uLang::CHeapRawAllocator::Reallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 70 · function

```
void * uLang::CHeapRawAllocator::Reallocate(void * Memory,size_t NumBytes)
```

AST · строки 70–70

```
70 Возвращает GetSystemParams()._HeapRealloc(Memory, NumBytes)
```

<a id="sym-1575616"></a>

## uLang::CHeapRawAllocator::Deallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 71 · function

```
void uLang::CHeapRawAllocator::Deallocate(void * Memory)
```

AST · строки 71–71

```
71 Вызывает GetSystemParams()._HeapFree(Memory)
```

<a id="sym-1575617"></a>

## uLang::CHeapRawAllocator::GenerateObserverId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 73 · function

```
EObserverId uLang::CHeapRawAllocator::GenerateObserverId()
```

AST · строки 73–83

```
75 Объявляет — static volatile uint32_t ObserverIdGenerator(0xdeadbeefu);
76 Объявляет — uint32_t CRC, NewCRC;
77 Тело цикла — do
79   Записывает в CRC значение ObserverIdGenerator
80   Записывает в NewCRC значение RotateCRC32(CRC)
77 Условие продолжения — (CRC != InterlockedCompareExchange(&ObserverIdGenerator, NewCRC, CRC))
82 Возвращает EObserverId(NewCRC)
```

<a id="sym-1575618"></a>

## uLang::CHeapRawAllocator::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 86 · function

```
bool uLang::CHeapRawAllocator::operator ==(const CHeapRawAllocator & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1575619"></a>

## uLang::CHeapRawAllocator::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 87 · function

```
bool uLang::CHeapRawAllocator::operator !=(const CHeapRawAllocator & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-1575620"></a>

## uLang::CInstancedRawAllocator::CInstancedRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 94 · function

```
uLang::CInstancedRawAllocator::CInstancedRawAllocator(CAllocatorInstance * AllocatorInstance)
```

AST · строки 94–94

```
94 Инициализирует — : _AllocatorInstance(AllocatorInstance)
94 Пустое тело функции.
```

<a id="sym-1575621"></a>

## uLang::CInstancedRawAllocator::CInstancedRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 95 · function

```
uLang::CInstancedRawAllocator::CInstancedRawAllocator(EDefaultInit)
```

AST · строки 95–95

```
95 Инициализирует — : _AllocatorInstance(nullptr)
95 Пустое тело функции.
```

<a id="sym-1575622"></a>

## uLang::CInstancedRawAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 97 · function

```
void * uLang::CInstancedRawAllocator::Allocate(size_t NumBytes) const
```

Возвращает результат _AllocatorInstance->Allocate с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает _AllocatorInstance->Allocate(NumBytes)
```

<a id="sym-1575623"></a>

## uLang::CInstancedRawAllocator::Reallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 98 · function

```
void * uLang::CInstancedRawAllocator::Reallocate(void * Memory,size_t NumBytes)
```

Возвращает результат _AllocatorInstance->Reallocate с аргументами Memory, NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает _AllocatorInstance->Reallocate(Memory, NumBytes)
```

<a id="sym-1575624"></a>

## uLang::CInstancedRawAllocator::Deallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 99 · function

```
void uLang::CInstancedRawAllocator::Deallocate(void * Memory) const
```

Передаёт управление _AllocatorInstance->Deallocate с аргументами Memory. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает _AllocatorInstance->Deallocate(Memory)
```

<a id="sym-1575625"></a>

## uLang::CInstancedRawAllocator::GenerateObserverId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 101 · function

```
EObserverId uLang::CInstancedRawAllocator::GenerateObserverId() const
```

Возвращает результат _AllocatorInstance->GenerateObserverId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает _AllocatorInstance->GenerateObserverId()
```

<a id="sym-1575626"></a>

## operator new

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 111 · function

```
void * operator new(size_t NumBytes,const::uLang::CHeapRawAllocator & Allocator)
```

Возвращает результат Allocator.Allocate с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Allocator.Allocate(NumBytes)
```

<a id="sym-1575627"></a>

## operator delete

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 113 · function

```
void operator delete(void * Memory,const::uLang::CHeapRawAllocator & Allocator)
```

Передаёт управление Allocator.Deallocate с аргументами Memory. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает Allocator.Deallocate(Memory)
```

<a id="sym-1575628"></a>

## operator new

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 116 · function

```
void * operator new(size_t NumBytes,const::uLang::CInstancedRawAllocator & Allocator)
```

Возвращает результат Allocator.Allocate с аргументами NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Allocator.Allocate(NumBytes)
```

<a id="sym-1575629"></a>

## operator delete

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 118 · function

```
void operator delete(void * Memory,const::uLang::CInstancedRawAllocator & Allocator)
```

Передаёт управление Allocator.Deallocate с аргументами Memory. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает Allocator.Deallocate(Memory)
```

<a id="sym-1575630"></a>

## uLang::DefaultQuantizeSize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 137 · function

```
size_t uLang::DefaultQuantizeSize(size_t Count,uint32_t Alignment)
```

AST · строки 137–140

```
139 Возвращает Count
```

<a id="sym-1575631"></a>

## uLang::DefaultCalculateSlackShrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 142 · function

```
int32_t uLang::DefaultCalculateSlackShrink(int32_t NumElements,int32_t NumAllocatedElements,size_t BytesPerElement,bool bAllowQuantize,uint32_t Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 142–169

```
144 Объявляет — int32_t Retval;
145 Вызывает ULANG_ASSERTF(NumElements < NumAllocatedElements, "Invalid shrink parameters.")
148 Объявляет — const uint32_t CurrentSlackElements = NumAllocatedElements - NumElements;
149 Объявляет — const size_t CurrentSlackBytes = (NumAllocatedElements - NumElements)*BytesPerElement;
150 Объявляет — const bool bTooManySlackBytes = CurrentSlackBytes >= 16384;
151 Объявляет — const bool bTooManySlackElements = 3 * NumElements < 2 * NumAllocatedElements;
152 Если ((bTooManySlackBytes || bTooManySlackElements) && (CurrentSlackElements > 64 || !NumElements))
154   Записывает в Retval значение NumElements
155   Если (Retval > 0)
157     Если (bAllowQuantize)
159       Записывает в Retval значение int32_t(DefaultQuantizeSize(Retval * BytesPerElement, Alignment) / BytesPerElement)
163 Иначе
165   Записывает в Retval значение NumAllocatedElements
168 Возвращает Retval
```

<a id="sym-1575632"></a>

## uLang::DefaultCalculateSlackGrow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 171 · function

```
int32_t uLang::DefaultCalculateSlackGrow(int32_t NumElements,int32_t NumAllocatedElements,size_t BytesPerElement,bool bAllowQuantize,uint32_t Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 171–205

```
173 Ветка препроцессора — #if ULANG_AGGRESSIVE_MEMORY_SAVING
174   Объявляет — const size_t FirstGrow = 1;
175   Объявляет — const size_t ConstantGrow = 0;
176   Ветка препроцессора — #else
177     Объявляет — const size_t FirstGrow = 4;
178     Объявляет — const size_t ConstantGrow = 16;
181 Объявляет — int32_t Retval;
182 Вызывает ULANG_ASSERTF(NumElements > NumAllocatedElements && NumElements > 0, "Invalid grow parameters.")
184 Объявляет — size_t Grow = FirstGrow;
185 Если (NumAllocatedElements || size_t(NumElements) > Grow)
188   Записывает в Grow значение size_t(NumElements) + 3 * size_t(NumElements) / 8 + ConstantGrow
190 Если (bAllowQuantize)
192   Записывает в Retval значение int32_t(DefaultQuantizeSize(Grow * BytesPerElement, Alignment) / BytesPerElement)
194 Иначе
196   Записывает в Retval значение int32_t(Grow)
199 Если (NumElements > Retval)
201   Записывает в Retval значение INT32_MAX
204 Возвращает Retval
```

<a id="sym-1575633"></a>

## uLang::DefaultCalculateSlackReserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 207 · function

```
int32_t uLang::DefaultCalculateSlackReserve(int32_t NumElements,size_t BytesPerElement,bool bAllowQuantize,uint32_t Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 207–222

```
209 Объявляет — int32_t Retval = NumElements;
210 Вызывает ULANG_ASSERTF(NumElements > 0, "Invalid reserve parameters.")
211 Если (bAllowQuantize)
213   Записывает в Retval значение int32_t(DefaultQuantizeSize(size_t(Retval) * size_t(BytesPerElement), Alignment) / BytesPerElement)
215   Если (NumElements > Retval)
217     Записывает в Retval значение INT32_MAX
221 Возвращает Retval
```

<a id="sym-1575634"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 261 · function

```
uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType(EDefaultInit)
```

AST · строки 261–261

```
261 Инициализирует — : _Data(nullptr), _RawAllocator(DefaultInit)
261 Пустое тело функции.
```

<a id="sym-1575635"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 264 · function

```
uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType(const RawAllocatorType & Allocator)
```

AST · строки 264–264

```
264 Инициализирует — : _Data(nullptr), _RawAllocator(Allocator)
264 Пустое тело функции.
```

<a id="sym-1575636"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 265 · function

```
uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType(AllocatorArgsType...AllocatorArgs)
```

AST · строки 265–265

```
265 Инициализирует — : _Data(nullptr), _RawAllocator(AllocatorArgs...)
265 Пустое тело функции.
```

<a id="sym-1575637"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 272 · function

```
void uLang::TDefaultElementAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 272–284

```
274 Вызывает ULANG_ASSERTF(this != &Other, "Must not move data onto itself.")
276 Если (_Data)
278   Вызывает _RawAllocator.Deallocate(_Data)
281 Записывает в _Data значение Other._Data
282 Записывает в _RawAllocator значение Other._RawAllocator
283 Записывает в Other._Data значение nullptr
```

<a id="sym-1575638"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 287 · function

```
uLang::TDefaultElementAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 287–293

```
289 Если (_Data)
291   Вызывает _RawAllocator.Deallocate(_Data)
```

<a id="sym-1575639"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 296 · function

```
SScriptContainerElement * uLang::TDefaultElementAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 296–299

```
298 Возвращает _Data
```

<a id="sym-1575640"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::GetRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 302 · function

```
const RawAllocatorType & uLang::TDefaultElementAllocator::ForAnyElementType::GetRawAllocator() const
```

Границы Ctags · строки 302–305

```
304 Возвращает _RawAllocator
```

<a id="sym-1575641"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 313 · function

```
void uLang::TDefaultElementAllocator::ForAnyElementType::ResizeAllocation(int32_t PreviousNumElements,int32_t NumElements,size_t NumBytesPerElement)
```

AST · строки 313–324

```
316 Если (_Data || NumElements)
319   Объявляет — size_t NumBytes = NumElements * NumBytesPerElement;
320   Записывает в _Data значение _Data ? (SScriptContainerElement*)_RawAllocator.Reallocate( _Data, NumBytes ) : (SScriptContainerElement*)_RawAllocator.Allocate( NumBytes )
```

<a id="sym-1575642"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 332 · function

```
int32_t uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackReserve(int32_t NumElements,int32_t NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NumElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает DefaultCalculateSlackReserve(NumElements, NumBytesPerElement, true)
```

<a id="sym-1575643"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 343 · function

```
int32_t uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackShrink(int32_t NumElements,int32_t NumAllocatedElements,int32_t NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NumElements, NumAllocatedElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает DefaultCalculateSlackShrink(NumElements, NumAllocatedElements, NumBytesPerElement, true)
```

<a id="sym-1575644"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 354 · function

```
int32_t uLang::TDefaultElementAllocator::ForAnyElementType::CalculateSlackGrow(int32_t NumElements,int32_t NumAllocatedElements,int32_t NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NumElements, NumAllocatedElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает DefaultCalculateSlackGrow(NumElements, NumAllocatedElements, NumBytesPerElement, true)
```

<a id="sym-1575645"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 359 · function

```
size_t uLang::TDefaultElementAllocator::ForAnyElementType::GetAllocatedSize(int32_t NumAllocatedElements,size_t NumBytesPerElement) const
```

AST · строки 359–362

```
361 Возвращает NumAllocatedElements * NumBytesPerElement
```

<a id="sym-1575646"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 364 · function

```
bool uLang::TDefaultElementAllocator::ForAnyElementType::HasAllocation()
```

AST · строки 364–367

```
366 Возвращает !!_Data
```

<a id="sym-1575647"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 370 · prototype

```
uLang::TDefaultElementAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Явное объявление · строки 370–370

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575648"></a>

## uLang::TDefaultElementAllocator::ForAnyElementType::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 371 · prototype

```
ForAnyElementType & uLang::TDefaultElementAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Явное объявление · строки 371–371

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575649"></a>

## uLang::TDefaultElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 390 · function

```
uLang::TDefaultElementAllocator::ForElementType::ForElementType(EDefaultInit)
```

AST · строки 390–390

```
390 Инициализирует — : ForAnyElementType(DefaultInit)
390 Пустое тело функции.
```

<a id="sym-1575650"></a>

## uLang::TDefaultElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 391 · function

```
uLang::TDefaultElementAllocator::ForElementType::ForElementType(const RawAllocatorType & Allocator)
```

AST · строки 391–391

```
391 Инициализирует — : ForAnyElementType(Allocator)
391 Пустое тело функции.
```

<a id="sym-1575651"></a>

## uLang::TDefaultElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 392 · function

```
uLang::TDefaultElementAllocator::ForElementType::ForElementType(AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 392–392

```
392 Инициализирует — : ForAnyElementType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...)
392 Пустое тело функции.
```

<a id="sym-1575652"></a>

## uLang::TDefaultElementAllocator::ForElementType::GetAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 394 · function

```
ElementType * uLang::TDefaultElementAllocator::ForElementType::GetAllocation() const
```

AST · строки 394–397

```
396 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1575653"></a>

## uLang::TInlineElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 428 · function

```
uLang::TInlineElementAllocator::ForElementType::ForElementType(EDefaultInit)
```

AST · строки 428–430

```
429 Пустое тело функции.
```

<a id="sym-1575654"></a>

## uLang::TInlineElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 433 · function

```
uLang::TInlineElementAllocator::ForElementType::ForElementType(const RawAllocatorType & Allocator)
```

AST · строки 433–433

```
433 Инициализирует — : _SecondaryData(Allocator)
433 Пустое тело функции.
```

<a id="sym-1575655"></a>

## uLang::TInlineElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 434 · function

```
uLang::TInlineElementAllocator::ForElementType::ForElementType(AllocatorArgsType...AllocatorArgs)
```

AST · строки 434–434

```
434 Инициализирует — : _SecondaryData(AllocatorArgs...)
434 Пустое тело функции.
```

<a id="sym-1575656"></a>

## uLang::TInlineElementAllocator::ForElementType::MoveToEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 441 · function

```
void uLang::TInlineElementAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 441–454

```
443 Вызывает ULANG_ASSERTF(this != &Other, "Must not move data onto itself.")
445 Если (!Other._SecondaryData.GetAllocation())
448   Вызывает RelocateConstructElements<ElementType>((void*)InlineData, Other.GetInlineElements(), NumInlineElements)
453 Вызывает _SecondaryData.MoveToEmpty(Other._SecondaryData)
```

<a id="sym-1575657"></a>

## uLang::TInlineElementAllocator::ForElementType::GetAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 456 · function

```
ElementType * uLang::TInlineElementAllocator::ForElementType::GetAllocation() const
```

AST · строки 456–459

```
458 Возвращает _SecondaryData.GetAllocation() ? _SecondaryData.GetAllocation() : GetInlineElements()
```

<a id="sym-1575658"></a>

## uLang::TInlineElementAllocator::ForElementType::GetRawAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 462 · function

```
const RawAllocatorType & uLang::TInlineElementAllocator::ForElementType::GetRawAllocator() const
```

Возвращает результат _SecondaryData.GetRawAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 462–465

```
464 Возвращает _SecondaryData.GetRawAllocator()
```

<a id="sym-1575659"></a>

## uLang::TInlineElementAllocator::ForElementType::ResizeAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 467 · function

```
void uLang::TInlineElementAllocator::ForElementType::ResizeAllocation(int32_t PreviousNumElements,int32_t NumElements,size_t NumBytesPerElement)
```

AST · строки 467–497

```
470 Если (uint32_t(NumElements) <= NumInlineElements)
473   Если (_SecondaryData.GetAllocation())
475     Вызывает RelocateConstructElements<ElementType>((void*)InlineData, (ElementType*)_SecondaryData.GetAllocation(), PreviousNumElements)
478     Вызывает _SecondaryData.ResizeAllocation(0, 0, NumBytesPerElement)
481 Иначе
483   Если (!_SecondaryData.GetAllocation())
486     Вызывает _SecondaryData.ResizeAllocation(0, NumElements, NumBytesPerElement)
489     Вызывает RelocateConstructElements<ElementType>((void*)_SecondaryData.GetAllocation(), GetInlineElements(), PreviousNumElements)
491   Иначе
494     Вызывает _SecondaryData.ResizeAllocation(PreviousNumElements, NumElements, NumBytesPerElement)
```

<a id="sym-1575660"></a>

## uLang::TInlineElementAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 499 · function

```
int32_t uLang::TInlineElementAllocator::ForElementType::CalculateSlackReserve(int32_t NumElements,int32_t NumBytesPerElement) const
```

AST · строки 499–505

```
502 Возвращает uint32_t(NumElements) <= NumInlineElements ? NumInlineElements : _SecondaryData.CalculateSlackReserve(NumElements, NumBytesPerElement)
```

<a id="sym-1575661"></a>

## uLang::TInlineElementAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 506 · function

```
int32_t uLang::TInlineElementAllocator::ForElementType::CalculateSlackShrink(int32_t NumElements,int32_t NumAllocatedElements,int32_t NumBytesPerElement) const
```

AST · строки 506–512

```
509 Возвращает uint32_t(NumElements) <= NumInlineElements ? NumInlineElements : _SecondaryData.CalculateSlackShrink(NumElements, NumAllocatedElements, NumBytesPerElement)
```

<a id="sym-1575662"></a>

## uLang::TInlineElementAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 513 · function

```
int32_t uLang::TInlineElementAllocator::ForElementType::CalculateSlackGrow(int32_t NumElements,int32_t NumAllocatedElements,int32_t NumBytesPerElement) const
```

AST · строки 513–519

```
516 Возвращает uint32_t(NumElements) <= NumInlineElements ? NumInlineElements : _SecondaryData.CalculateSlackGrow(NumElements, NumAllocatedElements, NumBytesPerElement)
```

<a id="sym-1575663"></a>

## uLang::TInlineElementAllocator::ForElementType::GetAllocatedSize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 521 · function

```
size_t uLang::TInlineElementAllocator::ForElementType::GetAllocatedSize(int32_t NumAllocatedElements,size_t NumBytesPerElement) const
```

AST · строки 521–528

```
523 Если (uint32_t(NumAllocatedElements) > NumInlineElements)
525   Возвращает _SecondaryData.GetAllocatedSize(NumAllocatedElements, NumBytesPerElement)
527 Возвращает 0
```

<a id="sym-1575664"></a>

## uLang::TInlineElementAllocator::ForElementType::HasAllocation

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 530 · function

```
bool uLang::TInlineElementAllocator::ForElementType::HasAllocation() const
```

Возвращает результат _SecondaryData.HasAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает _SecondaryData.HasAllocation()
```

<a id="sym-1575665"></a>

## uLang::TInlineElementAllocator::ForElementType::GetInitialCapacity

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 535 · function

```
uint32_t uLang::TInlineElementAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 535–538

```
537 Возвращает NumInlineElements
```

<a id="sym-1575666"></a>

## uLang::TInlineElementAllocator::ForElementType::ForElementType

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 541 · prototype

```
uLang::TInlineElementAllocator::ForElementType::ForElementType(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575667"></a>

## uLang::TInlineElementAllocator::ForElementType::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 542 · prototype

```
ForElementType & uLang::TInlineElementAllocator::ForElementType::operator =(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575668"></a>

## uLang::TInlineElementAllocator::ForElementType::GetInlineElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/Allocator.h, строка 551 · function

```
ElementType * uLang::TInlineElementAllocator::ForElementType::GetInlineElements() const
```

AST · строки 551–554

```
553 Возвращает (ElementType*)InlineData
```

<a id="sym-1575669"></a>

## uLang::CArenaAllocator::CArenaAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 21 · prototype

```
UE_API uLang::CArenaAllocator::CArenaAllocator(uint32_t ArenaSize)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574745)

<a id="sym-1575670"></a>

## uLang::CArenaAllocator::~CArenaAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 22 · prototype

```
UE_API uLang::CArenaAllocator::~CArenaAllocator()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574746)

<a id="sym-1575671"></a>

## uLang::CArenaAllocator::Merge

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 24 · prototype

```
UE_API void uLang::CArenaAllocator::Merge(CArenaAllocator && Other)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574747)

<a id="sym-1575672"></a>

## uLang::CArenaAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 26 · prototype

```
void * uLang::CArenaAllocator::Allocate(uint32_t NumBytes)
```

[Разбор связанной реализации](symbols-1576.md#sym-1575678)

<a id="sym-1575673"></a>

## uLang::CArenaAllocator::DeallocateAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 27 · prototype

```
UE_API void uLang::CArenaAllocator::DeallocateAll()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574749)

<a id="sym-1575674"></a>

## uLang::CArenaAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 33 · prototype

```
UE_API void * uLang::CArenaAllocator::Allocate(const CAllocatorInstance * This,size_t NumBytes)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574748)

<a id="sym-1575675"></a>

## uLang::CArenaAllocator::Reallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 34 · prototype

```
UE_API void * uLang::CArenaAllocator::Reallocate(const CAllocatorInstance * This,void * Memory,size_t NumBytes)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574750)

<a id="sym-1575676"></a>

## uLang::CArenaAllocator::Deallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 35 · prototype

```
UE_API void uLang::CArenaAllocator::Deallocate(const CAllocatorInstance * This,void * Memory)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574751)

<a id="sym-1575677"></a>

## uLang::CArenaAllocator::AllocateNewArena

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 38 · prototype

```
UE_API void uLang::CArenaAllocator::AllocateNewArena()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574752)

Комментарий исходника

```
Get more memory
```

<a id="sym-1575678"></a>

## uLang::CArenaAllocator::Allocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/ArenaAllocator.h, строка 62 · function

```
void * uLang::CArenaAllocator::Allocate(uint32_t NumBytes)
```

AST · строки 62–84

```
64 Записывает в NumBytes значение AlignUp(NumBytes, Alignment)
66 Ветка препроцессора — #if ULANG_DO_CHECK
67   Вызывает ULANG_ASSERTF(NumBytes <= _ArenaSize, "Must not allocate a memory block larger than the arena size!")
70 Если (NumBytes > _BytesLeftInFirstArena)
72   Вызывает AllocateNewArena()
75 Объявляет — uint8_t * Memory = ((uint8_t *)(_First + 1)) + (_ArenaSize - _BytesLeftInFirstArena);
76 Обновляет _BytesLeftInFirstArena операцией -= с NumBytes
78 Ветка препроцессора — #if ULANG_DO_CHECK
79   Операция — ++_NumAllocations
80   Обновляет _BytesAllocatedTotal операцией += с NumBytes
83 Возвращает Memory
```

<a id="sym-1575679"></a>

## uLang::DefaultConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 32 · function

```
requires (!TIsZeroConstructType<ElementType>::Value)void uLang::DefaultConstructElements(void * Address,int32_t Count)
```

AST · строки 32–41

```
34 Объявляет — ElementType* Element = (ElementType*)Address;
35 Цикл с условием — while (Count > 0)
37   Операция — new (Element) ElementType
38   Операция — ++Element
39   Операция — --Count
```

<a id="sym-1575680"></a>

## uLang::DefaultConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 46 · function

```
requires (TIsZeroConstructType<ElementType>::Value)void uLang::DefaultConstructElements(void * Elements,int32_t Count)
```

AST · строки 46–52

```
48 Если (Count)
50   Вызывает memset(Elements, 0, sizeof(ElementType) * Count)
```

<a id="sym-1575681"></a>

## uLang::DestructElement

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 64 · function

```
requires (!std::is_trivially_destructible_v<ElementType>)void uLang::DestructElement(ElementType * Element)
```

AST с фрагментами · строки 64–70

```
67 Операция — using DestructItemsElementTypeTypedef = ElementType;
69 Вызывает Element->DestructItemsElementTypeTypedef::~DestructItemsElementTypeTypedef()
```

<a id="sym-1575682"></a>

## uLang::DestructElement

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 75 · function

```
requires (std::is_trivially_destructible_v<ElementType>)void uLang::DestructElement(ElementType * Element)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1575683"></a>

## uLang::DestructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 90 · function

```
requires (!std::is_trivially_destructible_v<ElementType>)void uLang::DestructElements(ElementType * Element,int32_t Count)
```

AST с фрагментами · строки 90–101

```
92 Цикл с условием — while (Count > 0)
95   Операция — using DestructItemsElementTypeTypedef = ElementType;
97   Вызывает Element->DestructItemsElementTypeTypedef::~DestructItemsElementTypeTypedef()
98   Операция — ++Element
99   Операция — --Count
```

<a id="sym-1575684"></a>

## uLang::DestructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 106 · function

```
requires (std::is_trivially_destructible_v<ElementType>)void uLang::DestructElements(ElementType * Elements,int32_t Count)
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1575685"></a>

## uLang::ConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 120 · function

```
requires (!TIsBitwiseConstructible<DestinationElementType,SourceElementType>::Value)void uLang::ConstructElements(void * Dest,const SourceElementType * Source,int32_t Count)
```

AST · строки 120–129

```
122 Цикл с условием — while (Count > 0)
124   Операция — new (Dest) DestinationElementType(*Source)
125   Операция — ++(DestinationElementType*&)Dest
126   Операция — ++Source
127   Операция — --Count
```

<a id="sym-1575686"></a>

## uLang::ConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 134 · function

```
requires (TIsBitwiseConstructible<DestinationElementType,SourceElementType>::Value)void uLang::ConstructElements(void * Dest,const SourceElementType * Source,int32_t Count)
```

AST · строки 134–140

```
136 Если (Count)
138   Вызывает memcpy(Dest, Source, sizeof(SourceElementType) * Count)
```

<a id="sym-1575687"></a>

## uLang::RelocateConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 153 · function

```
requires (!Private::TCanBitwiseRelocate<DestinationElementType,SourceElementType>::Value)void uLang::RelocateConstructElements(void * Dest,const SourceElementType * Source,int32_t Count)
```

AST с фрагментами · строки 153–165

```
155 Цикл с условием — while (Count > 0)
158   Операция — using RelocateConstructItemsElementTypeTypedef = SourceElementType;
160   Операция — new (Dest) DestinationElementType(*Source)
161   Операция — ++(DestinationElementType*&)Dest
162   Вызывает (Source++)->RelocateConstructItemsElementTypeTypedef::~RelocateConstructItemsElementTypeTypedef()
163   Операция — --Count
```

<a id="sym-1575688"></a>

## uLang::RelocateConstructElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 169 · function

```
requires (Private::TCanBitwiseRelocate<DestinationElementType,SourceElementType>::Value)void uLang::RelocateConstructElements(void * Dest,const SourceElementType * Source,int32_t Count)
```

AST · строки 169–182

```
178 Если (Count)
180   Вызывает memmove(Dest, Source, sizeof(SourceElementType) * Count)
```

<a id="sym-1575689"></a>

## uLang::CompareElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 187 · function

```
requires (TTypeTraits<ElementType>::IsBytewiseComparable)bool uLang::CompareElements(const ElementType * A,const ElementType * B,int32_t Count)
```

AST · строки 187–195

```
189 Если (Count)
191   Возвращает !memcmp(A, B, sizeof(ElementType) * Count)
194 Возвращает true
```

<a id="sym-1575690"></a>

## uLang::CompareElements

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Memory/MemoryOps.h, строка 200 · function

```
requires (!TTypeTraits<ElementType>::IsBytewiseComparable)bool uLang::CompareElements(const ElementType * A,const ElementType * B,int32_t Count)
```

AST · строки 200–215

```
202 Цикл с условием — while (Count > 0)
204   Если (!(*A == *B))
206     Возвращает false
209   Операция — ++A
210   Операция — ++B
211   Операция — --Count
214 Возвращает true
```

<a id="sym-1575691"></a>

## uLang::CArchive::CArchive

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 21 · prototype

```
uLang::CArchive::CArchive()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575692"></a>

## uLang::CArchive::~CArchive

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 22 · prototype

```
uLang::CArchive::~CArchive()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575693"></a>

## uLang::CArchive::CArchive

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 24 · prototype

```
uLang::CArchive::CArchive(const CArchive &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575694"></a>

## uLang::CArchive::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 25 · prototype

```
CArchive & uLang::CArchive::operator =(const CArchive & ArchiveToCopy)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575695"></a>

## uLang::CArchive::IsLoading

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 28 · function

```
bool uLang::CArchive::IsLoading() const
```

AST · строки 28–28

```
28 Возвращает _bIsLoading
```

<a id="sym-1575696"></a>

## uLang::CArchive::Serialize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 31 · prototype

```
void uLang::CArchive::Serialize(void * Data,int64_t NumBytes)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1575697"></a>

## uLang::operator <<

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 36 · function

```
requires (std::is_arithmetic_v<T>)CArchive & uLang::operator <<(CArchive & Ar,T & Value)
```

Границы Ctags · строки 36–36

```
36 Вызывает Ar.Serialize(&Value, sizeof(Value))
36 Возвращает Ar
```

<a id="sym-1575698"></a>

## uLang::operator <<

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 39 · function

```
CArchive & uLang::operator <<(CArchive & Ar,CUTF8String & Value)
```

Границы Ctags · строки 39–52

```
41 Объявляет — int32_t ByteLength = Value.ByteLen();
42 Операция — Ar << ByteLength
43 Если (Ar.IsLoading())
45   Записывает в Value значение CUTF8String(ByteLength, [&Ar, ByteLength](UTF8Char* Memory) { Ar.Serialize(Memory, ByteLength); })
47 Иначе
49   Вызывает Ar.Serialize((void*)Value.AsUTF8(), Value.ByteLen())
51 Возвращает Ar
```

<a id="sym-1575699"></a>

## uLang::CArchive::operator <<::__anon7f685f520102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 45 · function

```
uLang::CArchive::operator <<::__anon7f685f520102(UTF8Char* Memory)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [&Ar, ByteLength]
45 Вызывает Ar.Serialize(Memory, ByteLength)
```

<a id="sym-1575700"></a>

## uLang::operator <<

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 56 · function

```
CArchive & uLang::operator <<(CArchive & Ar,TOptional<T> & Value)
```

Границы Ctags · строки 56–69

```
58 Объявляет — EResult Result = Value.GetResult();
59 Операция — Ar << (int8_t&)Result
60 Если (Result == EResult::OK)
62   Если (Ar.IsLoading())
64     Вызывает Value.Emplace()
66   Операция — Ar << *Value
68 Возвращает Ar
```

<a id="sym-1575701"></a>

## uLang::operator <<

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Archive.h, строка 73 · function

```
CArchive & uLang::operator <<(CArchive & Ar,TArray<ElementType> & Value)
```

Границы Ctags · строки 73–86

```
75 Объявляет — int32_t NumElements = Value.Num();
76 Операция — Ar << NumElements
77 Если (Ar.IsLoading())
79   Вызывает Value.SetNum(NumElements)
81 Перебор — for (ElementType& Element : Value)
83   Операция — Ar << Element
85 Возвращает Ar
```

<a id="sym-1575702"></a>

## uLang::CheckedI64Negate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 36 · function

```
bool uLang::CheckedI64Negate(int64_t Rhs,int64_t * OutResult)
```

AST · строки 36–41

```
38 Объявляет — const bool bDidOverflow = (Rhs == Int64Min);
39 Записывает в *OutResult значение static_cast<int64_t>(~static_cast<uint64_t>(Rhs) + 1)
40 Возвращает !bDidOverflow
```

<a id="sym-1575703"></a>

## uLang::CheckedI64Abs

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 43 · function

```
bool uLang::CheckedI64Abs(int64_t Rhs,int64_t * OutResult)
```

AST · строки 43–55

```
45 Объявляет — int64_t Result = 0;
46 Объявляет — const bool bDidOverflow = (Rhs == Int64Min);
48 Если (!bDidOverflow)
50   Записывает в Result значение (Rhs >= 0) ? Rhs : -Rhs
53 Записывает в *OutResult значение Result
54 Возвращает !bDidOverflow
```

<a id="sym-1575704"></a>

## uLang::CheckedConvertI32I64

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 57 · function

```
bool uLang::CheckedConvertI32I64(int64_t Rhs,int32_t * OutResult)
```

AST · строки 57–64

```
59 Объявляет — const int32_t Result = (int32_t)Rhs;
60 Объявляет — const bool bDidOverflow = (Rhs < Int32Min) || (Rhs > Int32Max);
62 Записывает в *OutResult значение Result
63 Возвращает !bDidOverflow
```

<a id="sym-1575705"></a>

## uLang::CheckedI64Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 66 · function

```
bool uLang::CheckedI64Add(int64_t Lhs,int64_t Rhs,int64_t * OutResult)
```

AST · строки 66–79

```
72 Объявляет — const int64_t Result = (int64_t)((uint64_t)Lhs + (uint64_t)Rhs);
74 Объявляет — const bool bDidOverflow = ((Rhs >= 0) && (Result < Lhs)) || ((Lhs < 0) && (Result > Rhs));
77 Записывает в *OutResult значение Result
78 Возвращает !bDidOverflow
```

<a id="sym-1575706"></a>

## uLang::CheckedI64Subtract

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 81 · function

```
bool uLang::CheckedI64Subtract(int64_t Lhs,int64_t Rhs,int64_t * OutResult)
```

AST · строки 81–90

```
83 Объявляет — const int64_t Result = (int64_t)((uint64_t)Lhs - (uint64_t)Rhs);
85 Объявляет — const bool bDidOverflow = ((Rhs < 0) && (Result < Lhs)) || ((Rhs >= 0) && (Result > Lhs));
88 Записывает в *OutResult значение Result
89 Возвращает !bDidOverflow
```

<a id="sym-1575707"></a>

## uLang::CheckedI64Multiply

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 92 · function

```
bool uLang::CheckedI64Multiply(int64_t Lhs,int64_t Rhs,int64_t * OutResult)
```

AST · строки 92–139

```
95 Объявляет — const bool bIsLhsNegative = Lhs < 0;
96 Объявляет — const bool bIsRhsNegative = Rhs < 0;
97 Объявляет — const bool bIsResultNegative = bIsLhsNegative ^ bIsRhsNegative;
99 Объявляет — const uint64_t LhsMagnitude = bIsLhsNegative ? ~static_cast<uint64_t>(Lhs) + 1 : (uint64_t)Lhs;
100 Объявляет — const uint64_t RhsMagnitude = bIsRhsNegative ? ~static_cast<uint64_t>(Rhs) + 1 : (uint64_t)Rhs;
102 Объявляет — const uint64_t LhsLow = (uint64_t)(LhsMagnitude & 0xFFFFFFFF);
103 Объявляет — const uint64_t LhsHigh = (uint64_t)(LhsMagnitude >> 32);
105 Объявляет — const uint64_t RhsLow = (uint64_t)(RhsMagnitude & 0xFFFFFFFF);
106 Объявляет — const uint64_t RhsHigh = (uint64_t)(RhsMagnitude >> 32);
108 Объявляет — const uint64_t LowLow = LhsLow * RhsLow;
109 Объявляет — const uint64_t HighLow = LhsHigh * RhsLow;
110 Объявляет — const uint64_t LowHigh = LhsLow * RhsHigh;
111 Объявляет — const uint64_t HighHigh = LhsHigh * RhsHigh;
117 Объявляет — uint64_t DetectOverflow = (LowLow >> 32);
118 Обновляет DetectOverflow операцией += с HighLow
119 Обновляет DetectOverflow операцией += с LowHigh
120 Обновляет DetectOverflow операцией >>= с 32
121 Обновляет DetectOverflow операцией += с HighHigh
124 Объявляет — const uint64_t SolveLowMagnitude = LhsMagnitude*RhsMagnitude;
126 Если (bIsResultNegative && (SolveLowMagnitude > 9223372036854775808ULL))
128   Записывает в DetectOverflow значение 1
130 Иначе
130   Если (!bIsResultNegative && (SolveLowMagnitude > 9223372036854775807ULL))
132     Записывает в DetectOverflow значение 1
135 Объявляет — const int64_t Result = bIsResultNegative ? ~SolveLowMagnitude + 1 : SolveLowMagnitude;
137 Записывает в *OutResult значение Result
138 Возвращает (DetectOverflow == 0)
```

<a id="sym-1575708"></a>

## uLang::CheckedI64Divide

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 141 · function

```
bool uLang::CheckedI64Divide(int64_t Lhs,int64_t Rhs,int64_t * OutResult)
```

AST · строки 141–154

```
143 Объявляет — int64_t Result = 0;
145 Объявляет — const bool bDidOverflow = (Lhs == Int64Min) && (Rhs == -1LL);
147 Если (!bDidOverflow)
149   Записывает в Result значение Lhs / Rhs
152 Записывает в *OutResult значение Result
153 Возвращает !bDidOverflow
```

<a id="sym-1575709"></a>

## uLang::CheckedI64Modulo

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 156 · function

```
bool uLang::CheckedI64Modulo(int64_t Lhs,int64_t Rhs,int64_t * OutResult)
```

AST · строки 156–169

```
158 Объявляет — int64_t Result = 0;
160 Объявляет — const bool bDidOverflow = (Lhs == Int64Min) && (Rhs == -1LL);
162 Если (!bDidOverflow)
164   Записывает в Result значение Lhs % Rhs
167 Записывает в *OutResult значение Result
168 Возвращает !bDidOverflow
```

<a id="sym-1575710"></a>

## uLang::IsFactor

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 171 · function

```
bool uLang::IsFactor(int64_t Left,int64_t Right)
```

AST · строки 171–173

```
172 Возвращает !(Right % Left)
```

<a id="sym-1575711"></a>

## uLang::SameSign

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 175 · function

```
bool uLang::SameSign(int64_t Left,int64_t Right)
```

AST · строки 175–177

```
176 Возвращает (Left ^ Right) >= 0
```

<a id="sym-1575712"></a>

## uLang::CheckedI64DivideAndRoundUp

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 179 · function

```
TOptional<int64_t> uLang::CheckedI64DivideAndRoundUp(int64_t Left,int64_t Right)
```

AST · строки 179–187

```
180 Если (Left == Int64Min && Right == -1)
182   Возвращает {}
184 Объявляет — bool bIsNotFactor = !IsFactor(Right, Left);
185 Объявляет — bool bSameSign = SameSign(Left, Right);
186 Возвращает (Left / Right) + (bIsNotFactor & bSameSign)
```

<a id="sym-1575713"></a>

## uLang::CheckedI64DivideAndRoundDown

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Arithmetic.h, строка 189 · function

```
TOptional<int64_t> uLang::CheckedI64DivideAndRoundDown(int64_t Left,int64_t Right)
```

AST · строки 189–197

```
190 Если (Left == Int64Min && Right == -1)
192   Возвращает {}
194 Объявляет — bool bIsNotFactor = !IsFactor(Right, Left);
195 Объявляет — bool bNotSameSign = !SameSign(Left, Right);
196 Возвращает (Left / Right) - (bIsNotFactor & bNotSameSign)
```

<a id="sym-1575714"></a>

## uLang::CCRC16::Generate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/CRC.h, строка 20 · function

```
uint16_t uLang::CCRC16::Generate(const uint8_t * Begin,const uint8_t * End,uint16_t PrevCRC=0)
```

AST · строки 20–29

```
22 Объявляет — const uint16_t* Table = _Table;
23 Объявляет — uint16_t CRC = PrevCRC;
24 Цикл с условием — while (Begin < End)
26   Записывает в CRC значение (CRC >> 8) ^ Table[(CRC ^ *Begin++) & 0xff]
28 Возвращает CRC
```

<a id="sym-1575715"></a>

## uLang::CCRC32::Generate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/CRC.h, строка 46 · function

```
uint32_t uLang::CCRC32::Generate(const uint8_t * Begin,const uint8_t * End,uint32_t PrevCRC=0)
```

AST · строки 46–55

```
48 Объявляет — const uint32_t* Table = _Table;
49 Объявляет — uint32_t CRC = PrevCRC;
50 Цикл с условием — while (Begin < End)
52   Записывает в CRC значение (CRC >> 8) ^ Table[(CRC ^ *Begin++) & 0xff]
54 Возвращает CRC
```

<a id="sym-1575716"></a>

## uLang::CCRC64::GenerateSlow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/CRC.h, строка 71 · prototype

```
uint64_t uLang::CCRC64::GenerateSlow(const uint8_t * Begin,const uint8_t * End,uint64_t PrevCRC=0)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574757)

Комментарий исходника

```
Generate CRC64 from a string of bytes - slow but needs no table
You can compute the CRC of two concatenated strings by computing the CRC of the first string,
then passing the result into the PrevCRC argument when computing the CRC of the second string
```

<a id="sym-1575717"></a>

## uLang::Enum_HasAllFlags

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/EnumUtils.h, строка 20 · function

```
bool uLang::Enum_HasAllFlags(Enum Flags,Enum Contains)
```

AST · строки 20–23

```
22 Возвращает (((__underlying_type(Enum))Flags) & (__underlying_type(Enum))Contains) == ((__underlying_type(Enum))Contains)
```

<a id="sym-1575718"></a>

## uLang::Enum_HasAnyFlags

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/EnumUtils.h, строка 26 · function

```
bool uLang::Enum_HasAnyFlags(Enum Flags,Enum Contains)
```

AST · строки 26–29

```
28 Возвращает (((__underlying_type(Enum))Flags) & (__underlying_type(Enum))Contains) != 0
```

<a id="sym-1575719"></a>

## uLang::TEventRegistrar::Subscribe

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 35 · function

```
requires (!TIsTFunction<typename TDecay<FunctorType>::Type>::Value && Private::TFuncCanBindToFunctor<void (ParamTypes...),FunctorType>::Value)SubscriberId uLang::TEventRegistrar::Subscribe(FunctorType && InFunc)
```

AST · строки 35–39

```
37 Вызывает _Listeners.Emplace(SRegisteredListener{ _NextId, FunctionType(InFunc) })
38 Возвращает _NextId++
```

<a id="sym-1575720"></a>

## uLang::TEventRegistrar::Subscribe

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 41 · function

```
SubscriberId uLang::TEventRegistrar::Subscribe(const FunctionType & Listener)
```

AST · строки 41–45

```
43 Вызывает _Listeners.Emplace(SRegisteredListener{ _NextId, Listener })
44 Возвращает _NextId++
```

<a id="sym-1575721"></a>

## uLang::TEventRegistrar::Unsubscribe

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 47 · function

```
bool uLang::TEventRegistrar::Unsubscribe(const SubscriberId ListenerId)
```

AST · строки 47–60

```
49 Объявляет — const int32_t FoundIndex = _Listeners.IndexOfByPredicate([ListenerId](const TEventRegistrar<ParamTypes ...>::SRegisteredListener& Listener)->bool { return (Listener._Id == ListenerId); } );
55 Если (FoundIndex != uLang::IndexNone)
57   Вызывает _Listeners.RemoveAtSwap(FoundIndex)
59 Возвращает (FoundIndex != uLang::IndexNone)
```

<a id="sym-1575722"></a>

## uLang::TEventRegistrar::Unsubscribe::__anon13ab20520102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 50 · function

```
bool uLang::TEventRegistrar::Unsubscribe::__anon13ab20520102(const TEventRegistrar<ParamTypes ...>::SRegisteredListener& Listener)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [ListenerId]
51 Возвращает (Listener._Id == ListenerId)
```

<a id="sym-1575723"></a>

## uLang::TEventRegistrar::IsBound

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 62 · function

```
bool uLang::TEventRegistrar::IsBound() const
```

AST · строки 62–69

```
64 Возвращает uLang::IndexNone != _Listeners.IndexOfByPredicate([](const TEventRegistrar<ParamTypes ...>::SRegisteredListener& Listener)->bool { return (bool)(Listener._Callback); } )
```

<a id="sym-1575724"></a>

## uLang::TEventRegistrar::IsBound::__anon13ab20520202

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 65 · function

```
bool uLang::TEventRegistrar::IsBound::__anon13ab20520202(const TEventRegistrar<ParamTypes ...>::SRegisteredListener& Listener)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает (bool)(Listener._Callback)
```

<a id="sym-1575725"></a>

## uLang::TEventRegistrar::Num

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 71 · function

```
int32_t uLang::TEventRegistrar::Num() const
```

Возвращает результат _Listeners.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает _Listeners.Num()
```

<a id="sym-1575726"></a>

## uLang::TEventRegistrar::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 76 · function

```
void uLang::TEventRegistrar::Reset()
```

Передаёт управление _Listeners.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает _Listeners.Empty()
```

<a id="sym-1575727"></a>

## uLang::TEventRegistrar::TEventRegistrar

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 82 · function

```
uLang::TEventRegistrar::TEventRegistrar()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1575728"></a>

## uLang::TEvent::Broadcast

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Event.h, строка 106 · function

```
void uLang::TEvent::Broadcast(ParamTypes...Params)
```

AST · строки 106–115

```
108 Перебор — for (const typename Registrar::SRegisteredListener& Listener : Registrar::_Listeners)
110   Если (Listener._Callback)
112     Вызывает Listener._Callback(Params...)
```

<a id="sym-1575729"></a>

## uLang::AssertExpectedFloatingPointState

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/FloatingPointState.h, строка 11 · prototype

```
void uLang::AssertExpectedFloatingPointState()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574764)

Комментарий исходника

```
Asserts that the active FP state is what is expected (IEEE compliant, round to nearest)
```

<a id="sym-1575730"></a>

## uLang::SetProblematicFloatingPointStateForTesting

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/FloatingPointState.h, строка 15 · prototype

```
void uLang::SetProblematicFloatingPointStateForTesting()
```

Комментарий исходника

```
Sets machine floating point state to problematic values (round to zero, flush-to-zero on).
Intended for FP state save/restore tests.
```

<a id="sym-1575731"></a>

## uLang::CFloatStateSaveRestore::CFloatStateSaveRestore

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/FloatingPointState.h, строка 22 · prototype

```
uLang::CFloatStateSaveRestore::CFloatStateSaveRestore()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574766)

<a id="sym-1575732"></a>

## uLang::CFloatStateSaveRestore::~CFloatStateSaveRestore

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/FloatingPointState.h, строка 23 · prototype

```
uLang::CFloatStateSaveRestore::~CFloatStateSaveRestore()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574768)

<a id="sym-1575733"></a>

## uLang::CFloatStateCheckOnly::CFloatStateCheckOnly

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/FloatingPointState.h, строка 36 · function

```
uLang::CFloatStateCheckOnly::CFloatStateCheckOnly()
```

Передаёт управление AssertExpectedFloatingPointState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает AssertExpectedFloatingPointState()
```

<a id="sym-1575734"></a>

## uLang::CMath::Max

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 19 · function

```
T uLang::CMath::Max(const T A,const T B)
```

AST · строки 19–22

```
21 Возвращает (A>=B) ? A : B
```

<a id="sym-1575735"></a>

## uLang::CMath::Min

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 26 · function

```
T uLang::CMath::Min(const T A,const T B)
```

AST · строки 26–29

```
28 Возвращает (A<=B) ? A : B
```

<a id="sym-1575736"></a>

## uLang::CMath::Clamp

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 33 · function

```
T uLang::CMath::Clamp(const T X,const T Min,const T Max)
```

AST · строки 33–36

```
35 Возвращает X < Min ? Min : (X < Max ? X : Max)
```

<a id="sym-1575737"></a>

## uLang::CMath::IsPowerOf2

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 40 · function

```
bool uLang::CMath::IsPowerOf2(const T X)
```

AST · строки 40–43

```
42 Возвращает X > 0 && (X & (X - 1)) == 0
```

<a id="sym-1575738"></a>

## uLang::CMath::Loge

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 46 · function

```
float uLang::CMath::Loge(float Value)
```

AST · строки 46–49

```
48 Возвращает ::logf(Value)
```

<a id="sym-1575739"></a>

## uLang::CMath::Extensionalize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 51 · prototype

```
double uLang::CMath::Extensionalize(double Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574769)

<a id="sym-1575740"></a>

## uLang::CMath::ToFloat

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 53 · prototype

```
double uLang::CMath::ToFloat(int64_t Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574770)

<a id="sym-1575741"></a>

## uLang::CMath::FloatAdd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 58 · prototype

```
double uLang::CMath::FloatAdd(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574771)

Комментарий исходника

```
Arithmetic operations in a non-fast-math environment (IEEE compliant).
These can (mostly) be removed when callers are guaranteed to not be
compiled with fast-math or similar enabled.
```

<a id="sym-1575742"></a>

## uLang::CMath::FloatSubtract

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 59 · prototype

```
double uLang::CMath::FloatSubtract(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574772)

<a id="sym-1575743"></a>

## uLang::CMath::FloatMultiply

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 60 · prototype

```
double uLang::CMath::FloatMultiply(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574773)

<a id="sym-1575744"></a>

## uLang::CMath::FloatDivide

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 61 · prototype

```
double uLang::CMath::FloatDivide(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574774)

<a id="sym-1575745"></a>

## uLang::CMath::ReinterpretInt64AsDouble

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 64 · function

```
double uLang::CMath::ReinterpretInt64AsDouble(uint64_t Int)
```

AST · строки 64–70

```
66 Операция — static_assert(sizeof(double) == sizeof(uint64_t));
67 Объявляет — double Result;
68 Вызывает memcpy(&Result, &Int, sizeof(double))
69 Возвращает Result
```

<a id="sym-1575746"></a>

## uLang::CMath::FloatNaN

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 71 · function

```
double uLang::CMath::FloatNaN()
```

Возвращает результат ReinterpretInt64AsDouble с аргументами 0x7ff8'0000'0000'0000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает ReinterpretInt64AsDouble(0x7ff8'0000'0000'0000)
```

<a id="sym-1575747"></a>

## uLang::CMath::FloatInfinity

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 72 · function

```
double uLang::CMath::FloatInfinity()
```

Возвращает результат ReinterpretInt64AsDouble с аргументами 0x7ff0'0000'0000'0000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает ReinterpretInt64AsDouble(0x7ff0'0000'0000'0000)
```

<a id="sym-1575748"></a>

## uLang::CMath::FloatIsFinite

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 75 · prototype

```
bool uLang::CMath::FloatIsFinite(double Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574775)

Комментарий исходника

```
Predicates for different FP specials.
```

<a id="sym-1575749"></a>

## uLang::CMath::FloatIsInfinite

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 76 · prototype

```
bool uLang::CMath::FloatIsInfinite(double Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574776)

<a id="sym-1575750"></a>

## uLang::CMath::FloatIsNaN

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 77 · prototype

```
bool uLang::CMath::FloatIsNaN(double Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574777)

<a id="sym-1575751"></a>

## uLang::CMath::FloatEqual

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 81 · prototype

```
bool uLang::CMath::FloatEqual(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574778)

Комментарий исходника

```
We use an ordering relationship different from the default IEEE float
ordering (because we require NaNs to compare equal to each other).
```

<a id="sym-1575752"></a>

## uLang::CMath::FloatLess

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 82 · prototype

```
bool uLang::CMath::FloatLess(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574779)

<a id="sym-1575753"></a>

## uLang::CMath::FloatLessEqual

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 83 · prototype

```
bool uLang::CMath::FloatLessEqual(double Left,double Right)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574780)

<a id="sym-1575754"></a>

## uLang::CMath::FloatNotEqual

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 87 · function

```
bool uLang::CMath::FloatNotEqual(double Left,double Right)
```

AST · строки 87–90

```
89 Возвращает !FloatEqual(Left, Right)
```

<a id="sym-1575755"></a>

## uLang::CMath::FloatGreater

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 92 · function

```
bool uLang::CMath::FloatGreater(double Left,double Right)
```

Возвращает результат FloatLess с аргументами Right, Left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FloatLess(Right, Left)
```

<a id="sym-1575756"></a>

## uLang::CMath::FloatGreaterEqual

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 97 · function

```
bool uLang::CMath::FloatGreaterEqual(double Left,double Right)
```

Возвращает результат FloatLessEqual с аргументами Right, Left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FloatLessEqual(Right, Left)
```

<a id="sym-1575757"></a>

## uLang::CMath::FloatRanking

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/MathUtils.h, строка 115 · prototype

```
int64_t uLang::CMath::FloatRanking(double Value)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574781)

Комментарий исходника

```
Ranking function that turns a double into an int64 that defines a total order
compatible with the ordering implied for floats, to be precise

FloatLess(a,b)  =>  FloatRanking(a) < FloatRanking(b)
FloatEqual(a,b) <=> FloatRanking(a) == FloatRanking(b)

For FloatLess(a,b), we only have implication in one direction because when a single
NaN is involved, the strict "less" ordering relationship is partial. In the total
order implied by FloatRanking, NaN compares larger than all other floats. Unlike
normal IEEE semantics, NaNs compare equal to each other in our ordering, so for
FloatEqual we have full equivalence.

FloatRanking can be used directly or as a key for sorted maps and hashes.
```

<a id="sym-1575758"></a>

## uLang::TOptional::TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 27 · function

```
uLang::TOptional::TOptional(const OptionalType & Value)
```

AST · строки 27–31

```
29 Операция — new(&_Value.Get()) OptionalType(Value)
30 Записывает в _Result значение EResult::OK
```

<a id="sym-1575759"></a>

## uLang::TOptional::TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 32 · function

```
uLang::TOptional::TOptional(OptionalType && Value)
```

AST · строки 32–36

```
34 Операция — new(&_Value.Get()) OptionalType(uLang::MoveIfPossible(Value))
35 Записывает в _Result значение EResult::OK
```

<a id="sym-1575760"></a>

## uLang::TOptional::TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 39 · function

```
uLang::TOptional::TOptional(EResult Result=EResult::Unspecified)
```

AST · строки 39–43

```
40 Инициализирует — : _Result(Result)
42 Вызывает ULANG_ASSERTF(Result != EResult::OK, "Must not initialize TOptional with EResult::OK without also providing a value.")
```

<a id="sym-1575761"></a>

## uLang::TOptional::~TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 45 · function

```
uLang::TOptional::~TOptional()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Reset()
```

<a id="sym-1575762"></a>

## uLang::TOptional::TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 51 · function

```
uLang::TOptional::TOptional(const TOptional & Value)
```

AST · строки 51–58

```
52 Инициализирует — : _Result(Value._Result)
54 Если (Value._Result == EResult::OK)
56   Операция — new(&_Value.Get()) OptionalType(Value._Value.Get())
```

<a id="sym-1575763"></a>

## uLang::TOptional::TOptional

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 59 · function

```
uLang::TOptional::TOptional(TOptional && Value)
```

AST · строки 59–66

```
60 Инициализирует — : _Result(Value._Result)
62 Если (Value._Result == EResult::OK)
64   Операция — new(&_Value.Get()) OptionalType(uLang::MoveIfPossible(Value._Value.Get()))
```

<a id="sym-1575764"></a>

## uLang::TOptional::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 68 · function

```
TOptional & uLang::TOptional::operator =(const TOptional & Value)
```

Границы Ctags · строки 68–80

```
70 Если (&Value != this)
72   Вызывает Reset()
73   Записывает в _Result значение Value._Result
74   Если (Value._Result == EResult::OK)
76     Операция — new(&_Value.Get()) OptionalType(Value._Value.Get())
79 Возвращает *this
```

<a id="sym-1575765"></a>

## uLang::TOptional::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 81 · function

```
TOptional & uLang::TOptional::operator =(TOptional && Value)
```

Границы Ctags · строки 81–93

```
83 Если (&Value != this)
85   Вызывает Reset()
86   Записывает в _Result значение Value._Result
87   Если (Value._Result == EResult::OK)
89     Операция — new(&_Value.Get()) OptionalType(uLang::MoveIfPossible(Value._Value.Get()))
92 Возвращает *this
```

<a id="sym-1575766"></a>

## uLang::TOptional::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 95 · function

```
TOptional & uLang::TOptional::operator =(const OptionalType & Value)
```

Границы Ctags · строки 95–104

```
97 Если (&Value != &_Value.Get())
99   Вызывает Reset()
100   Операция — new(&_Value.Get()) OptionalType(Value)
101   Записывает в _Result значение EResult::OK
103 Возвращает *this
```

<a id="sym-1575767"></a>

## uLang::TOptional::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 105 · function

```
TOptional & uLang::TOptional::operator =(OptionalType && Value)
```

Границы Ctags · строки 105–114

```
107 Если (&Value != &_Value.Get())
109   Вызывает Reset()
110   Операция — new(&_Value.Get()) OptionalType(uLang::MoveIfPossible(Value))
111   Записывает в _Result значение EResult::OK
113 Возвращает *this
```

<a id="sym-1575768"></a>

## uLang::TOptional::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 116 · function

```
void uLang::TOptional::Reset()
```

AST с фрагментами · строки 116–125

```
118 Если (_Result == EResult::OK)
121   Операция — using OptionalDestructOptionalType = OptionalType;
122   Вызывает _Value.Get().OptionalDestructOptionalType::~OptionalDestructOptionalType()
123   Записывает в _Result значение EResult::Unspecified
```

<a id="sym-1575769"></a>

## uLang::TOptional::Emplace

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 128 · function

```
void uLang::TOptional::Emplace(ArgsType &&...Args)
```

AST · строки 128–133

```
130 Вызывает Reset()
131 Операция — new(&_Value.Get()) OptionalType(ForwardArg<ArgsType>(Args)...)
132 Записывает в _Result значение EResult::OK
```

<a id="sym-1575770"></a>

## uLang::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 135 · function

```
bool uLang::operator ==(const TOptional & lhs,const TOptional & rhs)
```

AST · строки 135–146

```
137 Если (lhs._Result != rhs._Result)
139   Возвращает false
141 Если (lhs._Result != EResult::OK)
143   Возвращает true
145 Возвращает lhs._Value.Get() == rhs._Value.Get()
```

<a id="sym-1575771"></a>

## uLang::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 148 · function

```
bool uLang::operator !=(const TOptional & lhs,const TOptional & rhs)
```

AST · строки 148–159

```
150 Если (lhs._Result != rhs._Result)
152   Возвращает true
154 Если (lhs._Result != EResult::OK)
156   Возвращает false
158 Возвращает lhs._Value.Get() != rhs._Value.Get()
```

<a id="sym-1575772"></a>

## uLang::TOptional::IsSet

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 162 · function

```
bool uLang::TOptional::IsSet() const
```

Результат определяет оператор == для левого операнда _Result и правого операнда EResult::OK.

AST · строки 162–162

```
162 Возвращает _Result == EResult::OK
```

<a id="sym-1575773"></a>

## uLang::TOptional::GetResult

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 163 · function

```
EResult uLang::TOptional::GetResult() const
```

AST · строки 163–163

```
163 Возвращает _Result
```

<a id="sym-1575774"></a>

## uLang::TOptional::operator bool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 164 · function

```
uLang::TOptional::operator bool() const
```

Результат определяет оператор == для левого операнда _Result и правого операнда EResult::OK.

Границы Ctags · строки 164–164

```
164 Возвращает _Result == EResult::OK
```

<a id="sym-1575775"></a>

## uLang::TOptional::operator OptionalType*

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 166 · function

```
uLang::TOptional::operator OptionalType*()
```

Границы Ctags · строки 166–166

```
166 Возвращает IsSet() ? &_Value.Get() : nullptr
```

<a id="sym-1575776"></a>

## uLang::TOptional::operator const OptionalType*

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 167 · function

```
uLang::TOptional::operator const OptionalType*() const
```

Границы Ctags · строки 167–167

```
167 Возвращает IsSet() ? &_Value.Get() : nullptr
```

<a id="sym-1575777"></a>

## uLang::TOptional::GetValue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 170 · function

```
const OptionalType & uLang::TOptional::GetValue() const
```

Границы Ctags · строки 170–170

```
170 Вызывает ULANG_ASSERTF(IsSet(), "It is an error to call GetValue() on an unset TOptional. Please either assert IsSet() or use Get(DefaultValue) instead.")
170 Возвращает _Value.Get()
```

<a id="sym-1575778"></a>

## uLang::TOptional::GetValue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 171 · function

```
OptionalType & uLang::TOptional::GetValue()
```

Границы Ctags · строки 171–171

```
171 Вызывает ULANG_ASSERTF(IsSet(), "It is an error to call GetValue() on an unset TOptional. Please either assert IsSet() or use Get(DefaultValue) instead.")
171 Возвращает _Value.Get()
```

<a id="sym-1575779"></a>

## uLang::TOptional::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 174 · function

```
const OptionalType & uLang::TOptional::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–174

```
174 Возвращает GetValue()
```

<a id="sym-1575780"></a>

## uLang::TOptional::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 175 · function

```
OptionalType & uLang::TOptional::operator *()
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–175

```
175 Возвращает GetValue()
```

<a id="sym-1575781"></a>

## uLang::TOptional::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 177 · function

```
const OptionalType * uLang::TOptional::operator ->() const
```

AST · строки 177–177

```
177 Возвращает &GetValue()
```

<a id="sym-1575782"></a>

## uLang::TOptional::operator ->

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 178 · function

```
OptionalType * uLang::TOptional::operator ->()
```

AST · строки 178–178

```
178 Возвращает &GetValue()
```

<a id="sym-1575783"></a>

## uLang::TOptional::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Optional.h, строка 181 · function

```
const OptionalType & uLang::TOptional::Get(const OptionalType & DefaultValue) const
```

Границы Ctags · строки 181–181

```
181 Возвращает IsSet() ? _Value.Get() : DefaultValue
```

<a id="sym-1575784"></a>

## uLang::CRandomStream::CRandomStream

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 20 · function

```
uLang::CRandomStream::CRandomStream(int32_t Seed=0)
```

AST · строки 20–22

```
21 Инициализирует — : _Seed(Seed)
22 Пустое тело функции.
```

<a id="sym-1575785"></a>

## uLang::CRandomStream::Initialize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 28 · function

```
void uLang::CRandomStream::Initialize(int32_t Seed)
```

AST · строки 28–31

```
30 Записывает в _Seed значение uint32_t(Seed)
```

<a id="sym-1575786"></a>

## uLang::CRandomStream::RandRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 34 · function

```
int32_t uLang::CRandomStream::RandRange(int32_t Min,int32_t Max)
```

AST · строки 34–40

```
36 Вызывает MutateSeed()
38 Объявляет — const int64_t Range = int64_t(Max) - int64_t(Min) + 1;
39 Возвращает Min + uint32_t(Range == 0 ? 0 : (int64_t(_Seed) % Range))
```

<a id="sym-1575787"></a>

## uLang::CRandomStream::FRandRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 43 · function

```
float uLang::CRandomStream::FRandRange(float Min,float Max)
```

AST · строки 43–52

```
45 Вызывает MutateSeed()
47 Объявляет — uint32_t UnitFractionAsInt = 0x3F800000U | (_Seed >> 9);
48 Объявляет — float UnitFraction;
49 Вызывает memcpy(&UnitFraction, &UnitFractionAsInt, sizeof(float))
51 Возвращает Min + (UnitFraction - 1.0f) * (Max - Min)
```

<a id="sym-1575788"></a>

## uLang::CRandomStream::RandBool

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 55 · function

```
bool uLang::CRandomStream::RandBool()
```

AST · строки 55–59

```
57 Вызывает MutateSeed()
58 Возвращает !!(_Seed & 1)
```

<a id="sym-1575789"></a>

## uLang::CRandomStream::MutateSeed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/RandomStream.h, строка 64 · function

```
void uLang::CRandomStream::MutateSeed()
```

AST · строки 64–67

```
66 Записывает в _Seed значение (_Seed * 196314165U) + 907633515U
```

<a id="sym-1575790"></a>

## uLang::InterlockedCompareExchange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Threading.h, строка 17 · function

```
uint32_t uLang::InterlockedCompareExchange(volatile uint32_t * Value,uint32_t ReplaceWithThis,uint32_t IfEqualToThis)
```

Возвращает результат __sync_val_compare_and_swap с аргументами Value, IfEqualToThis, ReplaceWithThis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает __sync_val_compare_and_swap(Value, IfEqualToThis, ReplaceWithThis)
```

<a id="sym-1575791"></a>

## uLang::InterlockedCompareExchange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Threading.h, строка 22 · function

```
void * uLang::InterlockedCompareExchange(void * volatile * Value,void * ReplaceWithThis,void * IfEqualToThis)
```

Возвращает результат __sync_val_compare_and_swap с аргументами Value, IfEqualToThis, ReplaceWithThis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает __sync_val_compare_and_swap(Value, IfEqualToThis, ReplaceWithThis)
```

<a id="sym-1575792"></a>

## uLang::TDisambiguater::TDisambiguater

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 25 · function

```
uLang::TDisambiguater::TDisambiguater()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1575793"></a>

## uLang::FNull::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 33 · function

```
bool uLang::FNull::operator ==(const FNull &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1575794"></a>

## uLang::FNull::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 38 · function

```
bool uLang::FNull::operator !=(const FNull &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-1575795"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 56 · function

```
uLang::TUnion::TUnion()
```

AST · строки 56–58

```
57 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
58 Пустое тело функции.
```

<a id="sym-1575796"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 61 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeA>::ParamType InValue,TDisambiguater<0> Disambiguater=TDisambiguater<0> ())
```

AST · строки 61–65

```
62 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
64 Вызывает SetSubtype<TypeA>(InValue)
```

<a id="sym-1575797"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 68 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeB>::ParamType InValue,TDisambiguater<1> Disambiguater=TDisambiguater<1> ())
```

AST · строки 68–72

```
69 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
71 Вызывает SetSubtype<TypeB>(InValue)
```

<a id="sym-1575798"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 75 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeC>::ParamType InValue,TDisambiguater<2> Disambiguater=TDisambiguater<2> ())
```

AST · строки 75–79

```
76 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
78 Вызывает SetSubtype<TypeC>(InValue)
```

<a id="sym-1575799"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 82 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeD>::ParamType InValue,TDisambiguater<3> Disambiguater=TDisambiguater<3> ())
```

AST · строки 82–86

```
83 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
85 Вызывает SetSubtype<TypeD>(InValue)
```

<a id="sym-1575800"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 89 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeE>::ParamType InValue,TDisambiguater<4> Disambiguater=TDisambiguater<4> ())
```

AST · строки 89–93

```
90 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
92 Вызывает SetSubtype<TypeE>(InValue)
```

<a id="sym-1575801"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 96 · function

```
uLang::TUnion::TUnion(typename TCallTraits<TypeF>::ParamType InValue,TDisambiguater<5> Disambiguater=TDisambiguater<5> ())
```

AST · строки 96–100

```
97 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
99 Вызывает SetSubtype<TypeF>(InValue)
```

<a id="sym-1575802"></a>

## uLang::TUnion::TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 103 · function

```
uLang::TUnion::TUnion(const TUnion & Other)
```

AST · строки 103–107

```
104 Инициализирует — : CurrentSubtypeIndex(uint8_t(-1))
106 Записывает в *this значение Other
```

<a id="sym-1575803"></a>

## uLang::TUnion::~TUnion

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 110 · function

```
uLang::TUnion::~TUnion()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–114

```
113 Вызывает Reset()
```

<a id="sym-1575804"></a>

## uLang::TUnion::HasSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 118 · function

```
bool uLang::TUnion::HasSubtype() const
```

AST · строки 118–126

```
121 Объявляет — int32_t SubtypeIndex;
122 Объявляет — const Subtype* SubtypeValuePointer;
123 Вызывает GetSubtypeIndexAndReference<Subtype, const Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
125 Возвращает CurrentSubtypeIndex == SubtypeIndex
```

<a id="sym-1575805"></a>

## uLang::TUnion::ResetSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 130 · function

```
void uLang::TUnion::ResetSubtype()
```

AST · строки 130–145

```
133 Объявляет — int32_t SubtypeIndex;
134 Объявляет — Subtype* SubtypeValuePointer;
135 Вызывает GetSubtypeIndexAndReference<Subtype, Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
138 Если (CurrentSubtypeIndex == SubtypeIndex)
140   Записывает в CurrentSubtypeIndex значение uint8_t(-1)
143   Вызывает SubtypeValuePointer->~Subtype()
```

<a id="sym-1575806"></a>

## uLang::TUnion::GetSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 149 · function

```
const Subtype & uLang::TUnion::GetSubtype() const
```

Границы Ctags · строки 149–160

```
152 Объявляет — int32_t SubtypeIndex;
153 Объявляет — const Subtype* SubtypeValuePointer;
154 Вызывает GetSubtypeIndexAndReference<Subtype, const Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
157 Вызывает ULANG_ASSERTF(CurrentSubtypeIndex == SubtypeIndex, "Union is not of this type")
159 Возвращает *SubtypeValuePointer
```

<a id="sym-1575807"></a>

## uLang::TUnion::GetSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 164 · function

```
Subtype & uLang::TUnion::GetSubtype()
```

Границы Ctags · строки 164–175

```
167 Объявляет — int32_t SubtypeIndex;
168 Объявляет — Subtype* SubtypeValuePointer;
169 Вызывает GetSubtypeIndexAndReference<Subtype, Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
172 Вызывает ULANG_ASSERTF(CurrentSubtypeIndex == SubtypeIndex, "Union is not of this type")
174 Возвращает *SubtypeValuePointer
```

<a id="sym-1575808"></a>

## uLang::TUnion::SetSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 179 · function

```
Subtype * uLang::TUnion::SetSubtype(typename TCallTraits<Subtype>::ParamType NewValue)
```

AST · строки 179–191

```
181 Объявляет — int32_t SubtypeIndex;
182 Объявляет — Subtype* SubtypeValuePointer;
183 Вызывает GetSubtypeIndexAndReference<Subtype, Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
185 Вызывает Reset()
187 Операция — new(SubtypeValuePointer) Subtype(NewValue)
189 Записывает в CurrentSubtypeIndex значение (uint8_t)SubtypeIndex
190 Возвращает SubtypeValuePointer
```

<a id="sym-1575809"></a>

## uLang::TUnion::GetCurrentSubtypeIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 194 · function

```
uint8_t uLang::TUnion::GetCurrentSubtypeIndex() const
```

AST · строки 194–197

```
196 Возвращает CurrentSubtypeIndex
```

<a id="sym-1575810"></a>

## uLang::TUnion::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 200 · function

```
void uLang::TUnion::Reset()
```

AST · строки 200–213

```
202 Выбор ветви — switch (CurrentSubtypeIndex)
204   Ветка uint8_t(-1)
204     Выходит из ближайшего цикла или switch — break;
205   Ветка 0
205     Вызывает ResetSubtype<TypeA>()
205     Выходит из ближайшего цикла или switch — break;
206   Ветка 1
206     Вызывает ResetSubtype<TypeB>()
206     Выходит из ближайшего цикла или switch — break;
207   Ветка 2
207     Вызывает ResetSubtype<TypeC>()
207     Выходит из ближайшего цикла или switch — break;
208   Ветка 3
208     Вызывает ResetSubtype<TypeD>()
208     Выходит из ближайшего цикла или switch — break;
209   Ветка 4
209     Вызывает ResetSubtype<TypeE>()
209     Выходит из ближайшего цикла или switch — break;
210   Ветка 5
210     Вызывает ResetSubtype<TypeF>()
210     Выходит из ближайшего цикла или switch — break;
211   Ветка default
211     Вызывает FatalErrorUndefinedSubtype()
211     Выходит из ближайшего цикла или switch — break;
212 Операция — ;
```

<a id="sym-1575811"></a>

## uLang::TUnion::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 215 · function

```
TUnion & uLang::TUnion::operator =(const TUnion & Other)
```

Границы Ctags · строки 215–231

```
218 Выбор ветви — switch (Other.CurrentSubtypeIndex)
220   Ветка uint8_t(-1)
220     Выходит из ближайшего цикла или switch — break;
221   Ветка 0
221     Вызывает SetSubtype<TypeA>(Other.GetSubtype<TypeA>())
221     Выходит из ближайшего цикла или switch — break;
222   Ветка 1
222     Вызывает SetSubtype<TypeB>(Other.GetSubtype<TypeB>())
222     Выходит из ближайшего цикла или switch — break;
223   Ветка 2
223     Вызывает SetSubtype<TypeC>(Other.GetSubtype<TypeC>())
223     Выходит из ближайшего цикла или switch — break;
224   Ветка 3
224     Вызывает SetSubtype<TypeD>(Other.GetSubtype<TypeD>())
224     Выходит из ближайшего цикла или switch — break;
225   Ветка 4
225     Вызывает SetSubtype<TypeE>(Other.GetSubtype<TypeE>())
225     Выходит из ближайшего цикла или switch — break;
226   Ветка 5
226     Вызывает SetSubtype<TypeF>(Other.GetSubtype<TypeF>())
226     Выходит из ближайшего цикла или switch — break;
227   Ветка default
227     Вызывает FatalErrorUndefinedSubtype()
227     Выходит из ближайшего цикла или switch — break;
228 Операция — ;
230 Возвращает *this
```

<a id="sym-1575812"></a>

## uLang::TUnion::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 234 · function

```
bool uLang::TUnion::operator ==(const TUnion & Other) const
```

AST · строки 234–252

```
236 Если (CurrentSubtypeIndex == Other.CurrentSubtypeIndex)
238   Выбор ветви — switch (CurrentSubtypeIndex)
240     Ветка uint8_t(-1)
240       Возвращает true
241     Ветка 0
241       Возвращает GetSubtype<TypeA>() == Other.GetSubtype<TypeA>()
241       Выходит из ближайшего цикла или switch — break;
242     Ветка 1
242       Возвращает GetSubtype<TypeB>() == Other.GetSubtype<TypeB>()
242       Выходит из ближайшего цикла или switch — break;
243     Ветка 2
243       Возвращает GetSubtype<TypeC>() == Other.GetSubtype<TypeC>()
243       Выходит из ближайшего цикла или switch — break;
244     Ветка 3
244       Возвращает GetSubtype<TypeD>() == Other.GetSubtype<TypeD>()
244       Выходит из ближайшего цикла или switch — break;
245     Ветка 4
245       Возвращает GetSubtype<TypeE>() == Other.GetSubtype<TypeE>()
245       Выходит из ближайшего цикла или switch — break;
246     Ветка 5
246       Возвращает GetSubtype<TypeF>() == Other.GetSubtype<TypeF>()
246       Выходит из ближайшего цикла или switch — break;
247     Ветка default
247       Вызывает FatalErrorUndefinedSubtype()
247       Выходит из ближайшего цикла или switch — break;
248   Операция — ;
251 Возвращает false
```

<a id="sym-1575813"></a>

## uLang::TUnion::InitSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 272 · function

```
Subtype & uLang::TUnion::InitSubtype()
```

Границы Ctags · строки 272–276

```
274 Объявляет — Subtype* NewSubtype = &GetSubtype<Subtype>();
275 Возвращает *new(NewSubtype) Subtype
```

<a id="sym-1575814"></a>

## uLang::TUnion::GetSubtypeIndexAndReference

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 280 · function

```
void uLang::TUnion::GetSubtypeIndexAndReference(const TUnion & Union,int32_t & OutIndex,PointerType & OutValuePointer)
```

AST · строки 280–329

```
286 Если (std::is_same_v<TypeA, Subtype>)
288   Записывает в OutIndex значение 0
289   Записывает в OutValuePointer значение (PointerType)&Union.Values.A
291 Иначе
291   Если (std::is_same_v<TypeB, Subtype>)
293     Записывает в OutIndex значение 1
294     Записывает в OutValuePointer значение (PointerType)&Union.Values.B
296   Иначе
296     Если (std::is_same_v<TypeC, Subtype>)
298       Записывает в OutIndex значение 2
299       Записывает в OutValuePointer значение (PointerType)&Union.Values.C
301     Иначе
301       Если (std::is_same_v<TypeD, Subtype>)
303         Записывает в OutIndex значение 3
304         Записывает в OutValuePointer значение (PointerType)&Union.Values.D
306       Иначе
306         Если (std::is_same_v<TypeE, Subtype>)
308           Записывает в OutIndex значение 4
309           Записывает в OutValuePointer значение (PointerType)&Union.Values.E
311         Иначе
311           Если (std::is_same_v<TypeF, Subtype>)
313             Записывает в OutIndex значение 5
314             Записывает в OutValuePointer значение (PointerType)&Union.Values.F
316           Иначе
318             Операция — static_assert( std::is_same_v<TEMPLATE_PARAMETERS2(TypeA, Subtype)> || std::is_same_v<TEMPLATE_PARAMETERS2(TypeB, Subtype)> || std::is_same_v<TEMPLATE_PARAMETERS2(TypeC, Subtype)> || std::is_same_v<TEMPLATE_PARAMETERS2(TypeD, Subtype)> || std::is_same_v<TEMPLATE_PARAMETERS2(TypeE, Subtype)> || std::is_same_v<TEMPLATE_PARAMETERS2(TypeF, Subtype)>, "Type is not subtype of union.");
326             Записывает в OutIndex значение uint8_t(-1)
327             Записывает в OutValuePointer значение NULL
```

<a id="sym-1575815"></a>

## uLang::TUnion::FatalErrorUndefinedSubtype

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Misc/Union.h, строка 331 · function

```
void uLang::TUnion::FatalErrorUndefinedSubtype()
```

Передаёт управление ULANG_ERRORF с аргументами "Unrecognized TUnion subtype". Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает ULANG_ERRORF("Unrecognized TUnion subtype")
```

<a id="sym-1575816"></a>

## uLang::IsDebuggerPresent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Linux/LinuxCommon.h, строка 33 · function

```
bool uLang::IsDebuggerPresent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1575817"></a>

## uLang::LogDebugMessage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Linux/LinuxCommon.h, строка 41 · function

```
void uLang::LogDebugMessage(const char * Message)
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1575818"></a>

## uLang::IsDebuggerPresent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Mac/MacCommon.h, строка 29 · function

```
bool uLang::IsDebuggerPresent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1575819"></a>

## uLang::LogDebugMessage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Mac/MacCommon.h, строка 37 · function

```
void uLang::LogDebugMessage(const char * Message)
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-1575820"></a>

## IsDebuggerPresent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsCommon.h, строка 11 · prototype

```
int __stdcall IsDebuggerPresent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1575821"></a>

## OutputDebugStringA

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsCommon.h, строка 12 · prototype

```
void __stdcall OutputDebugStringA(_In_opt_ const char *)
```

[Одноимённые определения макроса](macros.md#macro-1621)

<a id="sym-1575822"></a>

## uLang::IsDebuggerPresent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsCommon.h, строка 36 · function

```
bool uLang::IsDebuggerPresent()
```

AST · строки 36–39

```
38 Возвращает !!::IsDebuggerPresent()
```

<a id="sym-1575823"></a>

## uLang::LogDebugMessage

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsCommon.h, строка 44 · function

```
void uLang::LogDebugMessage(const char * Message)
```

AST · строки 44–47

```
46 Вызывает ::OutputDebugStringA(Message)
```

<a id="sym-1575824"></a>

## uLang::InterlockedCompareExchange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsThreading.h, строка 10 · function

```
uint32_t uLang::InterlockedCompareExchange(volatile uint32_t * Value,uint32_t ReplaceWithThis,uint32_t IfEqualToThis)
```

AST · строки 10–13

```
12 Возвращает ::_InterlockedCompareExchange((long*)Value, (long)ReplaceWithThis, (long)IfEqualToThis)
```

<a id="sym-1575825"></a>

## uLang::InterlockedCompareExchange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Platform/Windows/WindowsThreading.h, строка 15 · function

```
void * uLang::InterlockedCompareExchange(void * volatile * Value,void * ReplaceWithThis,void * IfEqualToThis)
```

AST · строки 15–18

```
17 Возвращает ::_InterlockedCompareExchangePointer(Value, ReplaceWithThis, IfEqualToThis)
```

<a id="sym-1575826"></a>

## uLang::FIdentityFunctor::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/IdentityFunctor.h, строка 17 · function

```
T && uLang::FIdentityFunctor::operator ()(T && Val) const
```

Границы Ctags · строки 17–20

```
19 Возвращает (T&&)Val
```

<a id="sym-1575827"></a>

## uLang::Private::DereferenceIfNecessary

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 21 · function

```
decltype((CallableType &&)Callable) uLang::Private::DereferenceIfNecessary(CallableType && Callable)
```

AST · строки 21–24

```
23 Возвращает (CallableType&&)Callable
```

<a id="sym-1575828"></a>

## uLang::Private::DereferenceIfNecessary

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 28 · function

```
decltype(* (CallableType &&)Callable) uLang::Private::DereferenceIfNecessary(CallableType && Callable)
```

AST · строки 28–31

```
30 Возвращает *(CallableType&&)Callable
```

<a id="sym-1575829"></a>

## uLang::Invoke

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 48 · function

```
decltype(uLang::ForwardArg<FuncType> (Func)(uLang::ForwardArg<ArgTypes> (Args)...)) uLang::Invoke(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 48–52

```
51 Возвращает uLang::ForwardArg<FuncType>(Func)(uLang::ForwardArg<ArgTypes>(Args)...)
```

<a id="sym-1575830"></a>

## uLang::Invoke

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 55 · function

```
decltype(Private::DereferenceIfNecessary<ObjType> (uLang::ForwardArg<CallableType> (Callable)).* pdm) uLang::Invoke(ReturnType ObjType::* pdm,CallableType && Callable)
```

AST · строки 55–59

```
58 Возвращает Private::DereferenceIfNecessary<ObjType>(uLang::ForwardArg<CallableType>(Callable)).*pdm
```

<a id="sym-1575831"></a>

## uLang::Invoke

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 62 · function

```
decltype((Private::DereferenceIfNecessary<ObjType> (uLang::ForwardArg<CallableType> (Callable)).* PtrMemFun)(uLang::ForwardArg<ArgTypes> (Args)...)) uLang::Invoke(ReturnType (ObjType::* PtrMemFun)(PMFArgTypes...),CallableType && Callable,ArgTypes &&...Args)
```

AST · строки 62–66

```
65 Возвращает (Private::DereferenceIfNecessary<ObjType>(uLang::ForwardArg<CallableType>(Callable)).*PtrMemFun)(uLang::ForwardArg<ArgTypes>(Args)...)
```

<a id="sym-1575832"></a>

## uLang::Invoke

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 69 · function

```
decltype((Private::DereferenceIfNecessary<ObjType> (uLang::ForwardArg<CallableType> (Callable)).* PtrMemFun)(uLang::ForwardArg<ArgTypes> (Args)...)) uLang::Invoke(ReturnType (ObjType::* PtrMemFun)(PMFArgTypes...)const,CallableType && Callable,ArgTypes &&...Args)
```

AST · строки 69–73

```
72 Возвращает (Private::DereferenceIfNecessary<ObjType>(uLang::ForwardArg<CallableType>(Callable)).*PtrMemFun)(uLang::ForwardArg<ArgTypes>(Args)...)
```

<a id="sym-1575833"></a>

## uLang::Private::DeclVal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Invoke.h, строка 123 · prototype

```
T && uLang::Private::DeclVal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1575834"></a>

## uLang::Move

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/References.h, строка 78 · function

```
std::remove_reference_t<T> && uLang::Move(T && Obj)
```

Границы Ctags · строки 78–87

```
80 Операция — using CastType = typename std::remove_reference_t<T>;
83 Операция — static_assert(std::is_lvalue_reference_v<T>, "Move called on an rvalue");
84 Операция — static_assert(!std::is_same_v<CastType&, const CastType&>, "Move called on a const object");
86 Возвращает (CastType&&)Obj
```

<a id="sym-1575835"></a>

## uLang::MoveIfPossible

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/References.h, строка 96 · function

```
std::remove_reference_t<T> && uLang::MoveIfPossible(T && Obj)
```

Границы Ctags · строки 96–100

```
98 Операция — using CastType = typename std::remove_reference_t<T>;
99 Возвращает (CastType&&)Obj
```

<a id="sym-1575836"></a>

## uLang::ForwardArg

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/References.h, строка 107 · function

```
T && uLang::ForwardArg(typename std::remove_reference_t<T> & Obj)
```

Границы Ctags · строки 107–110

```
109 Возвращает (T&&)Obj
```

<a id="sym-1575837"></a>

## uLang::ForwardArg

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/References.h, строка 113 · function

```
T && uLang::ForwardArg(typename std::remove_reference_t<T> && Obj)
```

Границы Ctags · строки 113–116

```
115 Возвращает (T&&)Obj
```

<a id="sym-1575838"></a>

## uLang::SIdentityFunctor::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 22 · function

```
T && uLang::SIdentityFunctor::operator ()(T && Val) const
```

Границы Ctags · строки 22–25

```
24 Возвращает (T&&)Val
```

<a id="sym-1575839"></a>

## uLang::TLess::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 39 · function

```
bool uLang::TLess::operator ()(const T & A,const T & B) const
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 39–42

```
41 Возвращает A < B
```

<a id="sym-1575840"></a>

## uLang::TLess::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 49 · function

```
bool uLang::TLess::operator ()(const T & A,const T & B) const
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 49–52

```
51 Возвращает A < B
```

<a id="sym-1575841"></a>

## uLang::TReversePredicate::TReversePredicate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 68 · function

```
uLang::TReversePredicate::TReversePredicate(const PredicateType & Predicate)
```

AST · строки 68–70

```
69 Инициализирует — : _Predicate( Predicate )
70 Пустое тело функции.
```

<a id="sym-1575842"></a>

## uLang::TReversePredicate::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 73 · function

```
bool uLang::TReversePredicate::operator ()(T && A,T && B) const
```

AST · строки 73–73

```
73 Возвращает _Predicate( uLang::ForwardArg<T>(B), uLang::ForwardArg<T>(A) )
```

<a id="sym-1575843"></a>

## uLang::TDereferenceWrapper::TDereferenceWrapper

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 87 · function

```
uLang::TDereferenceWrapper::TDereferenceWrapper(const PredicateType & Predicate)
```

AST · строки 87–88

```
88 Инициализирует — : _Predicate( Predicate )
88 Пустое тело функции.
```

<a id="sym-1575844"></a>

## uLang::TDereferenceWrapper::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 93 · function

```
requires (std::is_pointer_v<T>)bool uLang::TDereferenceWrapper::operator ()(const T A,const T B) const
```

Возвращает результат _Predicate с аргументами *A, *B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает _Predicate(*A, *B)
```

<a id="sym-1575845"></a>

## uLang::TDereferenceWrapper::operator ()

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Sorting.h, строка 96 · function

```
requires (!std::is_pointer_v<T>)bool uLang::TDereferenceWrapper::operator ()(const T & A,const T & B) const
```

Возвращает результат _Predicate с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает _Predicate(A, B)
```

<a id="sym-1575846"></a>

## uLang::ULangGetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 30 · function

```
decltype(Container.GetData ()) uLang::ULangGetData(T && Container)
```

Возвращает результат Container.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Container.GetData()
```

<a id="sym-1575847"></a>

## uLang::ULangGetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 36 · function

```
T * uLang::ULangGetData(T (& Container)[N])
```

AST · строки 36–39

```
38 Возвращает Container
```

<a id="sym-1575848"></a>

## uLang::ULangGetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 42 · function

```
T * uLang::ULangGetData(std::initializer_list<T> List)
```

Возвращает результат List.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает List.begin()
```

<a id="sym-1575849"></a>

## uLang::ULangGetData

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 48 · function

```
FirstIterator uLang::ULangGetData(const TRangeView<FirstIterator,LastIterator> & View)
```

Возвращает результат View.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает View.begin()
```

<a id="sym-1575850"></a>

## uLang::ULangGetNum

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 59 · function

```
requires (TIsContiguousContainer<T>::Value)size_t uLang::ULangGetNum(T && Container)
```

AST · строки 59–62

```
61 Возвращает (size_t)Container.Num()
```

<a id="sym-1575851"></a>

## uLang::ULangGetNum

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 65 · function

```
size_t uLang::ULangGetNum(T (& Container)[N])
```

AST · строки 65–68

```
67 Возвращает N
```

<a id="sym-1575852"></a>

## uLang::ULangGetNum

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 71 · function

```
size_t uLang::ULangGetNum(std::initializer_list<T> List)
```

Возвращает результат List.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает List.size()
```

<a id="sym-1575853"></a>

## uLang::ULangGetNum

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 77 · function

```
int32_t uLang::ULangGetNum(const TRangeView<FirstIterator,LastIterator> & View)
```

Возвращает результат View.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает View.Num()
```

<a id="sym-1575854"></a>

## uLang::AlignUp

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 94 · function

```
T uLang::AlignUp(T Val,uint64_t Alignment)
```

AST · строки 94–99

```
96 Операция — static_assert(std::is_integral_v<T> || std::is_pointer_v<T>, "Align expects an integer or pointer type");
98 Возвращает (T)(((uint64_t)Val + Alignment - 1) & ~(Alignment - 1))
```

<a id="sym-1575855"></a>

## uLang::TTypeCompatibleBytes::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 108 · function

```
ElementType & uLang::TTypeCompatibleBytes::Get()
```

Границы Ctags · строки 108–111

```
110 Возвращает *std::launder(reinterpret_cast<ElementType*>(_Bytes))
```

<a id="sym-1575856"></a>

## uLang::TTypeCompatibleBytes::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 112 · function

```
const ElementType & uLang::TTypeCompatibleBytes::Get() const
```

Границы Ctags · строки 112–115

```
114 Возвращает *std::launder(reinterpret_cast<const ElementType*>(_Bytes))
```

<a id="sym-1575857"></a>

## uLang::Swap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 140 · function

```
requires (TUseBitwiseSwap<T>::Value)void uLang::Swap(T & A,T & B)
```

AST с фрагментами · строки 140–151

```
142 Если (ULANG_LIKELY(&A != &B))
144   Объявляет — TTypeCompatibleBytes<T> Temp;
145   Объявляет — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_START memcpy((void*)&Temp, &A, sizeof(T));
147   Вызывает memcpy((void*)&A, &B, sizeof(T))
148   Вызывает memcpy((void*)&B, &Temp, sizeof(T))
149   Операция — ULANG_IGNORE_CLASS_MEMACCESS_WARNING_END
```

<a id="sym-1575858"></a>

## uLang::Swap

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 155 · function

```
requires (!TUseBitwiseSwap<T>::Value)void uLang::Swap(T & A,T & B)
```

AST · строки 155–160

```
157 Объявляет — T Temp = uLang::Move(A);
158 Записывает в A значение uLang::Move(B)
159 Записывает в B значение uLang::Move(Temp)
```

<a id="sym-1575859"></a>

## uLang::CNoncopyable::CNoncopyable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 170 · prototype

```
uLang::CNoncopyable::CNoncopyable()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575860"></a>

## uLang::CNoncopyable::~CNoncopyable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 172 · prototype

```
uLang::CNoncopyable::~CNoncopyable()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1575861"></a>

## uLang::CNoncopyable::CNoncopyable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 175 · prototype

```
uLang::CNoncopyable::CNoncopyable(const CNoncopyable &)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575862"></a>

## uLang::CNoncopyable::CNoncopyable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 176 · prototype

```
uLang::CNoncopyable::CNoncopyable(CNoncopyable &&)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575863"></a>

## uLang::CNoncopyable::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 177 · prototype

```
CNoncopyable & uLang::CNoncopyable::operator =(const CNoncopyable &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575864"></a>

## uLang::CNoncopyable::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 178 · prototype

```
CNoncopyable & uLang::CNoncopyable::operator =(CNoncopyable &&)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1575865"></a>

## uLang::TGuardValue::TGuardValue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 191 · function

```
uLang::TGuardValue::TGuardValue(RefType & ReferenceValue,const AssignedType & NewValue)
```

AST · строки 191–195

```
192 Инициализирует — : RefValue(ReferenceValue), OldValue(Move(ReferenceValue))
194 Записывает в RefValue значение NewValue
```

<a id="sym-1575866"></a>

## uLang::TGuardValue::TGuardValue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 197 · function

```
uLang::TGuardValue::TGuardValue(RefType & ReferenceValue)
```

AST · строки 197–200

```
198 Инициализирует — : RefValue(ReferenceValue), OldValue(ReferenceValue)
199 Пустое тело функции.
```

<a id="sym-1575867"></a>

## uLang::TGuardValue::~TGuardValue

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 202 · function

```
uLang::TGuardValue::~TGuardValue()
```

AST · строки 202–205

```
204 Записывает в RefValue значение Move(OldValue)
```

<a id="sym-1575868"></a>

## uLang::TGuardValue::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 213 · function

```
const AssignedType & uLang::TGuardValue::operator *() const
```

Границы Ctags · строки 213–216

```
215 Возвращает OldValue
```

<a id="sym-1575869"></a>

## uLang::TGuard::TGuard

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 228 · function

```
requires (std::is_constructible_v<Function,TArgs &&...>) uLang::TGuard::TGuard(TArgs &&...Args)
```

AST · строки 228–231

```
229 Инициализирует — : _Function(uLang::ForwardArg<TArgs>(Args)...)
230 Пустое тело функции.
```

<a id="sym-1575870"></a>

## uLang::TGuard::~TGuard

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 233 · function

```
uLang::TGuard::~TGuard()
```

Передаёт управление uLang::Invoke с аргументами _Function. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает uLang::Invoke(_Function)
```

<a id="sym-1575871"></a>

## uLang::TGuard

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Templates/Storage.h, строка 243 · prototype

```
uLang::TGuard(Function &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575872"></a>

## uLang::CppMangling::Mangle

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/CppMangling.h, строка 13 · prototype

```
CUTF8String uLang::CppMangling::Mangle(const CUTF8StringView & StringView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575873"></a>

## uLang::CppMangling::Demangle

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/CppMangling.h, строка 14 · prototype

```
CUTF8String uLang::CppMangling::Demangle(const CUTF8StringView & StringView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575874"></a>

## uLang::FilePathUtils::NormalizePath

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 15 · prototype

```
CUTF8String uLang::FilePathUtils::NormalizePath(const CUTF8StringView & Path)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574785)

Комментарий исходника

```
Replaces backslashes with slashes and make drive letters uppercase
```

<a id="sym-1575875"></a>

## uLang::FilePathUtils::IsPathRelative

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 20 · prototype

```
bool uLang::FilePathUtils::IsPathRelative(const CUTF8StringView & Path)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574787)

Комментарий исходника

```
Determine if a path is relative (i.e. not fully qualified)
```

<a id="sym-1575876"></a>

## uLang::FilePathUtils::SplitPath

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 27 · prototype

```
bool uLang::FilePathUtils::SplitPath(const CUTF8StringView & FilePath,CUTF8StringView & OutDir,CUTF8StringView & OutFileName,bool bIncludeDirEndSlash=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574788)

Комментарий исходника

```
Splits a path into the file name and the directory in front of it
The directory will have a slash or no slash at the end as specified by bIncludeDirEndSlash
If there's no slash in the path, returns false.
```

<a id="sym-1575877"></a>

## uLang::FilePathUtils::ForeachPartOfPath

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 34 · function

```
void uLang::FilePathUtils::ForeachPartOfPath(const CUTF8StringView & Path,FunctionType && Lambda)
```

AST · строки 34–45

```
36 Объявляет — const UTF8Char* PartBegin = Path._Begin;
37 Цикл — for (const UTF8Char* Ch = PartBegin; Ch <= Path._End; ++Ch)
39   Если (Ch == Path._End || *Ch == '/' || *Ch == '\\')
41     Вызывает Lambda(CUTF8StringView(PartBegin, Ch))
42     Записывает в PartBegin значение Ch + 1
```

<a id="sym-1575878"></a>

## uLang::FilePathUtils::AppendSlash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 50 · prototype

```
CUTF8String uLang::FilePathUtils::AppendSlash(const CUTF8StringView & Path)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574789)

Комментарий исходника

```
Appends a slash to the path if there isn't one already
```

<a id="sym-1575879"></a>

## uLang::FilePathUtils::GetDirectory

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 55 · prototype

```
CUTF8String uLang::FilePathUtils::GetDirectory(const CUTF8StringView & Path,bool bIncludeDirEndSlash=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574790)

Комментарий исходника

```
Gets the containing directory of a file or directory
```

<a id="sym-1575880"></a>

## uLang::FilePathUtils::GetFileName

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 60 · prototype

```
CUTF8String uLang::FilePathUtils::GetFileName(const CUTF8StringView & Path)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574791)

Комментарий исходника

```
Gets the unqualified name of a file or directory (without the containing path)
```

<a id="sym-1575881"></a>

## uLang::FilePathUtils::SplitFileName

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 65 · prototype

```
void uLang::FilePathUtils::SplitFileName(const CUTF8StringView & FileName,CUTF8StringView & Stem,CUTF8StringView & Extension)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574792)

Комментарий исходника

```
Splits a file name into stem (name) and extension (including the dot)
```

<a id="sym-1575882"></a>

## uLang::FilePathUtils::CombinePaths

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 70 · prototype

```
CUTF8String uLang::FilePathUtils::CombinePaths(const CUTF8StringView & LhsPath,const CUTF8StringView & RhsPath)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574793)

Комментарий исходника

```
Combines two paths
```

<a id="sym-1575883"></a>

## uLang::FilePathUtils::ConvertRelativePathToFull

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 75 · prototype

```
CUTF8String uLang::FilePathUtils::ConvertRelativePathToFull(const CUTF8StringView & Path,const CUTF8StringView & BasePath)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574795)

Комментарий исходника

```
Checks if a path is relative, and if so, combines it with given base path
```

<a id="sym-1575884"></a>

## uLang::FilePathUtils::ConvertFullPathToRelative

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 80 · prototype

```
CUTF8String uLang::FilePathUtils::ConvertFullPathToRelative(const CUTF8StringView & FullPath,const CUTF8StringView & BasePath)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574796)

Комментарий исходника

```
Creates a relative path by removing BasePath from the head of FullPath. Result will be empty if this is not possible.
```

<a id="sym-1575885"></a>

## uLang::FilePathUtils::GetNameFromFileOrDir

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 85 · prototype

```
CUTF8StringView uLang::FilePathUtils::GetNameFromFileOrDir(const CUTF8StringView & FilePath)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574797)

Комментарий исходника

```
Gets stem/name of given file, or if stem is empty, name of enclosing directory
```

<a id="sym-1575886"></a>

## uLang::FilePathUtils::IsDescendantOfDirectory

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/FilePathUtils.h, строка 91 · prototype

```
bool uLang::FilePathUtils::IsDescendantOfDirectory(const CUTF8StringView & ParentDirectory,const CUTF8StringView & PotentialChildDirectory)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574798)

Комментарий исходника

```
Check if a file/directory is a descendant of a given directory 
NOTE: This fails in a number of cases, but the most obvious one is when the parent directory passed in is a symbolic link and the second argument is the actual file/directory path.
```

<a id="sym-1575887"></a>

## uLang::SIdxRange::SIdxRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 26 · function

```
uLang::SIdxRange::SIdxRange()
```

AST · строки 26–26

```
26 Инициализирует — : _Begin(0u), _End(0u)
26 Пустое тело функции.
```

<a id="sym-1575888"></a>

## uLang::SIdxRange::SIdxRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 27 · function

```
uLang::SIdxRange::SIdxRange(ENoInit)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1575889"></a>

## uLang::SIdxRange::SIdxRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 28 · function

```
uLang::SIdxRange::SIdxRange(uint32_t Length)
```

AST · строки 28–28

```
28 Инициализирует — : _Begin(0u), _End(Length)
28 Пустое тело функции.
```

<a id="sym-1575890"></a>

## uLang::SIdxRange::SIdxRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 29 · function

```
uLang::SIdxRange::SIdxRange(uint32_t Begin,uint32_t End)
```

AST · строки 29–29

```
29 Инициализирует — : _Begin(Begin), _End(End)
29 Пустое тело функции.
```

<a id="sym-1575891"></a>

## uLang::SIdxRange::MakeSpan

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 30 · function

```
SIdxRange uLang::SIdxRange::MakeSpan(uint32_t Begin,uint32_t Length)
```

Возвращает результат SIdxRange с аргументами Begin, Begin + Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает SIdxRange(Begin, Begin + Length)
```

<a id="sym-1575892"></a>

## uLang::SIdxRange::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 31 · function

```
void uLang::SIdxRange::Reset()
```

AST · строки 31–31

```
31 Записывает в _Begin значение _End = 0u
```

<a id="sym-1575893"></a>

## uLang::SIdxRange::GetLength

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 35 · function

```
uint32_t uLang::SIdxRange::GetLength() const
```

AST · строки 35–35

```
35 Возвращает _End - _Begin
```

<a id="sym-1575894"></a>

## uLang::SIdxRange::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 36 · function

```
bool uLang::SIdxRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда _Begin и правого операнда _End.

AST · строки 36–36

```
36 Возвращает _Begin == _End
```

<a id="sym-1575895"></a>

## uLang::SIdxRange::IsOrdered

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 37 · function

```
bool uLang::SIdxRange::IsOrdered() const
```

Результат определяет оператор <= для левого операнда _Begin и правого операнда _End.

AST · строки 37–37

```
37 Возвращает _Begin <= _End
```

<a id="sym-1575896"></a>

## uLang::SIdxRange::Set

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 38 · function

```
void uLang::SIdxRange::Set(uint32_t Begin,uint32_t End)
```

AST · строки 38–38

```
38 Записывает в _Begin значение Begin
38 Записывает в _End значение End
```

<a id="sym-1575897"></a>

## uLang::SIdxRange::AdvanceToEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 39 · function

```
void uLang::SIdxRange::AdvanceToEnd()
```

Выполняет присваивание _Begin из _End. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в _Begin значение _End
```

<a id="sym-1575898"></a>

## uLang::SIdxRange::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 43 · function

```
bool uLang::SIdxRange::operator ==(const SIdxRange & Other) const
```

AST · строки 43–43

```
43 Возвращает ((_Begin == Other._Begin) && (_End == Other._End))
```

<a id="sym-1575899"></a>

## uLang::SIdxRange::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/IdxRange.h, строка 44 · function

```
bool uLang::SIdxRange::operator !=(const SIdxRange & Other) const
```

AST · строки 44–44

```
44 Возвращает ((_Begin != Other._Begin) || (_End != Other._End))
```

<a id="sym-1575900"></a>

## uLang::CNamed::CNamed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 20 · function

```
uLang::CNamed::CNamed()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1575901"></a>

## uLang::CNamed::CNamed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 21 · function

```
uLang::CNamed::CNamed(const CSymbol & Name)
```

AST · строки 21–21

```
21 Инициализирует — : _Name(Name)
21 Пустое тело функции.
```

<a id="sym-1575902"></a>

## uLang::CNamed::CNamed

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 22 · function

```
uLang::CNamed::CNamed(const CNamed & Source)
```

AST · строки 22–22

```
22 Инициализирует — : _Name(Source._Name)
22 Пустое тело функции.
```

<a id="sym-1575903"></a>

## uLang::CNamed::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 23 · function

```
CNamed & uLang::CNamed::operator =(const CNamed & Source)
```

Границы Ctags · строки 23–23

```
23 Записывает в _Name значение Source._Name
23 Возвращает *this
```

<a id="sym-1575904"></a>

## uLang::CNamed::operator const CSymbol&

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 27 · function

```
uLang::CNamed::operator const CSymbol&() const
```

Границы Ctags · строки 27–27

```
27 Возвращает _Name
```

<a id="sym-1575905"></a>

## uLang::CNamed::Compare

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 31 · function

```
EEquate uLang::CNamed::Compare(const CSymbol & Name) const
```

Возвращает результат _Name.Compare с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает _Name.Compare(Name)
```

<a id="sym-1575906"></a>

## uLang::CNamed::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 32 · function

```
bool uLang::CNamed::operator ==(const CSymbol & Name) const
```

Результат определяет оператор == для левого операнда _Name и правого операнда Name.

AST · строки 32–32

```
32 Возвращает _Name == Name
```

<a id="sym-1575907"></a>

## uLang::CNamed::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 33 · function

```
bool uLang::CNamed::operator !=(const CSymbol & Name) const
```

Результат определяет оператор != для левого операнда _Name и правого операнда Name.

AST · строки 33–33

```
33 Возвращает _Name != Name
```

<a id="sym-1575908"></a>

## uLang::CNamed::operator <=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 34 · function

```
bool uLang::CNamed::operator <=(const CSymbol & Name) const
```

Результат определяет оператор <= для левого операнда _Name и правого операнда Name.

AST · строки 34–34

```
34 Возвращает _Name <= Name
```

<a id="sym-1575909"></a>

## uLang::CNamed::operator >=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 35 · function

```
bool uLang::CNamed::operator >=(const CSymbol & Name) const
```

Результат определяет оператор >= для левого операнда _Name и правого операнда Name.

AST · строки 35–35

```
35 Возвращает _Name >= Name
```

<a id="sym-1575910"></a>

## uLang::CNamed::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 36 · function

```
bool uLang::CNamed::operator <(const CSymbol & Name) const
```

Результат определяет оператор < для левого операнда _Name и правого операнда Name.

AST · строки 36–36

```
36 Возвращает _Name < Name
```

<a id="sym-1575911"></a>

## uLang::CNamed::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 37 · function

```
bool uLang::CNamed::operator >(const CSymbol & Name) const
```

Результат определяет оператор > для левого операнда _Name и правого операнда Name.

AST · строки 37–37

```
37 Возвращает _Name > Name
```

<a id="sym-1575912"></a>

## uLang::CNamed::GetName

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 41 · function

```
const CSymbol & uLang::CNamed::GetName() const
```

Границы Ctags · строки 41–41

```
41 Возвращает _Name
```

<a id="sym-1575913"></a>

## uLang::CNamed::GetNameId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 42 · function

```
SymbolId uLang::CNamed::GetNameId() const
```

Возвращает результат _Name.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает _Name.GetId()
```

<a id="sym-1575914"></a>

## uLang::CNamed::AsNameStringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 44 · function

```
CUTF8StringView uLang::CNamed::AsNameStringView() const
```

Возвращает результат _Name.AsStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает _Name.AsStringView()
```

<a id="sym-1575915"></a>

## uLang::CNamed::AsNameCString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 45 · function

```
const char * uLang::CNamed::AsNameCString() const
```

Возвращает результат _Name.AsCString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает _Name.AsCString()
```

<a id="sym-1575916"></a>

## uLang::CNamed::AsNameFirstByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Named.h, строка 46 · function

```
UTF8Char uLang::CNamed::AsNameFirstByte() const
```

Возвращает результат _Name.FirstByte без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает _Name.FirstByte()
```

<a id="sym-1575917"></a>

## uLang::SplitString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 12 · prototype

```
bool uLang::SplitString(const char * ToSplit,const char * Delim,CUTF8StringView & OutLeft,CUTF8StringView & OutRight)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574799)

<a id="sym-1575918"></a>

## uLang::SplitString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 13 · prototype

```
bool uLang::SplitString(const char * ToSplit,const UTF8Char Delim,CUTF8StringView & OutLeft,CUTF8StringView & OutRight,bool bReverse=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574800)

<a id="sym-1575919"></a>

## uLang::ToUpper

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 14 · prototype

```
CUTF8String uLang::ToUpper(const CUTF8StringView & Str)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574801)

<a id="sym-1575920"></a>

## uLang::IndexRangeToTextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 24 · prototype

```
STextRange uLang::IndexRangeToTextRange(const SIdxRange & IndexRange,const CUTF8StringView & SourceText)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574803)

Комментарий исходника

```
Converts an index-based range of Unicode code points (start, end) to a row/column-based range (start row/column, end row/column).

@param IndexRange    The range of Unicode code points to convert.
@param SourceText    The full source text that corresponds to the range about to be converted.

@return              A row-column range that is equivalent to the index-based range.
```

<a id="sym-1575921"></a>

## uLang::CountNumLeadingNewLines

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 26 · prototype

```
int32_t uLang::CountNumLeadingNewLines(const CUTF8StringView & Text)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574804)

<a id="sym-1575922"></a>

## uLang::CountNumTrailingNewLines

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 28 · prototype

```
int32_t uLang::CountNumTrailingNewLines(const CUTF8StringView & Text)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574805)

<a id="sym-1575923"></a>

## uLang::HasTrailingNewLine

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 30 · prototype

```
bool uLang::HasTrailingNewLine(const CUTF8StringView & Text)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574806)

<a id="sym-1575924"></a>

## uLang::GetCurrentIndentationLevel

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 32 · prototype

```
int32_t uLang::GetCurrentIndentationLevel(const int32_t IndentSize,const CUTF8StringView & Text)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574807)

<a id="sym-1575925"></a>

## uLang::FindLongestCommonPrefix

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/StringUtils.h, строка 34 · prototype

```
CUTF8String uLang::FindLongestCommonPrefix(const TArray<CUTF8String> Strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575926"></a>

## uLang::CSymbolTable::CSymbolTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 31 · prototype

```
UE_API uLang::CSymbolTable::CSymbolTable(uint32_t NumHashBuckets=1024,uint32_t IdChunkShift=10)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574809)

Комментарий исходника

```
@param NumHashBuckets How many hash buckets are used for lookup by text (use 0 to disable text lookup)
@param IdChunkShift   2^IdChunkShift pointers are stored in a chunk for lookup by id (use 0 to disable id lookup)
```

<a id="sym-1575927"></a>

## uLang::CSymbolTable::~CSymbolTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 33 · prototype

```
UE_API uLang::CSymbolTable::~CSymbolTable()
```

[Разбор связанной реализации](symbols-1575.md#sym-1574810)

<a id="sym-1575928"></a>

## uLang::CSymbolTable::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 36 · prototype

```
CSymbol uLang::CSymbolTable::Get(SymbolId Id) const
```

[Разбор связанной реализации](symbols-1576.md#sym-1575958)

Комментарий исходника

```
Gets a symbol by id - id must exist
```

<a id="sym-1575929"></a>

## uLang::CSymbolTable::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 39 · prototype

```
UE_API TOptional<CSymbol> uLang::CSymbolTable::Find(const CUTF8StringView & Text,bool bIsGenerated=false) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574814)

Комментарий исходника

```
Looks up a symbol by text
```

<a id="sym-1575930"></a>

## uLang::CSymbolTable::Add

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 42 · prototype

```
UE_API TOptional<CSymbol> uLang::CSymbolTable::Add(const CUTF8StringView & Text,bool bIsGenerated=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574815)

Комментарий исходника

```
Looks up a symbol by text, and if not present yet, adds it. Return empty optional if text is to long.
```

<a id="sym-1575931"></a>

## uLang::CSymbolTable::AddChecked

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 45 · prototype

```
UE_API CSymbol uLang::CSymbolTable::AddChecked(const CUTF8StringView & Text,bool bIsGenerated=false)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574816)

Комментарий исходника

```
Looks up a symbol by text, and if not present yet, adds it. Asserts if text is to long.
```

<a id="sym-1575932"></a>

## uLang::CSymbolTable::ReAdd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 49 · prototype

```
UE_API void uLang::CSymbolTable::ReAdd(CSymbol & Symbol)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574817)

Комментарий исходника

```
Remaps a symbol from another symbol table to this symbol table
I.e. symbol tables are merged by iterating through all symbols of one table and re-adding them to the other table
```

<a id="sym-1575933"></a>

## uLang::CSymbolTable::SEntry::AsStringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 67 · function

```
CUTF8StringView uLang::CSymbolTable::SEntry::AsStringView() const
```

AST · строки 67–70

```
69 Возвращает { _Data, _Data + _ByteLength }
```

<a id="sym-1575934"></a>

## uLang::CSymbolTable::SEntry::AsCString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 72 · function

```
const char * uLang::CSymbolTable::SEntry::AsCString() const
```

AST · строки 72–75

```
74 Возвращает (const char *)_Data
```

<a id="sym-1575935"></a>

## uLang::CSymbolTable::GetBucketIndex

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 78 · prototype

```
UE_API uint32_t uLang::CSymbolTable::GetBucketIndex(const CUTF8StringView & Text) const
```

[Разбор связанной реализации](symbols-1575.md#sym-1574811)

<a id="sym-1575936"></a>

## uLang::CSymbolTable::AddInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 79 · prototype

```
UE_API const SEntry * uLang::CSymbolTable::AddInternal(const CUTF8StringView & Text,uint32_t BucketIndex,bool bIsGenerated)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-1575.md#sym-1574813)

<a id="sym-1575937"></a>

## uLang::CSymbolTable::FindOrAddInternal

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 80 · prototype

```
UE_API const SEntry * uLang::CSymbolTable::FindOrAddInternal(const CUTF8StringView & Text,bool bIsGenerated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1575938"></a>

## uLang::CSymbolTable::CSymbolTable

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 83 · prototype

```
uLang::CSymbolTable::CSymbolTable(const CSymbolTable &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575939"></a>

## uLang::CSymbolTable::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 84 · prototype

```
void uLang::CSymbolTable::operator =(const CSymbolTable &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575940"></a>

## uLang::CSymbolTable::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 85 · prototype

```
void uLang::CSymbolTable::operator =(CSymbolTable &&)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1575941"></a>

## uLang::CSymbol::CSymbol

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 100 · function

```
uLang::CSymbol::CSymbol()
```

AST · строки 100–100

```
100 Инициализирует — : _Entry(&CSymbolTable::_EntryNull)
100 Пустое тело функции.
```

<a id="sym-1575942"></a>

## uLang::CSymbol::GetId

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 102 · function

```
SymbolId uLang::CSymbol::GetId() const
```

AST · строки 102–102

```
102 Возвращает _Entry->_Id
```

<a id="sym-1575943"></a>

## uLang::CSymbol::IsNull

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 103 · function

```
bool uLang::CSymbol::IsNull() const
```

Результат определяет оператор == для левого операнда _Entry->_Id и правого операнда SymbolId_Null.

AST · строки 103–103

```
103 Возвращает _Entry->_Id == SymbolId_Null
```

<a id="sym-1575944"></a>

## uLang::CSymbol::IsGenerated

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 104 · function

```
bool uLang::CSymbol::IsGenerated() const
```

AST · строки 104–104

```
104 Возвращает _Entry->_bIsGenerated
```

<a id="sym-1575945"></a>

## uLang::CSymbol::AsString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 106 · function

```
CUTF8String uLang::CSymbol::AsString() const
```

Возвращает результат _Entry->AsStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает _Entry->AsStringView()
```

<a id="sym-1575946"></a>

## uLang::CSymbol::AsStringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 107 · function

```
CUTF8StringView uLang::CSymbol::AsStringView() const
```

Возвращает результат _Entry->AsStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает _Entry->AsStringView()
```

<a id="sym-1575947"></a>

## uLang::CSymbol::AsCString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 108 · function

```
const char * uLang::CSymbol::AsCString() const
```

Возвращает результат _Entry->AsCString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает _Entry->AsCString()
```

<a id="sym-1575948"></a>

## uLang::CSymbol::FirstByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 109 · function

```
UTF8Char uLang::CSymbol::FirstByte() const
```

Возвращает результат индексирования _Entry->_Data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа _Entry->_Data.

AST · строки 109–109

```
109 Возвращает _Entry->_Data[0]
```

<a id="sym-1575949"></a>

## uLang::CSymbol::Compare

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 111 · function

```
EEquate uLang::CSymbol::Compare(const CSymbol & Other) const
```

AST · строки 111–111

```
111 Возвращает (_Entry == Other._Entry) ? EEquate::Equal : ((_Entry < Other._Entry) ? EEquate::Less : EEquate::Greater)
```

<a id="sym-1575950"></a>

## uLang::CSymbol::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 112 · function

```
bool uLang::CSymbol::operator ==(const CSymbol & Other) const
```

Результат определяет оператор == для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 112–112

```
112 Возвращает _Entry == Other._Entry
```

<a id="sym-1575951"></a>

## uLang::CSymbol::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 113 · function

```
bool uLang::CSymbol::operator !=(const CSymbol & Other) const
```

Результат определяет оператор != для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 113–113

```
113 Возвращает _Entry != Other._Entry
```

<a id="sym-1575952"></a>

## uLang::CSymbol::operator <=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 114 · function

```
bool uLang::CSymbol::operator <=(const CSymbol & Other) const
```

Результат определяет оператор <= для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 114–114

```
114 Возвращает _Entry <= Other._Entry
```

<a id="sym-1575953"></a>

## uLang::CSymbol::operator >=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 115 · function

```
bool uLang::CSymbol::operator >=(const CSymbol & Other) const
```

Результат определяет оператор >= для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 115–115

```
115 Возвращает _Entry >= Other._Entry
```

<a id="sym-1575954"></a>

## uLang::CSymbol::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 116 · function

```
bool uLang::CSymbol::operator <(const CSymbol & Other) const
```

Результат определяет оператор < для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 116–116

```
116 Возвращает _Entry < Other._Entry
```

<a id="sym-1575955"></a>

## uLang::CSymbol::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 117 · function

```
bool uLang::CSymbol::operator >(const CSymbol & Other) const
```

Результат определяет оператор > для левого операнда _Entry и правого операнда Other._Entry.

AST · строки 117–117

```
117 Возвращает _Entry > Other._Entry
```

<a id="sym-1575956"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 120 · function

```
uint32_t uLang::GetTypeHash(CSymbol Symbol)
```

Возвращает результат GetTypeHash с аргументами Symbol._Entry->_Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GetTypeHash(Symbol._Entry->_Id)
```

<a id="sym-1575957"></a>

## uLang::CSymbol::CSymbol

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 128 · function

```
uLang::CSymbol::CSymbol(const CSymbolTable::SEntry * Entry)
```

AST · строки 128–128

```
128 Инициализирует — : _Entry(Entry)
128 Пустое тело функции.
```

<a id="sym-1575958"></a>

## uLang::CSymbolTable::Get

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Symbol.h, строка 137 · function

```
CSymbol uLang::CSymbolTable::Get(SymbolId Id) const
```

AST · строки 137–147

```
139 Вызывает ULANG_ASSERTF(Id <= _HighestUsedId, "Id out of range!")
141 Если (Id == SymbolId_Null)
141   Возвращает CSymbol()
143 Объявляет — uint32_t Index = Id - 1;
144 Объявляет — uint32_t ChunkIndex = Index >> _IdChunkShift;
145 Объявляет — uint32_t WithinChunkIndex = Index & ((1 << _IdChunkShift) - 1);
146 Возвращает CSymbol(_IdLookupTable[ChunkIndex][WithinChunkIndex])
```

<a id="sym-1575959"></a>

## uLang::STextPosition::Invalidate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 29 · function

```
void uLang::STextPosition::Invalidate()
```

AST · строки 29–29

```
29 Записывает в _Row значение _Column = uint32_invalid
```

<a id="sym-1575960"></a>

## uLang::STextPosition::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 30 · function

```
void uLang::STextPosition::Reset()
```

AST · строки 30–30

```
30 Записывает в _Row значение _Column = 0u
```

<a id="sym-1575961"></a>

## uLang::STextPosition::IsValid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 31 · function

```
bool uLang::STextPosition::IsValid() const
```

Результат определяет оператор != для левого операнда _Row и правого операнда uint32_invalid.

AST · строки 31–31

```
31 Возвращает _Row != uint32_invalid
```

<a id="sym-1575962"></a>

## uLang::STextPosition::IsInvalid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 32 · function

```
bool uLang::STextPosition::IsInvalid() const
```

Результат определяет оператор == для левого операнда _Row и правого операнда uint32_invalid.

AST · строки 32–32

```
32 Возвращает _Row == uint32_invalid
```

<a id="sym-1575963"></a>

## uLang::STextPosition::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 34 · function

```
bool uLang::STextPosition::operator ==(const STextPosition & Other) const
```

AST · строки 34–34

```
34 Возвращает _Row == Other._Row && _Column == Other._Column
```

<a id="sym-1575964"></a>

## uLang::STextPosition::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 35 · function

```
bool uLang::STextPosition::operator !=(const STextPosition & Other) const
```

AST · строки 35–35

```
35 Возвращает _Row != Other._Row || _Column != Other._Column
```

<a id="sym-1575965"></a>

## uLang::STextPosition::operator <=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 36 · function

```
bool uLang::STextPosition::operator <=(const STextPosition & Other) const
```

AST · строки 36–36

```
36 Возвращает (_Row < Other._Row) || ((_Row == Other._Row) && (_Column <= Other._Column))
```

<a id="sym-1575966"></a>

## uLang::STextPosition::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 37 · function

```
bool uLang::STextPosition::operator <(const STextPosition & Other) const
```

AST · строки 37–37

```
37 Возвращает (_Row < Other._Row) || ((_Row == Other._Row) && (_Column < Other._Column))
```

<a id="sym-1575967"></a>

## uLang::STextPosition::operator >=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 38 · function

```
bool uLang::STextPosition::operator >=(const STextPosition & Other) const
```

AST · строки 38–38

```
38 Возвращает (_Row > Other._Row) || ((_Row == Other._Row) && (_Column >= Other._Column))
```

<a id="sym-1575968"></a>

## uLang::STextPosition::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 39 · function

```
bool uLang::STextPosition::operator >(const STextPosition & Other) const
```

AST · строки 39–39

```
39 Возвращает (_Row > Other._Row) || ((_Row == Other._Row) && (_Column > Other._Column))
```

<a id="sym-1575969"></a>

## uLang::STextRange::BeginRow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 63 · function

```
uint32_t uLang::STextRange::BeginRow() const
```

AST · строки 63–63

```
63 Возвращает _Begin._Row
```

<a id="sym-1575970"></a>

## uLang::STextRange::BeginColumn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 64 · function

```
uint32_t uLang::STextRange::BeginColumn() const
```

AST · строки 64–64

```
64 Возвращает _Begin._Column
```

<a id="sym-1575971"></a>

## uLang::STextRange::EndRow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 65 · function

```
uint32_t uLang::STextRange::EndRow() const
```

AST · строки 65–65

```
65 Возвращает _End._Row
```

<a id="sym-1575972"></a>

## uLang::STextRange::EndColumn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 66 · function

```
uint32_t uLang::STextRange::EndColumn() const
```

AST · строки 66–66

```
66 Возвращает _End._Column
```

<a id="sym-1575973"></a>

## uLang::STextRange::SetBeginRow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 68 · function

```
void uLang::STextRange::SetBeginRow(uint32_t Row)
```

Выполняет присваивание _Begin._Row из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в _Begin._Row значение Row
```

<a id="sym-1575974"></a>

## uLang::STextRange::SetBeginColumn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 69 · function

```
void uLang::STextRange::SetBeginColumn(uint32_t Col)
```

Выполняет присваивание _Begin._Column из Col. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в _Begin._Column значение Col
```

<a id="sym-1575975"></a>

## uLang::STextRange::SetEndRow

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 70 · function

```
void uLang::STextRange::SetEndRow(uint32_t Row)
```

Выполняет присваивание _End._Row из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в _End._Row значение Row
```

<a id="sym-1575976"></a>

## uLang::STextRange::SetEndColumn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 71 · function

```
void uLang::STextRange::SetEndColumn(uint32_t Col)
```

Выполняет присваивание _End._Column из Col. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в _End._Column значение Col
```

<a id="sym-1575977"></a>

## uLang::STextRange::STextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 75 · function

```
uLang::STextRange::STextRange()
```

AST · строки 75–75

```
75 Инициализирует — : _Begin{ uint32_invalid, uint32_invalid}, _End{ uint32_invalid, uint32_invalid}
75 Пустое тело функции.
```

<a id="sym-1575978"></a>

## uLang::STextRange::STextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 76 · function

```
uLang::STextRange::STextRange(ENoInit)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1575979"></a>

## uLang::STextRange::STextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 77 · function

```
uLang::STextRange::STextRange(uint32_t BeginRow,uint32_t BeginColumn,uint32_t EndRow,uint32_t EndColumn)
```

AST · строки 77–77

```
77 Инициализирует — : _Begin{BeginRow, BeginColumn}, _End{EndRow, EndColumn}
77 Пустое тело функции.
```

<a id="sym-1575980"></a>

## uLang::STextRange::STextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 78 · function

```
uLang::STextRange::STextRange(const STextPosition & Begin,const STextPosition & End)
```

AST · строки 78–78

```
78 Инициализирует — : _Begin(Begin), _End(End)
78 Пустое тело функции.
```

<a id="sym-1575981"></a>

## uLang::STextRange::STextRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 79 · function

```
uLang::STextRange::STextRange(const STextPosition & BeginAndEnd)
```

AST · строки 79–79

```
79 Инициализирует — : _Begin(BeginAndEnd), _End(BeginAndEnd)
79 Пустое тело функции.
```

<a id="sym-1575982"></a>

## uLang::STextRange::GetBegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 83 · function

```
STextPosition uLang::STextRange::GetBegin() const
```

AST · строки 83–83

```
83 Возвращает _Begin
```

<a id="sym-1575983"></a>

## uLang::STextRange::GetEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 84 · function

```
STextPosition uLang::STextRange::GetEnd() const
```

AST · строки 84–84

```
84 Возвращает _End
```

<a id="sym-1575984"></a>

## uLang::STextRange::SetBegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 85 · function

```
void uLang::STextRange::SetBegin(const STextPosition & Begin)
```

Выполняет присваивание _Begin из Begin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в _Begin значение Begin
```

<a id="sym-1575985"></a>

## uLang::STextRange::SetEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 86 · function

```
void uLang::STextRange::SetEnd(const STextPosition & End)
```

Выполняет присваивание _End из End. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в _End значение End
```

<a id="sym-1575986"></a>

## uLang::STextRange::Invalidate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 88 · function

```
void uLang::STextRange::Invalidate()
```

AST · строки 88–88

```
88 Вызывает _Begin.Invalidate()
88 Вызывает _End.Invalidate()
```

<a id="sym-1575987"></a>

## uLang::STextRange::InvalidateEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 89 · function

```
void uLang::STextRange::InvalidateEnd()
```

Передаёт управление _End.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает _End.Invalidate()
```

<a id="sym-1575988"></a>

## uLang::STextRange::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 90 · function

```
void uLang::STextRange::Reset()
```

AST · строки 90–90

```
90 Вызывает _Begin.Reset()
90 Вызывает _End.Reset()
```

<a id="sym-1575989"></a>

## uLang::STextRange::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 91 · function

```
bool uLang::STextRange::IsEmpty() const
```

AST · строки 91–91

```
91 Возвращает (_Begin == _End)
```

<a id="sym-1575990"></a>

## uLang::STextRange::IsOrdered

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 92 · function

```
bool uLang::STextRange::IsOrdered() const
```

AST · строки 92–92

```
92 Возвращает (_Begin <= _End)
```

<a id="sym-1575991"></a>

## uLang::STextRange::IsRowSingle

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 93 · function

```
bool uLang::STextRange::IsRowSingle() const
```

Результат определяет оператор == для левого операнда _Begin._Row и правого операнда _End._Row.

AST · строки 93–93

```
93 Возвращает _Begin._Row == _End._Row
```

<a id="sym-1575992"></a>

## uLang::STextRange::IsRowMulti

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 94 · function

```
bool uLang::STextRange::IsRowMulti() const
```

Результат определяет оператор != для левого операнда _Begin._Row и правого операнда _End._Row.

AST · строки 94–94

```
94 Возвращает _Begin._Row != _End._Row
```

<a id="sym-1575993"></a>

## uLang::STextRange::IsInvalid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 95 · function

```
bool uLang::STextRange::IsInvalid() const
```

Результат определяет оператор == для левого операнда _Begin._Row и правого операнда uint32_invalid.

AST · строки 95–95

```
95 Возвращает _Begin._Row == uint32_invalid
```

<a id="sym-1575994"></a>

## uLang::STextRange::IsValid

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 96 · function

```
bool uLang::STextRange::IsValid() const
```

Результат определяет оператор != для левого операнда _Begin._Row и правого операнда uint32_invalid.

AST · строки 96–96

```
96 Возвращает _Begin._Row != uint32_invalid
```

<a id="sym-1575995"></a>

## uLang::STextRange::IsInvalidEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 97 · function

```
bool uLang::STextRange::IsInvalidEnd() const
```

Результат определяет оператор == для левого операнда _End._Row и правого операнда uint32_invalid.

AST · строки 97–97

```
97 Возвращает _End._Row == uint32_invalid
```

<a id="sym-1575996"></a>

## uLang::STextRange::IsValidEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 98 · function

```
bool uLang::STextRange::IsValidEnd() const
```

Результат определяет оператор != для левого операнда _End._Row и правого операнда uint32_invalid.

AST · строки 98–98

```
98 Возвращает _End._Row != uint32_invalid
```

<a id="sym-1575997"></a>

## uLang::STextRange::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 102 · function

```
bool uLang::STextRange::operator ==(const STextRange & Other) const
```

AST · строки 102–102

```
102 Возвращает (_Begin == Other._Begin && _End == Other._End)
```

<a id="sym-1575998"></a>

## uLang::STextRange::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 103 · function

```
bool uLang::STextRange::operator !=(const STextRange & Other) const
```

AST · строки 103–103

```
103 Возвращает (_Begin != Other._Begin || _End != Other._End)
```

<a id="sym-1575999"></a>

## uLang::STextRange::Overlaps

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 105 · function

```
bool uLang::STextRange::Overlaps(const STextRange & Other) const
```

AST · строки 105–105

```
105 Возвращает CMath::Max(_Begin, Other._Begin) < CMath::Min(_End, Other._End)
```

<a id="sym-1576000"></a>

## uLang::STextRange::IsContainedIn

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 106 · function

```
bool uLang::STextRange::IsContainedIn(const STextRange & ContainingRange) const
```

AST · строки 106–106

```
106 Возвращает _Begin >= ContainingRange._Begin && _Begin <= ContainingRange._End && _End >= ContainingRange._Begin && _End <= ContainingRange._End
```

