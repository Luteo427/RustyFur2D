# Записи 782001–783000

[По модулям](README.md) · [Предыдущий том](symbols-0782.md) · [Следующий том](symbols-0784.md)

<a id="sym-782001"></a>

## UsdPrimSubtreeRange::UsdPrimSubtreeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2653 · function

```
UsdPrimSubtreeRange::UsdPrimSubtreeRange(UsdPrimSubtreeIterator begin,UsdPrimSubtreeIterator end)
```

AST · строки 2653–2655

```
2654 Инициализирует — : _begin(begin), _end(end)
2655 Пустое тело функции.
```

<a id="sym-782002"></a>

## UsdPrimSubtreeRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2658 · function

```
iterator UsdPrimSubtreeRange::begin() const
```

AST · строки 2658–2658

```
2658 Возвращает _begin
```

<a id="sym-782003"></a>

## UsdPrimSubtreeRange::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2661 · function

```
const_iterator UsdPrimSubtreeRange::cbegin() const
```

AST · строки 2661–2661

```
2661 Возвращает _begin
```

<a id="sym-782004"></a>

## UsdPrimSubtreeRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2664 · function

```
iterator UsdPrimSubtreeRange::end() const
```

AST · строки 2664–2664

```
2664 Возвращает _end
```

<a id="sym-782005"></a>

## UsdPrimSubtreeRange::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2667 · function

```
const_iterator UsdPrimSubtreeRange::cend() const
```

AST · строки 2667–2667

```
2667 Возвращает _end
```

<a id="sym-782006"></a>

## UsdPrimSubtreeRange::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2670 · function

```
UsdPrimSubtreeRange::operator bool() const
```

Границы Ctags · строки 2670–2672

```
2671 Возвращает !empty()
```

<a id="sym-782007"></a>

## UsdPrimSubtreeRange::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2675 · function

```
bool UsdPrimSubtreeRange::equal(const UsdPrimSubtreeRange & other) const
```

AST · строки 2675–2677

```
2676 Возвращает _begin == other._begin && _end == other._end
```

<a id="sym-782008"></a>

## UsdPrimSubtreeRange::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2680 · function

```
reference UsdPrimSubtreeRange::front() const
```

AST · строки 2680–2683

```
2681 Вызывает TF_DEV_AXIOM(!empty())
2682 Возвращает *begin()
```

<a id="sym-782009"></a>

## UsdPrimSubtreeRange::advance_begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2686 · function

```
UsdPrimSubtreeRange & UsdPrimSubtreeRange::advance_begin(difference_type n)
```

Границы Ctags · строки 2686–2689

```
2687 Вызывает std::advance(_begin, n)
2688 Возвращает *this
```

<a id="sym-782010"></a>

## UsdPrimSubtreeRange::advance_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2692 · function

```
UsdPrimSubtreeRange & UsdPrimSubtreeRange::advance_end(difference_type n)
```

Границы Ctags · строки 2692–2695

```
2693 Вызывает std::advance(_end, n)
2694 Возвращает *this
```

<a id="sym-782011"></a>

## UsdPrimSubtreeRange::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2698 · function

```
bool UsdPrimSubtreeRange::empty() const
```

AST · строки 2698–2698

```
2698 Возвращает begin() == end()
```

<a id="sym-782012"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2702 · function

```
bool operator ==(const UsdPrimSubtreeRange & lhs,const UsdPrimSubtreeRange & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2702–2705

```
2704 Возвращает lhs.equal(rhs)
```

<a id="sym-782013"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2709 · function

```
bool operator ==(const UsdPrimSubtreeRange & lhs,const ForwardRange & rhs)
```

AST · строки 2709–2720

```
2711 Операция — static_assert( std::is_convertible< typename decltype(std::cbegin(rhs))::iterator_category, std::forward_iterator_tag>::value, "rhs must be a forward iterator." );
2717 Возвращает (std::distance(std::cbegin(lhs), std::cend(lhs)) == std::distance(std::cbegin(rhs), std::cend(rhs))) && std::equal(std::cbegin(lhs), std::cend(lhs), std::cbegin(rhs))
```

<a id="sym-782014"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2724 · function

```
bool operator ==(const ForwardRange & lhs,const UsdPrimSubtreeRange & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 2724–2727

```
2726 Возвращает rhs == lhs
```

<a id="sym-782015"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2730 · function

```
bool operator !=(const UsdPrimSubtreeRange & lhs,const UsdPrimSubtreeRange & rhs)
```

AST · строки 2730–2733

```
2732 Возвращает !lhs.equal(rhs)
```

<a id="sym-782016"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2737 · function

```
bool operator !=(const ForwardRange & lhs,const UsdPrimSubtreeRange & rhs)
```

AST · строки 2737–2740

```
2739 Возвращает !(lhs == rhs)
```

<a id="sym-782017"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2744 · function

```
bool operator !=(const UsdPrimSubtreeRange & lhs,const ForwardRange & rhs)
```

AST · строки 2744–2747

```
2746 Возвращает !(lhs == rhs)
```

<a id="sym-782018"></a>

## UsdPrim::GetFilteredDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2762 · function

```
UsdPrimSubtreeRange UsdPrim::GetFilteredDescendants(const Usd_PrimFlagsPredicate & pred) const
```

AST · строки 2762–2766

```
2764 Возвращает _MakeDescendantsRange( Usd_CreatePredicateForTraversal(_Prim(), _ProxyPrimPath(), pred))
```

<a id="sym-782019"></a>

## UsdPrim::GetAllDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2769 · function

```
UsdPrimSubtreeRange UsdPrim::GetAllDescendants() const
```

Возвращает результат GetFilteredDescendants с аргументами UsdPrimAllPrimsPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2769–2772

```
2771 Возвращает GetFilteredDescendants(UsdPrimAllPrimsPredicate)
```

<a id="sym-782020"></a>

## UsdPrim::GetDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2775 · function

```
UsdPrimSubtreeRange UsdPrim::GetDescendants() const
```

Возвращает результат GetFilteredDescendants с аргументами UsdPrimDefaultPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2775–2778

```
2777 Возвращает GetFilteredDescendants(UsdPrimDefaultPredicate)
```

<a id="sym-782021"></a>

## UsdPrim::_MakeDescendantsRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2782 · function

```
UsdPrim::SubtreeRange UsdPrim::_MakeDescendantsRange(const Usd_PrimFlagsPredicate & pred) const
```

AST · строки 2782–2794

```
2783 Объявляет — Usd_PrimDataConstPtr firstChild = get_pointer(_Prim());
2784 Объявляет — SdfPath firstChildPath = _ProxyPrimPath();
2785 Объявляет — Usd_PrimDataConstPtr endChild = firstChild;
2786 Объявляет — SdfPath endChildPath = firstChildPath;
2787 Если (Usd_MoveToChild(firstChild, firstChildPath, pred))
2788   Цикл с условием — while (Usd_MoveToNextSiblingOrParent(endChild, endChildPath, pred))
2791 Возвращает SubtreeRange( SubtreeIterator(firstChild, firstChildPath, pred), SubtreeIterator(endChild, endChildPath, pred))
```

<a id="sym-782022"></a>

## UsdObject::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2801 · function

```
UsdPrim UsdObject::GetPrim() const
```

Возвращает результат UsdPrim с аргументами _prim, _proxyPrimPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2801–2804

```
2803 Возвращает UsdPrim(_prim, _proxyPrimPath)
```

<a id="sym-782023"></a>

## UsdPrimCompositionQueryArc::~UsdPrimCompositionQueryArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 39 · prototype

```
UsdPrimCompositionQueryArc::~UsdPrimCompositionQueryArc()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782024"></a>

## UsdPrimCompositionQueryArc::GetTargetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 61 · prototype

```
USD_API PcpNodeRef UsdPrimCompositionQueryArc::GetTargetNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782025"></a>

## UsdPrimCompositionQueryArc::GetIntroducingNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 69 · prototype

```
USD_API PcpNodeRef UsdPrimCompositionQueryArc::GetIntroducingNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782026"></a>

## UsdPrimCompositionQueryArc::GetTargetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 79 · prototype

```
USD_API SdfLayerHandle UsdPrimCompositionQueryArc::GetTargetLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782027"></a>

## UsdPrimCompositionQueryArc::GetTargetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 84 · prototype

```
USD_API SdfPath UsdPrimCompositionQueryArc::GetTargetPrimPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782028"></a>

## UsdPrimCompositionQueryArc::MakeResolveTargetUpTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 97 · prototype

```
USD_API UsdResolveTarget UsdPrimCompositionQueryArc::MakeResolveTargetUpTo(const SdfLayerHandle & subLayer=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782029"></a>

## UsdPrimCompositionQueryArc::MakeResolveTargetStrongerThan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 110 · prototype

```
USD_API UsdResolveTarget UsdPrimCompositionQueryArc::MakeResolveTargetStrongerThan(const SdfLayerHandle & subLayer=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782030"></a>

## UsdPrimCompositionQueryArc::GetIntroducingLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 129 · prototype

```
USD_API SdfLayerHandle UsdPrimCompositionQueryArc::GetIntroducingLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782031"></a>

## UsdPrimCompositionQueryArc::GetIntroducingPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 142 · prototype

```
USD_API SdfPath UsdPrimCompositionQueryArc::GetIntroducingPrimPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782032"></a>

## UsdPrimCompositionQueryArc::GetIntroducingListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 154 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::GetIntroducingListEditor(SdfReferenceEditorProxy * editor,SdfReference * ref) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782033"></a>

## UsdPrimCompositionQueryArc::GetIntroducingListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 167 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::GetIntroducingListEditor(SdfPayloadEditorProxy * editor,SdfPayload * payload) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782034"></a>

## UsdPrimCompositionQueryArc::GetIntroducingListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 180 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::GetIntroducingListEditor(SdfPathEditorProxy * editor,SdfPath * path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782035"></a>

## UsdPrimCompositionQueryArc::GetIntroducingListEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 193 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::GetIntroducingListEditor(SdfNameEditorProxy * editor,std::string * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782036"></a>

## UsdPrimCompositionQueryArc::GetArcType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 205 · prototype

```
USD_API PcpArcType UsdPrimCompositionQueryArc::GetArcType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782037"></a>

## UsdPrimCompositionQueryArc::IsImplicit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 212 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::IsImplicit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782038"></a>

## UsdPrimCompositionQueryArc::IsAncestral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 217 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::IsAncestral() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782039"></a>

## UsdPrimCompositionQueryArc::HasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 222 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::HasSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782040"></a>

## UsdPrimCompositionQueryArc::IsIntroducedInRootLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 229 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::IsIntroducedInRootLayerStack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782041"></a>

## UsdPrimCompositionQueryArc::IsIntroducedInRootLayerPrimSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 235 · prototype

```
USD_API bool UsdPrimCompositionQueryArc::IsIntroducedInRootLayerPrimSpec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782042"></a>

## UsdPrimCompositionQueryArc::UsdPrimCompositionQueryArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 242 · prototype

```
UsdPrimCompositionQueryArc::UsdPrimCompositionQueryArc(const PcpNodeRef & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-782043"></a>

## UsdPrimCompositionQuery::Filter::Filter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 342 · function

```
UsdPrimCompositionQuery::Filter::Filter()
```

AST · строки 342–342

```
342 Пустое тело функции.
```

<a id="sym-782044"></a>

## UsdPrimCompositionQuery::Filter::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 344 · function

```
bool UsdPrimCompositionQuery::Filter::operator ==(const Filter & rhs)
```

AST · строки 344–349

```
345 Возвращает arcIntroducedFilter == rhs.arcIntroducedFilter && arcTypeFilter == rhs.arcTypeFilter && dependencyTypeFilter == rhs.dependencyTypeFilter && hasSpecsFilter == rhs.hasSpecsFilter
```

<a id="sym-782045"></a>

## UsdPrimCompositionQuery::Filter::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 351 · function

```
bool UsdPrimCompositionQuery::Filter::operator !=(const Filter & rhs)
```

AST · строки 351–353

```
352 Возвращает !(*this == rhs)
```

<a id="sym-782046"></a>

## UsdPrimCompositionQuery::GetDirectReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 359 · prototype

```
USD_API UsdPrimCompositionQuery UsdPrimCompositionQuery::GetDirectReferences(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782047"></a>

## UsdPrimCompositionQuery::GetDirectInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 364 · prototype

```
USD_API UsdPrimCompositionQuery UsdPrimCompositionQuery::GetDirectInherits(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782048"></a>

## UsdPrimCompositionQuery::GetDirectRootLayerArcs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 370 · prototype

```
USD_API UsdPrimCompositionQuery UsdPrimCompositionQuery::GetDirectRootLayerArcs(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782049"></a>

## UsdPrimCompositionQuery::UsdPrimCompositionQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 375 · prototype

```
USD_API UsdPrimCompositionQuery::UsdPrimCompositionQuery(const UsdPrim & prim,const Filter & filter=Filter ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782050"></a>

## UsdPrimCompositionQuery::~UsdPrimCompositionQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 378 · prototype

```
UsdPrimCompositionQuery::~UsdPrimCompositionQuery()
```

Явное объявление · строки 378–378

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782051"></a>

## UsdPrimCompositionQuery::SetFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 382 · prototype

```
USD_API void UsdPrimCompositionQuery::SetFilter(const Filter & filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-782052"></a>

## UsdPrimCompositionQuery::GetFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 386 · prototype

```
USD_API Filter UsdPrimCompositionQuery::GetFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782053"></a>

## UsdPrimCompositionQuery::GetCompositionArcs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primCompositionQuery.h, строка 392 · prototype

```
USD_API std::vector<UsdPrimCompositionQueryArc> UsdPrimCompositionQuery::GetCompositionArcs()
```

Реализация для этой записи пока не установлена.

<a id="sym-782054"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 32 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-782055"></a>

## Usd_PrimData::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 67 · function

```
const SdfPath & Usd_PrimData::GetPath() const
```

Границы Ctags · строки 67–67

```
67 Возвращает _path
```

<a id="sym-782056"></a>

## Usd_PrimData::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 69 · function

```
const TfToken & Usd_PrimData::GetName() const
```

Границы Ctags · строки 69–69

```
69 Возвращает GetPath().GetNameToken()
```

<a id="sym-782057"></a>

## Usd_PrimData::GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 71 · function

```
UsdStage * Usd_PrimData::GetStage() const
```

AST · строки 71–71

```
71 Возвращает _stage
```

<a id="sym-782058"></a>

## Usd_PrimData::GetPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 74 · function

```
const UsdPrimDefinition & Usd_PrimData::GetPrimDefinition() const
```

Возвращает результат _primTypeInfo->GetPrimDefinition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–76

```
75 Возвращает _primTypeInfo->GetPrimDefinition()
```

<a id="sym-782059"></a>

## Usd_PrimData::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 80 · function

```
const TfToken & Usd_PrimData::GetTypeName() const
```

Возвращает результат _primTypeInfo->GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–82

```
81 Возвращает _primTypeInfo->GetTypeName()
```

<a id="sym-782060"></a>

## Usd_PrimData::GetPrimTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 85 · function

```
const UsdPrimTypeInfo & Usd_PrimData::GetPrimTypeInfo() const
```

Границы Ctags · строки 85–87

```
86 Возвращает *_primTypeInfo
```

<a id="sym-782061"></a>

## Usd_PrimData::IsPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 90 · function

```
bool Usd_PrimData::IsPseudoRoot() const
```

Возвращает результат индексирования _flags значением Usd_PrimPseudoRootFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 90–90

```
90 Возвращает _flags[Usd_PrimPseudoRootFlag]
```

<a id="sym-782062"></a>

## Usd_PrimData::IsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 94 · function

```
bool Usd_PrimData::IsActive() const
```

Возвращает результат индексирования _flags значением Usd_PrimActiveFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 94–94

```
94 Возвращает _flags[Usd_PrimActiveFlag]
```

<a id="sym-782063"></a>

## Usd_PrimData::IsLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 99 · function

```
bool Usd_PrimData::IsLoaded() const
```

Возвращает результат индексирования _flags значением Usd_PrimLoadedFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 99–99

```
99 Возвращает _flags[Usd_PrimLoadedFlag]
```

<a id="sym-782064"></a>

## Usd_PrimData::IsModel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 103 · function

```
bool Usd_PrimData::IsModel() const
```

Возвращает результат индексирования _flags значением Usd_PrimModelFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 103–103

```
103 Возвращает _flags[Usd_PrimModelFlag]
```

<a id="sym-782065"></a>

## Usd_PrimData::IsGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 108 · function

```
bool Usd_PrimData::IsGroup() const
```

Возвращает результат индексирования _flags значением Usd_PrimGroupFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 108–108

```
108 Возвращает _flags[Usd_PrimGroupFlag]
```

<a id="sym-782066"></a>

## Usd_PrimData::IsComponent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 110 · function

```
bool Usd_PrimData::IsComponent() const
```

Возвращает результат индексирования _flags значением Usd_PrimComponentFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 110–110

```
110 Возвращает _flags[Usd_PrimComponentFlag]
```

<a id="sym-782067"></a>

## Usd_PrimData::IsSubComponent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 113 · prototype

```
USD_API bool Usd_PrimData::IsSubComponent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782068"></a>

## Usd_PrimData::IsAbstract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 116 · function

```
bool Usd_PrimData::IsAbstract() const
```

Возвращает результат индексирования _flags значением Usd_PrimAbstractFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 116–116

```
116 Возвращает _flags[Usd_PrimAbstractFlag]
```

<a id="sym-782069"></a>

## Usd_PrimData::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 120 · function

```
bool Usd_PrimData::IsDefined() const
```

Возвращает результат индексирования _flags значением Usd_PrimDefinedFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 120–120

```
120 Возвращает _flags[Usd_PrimDefinedFlag]
```

<a id="sym-782070"></a>

## Usd_PrimData::HasDefiningSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 124 · function

```
bool Usd_PrimData::HasDefiningSpecifier() const
```

Возвращает результат индексирования _flags значением Usd_PrimHasDefiningSpecifierFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 124–126

```
125 Возвращает _flags[Usd_PrimHasDefiningSpecifierFlag]
```

<a id="sym-782071"></a>

## Usd_PrimData::HasPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 129 · function

```
bool Usd_PrimData::HasPayload() const
```

Возвращает результат индексирования _flags значением Usd_PrimHasPayloadFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 129–129

```
129 Возвращает _flags[Usd_PrimHasPayloadFlag]
```

<a id="sym-782072"></a>

## Usd_PrimData::MayHaveOpinionsInClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 134 · function

```
bool Usd_PrimData::MayHaveOpinionsInClips() const
```

Возвращает результат индексирования _flags значением Usd_PrimClipsFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 134–134

```
134 Возвращает _flags[Usd_PrimClipsFlag]
```

<a id="sym-782073"></a>

## Usd_PrimData::GetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 138 · prototype

```
USD_API SdfSpecifier Usd_PrimData::GetSpecifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782074"></a>

## Usd_PrimData::GetParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 146 · prototype

```
USD_API Usd_PrimDataConstPtr Usd_PrimData::GetParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782075"></a>

## Usd_PrimData::GetPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 169 · prototype

```
USD_API const class PcpPrimIndex & Usd_PrimData::GetPrimIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782076"></a>

## Usd_PrimData::GetSourcePrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 178 · prototype

```
USD_API const class PcpPrimIndex & Usd_PrimData::GetSourcePrimIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782077"></a>

## Usd_PrimData::GetFirstChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 185 · function

```
Usd_PrimDataPtr Usd_PrimData::GetFirstChild() const
```

AST · строки 185–185

```
185 Возвращает _firstChild
```

<a id="sym-782078"></a>

## Usd_PrimData::GetNextSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 188 · function

```
Usd_PrimDataPtr Usd_PrimData::GetNextSibling() const
```

AST · строки 188–191

```
189 Возвращает !_nextSiblingOrParent.BitsAs<bool>() ? _nextSiblingOrParent.Get() : nullptr
```

<a id="sym-782079"></a>

## Usd_PrimData::GetParentLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 196 · function

```
Usd_PrimDataPtr Usd_PrimData::GetParentLink() const
```

AST · строки 196–199

```
197 Возвращает _nextSiblingOrParent.BitsAs<bool>() ? _nextSiblingOrParent.Get() : nullptr
```

<a id="sym-782080"></a>

## Usd_PrimData::GetNextPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 204 · function

```
Usd_PrimDataPtr Usd_PrimData::GetNextPrim() const
```

AST · строки 204–212

```
205 Если (Usd_PrimDataPtr sibling = GetNextSibling())
206   Возвращает sibling
207 Цикл — for (Usd_PrimDataPtr p = GetParentLink(); p; p = p->GetParentLink())
208   Если (Usd_PrimDataPtr sibling = p->GetNextSibling())
209     Возвращает sibling
211 Возвращает nullptr
```

<a id="sym-782081"></a>

## Usd_PrimData::GetPrimDataAtPathOrInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 218 · prototype

```
USD_API Usd_PrimDataConstPtr Usd_PrimData::GetPrimDataAtPathOrInPrototype(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782082"></a>

## Usd_PrimData::IsInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 226 · function

```
bool Usd_PrimData::IsInstance() const
```

Возвращает результат индексирования _flags значением Usd_PrimInstanceFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 226–226

```
226 Возвращает _flags[Usd_PrimInstanceFlag]
```

<a id="sym-782083"></a>

## Usd_PrimData::IsPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 229 · function

```
bool Usd_PrimData::IsPrototype() const
```

AST · строки 229–231

```
230 Возвращает IsInPrototype() && GetPath().IsRootPrimPath()
```

<a id="sym-782084"></a>

## Usd_PrimData::IsInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 235 · function

```
bool Usd_PrimData::IsInPrototype() const
```

Возвращает результат индексирования _flags значением Usd_PrimPrototypeFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 235–235

```
235 Возвращает _flags[Usd_PrimPrototypeFlag]
```

<a id="sym-782085"></a>

## Usd_PrimData::GetPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 239 · prototype

```
USD_API Usd_PrimDataConstPtr Usd_PrimData::GetPrototype() const
```

Комментарий исходника

```
If this prim is an instance, return the prim data for the corresponding
prototype.  Otherwise, return nullptr.
```

<a id="sym-782086"></a>

## Usd_PrimData::Usd_PrimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 247 · prototype

```
USD_API Usd_PrimData::Usd_PrimData(UsdStage * stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782087"></a>

## Usd_PrimData::~Usd_PrimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 249 · prototype

```
USD_API Usd_PrimData::~Usd_PrimData()
```

Реализация для этой записи пока не установлена.

<a id="sym-782088"></a>

## Usd_PrimData::_ComposeAndCacheFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 252 · prototype

```
void Usd_PrimData::_ComposeAndCacheFlags(Usd_PrimDataConstPtr parent,bool isPrototypePrim)
```

Комментарий исходника

```
Compute and store type info and cached flags.
```

<a id="sym-782089"></a>

## Usd_PrimData::_GetFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 257 · function

```
const Usd_PrimFlagBits & Usd_PrimData::_GetFlags() const
```

Границы Ctags · строки 257–259

```
258 Возвращает _flags
```

<a id="sym-782090"></a>

## Usd_PrimData::_ComposePrimChildNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 267 · prototype

```
bool Usd_PrimData::_ComposePrimChildNames(TfTokenVector * nameOrder)
```

Комментарий исходника

```
Composes the prim children, reporting errors as they occur. Returns true
on success false on failure.
```

<a id="sym-782091"></a>

## Usd_PrimData::_SetSiblingLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 269 · function

```
void Usd_PrimData::_SetSiblingLink(Usd_PrimDataPtr sibling)
```

Передаёт управление _nextSiblingOrParent.Set с аргументами sibling, /* isParent */ false. Сам вызов записан как отдельная инструкция.

AST · строки 269–271

```
270 Вызывает _nextSiblingOrParent.Set(sibling, /* isParent */ false)
```

<a id="sym-782092"></a>

## Usd_PrimData::_SetParentLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 273 · function

```
void Usd_PrimData::_SetParentLink(Usd_PrimDataPtr parent)
```

Передаёт управление _nextSiblingOrParent.Set с аргументами parent, /* isParent */ true. Сам вызов записан как отдельная инструкция.

AST · строки 273–275

```
274 Вызывает _nextSiblingOrParent.Set(parent, /* isParent */ true)
```

<a id="sym-782093"></a>

## Usd_PrimData::_MarkDead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 278 · function

```
void Usd_PrimData::_MarkDead()
```

AST · строки 278–282

```
279 Записывает в _flags[Usd_PrimDeadFlag] значение true
280 Записывает в _stage значение nullptr
281 Записывает в _primIndex значение nullptr
```

<a id="sym-782094"></a>

## Usd_PrimData::_IsDead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 285 · function

```
bool Usd_PrimData::_IsDead() const
```

Возвращает результат индексирования _flags значением Usd_PrimDeadFlag. Проверка допустимости индекса внутри оператора [] зависит от типа _flags.

AST · строки 285–285

```
285 Возвращает _flags[Usd_PrimDeadFlag]
```

<a id="sym-782095"></a>

## Usd_PrimData::_SetMayHaveOpinionsInClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 289 · function

```
void Usd_PrimData::_SetMayHaveOpinionsInClips(bool hasClips)
```

AST · строки 289–291

```
290 Записывает в _flags[Usd_PrimClipsFlag] значение hasClips
```

<a id="sym-782096"></a>

## Usd_PrimData::_ChildrenBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 293 · prototype

```
class:Usd_PrimDataSiblingIterator Usd_PrimData::_ChildrenBegin() const
```

[Разбор связанной реализации](symbols-0783.md#sym-782111)

<a id="sym-782097"></a>

## Usd_PrimData::_ChildrenEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 294 · prototype

```
class:Usd_PrimDataSiblingIterator Usd_PrimData::_ChildrenEnd() const
```

[Разбор связанной реализации](symbols-0783.md#sym-782112)

<a id="sym-782098"></a>

## Usd_PrimData::_SubtreeBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 296 · prototype

```
class:Usd_PrimDataSubtreeIterator Usd_PrimData::_SubtreeBegin() const
```

[Разбор связанной реализации](symbols-0783.md#sym-782121)

<a id="sym-782099"></a>

## Usd_PrimData::_SubtreeEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 297 · prototype

```
class:Usd_PrimDataSubtreeIterator Usd_PrimData::_SubtreeEnd() const
```

[Разбор связанной реализации](symbols-0783.md#sym-782122)

<a id="sym-782100"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 310 · function

```
void TfDelegatedCountIncrement(const Usd_PrimData * prim)
```

Передаёт управление prim->_refCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 310–312

```
311 Вызывает prim->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-782101"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 313 · function

```
void TfDelegatedCountDecrement(const Usd_PrimData * prim)
```

AST · строки 313–316

```
314 Если (prim->_refCount.fetch_sub(1, std::memory_order_release) == 1)
315   Операция — delete prim
```

<a id="sym-782102"></a>

## Usd_IsDead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 323 · function

```
bool Usd_IsDead(Usd_PrimData const * p)
```

Возвращает результат p->_IsDead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–325

```
324 Возвращает p->_IsDead()
```

<a id="sym-782103"></a>

## Usd_PrimDataSiblingIterator::Usd_PrimDataSiblingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 342 · prototype

```
Usd_PrimDataSiblingIterator::Usd_PrimDataSiblingIterator()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782104"></a>

## Usd_PrimDataSiblingIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 344 · function

```
reference Usd_PrimDataSiblingIterator::operator *() const
```

AST · строки 344–344

```
344 Возвращает _underlyingIterator
```

<a id="sym-782105"></a>

## Usd_PrimDataSiblingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 347 · function

```
Usd_PrimDataSiblingIterator & Usd_PrimDataSiblingIterator::operator ++()
```

Границы Ctags · строки 347–350

```
348 Вызывает increment()
349 Возвращает *this
```

<a id="sym-782106"></a>

## Usd_PrimDataSiblingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 353 · function

```
Usd_PrimDataSiblingIterator Usd_PrimDataSiblingIterator::operator ++(int)
```

AST · строки 353–357

```
354 Объявляет — Usd_PrimDataSiblingIterator result = *this;
355 Вызывает increment()
356 Возвращает result
```

<a id="sym-782107"></a>

## Usd_PrimDataSiblingIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 359 · function

```
bool Usd_PrimDataSiblingIterator::operator ==(const Usd_PrimDataSiblingIterator & other) const
```

Результат определяет оператор == для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 359–361

```
360 Возвращает _underlyingIterator == other._underlyingIterator
```

<a id="sym-782108"></a>

## Usd_PrimDataSiblingIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 363 · function

```
bool Usd_PrimDataSiblingIterator::operator !=(const Usd_PrimDataSiblingIterator & other) const
```

Результат определяет оператор != для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 363–365

```
364 Возвращает _underlyingIterator != other._underlyingIterator
```

<a id="sym-782109"></a>

## Usd_PrimDataSiblingIterator::Usd_PrimDataSiblingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 371 · function

```
Usd_PrimDataSiblingIterator::Usd_PrimDataSiblingIterator(const _UnderylingIterator & i)
```

AST · строки 371–372

```
372 Инициализирует — : _underlyingIterator(i)
372 Пустое тело функции.
```

<a id="sym-782110"></a>

## Usd_PrimDataSiblingIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 374 · function

```
void Usd_PrimDataSiblingIterator::increment()
```

AST · строки 374–376

```
375 Записывает в _underlyingIterator значение _underlyingIterator->GetNextSibling()
```

<a id="sym-782111"></a>

## Usd_PrimData::_ChildrenBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 382 · function

```
Usd_PrimDataSiblingIterator Usd_PrimData::_ChildrenBegin() const
```

Возвращает результат Usd_PrimDataSiblingIterator с аргументами _firstChild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Usd_PrimDataSiblingIterator(_firstChild)
```

<a id="sym-782112"></a>

## Usd_PrimData::_ChildrenEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 388 · function

```
Usd_PrimDataSiblingIterator Usd_PrimData::_ChildrenEnd() const
```

Возвращает результат Usd_PrimDataSiblingIterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает Usd_PrimDataSiblingIterator(0)
```

<a id="sym-782113"></a>

## Usd_PrimDataSubtreeIterator::Usd_PrimDataSubtreeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 404 · prototype

```
Usd_PrimDataSubtreeIterator::Usd_PrimDataSubtreeIterator()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782114"></a>

## Usd_PrimDataSubtreeIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 406 · function

```
reference Usd_PrimDataSubtreeIterator::operator *() const
```

AST · строки 406–406

```
406 Возвращает _underlyingIterator
```

<a id="sym-782115"></a>

## Usd_PrimDataSubtreeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 409 · function

```
Usd_PrimDataSubtreeIterator & Usd_PrimDataSubtreeIterator::operator ++()
```

Границы Ctags · строки 409–412

```
410 Вызывает increment()
411 Возвращает *this
```

<a id="sym-782116"></a>

## Usd_PrimDataSubtreeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 415 · function

```
Usd_PrimDataSubtreeIterator Usd_PrimDataSubtreeIterator::operator ++(int)
```

AST · строки 415–419

```
416 Объявляет — Usd_PrimDataSubtreeIterator result = *this;
417 Вызывает increment()
418 Возвращает result
```

<a id="sym-782117"></a>

## Usd_PrimDataSubtreeIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 421 · function

```
bool Usd_PrimDataSubtreeIterator::operator ==(const Usd_PrimDataSubtreeIterator & other) const
```

Результат определяет оператор == для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 421–423

```
422 Возвращает _underlyingIterator == other._underlyingIterator
```

<a id="sym-782118"></a>

## Usd_PrimDataSubtreeIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 425 · function

```
bool Usd_PrimDataSubtreeIterator::operator !=(const Usd_PrimDataSubtreeIterator & other) const
```

Результат определяет оператор != для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 425–427

```
426 Возвращает _underlyingIterator != other._underlyingIterator
```

<a id="sym-782119"></a>

## Usd_PrimDataSubtreeIterator::Usd_PrimDataSubtreeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 434 · function

```
Usd_PrimDataSubtreeIterator::Usd_PrimDataSubtreeIterator(const _UnderlyingIterator & i)
```

AST · строки 434–435

```
435 Инициализирует — : _underlyingIterator(i)
435 Пустое тело функции.
```

<a id="sym-782120"></a>

## Usd_PrimDataSubtreeIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 437 · function

```
void Usd_PrimDataSubtreeIterator::increment()
```

AST · строки 437–441

```
438 Записывает в _underlyingIterator значение _underlyingIterator->GetFirstChild() ? _underlyingIterator->GetFirstChild() : _underlyingIterator->GetNextPrim()
```

<a id="sym-782121"></a>

## Usd_PrimData::_SubtreeBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 447 · function

```
Usd_PrimDataSubtreeIterator Usd_PrimData::_SubtreeBegin() const
```

AST · строки 447–451

```
449 Возвращает Usd_PrimDataSubtreeIterator( _firstChild ? _firstChild : GetNextPrim())
```

<a id="sym-782122"></a>

## Usd_PrimData::_SubtreeEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 454 · function

```
Usd_PrimDataSubtreeIterator Usd_PrimData::_SubtreeEnd() const
```

AST · строки 454–457

```
456 Возвращает Usd_PrimDataSubtreeIterator(GetNextPrim())
```

<a id="sym-782123"></a>

## Usd_IsInstanceProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 465 · function

```
bool Usd_IsInstanceProxy(const PrimDataPtr & p,const SdfPath & proxyPrimPath)
```

AST · строки 465–468

```
467 Возвращает !proxyPrimPath.IsEmpty()
```

<a id="sym-782124"></a>

## Usd_CreatePredicateForTraversal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 479 · function

```
Usd_PrimFlagsPredicate Usd_CreatePredicateForTraversal(const PrimDataPtr & p,const SdfPath & proxyPrimPath,Usd_PrimFlagsPredicate pred)
```

AST · строки 479–491

```
486 Если (!Usd_IsInstanceProxy(p, proxyPrimPath) && !pred.IncludeInstanceProxiesInTraversal())
488   Вызывает pred.TraverseInstanceProxies(false)
490 Возвращает pred
```

<a id="sym-782125"></a>

## Usd_MoveToParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 499 · function

```
void Usd_MoveToParent(PrimDataPtr & p,SdfPath & proxyPrimPath)
```

AST · строки 499–514

```
501 Записывает в p значение p->GetParent()
503 Если (!proxyPrimPath.IsEmpty())
504   Записывает в proxyPrimPath значение proxyPrimPath.GetParentPath()
506   Если (p && p->IsPrototype())
507     Записывает в p значение p->GetPrimDataAtPathOrInPrototype(proxyPrimPath)
508     Если (TF_VERIFY(p, "No prim at <%s>", proxyPrimPath.GetText()) && p->GetPath() == proxyPrimPath)
510       Записывает в proxyPrimPath значение SdfPath()
```

<a id="sym-782126"></a>

## Usd_MoveToNextSiblingOrParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 529 · function

```
bool Usd_MoveToNextSiblingOrParent(PrimDataPtr & p,SdfPath & proxyPrimPath,PrimDataPtr end,const Usd_PrimFlagsPredicate & pred)
```

AST · строки 529–567

```
535 Объявляет — const bool isInstanceProxy = Usd_IsInstanceProxy(p, proxyPrimPath);
537 Объявляет — PrimDataPtr next = p->GetNextSibling();
538 Цикл с условием — while (next && next != end && !Usd_EvalPredicate(pred, next, isInstanceProxy))
540   Записывает в p значение next
541   Записывает в next значение p->GetNextSibling()
543 Записывает в p значение next ? next : p->GetParentLink()
545 Если (!proxyPrimPath.IsEmpty())
546   Если (p == end)
547     Записывает в proxyPrimPath значение SdfPath()
549   Иначе
549     Если (p == next)
550       Записывает в proxyPrimPath значение proxyPrimPath.GetParentPath().AppendChild(p->GetName())
553     Иначе
554       Записывает в proxyPrimPath значение proxyPrimPath.GetParentPath()
555       Если (p && p->IsPrototype())
556         Записывает в p значение p->GetPrimDataAtPathOrInPrototype(proxyPrimPath)
557         Если (TF_VERIFY(p, "No prim at <%s>", proxyPrimPath.GetText()) && p->GetPath() == proxyPrimPath)
559           Записывает в proxyPrimPath значение SdfPath()
566 Возвращает !next && p
```

<a id="sym-782127"></a>

## Usd_MoveToNextSiblingOrParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 572 · function

```
bool Usd_MoveToNextSiblingOrParent(PrimDataPtr & p,SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & pred)
```

AST · строки 572–577

```
575 Возвращает Usd_MoveToNextSiblingOrParent(p, proxyPrimPath, PrimDataPtr(nullptr), pred)
```

<a id="sym-782128"></a>

## Usd_MoveToChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 586 · function

```
bool Usd_MoveToChild(PrimDataPtr & p,SdfPath & proxyPrimPath,PrimDataPtr end,const Usd_PrimFlagsPredicate & pred)
```

AST · строки 586–613

```
590 Объявляет — bool isInstanceProxy = Usd_IsInstanceProxy(p, proxyPrimPath);
592 Объявляет — PrimDataPtr src = p;
593 Если (src->IsInstance())
594   Записывает в src значение src->GetPrototype()
595   Записывает в isInstanceProxy значение true
598 Если (PrimDataPtr child = src->GetFirstChild())
599   Если (isInstanceProxy)
600     Записывает в proxyPrimPath значение proxyPrimPath.IsEmpty() ? p->GetPath().AppendChild(child->GetName()) : proxyPrimPath.AppendChild(child->GetName())
605   Записывает в p значение child
607   Если (Usd_EvalPredicate(pred, p, isInstanceProxy) || !Usd_MoveToNextSiblingOrParent(p, proxyPrimPath, end, pred))
609     Возвращает true
612 Возвращает false
```

<a id="sym-782129"></a>

## Usd_MoveToChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primData.h, строка 618 · function

```
bool Usd_MoveToChild(PrimDataPtr & p,SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & pred)
```

AST · строки 618–622

```
621 Возвращает Usd_MoveToChild(p, proxyPrimPath, PrimDataPtr(nullptr), pred)
```

<a id="sym-782130"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 23 · prototype

```
void TfDelegatedCountIncrement(const class Usd_PrimData * prim)
```

Комментарий исходника

```
Forward declare TfDelegatedCountPtr requirements.  Defined in primData.h.
```

<a id="sym-782131"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 24 · prototype

```
void TfDelegatedCountDecrement(const class Usd_PrimData * prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782132"></a>

## Usd_ThrowExpiredPrimAccessError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 28 · prototype

```
USD_API void Usd_ThrowExpiredPrimAccessError(Usd_PrimData const * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-782133"></a>

## Usd_IsDead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 29 · prototype

```
bool Usd_IsDead(Usd_PrimData const * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-782134"></a>

## Usd_PrimDataHandle::Usd_PrimDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 49 · function

```
Usd_PrimDataHandle::Usd_PrimDataHandle()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-782135"></a>

## Usd_PrimDataHandle::Usd_PrimDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 51 · function

```
Usd_PrimDataHandle::Usd_PrimDataHandle(const Usd_PrimDataIPtr & primData)
```

AST · строки 51–52

```
52 Инициализирует — : _p(primData)
52 Пустое тело функции.
```

<a id="sym-782136"></a>

## Usd_PrimDataHandle::Usd_PrimDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 54 · function

```
Usd_PrimDataHandle::Usd_PrimDataHandle(const Usd_PrimDataConstIPtr & primData)
```

AST · строки 54–55

```
55 Инициализирует — : _p(primData)
55 Пустое тело функции.
```

<a id="sym-782137"></a>

## Usd_PrimDataHandle::Usd_PrimDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 57 · function

```
Usd_PrimDataHandle::Usd_PrimDataHandle(Usd_PrimDataPtr primData)
```

AST · строки 57–58

```
58 Инициализирует — : _p(TfDelegatedCountIncrementTag, primData)
58 Пустое тело функции.
```

<a id="sym-782138"></a>

## Usd_PrimDataHandle::Usd_PrimDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 60 · function

```
Usd_PrimDataHandle::Usd_PrimDataHandle(Usd_PrimDataConstPtr primData)
```

AST · строки 60–61

```
61 Инициализирует — : _p(TfDelegatedCountIncrementTag, primData)
61 Пустое тело функции.
```

<a id="sym-782139"></a>

## Usd_PrimDataHandle::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 64 · function

```
void Usd_PrimDataHandle::reset()
```

Передаёт управление _p.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает _p.reset()
```

<a id="sym-782140"></a>

## Usd_PrimDataHandle::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 67 · function

```
void Usd_PrimDataHandle::swap(Usd_PrimDataHandle & other)
```

Передаёт управление _p.swap с аргументами other._p. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает _p.swap(other._p)
```

<a id="sym-782141"></a>

## Usd_PrimDataHandle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 71 · function

```
element_type * Usd_PrimDataHandle::operator ->() const
```

AST · строки 71–79

```
72 Объявляет — element_type *p = _p.get();
73 Ветка препроцессора — #ifdef USD_CHECK_ALL_PRIM_ACCESSES
74   Если (!p || Usd_IsDead(p))
75     Вызывает Usd_ThrowExpiredPrimAccessError(p)
78 Возвращает p
```

<a id="sym-782142"></a>

## Usd_PrimDataHandle::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 83 · function

```
Usd_PrimDataHandle::operator bool() const
```

Границы Ctags · строки 83–86

```
84 Объявляет — element_type *p = _p.get();
85 Возвращает p && !Usd_IsDead(p)
```

<a id="sym-782143"></a>

## Usd_PrimDataHandle::GetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 90 · prototype

```
std::string Usd_PrimDataHandle::GetDescription(SdfPath const & proxyPrimPath) const
```

Комментарий исходника

```
Return a text description of this prim data, used primarily for
diagnostic purposes.
```

<a id="sym-782144"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 94 · function

```
bool operator ==(const Usd_PrimDataHandle & lhs,const Usd_PrimDataHandle & rhs)
```

Результат определяет оператор == для левого операнда lhs._p и правого операнда rhs._p.

AST · строки 94–97

```
96 Возвращает lhs._p == rhs._p
```

<a id="sym-782145"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 100 · function

```
bool operator !=(const Usd_PrimDataHandle & lhs,const Usd_PrimDataHandle & rhs)
```

AST · строки 100–103

```
102 Возвращает !(lhs == rhs)
```

<a id="sym-782146"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 106 · function

```
void swap(Usd_PrimDataHandle & lhs,Usd_PrimDataHandle & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 106–108

```
107 Вызывает lhs.swap(rhs)
```

<a id="sym-782147"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 111 · function

```
size_t hash_value(const Usd_PrimDataHandle & h)
```

AST · строки 111–113

```
112 Возвращает TfHash()(h._p.get())
```

<a id="sym-782148"></a>

## get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDataHandle.h, строка 115 · function

```
element_type * get_pointer(const Usd_PrimDataHandle & h)
```

Возвращает результат h._p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–117

```
116 Возвращает h._p.get()
```

<a id="sym-782149"></a>

## UsdPrimDefinition::~UsdPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 34 · prototype

```
UsdPrimDefinition::~UsdPrimDefinition()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782150"></a>

## UsdPrimDefinition::GetPropertyNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 38 · function

```
const TfTokenVector & UsdPrimDefinition::GetPropertyNames() const
```

Границы Ctags · строки 38–38

```
38 Возвращает _properties
```

<a id="sym-782151"></a>

## UsdPrimDefinition::GetAppliedAPISchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 42 · function

```
const TfTokenVector & UsdPrimDefinition::GetAppliedAPISchemas() const
```

Границы Ctags · строки 42–44

```
43 Возвращает _appliedAPISchemas
```

<a id="sym-782152"></a>

## UsdPrimDefinition::Property::Property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 64 · prototype

```
UsdPrimDefinition::Property::Property()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782153"></a>

## UsdPrimDefinition::Property::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 70 · prototype

```
USD_API const TfToken & UsdPrimDefinition::Property::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782154"></a>

## UsdPrimDefinition::Property::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 74 · function

```
UsdPrimDefinition::Property::operator bool() const
```

Границы Ctags · строки 74–77

```
76 Возвращает _layerAndPath
```

<a id="sym-782155"></a>

## UsdPrimDefinition::Property::IsAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 82 · prototype

```
USD_API bool UsdPrimDefinition::Property::IsAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782156"></a>

## UsdPrimDefinition::Property::IsRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 87 · prototype

```
USD_API bool UsdPrimDefinition::Property::IsRelationship() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782157"></a>

## UsdPrimDefinition::Property::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 105 · prototype

```
USD_API SdfSpecType UsdPrimDefinition::Property::GetSpecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782158"></a>

## UsdPrimDefinition::Property::ListMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 110 · prototype

```
USD_API TfTokenVector UsdPrimDefinition::Property::ListMetadataFields() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782159"></a>

## UsdPrimDefinition::Property::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 119 · prototype

```
bool UsdPrimDefinition::Property::GetMetadata(const TfToken & key,T * value) const
```

[Разбор связанной реализации](symbols-0783.md#sym-782218)

Комментарий исходника

```
Retrieves the fallback value for the metadata field named \p key,
that is defined for this property in the prim definition, and stores
it in \p value if possible.

Returns true if a value is defined for the given metadata \p key for
this property. Returns false otherwise.
```

<a id="sym-782160"></a>

## UsdPrimDefinition::Property::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 130 · prototype

```
bool UsdPrimDefinition::Property::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

[Разбор связанной реализации](symbols-0783.md#sym-782219)

Комментарий исходника

```
Retrieves the value at \p keyPath from the dictionary value for the
dictionary metadata field named \p key, that is defined for this
property in the prim definition, and stores it in \p value if
possible.

Returns true if a dictionary value is defined for the given metadata
\p key for this property and it contains a value at \p keyPath.
Returns false otherwise.
```

<a id="sym-782161"></a>

## UsdPrimDefinition::Property::GetVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 135 · prototype

```
USD_API SdfVariability UsdPrimDefinition::Property::GetVariability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782162"></a>

## UsdPrimDefinition::Property::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 140 · prototype

```
USD_API std::string UsdPrimDefinition::Property::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782163"></a>

## UsdPrimDefinition::Property::Property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 147 · function

```
UsdPrimDefinition::Property::Property(const TfToken & name,const _LayerAndPath * layerAndPath)
```

AST · строки 147–148

```
147 Инициализирует — : _name(name), _layerAndPath(layerAndPath)
148 Пустое тело функции.
```

<a id="sym-782164"></a>

## UsdPrimDefinition::Property::Property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 149 · function

```
UsdPrimDefinition::Property::Property(const _LayerAndPath * layerAndPath)
```

AST · строки 149–150

```
149 Инициализирует — : _layerAndPath(layerAndPath)
150 Пустое тело функции.
```

<a id="sym-782165"></a>

## UsdPrimDefinition::Attribute::Attribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 170 · prototype

```
UsdPrimDefinition::Attribute::Attribute()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782166"></a>

## UsdPrimDefinition::Attribute::Attribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 174 · prototype

```
USD_API UsdPrimDefinition::Attribute::Attribute(const Property & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-782167"></a>

## UsdPrimDefinition::Attribute::Attribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 178 · prototype

```
USD_API UsdPrimDefinition::Attribute::Attribute(Property && property)
```

Реализация для этой записи пока не установлена.

<a id="sym-782168"></a>

## UsdPrimDefinition::Attribute::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 182 · function

```
UsdPrimDefinition::Attribute::operator bool() const
```

Возвращает результат IsAttribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–184

```
183 Возвращает IsAttribute()
```

<a id="sym-782169"></a>

## UsdPrimDefinition::Attribute::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 203 · prototype

```
USD_API SdfValueTypeName UsdPrimDefinition::Attribute::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782170"></a>

## UsdPrimDefinition::Attribute::GetTypeNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 208 · prototype

```
USD_API TfToken UsdPrimDefinition::Attribute::GetTypeNameToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782171"></a>

## UsdPrimDefinition::Attribute::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 216 · prototype

```
bool UsdPrimDefinition::Attribute::GetFallbackValue(T * value) const
```

[Разбор связанной реализации](symbols-0783.md#sym-782220)

Комментарий исходника

```
Retrieves the fallback value of type \p T for this attribute and
stores it in \p value if possible.

Returns true if this attribute has a fallback value defined with
the expected type. Returns false otherwise.
```

<a id="sym-782172"></a>

## UsdPrimDefinition::Relationship::Relationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 236 · prototype

```
UsdPrimDefinition::Relationship::Relationship()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782173"></a>

## UsdPrimDefinition::Relationship::Relationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 240 · prototype

```
USD_API UsdPrimDefinition::Relationship::Relationship(const Property & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-782174"></a>

## UsdPrimDefinition::Relationship::Relationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 244 · prototype

```
USD_API UsdPrimDefinition::Relationship::Relationship(Property && property)
```

Реализация для этой записи пока не установлена.

<a id="sym-782175"></a>

## UsdPrimDefinition::Relationship::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 248 · function

```
UsdPrimDefinition::Relationship::operator bool() const
```

Возвращает результат IsRelationship без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–250

```
249 Возвращает IsRelationship()
```

<a id="sym-782176"></a>

## UsdPrimDefinition::GetPropertyDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 257 · prototype

```
USD_API Property UsdPrimDefinition::GetPropertyDefinition(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782177"></a>

## UsdPrimDefinition::GetAttributeDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 264 · prototype

```
USD_API Attribute UsdPrimDefinition::GetAttributeDefinition(const TfToken & attrName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782178"></a>

## UsdPrimDefinition::GetRelationshipDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 271 · prototype

```
USD_API Relationship UsdPrimDefinition::GetRelationshipDefinition(const TfToken & relName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782179"></a>

## UsdPrimDefinition::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 277 · prototype

```
USD_API SdfSpecType UsdPrimDefinition::GetSpecType(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782180"></a>

## UsdPrimDefinition::GetSchemaPropertySpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 285 · prototype

```
USD_API SdfPropertySpecHandle UsdPrimDefinition::GetSchemaPropertySpec(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782181"></a>

## UsdPrimDefinition::GetSchemaAttributeSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 294 · prototype

```
USD_API SdfAttributeSpecHandle UsdPrimDefinition::GetSchemaAttributeSpec(const TfToken & attrName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782182"></a>

## UsdPrimDefinition::GetSchemaRelationshipSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 303 · prototype

```
USD_API SdfRelationshipSpecHandle UsdPrimDefinition::GetSchemaRelationshipSpec(const TfToken & relName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782183"></a>

## UsdPrimDefinition::GetAttributeFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 312 · function

```
bool UsdPrimDefinition::GetAttributeFallbackValue(const TfToken & attrName,T * value) const
```

Возвращает результат _HasField с аргументами attrName, SdfFieldKeys->Default, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает _HasField(attrName, SdfFieldKeys->Default, value)
```

<a id="sym-782184"></a>

## UsdPrimDefinition::ListMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 320 · prototype

```
USD_API TfTokenVector UsdPrimDefinition::ListMetadataFields() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782185"></a>

## UsdPrimDefinition::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 329 · function

```
bool UsdPrimDefinition::GetMetadata(const TfToken & key,T * value) const
```

AST · строки 329–335

```
331 Если (UsdSchemaRegistry::IsDisallowedField(key))
332   Возвращает false
334 Возвращает _HasField(TfToken(), key, value)
```

<a id="sym-782186"></a>

## UsdPrimDefinition::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 346 · function

```
bool UsdPrimDefinition::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

AST · строки 346–353

```
349 Если (UsdSchemaRegistry::IsDisallowedField(key))
350   Возвращает false
352 Возвращает _HasFieldDictKey(TfToken(), key, keyPath, value)
```

<a id="sym-782187"></a>

## UsdPrimDefinition::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 358 · prototype

```
USD_API std::string UsdPrimDefinition::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782188"></a>

## UsdPrimDefinition::ListPropertyMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 364 · prototype

```
USD_API TfTokenVector UsdPrimDefinition::ListPropertyMetadataFields(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782189"></a>

## UsdPrimDefinition::GetPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 373 · function

```
bool UsdPrimDefinition::GetPropertyMetadata(const TfToken & propName,const TfToken & key,T * value) const
```

AST · строки 373–380

```
376 Если (Property prop = GetPropertyDefinition(propName))
377   Возвращает prop.GetMetadata(key, value)
379 Возвращает false
```

<a id="sym-782190"></a>

## UsdPrimDefinition::GetPropertyMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 391 · function

```
bool UsdPrimDefinition::GetPropertyMetadataByDictKey(const TfToken & propName,const TfToken & key,const TfToken & keyPath,T * value) const
```

AST · строки 391–399

```
395 Если (Property prop = GetPropertyDefinition(propName))
396   Возвращает prop.GetMetadataByDictKey(key, keyPath, value)
398 Возвращает false
```

<a id="sym-782191"></a>

## UsdPrimDefinition::GetPropertyDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 404 · prototype

```
USD_API std::string UsdPrimDefinition::GetPropertyDocumentation(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782192"></a>

## UsdPrimDefinition::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 430 · prototype

```
USD_API bool UsdPrimDefinition::FlattenTo(const SdfLayerHandle & layer,const SdfPath & path,SdfSpecifier newSpecSpecifier=SdfSpecifierOver) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782193"></a>

## UsdPrimDefinition::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 439 · prototype

```
USD_API UsdPrim UsdPrimDefinition::FlattenTo(const UsdPrim & parent,const TfToken & name,SdfSpecifier newSpecSpecifier=SdfSpecifierOver) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782194"></a>

## UsdPrimDefinition::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 447 · prototype

```
USD_API UsdPrim UsdPrimDefinition::FlattenTo(const UsdPrim & prim,SdfSpecifier newSpecSpecifier=SdfSpecifierOver) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782195"></a>

## Usd_GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 460 · function

```
bool Usd_GetFallbackValue(const UsdPrimDefinition & primDef,const TfToken & propName,const TfToken & fieldName,const TfToken & keyPath,T * value)
```

AST · строки 460–470

```
467 Возвращает keyPath.IsEmpty() ? primDef._HasField(propName, fieldName, value) : primDef._HasFieldDictKey(propName, fieldName, keyPath, value)
```

<a id="sym-782196"></a>

## UsdPrimDefinition::_LayerAndPath::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 485 · function

```
bool UsdPrimDefinition::_LayerAndPath::HasField(const TfToken & fieldName,T * value) const
```

Возвращает результат layer->HasField с аргументами path, fieldName, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–487

```
486 Возвращает layer->HasField(path, fieldName, value)
```

<a id="sym-782197"></a>

## UsdPrimDefinition::_LayerAndPath::HasFieldDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 490 · function

```
bool UsdPrimDefinition::_LayerAndPath::HasFieldDictKey(const TfToken & fieldName,const TfToken & keyPath,T * value) const
```

Возвращает результат layer->HasFieldDictKey с аргументами path, fieldName, keyPath, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает layer->HasFieldDictKey(path, fieldName, keyPath, value)
```

<a id="sym-782198"></a>

## UsdPrimDefinition::_LayerAndPath::GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 495 · function

```
VtValue UsdPrimDefinition::_LayerAndPath::GetField(const TfToken & fieldName) const
```

Возвращает результат layer->GetField с аргументами path, fieldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает layer->GetField(path, fieldName)
```

<a id="sym-782199"></a>

## UsdPrimDefinition::_LayerAndPath::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 499 · function

```
UsdPrimDefinition::_LayerAndPath::operator bool() const
```

Границы Ctags · строки 499–501

```
500 Возвращает layer
```

<a id="sym-782200"></a>

## UsdPrimDefinition::_HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 508 · function

```
bool UsdPrimDefinition::_HasField(const TfToken & propName,const TfToken & fieldName,T * value) const
```

AST · строки 508–517

```
512 Если (const _LayerAndPath *layerAndPath = _GetPropertyLayerAndPath(propName))
514   Возвращает layerAndPath->HasField(fieldName, value)
516 Возвращает false
```

<a id="sym-782201"></a>

## UsdPrimDefinition::_HasFieldDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 520 · function

```
bool UsdPrimDefinition::_HasFieldDictKey(const TfToken & propName,const TfToken & fieldName,const TfToken & keyPath,T * value) const
```

AST · строки 520–530

```
525 Если (const _LayerAndPath *layerAndPath = _GetPropertyLayerAndPath(propName))
527   Возвращает layerAndPath->HasFieldDictKey(fieldName, keyPath, value)
529 Возвращает false
```

<a id="sym-782202"></a>

## UsdPrimDefinition::UsdPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 532 · prototype

```
UsdPrimDefinition::UsdPrimDefinition()
```

Явное объявление · строки 532–532

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782203"></a>

## UsdPrimDefinition::UsdPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 533 · prototype

```
UsdPrimDefinition::UsdPrimDefinition(const UsdPrimDefinition &)
```

Явное объявление · строки 533–533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782204"></a>

## UsdPrimDefinition::_ApplyPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 535 · prototype

```
void UsdPrimDefinition::_ApplyPropertyOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-782205"></a>

## UsdPrimDefinition::_IntializeForTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 538 · prototype

```
USD_API void UsdPrimDefinition::_IntializeForTypedSchema(const SdfLayerHandle & schematicsLayer,const SdfPath & schematicsPrimPath,const VtTokenArray & propertiesToIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-782206"></a>

## UsdPrimDefinition::_IntializeForAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 544 · prototype

```
USD_API void UsdPrimDefinition::_IntializeForAPISchema(const TfToken & apiSchemaName,const SdfLayerHandle & schematicsLayer,const SdfPath & schematicsPrimPath,const VtTokenArray & propertiesToIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-782207"></a>

## UsdPrimDefinition::_MapSchematicsPropertyPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 551 · prototype

```
bool UsdPrimDefinition::_MapSchematicsPropertyPaths(const VtTokenArray & propertiesToIgnore)
```

Комментарий исходника

```
Only used by the two _Initialize methods.
```

<a id="sym-782208"></a>

## UsdPrimDefinition::_GetPropertyLayerAndPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 555 · function

```
const _LayerAndPath * UsdPrimDefinition::_GetPropertyLayerAndPath(const TfToken & propName) const
```

Возвращает результат TfMapLookupPtr с аргументами _propLayerAndPathMap, propName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает TfMapLookupPtr(_propLayerAndPathMap, propName)
```

<a id="sym-782209"></a>

## UsdPrimDefinition::_GetPropertyLayerAndPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 560 · function

```
_LayerAndPath * UsdPrimDefinition::_GetPropertyLayerAndPath(const TfToken & propName)
```

Возвращает результат TfMapLookupPtr с аргументами _propLayerAndPathMap, propName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает TfMapLookupPtr(_propLayerAndPathMap, propName)
```

<a id="sym-782210"></a>

## UsdPrimDefinition::_ComposePropertiesFromPrimDef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 566 · prototype

```
void UsdPrimDefinition::_ComposePropertiesFromPrimDef(const UsdPrimDefinition & weakerPrimDef)
```

Комментарий исходника

```
Helpers for constructing the prim definition.
```

<a id="sym-782211"></a>

## UsdPrimDefinition::_ComposePropertiesFromPrimDefInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 569 · prototype

```
void UsdPrimDefinition::_ComposePropertiesFromPrimDefInstance(const UsdPrimDefinition & weakerPrimDef,const std::string & instanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782212"></a>

## UsdPrimDefinition::_AddOrComposeProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 573 · prototype

```
void UsdPrimDefinition::_AddOrComposeProperty(const TfToken & propName,const _LayerAndPath & layerAndPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782213"></a>

## UsdPrimDefinition::_FindOrCreateSpecForComposition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 577 · prototype

```
SdfSpecHandle UsdPrimDefinition::_FindOrCreateSpecForComposition(const TfToken & propName,const _LayerAndPath & srcLayerAndPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782214"></a>

## UsdPrimDefinition::_CreateComposedPrimOrPropertyIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 581 · prototype

```
SdfSpecHandle UsdPrimDefinition::_CreateComposedPrimOrPropertyIfNeeded(const TfToken & propName,const _LayerAndPath & strongProp,const _LayerAndPath & weakProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-782215"></a>

## UsdPrimDefinition::_ComposeOverAndReplaceExistingProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 587 · prototype

```
USD_API void UsdPrimDefinition::_ComposeOverAndReplaceExistingProperty(const TfToken & propName,const SdfLayerRefPtr & overLayer,const SdfPath & overPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782216"></a>

## UsdPrimDefinition::_ComposeWeakerAPIPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 596 · prototype

```
USD_API bool UsdPrimDefinition::_ComposeWeakerAPIPrimDefinition(const UsdPrimDefinition & apiPrimDef,const TfToken & instanceName,_FamilyAndInstanceToVersionMap * alreadyAppliedSchemaFamilyVersions)
```

Реализация для этой записи пока не установлена.

<a id="sym-782217"></a>

## UsdPrimDefinition::_PropertyTypesMatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 601 · prototype

```
bool UsdPrimDefinition::_PropertyTypesMatch(const Property & strongProp,const Property & weakProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-782218"></a>

## UsdPrimDefinition::Property::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 626 · function

```
bool UsdPrimDefinition::Property::GetMetadata(const TfToken & key,T * value) const
```

Границы Ctags · строки 626–632

```
628 Если (UsdSchemaRegistry::IsDisallowedField(key))
629   Возвращает false
631 Возвращает _layerAndPath->HasField(key, value)
```

<a id="sym-782219"></a>

## UsdPrimDefinition::Property::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 636 · function

```
bool UsdPrimDefinition::Property::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

Границы Ctags · строки 636–643

```
639 Если (UsdSchemaRegistry::IsDisallowedField(key))
640   Возвращает false
642 Возвращает _layerAndPath->HasFieldDictKey(key, keyPath, value)
```

<a id="sym-782220"></a>

## UsdPrimDefinition::Attribute::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primDefinition.h, строка 647 · function

```
bool UsdPrimDefinition::Attribute::GetFallbackValue(T * value) const
```

Возвращает результат _layerAndPath->HasField с аргументами SdfFieldKeys->Default, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 647–650

```
649 Возвращает _layerAndPath->HasField(SdfFieldKeys->Default, value)
```

<a id="sym-782221"></a>

## Usd_Term::Usd_Term

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 100 · function

```
Usd_Term::Usd_Term(Usd_PrimFlags flag)
```

AST · строки 100–100

```
100 Инициализирует — : flag(flag), negated(false)
100 Пустое тело функции.
```

<a id="sym-782222"></a>

## Usd_Term::Usd_Term

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 101 · function

```
Usd_Term::Usd_Term(Usd_PrimFlags flag,bool negated)
```

AST · строки 101–101

```
101 Инициализирует — : flag(flag), negated(negated)
101 Пустое тело функции.
```

<a id="sym-782223"></a>

## Usd_Term::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 102 · function

```
Usd_Term Usd_Term::operator !() const
```

Возвращает результат Usd_Term с аргументами flag, !negated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Usd_Term(flag, !negated)
```

<a id="sym-782224"></a>

## Usd_Term::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 103 · function

```
bool Usd_Term::operator ==(Usd_Term other) const
```

AST · строки 103–105

```
104 Возвращает flag == other.flag && negated == other.negated
```

<a id="sym-782225"></a>

## Usd_Term::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 106 · function

```
bool Usd_Term::operator !=(Usd_Term other) const
```

AST · строки 106–108

```
107 Возвращает !(*this == other)
```

<a id="sym-782226"></a>

## operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 114 · function

```
Usd_Term operator !(Usd_PrimFlags flag)
```

Возвращает результат Usd_Term с аргументами flag, /*negated=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает Usd_Term(flag, /*negated=*/true)
```

<a id="sym-782227"></a>

## Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 126 · function

```
Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate()
```

AST · строки 126–126

```
126 Инициализирует — : _negate(false)
126 Пустое тело функции.
```

<a id="sym-782228"></a>

## Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 128 · function

```
Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate(Usd_PrimFlags flag)
```

AST · строки 128–132

```
129 Инициализирует — : _negate(false)
130 Записывает в _mask[flag] значение 1
131 Записывает в _values[flag] значение true
```

<a id="sym-782229"></a>

## Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 135 · function

```
Usd_PrimFlagsPredicate::Usd_PrimFlagsPredicate(Usd_Term term)
```

AST · строки 135–139

```
136 Инициализирует — : _negate(false)
137 Записывает в _mask[term.flag] значение 1
138 Записывает в _values[term.flag] значение !term.negated
```

<a id="sym-782230"></a>

## Usd_PrimFlagsPredicate::Tautology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 143 · function

```
Usd_PrimFlagsPredicate Usd_PrimFlagsPredicate::Tautology()
```

Возвращает результат Usd_PrimFlagsPredicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает Usd_PrimFlagsPredicate()
```

<a id="sym-782231"></a>

## Usd_PrimFlagsPredicate::Contradiction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 149 · function

```
Usd_PrimFlagsPredicate Usd_PrimFlagsPredicate::Contradiction()
```

AST · строки 149–151

```
150 Возвращает Usd_PrimFlagsPredicate()._Negate()
```

<a id="sym-782232"></a>

## Usd_PrimFlagsPredicate::TraverseInstanceProxies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 156 · function

```
Usd_PrimFlagsPredicate & Usd_PrimFlagsPredicate::TraverseInstanceProxies(bool traverse)
```

Границы Ctags · строки 156–166

```
157 Если (traverse)
158   Записывает в _mask[Usd_PrimInstanceProxyFlag] значение 0
159   Записывает в _values[Usd_PrimInstanceProxyFlag] значение 1
161 Иначе
162   Записывает в _mask[Usd_PrimInstanceProxyFlag] значение 1
163   Записывает в _values[Usd_PrimInstanceProxyFlag] значение 0
165 Возвращает *this
```

<a id="sym-782233"></a>

## Usd_PrimFlagsPredicate::IncludeInstanceProxiesInTraversal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 170 · function

```
bool Usd_PrimFlagsPredicate::IncludeInstanceProxiesInTraversal() const
```

AST · строки 170–173

```
171 Возвращает !_mask[Usd_PrimInstanceProxyFlag] && _values[Usd_PrimInstanceProxyFlag]
```

<a id="sym-782234"></a>

## Usd_PrimFlagsPredicate::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 177 · prototype

```
USD_API bool Usd_PrimFlagsPredicate::operator ()(const class UsdPrim & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782235"></a>

## Usd_PrimFlagsPredicate::_IsTautology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 182 · function

```
bool Usd_PrimFlagsPredicate::_IsTautology() const
```

AST · строки 182–182

```
182 Возвращает *this == Tautology()
```

<a id="sym-782236"></a>

## Usd_PrimFlagsPredicate::_MakeTautology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 185 · function

```
void Usd_PrimFlagsPredicate::_MakeTautology()
```

AST · строки 185–185

```
185 Записывает в *this значение Tautology()
```

<a id="sym-782237"></a>

## Usd_PrimFlagsPredicate::_IsContradiction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 188 · function

```
bool Usd_PrimFlagsPredicate::_IsContradiction() const
```

AST · строки 188–188

```
188 Возвращает *this == Contradiction()
```

<a id="sym-782238"></a>

## Usd_PrimFlagsPredicate::_MakeContradiction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 191 · function

```
void Usd_PrimFlagsPredicate::_MakeContradiction()
```

AST · строки 191–191

```
191 Записывает в *this значение Contradiction()
```

<a id="sym-782239"></a>

## Usd_PrimFlagsPredicate::_Negate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 194 · function

```
Usd_PrimFlagsPredicate & Usd_PrimFlagsPredicate::_Negate()
```

Границы Ctags · строки 194–197

```
195 Записывает в _negate значение !_negate
196 Возвращает *this
```

<a id="sym-782240"></a>

## Usd_PrimFlagsPredicate::_GetNegated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 200 · function

```
Usd_PrimFlagsPredicate Usd_PrimFlagsPredicate::_GetNegated() const
```

AST · строки 200–202

```
201 Возвращает Usd_PrimFlagsPredicate(*this)._Negate()
```

<a id="sym-782241"></a>

## Usd_PrimFlagsPredicate::_Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 214 · function

```
bool Usd_PrimFlagsPredicate::_Eval(const PrimPtr & prim,bool isInstanceProxy) const
```

AST · строки 214–223

```
217 Объявляет — const Usd_PrimFlagBits primFlags = Usd_PrimFlagBits(prim->_GetFlags()) .set(Usd_PrimInstanceProxyFlag, isInstanceProxy);
222 Возвращает ((primFlags & _mask) == (_values & _mask)) ^ _negate
```

<a id="sym-782242"></a>

## Usd_EvalPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 229 · function

```
bool Usd_EvalPredicate(const Usd_PrimFlagsPredicate & pred,const PrimPtr & prim,bool isInstanceProxy)
```

Возвращает результат pred._Eval с аргументами prim, isInstanceProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает pred._Eval(prim, isInstanceProxy)
```

<a id="sym-782243"></a>

## Usd_EvalPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 239 · function

```
bool Usd_EvalPredicate(const Usd_PrimFlagsPredicate & pred,const PrimPtr & prim,const SdfPath & proxyPrimPath)
```

AST · строки 239–242

```
241 Возвращает pred._Eval(prim, Usd_IsInstanceProxy(prim, proxyPrimPath))
```

<a id="sym-782244"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 246 · function

```
bool operator ==(const Usd_PrimFlagsPredicate & lhs,const Usd_PrimFlagsPredicate & rhs)
```

AST · строки 246–251

```
248 Возвращает lhs._mask == rhs._mask && lhs._values == rhs._values && lhs._negate == rhs._negate
```

<a id="sym-782245"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 254 · function

```
bool operator !=(const Usd_PrimFlagsPredicate & lhs,const Usd_PrimFlagsPredicate & rhs)
```

AST · строки 254–257

```
256 Возвращает !(lhs == rhs)
```

<a id="sym-782246"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 260 · function

```
size_t hash_value(const Usd_PrimFlagsPredicate & p)
```

AST · строки 260–264

```
261 Возвращает TfHash::Combine( p._mask.to_ulong(), p._values.to_ulong(), p._negate )
```

<a id="sym-782247"></a>

## Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 285 · function

```
Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction()
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-782248"></a>

## Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 288 · function

```
Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction(Usd_Term term)
```

AST · строки 288–290

```
289 Обновляет *this операцией &= с term
```

<a id="sym-782249"></a>

## Usd_PrimFlagsConjunction::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 293 · function

```
Usd_PrimFlagsConjunction & Usd_PrimFlagsConjunction::operator &=(Usd_Term term)
```

Границы Ctags · строки 293–309

```
295 Если (ARCH_UNLIKELY(_IsContradiction()))
296   Возвращает *this
299 Если (!_mask[term.flag])
300   Записывает в _mask[term.flag] значение 1
301   Записывает в _values[term.flag] значение !term.negated
302 Иначе
302   Если (_values[term.flag] != !term.negated)
306     Вызывает _MakeContradiction()
308 Возвращает *this
```

<a id="sym-782250"></a>

## Usd_PrimFlagsConjunction::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 329 · prototype

```
USD_API class Usd_PrimFlagsDisjunction Usd_PrimFlagsConjunction::operator !() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782251"></a>

## Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 335 · function

```
Usd_PrimFlagsConjunction::Usd_PrimFlagsConjunction(const Usd_PrimFlagsPredicate & base)
```

AST · строки 335–336

```
335 Инициализирует — : Usd_PrimFlagsPredicate(base)
336 Пустое тело функции.
```

<a id="sym-782252"></a>

## operator &&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 352 · function

```
Usd_PrimFlagsConjunction operator &&(Usd_Term lhs,Usd_Term rhs)
```

AST · строки 352–357

```
355 Объявляет — Usd_PrimFlagsConjunction tmp;
356 Возвращает (tmp && lhs) && rhs
```

<a id="sym-782253"></a>

## operator &&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 360 · function

```
Usd_PrimFlagsConjunction operator &&(const Usd_PrimFlagsConjunction & conjunction,Usd_Term rhs)
```

AST · строки 360–362

```
361 Возвращает Usd_PrimFlagsConjunction(conjunction) &= rhs
```

<a id="sym-782254"></a>

## operator &&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 365 · function

```
Usd_PrimFlagsConjunction operator &&(Usd_Term lhs,const Usd_PrimFlagsConjunction & conjunction)
```

AST · строки 365–367

```
366 Возвращает Usd_PrimFlagsConjunction(conjunction) &= lhs
```

<a id="sym-782255"></a>

## operator &&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 370 · function

```
Usd_PrimFlagsConjunction operator &&(Usd_PrimFlags lhs,Usd_PrimFlags rhs)
```

AST · строки 370–372

```
371 Возвращает Usd_Term(lhs) && Usd_Term(rhs)
```

<a id="sym-782256"></a>

## Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 388 · function

```
Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction()
```

Передаёт управление _Negate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 388–388

```
388 Вызывает _Negate()
```

<a id="sym-782257"></a>

## Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 391 · function

```
Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction(Usd_Term term)
```

AST · строки 391–394

```
392 Вызывает _Negate()
393 Обновляет *this операцией |= с term
```

<a id="sym-782258"></a>

## Usd_PrimFlagsDisjunction::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 397 · function

```
Usd_PrimFlagsDisjunction & Usd_PrimFlagsDisjunction::operator |=(Usd_Term term)
```

Границы Ctags · строки 397–413

```
399 Если (ARCH_UNLIKELY(_IsTautology()))
400   Возвращает *this
403 Если (!_mask[term.flag])
404   Записывает в _mask[term.flag] значение 1
405   Записывает в _values[term.flag] значение term.negated
406 Иначе
406   Если (_values[term.flag] != term.negated)
410     Вызывает _MakeTautology()
412 Возвращает *this
```

<a id="sym-782259"></a>

## Usd_PrimFlagsDisjunction::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 433 · prototype

```
USD_API class Usd_PrimFlagsConjunction Usd_PrimFlagsDisjunction::operator !() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782260"></a>

## Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 439 · function

```
Usd_PrimFlagsDisjunction::Usd_PrimFlagsDisjunction(const Usd_PrimFlagsPredicate & base)
```

AST · строки 439–440

```
439 Инициализирует — : Usd_PrimFlagsPredicate(base)
440 Пустое тело функции.
```

<a id="sym-782261"></a>

## operator ||

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 455 · function

```
Usd_PrimFlagsDisjunction operator ||(Usd_Term lhs,Usd_Term rhs)
```

AST · строки 455–457

```
456 Возвращает (Usd_PrimFlagsDisjunction() || lhs) || rhs
```

<a id="sym-782262"></a>

## operator ||

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 460 · function

```
Usd_PrimFlagsDisjunction operator ||(const Usd_PrimFlagsDisjunction & disjunction,Usd_Term rhs)
```

AST · строки 460–462

```
461 Возвращает Usd_PrimFlagsDisjunction(disjunction) |= rhs
```

<a id="sym-782263"></a>

## operator ||

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 465 · function

```
Usd_PrimFlagsDisjunction operator ||(Usd_Term lhs,const Usd_PrimFlagsDisjunction & disjunction)
```

AST · строки 465–467

```
466 Возвращает Usd_PrimFlagsDisjunction(disjunction) |= lhs
```

<a id="sym-782264"></a>

## operator ||

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 470 · function

```
Usd_PrimFlagsDisjunction operator ||(Usd_PrimFlags lhs,Usd_PrimFlags rhs)
```

AST · строки 470–472

```
471 Возвращает Usd_Term(lhs) || Usd_Term(rhs)
```

<a id="sym-782265"></a>

## UsdTraverseInstanceProxies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 560 · function

```
Usd_PrimFlagsPredicate UsdTraverseInstanceProxies(Usd_PrimFlagsPredicate predicate)
```

Возвращает результат predicate.TraverseInstanceProxies с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает predicate.TraverseInstanceProxies(true)
```

<a id="sym-782266"></a>

## UsdTraverseInstanceProxies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primFlags.h, строка 570 · function

```
Usd_PrimFlagsPredicate UsdTraverseInstanceProxies()
```

Возвращает результат UsdTraverseInstanceProxies с аргументами UsdPrimDefaultPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает UsdTraverseInstanceProxies(UsdPrimDefaultPredicate)
```

<a id="sym-782267"></a>

## UsdPrimRange::EndSentinel::EndSentinel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 113 · function

```
UsdPrimRange::EndSentinel::EndSentinel(UsdPrimRange const * range)
```

AST · строки 113–113

```
113 Инициализирует — : _range(range)
113 Пустое тело функции.
```

<a id="sym-782268"></a>

## UsdPrimRange::iterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 127 · function

```
UsdPrim * UsdPrimRange::iterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _prim и возвращает результат.

AST · строки 127–127

```
127 Возвращает &_prim
```

<a id="sym-782269"></a>

## UsdPrimRange::iterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 130 · function

```
UsdPrimRange::iterator::_PtrProxy::_PtrProxy(const UsdPrim & prim)
```

AST · строки 130–130

```
130 Инициализирует — : _prim(prim)
130 Пустое тело функции.
```

<a id="sym-782270"></a>

## UsdPrimRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 140 · prototype

```
UsdPrimRange::iterator::iterator()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782271"></a>

## UsdPrimRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 143 · function

```
UsdPrimRange::iterator::iterator(EndSentinel e)
```

AST · строки 143–145

```
144 Инициализирует — : _underlyingIterator(e._range->_end) , _range(e._range)
145 Пустое тело функции.
```

<a id="sym-782272"></a>

## UsdPrimRange::iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 147 · function

```
reference UsdPrimRange::iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает dereference()
```

<a id="sym-782273"></a>

## UsdPrimRange::iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 148 · function

```
pointer UsdPrimRange::iterator::operator ->() const
```

AST · строки 148–148

```
148 Возвращает pointer(dereference())
```

<a id="sym-782274"></a>

## UsdPrimRange::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 150 · function

```
iterator & UsdPrimRange::iterator::operator ++()
```

Границы Ctags · строки 150–153

```
151 Вызывает increment()
152 Возвращает *this
```

<a id="sym-782275"></a>

## UsdPrimRange::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 155 · function

```
iterator UsdPrimRange::iterator::operator ++(int)
```

AST · строки 155–159

```
156 Объявляет — iterator result = *this;
157 Вызывает increment()
158 Возвращает result
```

<a id="sym-782276"></a>

## UsdPrimRange::iterator::IsPostVisit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 163 · function

```
bool UsdPrimRange::iterator::IsPostVisit() const
```

AST · строки 163–163

```
163 Возвращает _isPost
```

<a id="sym-782277"></a>

## UsdPrimRange::iterator::PruneChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 168 · prototype

```
USD_API void UsdPrimRange::iterator::PruneChildren()
```

Комментарий исходника

```
Behave as if the current prim has no children when next advanced.
Issue an error if this is a pre- and post-order iterator that
IsPostVisit().
```

<a id="sym-782278"></a>

## UsdPrimRange::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 171 · function

```
bool UsdPrimRange::iterator::operator ==(iterator const & other) const
```

AST · строки 171–178

```
172 Возвращает _range == other._range && _underlyingIterator == other._underlyingIterator && _proxyPrimPath == other._proxyPrimPath && _depth == other._depth && _pruneChildrenFlag == other._pruneChildrenFlag && _isPost == other._isPost
```

<a id="sym-782279"></a>

## UsdPrimRange::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 181 · function

```
bool UsdPrimRange::iterator::operator ==(EndSentinel const & other) const
```

AST · строки 181–184

```
182 Возвращает _range == other._range && _underlyingIterator == _range->_end
```

<a id="sym-782280"></a>

## UsdPrimRange::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 187 · function

```
bool UsdPrimRange::iterator::operator !=(iterator const & other) const
```

AST · строки 187–189

```
188 Возвращает !(*this == other)
```

<a id="sym-782281"></a>

## UsdPrimRange::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 192 · function

```
bool UsdPrimRange::iterator::operator !=(EndSentinel const & other) const
```

AST · строки 192–194

```
193 Возвращает !(*this == other)
```

<a id="sym-782282"></a>

## UsdPrimRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 199 · function

```
UsdPrimRange::iterator::iterator(UsdPrimRange const * range,Usd_PrimDataConstPtr prim,SdfPath proxyPrimPath,unsigned int depth)
```

AST · строки 199–206

```
203 Инициализирует — : _underlyingIterator(prim) , _range(range) , _proxyPrimPath(proxyPrimPath) , _depth(depth)
206 Пустое тело функции.
```

<a id="sym-782283"></a>

## UsdPrimRange::iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 208 · prototype

```
USD_API void UsdPrimRange::iterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-782284"></a>

## UsdPrimRange::iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 210 · function

```
reference UsdPrimRange::iterator::dereference() const
```

Возвращает результат UsdPrim с аргументами _underlyingIterator, _proxyPrimPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
211 Возвращает UsdPrim(_underlyingIterator, _proxyPrimPath)
```

<a id="sym-782285"></a>

## UsdPrimRange::UsdPrimRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 229 · function

```
UsdPrimRange::UsdPrimRange()
```

AST · строки 229–233

```
230 Инициализирует — : _begin(nullptr) , _end(nullptr) , _initDepth(0) , _postOrder(false)
233 Пустое тело функции.
```

<a id="sym-782286"></a>

## UsdPrimRange::UsdPrimRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 238 · function

```
UsdPrimRange::UsdPrimRange(const UsdPrim & start)
```

AST · строки 238–241

```
239 Объявляет — Usd_PrimDataConstPtr p = get_pointer(start._Prim());
240 Вызывает _Init(p, p ? p->GetNextPrim() : nullptr, start._ProxyPrimPath())
```

<a id="sym-782287"></a>

## UsdPrimRange::UsdPrimRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 245 · function

```
UsdPrimRange::UsdPrimRange(const UsdPrim & start,const Usd_PrimFlagsPredicate & predicate)
```

AST · строки 245–250

```
247 Объявляет — Usd_PrimDataConstPtr p = get_pointer(start._Prim());
248 Вызывает _Init(p, p ? p->GetNextPrim() : nullptr, start._ProxyPrimPath(), predicate)
```

<a id="sym-782288"></a>

## UsdPrimRange::PreAndPostVisit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 263 · function

```
UsdPrimRange UsdPrimRange::PreAndPostVisit(const UsdPrim & start)
```

AST · строки 263–267

```
264 Объявляет — UsdPrimRange result(start);
265 Записывает в result._postOrder значение true
266 Возвращает result
```

<a id="sym-782289"></a>

## UsdPrimRange::PreAndPostVisit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 279 · function

```
UsdPrimRange UsdPrimRange::PreAndPostVisit(const UsdPrim & start,const Usd_PrimFlagsPredicate & predicate)
```

AST · строки 279–284

```
281 Объявляет — UsdPrimRange result(start, predicate);
282 Записывает в result._postOrder значение true
283 Возвращает result
```

<a id="sym-782290"></a>

## UsdPrimRange::AllPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 290 · function

```
UsdPrimRange UsdPrimRange::AllPrims(const UsdPrim & start)
```

Возвращает результат UsdPrimRange с аргументами start, UsdPrimAllPrimsPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–292

```
291 Возвращает UsdPrimRange(start, UsdPrimAllPrimsPredicate)
```

<a id="sym-782291"></a>

## UsdPrimRange::AllPrimsPreAndPostVisit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 304 · function

```
UsdPrimRange UsdPrimRange::AllPrimsPreAndPostVisit(const UsdPrim & start)
```

Возвращает результат PreAndPostVisit с аргументами start, UsdPrimAllPrimsPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–306

```
305 Возвращает PreAndPostVisit(start, UsdPrimAllPrimsPredicate)
```

<a id="sym-782292"></a>

## UsdPrimRange::Stage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 313 · prototype

```
USD_API UsdPrimRange UsdPrimRange::Stage(const UsdStagePtr & stage,const Usd_PrimFlagsPredicate & predicate=UsdPrimDefaultPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-782293"></a>

## UsdPrimRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 317 · function

```
iterator UsdPrimRange::begin() const
```

Возвращает результат iterator с аргументами this, _begin, _initProxyPrimPath, _initDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает iterator(this, _begin, _initProxyPrimPath, _initDepth)
```

<a id="sym-782294"></a>

## UsdPrimRange::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 321 · function

```
const_iterator UsdPrimRange::cbegin() const
```

Возвращает результат iterator с аргументами this, _begin, _initProxyPrimPath, _initDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–323

```
322 Возвращает iterator(this, _begin, _initProxyPrimPath, _initDepth)
```

<a id="sym-782295"></a>

## UsdPrimRange::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 326 · function

```
UsdPrim UsdPrimRange::front() const
```

AST · строки 326–326

```
326 Возвращает *begin()
```

<a id="sym-782296"></a>

## UsdPrimRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 333 · function

```
iterator UsdPrimRange::end() const
```

Возвращает результат EndSentinel с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает EndSentinel(this)
```

<a id="sym-782297"></a>

## UsdPrimRange::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 335 · function

```
const_iterator UsdPrimRange::cend() const
```

Возвращает результат EndSentinel с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает EndSentinel(this)
```

<a id="sym-782298"></a>

## UsdPrimRange::increment_begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 339 · function

```
void UsdPrimRange::increment_begin()
```

AST · строки 339–341

```
340 Вызывает set_begin(++begin())
```

<a id="sym-782299"></a>

## UsdPrimRange::set_begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 346 · function

```
void UsdPrimRange::set_begin(iterator const & newBegin)
```

AST · строки 346–351

```
347 Вызывает TF_VERIFY(!newBegin.IsPostVisit())
348 Записывает в _begin значение newBegin._underlyingIterator
349 Записывает в _initProxyPrimPath значение newBegin._proxyPrimPath
350 Записывает в _initDepth значение newBegin._depth
```

<a id="sym-782300"></a>

## UsdPrimRange::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 354 · function

```
bool UsdPrimRange::empty() const
```

AST · строки 354–354

```
354 Возвращает begin() == end()
```

<a id="sym-782301"></a>

## UsdPrimRange::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 357 · function

```
UsdPrimRange::operator bool() const
```

Границы Ctags · строки 357–357

```
357 Возвращает !empty()
```

<a id="sym-782302"></a>

## UsdPrimRange::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 360 · function

```
bool UsdPrimRange::operator ==(UsdPrimRange const & other) const
```

AST · строки 360–368

```
361 Возвращает this == &other || (_begin == other._begin && _end == other._end && _initProxyPrimPath == other._initProxyPrimPath && _predicate == other._predicate && _postOrder == other._postOrder && _initDepth == other._initDepth)
```

<a id="sym-782303"></a>

## UsdPrimRange::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 371 · function

```
bool UsdPrimRange::operator !=(UsdPrimRange const & other) const
```

AST · строки 371–373

```
372 Возвращает !(*this == other)
```

<a id="sym-782304"></a>

## UsdPrimRange::UsdPrimRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 376 · function

```
UsdPrimRange::UsdPrimRange(Usd_PrimDataConstPtr begin,Usd_PrimDataConstPtr end,const SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & predicate=UsdPrimDefaultPredicate)
```

Передаёт управление _Init с аргументами begin, end, proxyPrimPath, predicate. Сам вызов записан как отдельная инструкция.

AST · строки 376–382

```
381 Вызывает _Init(begin, end, proxyPrimPath, predicate)
```

<a id="sym-782305"></a>

## UsdPrimRange::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primRange.h, строка 386 · function

```
void UsdPrimRange::_Init(const Usd_PrimData * first,const Usd_PrimData * last,const SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & predicate=UsdPrimDefaultPredicate)
```

AST · строки 386–408

```
391 Записывает в _begin значение first
392 Записывает в _end значение last
393 Записывает в _initProxyPrimPath значение proxyPrimPath
394 Записывает в _predicate значение _begin ? Usd_CreatePredicateForTraversal(_begin, proxyPrimPath, predicate) : predicate
397 Записывает в _postOrder значение false
398 Записывает в _initDepth значение 0
401 Объявляет — iterator b = begin();
402 Если (b._underlyingIterator != _end && !Usd_EvalPredicate(_predicate, b._underlyingIterator, proxyPrimPath))
405   Записывает в b._pruneChildrenFlag значение true
406   Вызывает set_begin(++b)
```

<a id="sym-782306"></a>

## UsdPrimTypeInfo::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 34 · function

```
const TfToken & UsdPrimTypeInfo::GetTypeName() const
```

Границы Ctags · строки 34–34

```
34 Возвращает _typeId.primTypeName
```

<a id="sym-782307"></a>

## UsdPrimTypeInfo::GetAppliedAPISchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 40 · function

```
const TfTokenVector & UsdPrimTypeInfo::GetAppliedAPISchemas() const
```

Границы Ctags · строки 40–42

```
41 Возвращает _typeId.appliedAPISchemas
```

<a id="sym-782308"></a>

## UsdPrimTypeInfo::GetSchemaType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 52 · function

```
const TfType & UsdPrimTypeInfo::GetSchemaType() const
```

Границы Ctags · строки 52–52

```
52 Возвращает _schemaType
```

<a id="sym-782309"></a>

## UsdPrimTypeInfo::GetSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 61 · function

```
const TfToken & UsdPrimTypeInfo::GetSchemaTypeName() const
```

Границы Ctags · строки 61–61

```
61 Возвращает _schemaTypeName
```

<a id="sym-782310"></a>

## UsdPrimTypeInfo::GetPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 65 · function

```
const UsdPrimDefinition & UsdPrimTypeInfo::GetPrimDefinition() const
```

Границы Ctags · строки 65–75

```
70 Если (const UsdPrimDefinition *primDef = _primDefinition.load(std::memory_order_acquire))
72   Возвращает *primDef
74 Возвращает *_FindOrCreatePrimDefinition()
```

<a id="sym-782311"></a>

## UsdPrimTypeInfo::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 77 · function

```
bool UsdPrimTypeInfo::operator ==(const UsdPrimTypeInfo & other) const
```

Результат определяет оператор == для левого операнда _typeId и правого операнда other._typeId.

AST · строки 77–81

```
80 Возвращает _typeId == other._typeId
```

<a id="sym-782312"></a>

## UsdPrimTypeInfo::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 83 · function

```
bool UsdPrimTypeInfo::operator !=(const UsdPrimTypeInfo & other) const
```

AST · строки 83–85

```
84 Возвращает !(*this == other)
```

<a id="sym-782313"></a>

## UsdPrimTypeInfo::GetEmptyPrimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 89 · prototype

```
USD_API const UsdPrimTypeInfo & UsdPrimTypeInfo::GetEmptyPrimType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782314"></a>

## UsdPrimTypeInfo::_TypeId::_TypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 114 · prototype

```
UsdPrimTypeInfo::_TypeId::_TypeId()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782315"></a>

## UsdPrimTypeInfo::_TypeId::_TypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 118 · prototype

```
UsdPrimTypeInfo::_TypeId::_TypeId(const _TypeId & typeId)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782316"></a>

## UsdPrimTypeInfo::_TypeId::_TypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 119 · prototype

```
UsdPrimTypeInfo::_TypeId::_TypeId(_TypeId && typeId)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782317"></a>

## UsdPrimTypeInfo::_TypeId::_TypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 122 · function

```
UsdPrimTypeInfo::_TypeId::_TypeId(const TfToken & primTypeName_)
```

AST · строки 122–123

```
123 Инициализирует — : primTypeName(primTypeName_)
123 Пустое тело функции.
```

<a id="sym-782318"></a>

## UsdPrimTypeInfo::_TypeId::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 126 · function

```
bool UsdPrimTypeInfo::_TypeId::IsEmpty() const
```

AST · строки 126–130

```
127 Возвращает primTypeName.IsEmpty() && mappedTypeName.IsEmpty() && appliedAPISchemas.empty()
```

<a id="sym-782319"></a>

## UsdPrimTypeInfo::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 134 · function

```
void UsdPrimTypeInfo::TfHashAppend(HashState & h,const _TypeId & id)
```

Передаёт управление h.Append с аргументами id.primTypeName, id.mappedTypeName, id.appliedAPISchemas. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает h.Append(id.primTypeName, id.mappedTypeName, id.appliedAPISchemas)
```

<a id="sym-782320"></a>

## UsdPrimTypeInfo::_TypeId::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 139 · function

```
size_t UsdPrimTypeInfo::_TypeId::Hash() const
```

AST · строки 139–141

```
140 Возвращает TfHash()(*this)
```

<a id="sym-782321"></a>

## UsdPrimTypeInfo::_TypeId::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 143 · function

```
bool UsdPrimTypeInfo::_TypeId::operator ==(const _TypeId & other) const
```

AST · строки 143–147

```
144 Возвращает primTypeName == other.primTypeName && mappedTypeName == other.mappedTypeName && appliedAPISchemas == other.appliedAPISchemas
```

<a id="sym-782322"></a>

## UsdPrimTypeInfo::_TypeId::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 149 · function

```
bool UsdPrimTypeInfo::_TypeId::operator !=(const _TypeId & other) const
```

AST · строки 149–151

```
150 Возвращает !(*this == other)
```

<a id="sym-782323"></a>

## UsdPrimTypeInfo::UsdPrimTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 155 · function

```
UsdPrimTypeInfo::UsdPrimTypeInfo()
```

AST · строки 155–155

```
155 Инициализирует — : _primDefinition(nullptr)
155 Пустое тело функции.
```

<a id="sym-782324"></a>

## UsdPrimTypeInfo::UsdPrimTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 158 · prototype

```
UsdPrimTypeInfo::UsdPrimTypeInfo(_TypeId && typeId)
```

Комментарий исходника

```
Move constructor from a _TypeId.
```

<a id="sym-782325"></a>

## UsdPrimTypeInfo::_GetTypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 161 · function

```
const _TypeId & UsdPrimTypeInfo::_GetTypeId() const
```

Границы Ctags · строки 161–161

```
161 Возвращает _typeId
```

<a id="sym-782326"></a>

## UsdPrimTypeInfo::_FindOrCreatePrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/primTypeInfo.h, строка 166 · prototype

```
USD_API const UsdPrimDefinition * UsdPrimTypeInfo::_FindOrCreatePrimDefinition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782327"></a>

## UsdProperty::UsdProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 41 · function

```
UsdProperty::UsdProperty()
```

AST · строки 41–41

```
41 Инициализирует — : UsdObject(_Null<UsdProperty>())
41 Пустое тело функции.
```

<a id="sym-782328"></a>

## UsdProperty::GetPropertyStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 69 · prototype

```
USD_API SdfPropertySpecHandleVector UsdProperty::GetPropertyStack(UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782329"></a>

## UsdProperty::GetPropertyStackWithLayerOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 87 · prototype

```
USD_API std::vector<std::pair<SdfPropertySpecHandle,SdfLayerOffset>> UsdProperty::GetPropertyStackWithLayerOffsets(UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782330"></a>

## UsdProperty::GetBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 98 · prototype

```
USD_API TfToken UsdProperty::GetBaseName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782331"></a>

## UsdProperty::GetNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 106 · prototype

```
USD_API TfToken UsdProperty::GetNamespace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782332"></a>

## UsdProperty::SplitName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 111 · prototype

```
USD_API std::vector<std::string> UsdProperty::SplitName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782333"></a>

## UsdProperty::GetDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 124 · prototype

```
USD_API std::string UsdProperty::GetDisplayGroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782334"></a>

## UsdProperty::SetDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 137 · prototype

```
USD_API bool UsdProperty::SetDisplayGroup(const std::string & displayGroup) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782335"></a>

## UsdProperty::ClearDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 145 · prototype

```
USD_API bool UsdProperty::ClearDisplayGroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782336"></a>

## UsdProperty::HasAuthoredDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 153 · prototype

```
USD_API bool UsdProperty::HasAuthoredDisplayGroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782337"></a>

## UsdProperty::GetNestedDisplayGroups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 161 · prototype

```
USD_API std::vector<std::string> UsdProperty::GetNestedDisplayGroups() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782338"></a>

## UsdProperty::SetNestedDisplayGroups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 174 · prototype

```
USD_API bool UsdProperty::SetNestedDisplayGroups(const std::vector<std::string> & nestedGroups) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782339"></a>

## UsdProperty::IsCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 185 · prototype

```
USD_API bool UsdProperty::IsCustom() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782340"></a>

## UsdProperty::SetCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 194 · prototype

```
USD_API bool UsdProperty::SetCustom(bool isCustom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782341"></a>

## UsdProperty::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 211 · prototype

```
USD_API bool UsdProperty::IsDefined() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782342"></a>

## UsdProperty::IsAuthored

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 216 · prototype

```
USD_API bool UsdProperty::IsAuthored() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782343"></a>

## UsdProperty::IsAuthoredAt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 224 · prototype

```
USD_API bool UsdProperty::IsAuthoredAt(const class UsdEditTarget & editTarget) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782344"></a>

## UsdProperty::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 253 · prototype

```
USD_API UsdProperty UsdProperty::FlattenTo(const UsdPrim & parent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782345"></a>

## UsdProperty::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 263 · prototype

```
USD_API UsdProperty UsdProperty::FlattenTo(const UsdPrim & parent,const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782346"></a>

## UsdProperty::FlattenTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 273 · prototype

```
USD_API UsdProperty UsdProperty::FlattenTo(const UsdProperty & property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782347"></a>

## UsdProperty::UsdProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 277 · function

```
UsdProperty::UsdProperty(_Null<Derived>)
```

AST · строки 277–277

```
277 Инициализирует — : UsdObject(_Null<Derived>())
277 Пустое тело функции.
```

<a id="sym-782348"></a>

## UsdProperty::_GetTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 282 · prototype

```
bool UsdProperty::_GetTargets(SdfSpecType specType,SdfPathVector * out,bool * foundErrors=nullptr) const
```

Комментарий исходника

```
Gets the targets of the given spec type. Returns true if an authored
opinion is found and no composition errors occured. If foundErrors is
provided, it will be set to true only if errors are encountered.
```

<a id="sym-782349"></a>

## UsdProperty::UsdProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/property.h, строка 292 · function

```
UsdProperty::UsdProperty(UsdObjType objType,const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & propName)
```

AST · строки 292–296

```
296 Инициализирует — : UsdObject(objType, prim, proxyPrimPath, propName)
296 Пустое тело функции.
```

<a id="sym-782350"></a>

## UsdVtValueToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyConversions.h, строка 23 · prototype

```
USD_API TfPyObjWrapper UsdVtValueToPython(const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-782351"></a>

## UsdPythonToSdfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyConversions.h, строка 32 · prototype

```
USD_API VtValue UsdPythonToSdfType(TfPyObjWrapper pyVal,SdfValueTypeName const & targetType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782352"></a>

## UsdPythonToMetadataValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyConversions.h, строка 47 · prototype

```
USD_API bool UsdPythonToMetadataValue(const TfToken & key,const TfToken & keyPath,TfPyObjWrapper pyVal,VtValue * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782353"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyEditContext.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-782354"></a>

## UsdPyEditContext::UsdPyEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyEditContext.h, строка 27 · prototype

```
USD_API UsdPyEditContext::UsdPyEditContext(const std::pair<UsdStagePtr,UsdEditTarget> & stageTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-782355"></a>

## UsdPyEditContext::UsdPyEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/pyEditContext.h, строка 30 · prototype

```
USD_API UsdPyEditContext::UsdPyEditContext(const UsdStagePtr & stage,const UsdEditTarget & editTarget=UsdEditTarget ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782356"></a>

## UsdReferences::UsdReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 200 · function

```
UsdReferences::UsdReferences(const UsdPrim & prim)
```

AST · строки 200–200

```
200 Инициализирует — : _prim(prim)
200 Пустое тело функции.
```

<a id="sym-782357"></a>

## UsdReferences::AddReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 210 · prototype

```
USD_API bool UsdReferences::AddReference(const SdfReference & ref,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782358"></a>

## UsdReferences::AddReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 215 · prototype

```
USD_API bool UsdReferences::AddReference(const std::string & identifier,const SdfPath & primPath,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782359"></a>

## UsdReferences::AddReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 223 · prototype

```
USD_API bool UsdReferences::AddReference(const std::string & identifier,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782360"></a>

## UsdReferences::AddInternalReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 230 · prototype

```
USD_API bool UsdReferences::AddInternalReference(const SdfPath & primPath,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782361"></a>

## UsdReferences::RemoveReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 240 · prototype

```
USD_API bool UsdReferences::RemoveReference(const SdfReference & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-782362"></a>

## UsdReferences::ClearReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 248 · prototype

```
USD_API bool UsdReferences::ClearReferences()
```

Реализация для этой записи пока не установлена.

<a id="sym-782363"></a>

## UsdReferences::SetReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 257 · prototype

```
USD_API bool UsdReferences::SetReferences(const SdfReferenceVector & items)
```

Реализация для этой записи пока не установлена.

<a id="sym-782364"></a>

## UsdReferences::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 260 · function

```
const UsdPrim & UsdReferences::GetPrim() const
```

Границы Ctags · строки 260–260

```
260 Возвращает _prim
```

<a id="sym-782365"></a>

## UsdReferences::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 263 · function

```
UsdPrim UsdReferences::GetPrim()
```

AST · строки 263–263

```
263 Возвращает _prim
```

<a id="sym-782366"></a>

## UsdReferences::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/references.h, строка 265 · function

```
UsdReferences::operator bool()
```

Возвращает результат bool с аргументами _prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–265

```
265 Возвращает bool(_prim)
```

<a id="sym-782367"></a>

## UsdRelationship::UsdRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 114 · function

```
UsdRelationship::UsdRelationship()
```

AST · строки 114–114

```
114 Инициализирует — : UsdProperty(_Null<UsdRelationship>())
114 Пустое тело функции.
```

<a id="sym-782368"></a>

## UsdRelationship::AddTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 136 · prototype

```
USD_API bool UsdRelationship::AddTarget(const SdfPath & target,UsdListPosition position=UsdListPositionBackOfPrependList) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782369"></a>

## UsdRelationship::RemoveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 145 · prototype

```
USD_API bool UsdRelationship::RemoveTarget(const SdfPath & target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782370"></a>

## UsdRelationship::SetTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 157 · prototype

```
USD_API bool UsdRelationship::SetTargets(const SdfPathVector & targets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782371"></a>

## UsdRelationship::ClearTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 166 · prototype

```
USD_API bool UsdRelationship::ClearTargets(bool removeSpec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782372"></a>

## UsdRelationship::GetTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 182 · prototype

```
USD_API bool UsdRelationship::GetTargets(SdfPathVector * targets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782373"></a>

## UsdRelationship::GetForwardedTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 216 · prototype

```
USD_API bool UsdRelationship::GetForwardedTargets(SdfPathVector * targets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782374"></a>

## UsdRelationship::HasAuthoredTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 222 · prototype

```
USD_API bool UsdRelationship::HasAuthoredTargets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782375"></a>

## UsdRelationship::UsdRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 233 · function

```
UsdRelationship::UsdRelationship(const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & relName)
```

AST · строки 233–236

```
236 Инициализирует — : UsdProperty(UsdTypeRelationship, prim, proxyPrimPath, relName)
236 Пустое тело функции.
```

<a id="sym-782376"></a>

## UsdRelationship::UsdRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 238 · function

```
UsdRelationship::UsdRelationship(UsdObjType objType,const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & propName)
```

AST · строки 238–242

```
242 Инициализирует — : UsdProperty(objType, prim, proxyPrimPath, propName)
242 Пустое тело функции.
```

<a id="sym-782377"></a>

## UsdRelationship::_CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 244 · prototype

```
SdfRelationshipSpecHandle UsdRelationship::_CreateSpec(bool fallbackCustom=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782378"></a>

## UsdRelationship::_Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 245 · prototype

```
bool UsdRelationship::_Create(bool fallbackCustom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782379"></a>

## UsdRelationship::_GetForwardedTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 247 · prototype

```
bool UsdRelationship::_GetForwardedTargets(SdfPathVector * targets,bool includeForwardingRels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782380"></a>

## UsdRelationship::_GetForwardedTargetsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 250 · prototype

```
bool UsdRelationship::_GetForwardedTargetsImpl(SdfPathSet * visited,SdfPathSet * uniqueTargets,SdfPathVector * targets,bool * foundAnyErrors,bool includeForwardingRels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782381"></a>

## UsdRelationship::_GetTargetForAuthoring

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/relationship.h, строка 256 · prototype

```
SdfPath UsdRelationship::_GetTargetForAuthoring(const SdfPath & targetPath,std::string * whyNot=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782382"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 28 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-782383"></a>

## UsdResolveInfo::UsdResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 57 · function

```
UsdResolveInfo::UsdResolveInfo()
```

AST · строки 57–63

```
58 Инициализирует — : _source(UsdResolveInfoSourceNone) , _valueIsBlocked(false) , _defaultCanCompose(false) , _defaultCanComposeOverWeakerTimeVaryingSources(false)
62 Пустое тело функции.
```

<a id="sym-782384"></a>

## UsdResolveInfo::GetSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 80 · function

```
UsdResolveInfoSource UsdResolveInfo::GetSource() const
```

AST · строки 80–82

```
81 Возвращает _source
```

<a id="sym-782385"></a>

## UsdResolveInfo::HasAuthoredValueOpinion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 89 · function

```
bool UsdResolveInfo::HasAuthoredValueOpinion() const
```

AST · строки 89–96

```
90 Возвращает _source == UsdResolveInfoSourceDefault || _source == UsdResolveInfoSourceTimeSamples || _source == UsdResolveInfoSourceValueClips || _source == UsdResolveInfoSourceSpline || _valueIsBlocked
```

<a id="sym-782386"></a>

## UsdResolveInfo::HasAuthoredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 100 · function

```
bool UsdResolveInfo::HasAuthoredValue() const
```

AST · строки 100–106

```
101 Возвращает _source == UsdResolveInfoSourceDefault || _source == UsdResolveInfoSourceTimeSamples || _source == UsdResolveInfoSourceValueClips || _source == UsdResolveInfoSourceSpline
```

<a id="sym-782387"></a>

## UsdResolveInfo::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 110 · function

```
PcpNodeRef UsdResolveInfo::GetNode() const
```

AST · строки 110–112

```
111 Возвращает _node
```

<a id="sym-782388"></a>

## UsdResolveInfo::ValueIsBlocked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 118 · function

```
bool UsdResolveInfo::ValueIsBlocked() const
```

AST · строки 118–120

```
119 Возвращает _valueIsBlocked
```

<a id="sym-782389"></a>

## UsdResolveInfo::ValueSourceMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 132 · function

```
bool UsdResolveInfo::ValueSourceMightBeTimeVarying() const
```

AST · строки 132–143

```
133 Если (_source == UsdResolveInfoSourceTimeSamples || _source == UsdResolveInfoSourceSpline || _source == UsdResolveInfoSourceValueClips)
136   Возвращает true
138 Если (HasNextWeakerInfo())
139   Возвращает GetNextWeakerInfo()->ValueSourceMightBeTimeVarying()
141 Возвращает _source == UsdResolveInfoSourceDefault && _defaultCanComposeOverWeakerTimeVaryingSources
```

<a id="sym-782390"></a>

## UsdResolveInfo::HasNextWeakerInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 153 · function

```
bool UsdResolveInfo::HasNextWeakerInfo() const
```

AST · строки 153–155

```
154 Возвращает static_cast<bool>(_nextWeaker)
```

<a id="sym-782391"></a>

## UsdResolveInfo::GetNextWeakerInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 162 · function

```
UsdResolveInfo const * UsdResolveInfo::GetNextWeakerInfo() const
```

Возвращает результат _nextWeaker.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–164

```
163 Возвращает _nextWeaker.get()
```

<a id="sym-782392"></a>

## UsdResolveInfo::_AddNextWeakerInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveInfo.h, строка 170 · prototype

```
USD_API UsdResolveInfo * UsdResolveInfo::_AddNextWeakerInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-782393"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782394"></a>

## UsdResolveTarget::UsdResolveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 59 · prototype

```
UsdResolveTarget::UsdResolveTarget()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782395"></a>

## UsdResolveTarget::GetPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 62 · function

```
const PcpPrimIndex * UsdResolveTarget::GetPrimIndex() const
```

Возвращает результат _expandedPrimIndex.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает _expandedPrimIndex.get()
```

<a id="sym-782396"></a>

## UsdResolveTarget::GetStartNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 69 · prototype

```
USD_API PcpNodeRef UsdResolveTarget::GetStartNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782397"></a>

## UsdResolveTarget::GetStartLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 74 · prototype

```
USD_API SdfLayerHandle UsdResolveTarget::GetStartLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782398"></a>

## UsdResolveTarget::GetStopNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 79 · prototype

```
USD_API PcpNodeRef UsdResolveTarget::GetStopNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782399"></a>

## UsdResolveTarget::GetStopLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 84 · prototype

```
USD_API SdfLayerHandle UsdResolveTarget::GetStopLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782400"></a>

## UsdResolveTarget::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 87 · function

```
bool UsdResolveTarget::IsNull() const
```

AST · строки 87–89

```
88 Возвращает !bool(_expandedPrimIndex)
```

<a id="sym-782401"></a>

## UsdResolveTarget::UsdResolveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 101 · prototype

```
USD_API UsdResolveTarget::UsdResolveTarget(const std::shared_ptr<PcpPrimIndex> & index,const PcpNodeRef & node,const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-782402"></a>

## UsdResolveTarget::UsdResolveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolveTarget.h, строка 107 · prototype

```
USD_API UsdResolveTarget::UsdResolveTarget(const std::shared_ptr<PcpPrimIndex> & index,const PcpNodeRef & node,const SdfLayerHandle & layer,const PcpNodeRef & stopNode,const SdfLayerHandle & stopLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-782403"></a>

## Usd_Resolver::Usd_Resolver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 43 · prototype

```
USD_API Usd_Resolver::Usd_Resolver(const PcpPrimIndex * index,bool skipEmptyNodes=true,const UsdResolveInfo * resolveInfo=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782404"></a>

## Usd_Resolver::Usd_Resolver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 57 · prototype

```
USD_API Usd_Resolver::Usd_Resolver(const UsdResolveTarget * resolveTarget,bool skipEmptyNodes=true,const UsdResolveInfo * resolveInfo=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782405"></a>

## Usd_Resolver::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 67 · function

```
bool Usd_Resolver::IsValid() const
```

Результат определяет оператор != для левого операнда _curNode и правого операнда _endNode.

AST · строки 67–69

```
68 Возвращает _curNode != _endNode
```

<a id="sym-782406"></a>

## Usd_Resolver::NextLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 80 · prototype

```
USD_API bool Usd_Resolver::NextLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-782407"></a>

## Usd_Resolver::NextNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 89 · prototype

```
USD_API void Usd_Resolver::NextNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-782408"></a>

## Usd_Resolver::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 97 · function

```
PcpNodeRef Usd_Resolver::GetNode() const
```

AST · строки 97–99

```
98 Возвращает *_curNode
```

<a id="sym-782409"></a>

## Usd_Resolver::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 108 · function

```
const SdfLayerRefPtr & Usd_Resolver::GetLayer() const
```

Границы Ctags · строки 108–110

```
109 Возвращает *_curLayer
```

<a id="sym-782410"></a>

## Usd_Resolver::GetLocalPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 116 · function

```
const SdfPath & Usd_Resolver::GetLocalPath() const
```

Возвращает результат _curNode->GetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–118

```
117 Возвращает _curNode->GetPath()
```

<a id="sym-782411"></a>

## Usd_Resolver::GetLocalPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 124 · function

```
SdfPath Usd_Resolver::GetLocalPath(TfToken const & propName) const
```

AST · строки 124–127

```
125 Возвращает propName.IsEmpty() ? GetLocalPath() : GetLocalPath().AppendProperty(propName)
```

<a id="sym-782412"></a>

## Usd_Resolver::GetPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 133 · function

```
const PcpPrimIndex * Usd_Resolver::GetPrimIndex() const
```

AST · строки 133–135

```
134 Возвращает _index
```

<a id="sym-782413"></a>

## Usd_Resolver::_SkipEmptyNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/resolver.h, строка 138 · prototype

```
void Usd_Resolver::_SkipEmptyNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-782414"></a>

## UsdSchemaBase::IsConcrete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 50 · function

```
bool UsdSchemaBase::IsConcrete() const
```

AST · строки 50–52

```
51 Возвращает GetSchemaKind() == UsdSchemaKind::ConcreteTyped
```

<a id="sym-782415"></a>

## UsdSchemaBase::IsTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 56 · function

```
bool UsdSchemaBase::IsTyped() const
```

AST · строки 56–59

```
57 Возвращает GetSchemaKind() == UsdSchemaKind::ConcreteTyped || GetSchemaKind() == UsdSchemaKind::AbstractTyped
```

<a id="sym-782416"></a>

## UsdSchemaBase::IsAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 62 · function

```
bool UsdSchemaBase::IsAPISchema() const
```

AST · строки 62–66

```
63 Возвращает GetSchemaKind() == UsdSchemaKind::NonAppliedAPI || GetSchemaKind() == UsdSchemaKind::SingleApplyAPI || GetSchemaKind() == UsdSchemaKind::MultipleApplyAPI
```

<a id="sym-782417"></a>

## UsdSchemaBase::IsAppliedAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 70 · function

```
bool UsdSchemaBase::IsAppliedAPISchema() const
```

AST · строки 70–73

```
71 Возвращает GetSchemaKind() == UsdSchemaKind::SingleApplyAPI || GetSchemaKind() == UsdSchemaKind::MultipleApplyAPI
```

<a id="sym-782418"></a>

## UsdSchemaBase::IsMultipleApplyAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 78 · function

```
bool UsdSchemaBase::IsMultipleApplyAPISchema() const
```

AST · строки 78–80

```
79 Возвращает GetSchemaKind() == UsdSchemaKind::MultipleApplyAPI
```

<a id="sym-782419"></a>

## UsdSchemaBase::GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 83 · function

```
UsdSchemaKind UsdSchemaBase::GetSchemaKind() const
```

Возвращает результат _GetSchemaKind без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает _GetSchemaKind()
```

<a id="sym-782420"></a>

## UsdSchemaBase::UsdSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 89 · prototype

```
USD_API UsdSchemaBase::UsdSchemaBase(const UsdPrim & prim=UsdPrim ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782421"></a>

## UsdSchemaBase::UsdSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 93 · prototype

```
USD_API UsdSchemaBase::UsdSchemaBase(const UsdSchemaBase & otherSchema)
```

Реализация для этой записи пока не установлена.

<a id="sym-782422"></a>

## UsdSchemaBase::~UsdSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 97 · prototype

```
USD_API UsdSchemaBase::~UsdSchemaBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-782423"></a>

## UsdSchemaBase::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 103 · function

```
UsdPrim UsdSchemaBase::GetPrim() const
```

Возвращает результат UsdPrim с аргументами _primData, _proxyPrimPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает UsdPrim(_primData, _proxyPrimPath)
```

<a id="sym-782424"></a>

## UsdSchemaBase::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 106 · function

```
SdfPath UsdSchemaBase::GetPath() const
```

AST · строки 106–114

```
107 Если (!_proxyPrimPath.IsEmpty())
108   Возвращает _proxyPrimPath
110 Иначе
110   Если (Usd_PrimDataConstPtr p = get_pointer(_primData))
111     Возвращает p->GetPath()
113 Возвращает SdfPath::EmptyPath()
```

<a id="sym-782425"></a>

## UsdSchemaBase::GetSchemaClassPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 126 · prototype

```
USD_API const UsdPrimDefinition * UsdSchemaBase::GetSchemaClassPrimDefinition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782426"></a>

## UsdSchemaBase::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 131 · function

```
const TfTokenVector & UsdSchemaBase::GetSchemaAttributeNames(bool includeInherited=true)
```

AST · строки 131–136

```
134 Объявляет — static TfTokenVector names;
135 Возвращает names
```

<a id="sym-782427"></a>

## UsdSchemaBase::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 148 · function

```
USD_API UsdSchemaBase::operator bool() const
```

Границы Ctags · строки 148–150

```
149 Возвращает _primData && _IsCompatible()
```

<a id="sym-782428"></a>

## UsdSchemaBase::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 156 · function

```
UsdSchemaKind UsdSchemaBase::_GetSchemaKind() const
```

AST · строки 156–158

```
157 Возвращает schemaKind
```

<a id="sym-782429"></a>

## UsdSchemaBase::_GetSchemaType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 168 · function

```
UsdSchemaKind UsdSchemaBase::_GetSchemaType() const
```

AST · строки 168–170

```
169 Возвращает schemaKind
```

<a id="sym-782430"></a>

## UsdSchemaBase::_GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 174 · function

```
const TfType & UsdSchemaBase::_GetType() const
```

Возвращает результат _GetTfType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–176

```
175 Возвращает _GetTfType()
```

<a id="sym-782431"></a>

## UsdSchemaBase::_CreateAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 179 · prototype

```
USD_API UsdAttribute UsdSchemaBase::_CreateAttr(TfToken const & attrName,SdfValueTypeName const & typeName,bool custom,SdfVariability variability,VtValue const & defaultValue,bool writeSparsely) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782432"></a>

## UsdSchemaBase::_IsCompatible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 190 · prototype

```
USD_API bool UsdSchemaBase::_IsCompatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782433"></a>

## UsdSchemaBase::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 196 · prototype

```
USD_API const TfType & UsdSchemaBase::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782434"></a>

## UsdSchemaBase::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaBase.h, строка 201 · prototype

```
USD_API const TfType & UsdSchemaBase::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782435"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfAttributeSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782436"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 26 · prototype

```
SDF_DECLARE_HANDLES(SdfRelationshipSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782437"></a>

## UsdSchemaRegistry::UsdSchemaRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 54 · prototype

```
UsdSchemaRegistry::UsdSchemaRegistry(const UsdSchemaRegistry &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-782438"></a>

## UsdSchemaRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 55 · prototype

```
UsdSchemaRegistry & UsdSchemaRegistry::operator =(const UsdSchemaRegistry &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-782439"></a>

## UsdSchemaRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 88 · function

```
USD_API UsdSchemaRegistry & UsdSchemaRegistry::GetInstance()
```

Границы Ctags · строки 88–90

```
89 Возвращает TfSingleton<UsdSchemaRegistry>::GetInstance()
```

<a id="sym-782440"></a>

## UsdSchemaRegistry::MakeSchemaIdentifierForFamilyAndVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 106 · prototype

```
USD_API TfToken UsdSchemaRegistry::MakeSchemaIdentifierForFamilyAndVersion(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-782441"></a>

## UsdSchemaRegistry::ParseSchemaFamilyAndVersionFromIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 129 · prototype

```
USD_API std::pair<TfToken,UsdSchemaVersion> UsdSchemaRegistry::ParseSchemaFamilyAndVersionFromIdentifier(const TfToken & schemaIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-782442"></a>

## UsdSchemaRegistry::IsAllowedSchemaFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 140 · prototype

```
USD_API bool UsdSchemaRegistry::IsAllowedSchemaFamily(const TfToken & schemaFamily)
```

Реализация для этой записи пока не установлена.

<a id="sym-782443"></a>

## UsdSchemaRegistry::IsAllowedSchemaIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 153 · prototype

```
USD_API bool UsdSchemaRegistry::IsAllowedSchemaIdentifier(const TfToken & schemaIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-782444"></a>

## UsdSchemaRegistry::FindSchemaInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 160 · prototype

```
USD_API const SchemaInfo * UsdSchemaRegistry::FindSchemaInfo(const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782445"></a>

## UsdSchemaRegistry::FindSchemaInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 172 · function

```
const SchemaInfo * UsdSchemaRegistry::FindSchemaInfo()
```

AST · строки 172–176

```
173 Операция — static_assert(std::is_base_of<UsdSchemaBase, SchemaType>::value, "Provided type must derive UsdSchemaBase.");
175 Возвращает FindSchemaInfo(SchemaType::_GetStaticTfType())
```

<a id="sym-782446"></a>

## UsdSchemaRegistry::FindSchemaInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 183 · prototype

```
USD_API const SchemaInfo * UsdSchemaRegistry::FindSchemaInfo(const TfToken & schemaIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-782447"></a>

## UsdSchemaRegistry::FindSchemaInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 190 · prototype

```
USD_API const SchemaInfo * UsdSchemaRegistry::FindSchemaInfo(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-782448"></a>

## UsdSchemaRegistry::FindSchemaInfosInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 206 · prototype

```
USD_API const std::vector<const SchemaInfo * > & UsdSchemaRegistry::FindSchemaInfosInFamily(const TfToken & schemaFamily)
```

Реализация для этой записи пока не установлена.

<a id="sym-782449"></a>

## UsdSchemaRegistry::FindSchemaInfosInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 214 · prototype

```
USD_API std::vector<const SchemaInfo * > UsdSchemaRegistry::FindSchemaInfosInFamily(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,VersionPolicy versionPolicy)
```

Реализация для этой записи пока не установлена.

<a id="sym-782450"></a>

## UsdSchemaRegistry::GetSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 222 · prototype

```
USD_API TfToken UsdSchemaRegistry::GetSchemaTypeName(const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782451"></a>

## UsdSchemaRegistry::GetSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 228 · function

```
TfToken UsdSchemaRegistry::GetSchemaTypeName()
```

AST · строки 228–230

```
229 Возвращает GetSchemaTypeName(SchemaType::_GetStaticTfType())
```

<a id="sym-782452"></a>

## UsdSchemaRegistry::GetConcreteSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 235 · prototype

```
USD_API TfToken UsdSchemaRegistry::GetConcreteSchemaTypeName(const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782453"></a>

## UsdSchemaRegistry::GetAPISchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 240 · prototype

```
USD_API TfToken UsdSchemaRegistry::GetAPISchemaTypeName(const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782454"></a>

## UsdSchemaRegistry::GetTypeFromSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 245 · prototype

```
USD_API TfType UsdSchemaRegistry::GetTypeFromSchemaTypeName(const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782455"></a>

## UsdSchemaRegistry::GetConcreteTypeFromSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 250 · prototype

```
USD_API TfType UsdSchemaRegistry::GetConcreteTypeFromSchemaTypeName(const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782456"></a>

## UsdSchemaRegistry::GetAPITypeFromSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 255 · prototype

```
USD_API TfType UsdSchemaRegistry::GetAPITypeFromSchemaTypeName(const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782457"></a>

## UsdSchemaRegistry::IsDisallowedField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 265 · prototype

```
USD_API bool UsdSchemaRegistry::IsDisallowedField(const TfToken & fieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782458"></a>

## UsdSchemaRegistry::IsTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 269 · prototype

```
USD_API bool UsdSchemaRegistry::IsTyped(const TfType & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782459"></a>

## UsdSchemaRegistry::GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 277 · prototype

```
USD_API UsdSchemaKind UsdSchemaRegistry::GetSchemaKind(const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782460"></a>

## UsdSchemaRegistry::GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 285 · prototype

```
USD_API UsdSchemaKind UsdSchemaRegistry::GetSchemaKind(const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782461"></a>

## UsdSchemaRegistry::IsConcrete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 290 · prototype

```
USD_API bool UsdSchemaRegistry::IsConcrete(const TfType & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782462"></a>

## UsdSchemaRegistry::IsConcrete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 295 · prototype

```
USD_API bool UsdSchemaRegistry::IsConcrete(const TfToken & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782463"></a>

## UsdSchemaRegistry::IsAbstract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 300 · prototype

```
USD_API bool UsdSchemaRegistry::IsAbstract(const TfType & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782464"></a>

## UsdSchemaRegistry::IsAbstract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 305 · prototype

```
USD_API bool UsdSchemaRegistry::IsAbstract(const TfToken & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782465"></a>

## UsdSchemaRegistry::IsAppliedAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 309 · prototype

```
USD_API bool UsdSchemaRegistry::IsAppliedAPISchema(const TfType & apiSchemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782466"></a>

## UsdSchemaRegistry::IsAppliedAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 313 · prototype

```
USD_API bool UsdSchemaRegistry::IsAppliedAPISchema(const TfToken & apiSchemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782467"></a>

## UsdSchemaRegistry::IsMultipleApplyAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 317 · prototype

```
USD_API bool UsdSchemaRegistry::IsMultipleApplyAPISchema(const TfType & apiSchemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782468"></a>

## UsdSchemaRegistry::IsMultipleApplyAPISchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 321 · prototype

```
USD_API bool UsdSchemaRegistry::IsMultipleApplyAPISchema(const TfToken & apiSchemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782469"></a>

## UsdSchemaRegistry::GetTypeFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 346 · prototype

```
USD_API TfType UsdSchemaRegistry::GetTypeFromName(const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782470"></a>

## UsdSchemaRegistry::GetTypeNameAndInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 369 · prototype

```
USD_API std::pair<TfToken,TfToken> UsdSchemaRegistry::GetTypeNameAndInstance(const TfToken & apiSchemaName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782471"></a>

## UsdSchemaRegistry::IsAllowedAPISchemaInstanceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 382 · prototype

```
USD_API bool UsdSchemaRegistry::IsAllowedAPISchemaInstanceName(const TfToken & apiSchemaName,const TfToken & instanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782472"></a>

## UsdSchemaRegistry::GetAPISchemaCanOnlyApplyToTypeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 399 · prototype

```
USD_API const TfTokenVector & UsdSchemaRegistry::GetAPISchemaCanOnlyApplyToTypeNames(const TfToken & apiSchemaName,const TfToken & instanceName=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782473"></a>

## UsdSchemaRegistry::GetAutoApplyAPISchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 412 · prototype

```
USD_API const TokenToTokenVectorMap & UsdSchemaRegistry::GetAutoApplyAPISchemas()
```

Реализация для этой записи пока не установлена.

<a id="sym-782474"></a>

## UsdSchemaRegistry::CollectAddtionalAutoApplyAPISchemasFromPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 426 · prototype

```
USD_API void UsdSchemaRegistry::CollectAddtionalAutoApplyAPISchemasFromPlugins(TokenToTokenVectorMap * autoApplyAPISchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-782475"></a>

## UsdSchemaRegistry::MakeMultipleApplyNameTemplate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 447 · prototype

```
USD_API TfToken UsdSchemaRegistry::MakeMultipleApplyNameTemplate(const std::string & namespacePrefix,const std::string & baseName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782476"></a>

## UsdSchemaRegistry::MakeMultipleApplyNameInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 466 · prototype

```
USD_API TfToken UsdSchemaRegistry::MakeMultipleApplyNameInstance(const std::string & nameTemplate,const std::string & instanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782477"></a>

## UsdSchemaRegistry::GetMultipleApplyNameTemplateBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 480 · prototype

```
USD_API TfToken UsdSchemaRegistry::GetMultipleApplyNameTemplateBaseName(const std::string & nameTemplate)
```

Реализация для этой записи пока не установлена.

<a id="sym-782478"></a>

## UsdSchemaRegistry::IsMultipleApplyNameTemplate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 492 · prototype

```
USD_API bool UsdSchemaRegistry::IsMultipleApplyNameTemplate(const std::string & nameTemplate)
```

Реализация для этой записи пока не установлена.

<a id="sym-782479"></a>

## UsdSchemaRegistry::FindConcretePrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 498 · function

```
const UsdPrimDefinition * UsdSchemaRegistry::FindConcretePrimDefinition(const TfToken & typeName) const
```

AST · строки 498–503

```
500 Объявляет — const auto it = _concreteTypedPrimDefinitions.find(typeName);
501 Возвращает it != _concreteTypedPrimDefinitions.end() ? it->second.get() : nullptr
```

<a id="sym-782480"></a>

## UsdSchemaRegistry::FindAppliedAPIPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 508 · function

```
const UsdPrimDefinition * UsdSchemaRegistry::FindAppliedAPIPrimDefinition(const TfToken & typeName) const
```

AST · строки 508–513

```
510 Объявляет — const auto it = _appliedAPIPrimDefinitions.find(typeName);
511 Возвращает it != _appliedAPIPrimDefinitions.end() ? it->second.primDef.get() : nullptr
```

<a id="sym-782481"></a>

## UsdSchemaRegistry::GetEmptyPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 516 · function

```
const UsdPrimDefinition * UsdSchemaRegistry::GetEmptyPrimDefinition() const
```

AST · строки 516–518

```
517 Возвращает _emptyPrimDefinition
```

<a id="sym-782482"></a>

## UsdSchemaRegistry::BuildComposedPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 526 · prototype

```
USD_API std::unique_ptr<UsdPrimDefinition> UsdSchemaRegistry::BuildComposedPrimDefinition(const TfToken & primType,const TfTokenVector & appliedAPISchemas) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782483"></a>

## UsdSchemaRegistry::GetFallbackPrimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 540 · function

```
const VtDictionary & UsdSchemaRegistry::GetFallbackPrimTypes() const
```

Границы Ctags · строки 540–542

```
541 Возвращает _fallbackPrimTypes
```

<a id="sym-782484"></a>

## UsdSchemaRegistry::UsdSchemaRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 547 · prototype

```
UsdSchemaRegistry::UsdSchemaRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-782485"></a>

## UsdSchemaRegistry::_ComposeAPISchemasIntoPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 552 · prototype

```
void UsdSchemaRegistry::_ComposeAPISchemasIntoPrimDefinition(UsdPrimDefinition * primDef,const TfTokenVector & appliedAPISchemas,_FamilyAndInstanceToVersionMap * seenSchemaFamilyVersions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782486"></a>

## USD_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 581 · prototype

```
USD_API_TEMPLATE_CLASS(TfSingleton<UsdSchemaRegistry>)
```

[Одноимённые определения макроса](macros.md#macro-2008)

<a id="sym-782487"></a>

## Usd_GetAPISchemaPluginApplyToInfoForType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 587 · prototype

```
void Usd_GetAPISchemaPluginApplyToInfoForType(const TfType & apiSchemaType,const TfToken & apiSchemaName,UsdSchemaRegistry::TokenToTokenVectorMap * autoApplyAPISchemasMap,UsdSchemaRegistry::TokenToTokenVectorMap * canOnlyApplyAPISchemasMap,TfHashMap<TfToken,TfToken::Set,TfHash> * allowedInstanceNamesMap)
```

Комментарий исходника

```
Utility function for extracting the metadata about applying API schemas from
the plugin metadata for the schema's type. It is useful for certain clients
to be able to access this plugin data in the same way that the
UsdSchemaRegistry does.
```

<a id="sym-782488"></a>

## Usd_SortAutoAppliedAPISchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/schemaRegistry.h, строка 597 · prototype

```
void Usd_SortAutoAppliedAPISchemas(TfTokenVector * autoAppliedAPISchemas)
```

Комментарий исходника

```
Utility for sorting a list of auto-applied API schemas. It is useful for
certain clients to be able to make sure they can perform this type of sort
in the exact same way as UsdSchemaRegistry does.
```

<a id="sym-782489"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782490"></a>

## UsdSpecializes::UsdSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 37 · function

```
UsdSpecializes::UsdSpecializes(const UsdPrim & prim)
```

AST · строки 37–37

```
37 Инициализирует — : _prim(prim)
37 Пустое тело функции.
```

<a id="sym-782491"></a>

## UsdSpecializes::AddSpecialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 44 · prototype

```
USD_API bool UsdSpecializes::AddSpecialize(const SdfPath & primPath,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782492"></a>

## UsdSpecializes::RemoveSpecialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 50 · prototype

```
USD_API bool UsdSpecializes::RemoveSpecialize(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782493"></a>

## UsdSpecializes::ClearSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 55 · prototype

```
USD_API bool UsdSpecializes::ClearSpecializes()
```

Реализация для этой записи пока не установлена.

<a id="sym-782494"></a>

## UsdSpecializes::SetSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 61 · prototype

```
USD_API bool UsdSpecializes::SetSpecializes(const SdfPathVector & items)
```

Реализация для этой записи пока не установлена.

<a id="sym-782495"></a>

## UsdSpecializes::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 64 · function

```
const UsdPrim & UsdSpecializes::GetPrim() const
```

Границы Ctags · строки 64–64

```
64 Возвращает _prim
```

<a id="sym-782496"></a>

## UsdSpecializes::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 65 · function

```
UsdPrim UsdSpecializes::GetPrim()
```

AST · строки 65–65

```
65 Возвращает _prim
```

<a id="sym-782497"></a>

## UsdSpecializes::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/specializes.h, строка 67 · function

```
UsdSpecializes::operator bool()
```

Возвращает результат bool с аргументами _prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает bool(_prim)
```

<a id="sym-782498"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 68 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782499"></a>

## UsdStage::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 180 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateNew(const std::string & identifier,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782500"></a>

## UsdStage::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 185 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateNew(const std::string & identifier,const SdfLayerHandle & sessionLayer,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782501"></a>

## UsdStage::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 191 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateNew(const std::string & identifier,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782502"></a>

## UsdStage::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 198 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateNew(const std::string & identifier,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782503"></a>

## UsdStage::CreateInMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 221 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateInMemory(InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782504"></a>

## UsdStage::CreateInMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 225 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateInMemory(const std::string & identifier,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782505"></a>

## UsdStage::CreateInMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 230 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateInMemory(const std::string & identifier,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782506"></a>

## UsdStage::CreateInMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 236 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateInMemory(const std::string & identifier,const SdfLayerHandle & sessionLayer,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782507"></a>

## UsdStage::CreateInMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 242 · prototype

```
USD_API UsdStageRefPtr UsdStage::CreateInMemory(const std::string & identifier,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782508"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 264 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const std::string & filePath,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782509"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 268 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const std::string & filePath,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782510"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 291 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const std::string & filePath,UsdStagePopulationMask const & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782511"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 297 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const std::string & filePath,const ArResolverContext & pathResolverContext,UsdStagePopulationMask const & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782512"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 332 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const SdfLayerHandle & rootLayer,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782513"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 337 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782514"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 343 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const SdfLayerHandle & rootLayer,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782515"></a>

## UsdStage::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 349 · prototype

```
USD_API UsdStageRefPtr UsdStage::Open(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782516"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 376 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const SdfLayerHandle & rootLayer,const UsdStagePopulationMask & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782517"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 382 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const UsdStagePopulationMask & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782518"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 389 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const SdfLayerHandle & rootLayer,const ArResolverContext & pathResolverContext,const UsdStagePopulationMask & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782519"></a>

## UsdStage::OpenMasked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 396 · prototype

```
USD_API UsdStageRefPtr UsdStage::OpenMasked(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext,const UsdStagePopulationMask & mask,InitialLoadSet load=LoadAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-782520"></a>

## UsdStage::~UsdStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 403 · prototype

```
USD_API UsdStage::~UsdStage()
```

Реализация для этой записи пока не установлена.

<a id="sym-782521"></a>

## UsdStage::Reload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 423 · prototype

```
USD_API void UsdStage::Reload()
```

Реализация для этой записи пока не установлена.

<a id="sym-782522"></a>

## UsdStage::IsSupportedFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 435 · prototype

```
USD_API bool UsdStage::IsSupportedFile(const std::string & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782523"></a>

## UsdStage::Save

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 457 · prototype

```
USD_API void UsdStage::Save()
```

Реализация для этой записи пока не установлена.

<a id="sym-782524"></a>

## UsdStage::SaveSessionLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 467 · prototype

```
USD_API void UsdStage::SaveSessionLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-782525"></a>

## UsdStage::GetGlobalVariantFallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 520 · prototype

```
USD_API PcpVariantFallbackMap UsdStage::GetGlobalVariantFallbacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-782526"></a>

## UsdStage::SetGlobalVariantFallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 529 · prototype

```
USD_API void UsdStage::SetGlobalVariantFallbacks(const PcpVariantFallbackMap & fallbacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-782527"></a>

## UsdStage::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 572 · prototype

```
USD_API UsdPrim UsdStage::Load(const SdfPath & path=SdfPath::AbsoluteRootPath (),UsdLoadPolicy policy=UsdLoadWithDescendants)
```

Реализация для этой записи пока не установлена.

<a id="sym-782528"></a>

## UsdStage::Unload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 581 · prototype

```
USD_API void UsdStage::Unload(const SdfPath & path=SdfPath::AbsoluteRootPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782529"></a>

## UsdStage::LoadAndUnload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 595 · prototype

```
USD_API void UsdStage::LoadAndUnload(const SdfPathSet & loadSet,const SdfPathSet & unloadSet,UsdLoadPolicy policy=UsdLoadWithDescendants)
```

Реализация для этой записи пока не установлена.

<a id="sym-782530"></a>

## UsdStage::GetLoadSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 609 · prototype

```
USD_API SdfPathSet UsdStage::GetLoadSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-782531"></a>

## UsdStage::FindLoadable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 631 · prototype

```
USD_API SdfPathSet UsdStage::FindLoadable(const SdfPath & rootPath=SdfPath::AbsoluteRootPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782532"></a>

## UsdStage::GetLoadRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 639 · function

```
UsdStageLoadRules const & UsdStage::GetLoadRules() const
```

Границы Ctags · строки 639–641

```
640 Возвращает _loadRules
```

<a id="sym-782533"></a>

## UsdStage::SetLoadRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 653 · prototype

```
USD_API void UsdStage::SetLoadRules(UsdStageLoadRules const & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-782534"></a>

## UsdStage::GetPopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 656 · function

```
UsdStagePopulationMask UsdStage::GetPopulationMask() const
```

AST · строки 656–658

```
657 Возвращает _populationMask
```

<a id="sym-782535"></a>

## UsdStage::SetPopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 662 · prototype

```
USD_API void UsdStage::SetPopulationMask(UsdStagePopulationMask const & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-782536"></a>

## UsdStage::ExpandPopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 678 · prototype

```
USD_API void UsdStage::ExpandPopulationMask(Usd_PrimFlagsPredicate const & traversalPredicate,std::function<bool (UsdRelationship const &)> const & relPred=nullptr,std::function<bool (UsdAttribute const &)> const & attrPred=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782537"></a>

## UsdStage::ExpandPopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 687 · prototype

```
USD_API void UsdStage::ExpandPopulationMask(std::function<bool (UsdRelationship const &)> const & relPred=nullptr,std::function<bool (UsdAttribute const &)> const & attrPred=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782538"></a>

## UsdStage::GetPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 716 · prototype

```
USD_API UsdPrim UsdStage::GetPseudoRoot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782539"></a>

## UsdStage::GetDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 726 · prototype

```
USD_API UsdPrim UsdStage::GetDefaultPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782540"></a>

## UsdStage::SetDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 740 · prototype

```
USD_API void UsdStage::SetDefaultPrim(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782541"></a>

## UsdStage::ClearDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 750 · prototype

```
USD_API void UsdStage::ClearDefaultPrim()
```

Реализация для этой записи пока не установлена.

<a id="sym-782542"></a>

## UsdStage::HasDefaultPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 760 · prototype

```
USD_API bool UsdStage::HasDefaultPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782543"></a>

## UsdStage::GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 772 · prototype

```
USD_API UsdPrim UsdStage::GetPrimAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782544"></a>

## UsdStage::GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 799 · prototype

```
USD_API UsdObject UsdStage::GetObjectAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782545"></a>

## UsdStage::GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 810 · prototype

```
USD_API UsdProperty UsdStage::GetPropertyAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782546"></a>

## UsdStage::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 821 · prototype

```
USD_API UsdAttribute UsdStage::GetAttributeAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782547"></a>

## UsdStage::GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 832 · prototype

```
USD_API UsdRelationship UsdStage::GetRelationshipAtPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782548"></a>

## UsdStage::_GetPrimDataAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 835 · prototype

```
Usd_PrimDataConstPtr UsdStage::_GetPrimDataAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Return the primData object at \p path.
```

<a id="sym-782549"></a>

## UsdStage::_GetPrimDataAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 836 · prototype

```
Usd_PrimDataPtr UsdStage::_GetPrimDataAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782550"></a>

## UsdStage::_GetPrimDataAtPathOrInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 842 · prototype

```
Usd_PrimDataConstPtr UsdStage::_GetPrimDataAtPathOrInPrototype(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782551"></a>

## UsdStage::_GetInstancesForPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 846 · prototype

```
std::vector<UsdPrim> UsdStage::_GetInstancesForPrototype(const UsdPrim & prototype) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782552"></a>

## UsdStage::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 871 · prototype

```
USD_API UsdPrimRange UsdStage::Traverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-782553"></a>

## UsdStage::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 878 · prototype

```
USD_API UsdPrimRange UsdStage::Traverse(const Usd_PrimFlagsPredicate & predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-782554"></a>

## UsdStage::TraverseAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 885 · prototype

```
USD_API UsdPrimRange UsdStage::TraverseAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-782555"></a>

## UsdStage::OverridePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 906 · prototype

```
USD_API UsdPrim UsdStage::OverridePrim(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782556"></a>

## UsdStage::DefinePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 932 · prototype

```
USD_API UsdPrim UsdStage::DefinePrim(const SdfPath & path,const TfToken & typeName=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782557"></a>

## UsdStage::CreateClassPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 948 · prototype

```
USD_API UsdPrim UsdStage::CreateClassPrim(const SdfPath & rootPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782558"></a>

## UsdStage::RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 972 · prototype

```
USD_API bool UsdStage::RemovePrim(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782559"></a>

## UsdStage::GetSessionLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 984 · prototype

```
USD_API SdfLayerHandle UsdStage::GetSessionLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782560"></a>

## UsdStage::GetRootLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 988 · prototype

```
USD_API SdfLayerHandle UsdStage::GetRootLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782561"></a>

## UsdStage::GetPathResolverContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 995 · prototype

```
USD_API ArResolverContext UsdStage::GetPathResolverContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782562"></a>

## UsdStage::ResolveIdentifierToEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1008 · prototype

```
USD_API std::string UsdStage::ResolveIdentifierToEditTarget(std::string const & identifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782563"></a>

## UsdStage::GetCompositionErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1013 · prototype

```
USD_API PcpErrorVector UsdStage::GetCompositionErrors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782564"></a>

## UsdStage::GetLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1021 · prototype

```
USD_API SdfLayerHandleVector UsdStage::GetLayerStack(bool includeSessionLayers=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782565"></a>

## UsdStage::GetUsedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1035 · prototype

```
USD_API SdfLayerHandleVector UsdStage::GetUsedLayers(bool includeClipLayers=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782566"></a>

## UsdStage::HasLocalLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1040 · prototype

```
USD_API bool UsdStage::HasLocalLayer(const SdfLayerHandle & layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782567"></a>

## UsdStage::GetEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1044 · prototype

```
USD_API const UsdEditTarget & UsdStage::GetEditTarget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782568"></a>

## UsdStage::GetEditTargetForLocalLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1050 · prototype

```
USD_API UsdEditTarget UsdStage::GetEditTargetForLocalLayer(size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-782569"></a>

## UsdStage::GetEditTargetForLocalLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1056 · prototype

```
USD_API UsdEditTarget UsdStage::GetEditTargetForLocalLayer(const SdfLayerHandle & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-782570"></a>

## UsdStage::SetEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1065 · prototype

```
USD_API void UsdStage::SetEditTarget(const UsdEditTarget & editTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-782571"></a>

## UsdStage::MuteLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1094 · prototype

```
USD_API void UsdStage::MuteLayer(const std::string & layerIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-782572"></a>

## UsdStage::UnmuteLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1099 · prototype

```
USD_API void UsdStage::UnmuteLayer(const std::string & layerIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-782573"></a>

## UsdStage::MuteAndUnmuteLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1109 · prototype

```
USD_API void UsdStage::MuteAndUnmuteLayers(const std::vector<std::string> & muteLayers,const std::vector<std::string> & unmuteLayers)
```

Реализация для этой записи пока не установлена.

<a id="sym-782574"></a>

## UsdStage::GetMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1114 · prototype

```
USD_API const std::vector<std::string> & UsdStage::GetMutedLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782575"></a>

## UsdStage::IsLayerMuted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1121 · prototype

```
USD_API bool UsdStage::IsLayerMuted(const std::string & layerIdentifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782576"></a>

## UsdStage::Export

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1144 · prototype

```
USD_API bool UsdStage::Export(const std::string & filename,bool addSourceFileComment=true,const SdfLayer::FileFormatArguments & args=SdfLayer::FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782577"></a>

## UsdStage::ExportToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1157 · prototype

```
USD_API bool UsdStage::ExportToString(std::string * result,bool addSourceFileComment=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782578"></a>

## UsdStage::Flatten

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1187 · prototype

```
USD_API SdfLayerRefPtr UsdStage::Flatten(bool addSourceFileComment=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782579"></a>

## UsdStage::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1213 · prototype

```
bool UsdStage::GetMetadata(const TfToken & key,T * value) const
```

[Разбор связанной реализации](symbols-0783.md#sym-782722)

Комментарий исходника

```
Return in \p value an authored or fallback value (if one was defined
for the given metadatum) for Stage metadatum \p key.  Order of
resolution is session layer, followed by root layer, else fallback to
the SdfSchema.

\return true if we successfully retrieved a value of the requested type;
false if \p key is not allowed as layer metadata or no value was found.
Generates a coding error if we retrieved a stored value of a type other
than the requested type

\sa \ref Usd_OM_Metadata
```

<a id="sym-782580"></a>

## UsdStage::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1216 · prototype

```
USD_API bool UsdStage::GetMetadata(const TfToken & key,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782581"></a>

## UsdStage::HasMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1225 · prototype

```
USD_API bool UsdStage::HasMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782582"></a>

## UsdStage::HasAuthoredMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1236 · prototype

```
USD_API bool UsdStage::HasAuthoredMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782583"></a>

## UsdStage::SetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1247 · prototype

```
USD_API bool UsdStage::SetMetadata(const TfToken & key,VtValueRef value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782584"></a>

## UsdStage::ClearMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1258 · prototype

```
USD_API bool UsdStage::ClearMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782585"></a>

## UsdStage::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1276 · prototype

```
bool UsdStage::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

[Разбор связанной реализации](symbols-0783.md#sym-782723)

Комментарий исходника

```
Resolve the requested dictionary sub-element \p keyPath of
dictionary-valued metadatum named \p key, returning the resolved
value.

If you know you need just a small number of elements from a dictionary,
accessing them element-wise using this method can be much less
expensive than fetching the entire dictionary with GetMetadata(key).

\return true if we successfully retrieved a value of the requested type;
false if \p key is not allowed as layer metadata or no value was found.
Generates a coding error if we retrieved a stored value of a type other
than the requested type

The \p keyPath is a ':'-separated path addressing an element
in subdictionaries.  If \p keyPath is empty, returns an empty VtValue.
```

<a id="sym-782586"></a>

## UsdStage::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1280 · prototype

```
USD_API bool UsdStage::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782587"></a>

## UsdStage::HasMetadataDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1294 · prototype

```
USD_API bool UsdStage::HasMetadataDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782588"></a>

## UsdStage::HasAuthoredMetadataDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1306 · prototype

```
USD_API bool UsdStage::HasAuthoredMetadataDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782589"></a>

## UsdStage::SetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1321 · prototype

```
USD_API bool UsdStage::SetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,VtValueRef value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782590"></a>

## UsdStage::ClearMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1336 · prototype

```
USD_API bool UsdStage::ClearMetadataByDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782591"></a>

## UsdStage::WriteFallbackPrimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1358 · prototype

```
USD_API void UsdStage::WriteFallbackPrimTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-782592"></a>

## UsdStage::GetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1374 · prototype

```
USD_API double UsdStage::GetStartTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782593"></a>

## UsdStage::SetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1383 · prototype

```
USD_API void UsdStage::SetStartTimeCode(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-782594"></a>

## UsdStage::GetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1389 · prototype

```
USD_API double UsdStage::GetEndTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782595"></a>

## UsdStage::SetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1398 · prototype

```
USD_API void UsdStage::SetEndTimeCode(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-782596"></a>

## UsdStage::HasAuthoredTimeCodeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1403 · prototype

```
USD_API bool UsdStage::HasAuthoredTimeCodeRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782597"></a>

## UsdStage::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1421 · prototype

```
USD_API double UsdStage::GetTimeCodesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782598"></a>

## UsdStage::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1432 · prototype

```
USD_API void UsdStage::SetTimeCodesPerSecond(double timeCodesPerSecond) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782599"></a>

## UsdStage::GetFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1444 · prototype

```
USD_API double UsdStage::GetFramesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782600"></a>

## UsdStage::SetFramesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1455 · prototype

```
USD_API void UsdStage::SetFramesPerSecond(double framesPerSecond) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782601"></a>

## UsdStage::SetColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1488 · prototype

```
USD_API void UsdStage::SetColorConfiguration(const SdfAssetPath & colorConfig) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782602"></a>

## UsdStage::GetColorConfiguration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1494 · prototype

```
USD_API SdfAssetPath UsdStage::GetColorConfiguration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782603"></a>

## UsdStage::SetColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1501 · prototype

```
USD_API void UsdStage::SetColorManagementSystem(const TfToken & cms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782604"></a>

## UsdStage::GetColorManagementSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1508 · prototype

```
USD_API TfToken UsdStage::GetColorManagementSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782605"></a>

## UsdStage::GetColorConfigFallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1521 · prototype

```
USD_API void UsdStage::GetColorConfigFallbacks(SdfAssetPath * colorConfiguration,TfToken * colorManagementSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-782606"></a>

## UsdStage::SetColorConfigFallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1539 · prototype

```
USD_API void UsdStage::SetColorConfigFallbacks(const SdfAssetPath & colorConfiguration,const TfToken & colorManagementSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-782607"></a>

## UsdStage::SetInterpolationType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1558 · prototype

```
USD_API void UsdStage::SetInterpolationType(UsdInterpolationType interpolationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-782608"></a>

## UsdStage::GetInterpolationType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1563 · prototype

```
USD_API UsdInterpolationType UsdStage::GetInterpolationType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782609"></a>

## UsdStage::GetPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1576 · prototype

```
USD_API std::vector<UsdPrim> UsdStage::GetPrototypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782610"></a>

## UsdStage::UsdStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1587 · prototype

```
UsdStage::UsdStage(const SdfLayerRefPtr & rootLayer,const SdfLayerRefPtr & sessionLayer,const ArResolverContext & pathResolverContext,const UsdStagePopulationMask & mask,InitialLoadSet load)
```

Реализация для этой записи пока не установлена.

<a id="sym-782611"></a>

## UsdStage::_OpenImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1595 · prototype

```
UsdStageRefPtr UsdStage::_OpenImpl(InitialLoadSet load,Args const &...args)
```

Комментарий исходника

```
Helper for Open() overloads -- searches and publishes to bound caches.
```

<a id="sym-782612"></a>

## UsdStage::_Close

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1598 · prototype

```
void UsdStage::_Close()
```

Комментарий исходника

```
Releases resources used by this stage.
```

<a id="sym-782613"></a>

## UsdStage::_InstantiateStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1606 · prototype

```
UsdStageRefPtr UsdStage::_InstantiateStage(const SdfLayerRefPtr & rootLayer,const SdfLayerRefPtr & sessionLayer,const ArResolverContext & pathResolverContext,const UsdStagePopulationMask & mask,InitialLoadSet load)
```

Реализация для этой записи пока не установлена.

<a id="sym-782614"></a>

## UsdStage::_GetPropertyStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1617 · prototype

```
SdfPropertySpecHandleVector UsdStage::_GetPropertyStack(const UsdProperty & prop,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782615"></a>

## UsdStage::_GetPropertyStackWithLayerOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1620 · prototype

```
std::vector<std::pair<SdfPropertySpecHandle,SdfLayerOffset>> UsdStage::_GetPropertyStackWithLayerOffsets(const UsdProperty & prop,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782616"></a>

## UsdStage::_GetPrimStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1624 · prototype

```
SdfPrimSpecHandleVector UsdStage::_GetPrimStack(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782617"></a>

## UsdStage::_GetPrimStackWithLayerOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1627 · prototype

```
std::vector<std::pair<SdfPrimSpecHandle,SdfLayerOffset>> UsdStage::_GetPrimStackWithLayerOffsets(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782618"></a>

## UsdStage::_GetSchemaProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1630 · prototype

```
UsdPrimDefinition::Property UsdStage::_GetSchemaProperty(const UsdProperty & prop) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782619"></a>

## UsdStage::_GetSchemaAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1634 · prototype

```
USD_API UsdPrimDefinition::Attribute UsdStage::_GetSchemaAttribute(const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782620"></a>

## UsdStage::_GetSchemaRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1637 · prototype

```
UsdPrimDefinition::Relationship UsdStage::_GetSchemaRelationship(const UsdRelationship & rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782621"></a>

## UsdStage::_CreateNewSpecFromSchemaAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1640 · prototype

```
SdfAttributeSpecHandle UsdStage::_CreateNewSpecFromSchemaAttribute(const UsdPrim & prim,const UsdPrimDefinition::Attribute & attrDef)
```

Реализация для этой записи пока не установлена.

<a id="sym-782622"></a>

## UsdStage::_CreateNewSpecFromSchemaRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1645 · prototype

```
SdfRelationshipSpecHandle UsdStage::_CreateNewSpecFromSchemaRelationship(const UsdPrim & prim,const UsdPrimDefinition::Relationship & relDef)
```

Реализация для этой записи пока не установлена.

<a id="sym-782623"></a>

## UsdStage::_CreateNewPropertySpecFromSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1651 · prototype

```
SdfHandle<PropType> UsdStage::_CreateNewPropertySpecFromSchema(const UsdProperty & prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-782624"></a>

## UsdStage::_CreatePrimSpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1654 · prototype

```
SdfPrimSpecHandle UsdStage::_CreatePrimSpecForEditing(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782625"></a>

## UsdStage::_CreatePropertySpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1658 · prototype

```
SdfHandle<PropType> UsdStage::_CreatePropertySpecForEditing(const UsdProperty & prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-782626"></a>

## UsdStage::_CreatePropertySpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1661 · prototype

```
SdfPropertySpecHandle UsdStage::_CreatePropertySpecForEditing(const UsdProperty & prop)
```

Реализация для этой записи пока не установлена.

<a id="sym-782627"></a>

## UsdStage::_CreateAttributeSpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1664 · prototype

```
SdfAttributeSpecHandle UsdStage::_CreateAttributeSpecForEditing(const UsdAttribute & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782628"></a>

## UsdStage::_CreateRelationshipSpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1667 · prototype

```
SdfRelationshipSpecHandle UsdStage::_CreateRelationshipSpecForEditing(const UsdRelationship & rel)
```

Реализация для этой записи пока не установлена.

<a id="sym-782629"></a>

## UsdStage::_IsValidPathForCreatingPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1673 · prototype

```
std::pair<bool,UsdPrim> UsdStage::_IsValidPathForCreatingPrim(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782630"></a>

## UsdStage::_ValidateEditPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1678 · prototype

```
bool UsdStage::_ValidateEditPrim(const UsdPrim & prim,const char * operation) const
```

Комментарий исходника

```
Validates that editing a specified prim is allowed. If editing is not
allowed, issues a coding error like "Cannot <operation> ..." and
returns false. Otherwise, returns true.
```

<a id="sym-782631"></a>

## UsdStage::_ValidateEditPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1679 · prototype

```
bool UsdStage::_ValidateEditPrimAtPath(const SdfPath & primPath,const char * operation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782632"></a>

## UsdStage::_DefinePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1682 · prototype

```
UsdPrim UsdStage::_DefinePrim(const SdfPath & path,const TfToken & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782633"></a>

## UsdStage::_RemoveProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1684 · prototype

```
bool UsdStage::_RemoveProperty(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782634"></a>

## UsdStage::_FlattenProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1686 · prototype

```
UsdProperty UsdStage::_FlattenProperty(const UsdProperty & srcProp,const UsdPrim & dstParent,const TfToken & dstName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782635"></a>

## UsdStage::_SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1696 · prototype

```
bool UsdStage::_SetValue(UsdTimeCode time,const UsdAttribute & attr,VtValueRef newValue)
```

Комментарий исходника

```
Set value for dynamically typed VtValueRef. Will map the value across
edit targets if the held value type supports it.
```

<a id="sym-782636"></a>

## UsdStage::_GetAttributeValueTypeNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1699 · prototype

```
TfToken UsdStage::_GetAttributeValueTypeNameToken(const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782637"></a>

## UsdStage::_GetAttributeValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1700 · prototype

```
SdfValueTypeName UsdStage::_GetAttributeValueTypeName(const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782638"></a>

## UsdStage::_GetAttributeValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1701 · prototype

```
TfType UsdStage::_GetAttributeValueType(const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782639"></a>

## UsdStage::_ClearValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1703 · prototype

```
bool UsdStage::_ClearValue(UsdTimeCode time,const UsdAttribute & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782640"></a>

## UsdStage::_SetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1708 · prototype

```
USD_API bool UsdStage::_SetMetadata(const UsdObject & object,const TfToken & key,const TfToken & keyPath,VtValueRef value)
```

Реализация для этой записи пока не установлена.

<a id="sym-782641"></a>

## UsdStage::_ClearMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1713 · prototype

```
bool UsdStage::_ClearMetadata(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782642"></a>

## UsdStage::_GetPcpCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1721 · function

```
PcpCache const * UsdStage::_GetPcpCache() const
```

Возвращает результат _cache.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1721

```
1721 Возвращает _cache.get()
```

<a id="sym-782643"></a>

## UsdStage::_GetPcpCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1722 · function

```
PcpCache * UsdStage::_GetPcpCache()
```

Возвращает результат _cache.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1722–1722

```
1722 Возвращает _cache.get()
```

<a id="sym-782644"></a>

## UsdStage::_GetPcpPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1727 · prototype

```
const PcpPrimIndex * UsdStage::_GetPcpPrimIndex(const SdfPath & primPath) const
```

Комментарий исходника

```
Returns the PrimIndex, using the read-only PcpCache API. We expect prims
to be composed during initial stage composition, so this method should
not be used in that context.
```

<a id="sym-782645"></a>

## UsdStage::_ReportPcpErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1730 · prototype

```
void UsdStage::_ReportPcpErrors(const PcpErrorVector & errors,const std::string & context) const
```

Комментарий исходника

```
Helper to report pcp errors.
```

<a id="sym-782646"></a>

## UsdStage::_ReportErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1732 · prototype

```
void UsdStage::_ReportErrors(const PcpErrorVector & errors,const std::vector<std::string> & otherErrors,const std::string & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782647"></a>

## UsdStage::_ComposePrimIndexesInParallel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1744 · prototype

```
void UsdStage::_ComposePrimIndexesInParallel(const std::vector<SdfPath> & primIndexPaths,const std::string & context,Usd_InstanceChanges * instanceChanges=nullptr)
```

Комментарий исходника

```
Compose the prim indexes in the subtrees rooted at the paths in
\p primIndexPaths.  If \p instanceChanges is given, returns
changes to prototypes and instances due to the discovery of new instances
during composition.
```

<a id="sym-782648"></a>

## UsdStage::_ComposeSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1751 · prototype

```
void UsdStage::_ComposeSubtree(Usd_PrimDataPtr prim,Usd_PrimDataConstPtr parent,UsdStagePopulationMask const * mask,const SdfPath & primIndexPath=SdfPath ())
```

Комментарий исходника

```
Recompose the subtree rooted at \p prim: compose its type, flags, and
list of children, then invoke _ComposeSubtree on all its children.
```

<a id="sym-782649"></a>

## UsdStage::_ComposeSubtreeImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1755 · prototype

```
void UsdStage::_ComposeSubtreeImpl(Usd_PrimDataPtr prim,Usd_PrimDataConstPtr parent,UsdStagePopulationMask const * mask,const SdfPath & primIndexPath=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-782650"></a>

## UsdStage::_ComposeSubtreesInParallel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1759 · prototype

```
void UsdStage::_ComposeSubtreesInParallel(const std::vector<Usd_PrimDataPtr> & prims,const std::vector<SdfPath> * primIndexPaths=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-782651"></a>

## UsdStage::_ComposePrimTypeInfoImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1765 · prototype

```
void UsdStage::_ComposePrimTypeInfoImpl(Usd_PrimDataPtr prim)
```

Комментарий исходника

```
Composes the full prim type info for the prim based on its type name
and applied API schemas.
```

<a id="sym-782652"></a>

## UsdStage::_ComposeChildSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1770 · prototype

```
void UsdStage::_ComposeChildSubtree(Usd_PrimDataPtr prim,Usd_PrimDataConstPtr parent,UsdStagePopulationMask const * mask)
```

Комментарий исходника

```
Compose subtree rooted at \p prim under \p parent.  This function
ensures that the appropriate prim index is specified for \p prim if
\p parent is in a prototype.
```

<a id="sym-782653"></a>

## UsdStage::_ComposeChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1784 · prototype

```
void UsdStage::_ComposeChildren(Usd_PrimDataPtr prim,UsdStagePopulationMask const * mask,bool recurse)
```

Комментарий исходника

```
Compose \p prim's list of children and make any modifications necessary
to its _children member and the stage's _primMap, including possibly
instantiating new prims, or destroying existing subtrees of prims.  The
any newly created prims *do not* have their prim index, type, flags, or
children composed.

Compose only \p prim's direct children if recurse=false.  Otherwise
recompose every descendent of \p prim.  Callers that pass recurse=false
should invoke _ComposeSubtree on any newly created prims to ensure caches
are correctly populated.
```

<a id="sym-782654"></a>

## UsdStage::_InstantiatePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1789 · prototype

```
Usd_PrimDataPtr UsdStage::_InstantiatePrim(const SdfPath & primPath)
```

Комментарий исходника

```
Instantiate a prim instance.  There must not already be an instance
at \p primPath.
```

<a id="sym-782655"></a>

## UsdStage::_InstantiatePrototypePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1793 · prototype

```
Usd_PrimDataPtr UsdStage::_InstantiatePrototypePrim(const SdfPath & primPath)
```

Комментарий исходника

```
Instantiate a prototype prim and sets its parent to pseudoroot.
There must not already be a prototype at \p primPath.
```

<a id="sym-782656"></a>

## UsdStage::_DestroyPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1797 · prototype

```
void UsdStage::_DestroyPrim(Usd_PrimDataPtr prim)
```

Комментарий исходника

```
For \p prim and all of its descendants, remove from _primMap and empty
their _children vectors.
```

<a id="sym-782657"></a>

## UsdStage::_DestroyPrimsInParallel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1801 · prototype

```
void UsdStage::_DestroyPrimsInParallel(const std::vector<SdfPath> & paths)
```

Комментарий исходника

```
Destroy the prim subtrees rooted at each path in \p paths. \p paths may
not contain any path that is a descendent of another path in \p paths.
```

<a id="sym-782658"></a>

## UsdStage::_DestroyDescendents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1804 · prototype

```
void UsdStage::_DestroyDescendents(Usd_PrimDataPtr prim)
```

Комментарий исходника

```
Invoke _DestroyPrim() on all of \p prim's direct children.
```

<a id="sym-782659"></a>

## UsdStage::_IsObjectDescendantOfInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1809 · prototype

```
bool UsdStage::_IsObjectDescendantOfInstance(const SdfPath & path) const
```

Комментарий исходника

```
Returns true if the object at the given path is a descendant of
an instance prim, i.e. a prim beneath an instance prim, or a property
of a prim beneath an instance prim.
```

<a id="sym-782660"></a>

## UsdStage::_GetPrototypeForInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1813 · prototype

```
Usd_PrimDataConstPtr UsdStage::_GetPrototypeForInstance(Usd_PrimDataConstPtr p) const
```

Комментарий исходника

```
If the given prim is an instance, returns the corresponding
prototype prim.  Otherwise, returns an invalid prim.
```

<a id="sym-782661"></a>

## UsdStage::_GetPrimPathUsingPrimIndexAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1816 · prototype

```
SdfPath UsdStage::_GetPrimPathUsingPrimIndexAtPath(const SdfPath & primIndexPath) const
```

Комментарий исходника

```
Returns the path of the Usd prim using the prim index at the given path.
```

<a id="sym-782662"></a>

## UsdStage::_HandleLayersDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1820 · prototype

```
void UsdStage::_HandleLayersDidChange(const SdfNotice::LayersDidChangeSentPerLayer &)
```

Комментарий исходника

```
Responds to LayersDidChangeSentPerLayer event and update stage contents
in response to changes in scene description.
```

<a id="sym-782663"></a>

## UsdStage::_ComputePendingChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1826 · prototype

```
void UsdStage::_ComputePendingChanges(const SdfLayerChangeListVec &)
```

Комментарий исходника

```
Pushes changes through PCP to determine invalidation based on
composition metadata.
Note: This method will not perform any processing or notification
Refer to _ProcessPendingChanges()
```

<a id="sym-782664"></a>

## UsdStage::_HandleResolverDidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1829 · prototype

```
void UsdStage::_HandleResolverDidChange(const ArNotice::ResolverChanged &)
```

Комментарий исходника

```
Update stage contents in response to changes to the asset resolver.
```

<a id="sym-782665"></a>

## UsdStage::_ProcessPendingChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1835 · prototype

```
bool UsdStage::_ProcessPendingChanges()
```

Комментарий исходника

```
Process stage change information stored in _pendingChanges.
_pendingChanges will be set to nullptr by the end of the function.
This function will return true if UsdNotice::ObjectsChanged and
UsdNotice::StageContentsChanged notices were sent during execution.
```

<a id="sym-782666"></a>

## UsdStage::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1839 · prototype

```
bool UsdStage::_RemovePrim(const SdfPath & fullPath)
```

Комментарий исходника

```
Remove scene description for the prim at \p fullPath in the current edit
target.
```

<a id="sym-782667"></a>

## UsdStage::_GetPrimSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1841 · prototype

```
SdfPrimSpecHandle UsdStage::_GetPrimSpec(const SdfPath & fullPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-782668"></a>

## UsdStage::_GetDefiningSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1848 · prototype

```
SdfSpecType UsdStage::_GetDefiningSpecType(Usd_PrimDataConstPtr primData,const TfToken & propName) const
```

Комментарий исходника

```
Find and return the defining spec type for the property spec at the given
path, or SdfSpecTypeUnknown if none exists.  The defining spec type is
either the builtin definition's spec type, if the indicated property is
builtin, otherwise it's the strongest authored spec's type if one exists,
otherwise it's SdfSpecTypeUnknown.
```

<a id="sym-782669"></a>

## UsdStage::_Recompose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1853 · prototype

```
void UsdStage::_Recompose(const PcpChanges & changes)
```

Комментарий исходника

```
Helper to apply Pcp changes and recompose the scenegraph accordingly,
given an optional initial set of paths to recompose.
```

<a id="sym-782670"></a>

## UsdStage::_Recompose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1855 · prototype

```
void UsdStage::_Recompose(const PcpChanges & changes,T * pathsToRecompose)
```

Реализация для этой записи пока не установлена.

<a id="sym-782671"></a>

## UsdStage::_RecomposePrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1857 · prototype

```
void UsdStage::_RecomposePrims(T * pathsToRecompose)
```

Реализация для этой записи пока не установлена.

<a id="sym-782672"></a>

## UsdStage::_ComputeSubtreesToRecompose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1865 · prototype

```
void UsdStage::_ComputeSubtreesToRecompose(Iter start,Iter finish,std::vector<Usd_PrimDataPtr> * recompose)
```

Комментарий исходника

```
Helper for _Recompose to find the subtrees that need to be
fully recomposed and to recompose the name children of the
parents of these subtrees. Note that [start, finish) must be a
sorted range of map iterators whose keys are paths with no descendent
paths. In C++20, consider using the ranges API to improve this.
```

<a id="sym-782673"></a>

## UsdStage::_IsValidForLoad

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1870 · prototype

```
bool UsdStage::_IsValidForLoad(const SdfPath & path) const
```

Комментарий исходника

```
return true if the path is valid for load/unload operations.
This method will emit errors when invalid paths are encountered.
```

<a id="sym-782674"></a>

## UsdStage::_IsValidForUnload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1871 · prototype

```
bool UsdStage::_IsValidForUnload(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782675"></a>

## UsdStage::_DiscoverPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1881 · prototype

```
void UsdStage::_DiscoverPayloads(const SdfPath & rootPath,UsdLoadPolicy policy,SdfPathSet * primIndexPaths,bool unloadedOnly=false,SdfPathSet * usdPrimPaths=nullptr) const
```

Комментарий исходника

```
Discover all payloads in a given subtree, adding the path of each
discovered prim index to the \p primIndexPaths set. If specified,
the corresponding UsdPrim path will be added to the \p usdPrimPaths
set. The root path will be considered for inclusion in the result set.

Note that some payloads may not be discoverable in until an ancestral
payload has been included. UsdStage::LoadAndUnload takes this into
account.
```

<a id="sym-782676"></a>

## UsdStage::_GetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1896 · prototype

```
SdfSpecifier UsdStage::_GetSpecifier(Usd_PrimDataConstPtr primData)
```

Комментарий исходника

```
Helpers for resolving values for metadata fields requiring
special behaviors.
```

<a id="sym-782677"></a>

## UsdStage::_GetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1897 · prototype

```
TfToken UsdStage::_GetKind(Usd_PrimDataConstPtr primData)
```

Реализация для этой записи пока не установлена.

<a id="sym-782678"></a>

## UsdStage::_IsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1898 · prototype

```
bool UsdStage::_IsActive(Usd_PrimDataConstPtr primData)
```

Реализация для этой записи пока не установлена.

<a id="sym-782679"></a>

## UsdStage::_IsCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1901 · prototype

```
bool UsdStage::_IsCustom(const UsdProperty & prop) const
```

Комментарий исходника

```
Custom is true if it is true anywhere in the stack.
```

<a id="sym-782680"></a>

## UsdStage::_GetVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1904 · prototype

```
SdfVariability UsdStage::_GetVariability(const UsdProperty & prop) const
```

Комментарий исходника

```
Variability is determined by the weakest opinion in the stack.
```

<a id="sym-782681"></a>

## UsdStage::_MakeResolvedAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1907 · prototype

```
void UsdStage::_MakeResolvedAssetPaths(UsdTimeCode time,const UsdAttribute & attr,SdfAssetPath * assetPaths,size_t numAssetPaths,bool anchorAssetPathsOnly=false) const
```

Комментарий исходника

```
Helper functions for resolving asset paths during value resolution.
```

<a id="sym-782682"></a>

## UsdStage::_MakeResolvedAssetPathsValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1912 · prototype

```
void UsdStage::_MakeResolvedAssetPathsValue(UsdTimeCode time,const UsdAttribute & attr,VtValue * value,bool anchorAssetPathsOnly=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782683"></a>

## UsdStage::_GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1943 · prototype

```
USD_API bool UsdStage::_GetMetadata(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool useFallbacks,VtValue * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782684"></a>

## UsdStage::_GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1950 · prototype

```
USD_API bool UsdStage::_GetMetadata(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool useFallbacks,SdfAbstractDataValue * result,bool strongestOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782685"></a>

## UsdStage::_GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1958 · function

```
bool UsdStage::_GetMetadata(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool useFallbacks,T * result) const
```

AST · строки 1958–1969

```
1963 Объявляет — SdfAbstractDataTypedValue<T> out(result);
1964 Объявляет — const bool strongestOnly = !VtValueTypeCanCompose<std::decay_t<T>>::value && !VtValueTypeCanTransform<std::decay_t<T>>::value;
1967 Возвращает _GetMetadata(obj, fieldName, keyPath, useFallbacks, &out, strongestOnly)
```

<a id="sym-782686"></a>

## UsdStage::_GetAttrTypeImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1972 · prototype

```
void UsdStage::_GetAttrTypeImpl(const UsdAttribute & attr,const TfToken & fieldName,bool useFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782687"></a>

## UsdStage::_GetAttrVariabilityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1978 · prototype

```
void UsdStage::_GetAttrVariabilityImpl(const UsdAttribute & attr,bool useFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782688"></a>

## UsdStage::_GetPropCustomImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1983 · prototype

```
void UsdStage::_GetPropCustomImpl(const UsdProperty & prop,bool useFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782689"></a>

## UsdStage::_GetSpecialPropMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1988 · prototype

```
bool UsdStage::_GetSpecialPropMetadataImpl(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool useFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782690"></a>

## UsdStage::_GetMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 1994 · prototype

```
bool UsdStage::_GetMetadataImpl(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool includeFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782691"></a>

## UsdStage::_GetGeneralMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2001 · prototype

```
bool UsdStage::_GetGeneralMetadataImpl(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool includeFallbacks,Composer * composer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782692"></a>

## UsdStage::_HasMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2010 · prototype

```
bool UsdStage::_HasMetadata(const UsdObject & obj,const TfToken & fieldName,const TfToken & keyPath,bool useFallbacks) const
```

Комментарий исходника

```
NOTE: The "authoredOnly" flag is not yet in use, but when we have
support for prim-based metadata fallbacks, they should be ignored when
this flag is set to true.
```

<a id="sym-782693"></a>

## UsdStage::_ListMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2014 · prototype

```
TfTokenVector UsdStage::_ListMetadataFields(const UsdObject & obj,bool useFallbacks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782694"></a>

## UsdStage::_GetAllMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2016 · prototype

```
void UsdStage::_GetAllMetadata(const UsdObject & obj,bool useFallbacks,UsdMetadataValueMap * result,bool anchorAssetPathsOnly=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782695"></a>

## UsdStage::_GetResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2032 · prototype

```
void UsdStage::_GetResolveInfo(const UsdAttribute & attr,UsdResolveInfo * resolveInfo,const UsdTimeCode * time=nullptr,_ExtraResolveInfo * extraInfo=nullptr) const
```

Комментарий исходника

```
Gets the value resolve info for the given attribute. If time is provided,
the resolve info is evaluated for that specific time (which may be
default). Otherwise, if time is null, the resolve info is evaluated for
"any numeric time" and will not populate values in extraInfo that
require a specific time to be evaluated.
```

<a id="sym-782696"></a>

## UsdStage::_GetResolveInfoWithResolveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2043 · prototype

```
void UsdStage::_GetResolveInfoWithResolveTarget(const UsdAttribute & attr,const UsdResolveTarget & resolveTarget,UsdResolveInfo * resolveInfo,const UsdTimeCode * time=nullptr,_ExtraResolveInfo * extraInfo=nullptr) const
```

Комментарий исходника

```
Gets the value resolve info for the given attribute using the given
resolve target. If time is provided, the resolve info is evaluated for
that specific time (which may be default). Otherwise, if time is null,
the resolve info is evaluated for "any numeric time" and will not
populate values in extraInfo that require a specific time to be
evaluated.
```

<a id="sym-782697"></a>

## UsdStage::_GetResolveInfoImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2056 · prototype

```
void UsdStage::_GetResolveInfoImpl(const UsdAttribute & attr,UsdResolveInfo * resolveInfo,const UsdTimeCode * time,_ExtraResolveInfo * extraInfo,const MakeUsdResolverFn & makeUsdResolveFn) const
```

Комментарий исходника

```
Shared implementation function for _GetResolveInfo and
_GetResolveInfoWithResolveTarget. The only difference between how these
two functions behave is in how they create the Usd_Resolver used for
iterating over nodes and layers, thus they provide this implementation
with the needed MakeUsdResolverFn to create the Usd_Resolver.
```

<a id="sym-782698"></a>

## UsdStage::_GetTimeSampleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2068 · prototype

```
bool UsdStage::_GetTimeSampleMap(const UsdAttribute & attr,SdfTimeSampleMap * out,bool forFlattening=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782699"></a>

## UsdStage::_GetResolvedValueAtDefaultImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2073 · prototype

```
void UsdStage::_GetResolvedValueAtDefaultImpl(const UsdProperty & prop,Resolver * resolver,const MakeUsdResolverFn & makeUsdResolverFn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782700"></a>

## UsdStage::_GetResolvedValueAtTimeImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2079 · prototype

```
void UsdStage::_GetResolvedValueAtTimeImpl(const UsdProperty & prop,Resolver * resolver,const UsdTimeCode * time,const MakeUsdResolverFn & makeUsdResolverFn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782701"></a>

## UsdStage::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2085 · prototype

```
bool UsdStage::_GetValue(UsdTimeCode time,const UsdAttribute & attr,VtValue * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782702"></a>

## UsdStage::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2089 · prototype

```
USD_API bool UsdStage::_GetValue(UsdTimeCode time,const UsdAttribute & attr,SdfAbstractDataValue * result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782703"></a>

## UsdStage::_GetValueImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2093 · prototype

```
bool UsdStage::_GetValueImpl(UsdTimeCode time,const UsdAttribute & attr,Usd_Interpolator const & interpolator,T * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782704"></a>

## UsdStage::_GetValueFromResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2098 · prototype

```
USD_API bool UsdStage::_GetValueFromResolveInfo(const UsdResolveInfo & info,UsdTimeCode time,const UsdAttribute & attr,VtValue * result,const UsdResolveTarget * resolveTarget=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782705"></a>

## UsdStage::_GetValueFromResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2105 · prototype

```
USD_API bool UsdStage::_GetValueFromResolveInfo(const UsdResolveInfo & info,UsdTimeCode time,const UsdAttribute & attr,SdfAbstractDataValue * result,const UsdResolveTarget * resolveTarget=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782706"></a>

## UsdStage::_GetValueFromResolveInfoImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2117 · prototype

```
bool UsdStage::_GetValueFromResolveInfoImpl(UsdTimeCode time,const UsdAttribute & attr,Usd_Interpolator const & interpolator,const UsdResolveInfo & infoIn,const UsdResolveTarget * resolveTarget,const _ExtraResolveInfo * extraInfo,T * result) const
```

Комментарий исходника

```
If `resolveTarget` is not null, then `infoIn` must have been obtained
with it (see _GetResolveInfoWithResolveTarget).

If `extraInfo` is not null, then `infoIn` must be a complete resolve info
obtained for the specific `time`.
```

<a id="sym-782707"></a>

## UsdStage::_GetCompletedResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2123 · prototype

```
bool UsdStage::_GetCompletedResolveInfo(const UsdAttribute & attr,UsdTimeCode time,const UsdResolveTarget * resolveTarget,const UsdResolveInfo & infoIn,UsdResolveInfo * infoOut,_ExtraResolveInfo * extraInfoOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782708"></a>

## UsdStage::_GetAssetPathContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2131 · prototype

```
Usd_AssetPathContext UsdStage::_GetAssetPathContext(UsdTimeCode time,const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782709"></a>

## UsdStage::_GetTimeSamplesInInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2143 · prototype

```
bool UsdStage::_GetTimeSamplesInInterval(const UsdAttribute & attr,const GfInterval & interval,std::vector<double> * times,const UsdResolveInfo * resolveInfo=nullptr,const UsdResolveTarget * resolveTarget=nullptr) const
```

Комментарий исходника

```
Gets the set of time samples authored for a given attribute
within the \p interval. The interval may have any combination
of open/infinite and closed/finite endpoints; it may not have
open/finite endpoints, however, this restriction may be lifted
in the future.
Returns false on an error.
```

<a id="sym-782710"></a>

## UsdStage::_GetNumTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2150 · prototype

```
size_t UsdStage::_GetNumTimeSamples(const UsdAttribute & attr,const UsdResolveInfo * resolveInfo=nullptr,const UsdResolveTarget * resolveTarget=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782711"></a>

## UsdStage::_GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2158 · prototype

```
bool UsdStage::_GetBracketingTimeSamples(const UsdAttribute & attr,double desiredTime,double * lower,double * upper,bool * hasSamples,const UsdResolveInfo * resolveInfo=nullptr,const UsdResolveTarget * resolveTarget=nullptr) const
```

Комментарий исходника

```
Gets the bracketing times around a desiredTime. Only false on error
or if no value exists (default or timeSamples). See
UsdAttribute::GetBracketingTimeSamples for details.
```

<a id="sym-782712"></a>

## UsdStage::_ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2167 · prototype

```
bool UsdStage::_ValueMightBeTimeVarying(const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782713"></a>

## UsdStage::_ValueMightBeTimeVaryingFromResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2169 · prototype

```
bool UsdStage::_ValueMightBeTimeVaryingFromResolveInfo(const UsdResolveInfo & info,const UsdAttribute & attr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782714"></a>

## UsdStage::_RegisterPerLayerNotices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2173 · prototype

```
void UsdStage::_RegisterPerLayerNotices()
```

Реализация для этой записи пока не установлена.

<a id="sym-782715"></a>

## UsdStage::_RegisterResolverChangeNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2174 · prototype

```
void UsdStage::_RegisterResolverChangeNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-782716"></a>

## UsdStage::_GetMallocTagId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2177 · prototype

```
char const * UsdStage::_GetMallocTagId() const
```

Комментарий исходника

```
Helper to obtain a malloc tag string for this stage.
```

<a id="sym-782717"></a>

## UsdStage::_NamespaceEditsChangeBlock::_NamespaceEditsChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2202 · prototype

```
UsdStage::_NamespaceEditsChangeBlock::_NamespaceEditsChangeBlock(const UsdStagePtr & stage,ExpectedNamespaceEditChangeVector && expectedChanges)
```

Реализация для этой записи пока не установлена.

<a id="sym-782718"></a>

## UsdStage::_NamespaceEditsChangeBlock::_NamespaceEditsChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2204 · prototype

```
UsdStage::_NamespaceEditsChangeBlock::_NamespaceEditsChangeBlock(_NamespaceEditsChangeBlock &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-782719"></a>

## UsdStage::_NamespaceEditsChangeBlock::~_NamespaceEditsChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2205 · prototype

```
UsdStage::_NamespaceEditsChangeBlock::~_NamespaceEditsChangeBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-782720"></a>

## UsdStage::_TbbHashEq::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2236 · function

```
bool UsdStage::_TbbHashEq::equal(SdfPath const & l,SdfPath const & r) const
```

Результат определяет оператор == для левого операнда l и правого операнда r.

AST · строки 2236–2238

```
2237 Возвращает l == r
```

<a id="sym-782721"></a>

## UsdStage::_TbbHashEq::hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2239 · function

```
size_t UsdStage::_TbbHashEq::hash(SdfPath const & path) const
```

Возвращает результат path.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2239–2241

```
2240 Возвращает path.GetHash()
```

<a id="sym-782722"></a>

## UsdStage::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2305 · function

```
bool UsdStage::GetMetadata(const TfToken & key,T * value) const
```

AST · строки 2305–2323

```
2307 Объявляет — VtValue result;
2308 Если (!GetMetadata(key, &result))
2309   Возвращает false
2312 Если (result.IsHolding<T>())
2313   Записывает в *value значение result.UncheckedGet<T>()
2314   Возвращает true
2315 Иначе
2316   Вызывает TF_CODING_ERROR("Requested type %s for stage metadatum %s does not" " match retrieved type %s", ArchGetDemangled<T>().c_str(), key.GetText(), result.GetTypeName().c_str())
2321   Возвращает false
```

<a id="sym-782723"></a>

## UsdStage::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stage.h, строка 2327 · function

```
bool UsdStage::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

AST · строки 2327–2347

```
2330 Объявляет — VtValue result;
2331 Если (!GetMetadataByDictKey(key, keyPath, &result))
2332   Возвращает false
2335 Если (result.IsHolding<T>())
2336   Записывает в *value значение result.UncheckedGet<T>()
2337   Возвращает true
2338 Иначе
2339   Вызывает TF_CODING_ERROR("Requested type %s for stage metadatum %s[%s] does not" " match retrieved type %s", ArchGetDemangled<T>().c_str(), key.GetText(), keyPath.GetText(), result.GetTypeName().c_str())
2345   Возвращает false
```

<a id="sym-782724"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782725"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 25 · prototype

```
TF_DECLARE_REF_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-782726"></a>

## UsdStageCache::Id::Id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 83 · function

```
UsdStageCache::Id::Id()
```

AST · строки 83–83

```
83 Инициализирует — : _value(-1)
83 Пустое тело функции.
```

<a id="sym-782727"></a>

## UsdStageCache::Id::FromLongInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 87 · function

```
Id UsdStageCache::Id::FromLongInt(long int val)
```

Возвращает результат Id с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает Id(val)
```

<a id="sym-782728"></a>

## UsdStageCache::Id::FromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 91 · function

```
Id UsdStageCache::Id::FromString(const std::string & s)
```

AST · строки 91–101

```
92 Объявляет — bool overflow = false;
93 Объявляет — const long int result = TfStringToLong(s, &overflow);
94 Если (overflow)
95   Вызывает TF_CODING_ERROR( "'%s' overflowed during conversion to int64_t.", s.c_str() )
100 Возвращает FromLongInt(result)
```

<a id="sym-782729"></a>

## UsdStageCache::Id::ToLongInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 104 · function

```
long int UsdStageCache::Id::ToLongInt() const
```

AST · строки 104–104

```
104 Возвращает _value
```

<a id="sym-782730"></a>

## UsdStageCache::Id::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 107 · function

```
std::string UsdStageCache::Id::ToString() const
```

AST · строки 107–109

```
108 Возвращает TfStringify(ToLongInt())
```

<a id="sym-782731"></a>

## UsdStageCache::Id::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 112 · function

```
bool UsdStageCache::Id::IsValid() const
```

Результат определяет оператор != для левого операнда _value и правого операнда -1.

AST · строки 112–112

```
112 Возвращает _value != -1
```

<a id="sym-782732"></a>

## UsdStageCache::Id::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 115 · function

```
UsdStageCache::Id::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–115

```
115 Возвращает IsValid()
```

<a id="sym-782733"></a>

## UsdStageCache::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 119 · function

```
bool UsdStageCache::operator ==(const Id & lhs,const Id & rhs)
```

AST · строки 119–121

```
120 Возвращает lhs.ToLongInt() == rhs.ToLongInt()
```

<a id="sym-782734"></a>

## UsdStageCache::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 123 · function

```
bool UsdStageCache::operator !=(const Id & lhs,const Id & rhs)
```

AST · строки 123–125

```
124 Возвращает !(lhs == rhs)
```

<a id="sym-782735"></a>

## UsdStageCache::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 127 · function

```
bool UsdStageCache::operator <(const Id & lhs,const Id & rhs)
```

AST · строки 127–129

```
128 Возвращает lhs.ToLongInt() < rhs.ToLongInt()
```

<a id="sym-782736"></a>

## UsdStageCache::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 131 · function

```
bool UsdStageCache::operator <=(const Id & lhs,const Id & rhs)
```

AST · строки 131–133

```
132 Возвращает !(rhs < lhs)
```

<a id="sym-782737"></a>

## UsdStageCache::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 135 · function

```
bool UsdStageCache::operator >(const Id & lhs,const Id & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 135–137

```
136 Возвращает rhs < lhs
```

<a id="sym-782738"></a>

## UsdStageCache::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 139 · function

```
bool UsdStageCache::operator >=(const Id & lhs,const Id & rhs)
```

AST · строки 139–141

```
140 Возвращает !(lhs < rhs)
```

<a id="sym-782739"></a>

## UsdStageCache::hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 143 · function

```
size_t UsdStageCache::hash_value(Id id)
```

AST · строки 143–145

```
144 Возвращает ~size_t(id.ToLongInt())
```

<a id="sym-782740"></a>

## UsdStageCache::Id::Id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 147 · function

```
UsdStageCache::Id::Id(long int val)
```

AST · строки 147–147

```
147 Инициализирует — : _value(val)
147 Пустое тело функции.
```

<a id="sym-782741"></a>

## UsdStageCache::UsdStageCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 154 · prototype

```
USD_API UsdStageCache::UsdStageCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-782742"></a>

## UsdStageCache::UsdStageCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 158 · prototype

```
USD_API UsdStageCache::UsdStageCache(const UsdStageCache & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-782743"></a>

## UsdStageCache::~UsdStageCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 162 · prototype

```
USD_API UsdStageCache::~UsdStageCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-782744"></a>

## UsdStageCache::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 166 · prototype

```
USD_API UsdStageCache & UsdStageCache::operator =(const UsdStageCache & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-782745"></a>

## UsdStageCache::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 170 · prototype

```
USD_API void UsdStageCache::swap(UsdStageCache & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-782746"></a>

## UsdStageCache::GetAllStages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 174 · prototype

```
USD_API std::vector<UsdStageRefPtr> UsdStageCache::GetAllStages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782747"></a>

## UsdStageCache::Size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 178 · prototype

```
USD_API size_t UsdStageCache::Size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782748"></a>

## UsdStageCache::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 181 · function

```
bool UsdStageCache::IsEmpty() const
```

AST · строки 181–181

```
181 Возвращает Size() == 0
```

<a id="sym-782749"></a>

## UsdStageCache::RequestStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 208 · prototype

```
USD_API std::pair<UsdStageRefPtr,bool> UsdStageCache::RequestStage(UsdStageCacheRequest && request)
```

Реализация для этой записи пока не установлена.

<a id="sym-782750"></a>

## UsdStageCache::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 214 · prototype

```
USD_API UsdStageRefPtr UsdStageCache::Find(Id id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782751"></a>

## UsdStageCache::FindOneMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 221 · prototype

```
USD_API UsdStageRefPtr UsdStageCache::FindOneMatching(const SdfLayerHandle & rootLayer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782752"></a>

## UsdStageCache::FindOneMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 228 · prototype

```
USD_API UsdStageRefPtr UsdStageCache::FindOneMatching(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782753"></a>

## UsdStageCache::FindOneMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 237 · prototype

```
USD_API UsdStageRefPtr UsdStageCache::FindOneMatching(const SdfLayerHandle & rootLayer,const ArResolverContext & pathResolverContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782754"></a>

## UsdStageCache::FindOneMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 247 · prototype

```
USD_API UsdStageRefPtr UsdStageCache::FindOneMatching(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782755"></a>

## UsdStageCache::FindAllMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 256 · prototype

```
USD_API std::vector<UsdStageRefPtr> UsdStageCache::FindAllMatching(const SdfLayerHandle & rootLayer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782756"></a>

## UsdStageCache::FindAllMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 262 · prototype

```
USD_API std::vector<UsdStageRefPtr> UsdStageCache::FindAllMatching(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782757"></a>

## UsdStageCache::FindAllMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 270 · prototype

```
USD_API std::vector<UsdStageRefPtr> UsdStageCache::FindAllMatching(const SdfLayerHandle & rootLayer,const ArResolverContext & pathResolverContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782758"></a>

## UsdStageCache::FindAllMatching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 278 · prototype

```
USD_API std::vector<UsdStageRefPtr> UsdStageCache::FindAllMatching(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782759"></a>

## UsdStageCache::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 285 · prototype

```
USD_API Id UsdStageCache::GetId(const UsdStageRefPtr & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782760"></a>

## UsdStageCache::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 288 · function

```
bool UsdStageCache::Contains(const UsdStageRefPtr & stage) const
```

AST · строки 288–290

```
289 Возвращает static_cast<bool>(GetId(stage))
```

<a id="sym-782761"></a>

## UsdStageCache::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 293 · function

```
bool UsdStageCache::Contains(Id id) const
```

Возвращает результат Find с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает Find(id)
```

<a id="sym-782762"></a>

## UsdStageCache::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 299 · prototype

```
USD_API Id UsdStageCache::Insert(const UsdStageRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-782763"></a>

## UsdStageCache::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 307 · prototype

```
USD_API bool UsdStageCache::Erase(Id id)
```

Реализация для этой записи пока не установлена.

<a id="sym-782764"></a>

## UsdStageCache::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 314 · prototype

```
USD_API bool UsdStageCache::Erase(const UsdStageRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-782765"></a>

## UsdStageCache::EraseAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 321 · prototype

```
USD_API size_t UsdStageCache::EraseAll(const SdfLayerHandle & rootLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-782766"></a>

## UsdStageCache::EraseAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 328 · prototype

```
USD_API size_t UsdStageCache::EraseAll(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-782767"></a>

## UsdStageCache::EraseAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 337 · prototype

```
USD_API size_t UsdStageCache::EraseAll(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer,const ArResolverContext & pathResolverContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-782768"></a>

## UsdStageCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 346 · prototype

```
USD_API void UsdStageCache::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-782769"></a>

## UsdStageCache::SetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 352 · prototype

```
USD_API void UsdStageCache::SetDebugName(const std::string & debugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782770"></a>

## UsdStageCache::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 357 · prototype

```
USD_API std::string UsdStageCache::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782771"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 360 · function

```
void swap(UsdStageCache & lhs,UsdStageCache & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 360–362

```
361 Вызывает lhs.swap(rhs)
```

<a id="sym-782772"></a>

## UsdStageCacheRequest::~UsdStageCacheRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 373 · prototype

```
USD_API UsdStageCacheRequest::~UsdStageCacheRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-782773"></a>

## UsdStageCacheRequest::IsSatisfiedBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 376 · prototype

```
bool UsdStageCacheRequest::IsSatisfiedBy(UsdStageRefPtr const & stage) const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-782774"></a>

## UsdStageCacheRequest::IsSatisfiedBy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 380 · prototype

```
bool UsdStageCacheRequest::IsSatisfiedBy(UsdStageCacheRequest const & pending) const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-782775"></a>

## UsdStageCacheRequest::Manufacture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 384 · prototype

```
UsdStageRefPtr UsdStageCacheRequest::Manufacture()
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-782776"></a>

## UsdStageCacheRequest::_Subscribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 390 · prototype

```
void UsdStageCacheRequest::_Subscribe(_Mailbox *)
```

Реализация для этой записи пока не установлена.

<a id="sym-782777"></a>

## UsdStageCacheRequest::_DataDeleter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCache.h, строка 393 · prototype

```
void UsdStageCacheRequest::_DataDeleter::operator ()(_Data *)
```

Реализация для этой записи пока не установлена.

<a id="sym-782778"></a>

## Usd_NonPopulatingStageCacheWrapper::Usd_NonPopulatingStageCacheWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCacheContext.h, строка 23 · function

```
Usd_NonPopulatingStageCacheWrapper::Usd_NonPopulatingStageCacheWrapper(const UsdStageCache & cache)
```

AST · строки 23–24

```
24 Инициализирует — : cache(cache)
24 Пустое тело функции.
```

<a id="sym-782779"></a>

## UsdUseButDoNotPopulateCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCacheContext.h, строка 38 · function

```
Usd_NonPopulatingStageCacheWrapper UsdUseButDoNotPopulateCache(StageCache & cache)
```

Возвращает результат Usd_NonPopulatingStageCacheWrapper с аргументами cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает Usd_NonPopulatingStageCacheWrapper(cache)
```

<a id="sym-782780"></a>

## TF_DEFINE_STACKED

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageCacheContext.h, строка 104 · function

```
TF_DEFINE_STACKED(UsdStageCacheContext,true,USD_API)
```

AST с фрагментами · строки 104–139

```
106 Операция — public: /// Bind a cache for calls to UsdStage::Open() to read from and write to. explicit UsdStageCacheContext(UsdStageCache &cache) : _rwCache(&cache) , _isReadOnlyCache(false) , _blockType(Usd_NoBlock) {} /// Bind a cache for calls to UsdStage::Open() to read from. /// \see UsdUseButDoNotPopulateCache()
115 Вложенное определение — explicit UsdStageCacheContext(Usd_NonPopulatingStageCacheWrapper holder)
122 Вложенное определение — explicit UsdStageCacheContext(UsdStageCacheContextBlockType blockType)
125 Операция — private: friend class UsdStage;
128 Объявляет — static std::vector<const UsdStageCache *> _GetReadOnlyCaches();
129 Объявляет — static std::vector<const UsdStageCache *> _GetReadableCaches();
130 Объявляет — static std::vector<UsdStageCache *> _GetWritableCaches();
133 Операция — union { UsdStageCache *_rwCache; const UsdStageCache *_roCache; }
137 Объявляет — bool _isReadOnlyCache;
138 Объявляет — UsdStageCacheContextBlockType _blockType;
```

<a id="sym-782781"></a>

## UsdStageLoadRules::UsdStageLoadRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 56 · prototype

```
UsdStageLoadRules::UsdStageLoadRules()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782782"></a>

## UsdStageLoadRules::LoadAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 60 · function

```
UsdStageLoadRules UsdStageLoadRules::LoadAll()
```

Возвращает результат UsdStageLoadRules без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает UsdStageLoadRules()
```

<a id="sym-782783"></a>

## UsdStageLoadRules::LoadNone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 66 · prototype

```
USD_API UsdStageLoadRules UsdStageLoadRules::LoadNone()
```

Реализация для этой записи пока не установлена.

<a id="sym-782784"></a>

## UsdStageLoadRules::UsdStageLoadRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 68 · prototype

```
UsdStageLoadRules::UsdStageLoadRules(UsdStageLoadRules const &)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782785"></a>

## UsdStageLoadRules::UsdStageLoadRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 69 · prototype

```
UsdStageLoadRules::UsdStageLoadRules(UsdStageLoadRules &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782786"></a>

## UsdStageLoadRules::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 70 · prototype

```
UsdStageLoadRules & UsdStageLoadRules::operator =(UsdStageLoadRules const &)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-782787"></a>

## UsdStageLoadRules::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 71 · prototype

```
UsdStageLoadRules & UsdStageLoadRules::operator =(UsdStageLoadRules &&)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-782788"></a>

## UsdStageLoadRules::LoadWithDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 83 · prototype

```
USD_API void UsdStageLoadRules::LoadWithDescendants(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782789"></a>

## UsdStageLoadRules::LoadWithoutDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 95 · prototype

```
USD_API void UsdStageLoadRules::LoadWithoutDescendants(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782790"></a>

## UsdStageLoadRules::Unload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 107 · prototype

```
USD_API void UsdStageLoadRules::Unload(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782791"></a>

## UsdStageLoadRules::LoadAndUnload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 115 · prototype

```
USD_API void UsdStageLoadRules::LoadAndUnload(const SdfPathSet & loadSet,const SdfPathSet & unloadSet,UsdLoadPolicy policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-782792"></a>

## UsdStageLoadRules::AddRule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 120 · prototype

```
USD_API void UsdStageLoadRules::AddRule(SdfPath const & path,Rule rule)
```

Реализация для этой записи пока не установлена.

<a id="sym-782793"></a>

## UsdStageLoadRules::SetRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 124 · prototype

```
USD_API void UsdStageLoadRules::SetRules(std::vector<std::pair<SdfPath,Rule>> const & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-782794"></a>

## UsdStageLoadRules::SetRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 127 · function

```
void UsdStageLoadRules::SetRules(std::vector<std::pair<SdfPath,Rule>> && rules)
```

AST · строки 127–129

```
128 Записывает в _rules значение std::move(rules)
```

<a id="sym-782795"></a>

## UsdStageLoadRules::Minimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 134 · prototype

```
USD_API void UsdStageLoadRules::Minimize()
```

Реализация для этой записи пока не установлена.

<a id="sym-782796"></a>

## UsdStageLoadRules::IsLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 140 · prototype

```
USD_API bool UsdStageLoadRules::IsLoaded(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782797"></a>

## UsdStageLoadRules::IsLoadedWithAllDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 145 · prototype

```
USD_API bool UsdStageLoadRules::IsLoadedWithAllDescendants(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782798"></a>

## UsdStageLoadRules::IsLoadedWithNoDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 150 · prototype

```
USD_API bool UsdStageLoadRules::IsLoadedWithNoDescendants(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782799"></a>

## UsdStageLoadRules::GetEffectiveRuleForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 159 · prototype

```
USD_API Rule UsdStageLoadRules::GetEffectiveRuleForPath(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782800"></a>

## UsdStageLoadRules::GetRules

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 162 · function

```
std::vector<std::pair<SdfPath,Rule>> const & UsdStageLoadRules::GetRules() const
```

Границы Ctags · строки 162–164

```
163 Возвращает _rules
```

<a id="sym-782801"></a>

## UsdStageLoadRules::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 171 · prototype

```
USD_API bool UsdStageLoadRules::operator ==(UsdStageLoadRules const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782802"></a>

## UsdStageLoadRules::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 175 · function

```
bool UsdStageLoadRules::operator !=(UsdStageLoadRules const & other) const
```

AST · строки 175–177

```
176 Возвращает !(*this == other)
```

<a id="sym-782803"></a>

## UsdStageLoadRules::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 180 · function

```
void UsdStageLoadRules::swap(UsdStageLoadRules & other)
```

Передаёт управление _rules.swap с аргументами other._rules. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает _rules.swap(other._rules)
```

<a id="sym-782804"></a>

## UsdStageLoadRules::_LowerBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 196 · prototype

```
USD_API std::vector<std::pair<SdfPath,Rule>>::const_iterator UsdStageLoadRules::_LowerBound(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782805"></a>

## UsdStageLoadRules::_LowerBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 200 · prototype

```
USD_API std::vector<std::pair<SdfPath,Rule>>::iterator UsdStageLoadRules::_LowerBound(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782806"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 207 · function

```
void swap(UsdStageLoadRules & l,UsdStageLoadRules & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает l.swap(r)
```

<a id="sym-782807"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 214 · prototype

```
USD_API std::ostream & operator <<(std::ostream &,UsdStageLoadRules const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-782808"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 219 · prototype

```
USD_API std::ostream & operator <<(std::ostream &,std::pair<SdfPath,UsdStageLoadRules::Rule> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-782809"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stageLoadRules.h, строка 224 · prototype

```
USD_API size_t hash_value(UsdStageLoadRules const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-782810"></a>

## UsdStagePopulationMask::All

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 49 · function

```
UsdStagePopulationMask UsdStagePopulationMask::All()
```

AST · строки 49–51

```
50 Возвращает UsdStagePopulationMask().Add(SdfPath::AbsoluteRootPath())
```

<a id="sym-782811"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 54 · prototype

```
UsdStagePopulationMask::UsdStagePopulationMask()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782812"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 56 · prototype

```
UsdStagePopulationMask::UsdStagePopulationMask(UsdStagePopulationMask const &)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782813"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 57 · prototype

```
UsdStagePopulationMask::UsdStagePopulationMask(UsdStagePopulationMask &&)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782814"></a>

## UsdStagePopulationMask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 58 · prototype

```
UsdStagePopulationMask & UsdStagePopulationMask::operator =(UsdStagePopulationMask const &)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-782815"></a>

## UsdStagePopulationMask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 59 · prototype

```
UsdStagePopulationMask & UsdStagePopulationMask::operator =(UsdStagePopulationMask &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-782816"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 65 · function

```
UsdStagePopulationMask::UsdStagePopulationMask(Iter f,Iter l)
```

AST · строки 65–67

```
65 Инициализирует — : _paths(f, l)
66 Вызывает _ValidateAndNormalize()
```

<a id="sym-782817"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 72 · function

```
UsdStagePopulationMask::UsdStagePopulationMask(std::vector<SdfPath> const & paths)
```

AST · строки 72–73

```
72 Инициализирует — : UsdStagePopulationMask(std::vector<SdfPath>(paths))
73 Пустое тело функции.
```

<a id="sym-782818"></a>

## UsdStagePopulationMask::UsdStagePopulationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 79 · prototype

```
USD_API UsdStagePopulationMask::UsdStagePopulationMask(std::vector<SdfPath> && paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-782819"></a>

## UsdStagePopulationMask::Union

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 84 · prototype

```
USD_API UsdStagePopulationMask UsdStagePopulationMask::Union(UsdStagePopulationMask const & l,UsdStagePopulationMask const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-782820"></a>

## UsdStagePopulationMask::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 88 · prototype

```
USD_API UsdStagePopulationMask UsdStagePopulationMask::GetUnion(UsdStagePopulationMask const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782821"></a>

## UsdStagePopulationMask::GetUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 93 · prototype

```
USD_API UsdStagePopulationMask UsdStagePopulationMask::GetUnion(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782822"></a>

## UsdStagePopulationMask::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 98 · prototype

```
USD_API UsdStagePopulationMask UsdStagePopulationMask::Intersection(UsdStagePopulationMask const & l,UsdStagePopulationMask const & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-782823"></a>

## UsdStagePopulationMask::GetIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 104 · prototype

```
USD_API UsdStagePopulationMask UsdStagePopulationMask::GetIntersection(UsdStagePopulationMask const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782824"></a>

## UsdStagePopulationMask::Includes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 109 · prototype

```
USD_API bool UsdStagePopulationMask::Includes(UsdStagePopulationMask const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782825"></a>

## UsdStagePopulationMask::Includes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 115 · prototype

```
USD_API bool UsdStagePopulationMask::Includes(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782826"></a>

## UsdStagePopulationMask::IncludesSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 128 · prototype

```
USD_API bool UsdStagePopulationMask::IncludesSubtree(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782827"></a>

## UsdStagePopulationMask::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 132 · function

```
bool UsdStagePopulationMask::IsEmpty() const
```

Возвращает результат _paths.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает _paths.empty()
```

<a id="sym-782828"></a>

## UsdStagePopulationMask::GetIncludedChildNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 142 · prototype

```
USD_API bool UsdStagePopulationMask::GetIncludedChildNames(SdfPath const & path,std::vector<TfToken> * childNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782829"></a>

## UsdStagePopulationMask::GetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 147 · prototype

```
USD_API std::vector<SdfPath> UsdStagePopulationMask::GetPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782830"></a>

## UsdStagePopulationMask::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 151 · function

```
UsdStagePopulationMask & UsdStagePopulationMask::Add(UsdStagePopulationMask const & other)
```

Границы Ctags · строки 151–154

```
152 Записывает в *this значение GetUnion(other)
153 Возвращает *this
```

<a id="sym-782831"></a>

## UsdStagePopulationMask::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 158 · function

```
UsdStagePopulationMask & UsdStagePopulationMask::Add(SdfPath const & path)
```

Границы Ctags · строки 158–161

```
159 Записывает в *this значение GetUnion(path)
160 Возвращает *this
```

<a id="sym-782832"></a>

## UsdStagePopulationMask::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 164 · function

```
bool UsdStagePopulationMask::operator ==(UsdStagePopulationMask const & other) const
```

Результат определяет оператор == для левого операнда _paths и правого операнда other._paths.

AST · строки 164–166

```
165 Возвращает _paths == other._paths
```

<a id="sym-782833"></a>

## UsdStagePopulationMask::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 169 · function

```
bool UsdStagePopulationMask::operator !=(UsdStagePopulationMask const & other) const
```

AST · строки 169–171

```
170 Возвращает !(*this == other)
```

<a id="sym-782834"></a>

## UsdStagePopulationMask::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 174 · function

```
void UsdStagePopulationMask::swap(UsdStagePopulationMask & other)
```

Передаёт управление _paths.swap с аргументами other._paths. Сам вызов записан как отдельная инструкция.

AST · строки 174–176

```
175 Вызывает _paths.swap(other._paths)
```

<a id="sym-782835"></a>

## UsdStagePopulationMask::_ValidateAndNormalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 181 · prototype

```
USD_API void UsdStagePopulationMask::_ValidateAndNormalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-782836"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 188 · prototype

```
USD_API std::ostream & operator <<(std::ostream &,UsdStagePopulationMask const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-782837"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 191 · function

```
void swap(UsdStagePopulationMask & l,UsdStagePopulationMask & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает l.swap(r)
```

<a id="sym-782838"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/stagePopulationMask.h, строка 197 · prototype

```
USD_API size_t hash_value(UsdStagePopulationMask const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-782839"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdTimeCodeTokens,USD_API,USD_TIME_CODE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-782840"></a>

## UsdTimeCode::UsdTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 75 · function

```
UsdTimeCode::UsdTimeCode(double t=0.0)
```

AST · строки 75–75

```
75 Инициализирует — : _value(t)
75 Пустое тело функции.
```

<a id="sym-782841"></a>

## UsdTimeCode::UsdTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 78 · function

```
UsdTimeCode::UsdTimeCode(const SdfTimeCode & sdfTimeCode)
```

AST · строки 78–79

```
79 Инициализирует — : _value(sdfTimeCode.GetValue())
79 Пустое тело функции.
```

<a id="sym-782842"></a>

## UsdTimeCode::PreTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 84 · function

```
UsdTimeCode UsdTimeCode::PreTime(double t)
```

Возвращает результат UsdTimeCode с аргументами t, /*isPreTime=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает UsdTimeCode(t, /*isPreTime=*/true)
```

<a id="sym-782843"></a>

## UsdTimeCode::PreTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 90 · function

```
UsdTimeCode UsdTimeCode::PreTime(const SdfTimeCode & timeCode)
```

AST · строки 90–92

```
91 Возвращает UsdTimeCode(timeCode.GetValue(), /*isPreTime=*/true)
```

<a id="sym-782844"></a>

## UsdTimeCode::EarliestTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 102 · function

```
UsdTimeCode UsdTimeCode::EarliestTime()
```

AST · строки 102–104

```
103 Возвращает UsdTimeCode(std::numeric_limits<double>::lowest())
```

<a id="sym-782845"></a>

## UsdTimeCode::Default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 113 · function

```
UsdTimeCode UsdTimeCode::Default()
```

AST · строки 113–115

```
114 Возвращает UsdTimeCode(std::numeric_limits<double>::quiet_NaN())
```

<a id="sym-782846"></a>

## UsdTimeCode::SafeStep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 127 · function

```
double UsdTimeCode::SafeStep(double maxValue=1e6,double maxCompression=10.0)
```

AST · строки 127–130

```
128 Возвращает std::numeric_limits<double>::epsilon() * maxValue * maxCompression * 2.0
```

<a id="sym-782847"></a>

## UsdTimeCode::IsPreTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 133 · function

```
bool UsdTimeCode::IsPreTime() const
```

AST · строки 133–135

```
134 Возвращает _isPreTime
```

<a id="sym-782848"></a>

## UsdTimeCode::IsEarliestTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 139 · function

```
bool UsdTimeCode::IsEarliestTime() const
```

AST · строки 139–141

```
140 Возвращает IsNumeric() && (_value == std::numeric_limits<double>::lowest())
```

<a id="sym-782849"></a>

## UsdTimeCode::IsDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 145 · function

```
bool UsdTimeCode::IsDefault() const
```

Возвращает результат std::isnan с аргументами _value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает std::isnan(_value)
```

<a id="sym-782850"></a>

## UsdTimeCode::IsNumeric

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 151 · function

```
bool UsdTimeCode::IsNumeric() const
```

AST · строки 151–153

```
152 Возвращает !IsDefault()
```

<a id="sym-782851"></a>

## UsdTimeCode::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 157 · function

```
double UsdTimeCode::GetValue() const
```

AST · строки 157–161

```
158 Если (ARCH_UNLIKELY(IsDefault()))
159   Вызывает _IssueGetValueOnDefaultError()
160 Возвращает _value
```

<a id="sym-782852"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 164 · function

```
bool operator ==(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 164–170

```
165 Если (lhs.IsDefault() && rhs.IsDefault())
166   Возвращает true
168 Возвращает lhs._value == rhs._value && lhs._isPreTime == rhs._isPreTime
```

<a id="sym-782853"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 173 · function

```
bool operator !=(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 173–175

```
174 Возвращает !(lhs == rhs)
```

<a id="sym-782854"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 184 · function

```
bool operator <(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 184–191

```
185 Если (lhs.IsDefault() || rhs.IsDefault())
186   Возвращает lhs.IsDefault() && !rhs.IsDefault()
188 Возвращает lhs._value < rhs._value || (lhs._value == rhs._value && lhs._isPreTime && !rhs._isPreTime)
```

<a id="sym-782855"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 195 · function

```
bool operator >=(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 195–197

```
196 Возвращает !(lhs < rhs)
```

<a id="sym-782856"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 200 · function

```
bool operator <=(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 200–202

```
201 Возвращает !(rhs < lhs)
```

<a id="sym-782857"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 206 · function

```
bool operator >(const UsdTimeCode & lhs,const UsdTimeCode & rhs)
```

AST · строки 206–208

```
207 Возвращает !(lhs <= rhs)
```

<a id="sym-782858"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 211 · function

```
size_t hash_value(const UsdTimeCode & time)
```

Возвращает результат TfHash::Combine с аргументами time._value, time._isPreTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает TfHash::Combine(time._value, time._isPreTime)
```

<a id="sym-782859"></a>

## UsdTimeCode::UsdTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 216 · function

```
UsdTimeCode::UsdTimeCode(double t,bool isPreTime)
```

AST · строки 216–217

```
217 Инициализирует — : _value(t), _isPreTime(isPreTime)
217 Пустое тело функции.
```

<a id="sym-782860"></a>

## UsdTimeCode::_IssueGetValueOnDefaultError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 220 · prototype

```
USD_API void UsdTimeCode::_IssueGetValueOnDefaultError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782861"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 228 · prototype

```
USD_API std::ostream & operator <<(std::ostream & os,const UsdTimeCode & time)
```

Реализация для этой записи пока не установлена.

<a id="sym-782862"></a>

## operator >>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/timeCode.h, строка 231 · prototype

```
USD_API std::istream & operator >>(std::istream & is,UsdTimeCode & time)
```

Реализация для этой записи пока не установлена.

<a id="sym-782863"></a>

## UsdTokensType::UsdTokensType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/tokens.h, строка 47 · prototype

```
USD_API UsdTokensType::UsdTokensType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782864"></a>

## UsdTyped::UsdTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 56 · function

```
UsdTyped::UsdTyped(const UsdPrim & prim=UsdPrim ())
```

AST · строки 56–59

```
57 Инициализирует — : UsdSchemaBase(prim)
58 Пустое тело функции.
```

<a id="sym-782865"></a>

## UsdTyped::UsdTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 64 · function

```
UsdTyped::UsdTyped(const UsdSchemaBase & schemaObj)
```

AST · строки 64–67

```
65 Инициализирует — : UsdSchemaBase(schemaObj)
66 Пустое тело функции.
```

<a id="sym-782866"></a>

## UsdTyped::~UsdTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 71 · prototype

```
USD_API UsdTyped::~UsdTyped()
```

Реализация для этой записи пока не установлена.

<a id="sym-782867"></a>

## UsdTyped::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 78 · prototype

```
USD_API const TfTokenVector & UsdTyped::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-782868"></a>

## UsdTyped::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 91 · prototype

```
USD_API UsdTyped UsdTyped::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782869"></a>

## UsdTyped::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 99 · prototype

```
USD_API UsdSchemaKind UsdTyped::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782870"></a>

## UsdTyped::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 105 · prototype

```
USD_API const TfType & UsdTyped::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782871"></a>

## UsdTyped::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 107 · prototype

```
bool UsdTyped::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-782872"></a>

## UsdTyped::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 111 · prototype

```
USD_API const TfType & UsdTyped::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782873"></a>

## UsdTyped::_IsCompatible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/typed.h, строка 127 · prototype

```
USD_API bool UsdTyped::_IsCompatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782874"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782875"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 25 · prototype

```
SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782876"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 26 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSetSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-782877"></a>

## UsdVariantSet::AddVariant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 59 · prototype

```
USD_API bool UsdVariantSet::AddVariant(const std::string & variantName,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782878"></a>

## UsdVariantSet::GetVariantNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 65 · prototype

```
USD_API std::vector<std::string> UsdVariantSet::GetVariantNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782879"></a>

## UsdVariantSet::HasAuthoredVariant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 70 · prototype

```
USD_API bool UsdVariantSet::HasAuthoredVariant(const std::string & variantName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782880"></a>

## UsdVariantSet::GetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 75 · prototype

```
USD_API std::string UsdVariantSet::GetVariantSelection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782881"></a>

## UsdVariantSet::HasAuthoredVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 83 · prototype

```
USD_API bool UsdVariantSet::HasAuthoredVariantSelection(std::string * value=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782882"></a>

## UsdVariantSet::SetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 94 · prototype

```
USD_API bool UsdVariantSet::SetVariantSelection(const std::string & variantName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782883"></a>

## UsdVariantSet::ClearVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 99 · prototype

```
USD_API bool UsdVariantSet::ClearVariantSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-782884"></a>

## UsdVariantSet::BlockVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 105 · prototype

```
USD_API bool UsdVariantSet::BlockVariantSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-782885"></a>

## UsdVariantSet::GetVariantEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 121 · prototype

```
USD_API UsdEditTarget UsdVariantSet::GetVariantEditTarget(const SdfLayerHandle & layer=SdfLayerHandle ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782886"></a>

## UsdVariantSet::GetVariantEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 149 · prototype

```
USD_API std::pair<UsdStagePtr,UsdEditTarget> UsdVariantSet::GetVariantEditContext(const SdfLayerHandle & layer=SdfLayerHandle ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782887"></a>

## UsdVariantSet::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 153 · function

```
UsdPrim const & UsdVariantSet::GetPrim() const
```

Границы Ctags · строки 153–153

```
153 Возвращает _prim
```

<a id="sym-782888"></a>

## UsdVariantSet::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 157 · function

```
std::string const & UsdVariantSet::GetName() const
```

Границы Ctags · строки 157–157

```
157 Возвращает _variantSetName
```

<a id="sym-782889"></a>

## UsdVariantSet::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 162 · function

```
bool UsdVariantSet::IsValid() const
```

AST · строки 162–164

```
163 Возвращает static_cast<bool>(_prim)
```

<a id="sym-782890"></a>

## UsdVariantSet::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 167 · function

```
UsdVariantSet::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–169

```
168 Возвращает IsValid()
```

<a id="sym-782891"></a>

## UsdVariantSet::UsdVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 172 · function

```
UsdVariantSet::UsdVariantSet(const UsdPrim & prim,const std::string & variantSetName)
```

AST · строки 172–177

```
174 Инициализирует — : _prim(prim) , _variantSetName(variantSetName)
176 Пустое тело функции.
```

<a id="sym-782892"></a>

## UsdVariantSet::_CreatePrimSpecForEditing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 179 · prototype

```
SdfPrimSpecHandle UsdVariantSet::_CreatePrimSpecForEditing()
```

Реализация для этой записи пока не установлена.

<a id="sym-782893"></a>

## UsdVariantSet::_AddVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 180 · prototype

```
SdfVariantSetSpecHandle UsdVariantSet::_AddVariantSet(UsdListPosition position)
```

Реализация для этой записи пока не установлена.

<a id="sym-782894"></a>

## UsdVariantSets::AddVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 220 · prototype

```
USD_API UsdVariantSet UsdVariantSets::AddVariantSet(const std::string & variantSetName,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-782895"></a>

## UsdVariantSets::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 229 · prototype

```
USD_API bool UsdVariantSets::GetNames(std::vector<std::string> * names) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782896"></a>

## UsdVariantSets::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 233 · prototype

```
USD_API std::vector<std::string> UsdVariantSets::GetNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782897"></a>

## UsdVariantSets::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 235 · function

```
UsdVariantSet UsdVariantSets::operator [](const std::string & variantSetName) const
```

Возвращает результат GetVariantSet с аргументами variantSetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–237

```
236 Возвращает GetVariantSet(variantSetName)
```

<a id="sym-782898"></a>

## UsdVariantSets::GetVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 243 · prototype

```
USD_API UsdVariantSet UsdVariantSets::GetVariantSet(const std::string & variantSetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782899"></a>

## UsdVariantSets::HasVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 248 · prototype

```
USD_API bool UsdVariantSets::HasVariantSet(const std::string & variantSetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782900"></a>

## UsdVariantSets::GetVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 254 · prototype

```
USD_API std::string UsdVariantSets::GetVariantSelection(const std::string & variantSetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782901"></a>

## UsdVariantSets::SetSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 257 · prototype

```
USD_API bool UsdVariantSets::SetSelection(const std::string & variantSetName,const std::string & variantName)
```

Реализация для этой записи пока не установлена.

<a id="sym-782902"></a>

## UsdVariantSets::GetAllVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 264 · prototype

```
USD_API SdfVariantSelectionMap UsdVariantSets::GetAllVariantSelections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782903"></a>

## UsdVariantSets::UsdVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/variantSets.h, строка 268 · function

```
UsdVariantSets::UsdVariantSets(const UsdPrim & prim)
```

AST · строки 268–272

```
269 Инициализирует — : _prim(prim)
270 Пустое тело функции.
```

<a id="sym-782904"></a>

## UsdGeomBasisCurves::UsdGeomBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 258 · function

```
UsdGeomBasisCurves::UsdGeomBasisCurves(const UsdPrim & prim=UsdPrim ())
```

AST · строки 258–261

```
259 Инициализирует — : UsdGeomCurves(prim)
260 Пустое тело функции.
```

<a id="sym-782905"></a>

## UsdGeomBasisCurves::UsdGeomBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 266 · function

```
UsdGeomBasisCurves::UsdGeomBasisCurves(const UsdSchemaBase & schemaObj)
```

AST · строки 266–269

```
267 Инициализирует — : UsdGeomCurves(schemaObj)
268 Пустое тело функции.
```

<a id="sym-782906"></a>

## UsdGeomBasisCurves::~UsdGeomBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 273 · prototype

```
USDGEOM_API UsdGeomBasisCurves::~UsdGeomBasisCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-782907"></a>

## UsdGeomBasisCurves::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 280 · prototype

```
USDGEOM_API const TfTokenVector & UsdGeomBasisCurves::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-782908"></a>

## UsdGeomBasisCurves::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 293 · prototype

```
USDGEOM_API UsdGeomBasisCurves UsdGeomBasisCurves::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782909"></a>

## UsdGeomBasisCurves::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 319 · prototype

```
USDGEOM_API UsdGeomBasisCurves UsdGeomBasisCurves::Define(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782910"></a>

## UsdGeomBasisCurves::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 326 · prototype

```
USDGEOM_API UsdSchemaKind UsdGeomBasisCurves::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782911"></a>

## UsdGeomBasisCurves::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 332 · prototype

```
USDGEOM_API const TfType & UsdGeomBasisCurves::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782912"></a>

## UsdGeomBasisCurves::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 334 · prototype

```
bool UsdGeomBasisCurves::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-782913"></a>

## UsdGeomBasisCurves::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 338 · prototype

```
USDGEOM_API const TfType & UsdGeomBasisCurves::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782914"></a>

## UsdGeomBasisCurves::GetTypeAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 355 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::GetTypeAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782915"></a>

## UsdGeomBasisCurves::CreateTypeAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 363 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::CreateTypeAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782916"></a>

## UsdGeomBasisCurves::GetBasisAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 382 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::GetBasisAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782917"></a>

## UsdGeomBasisCurves::CreateBasisAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 390 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::CreateBasisAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782918"></a>

## UsdGeomBasisCurves::GetWrapAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 410 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::GetWrapAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782919"></a>

## UsdGeomBasisCurves::CreateWrapAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 418 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBasisCurves::CreateWrapAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782920"></a>

## UsdGeomBasisCurves::ComputeInterpolationForSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 444 · prototype

```
USDGEOM_API TfToken UsdGeomBasisCurves::ComputeInterpolationForSize(size_t n,const UsdTimeCode & timeCode,ComputeInterpolationInfo * info=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782921"></a>

## UsdGeomBasisCurves::ComputeUniformDataSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 453 · prototype

```
USDGEOM_API size_t UsdGeomBasisCurves::ComputeUniformDataSize(const UsdTimeCode & timeCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782922"></a>

## UsdGeomBasisCurves::ComputeVaryingDataSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 460 · prototype

```
USDGEOM_API size_t UsdGeomBasisCurves::ComputeVaryingDataSize(const UsdTimeCode & timeCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782923"></a>

## UsdGeomBasisCurves::ComputeVertexDataSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 467 · prototype

```
USDGEOM_API size_t UsdGeomBasisCurves::ComputeVertexDataSize(const UsdTimeCode & timeCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782924"></a>

## UsdGeomBasisCurves::ComputeSegmentCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/basisCurves.h, строка 472 · prototype

```
USDGEOM_API VtIntArray UsdGeomBasisCurves::ComputeSegmentCounts(const UsdTimeCode & timeCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782925"></a>

## UsdGeomBBoxCache::UsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 91 · prototype

```
USDGEOM_API UsdGeomBBoxCache::UsdGeomBBoxCache(UsdTimeCode time,TfTokenVector includedPurposes,bool useExtentsHint=false,bool ignoreVisibility=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-782926"></a>

## UsdGeomBBoxCache::UsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 96 · prototype

```
USDGEOM_API UsdGeomBBoxCache::UsdGeomBBoxCache(UsdGeomBBoxCache const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-782927"></a>

## UsdGeomBBoxCache::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 100 · prototype

```
USDGEOM_API UsdGeomBBoxCache & UsdGeomBBoxCache::operator =(UsdGeomBBoxCache const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-782928"></a>

## UsdGeomBBoxCache::ComputeWorldBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 112 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeWorldBound(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782929"></a>

## UsdGeomBBoxCache::ComputeWorldBoundWithOverrides

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 126 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeWorldBoundWithOverrides(const UsdPrim & prim,const SdfPathSet & pathsToSkip,const GfMatrix4d & primOverride,const TfHashMap<SdfPath,GfMatrix4d,SdfPath::Hash> & ctmOverrides)
```

Реализация для этой записи пока не установлена.

<a id="sym-782930"></a>

## UsdGeomBBoxCache::ComputeRelativeBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 141 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeRelativeBound(const UsdPrim & prim,const UsdPrim & relativeToAncestorPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782931"></a>

## UsdGeomBBoxCache::ComputeLocalBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 153 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeLocalBound(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782932"></a>

## UsdGeomBBoxCache::ComputeUntransformedBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 166 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeUntransformedBound(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-782933"></a>

## UsdGeomBBoxCache::ComputeUntransformedBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 185 · prototype

```
USDGEOM_API GfBBox3d UsdGeomBBoxCache::ComputeUntransformedBound(const UsdPrim & prim,const SdfPathSet & pathsToSkip,const TfHashMap<SdfPath,GfMatrix4d,SdfPath::Hash> & ctmOverrides)
```

Реализация для этой записи пока не установлена.

<a id="sym-782934"></a>

## UsdGeomBBoxCache::ComputePointInstanceWorldBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 197 · prototype

```
USDGEOM_API bool UsdGeomBBoxCache::ComputePointInstanceWorldBounds(const UsdGeomPointInstancer & instancer,int64_t const * instanceIdBegin,size_t numIds,GfBBox3d * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782935"></a>

## UsdGeomBBoxCache::ComputePointInstanceWorldBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 206 · function

```
GfBBox3d UsdGeomBBoxCache::ComputePointInstanceWorldBound(const UsdGeomPointInstancer & instancer,int64_t instanceId)
```

AST · строки 206–211

```
208 Объявляет — GfBBox3d ret;
209 Вызывает ComputePointInstanceWorldBounds(instancer, &instanceId, 1, &ret)
210 Возвращает ret
```

<a id="sym-782936"></a>

## UsdGeomBBoxCache::ComputePointInstanceRelativeBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 225 · prototype

```
USDGEOM_API bool UsdGeomBBoxCache::ComputePointInstanceRelativeBounds(const UsdGeomPointInstancer & instancer,int64_t const * instanceIdBegin,size_t numIds,const UsdPrim & relativeToAncestorPrim,GfBBox3d * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782937"></a>

## UsdGeomBBoxCache::ComputePointInstanceRelativeBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 235 · function

```
GfBBox3d UsdGeomBBoxCache::ComputePointInstanceRelativeBound(const UsdGeomPointInstancer & instancer,int64_t instanceId,const UsdPrim & relativeToAncestorPrim)
```

AST · строки 235–243

```
239 Объявляет — GfBBox3d ret;
240 Вызывает ComputePointInstanceRelativeBounds( instancer, &instanceId, 1, relativeToAncestorPrim, &ret)
242 Возвращает ret
```

<a id="sym-782938"></a>

## UsdGeomBBoxCache::ComputePointInstanceLocalBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 255 · prototype

```
USDGEOM_API bool UsdGeomBBoxCache::ComputePointInstanceLocalBounds(const UsdGeomPointInstancer & instancer,int64_t const * instanceIdBegin,size_t numIds,GfBBox3d * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782939"></a>

## UsdGeomBBoxCache::ComputePointInstanceLocalBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 263 · function

```
GfBBox3d UsdGeomBBoxCache::ComputePointInstanceLocalBound(const UsdGeomPointInstancer & instancer,int64_t instanceId)
```

AST · строки 263–269

```
266 Объявляет — GfBBox3d ret;
267 Вызывает ComputePointInstanceLocalBounds(instancer, &instanceId, 1, &ret)
268 Возвращает ret
```

<a id="sym-782940"></a>

## UsdGeomBBoxCache::ComputePointInstanceUntransformedBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 284 · prototype

```
USDGEOM_API bool UsdGeomBBoxCache::ComputePointInstanceUntransformedBounds(const UsdGeomPointInstancer & instancer,int64_t const * instanceIdBegin,size_t numIds,GfBBox3d * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782941"></a>

## UsdGeomBBoxCache::ComputePointInstanceUntransformedBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 293 · function

```
GfBBox3d UsdGeomBBoxCache::ComputePointInstanceUntransformedBound(const UsdGeomPointInstancer & instancer,int64_t instanceId)
```

AST · строки 293–300

```
296 Объявляет — GfBBox3d ret;
297 Вызывает ComputePointInstanceUntransformedBounds( instancer, &instanceId, 1, &ret)
299 Возвращает ret
```

<a id="sym-782942"></a>

## UsdGeomBBoxCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 304 · prototype

```
USDGEOM_API void UsdGeomBBoxCache::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-782943"></a>

## UsdGeomBBoxCache::SetIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 315 · prototype

```
USDGEOM_API void UsdGeomBBoxCache::SetIncludedPurposes(const TfTokenVector & includedPurposes)
```

Реализация для этой записи пока не установлена.

<a id="sym-782944"></a>

## UsdGeomBBoxCache::GetIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 318 · function

```
const TfTokenVector & UsdGeomBBoxCache::GetIncludedPurposes()
```

Границы Ctags · строки 318–318

```
318 Возвращает _includedPurposes
```

<a id="sym-782945"></a>

## UsdGeomBBoxCache::GetUseExtentsHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 322 · function

```
bool UsdGeomBBoxCache::GetUseExtentsHint() const
```

AST · строки 322–324

```
323 Возвращает _useExtentsHint
```

<a id="sym-782946"></a>

## UsdGeomBBoxCache::GetIgnoreVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 328 · function

```
bool UsdGeomBBoxCache::GetIgnoreVisibility() const
```

AST · строки 328–330

```
329 Возвращает _ignoreVisibility
```

<a id="sym-782947"></a>

## UsdGeomBBoxCache::SetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 336 · prototype

```
USDGEOM_API void UsdGeomBBoxCache::SetTime(UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-782948"></a>

## UsdGeomBBoxCache::GetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 339 · function

```
UsdTimeCode UsdGeomBBoxCache::GetTime() const
```

AST · строки 339–339

```
339 Возвращает _time
```

<a id="sym-782949"></a>

## UsdGeomBBoxCache::SetBaseTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 349 · function

```
void UsdGeomBBoxCache::SetBaseTime(UsdTimeCode baseTime)
```

Выполняет присваивание _baseTime из baseTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–351

```
350 Записывает в _baseTime значение baseTime
```

<a id="sym-782950"></a>

## UsdGeomBBoxCache::GetBaseTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 355 · function

```
UsdTimeCode UsdGeomBBoxCache::GetBaseTime() const
```

AST · строки 355–357

```
356 Возвращает _baseTime.value_or(GetTime())
```

<a id="sym-782951"></a>

## UsdGeomBBoxCache::ClearBaseTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 361 · function

```
void UsdGeomBBoxCache::ClearBaseTime()
```

Выполняет присваивание _baseTime из std::nullopt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–363

```
362 Записывает в _baseTime значение std::nullopt
```

<a id="sym-782952"></a>

## UsdGeomBBoxCache::HasBaseTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 367 · function

```
bool UsdGeomBBoxCache::HasBaseTime() const
```

AST · строки 367–369

```
368 Возвращает static_cast<bool>(_baseTime)
```

<a id="sym-782953"></a>

## UsdGeomBBoxCache::_PrimContext::_PrimContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 407 · prototype

```
UsdGeomBBoxCache::_PrimContext::_PrimContext()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-782954"></a>

## UsdGeomBBoxCache::_PrimContext::_PrimContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 408 · function

```
UsdGeomBBoxCache::_PrimContext::_PrimContext(const UsdPrim & prim_,const TfToken & purpose=TfToken ())
```

AST · строки 408–410

```
410 Инициализирует — : prim(prim_), instanceInheritablePurpose(purpose)
410 Пустое тело функции.
```

<a id="sym-782955"></a>

## UsdGeomBBoxCache::_PrimContext::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 412 · function

```
bool UsdGeomBBoxCache::_PrimContext::operator ==(const _PrimContext & rhs) const
```

AST · строки 412–415

```
413 Возвращает prim == rhs.prim && instanceInheritablePurpose == rhs.instanceInheritablePurpose
```

<a id="sym-782956"></a>

## UsdGeomBBoxCache::_PrimContext::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 418 · prototype

```
std::string UsdGeomBBoxCache::_PrimContext::ToString() const
```

Комментарий исходника

```
Convenience stringify for debugging.
```

<a id="sym-782957"></a>

## UsdGeomBBoxCache::_ComputeBoundWithOverridesHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 422 · prototype

```
GfBBox3d UsdGeomBBoxCache::_ComputeBoundWithOverridesHelper(const UsdPrim & prim,const SdfPathSet & pathsToSkip,const TransformType & primOverride,const TfHashMap<SdfPath,GfMatrix4d,SdfPath::Hash> & ctmOverrides)
```

Реализация для этой записи пока не установлена.

<a id="sym-782958"></a>

## UsdGeomBBoxCache::_ComputePointInstanceBoundsHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 429 · prototype

```
bool UsdGeomBBoxCache::_ComputePointInstanceBoundsHelper(const UsdGeomPointInstancer & instancer,int64_t const * instanceIdBegin,size_t numIds,GfMatrix4d const & xform,GfBBox3d * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-782959"></a>

## UsdGeomBBoxCache::_ShouldIncludePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 438 · prototype

```
bool UsdGeomBBoxCache::_ShouldIncludePrim(const UsdPrim & prim)
```

Комментарий исходника

```
Returns true if the \p prim should be included during child bounds
accumulation.
```

<a id="sym-782960"></a>

## UsdGeomBBoxCache::_IsVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 443 · prototype

```
bool UsdGeomBBoxCache::_IsVarying(const UsdAttribute & attr)
```

Комментарий исходника

```
True if \p attr or \p query may return different values given different
time queries. Note that a true result implies the attribute may have no
value, a default value or a single time sample value.
```

<a id="sym-782961"></a>

## UsdGeomBBoxCache::_IsVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 444 · prototype

```
bool UsdGeomBBoxCache::_IsVarying(const UsdAttributeQuery & query)
```

Реализация для этой записи пока не установлена.

<a id="sym-782962"></a>

## UsdGeomBBoxCache::_Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 449 · prototype

```
bool UsdGeomBBoxCache::_Resolve(const UsdPrim & prim,_PurposeToBBoxMap * bboxes)
```

Комментарий исходника

```
Populate the local bbox for the requested prim, without the
local-to-world transform or local transform applied. Return true when
bbox volume > 0.
```

<a id="sym-782963"></a>

## UsdGeomBBoxCache::_ResolvePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 456 · prototype

```
void UsdGeomBBoxCache::_ResolvePrim(const _BBoxTask * task,const _PrimContext & prim,const GfMatrix4d & inverseComponentCtm)
```

Комментарий исходника

```
Resolves a single prim. This method must be thread safe. Assumes the
cache entry has been created for \p prim.

\p inverseComponentCtm is used to combine all the child bboxes in
component-relative space.
```

<a id="sym-782964"></a>

## UsdGeomBBoxCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 461 · function

```
UsdGeomBBoxCache::_Entry::_Entry()
```

AST · строки 461–465

```
462 Инициализирует — : isComplete(false) , isVarying(false) , isIncluded(false)
465 Пустое тело функции.
```

<a id="sym-782965"></a>

## UsdGeomBBoxCache::_FindOrCreateEntriesForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 494 · prototype

```
_Entry * UsdGeomBBoxCache::_FindOrCreateEntriesForPrim(const _PrimContext & prim,std::vector<_PrimContext> * prototypePrimContexts)
```

Комментарий исходника

```
Returns the cache entry for the given \p prim if one already exists.
If no entry exists, creates (but does not resolve) entries for
\p prim and all of its descendents. In this case, the prototype prims
whose bounding boxes need to be resolved in order to resolve \p prim
will be returned in \p prototypePrimContexts.
```

<a id="sym-782966"></a>

## UsdGeomBBoxCache::_GetCombinedBBoxForIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 500 · prototype

```
GfBBox3d UsdGeomBBoxCache::_GetCombinedBBoxForIncludedPurposes(const _PurposeToBBoxMap & bboxes)
```

Комментарий исходника

```
Returns the combined bounding box for the currently included set of
purposes given a _PurposeToBBoxMap.
```

<a id="sym-782967"></a>

## UsdGeomBBoxCache::_GetBBoxFromExtentsHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 506 · prototype

```
bool UsdGeomBBoxCache::_GetBBoxFromExtentsHint(const UsdGeomModelAPI & geomModel,const UsdAttributeQuery & extentsHintQuery,_PurposeToBBoxMap * bboxes)
```

Комментарий исходника

```
Populates \p bbox with the bounding box computed from the authored
extents hint. Based on the included purposes, the extents in the
extentsHint attribute are combined together to compute the bounding box.
```

<a id="sym-782968"></a>

## UsdGeomBBoxCache::_ShouldPruneChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 513 · prototype

```
bool UsdGeomBBoxCache::_ShouldPruneChildren(const UsdPrim & prim,_Entry * entry)
```

Комментарий исходника

```
Returns whether the children of the given prim can be pruned
from the traversal to pre-populate entries.
```

<a id="sym-782969"></a>

## UsdGeomBBoxCache::_ComputePurposeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 522 · prototype

```
void UsdGeomBBoxCache::_ComputePurposeInfo(_Entry * entry,const _PrimContext & prim)
```

Комментарий исходника

```
Helper function for computing a prim's purpose info efficiently by
using the parent entry's cached computed purpose info and caching it
its cache entry.
Optionally this can recursively compute and cache the purposes for any
existing parent entries in the cache that haven't had their purposes
computed yet.
```

<a id="sym-782970"></a>

## UsdGeomBBoxCache::_UseExtentsHintForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 525 · prototype

```
bool UsdGeomBBoxCache::_UseExtentsHintForPrim(UsdPrim const & prim) const
```

Комментарий исходника

```
Helper to determine if we should use extents hints for \p prim.
```

<a id="sym-782971"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 529 · function

```
void TfHashAppend(HashState & h,const _PrimContext & key)
```

AST · строки 529–533

```
531 Вызывает h.Append(key.prim)
532 Вызывает h.Append(key.instanceInheritablePurpose)
```

<a id="sym-782972"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 536 · function

```
size_t hash_value(const _PrimContext & key)
```

AST · строки 536–536

```
536 Возвращает TfHash{}(key)
```

<a id="sym-782973"></a>

## UsdGeomBBoxCache::_FindEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 542 · function

```
_Entry * UsdGeomBBoxCache::_FindEntry(const _PrimContext & primContext)
```

Возвращает результат TfMapLookupPtr с аргументами _bboxCache, primContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает TfMapLookupPtr(_bboxCache, primContext)
```

<a id="sym-782974"></a>

## UsdGeomBBoxCache::_InsertEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/bboxCache.h, строка 549 · function

```
_Entry * UsdGeomBBoxCache::_InsertEntry(const _PrimContext & primContext)
```

AST · строки 549–552

```
551 Возвращает &(_bboxCache[primContext])
```

<a id="sym-782975"></a>

## UsdGeomBoundable::UsdGeomBoundable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 77 · function

```
UsdGeomBoundable::UsdGeomBoundable(const UsdPrim & prim=UsdPrim ())
```

AST · строки 77–80

```
78 Инициализирует — : UsdGeomXformable(prim)
79 Пустое тело функции.
```

<a id="sym-782976"></a>

## UsdGeomBoundable::UsdGeomBoundable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 85 · function

```
UsdGeomBoundable::UsdGeomBoundable(const UsdSchemaBase & schemaObj)
```

AST · строки 85–88

```
86 Инициализирует — : UsdGeomXformable(schemaObj)
87 Пустое тело функции.
```

<a id="sym-782977"></a>

## UsdGeomBoundable::~UsdGeomBoundable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 92 · prototype

```
USDGEOM_API UsdGeomBoundable::~UsdGeomBoundable()
```

Реализация для этой записи пока не установлена.

<a id="sym-782978"></a>

## UsdGeomBoundable::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 99 · prototype

```
USDGEOM_API const TfTokenVector & UsdGeomBoundable::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-782979"></a>

## UsdGeomBoundable::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 112 · prototype

```
USDGEOM_API UsdGeomBoundable UsdGeomBoundable::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782980"></a>

## UsdGeomBoundable::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 120 · prototype

```
USDGEOM_API UsdSchemaKind UsdGeomBoundable::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782981"></a>

## UsdGeomBoundable::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 126 · prototype

```
USDGEOM_API const TfType & UsdGeomBoundable::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782982"></a>

## UsdGeomBoundable::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 128 · prototype

```
bool UsdGeomBoundable::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-782983"></a>

## UsdGeomBoundable::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 132 · prototype

```
USDGEOM_API const TfType & UsdGeomBoundable::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782984"></a>

## UsdGeomBoundable::GetExtentAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 161 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBoundable::GetExtentAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782985"></a>

## UsdGeomBoundable::CreateExtentAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 169 · prototype

```
USDGEOM_API UsdAttribute UsdGeomBoundable::CreateExtentAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782986"></a>

## UsdGeomBoundable::ComputeExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 192 · prototype

```
USDGEOM_API bool UsdGeomBoundable::ComputeExtent(const UsdTimeCode & time,VtVec3fArray * extent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-782987"></a>

## UsdGeomBoundable::ComputeExtentFromPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 210 · prototype

```
USDGEOM_API bool UsdGeomBoundable::ComputeExtentFromPlugins(const UsdGeomBoundable & boundable,const UsdTimeCode & time,VtVec3fArray * extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-782988"></a>

## UsdGeomBoundable::ComputeExtentFromPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundable.h, строка 217 · prototype

```
USDGEOM_API bool UsdGeomBoundable::ComputeExtentFromPlugins(const UsdGeomBoundable & boundable,const UsdTimeCode & time,const GfMatrix4d & transform,VtVec3fArray * extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-782989"></a>

## UsdGeomRegisterComputeExtentFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundableComputeExtent.h, строка 74 · function

```
void UsdGeomRegisterComputeExtentFunction(const UsdGeomComputeExtentFunction & fn)
```

AST · строки 74–82

```
77 Операция — static_assert( std::is_base_of<UsdGeomBoundable, PrimType>::value, "Prim type must derive from UsdGeomBoundable");
81 Вызывает UsdGeomRegisterComputeExtentFunction(TfType::Find<PrimType>(), fn)
```

<a id="sym-782990"></a>

## UsdGeomRegisterComputeExtentFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/boundableComputeExtent.h, строка 87 · prototype

```
USDGEOM_API void UsdGeomRegisterComputeExtentFunction(const TfType & boundableType,const UsdGeomComputeExtentFunction & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-782991"></a>

## UsdGeomCamera::UsdGeomCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 141 · function

```
UsdGeomCamera::UsdGeomCamera(const UsdPrim & prim=UsdPrim ())
```

AST · строки 141–144

```
142 Инициализирует — : UsdGeomXformable(prim)
143 Пустое тело функции.
```

<a id="sym-782992"></a>

## UsdGeomCamera::UsdGeomCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 149 · function

```
UsdGeomCamera::UsdGeomCamera(const UsdSchemaBase & schemaObj)
```

AST · строки 149–152

```
150 Инициализирует — : UsdGeomXformable(schemaObj)
151 Пустое тело функции.
```

<a id="sym-782993"></a>

## UsdGeomCamera::~UsdGeomCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 156 · prototype

```
USDGEOM_API UsdGeomCamera::~UsdGeomCamera()
```

Реализация для этой записи пока не установлена.

<a id="sym-782994"></a>

## UsdGeomCamera::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 163 · prototype

```
USDGEOM_API const TfTokenVector & UsdGeomCamera::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-782995"></a>

## UsdGeomCamera::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 176 · prototype

```
USDGEOM_API UsdGeomCamera UsdGeomCamera::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782996"></a>

## UsdGeomCamera::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 202 · prototype

```
USDGEOM_API UsdGeomCamera UsdGeomCamera::Define(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-782997"></a>

## UsdGeomCamera::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 209 · prototype

```
USDGEOM_API UsdSchemaKind UsdGeomCamera::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-782998"></a>

## UsdGeomCamera::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 215 · prototype

```
USDGEOM_API const TfType & UsdGeomCamera::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-782999"></a>

## UsdGeomCamera::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 217 · prototype

```
bool UsdGeomCamera::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-783000"></a>

## UsdGeomCamera::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usdGeom/camera.h, строка 221 · prototype

```
USDGEOM_API const TfType & UsdGeomCamera::_GetTfType() const
```

Реализация для этой записи пока не установлена.

