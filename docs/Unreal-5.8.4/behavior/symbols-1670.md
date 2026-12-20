# Записи 1669001–1670000

[По модулям](README.md) · [Предыдущий том](symbols-1669.md) · [Следующий том](symbols-1671.md)

<a id="sym-1669001"></a>

## boost::icl::is_reverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 69 · prototype

```
boost::icl::is_reverse::BOOST_STATIC_CONSTANT(bool,value=is_reverse<BaseIteratorT>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669002"></a>

## boost::icl::segment_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 148 · function

```
domain_type boost::icl::segment_adapter::first(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает leaper->first()
```

<a id="sym-1669003"></a>

## boost::icl::segment_adapter::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 149 · function

```
domain_type boost::icl::segment_adapter::last(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает leaper->last()
```

<a id="sym-1669004"></a>

## boost::icl::segment_adapter::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 150 · function

```
domain_difference_type boost::icl::segment_adapter::length(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает leaper->length()
```

<a id="sym-1669005"></a>

## boost::icl::segment_adapter::transient_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 152 · function

```
transit_type boost::icl::segment_adapter::transient_element(domain_type & inter_pos,const SegmentIteratorT & leaper,const domain_difference_type & sneaker)
```

AST · строки 152–158

```
155 Записывает в inter_pos значение is_reverse<SegmentIteratorT>::value ? leaper->last() - sneaker : leaper->first() + sneaker
157 Возвращает inter_pos
```

<a id="sym-1669006"></a>

## boost::icl::segment_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 174 · function

```
domain_type boost::icl::segment_adapter::first(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает leaper->first.first()
```

<a id="sym-1669007"></a>

## boost::icl::segment_adapter::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 175 · function

```
domain_type boost::icl::segment_adapter::last(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first.last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает leaper->first.last()
```

<a id="sym-1669008"></a>

## boost::icl::segment_adapter::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 176 · function

```
domain_difference_type boost::icl::segment_adapter::length(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает leaper->first.length()
```

<a id="sym-1669009"></a>

## boost::icl::segment_adapter::transient_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 178 · function

```
transit_type boost::icl::segment_adapter::transient_element(domain_type & inter_pos,const SegmentIteratorT & leaper,const domain_difference_type & sneaker)
```

AST · строки 178–184

```
181 Записывает в inter_pos значение is_reverse<SegmentIteratorT>::value ? leaper->first.last() - sneaker : leaper->first.first() + sneaker
183 Возвращает transit_type(inter_pos, leaper->second)
```

<a id="sym-1669010"></a>

## boost::icl::segment_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 202 · function

```
domain_type boost::icl::segment_adapter::first(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает leaper->first()
```

<a id="sym-1669011"></a>

## boost::icl::segment_adapter::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 203 · function

```
domain_type boost::icl::segment_adapter::last(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает leaper->last()
```

<a id="sym-1669012"></a>

## boost::icl::segment_adapter::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 204 · function

```
domain_difference_type boost::icl::segment_adapter::length(const SegmentIteratorT & leaper)
```

Возвращает результат icl::length с аргументами *leaper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает icl::length(*leaper)
```

<a id="sym-1669013"></a>

## boost::icl::segment_adapter::transient_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 206 · function

```
transit_type boost::icl::segment_adapter::transient_element(domain_type & inter_pos,const SegmentIteratorT & leaper,const domain_difference_type & sneaker)
```

AST · строки 206–212

```
209 Записывает в inter_pos значение is_reverse<SegmentIteratorT>::value ? icl::last(*leaper) - sneaker : icl::first(*leaper) + sneaker
211 Возвращает inter_pos
```

<a id="sym-1669014"></a>

## boost::icl::segment_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 227 · function

```
domain_type boost::icl::segment_adapter::first(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает leaper->first.first()
```

<a id="sym-1669015"></a>

## boost::icl::segment_adapter::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 228 · function

```
domain_type boost::icl::segment_adapter::last(const SegmentIteratorT & leaper)
```

Возвращает результат leaper->first.last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает leaper->first.last()
```

<a id="sym-1669016"></a>

## boost::icl::segment_adapter::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 229 · function

```
domain_difference_type boost::icl::segment_adapter::length(const SegmentIteratorT & leaper)
```

Возвращает результат icl::length с аргументами leaper->first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает icl::length(leaper->first)
```

<a id="sym-1669017"></a>

## boost::icl::segment_adapter::transient_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 231 · function

```
transit_type boost::icl::segment_adapter::transient_element(domain_type & inter_pos,const SegmentIteratorT & leaper,const domain_difference_type & sneaker)
```

AST · строки 231–237

```
234 Записывает в inter_pos значение is_reverse<SegmentIteratorT>::value ? icl::last(leaper->first) - sneaker : icl::first(leaper->first) + sneaker
236 Возвращает transit_type(inter_pos, leaper->second)
```

<a id="sym-1669018"></a>

## boost::icl::element_iterator::element_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 270 · function

```
boost::icl::element_iterator::element_iterator()
```

AST · строки 270–272

```
271 Инициализирует — : _saltator(identity_element<segment_iterator>::value()) , _reptator(identity_element<domain_difference_type>::value())
272 Пустое тело функции.
```

<a id="sym-1669019"></a>

## boost::icl::element_iterator::element_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 274 · function

```
boost::icl::element_iterator::element_iterator(segment_iterator jumper)
```

AST · строки 274–275

```
275 Инициализирует — : _saltator(jumper), _reptator(identity_element<domain_difference_type>::value())
275 Пустое тело функции.
```

<a id="sym-1669020"></a>

## boost::icl::element_iterator::element_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 278 · function

```
boost::icl::element_iterator::element_iterator(element_iterator<SaltatorT> const & other,typename enable_if<boost::is_convertible<SaltatorT *,SegmentIteratorT * >,enabler>::type=enabler ())
```

AST · строки 278–281

```
281 Инициализирует — : _saltator(other._saltator), _reptator(other._reptator)
281 Пустое тело функции.
```

<a id="sym-1669021"></a>

## boost::icl::element_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 288 · function

```
bool boost::icl::element_iterator::equal(element_iterator<SaltatorT> const & other) const
```

AST · строки 288–292

```
290 Возвращает this->_saltator == other._saltator && this->_reptator == other._reptator
```

<a id="sym-1669022"></a>

## boost::icl::element_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 294 · function

```
void boost::icl::element_iterator::increment()
```

AST · строки 294–303

```
296 Если (_reptator < icl::pred(adapt::length(_saltator)))
297   Операция — ++_reptator
298 Иначе
300   Операция — ++_saltator
301   Записывает в _reptator значение identity_element<domain_difference_type>::value()
```

<a id="sym-1669023"></a>

## boost::icl::element_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 305 · function

```
void boost::icl::element_iterator::decrement()
```

AST · строки 305–315

```
307 Если (identity_element<domain_difference_type>::value() < _reptator)
308   Операция — --_reptator
309 Иначе
311   Операция — --_saltator
312   Записывает в _reptator значение adapt::length(_saltator)
313   Операция — --_reptator
```

<a id="sym-1669024"></a>

## boost::icl::element_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 317 · function

```
value_type boost::icl::element_iterator::dereference() const
```

Возвращает результат adapt::transient_element с аргументами _inter_pos, _saltator, _reptator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает adapt::transient_element(_inter_pos, _saltator, _reptator)
```

<a id="sym-1669025"></a>

## boost::icl::exclusive_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/exclusive_less_than.hpp, строка 21 · function

```
bool boost::icl::exclusive_less_than::operator ()(const IntervalT & left,const IntervalT & right) const
```

Возвращает результат icl::non_empty::exclusive_less с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает icl::non_empty::exclusive_less(left, right)
```

<a id="sym-1669026"></a>

## boost::icl::Interval_Map::is_joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 32 · function

```
bool boost::icl::Interval_Map::is_joinable(const IntervalMapT & container,typename IntervalMapT::const_iterator first,typename IntervalMapT::const_iterator past)
```

AST · строки 32–54

```
36 Если (first == container.end())
37   Возвращает true
39 Объявляет — typename IntervalMapT::const_iterator it_ = first, next_ = first;
40 Операция — ++next_
42 Объявляет — const typename IntervalMapT::codomain_type& co_value = icl::co_value<IntervalMapT>(first);
44 Цикл с условием — while(it_ != past)
46   Если (icl::co_value<IntervalMapT>(next_) != co_value)
47     Возвращает false
48   Если (!icl::touches(key_value<IntervalMapT>(it_++), key_value<IntervalMapT>(next_++)))
50     Возвращает false
53 Возвращает true
```

<a id="sym-1669027"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 63 · function

```
enable_if<mpl::not_<is_total<IntervalMapT>>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT & container,const typename IntervalMapT::domain_type & key)
```

AST · строки 63–67

```
66 Возвращает container.find(key) != container.end()
```

<a id="sym-1669028"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 71 · function

```
enable_if<is_total<IntervalMapT>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT &,const typename IntervalMapT::domain_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–75

```
74 Возвращает true
```

<a id="sym-1669029"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 80 · function

```
enable_if<mpl::not_<is_total<IntervalMapT>>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT & container,const typename IntervalMapT::interval_type & sub_interval)
```

AST · строки 80–96

```
83 Операция — typedef typename IntervalMapT::const_iterator const_iterator;
84 Если (icl::is_empty(sub_interval))
85   Возвращает true
87 Объявляет — std::pair<const_iterator, const_iterator> exterior = container.equal_range(sub_interval);
88 Если (exterior.first == exterior.second)
89   Возвращает false
91 Объявляет — const_iterator last_overlap = prior(exterior.second);
93 Возвращает icl::contains(hull(exterior.first->first, last_overlap->first), sub_interval) && Interval_Set::is_joinable(container, exterior.first, last_overlap)
```

<a id="sym-1669030"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 100 · function

```
enable_if<is_total<IntervalMapT>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT &,const typename IntervalMapT::interval_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–104

```
103 Возвращает true
```

<a id="sym-1669031"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 110 · function

```
enable_if<mpl::and_<mpl::not_<is_total<IntervalMapT>>,is_interval_set<IntervalSetT>>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT & super_map,const IntervalSetT & sub_set)
```

Возвращает результат Interval_Set::within с аргументами sub_set, super_map. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Interval_Set::within(sub_set, super_map)
```

<a id="sym-1669032"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 118 · function

```
enable_if<mpl::and_<is_total<IntervalMapT>,is_interval_set<IntervalSetT>>,bool>::type boost::icl::Interval_Map::contains(const IntervalMapT &,const IntervalSetT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-1669033"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 129 · function

```
bool boost::icl::Interval_Map::contains(const IntervalMapT & container,const typename IntervalMapT::element_type & key_value_pair)
```

AST · строки 129–134

```
132 Объявляет — typename IntervalMapT::const_iterator it_ = container.find(key_value_pair.key);
133 Возвращает it_ != container.end() && (*it_).second == key_value_pair.data
```

<a id="sym-1669034"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 137 · function

```
bool boost::icl::Interval_Map::contains(const IntervalMapT & container,const typename IntervalMapT::segment_type sub_segment)
```

AST · строки 137–157

```
140 Операция — typedef typename IntervalMapT::const_iterator const_iterator;
141 Объявляет — typename IntervalMapT::interval_type sub_interval = sub_segment.first;
142 Если (icl::is_empty(sub_interval))
143   Возвращает true
145 Объявляет — std::pair<const_iterator, const_iterator> exterior = container.equal_range(sub_interval);
146 Если (exterior.first == exterior.second)
147   Возвращает false
149 Объявляет — const_iterator last_overlap = prior(exterior.second);
151 Если (!(sub_segment.second == exterior.first->second) )
152   Возвращает false
154 Возвращает icl::contains(hull(exterior.first->first, last_overlap->first), sub_interval) && Interval_Map::is_joinable(container, exterior.first, last_overlap)
```

<a id="sym-1669035"></a>

## boost::icl::Interval_Map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_map_algo.hpp, строка 161 · function

```
bool boost::icl::Interval_Map::contains(const IntervalMapT & super,const IntervalMapT & sub)
```

Возвращает результат Interval_Set::within с аргументами sub, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Interval_Set::within(sub, super)
```

<a id="sym-1669036"></a>

## boost::icl::segmental::atomize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 24 · function

```
void boost::icl::segmental::atomize(ElementContainerT & result,const IntervalContainerT & src)
```

AST · строки 24–34

```
26 Вложенное определение — ICL_const_FORALL(typename IntervalContainerT, itv_, src)
```

<a id="sym-1669037"></a>

## boost::icl::segmental::cluster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 37 · function

```
void boost::icl::segmental::cluster(IntervalContainerT & result,const ElementContainerT & src)
```

AST · строки 37–49

```
39 Операция — typedef typename IntervalContainerT::key_type key_type;
40 Вложенное определение — ICL_const_FORALL(typename ElementContainerT, element_, src)
```

<a id="sym-1669038"></a>

## boost::icl::segmental::atomizer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 54 · function

```
void boost::icl::segmental::atomizer::operator ()(AtomizedType & atomized,const ClusteredType & clustered)
```

Передаёт управление segmental::atomize с аргументами atomized, clustered. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает segmental::atomize(atomized, clustered)
```

<a id="sym-1669039"></a>

## boost::icl::segmental::clusterer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 63 · function

```
void boost::icl::segmental::clusterer::operator ()(ClusteredType & clustered,const AtomizedType & atomized)
```

Передаёт управление segmental::cluster с аргументами clustered, atomized. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает segmental::cluster(clustered, atomized)
```

<a id="sym-1669040"></a>

## boost::icl::segmental::joiner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 72 · function

```
void boost::icl::segmental::joiner::operator ()(JointType & joint,SplitType & split)
```

AST с фрагментами · строки 72–77

```
74 Вызывает icl::join(split)
75 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename SplitType, split_, split)
76 Вызывает joint.insert(*split_)
```

<a id="sym-1669041"></a>

## boost::icl::segmental::identity_absorber::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 83 · function

```
void boost::icl::segmental::identity_absorber::operator ()(AbsorberType & absorber,EnricherType & enricher)
```

AST с фрагментами · строки 83–88

```
85 Вызывает icl::absorb_identities(enricher)
86 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename EnricherType, enricher_, enricher)
87 Вызывает absorber.insert(*enricher_)
```

<a id="sym-1669042"></a>

## boost::icl::binary_template_to_string::atomizer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 95 · function

```
std::string boost::icl::binary_template_to_string::atomizer::apply()
```

AST · строки 95–95

```
95 Возвращает "@"
```

<a id="sym-1669043"></a>

## boost::icl::binary_template_to_string::clusterer::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 97 · function

```
std::string boost::icl::binary_template_to_string::clusterer::apply()
```

AST · строки 97–97

```
97 Возвращает "&"
```

<a id="sym-1669044"></a>

## boost::icl::binary_template_to_string::joiner::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 99 · function

```
std::string boost::icl::binary_template_to_string::joiner::apply()
```

AST · строки 99–99

```
99 Возвращает "j"
```

<a id="sym-1669045"></a>

## boost::icl::binary_template_to_string::identity_absorber::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_morphism.hpp, строка 101 · function

```
std::string boost::icl::binary_template_to_string::identity_absorber::apply()
```

AST · строки 101–101

```
101 Возвращает "a0"
```

<a id="sym-1669046"></a>

## boost::icl::Interval_Set::is_element_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 36 · function

```
bool boost::icl::Interval_Set::is_element_equal(const LeftT & left,const RightT & right)
```

AST · строки 36–44

```
38 Возвращает subset_compare ( left, right, left.begin(), left.end(), right.begin(), right.end() ) == inclusion::equal
```

<a id="sym-1669047"></a>

## boost::icl::Interval_Set::is_element_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 47 · function

```
bool boost::icl::Interval_Set::is_element_less(const LeftT & left,const RightT & right)
```

AST · строки 47–55

```
49 Возвращает element_compare ( left, right, left.begin(), left.end(), right.begin(), right.end() ) == comparison::less
```

<a id="sym-1669048"></a>

## boost::icl::Interval_Set::is_element_greater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 58 · function

```
bool boost::icl::Interval_Set::is_element_greater(const LeftT & left,const RightT & right)
```

AST · строки 58–66

```
60 Возвращает element_compare ( left, right, left.begin(), left.end(), right.begin(), right.end() ) == comparison::greater
```

<a id="sym-1669049"></a>

## boost::icl::Interval_Set::is_joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 73 · function

```
bool boost::icl::Interval_Set::is_joinable(const IntervalContainerT & container,typename IntervalContainerT::const_iterator first,typename IntervalContainerT::const_iterator past)
```

AST · строки 73–89

```
77 Если (first == container.end())
78   Возвращает true
80 Объявляет — typename IntervalContainerT::const_iterator it_ = first, next_ = first;
81 Операция — ++next_
83 Цикл с условием — while(next_ != container.end() && it_ != past)
84   Если (!icl::touches(key_value<IntervalContainerT>(it_++), key_value<IntervalContainerT>(next_++)))
86     Возвращает false
88 Возвращает true
```

<a id="sym-1669050"></a>

## boost::icl::Interval_Set::is_inclusion_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 93 · function

```
bool boost::icl::Interval_Set::is_inclusion_equal(const LeftT & left,const RightT & right)
```

AST · строки 93–101

```
95 Возвращает subset_compare ( left, right, left.begin(), left.end(), right.begin(), right.end() ) == inclusion::equal
```

<a id="sym-1669051"></a>

## boost::icl::Interval_Set::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 107 · function

```
enable_if<mpl::and_<is_concept_combinable<is_interval_set,is_interval_map,LeftT,RightT>,is_total<RightT>>,bool>::type boost::icl::Interval_Set::within(const LeftT &,const RightT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–110

```
109 Возвращает true
```

<a id="sym-1669052"></a>

## boost::icl::Interval_Set::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 116 · function

```
boost::icl::Interval_Set::within(const LeftT & sub,const RightT & super)
```

AST · строки 116–126

```
118 Объявляет — int result = subset_compare ( sub, super, sub.begin(), sub.end(), super.begin(), super.end() );
125 Возвращает result == inclusion::subset || result == inclusion::equal
```

<a id="sym-1669053"></a>

## boost::icl::Interval_Set::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 132 · function

```
enable_if<is_concept_combinable<is_interval_map,is_interval_map,LeftT,RightT>,bool>::type boost::icl::Interval_Set::within(const LeftT & sub,const RightT & super)
```

AST · строки 132–142

```
134 Объявляет — int result = subset_compare ( sub, super, sub.begin(), sub.end(), super.begin(), super.end() );
141 Возвращает result == inclusion::subset || result == inclusion::equal
```

<a id="sym-1669054"></a>

## boost::icl::Interval_Set::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 147 · function

```
enable_if<is_concept_combinable<is_interval_set,is_interval_set,LeftT,RightT>,bool>::type boost::icl::Interval_Set::within(const LeftT & sub,const RightT & super)
```

AST · строки 147–157

```
149 Объявляет — int result = subset_compare ( sub, super, sub.begin(), sub.end(), super.begin(), super.end() );
156 Возвращает result == inclusion::subset || result == inclusion::equal
```

<a id="sym-1669055"></a>

## boost::icl::Interval_Set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 165 · function

```
enable_if<mpl::and_<is_concept_combinable<is_interval_map,is_interval_set,LeftT,RightT>,is_total<LeftT>>,bool>::type boost::icl::Interval_Set::contains(const LeftT &,const RightT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–168

```
167 Возвращает true
```

<a id="sym-1669056"></a>

## boost::icl::Interval_Set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 174 · function

```
boost::icl::Interval_Set::contains(const LeftT & super,const RightT & sub)
```

AST · строки 174–184

```
176 Объявляет — int result = subset_compare ( super, sub, super.begin(), super.end(), sub.begin(), sub.end() );
183 Возвращает result == inclusion::superset || result == inclusion::equal
```

<a id="sym-1669057"></a>

## boost::icl::Interval_Set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 189 · function

```
enable_if<is_concept_combinable<is_interval_set,is_interval_set,LeftT,RightT>,bool>::type boost::icl::Interval_Set::contains(const LeftT & super,const RightT & sub)
```

AST · строки 189–199

```
191 Объявляет — int result = subset_compare ( super, sub, super.begin(), super.end(), sub.begin(), sub.end() );
198 Возвращает result == inclusion::superset || result == inclusion::equal
```

<a id="sym-1669058"></a>

## boost::icl::Interval_Set::is_dense

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 202 · function

```
bool boost::icl::Interval_Set::is_dense(const IntervalContainerT & container,typename IntervalContainerT::const_iterator first,typename IntervalContainerT::const_iterator past)
```

AST · строки 202–218

```
206 Если (first == container.end())
207   Возвращает true
209 Объявляет — typename IntervalContainerT::const_iterator it_ = first, next_ = first;
210 Операция — ++next_
212 Цикл с условием — while(next_ != container.end() && it_ != past)
213   Если (!icl::touches(key_value<IntervalContainerT>(it_++), key_value<IntervalContainerT>(next_++)))
215     Возвращает false
217 Возвращает true
```

<a id="sym-1669059"></a>

## boost::icl::segmental::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 226 · function

```
bool boost::icl::segmental::joinable(const Type & _Type,typename Type::iterator & some,typename Type::iterator & next)
```

AST · строки 226–231

```
229 Возвращает touches(key_value<Type>(some), key_value<Type>(next)) && co_equal(some, next, &_Type, &_Type)
```

<a id="sym-1669060"></a>

## boost::icl::segmental::join_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 234 · function

```
void boost::icl::segmental::join_nodes(Type & object,typename Type::iterator & left_,typename Type::iterator & right_)
```

AST · строки 234–242

```
237 Операция — typedef typename Type::interval_type interval_type;
238 Объявляет — interval_type right_interval = key_value<Type>(right_);
239 Вызывает object.erase(right_)
240 Записывает в const_cast<interval_type&>(key_value<Type>(left_)) значение hull(key_value<Type>(left_), right_interval)
```

<a id="sym-1669061"></a>

## boost::icl::segmental::join_on_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 246 · function

```
Type::iterator boost::icl::segmental::join_on_left(Type & object,typename Type::iterator & left_,typename Type::iterator & right_)
```

AST · строки 246–256

```
251 Вызывает BOOST_ASSERT(exclusive_less(key_value<Type>(left_), key_value<Type>(right_)))
252 Вызывает BOOST_ASSERT(joinable(object, left_, right_))
254 Вызывает join_nodes(object, left_, right_)
255 Возвращает left_
```

<a id="sym-1669062"></a>

## boost::icl::segmental::join_on_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 260 · function

```
Type::iterator boost::icl::segmental::join_on_right(Type & object,typename Type::iterator & left_,typename Type::iterator & right_)
```

AST · строки 260–271

```
265 Вызывает BOOST_ASSERT(exclusive_less(key_value<Type>(left_), key_value<Type>(right_)))
266 Вызывает BOOST_ASSERT(joinable(object, left_, right_))
268 Вызывает join_nodes(object, left_, right_)
269 Записывает в right_ значение left_
270 Возвращает right_
```

<a id="sym-1669063"></a>

## boost::icl::segmental::join_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 274 · function

```
Type::iterator boost::icl::segmental::join_left(Type & object,typename Type::iterator & it_)
```

AST · строки 274–287

```
276 Операция — typedef typename Type::iterator iterator;
278 Если (it_ == object.begin())
279   Возвращает it_
282 Объявляет — iterator pred_ = it_;
283 Если (joinable(object, --pred_, it_))
284   Возвращает join_on_right(object, pred_, it_)
286 Возвращает it_
```

<a id="sym-1669064"></a>

## boost::icl::segmental::join_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 290 · function

```
Type::iterator boost::icl::segmental::join_right(Type & object,typename Type::iterator & it_)
```

AST · строки 290–304

```
292 Операция — typedef typename Type::iterator iterator;
294 Если (it_ == object.end())
295   Возвращает it_
298 Объявляет — iterator succ_ = it_;
300 Если (++succ_ != object.end() && joinable(object, it_, succ_))
301   Возвращает join_on_left(object, it_, succ_)
303 Возвращает it_
```

<a id="sym-1669065"></a>

## boost::icl::segmental::join_neighbours

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 307 · function

```
Type::iterator boost::icl::segmental::join_neighbours(Type & object,typename Type::iterator & it_)
```

AST · строки 307–311

```
309 Вызывает join_left (object, it_)
310 Возвращает join_right(object, it_)
```

<a id="sym-1669066"></a>

## boost::icl::segmental::join_under

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 315 · function

```
Type::iterator boost::icl::segmental::join_under(Type & object,const typename Type::value_type & addend)
```

AST · строки 315–337

```
318 Операция — typedef typename Type::iterator iterator;
319 Операция — typedef typename Type::interval_type interval_type;
320 Операция — typedef typename Type::value_type value_type;
322 Объявляет — std::pair<iterator,iterator> overlap = object.equal_range(addend);
323 Объявляет — iterator first_ = overlap.first, end_ = overlap.second, last_ = end_;
325 Операция — --last_
327 Объявляет — iterator second_= first_;
327 Операция — ++second_
329 Объявляет — interval_type left_resid = right_subtract(key_value<Type>(first_), addend);
330 Объявляет — interval_type right_resid = left_subtract(key_value<Type>(last_) , addend);
332 Вызывает object.erase(second_, end_)
334 Записывает в const_cast<value_type&>(key_value<Type>(first_)) значение hull(hull(left_resid, addend), right_resid)
336 Возвращает first_
```

<a id="sym-1669067"></a>

## boost::icl::segmental::join_under

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 341 · function

```
Type::iterator boost::icl::segmental::join_under(Type & object,const typename Type::value_type & addend,typename Type::iterator last_)
```

AST · строки 341–361

```
345 Операция — typedef typename Type::iterator iterator;
346 Операция — typedef typename Type::interval_type interval_type;
347 Операция — typedef typename Type::value_type value_type;
349 Объявляет — iterator first_ = object.lower_bound(addend);
351 Объявляет — iterator second_= boost::next(first_), end_ = boost::next(last_);
353 Объявляет — interval_type left_resid = right_subtract(key_value<Type>(first_), addend);
354 Объявляет — interval_type right_resid = left_subtract(key_value<Type>(last_) , addend);
356 Вызывает object.erase(second_, end_)
358 Записывает в const_cast<value_type&>(key_value<Type>(first_)) значение hull(hull(left_resid, addend), right_resid)
360 Возвращает first_
```

<a id="sym-1669068"></a>

## boost::icl::Interval_Set::on_style::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 379 · function

```
iterator boost::icl::Interval_Set::on_style::handle_inserted(Type & object,iterator inserted_)
```

Возвращает результат join_neighbours с аргументами object, inserted_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–380

```
380 Возвращает join_neighbours(object, inserted_)
```

<a id="sym-1669069"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 382 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend,iterator last_)
```

AST · строки 382–387

```
385 Объявляет — iterator joined_ = join_under(object, addend, last_);
386 Возвращает join_neighbours(object, joined_)
```

<a id="sym-1669070"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 389 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend)
```

AST · строки 389–394

```
392 Объявляет — iterator joined_ = join_under(object, addend);
393 Возвращает join_neighbours(object, joined_)
```

<a id="sym-1669071"></a>

## boost::icl::Interval_Set::on_style::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 404 · function

```
iterator boost::icl::Interval_Set::on_style::handle_inserted(Type &,iterator inserted_)
```

AST · строки 404–405

```
405 Возвращает inserted_
```

<a id="sym-1669072"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 407 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend,iterator last_)
```

Возвращает результат join_under с аргументами object, addend, last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–411

```
410 Возвращает join_under(object, addend, last_)
```

<a id="sym-1669073"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 413 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend)
```

Возвращает результат join_under с аргументами object, addend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–417

```
416 Возвращает join_under(object, addend)
```

<a id="sym-1669074"></a>

## boost::icl::Interval_Set::on_style::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 427 · function

```
iterator boost::icl::Interval_Set::on_style::handle_inserted(Type &,iterator inserted_)
```

AST · строки 427–428

```
428 Возвращает inserted_
```

<a id="sym-1669075"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 430 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend,iterator last_)
```

AST · строки 430–443

```
433 Объявляет — iterator first_ = object.lower_bound(addend);
436 Объявляет — iterator it_ = first_;
437 Объявляет — interval_type rest_interval = addend;
439 Вызывает add_front(object, rest_interval, it_)
440 Вызывает add_main (object, rest_interval, it_, last_)
441 Вызывает add_rear (object, rest_interval, it_)
442 Возвращает it_
```

<a id="sym-1669076"></a>

## boost::icl::Interval_Set::on_style::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 445 · function

```
iterator boost::icl::Interval_Set::on_style::add_over(Type & object,const interval_type & addend)
```

AST · строки 445–461

```
448 Объявляет — std::pair<iterator,iterator> overlap = object.equal_range(addend);
449 Объявляет — iterator first_ = overlap.first, end_ = overlap.second, last_ = end_;
451 Операция — --last_
453 Объявляет — iterator it_ = first_;
454 Объявляет — interval_type rest_interval = addend;
456 Вызывает add_front(object, rest_interval, it_)
457 Вызывает add_main (object, rest_interval, it_, last_)
458 Вызывает add_rear (object, rest_interval, it_)
460 Возвращает it_
```

<a id="sym-1669077"></a>

## boost::icl::Interval_Set::add_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 466 · function

```
void boost::icl::Interval_Set::add_front(Type & object,const typename Type::interval_type & inter_val,typename Type::iterator & first_)
```

AST · строки 466–491

```
469 Операция — typedef typename Type::interval_type interval_type;
470 Операция — typedef typename Type::iterator iterator;
476 Объявляет — interval_type left_resid = right_subtract(key_value<Type>(first_), inter_val);
478 Если (!icl::is_empty(left_resid))
481   Объявляет — iterator prior_ = cyclic_prior(object, first_);
482   Записывает в const_cast<interval_type&>(key_value<Type>(first_)) значение left_subtract(key_value<Type>(first_), left_resid)
485   Вызывает object._insert(prior_, icl::make_value<Type>(left_resid, co_value<Type>(first_)))
```

<a id="sym-1669078"></a>

## boost::icl::Interval_Set::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 495 · function

```
void boost::icl::Interval_Set::add_segment(Type & object,const typename Type::interval_type & inter_val,typename Type::iterator & it_)
```

AST · строки 495–508

```
498 Операция — typedef typename Type::interval_type interval_type;
499 Объявляет — interval_type lead_gap = right_subtract(inter_val, *it_);
500 Если (!icl::is_empty(lead_gap))
503   Вызывает object._insert(prior(it_), lead_gap)
507 Операция — ++it_
```

<a id="sym-1669079"></a>

## boost::icl::Interval_Set::add_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 512 · function

```
void boost::icl::Interval_Set::add_main(Type & object,typename Type::interval_type & rest_interval,typename Type::iterator & it_,const typename Type::iterator & last_)
```

AST · строки 512–525

```
516 Операция — typedef typename Type::interval_type interval_type;
517 Объявляет — interval_type cur_interval;
518 Цикл с условием — while(it_ != last_)
520   Записывает в cur_interval значение *it_
521   Вызывает add_segment(object, rest_interval, it_)
523   Записывает в rest_interval значение left_subtract(rest_interval, cur_interval)
```

<a id="sym-1669080"></a>

## boost::icl::Interval_Set::add_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 529 · function

```
void boost::icl::Interval_Set::add_rear(Type & object,const typename Type::interval_type & inter_val,typename Type::iterator & it_)
```

AST · строки 529–562

```
532 Операция — typedef typename Type::interval_type interval_type;
533 Операция — typedef typename Type::iterator iterator;
535 Объявляет — iterator prior_ = cyclic_prior(object, it_);
536 Объявляет — interval_type cur_itv = *it_;
538 Объявляет — interval_type lead_gap = right_subtract(inter_val, cur_itv);
539 Если (!icl::is_empty(lead_gap))
542   Вызывает object._insert(prior_, lead_gap)
544 Объявляет — interval_type end_gap = left_subtract(inter_val, cur_itv);
545 Если (!icl::is_empty(end_gap))
548   Записывает в it_ значение object._insert(it_, end_gap)
549 Иначе
552   Объявляет — interval_type right_resid = left_subtract(cur_itv, inter_val);
554   Если (!icl::is_empty(right_resid))
558     Записывает в const_cast<interval_type&>(*it_) значение right_subtract(*it_, right_resid)
559     Записывает в it_ значение object._insert(it_, right_resid)
```

<a id="sym-1669081"></a>

## boost::icl::Interval_Set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 570 · function

```
Type::iterator boost::icl::Interval_Set::add(Type & object,const typename Type::value_type & addend)
```

AST · строки 570–585

```
573 Операция — typedef typename Type::iterator iterator;
574 Операция — typedef typename on_style<Type, Type::fineness>::type on_style_;
576 Если (icl::is_empty(addend))
577   Возвращает object.end()
579 Объявляет — std::pair<iterator,bool> insertion = object._insert(addend);
581 Если (insertion.second)
582   Возвращает on_style_::handle_inserted(object, insertion.first)
583 Иначе
584   Возвращает on_style_::add_over(object, addend, insertion.first)
```

<a id="sym-1669082"></a>

## boost::icl::Interval_Set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 590 · function

```
Type::iterator boost::icl::Interval_Set::add(Type & object,typename Type::iterator prior_,const typename Type::value_type & addend)
```

AST · строки 590–606

```
594 Операция — typedef typename Type::iterator iterator;
595 Операция — typedef typename on_style<Type, Type::fineness>::type on_style_;
597 Если (icl::is_empty(addend))
598   Возвращает prior_
600 Объявляет — iterator insertion = object._insert(prior_, addend);
602 Если (*insertion == addend)
603   Возвращает on_style_::handle_inserted(object, insertion)
604 Иначе
605   Возвращает on_style_::add_over(object, addend)
```

<a id="sym-1669083"></a>

## boost::icl::Interval_Set::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_set_algo.hpp, строка 613 · function

```
void boost::icl::Interval_Set::subtract(Type & object,const typename Type::value_type & minuend)
```

AST · строки 613–640

```
615 Операция — typedef typename Type::iterator iterator;
616 Операция — typedef typename Type::interval_type interval_type;
619 Если (icl::is_empty(minuend))
619   Завершает вызов без значения
621 Объявляет — std::pair<iterator, iterator> exterior = object.equal_range(minuend);
622 Если (exterior.first == exterior.second)
622   Завершает вызов без значения
624 Объявляет — iterator first_ = exterior.first;
625 Объявляет — iterator end_ = exterior.second;
626 Объявляет — iterator last_ = end_;
626 Операция — --last_
628 Объявляет — interval_type leftResid = right_subtract(*first_, minuend);
629 Объявляет — interval_type rightResid;
630 Если (first_ != end_ )
631   Записывает в rightResid значение left_subtract(*last_ , minuend)
633 Вызывает object.erase(first_, end_)
635 Если (!icl::is_empty(leftResid))
636   Вызывает object._insert(leftResid)
638 Если (!icl::is_empty(rightResid))
639   Вызывает object._insert(rightResid)
```

<a id="sym-1669084"></a>

## boost::icl::Interval_Set::settic_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 35 · function

```
int boost::icl::Interval_Set::settic_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 35–39

```
37 Возвращает inclusion_compare( icl::co_value<LeftT>(left_), icl::co_value<RightT>(right_))
```

<a id="sym-1669085"></a>

## boost::icl::Interval_Set::atomic_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 45 · function

```
int boost::icl::Interval_Set::atomic_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 45–51

```
47 Если (icl::co_value<LeftT>(left_) == icl::co_value<RightT>(right_))
48   Возвращает inclusion::equal
49 Иначе
50   Возвращает inclusion::unrelated
```

<a id="sym-1669086"></a>

## boost::icl::Interval_Set::empty_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 57 · function

```
int boost::icl::Interval_Set::empty_codomain_compare::apply(typename LeftT::const_iterator &,typename RightT::const_iterator)
```

AST · строки 57–60

```
59 Возвращает inclusion::equal
```

<a id="sym-1669087"></a>

## boost::icl::Interval_Set::map_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 66 · function

```
int boost::icl::Interval_Set::map_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 66–80

```
68 Объявляет — using namespace boost::mpl;
69 Операция — typedef typename LeftT::codomain_type LeftCodomainT;
70 Операция — typedef typename RightT::codomain_type RightCodomainT;
72 Возвращает if_< bool_<is_concept_equivalent<is_set,LeftCodomainT, RightCodomainT>::value>, settic_codomain_compare<LeftT,RightT>, atomic_codomain_compare<LeftT,RightT> > ::type::apply(left_, right_)
```

<a id="sym-1669088"></a>

## boost::icl::Interval_Set::subset_comparer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 89 · prototype

```
subset_comparer & boost::icl::Interval_Set::subset_comparer::operator =(const subset_comparer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669089"></a>

## boost::icl::Interval_Set::subset_comparer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 94 · prototype

```
boost::icl::Interval_Set::subset_comparer::BOOST_STATIC_CONSTANT(bool,_compare_codomain=(mpl::and_<is_map<LeftT>,is_map<RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669090"></a>

## boost::icl::Interval_Set::subset_comparer::subset_comparer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 98 · function

```
boost::icl::Interval_Set::subset_comparer::subset_comparer(const LeftT & left,const RightT & right,const LeftIterT & left_end,const RightIterT & right_end)
```

AST · строки 98–104

```
102 Инициализирует — : _left(left), _right(right), _left_end(left_end), _right_end(right_end), _result(equal)
104 Пустое тело функции.
```

<a id="sym-1669091"></a>

## boost::icl::Interval_Set::subset_comparer::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 116 · function

```
int boost::icl::Interval_Set::subset_comparer::result() const
```

AST · строки 116–116

```
116 Возвращает _result
```

<a id="sym-1669092"></a>

## boost::icl::Interval_Set::subset_comparer::co_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 119 · function

```
int boost::icl::Interval_Set::subset_comparer::co_compare(LeftIterT & left,RightIterT & right)
```

AST · строки 119–130

```
121 Объявляет — using namespace boost::mpl;
123 Возвращает if_< bool_<is_concept_equivalent<is_interval_map,LeftT,RightT>::value>, map_codomain_compare<LeftT,RightT>, empty_codomain_compare<LeftT,RightT> > ::type::apply(left,right)
```

<a id="sym-1669093"></a>

## boost::icl::Interval_Set::subset_comparer::restrict_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 132 · function

```
int boost::icl::Interval_Set::subset_comparer::restrict_result(int state)
```

AST · строки 132–132

```
132 Возвращает _result &= state
```

<a id="sym-1669094"></a>

## boost::icl::Interval_Set::subset_comparer::proceed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 134 · function

```
int boost::icl::Interval_Set::subset_comparer::proceed(LeftIterT & left,RightIterT & right)
```

AST · строки 134–157

```
136 Если (upper_less(key_value<LeftT>(left), key_value<RightT>(right)))
139   Записывает в _prior_left значение left
140   Операция — ++left
141   Возвращает nextleft
143 Иначе
143   Если (upper_less(key_value<RightT>(right), key_value<LeftT>(left)))
146     Записывает в _prior_right значение right
147     Операция — ++right
148     Возвращает nextright
150   Иначе
153     Операция — ++left
154     Операция — ++right
155     Возвращает nextboth
```

<a id="sym-1669095"></a>

## boost::icl::Interval_Set::subset_comparer::next_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 159 · function

```
int boost::icl::Interval_Set::subset_comparer::next_both(LeftIterT & left,RightIterT & right)
```

AST · строки 159–242

```
161 Если (left == _left_end && right == _right_end)
162   Возвращает stop
163 Иначе
163   Если (left == _left_end)
166     Вызывает restrict_result(subset)
167     Возвращает stop
169   Иначе
169     Если (right == _right_end)
172       Вызывает restrict_result(superset)
173       Возвращает stop
175     Иначе
175       Если (exclusive_less(key_value<LeftT>(left), key_value<RightT>(right)))
178         Вызывает restrict_result(superset)
179         Если (unrelated == _result)
180           Возвращает stop
181         Иначе
183           Объявляет — LeftIterT joint_ = _left.lower_bound(key_value<RightT>(right));
184           Если (joint_ == _left.end())
186             Записывает в _result значение unrelated
187             Возвращает stop
189           Иначе
191             Записывает в left значение joint_
192             Возвращает nextboth
196       Иначе
196         Если (exclusive_less(key_value<RightT>(right), key_value<LeftT>(left)))
199           Вызывает restrict_result(subset)
200           Если (unrelated == _result)
201             Возвращает stop
202           Иначе
204             Объявляет — RightIterT joint_ = _right.lower_bound(key_value<LeftT>(left));
205             Если (joint_ == _right.end())
207               Записывает в _result значение unrelated
208               Возвращает stop
210             Иначе
212               Записывает в right значение joint_
213               Возвращает nextboth
219 Если (_compare_codomain)
220   Если (unrelated == restrict_result(co_compare(left,right)))
221     Возвращает stop
224 Если (lower_less(key_value<LeftT>(left), key_value<RightT>(right)))
227   Если (unrelated == restrict_result(superset))
228     Возвращает stop
230 Иначе
230   Если (lower_less(key_value<RightT>(right), key_value<LeftT>(left)))
233     Если (unrelated == restrict_result(subset))
234       Возвращает stop
241 Возвращает proceed(left, right)
```

<a id="sym-1669096"></a>

## boost::icl::Interval_Set::subset_comparer::next_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 244 · function

```
int boost::icl::Interval_Set::subset_comparer::next_left(LeftIterT & left,RightIterT & right)
```

AST · строки 244–276

```
246 Если (left == _left_end)
249   Вызывает restrict_result(subset)
250   Возвращает stop
252 Иначе
252   Если (!touches(key_value<LeftT>(_prior_left), key_value<LeftT>(left)))
255     Если (lower_less(key_value<RightT>(right), key_value<LeftT>(left)))
258       Если (unrelated == restrict_result(subset))
259         Возвращает stop
263     Если (_compare_codomain && intersects(key_value<LeftT>(left),key_value<RightT>(right)) )
264       Если (unrelated == restrict_result(co_compare(left,right)))
265         Возвращает stop
267   Иначе
270     Если (_compare_codomain && intersects(key_value<LeftT>(left), key_value<RightT>(right)) )
271       Если (unrelated == restrict_result(co_compare(left,right)))
272         Возвращает stop
275 Возвращает proceed(left, right)
```

<a id="sym-1669097"></a>

## boost::icl::Interval_Set::subset_comparer::next_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 279 · function

```
int boost::icl::Interval_Set::subset_comparer::next_right(LeftIterT & left,RightIterT & right)
```

AST · строки 279–310

```
281 Если (right == _right_end)
284   Вызывает restrict_result(superset)
285   Возвращает stop
287 Иначе
287   Если (!touches(key_value<RightT>(_prior_right), key_value<RightT>(right)))
290     Если (lower_less(key_value<LeftT>(left), key_value<RightT>(right)))
293       Если (unrelated == restrict_result(superset))
294         Возвращает stop
298     Если (_compare_codomain && intersects(key_value<LeftT>(left), key_value<RightT>(right)) )
299       Если (unrelated == restrict_result(co_compare(left,right)))
300         Возвращает stop
302   Иначе
304     Если (_compare_codomain && intersects(key_value<LeftT>(left), key_value<RightT>(right)) )
305       Если (unrelated == restrict_result(co_compare(left,right)))
306         Возвращает stop
309 Возвращает proceed(left, right)
```

<a id="sym-1669098"></a>

## boost::icl::Interval_Set::subset_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/interval_subset_comparer.hpp, строка 330 · function

```
int boost::icl::Interval_Set::subset_compare(const LeftT & left,const RightT & right,typename LeftT::const_iterator left_begin,typename LeftT::const_iterator left_end,typename RightT::const_iterator right_begin,typename RightT::const_iterator right_end)
```

AST · строки 330–356

```
340 Операция — typedef subset_comparer<LeftT,RightT> Step;
341 Объявляет — Step step(left, right, left_end, right_end);
343 Объявляет — typename LeftT::const_iterator left_ = left_begin;
344 Объявляет — typename RightT::const_iterator right_ = right_begin;
346 Объявляет — int state = Step::nextboth;
347 Цикл с условием — while(state != Step::stop)
349   Выбор ветви — switch(state)
350     Ветка Step::nextboth
350       Записывает в state значение step.next_both(left_, right_)
350       Выходит из ближайшего цикла или switch — break;
351     Ветка Step::nextleft
351       Записывает в state значение step.next_left(left_, right_)
351       Выходит из ближайшего цикла или switch — break;
352     Ветка Step::nextright
352       Записывает в state значение step.next_right(left_, right_)
352       Выходит из ближайшего цикла или switch — break;
355 Возвращает step.result()
```

<a id="sym-1669099"></a>

## boost::icl::Map::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/map_algo.hpp, строка 28 · function

```
bool boost::icl::Map::intersects(const ObjectT & left,const CoObjectT & right)
```

AST · строки 28–41

```
30 Операция — typedef typename CoObjectT::const_iterator co_iterator;
31 Объявляет — co_iterator right_common_lower_, right_common_upper_;
32 Если (!Set::common_range(right_common_lower_, right_common_upper_, right, left))
33   Возвращает false
35 Объявляет — co_iterator right_ = right_common_lower_;
36 Цикл с условием — while(right_ != right_common_upper_)
37   Если (!(left.find(key_value<CoObjectT>(right_++))==left.end()))
38     Возвращает true
40 Возвращает false
```

<a id="sym-1669100"></a>

## boost::icl::Map::next_proton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/map_algo.hpp, строка 45 · function

```
MapT::const_iterator boost::icl::Map::next_proton(typename MapT::const_iterator & iter_,const MapT & object)
```

AST · строки 45–52

```
47 Цикл с условием — while( iter_ != object.end() && (*iter_).second == identity_element<typename MapT::codomain_type>::value())
49   Операция — ++iter_
51 Возвращает iter_
```

<a id="sym-1669101"></a>

## boost::icl::Map::lexicographical_distinct_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/map_algo.hpp, строка 57 · function

```
bool boost::icl::Map::lexicographical_distinct_equal(const MapT & left,const MapT & right)
```

AST · строки 57–80

```
59 Если (&left == &right)
60   Возвращает true
62 Объявляет — typename MapT::const_iterator left_ = left.begin();
63 Объявляет — typename MapT::const_iterator right_ = right.begin();
65 Записывает в left_ значение next_proton(left_, left)
66 Записывает в right_ значение next_proton(right_, right)
68 Цикл с условием — while(left_ != left.end() && right_ != right.end())
70   Если (!(left_->first == right_->first && left_->second == right_->second))
71     Возвращает false
73   Операция — ++left_
74   Операция — ++right_
75   Записывает в left_ значение next_proton(left_, left)
76   Записывает в right_ значение next_proton(right_, right)
79 Возвращает left_ == left.end() && right_ == right.end()
```

<a id="sym-1669102"></a>

## boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 25 · prototype

```
boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669103"></a>

## boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 32 · prototype

```
boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669104"></a>

## boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 39 · prototype

```
boost::icl::is_mapped_reference_combinable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669105"></a>

## boost::icl::is_mapped_reference_or_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 46 · prototype

```
boost::icl::is_mapped_reference_or_combinable::BOOST_STATIC_CONSTANT(bool,value=is_mapped_reference_combinable<Type>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669106"></a>

## boost::icl::is_mapped_reference_or_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 53 · prototype

```
boost::icl::is_mapped_reference_or_combinable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669107"></a>

## boost::icl::mapped_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 63 · prototype

```
mapped_reference & boost::icl::mapped_reference::operator =(const mapped_reference &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669108"></a>

## boost::icl::mapped_reference::mapped_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 80 · function

```
boost::icl::mapped_reference::mapped_reference(const FirstT & fst,second_reference_type snd)
```

AST · строки 80–80

```
80 Инициализирует — : first(fst), second(snd)
80 Пустое тело функции.
```

<a id="sym-1669109"></a>

## boost::icl::mapped_reference::mapped_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 83 · function

```
boost::icl::mapped_reference::mapped_reference(const mapped_reference<FstT,SndT> & source)
```

AST · строки 83–84

```
83 Инициализирует — : first(source.first), second(source.second)
84 Пустое тело функции.
```

<a id="sym-1669110"></a>

## boost::icl::mapped_reference::operator std::pair<FstT,SndT>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 87 · function

```
boost::icl::mapped_reference::operator std::pair<FstT,SndT>()
```

Границы Ctags · строки 87–87

```
87 Возвращает std::pair<FstT,SndT>(first, second)
```

<a id="sym-1669111"></a>

## boost::icl::mapped_reference::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 91 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator ==(const Comparand & right) const
```

AST · строки 91–92

```
92 Возвращает first == right.first && second == right.second
```

<a id="sym-1669112"></a>

## boost::icl::mapped_reference::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 96 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator !=(const Comparand & right) const
```

AST · строки 96–97

```
97 Возвращает !(*this == right)
```

<a id="sym-1669113"></a>

## boost::icl::mapped_reference::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 101 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator <(const Comparand & right) const
```

AST · строки 101–105

```
103 Возвращает first < right.first ||(!(right.first < first) && second < right.second)
```

<a id="sym-1669114"></a>

## boost::icl::mapped_reference::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 109 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator >(const Comparand & right) const
```

AST · строки 109–113

```
111 Возвращает first > right.first ||(!(right.first > first) && second > right.second)
```

<a id="sym-1669115"></a>

## boost::icl::mapped_reference::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 117 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator <=(const Comparand & right) const
```

AST · строки 117–120

```
119 Возвращает !(*this > right)
```

<a id="sym-1669116"></a>

## boost::icl::mapped_reference::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 124 · function

```
enable_if<is_mapped_reference_or_combinable<Comparand>,bool>::type boost::icl::mapped_reference::operator >=(const Comparand & right) const
```

AST · строки 124–127

```
126 Возвращает !(*this < right)
```

<a id="sym-1669117"></a>

## boost::icl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 134 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator ==(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

Результат определяет оператор == для левого операнда right и правого операнда left.

AST · строки 134–138

```
137 Возвращает right == left
```

<a id="sym-1669118"></a>

## boost::icl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 142 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator !=(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

AST · строки 142–146

```
145 Возвращает !(right == left)
```

<a id="sym-1669119"></a>

## boost::icl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 151 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator <(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

Результат определяет оператор > для левого операнда right и правого операнда left.

AST · строки 151–155

```
154 Возвращает right > left
```

<a id="sym-1669120"></a>

## boost::icl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 160 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator >(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

Результат определяет оператор < для левого операнда right и правого операнда left.

AST · строки 160–164

```
163 Возвращает right < left
```

<a id="sym-1669121"></a>

## boost::icl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 169 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator <=(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

AST · строки 169–173

```
172 Возвращает !(right < left)
```

<a id="sym-1669122"></a>

## boost::icl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 178 · function

```
enable_if<is_mapped_reference_combinable<StdPairT>,bool>::type boost::icl::operator >=(const StdPairT & left,const mapped_reference<FirstT,SecondT> & right)
```

AST · строки 178–182

```
181 Возвращает !(left < right)
```

<a id="sym-1669123"></a>

## boost::icl::make_mapped_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/mapped_reference.hpp, строка 187 · function

```
mapped_reference<FirstT,SecondT> boost::icl::make_mapped_reference(const FirstT & left,SecondT & right)
```

AST · строки 187–188

```
188 Возвращает mapped_reference<FirstT, SecondT>(left, right)
```

<a id="sym-1669124"></a>

## boost::icl::on_absorbtion::is_absorbable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/on_absorbtion.hpp, строка 23 · function

```
bool boost::icl::on_absorbtion::is_absorbable(const codomain_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1669125"></a>

## boost::icl::on_absorbtion::is_absorbable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/on_absorbtion.hpp, строка 33 · function

```
bool boost::icl::on_absorbtion::is_absorbable(const codomain_type & co_value)
```

AST · строки 33–36

```
35 Возвращает co_value == Combiner::identity_element()
```

<a id="sym-1669126"></a>

## boost::icl::Set::common_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/set_algo.hpp, строка 27 · function

```
bool boost::icl::Set::common_range(IteratorT & lwb,IteratorT & upb,ObjectT & x1,const ConstObjectT & x2)
```

AST · строки 27–60

```
31 Операция — typedef typename ConstObjectT::const_iterator ConstObject_iterator;
33 Операция — typedef typename remove_const<ObjectT>::type PureObjectT;
35 Записывает в lwb значение x1.end()
36 Записывает в upb значение x1.end()
38 Если (icl::is_empty(x1) || icl::is_empty(x2))
39   Возвращает false
41 Объявляет — IteratorT x1_fst_ = x1.begin();
42 Объявляет — IteratorT x1_lst_ = x1.end();
42 Операция — x1_lst_--
44 Объявляет — ConstObject_iterator x2_fst_ = x2.begin();
45 Объявляет — ConstObject_iterator x2_lst_ = x2.end();
45 Операция — x2_lst_--
47 Объявляет — typename ObjectT::key_compare key_less;
48 Если (key_less(icl::key_value< PureObjectT>(x1_lst_), icl::key_value<ConstObjectT>(x2_fst_)))
50   Возвращает false
51 Если (key_less(icl::key_value<ConstObjectT>(x2_lst_), icl::key_value< PureObjectT>(x1_fst_)))
53   Возвращает false
56 Записывает в lwb значение x1.lower_bound(icl::key_value<ConstObjectT>(x2_fst_))
57 Записывает в upb значение x1.upper_bound(icl::key_value<ConstObjectT>(x2_lst_))
59 Возвращает true
```

<a id="sym-1669127"></a>

## boost::icl::Set::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/set_algo.hpp, строка 66 · function

```
bool boost::icl::Set::within(const SetType & sub,const SetType & super)
```

AST · строки 66–84

```
68 Если (&super == &sub)
68   Возвращает true
69 Если (icl::is_empty(sub))
69   Возвращает true
70 Если (icl::is_empty(super))
70   Возвращает false
72 Объявляет — typename SetType::const_iterator common_lwb_, common_upb_;
73 Если (!common_range(common_lwb_, common_upb_, sub, super))
74   Возвращает false
76 Объявляет — typename SetType::const_iterator sub_ = common_lwb_, super_;
77 Цикл с условием — while(sub_ != common_upb_)
79   Записывает в super_ значение super.find(*sub_++)
80   Если (super_ == super.end())
81     Возвращает false
83 Возвращает true
```

<a id="sym-1669128"></a>

## boost::icl::Set::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/set_algo.hpp, строка 87 · function

```
bool boost::icl::Set::intersects(const SetType & left,const SetType & right)
```

AST · строки 87–102

```
89 Объявляет — typename SetType::const_iterator common_lwb_right_, common_upb_right_;
90 Если (!common_range(common_lwb_right_, common_upb_right_, right, left))
91   Возвращает false
93 Объявляет — typename SetType::const_iterator right_ = common_lwb_right_, found_;
94 Цикл с условием — while(right_ != common_upb_right_)
96   Записывает в found_ значение left.find(*right_++)
97   Если (found_ != left.end())
98     Возвращает true
101 Возвращает false
```

<a id="sym-1669129"></a>

## boost::icl::Set::lexicographical_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/set_algo.hpp, строка 113 · function

```
bool boost::icl::Set::lexicographical_equal(const SetType & left,const SetType & right)
```

AST · строки 113–119

```
115 Если (&left == &right)
116   Возвращает true
117 Иначе
117   Возвращает left.iterative_size() == right.iterative_size() && std::equal(left.begin(), left.end(), right.begin())
```

<a id="sym-1669130"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/std_set.hpp, строка 24 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669131"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/std_set.hpp, строка 31 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_DETAIL_STD_SET_HPP_JOFA_101007
```

AST · строки 31–32

```
32 Возвращает "set<"+ type_to_string<Type>::apply() +">"
```

<a id="sym-1669132"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/std_set.hpp, строка 38 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_DETAIL_STD_SET_HPP_JOFA_101007
```

AST · строки 38–39

```
39 Возвращает "set<"+ type_to_string<Type>::apply() +" g>"
```

<a id="sym-1669133"></a>

## boost::icl::Set::settic_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 37 · function

```
int boost::icl::Set::settic_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 37–41

```
39 Возвращает inclusion_compare( co_value<LeftT>(left_), co_value<RightT>(right_))
```

<a id="sym-1669134"></a>

## boost::icl::Set::atomic_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 47 · function

```
int boost::icl::Set::atomic_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 47–53

```
49 Если (co_value<LeftT>(left_) == co_value<RightT>(right_))
50   Возвращает inclusion::equal
51 Иначе
52   Возвращает inclusion::unrelated
```

<a id="sym-1669135"></a>

## boost::icl::Set::empty_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 59 · function

```
int boost::icl::Set::empty_codomain_compare::apply(typename LeftT::const_iterator &,typename RightT::const_iterator &)
```

AST · строки 59–62

```
61 Возвращает inclusion::equal
```

<a id="sym-1669136"></a>

## boost::icl::Set::map_codomain_compare::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 68 · function

```
int boost::icl::Set::map_codomain_compare::apply(typename LeftT::const_iterator & left_,typename RightT::const_iterator & right_)
```

AST · строки 68–82

```
70 Объявляет — using namespace boost::mpl;
71 Операция — typedef typename LeftT::codomain_type LeftCodomainT;
72 Операция — typedef typename RightT::codomain_type RightCodomainT;
74 Возвращает if_< bool_<is_concept_equivalent<is_set,LeftCodomainT, RightCodomainT>::value>, settic_codomain_compare<LeftT,RightT>, atomic_codomain_compare<LeftT,RightT> > ::type::apply(left_, right_)
```

<a id="sym-1669137"></a>

## boost::icl::Set::subset_comparer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 91 · prototype

```
subset_comparer & boost::icl::Set::subset_comparer::operator =(const subset_comparer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669138"></a>

## boost::icl::Set::subset_comparer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 96 · prototype

```
boost::icl::Set::subset_comparer::BOOST_STATIC_CONSTANT(bool,_compare_codomain=(mpl::and_<is_map<LeftT>,is_map<RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669139"></a>

## boost::icl::Set::subset_comparer::subset_comparer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 99 · function

```
boost::icl::Set::subset_comparer::subset_comparer(const LeftT & left,const RightT & right,const LeftIterT & left_end,const RightIterT & right_end)
```

AST · строки 99–105

```
103 Инициализирует — : _left(left), _right(right), _left_end(left_end), _right_end(right_end), _result(equal)
105 Пустое тело функции.
```

<a id="sym-1669140"></a>

## boost::icl::Set::subset_comparer::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 117 · function

```
int boost::icl::Set::subset_comparer::result() const
```

AST · строки 117–117

```
117 Возвращает _result
```

<a id="sym-1669141"></a>

## boost::icl::Set::subset_comparer::co_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 119 · function

```
int boost::icl::Set::subset_comparer::co_compare(LeftIterT & left,RightIterT & right)
```

AST · строки 119–132

```
121 Объявляет — using namespace boost::mpl;
125 Возвращает if_< bool_<is_concept_equivalent<is_element_map,LeftT,RightT>::value>, map_codomain_compare<LeftT,RightT>, empty_codomain_compare<LeftT,RightT> > ::type::apply(left,right)
```

<a id="sym-1669142"></a>

## boost::icl::Set::subset_comparer::restrict_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 134 · function

```
int boost::icl::Set::subset_comparer::restrict_result(int state)
```

AST · строки 134–134

```
134 Возвращает _result &= state
```

<a id="sym-1669143"></a>

## boost::icl::Set::subset_comparer::next_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 136 · function

```
int boost::icl::Set::subset_comparer::next_both(LeftIterT & left,RightIterT & right)
```

AST с фрагментами · строки 136–197

```
138 Если (left == _left_end && right == _right_end)
139   Возвращает stop
140 Иначе
140   Если (left == _left_end)
142     Вызывает restrict_result(subset)
143     Возвращает stop
145   Иначе
145     Если (right == _right_end)
147       Вызывает restrict_result(superset)
148       Возвращает stop
150     Иначе
150       Если (typename LeftT::key_compare()(key_value<LeftT>(left), key_value<RightT>(right))) { // left: *left . . *joint_ left could be superset // right: *right ... if joint_ exists restrict_result(superset); if(unrelated == _result)
155         Возвращает stop
156       Иначе
158         Объявляет — LeftIterT joint_ = _left.lower_bound(key_value<RightT>(right));
159         Если ( joint_ == _left.end() || typename LeftT::key_compare()(key_value<RightT>(right), key_value<LeftT>(joint_)))
162           Записывает в _result значение unrelated
163           Возвращает stop
165         Иначе
166           Записывает в left значение joint_
```

<a id="sym-1669144"></a>

## boost::icl::Set::subset_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 215 · function

```
int boost::icl::Set::subset_compare(const LeftT & left,const RightT & right,typename LeftT::const_iterator left_begin,typename LeftT::const_iterator left_end,typename RightT::const_iterator right_begin,typename RightT::const_iterator right_end)
```

AST · строки 215–236

```
225 Операция — typedef subset_comparer<LeftT,RightT> Step;
226 Объявляет — Step step(left, right, left_end, right_end);
228 Объявляет — typename LeftT::const_iterator left_ = left_begin;
229 Объявляет — typename RightT::const_iterator right_ = right_begin;
231 Объявляет — int state = Step::nextboth;
232 Цикл с условием — while(state != Step::stop)
233   Записывает в state значение step.next_both(left_, right_)
235 Возвращает step.result()
```

<a id="sym-1669145"></a>

## boost::icl::Set::subset_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/subset_comparer.hpp, строка 239 · function

```
int boost::icl::Set::subset_compare(const LeftT & left,const RightT & right)
```

AST · строки 239–247

```
241 Возвращает subset_compare ( left, right, left.begin(), left.end(), right.begin(), right.end() )
```

<a id="sym-1669146"></a>

## boost::icl::discrete_interval::discrete_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 41 · function

```
boost::icl::discrete_interval::discrete_interval()
```

AST · строки 41–48

```
42 Инициализирует — : _lwb(identity_element<DomainT>::value()), _upb(identity_element<DomainT>::value()) , _bounds(interval_bounds::right_open())
45 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
46 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
47 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
```

<a id="sym-1669147"></a>

## boost::icl::discrete_interval::discrete_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 53 · function

```
boost::icl::discrete_interval::discrete_interval(const DomainT & val)
```

AST · строки 53–59

```
54 Инициализирует — : _lwb(val), _upb(val), _bounds(interval_bounds::closed())
56 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
57 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
58 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
```

<a id="sym-1669148"></a>

## boost::icl::discrete_interval::discrete_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 62 · function

```
boost::icl::discrete_interval::discrete_interval(const DomainT & low,const DomainT & up,interval_bounds bounds=interval_bounds::right_open (),discrete_interval * =0)
```

AST · строки 62–70

```
65 Инициализирует — : _lwb(low), _upb(up), _bounds(bounds)
67 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
68 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
69 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
```

<a id="sym-1669149"></a>

## boost::icl::discrete_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 72 · function

```
domain_type boost::icl::discrete_interval::lower() const
```

AST · строки 72–72

```
72 Возвращает _lwb
```

<a id="sym-1669150"></a>

## boost::icl::discrete_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 73 · function

```
domain_type boost::icl::discrete_interval::upper() const
```

AST · строки 73–73

```
73 Возвращает _upb
```

<a id="sym-1669151"></a>

## boost::icl::discrete_interval::bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 74 · function

```
interval_bounds boost::icl::discrete_interval::bounds() const
```

AST · строки 74–74

```
74 Возвращает _bounds
```

<a id="sym-1669152"></a>

## boost::icl::discrete_interval::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 76 · function

```
discrete_interval boost::icl::discrete_interval::open(const DomainT & lo,const DomainT & up)
```

AST · строки 76–76

```
76 Возвращает discrete_interval(lo, up, interval_bounds::open())
```

<a id="sym-1669153"></a>

## boost::icl::discrete_interval::right_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 77 · function

```
discrete_interval boost::icl::discrete_interval::right_open(const DomainT & lo,const DomainT & up)
```

AST · строки 77–77

```
77 Возвращает discrete_interval(lo, up, interval_bounds::right_open())
```

<a id="sym-1669154"></a>

## boost::icl::discrete_interval::left_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 78 · function

```
discrete_interval boost::icl::discrete_interval::left_open(const DomainT & lo,const DomainT & up)
```

AST · строки 78–78

```
78 Возвращает discrete_interval(lo, up, interval_bounds::left_open())
```

<a id="sym-1669155"></a>

## boost::icl::discrete_interval::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 79 · function

```
discrete_interval boost::icl::discrete_interval::closed(const DomainT & lo,const DomainT & up)
```

AST · строки 79–79

```
79 Возвращает discrete_interval(lo, up, interval_bounds::closed())
```

<a id="sym-1669156"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 98 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает interval_type(lo, up)
```

<a id="sym-1669157"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 103 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает inter_val.lower()
```

<a id="sym-1669158"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 104 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает inter_val.upper()
```

<a id="sym-1669159"></a>

## boost::icl::dynamic_interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 118 · function

```
interval_type boost::icl::dynamic_interval_traits::construct(const domain_type & lo,const domain_type & up,interval_bounds bounds)
```

AST · строки 118–121

```
120 Возвращает interval_type(lo, up, bounds, static_cast<interval_type*>(0) )
```

<a id="sym-1669160"></a>

## boost::icl::dynamic_interval_traits::construct_bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 123 · function

```
interval_type boost::icl::dynamic_interval_traits::construct_bounded(const bounded_value<DomainT> & lo,const bounded_value<DomainT> & up)
```

AST · строки 123–132

```
126 Возвращает interval_type ( lo.value(), up.value(), lo.bound().left() | up.bound().right(), static_cast<interval_type* >(0) )
```

<a id="sym-1669161"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 142 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::dynamic)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669162"></a>

## boost::icl::is_discrete_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 149 · prototype

```
boost::icl::is_discrete_interval::BOOST_STATIC_CONSTANT(bool,value=is_discrete<DomainT>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669163"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 155 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_DISCRETE_INTERVAL_HPP_JOFA_100403
```

AST · строки 155–156

```
156 Возвращает "dI<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669164"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/discrete_interval.hpp, строка 162 · function

```
std::size_t boost::icl::value_size::apply(const icl::discrete_interval<DomainT> &)
```

AST · строки 162–163

```
163 Возвращает 2
```

<a id="sym-1669165"></a>

## boost::icl::dynamic_interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/dynamic_interval_traits.hpp, строка 27 · prototype

```
Type boost::icl::dynamic_interval_traits::construct(const domain_type & lo,const domain_type & up,interval_bounds bounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669166"></a>

## boost::icl::dynamic_interval_traits::construct_bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/dynamic_interval_traits.hpp, строка 28 · prototype

```
Type boost::icl::dynamic_interval_traits::construct_bounded(const bounded_value<domain_type> & lo,const bounded_value<domain_type> & up)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669167"></a>

## boost::icl::identity_based_inplace_combine::identity_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 26 · function

```
Type boost::icl::identity_based_inplace_combine::identity_element()
```

AST · строки 26–26

```
26 Возвращает boost::icl::identity_element<Type>::value()
```

<a id="sym-1669168"></a>

## boost::icl::unit_element_based_inplace_combine::identity_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 35 · function

```
Type boost::icl::unit_element_based_inplace_combine::identity_element()
```

AST · строки 35–35

```
35 Возвращает boost::icl::unit_element<Type>::value()
```

<a id="sym-1669169"></a>

## boost::icl::inplace_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 43 · function

```
void boost::icl::inplace_identity::operator ()(Type &,const Type &) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1669170"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 47 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 47–48

```
48 Возвращает "i="
```

<a id="sym-1669171"></a>

## boost::icl::inplace_erasure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 57 · function

```
void boost::icl::inplace_erasure::operator ()(Type & object,const Type & operand) const
```

AST · строки 57–62

```
59 Если (object == operand)
61   Записывает в object значение base_type::identity_element()
```

<a id="sym-1669172"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 66 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 66–67

```
67 Возвращает "0="
```

<a id="sym-1669173"></a>

## boost::icl::inplace_plus::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 75 · function

```
void boost::icl::inplace_plus::operator ()(Type & object,const Type & operand) const
```

AST · строки 75–76

```
76 Обновляет object операцией += с operand
```

<a id="sym-1669174"></a>

## boost::icl::inplace_plus::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 78 · function

```
void boost::icl::inplace_plus::version(Type &)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1669175"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 82 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 82–82

```
82 Возвращает "+="
```

<a id="sym-1669176"></a>

## boost::icl::inplace_minus::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 90 · function

```
void boost::icl::inplace_minus::operator ()(Type & object,const Type & operand) const
```

AST · строки 90–91

```
91 Обновляет object операцией -= с operand
```

<a id="sym-1669177"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 95 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 95–95

```
95 Возвращает "-="
```

<a id="sym-1669178"></a>

## boost::icl::inplace_bit_add::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 103 · function

```
void boost::icl::inplace_bit_add::operator ()(Type & object,const Type & operand) const
```

AST · строки 103–104

```
104 Обновляет object операцией |= с operand
```

<a id="sym-1669179"></a>

## boost::icl::inplace_bit_add::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 106 · function

```
void boost::icl::inplace_bit_add::version(Type &)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1669180"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 110 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 110–110

```
110 Возвращает "b|="
```

<a id="sym-1669181"></a>

## boost::icl::inplace_bit_subtract::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 118 · function

```
void boost::icl::inplace_bit_subtract::operator ()(Type & object,const Type & operand) const
```

AST · строки 118–119

```
119 Обновляет object операцией &= с ~operand
```

<a id="sym-1669182"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 123 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 123–123

```
123 Возвращает "b-="
```

<a id="sym-1669183"></a>

## boost::icl::inplace_bit_and::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 131 · function

```
void boost::icl::inplace_bit_and::operator ()(Type & object,const Type & operand) const
```

AST · строки 131–132

```
132 Обновляет object операцией &= с operand
```

<a id="sym-1669184"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 136 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 136–136

```
136 Возвращает "b&="
```

<a id="sym-1669185"></a>

## boost::icl::inplace_bit_xor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 144 · function

```
void boost::icl::inplace_bit_xor::operator ()(Type & object,const Type & operand) const
```

AST · строки 144–145

```
145 Обновляет object операцией ^= с operand
```

<a id="sym-1669186"></a>

## boost::icl::inplace_et::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 154 · function

```
void boost::icl::inplace_et::operator ()(Type & object,const Type & operand) const
```

AST · строки 154–155

```
155 Обновляет object операцией &= с operand
```

<a id="sym-1669187"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 159 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 159–159

```
159 Возвращает "&="
```

<a id="sym-1669188"></a>

## boost::icl::inplace_caret::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 167 · function

```
void boost::icl::inplace_caret::operator ()(Type & object,const Type & operand) const
```

AST · строки 167–168

```
168 Обновляет object операцией ^= с operand
```

<a id="sym-1669189"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 172 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 172–172

```
172 Возвращает "^="
```

<a id="sym-1669190"></a>

## boost::icl::inplace_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 180 · function

```
void boost::icl::inplace_insert::operator ()(Type & object,const Type & operand) const
```

Передаёт управление insert с аргументами object,operand. Сам вызов записан как отдельная инструкция.

AST · строки 180–181

```
181 Вызывает insert(object,operand)
```

<a id="sym-1669191"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 185 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 185–185

```
185 Возвращает "ins="
```

<a id="sym-1669192"></a>

## boost::icl::inplace_erase::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 193 · function

```
void boost::icl::inplace_erase::operator ()(Type & object,const Type & operand) const
```

Передаёт управление erase с аргументами object,operand. Сам вызов записан как отдельная инструкция.

AST · строки 193–194

```
194 Вызывает erase(object,operand)
```

<a id="sym-1669193"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 198 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 198–198

```
198 Возвращает "ers="
```

<a id="sym-1669194"></a>

## boost::icl::inplace_star::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 206 · function

```
void boost::icl::inplace_star::operator ()(Type & object,const Type & operand) const
```

AST · строки 206–207

```
207 Обновляет object операцией *= с operand
```

<a id="sym-1669195"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 211 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 211–211

```
211 Возвращает "*="
```

<a id="sym-1669196"></a>

## boost::icl::inplace_slash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 219 · function

```
void boost::icl::inplace_slash::operator ()(Type & object,const Type & operand) const
```

AST · строки 219–220

```
220 Обновляет object операцией /= с operand
```

<a id="sym-1669197"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 224 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 224–224

```
224 Возвращает "/="
```

<a id="sym-1669198"></a>

## boost::icl::inplace_max::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 232 · function

```
void boost::icl::inplace_max::operator ()(Type & object,const Type & operand) const
```

AST · строки 232–236

```
234 Если (object < operand)
235   Записывает в object значение operand
```

<a id="sym-1669199"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 240 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 240–240

```
240 Возвращает "max="
```

<a id="sym-1669200"></a>

## boost::icl::inplace_min::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 248 · function

```
void boost::icl::inplace_min::operator ()(Type & object,const Type & operand) const
```

AST · строки 248–252

```
250 Если (object > operand)
251   Записывает в object значение operand
```

<a id="sym-1669201"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 256 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_FUNCTORS_HPP_JOFA_080315
```

AST · строки 256–256

```
256 Возвращает "min="
```

<a id="sym-1669202"></a>

## boost::icl::inter_section::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 271 · function

```
void boost::icl::inter_section::operator ()(Type & object,const Type & operand) const
```

AST · строки 271–274

```
273 Вызывает type()(object, operand)
```

<a id="sym-1669203"></a>

## boost::icl::inverse::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 358 · function

```
void boost::icl::inverse::operator ()(Type & object,const Type & operand) const
```

AST · строки 358–361

```
360 Вызывает type()(object, operand)
```

<a id="sym-1669204"></a>

## boost::icl::is_negative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 386 · prototype

```
boost::icl::is_negative::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669205"></a>

## boost::icl::is_negative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 393 · prototype

```
boost::icl::is_negative::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669206"></a>

## boost::icl::is_negative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 400 · prototype

```
boost::icl::is_negative::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669207"></a>

## boost::icl::conversion::proversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 421 · function

```
argument_type boost::icl::conversion::proversion(const argument_type & value)
```

AST · строки 421–424

```
423 Возвращает value
```

<a id="sym-1669208"></a>

## boost::icl::conversion::inversion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 430 · function

```
argument_type boost::icl::conversion::inversion(const argument_type & value)
```

AST · строки 430–435

```
432 Объявляет — argument_type inverse = Combiner::identity_element();
433 Вызывает Combiner()(inverse, value)
434 Возвращает inverse
```

<a id="sym-1669209"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 444 · function

```
argument_type boost::icl::version::operator ()(const argument_type & value)
```

Возвращает результат base_type::proversion с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–445

```
445 Возвращает base_type::proversion(value)
```

<a id="sym-1669210"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 448 · function

```
short boost::icl::version::operator ()(short val)
```

AST · строки 448–448

```
448 Возвращает -val
```

<a id="sym-1669211"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 449 · function

```
int boost::icl::version::operator ()(int val)
```

AST · строки 449–449

```
449 Возвращает -val
```

<a id="sym-1669212"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 450 · function

```
long boost::icl::version::operator ()(long val)
```

AST · строки 450–450

```
450 Возвращает -val
```

<a id="sym-1669213"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 451 · function

```
long long boost::icl::version::operator ()(long long val)
```

AST · строки 451–451

```
451 Возвращает -val
```

<a id="sym-1669214"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 452 · function

```
float boost::icl::version::operator ()(float val)
```

AST · строки 452–452

```
452 Возвращает -val
```

<a id="sym-1669215"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 453 · function

```
double boost::icl::version::operator ()(double val)
```

AST · строки 453–453

```
453 Возвращает -val
```

<a id="sym-1669216"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 454 · function

```
long double boost::icl::version::operator ()(long double val)
```

AST · строки 454–454

```
454 Возвращает -val
```

<a id="sym-1669217"></a>

## boost::icl::version::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/functors.hpp, строка 463 · function

```
Type boost::icl::version::operator ()(const Type & value)
```

Возвращает результат base_type::inversion с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает base_type::inversion(value)
```

<a id="sym-1669218"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 43 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669219"></a>

## boost::icl::identity_element::gregorian::date::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 47 · function

```
boost::gregorian::date boost::icl::identity_element::gregorian::date::value()
```

Возвращает результат boost::gregorian::date с аргументами boost::gregorian::min_date_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает boost::gregorian::date(boost::gregorian::min_date_time)
```

<a id="sym-1669220"></a>

## boost::icl::identity_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 55 · function

```
boost::gregorian::date_duration boost::icl::identity_element::value()
```

AST · строки 55–59

```
57 Возвращает boost::gregorian::date(boost::gregorian::min_date_time) - boost::gregorian::date(boost::gregorian::min_date_time)
```

<a id="sym-1669221"></a>

## boost::icl::has_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 66 · prototype

```
boost::icl::has_difference::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669222"></a>

## boost::icl::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 80 · function

```
boost::gregorian::date boost::icl::operator ++(boost::gregorian::date & x)
```

AST · строки 80–83

```
82 Возвращает x += boost::gregorian::date::duration_type::unit()
```

<a id="sym-1669223"></a>

## boost::icl::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 85 · function

```
boost::gregorian::date boost::icl::operator --(boost::gregorian::date & x)
```

AST · строки 85–88

```
87 Возвращает x -= boost::gregorian::date::duration_type::unit()
```

<a id="sym-1669224"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 94 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669225"></a>

## boost::icl::has_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 101 · prototype

```
boost::icl::has_difference::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669226"></a>

## boost::icl::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 110 · function

```
boost::gregorian::date_duration boost::icl::operator ++(boost::gregorian::date_duration & x)
```

AST · строки 110–113

```
112 Возвращает x += boost::gregorian::date::duration_type::unit()
```

<a id="sym-1669227"></a>

## boost::icl::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/gregorian.hpp, строка 115 · function

```
boost::gregorian::date_duration boost::icl::operator --(boost::gregorian::date_duration & x)
```

AST · строки 115–118

```
117 Возвращает x -= boost::gregorian::date::duration_type::unit()
```

<a id="sym-1669228"></a>

## boost::icl::interval::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 29 · function

```
interval_type boost::icl::interval::open(const DomainT & low,const DomainT & up)
```

AST · строки 29–39

```
31 Возвращает static_interval < interval_type // if the domain_type is discrete ... , is_discrete<typename interval_traits<interval_type>::domain_type>::value , interval_bounds::static_open // 'pretended' bounds will be transformed to , interval_bound_type<interval_type>::value // the represented bounds > ::construct(low, up)
```

<a id="sym-1669229"></a>

## boost::icl::interval::left_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 41 · function

```
interval_type boost::icl::interval::left_open(const DomainT & low,const DomainT & up)
```

AST · строки 41–51

```
43 Возвращает static_interval < interval_type , is_discrete<typename interval_traits<interval_type>::domain_type>::value , interval_bounds::static_left_open , interval_bound_type<interval_type>::value > ::construct(low, up)
```

<a id="sym-1669230"></a>

## boost::icl::interval::right_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 53 · function

```
interval_type boost::icl::interval::right_open(const DomainT & low,const DomainT & up)
```

AST · строки 53–63

```
55 Возвращает static_interval < interval_type , is_discrete<typename interval_traits<interval_type>::domain_type>::value , interval_bounds::static_right_open , interval_bound_type<interval_type>::value > ::construct(low, up)
```

<a id="sym-1669231"></a>

## boost::icl::interval::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 65 · function

```
interval_type boost::icl::interval::closed(const DomainT & low,const DomainT & up)
```

AST · строки 65–75

```
67 Возвращает static_interval < interval_type , is_discrete<typename interval_traits<interval_type>::domain_type>::value , interval_bounds::static_closed , interval_bound_type<interval_type>::value > ::construct(low, up)
```

<a id="sym-1669232"></a>

## boost::icl::interval::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 77 · function

```
interval_type boost::icl::interval::construct(const DomainT & low,const DomainT & up)
```

AST · строки 77–78

```
78 Возвращает icl::construct<interval_type>(low, up)
```

<a id="sym-1669233"></a>

## boost::icl::interval::right_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 81 · function

```
interval_type boost::icl::interval::right_open(const DomainT & low,const DomainT & up)
```

AST · строки 81–82

```
82 Возвращает icl::construct<interval_type>(low, up, interval_bounds::right_open())
```

<a id="sym-1669234"></a>

## boost::icl::interval::left_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 84 · function

```
interval_type boost::icl::interval::left_open(const DomainT & low,const DomainT & up)
```

AST · строки 84–85

```
85 Возвращает icl::construct<interval_type>(low, up, interval_bounds::left_open())
```

<a id="sym-1669235"></a>

## boost::icl::interval::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 87 · function

```
interval_type boost::icl::interval::open(const DomainT & low,const DomainT & up)
```

AST · строки 87–88

```
88 Возвращает icl::construct<interval_type>(low, up, interval_bounds::open())
```

<a id="sym-1669236"></a>

## boost::icl::interval::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 90 · function

```
interval_type boost::icl::interval::closed(const DomainT & low,const DomainT & up)
```

AST · строки 90–91

```
91 Возвращает icl::construct<interval_type>(low, up, interval_bounds::closed())
```

<a id="sym-1669237"></a>

## boost::icl::interval::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 93 · function

```
interval_type boost::icl::interval::construct(const DomainT & low,const DomainT & up)
```

AST · строки 93–94

```
94 Возвращает icl::construct<interval_type>(low, up)
```

<a id="sym-1669238"></a>

## boost::icl::static_interval::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 104 · function

```
IntervalT boost::icl::static_interval::construct(const domain_type & low,const domain_type & up)
```

AST · строки 104–110

```
106 Возвращает icl::construct<IntervalT>( shift_lower(interval_bounds(PretendedBounds), interval_bounds(RepresentedBounds), low) , shift_upper(interval_bounds(PretendedBounds), interval_bounds(RepresentedBounds), up ) )
```

<a id="sym-1669239"></a>

## boost::icl::static_interval::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval.hpp, строка 118 · function

```
IntervalT boost::icl::static_interval::construct(const domain_type & low,const domain_type & up)
```

AST · строки 118–130

```
120 Вызывает BOOST_STATIC_ASSERT((is_discrete<domain_type>::value || PretendedBounds==RepresentedBounds))
129 Возвращает icl::construct<IntervalT>(low, up)
```

<a id="sym-1669240"></a>

## boost::icl::mapping_pair::mapping_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 37 · function

```
boost::icl::mapping_pair::mapping_pair()
```

AST · строки 37–37

```
37 Инициализирует — :key(), data()
37 Пустое тело функции.
```

<a id="sym-1669241"></a>

## boost::icl::mapping_pair::mapping_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 39 · function

```
boost::icl::mapping_pair::mapping_pair(const DomainT & key_value,const CodomainT & data_value)
```

AST · строки 39–40

```
40 Инициализирует — :key(key_value), data(data_value)
40 Пустое тело функции.
```

<a id="sym-1669242"></a>

## boost::icl::mapping_pair::mapping_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 42 · function

```
boost::icl::mapping_pair::mapping_pair(const std::pair<DomainT,CodomainT> & std_pair)
```

AST · строки 42–43

```
43 Инициализирует — :key(std_pair.first), data(std_pair.second)
43 Пустое тело функции.
```

<a id="sym-1669243"></a>

## boost::icl::interval_base_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 189 · prototype

```
boost::icl::interval_base_map::BOOST_STATIC_CONSTANT(bool,is_total_invertible=(Traits::is_total && has_inverse<codomain_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669244"></a>

## boost::icl::interval_base_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 193 · prototype

```
boost::icl::interval_base_map::BOOST_STATIC_CONSTANT(int,fineness=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669245"></a>

## boost::icl::interval_base_map::interval_base_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 201 · function

```
boost::icl::interval_base_map::interval_base_map()
```

AST · строки 201–207

```
203 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
204 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
205 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
206 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669246"></a>

## boost::icl::interval_base_map::interval_base_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 210 · function

```
boost::icl::interval_base_map::interval_base_map(const interval_base_map & src)
```

AST · строки 210–216

```
210 Инициализирует — : _map(src._map)
212 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
213 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
214 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
215 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669247"></a>

## boost::icl::interval_base_map::interval_base_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 224 · function

```
boost::icl::interval_base_map::interval_base_map(interval_base_map && src)
```

AST · строки 224–230

```
224 Инициализирует — : _map(boost::move(src._map))
226 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
227 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
228 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
229 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669248"></a>

## boost::icl::interval_base_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 233 · function

```
interval_base_map & boost::icl::interval_base_map::operator =(interval_base_map src)
```

Границы Ctags · строки 233–237

```
235 Записывает в this->_map значение boost::move(src._map)
236 Возвращает *this
```

<a id="sym-1669249"></a>

## boost::icl::interval_base_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 243 · function

```
interval_base_map & boost::icl::interval_base_map::operator =(const interval_base_map & src)
```

Границы Ctags · строки 243–247

```
245 Записывает в this->_map значение src._map
246 Возвращает *this
```

<a id="sym-1669250"></a>

## boost::icl::interval_base_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 252 · function

```
void boost::icl::interval_base_map::swap(interval_base_map & object)
```

Передаёт управление _map.swap с аргументами object._map. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает _map.swap(object._map)
```

<a id="sym-1669251"></a>

## boost::icl::interval_base_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 258 · function

```
void boost::icl::interval_base_map::clear()
```

AST · строки 258–258

```
258 Вызывает icl::clear(*that())
```

<a id="sym-1669252"></a>

## boost::icl::interval_base_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 261 · function

```
bool boost::icl::interval_base_map::empty() const
```

AST · строки 261–261

```
261 Возвращает icl::is_empty(*that())
```

<a id="sym-1669253"></a>

## boost::icl::interval_base_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 267 · function

```
size_type boost::icl::interval_base_map::size() const
```

AST · строки 267–270

```
269 Возвращает icl::cardinality(*that())
```

<a id="sym-1669254"></a>

## boost::icl::interval_base_map::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 273 · function

```
std::size_t boost::icl::interval_base_map::iterative_size() const
```

Возвращает результат _map.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает _map.size()
```

<a id="sym-1669255"></a>

## boost::icl::interval_base_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 283 · function

```
const_iterator boost::icl::interval_base_map::find(const domain_type & key_value) const
```

Возвращает результат icl::find с аргументами *this, key_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает icl::find(*this, key_value)
```

<a id="sym-1669256"></a>

## boost::icl::interval_base_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 290 · function

```
const_iterator boost::icl::interval_base_map::find(const interval_type & key_interval) const
```

Возвращает результат _map.find с аргументами key_interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает _map.find(key_interval)
```

<a id="sym-1669257"></a>

## boost::icl::interval_base_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 296 · function

```
codomain_type boost::icl::interval_base_map::operator ()(const domain_type & key_value) const
```

AST · строки 296–301

```
298 Объявляет — const_iterator it_ = icl::find(*this, key_value);
299 Возвращает it_==end() ? identity_element<codomain_type>::value() : (*it_).second
```

<a id="sym-1669258"></a>

## boost::icl::interval_base_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 308 · function

```
SubType & boost::icl::interval_base_map::add(const element_type & key_value_pair)
```

Границы Ctags · строки 308–311

```
310 Возвращает icl::add(*that(), key_value_pair)
```

<a id="sym-1669259"></a>

## boost::icl::interval_base_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 314 · function

```
SubType & boost::icl::interval_base_map::add(const segment_type & interval_value_pair)
```

Границы Ctags · строки 314–318

```
316 Вызывает this->template _add<codomain_combine>(interval_value_pair)
317 Возвращает *that()
```

<a id="sym-1669260"></a>

## boost::icl::interval_base_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 323 · function

```
iterator boost::icl::interval_base_map::add(iterator prior_,const segment_type & interval_value_pair)
```

AST · строки 323–326

```
325 Возвращает this->template _add<codomain_combine>(prior_, interval_value_pair)
```

<a id="sym-1669261"></a>

## boost::icl::interval_base_map::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 332 · function

```
SubType & boost::icl::interval_base_map::subtract(const element_type & key_value_pair)
```

Границы Ctags · строки 332–335

```
334 Возвращает icl::subtract(*that(), key_value_pair)
```

<a id="sym-1669262"></a>

## boost::icl::interval_base_map::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 338 · function

```
SubType & boost::icl::interval_base_map::subtract(const segment_type & interval_value_pair)
```

Границы Ctags · строки 338–343

```
340 Вызывает on_invertible<type, is_total_invertible> ::subtract(*that(), interval_value_pair)
342 Возвращает *that()
```

<a id="sym-1669263"></a>

## boost::icl::interval_base_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 349 · function

```
SubType & boost::icl::interval_base_map::insert(const element_type & key_value_pair)
```

Границы Ctags · строки 349–352

```
351 Возвращает icl::insert(*that(), key_value_pair)
```

<a id="sym-1669264"></a>

## boost::icl::interval_base_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 355 · function

```
SubType & boost::icl::interval_base_map::insert(const segment_type & interval_value_pair)
```

Границы Ctags · строки 355–359

```
357 Вызывает _insert(interval_value_pair)
358 Возвращает *that()
```

<a id="sym-1669265"></a>

## boost::icl::interval_base_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 363 · function

```
iterator boost::icl::interval_base_map::insert(iterator prior,const segment_type & interval_value_pair)
```

Возвращает результат _insert с аргументами prior, interval_value_pair. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает _insert(prior, interval_value_pair)
```

<a id="sym-1669266"></a>

## boost::icl::interval_base_map::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 369 · function

```
SubType & boost::icl::interval_base_map::set(const element_type & key_value_pair)
```

Границы Ctags · строки 369–372

```
371 Возвращает icl::set_at(*that(), key_value_pair)
```

<a id="sym-1669267"></a>

## boost::icl::interval_base_map::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 376 · function

```
SubType & boost::icl::interval_base_map::set(const segment_type & interval_value_pair)
```

Границы Ctags · строки 376–379

```
378 Возвращает icl::set_at(*that(), interval_value_pair)
```

<a id="sym-1669268"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 385 · function

```
SubType & boost::icl::interval_base_map::erase(const element_type & key_value_pair)
```

Границы Ctags · строки 385–389

```
387 Вызывает icl::erase(*that(), key_value_pair)
388 Возвращает *that()
```

<a id="sym-1669269"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 392 · prototype

```
SubType & boost::icl::interval_base_map::erase(const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669336)

Комментарий исходника

```
Erase an \c interval_value_pair from the map.
```

<a id="sym-1669270"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 395 · function

```
SubType & boost::icl::interval_base_map::erase(const domain_type & key)
```

Границы Ctags · строки 395–398

```
397 Возвращает icl::erase(*that(), key)
```

<a id="sym-1669271"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 402 · prototype

```
SubType & boost::icl::interval_base_map::erase(const interval_type & inter_val)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669337)

Комментарий исходника

```
Erase all value pairs within the range of the 
interval <tt>inter_val</tt> from the map.
```

<a id="sym-1669272"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 407 · function

```
void boost::icl::interval_base_map::erase(iterator position)
```

Передаёт управление this->_map.erase с аргументами position. Сам вызов записан как отдельная инструкция.

AST · строки 407–407

```
407 Вызывает this->_map.erase(position)
```

<a id="sym-1669273"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 410 · function

```
void boost::icl::interval_base_map::erase(iterator first,iterator past)
```

Передаёт управление this->_map.erase с аргументами first, past. Сам вызов записан как отдельная инструкция.

AST · строки 410–410

```
410 Вызывает this->_map.erase(first, past)
```

<a id="sym-1669274"></a>

## boost::icl::interval_base_map::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 416 · function

```
void boost::icl::interval_base_map::add_intersection(SubType & section,const segment_type & interval_value_pair) const
```

AST · строки 416–420

```
418 Вызывает on_definedness<SubType, Traits::is_total> ::add_intersection(section, *that(), interval_value_pair)
```

<a id="sym-1669275"></a>

## boost::icl::interval_base_map::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 426 · function

```
SubType & boost::icl::interval_base_map::flip(const element_type & key_value_pair)
```

Границы Ctags · строки 426–429

```
428 Возвращает icl::flip(*that(), key_value_pair)
```

<a id="sym-1669276"></a>

## boost::icl::interval_base_map::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 432 · function

```
SubType & boost::icl::interval_base_map::flip(const segment_type & interval_value_pair)
```

Границы Ctags · строки 432–437

```
434 Вызывает on_total_absorbable<SubType, Traits::is_total, Traits::absorbs_identities> ::flip(*that(), interval_value_pair)
436 Возвращает *that()
```

<a id="sym-1669277"></a>

## boost::icl::interval_base_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 443 · function

```
iterator boost::icl::interval_base_map::lower_bound(const key_type & interval)
```

Возвращает результат _map.lower_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–444

```
444 Возвращает _map.lower_bound(interval)
```

<a id="sym-1669278"></a>

## boost::icl::interval_base_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 446 · function

```
iterator boost::icl::interval_base_map::upper_bound(const key_type & interval)
```

Возвращает результат _map.upper_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–447

```
447 Возвращает _map.upper_bound(interval)
```

<a id="sym-1669279"></a>

## boost::icl::interval_base_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 449 · function

```
const_iterator boost::icl::interval_base_map::lower_bound(const key_type & interval) const
```

Возвращает результат _map.lower_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–450

```
450 Возвращает _map.lower_bound(interval)
```

<a id="sym-1669280"></a>

## boost::icl::interval_base_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 452 · function

```
const_iterator boost::icl::interval_base_map::upper_bound(const key_type & interval) const
```

Возвращает результат _map.upper_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–453

```
453 Возвращает _map.upper_bound(interval)
```

<a id="sym-1669281"></a>

## boost::icl::interval_base_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 455 · function

```
std::pair<iterator,iterator> boost::icl::interval_base_map::equal_range(const key_type & interval)
```

AST · строки 455–459

```
457 Возвращает std::pair<iterator,iterator> (lower_bound(interval), upper_bound(interval))
```

<a id="sym-1669282"></a>

## boost::icl::interval_base_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 462 · function

```
std::pair<const_iterator,const_iterator> boost::icl::interval_base_map::equal_range(const key_type & interval) const
```

AST · строки 462–466

```
464 Возвращает std::pair<const_iterator,const_iterator> (lower_bound(interval), upper_bound(interval))
```

<a id="sym-1669283"></a>

## boost::icl::interval_base_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 468 · function

```
iterator boost::icl::interval_base_map::begin()
```

Возвращает результат _map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–468

```
468 Возвращает _map.begin()
```

<a id="sym-1669284"></a>

## boost::icl::interval_base_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 469 · function

```
iterator boost::icl::interval_base_map::end()
```

Возвращает результат _map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает _map.end()
```

<a id="sym-1669285"></a>

## boost::icl::interval_base_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 470 · function

```
const_iterator boost::icl::interval_base_map::begin() const
```

Возвращает результат _map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает _map.begin()
```

<a id="sym-1669286"></a>

## boost::icl::interval_base_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 471 · function

```
const_iterator boost::icl::interval_base_map::end() const
```

Возвращает результат _map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает _map.end()
```

<a id="sym-1669287"></a>

## boost::icl::interval_base_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 472 · function

```
reverse_iterator boost::icl::interval_base_map::rbegin()
```

Возвращает результат _map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–472

```
472 Возвращает _map.rbegin()
```

<a id="sym-1669288"></a>

## boost::icl::interval_base_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 473 · function

```
reverse_iterator boost::icl::interval_base_map::rend()
```

Возвращает результат _map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает _map.rend()
```

<a id="sym-1669289"></a>

## boost::icl::interval_base_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 474 · function

```
const_reverse_iterator boost::icl::interval_base_map::rbegin() const
```

Возвращает результат _map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает _map.rbegin()
```

<a id="sym-1669290"></a>

## boost::icl::interval_base_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 475 · function

```
const_reverse_iterator boost::icl::interval_base_map::rend() const
```

Возвращает результат _map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает _map.rend()
```

<a id="sym-1669291"></a>

## boost::icl::interval_base_map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 479 · prototype

```
iterator boost::icl::interval_base_map::_add(const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669326)

<a id="sym-1669292"></a>

## boost::icl::interval_base_map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 482 · prototype

```
iterator boost::icl::interval_base_map::_add(iterator prior_,const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669327)

<a id="sym-1669293"></a>

## boost::icl::interval_base_map::_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 485 · prototype

```
void boost::icl::interval_base_map::_subtract(const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669331)

<a id="sym-1669294"></a>

## boost::icl::interval_base_map::_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 487 · prototype

```
iterator boost::icl::interval_base_map::_insert(const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669333)

<a id="sym-1669295"></a>

## boost::icl::interval_base_map::_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 488 · prototype

```
iterator boost::icl::interval_base_map::_insert(iterator prior_,const segment_type & interval_value_pair)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669334)

<a id="sym-1669296"></a>

## boost::icl::interval_base_map::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 492 · prototype

```
void boost::icl::interval_base_map::add_segment(const interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669323)

<a id="sym-1669297"></a>

## boost::icl::interval_base_map::add_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 495 · prototype

```
void boost::icl::interval_base_map::add_main(interval_type & inter_val,const CodomainT & co_val,iterator & it_,const iterator & last_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669324)

<a id="sym-1669298"></a>

## boost::icl::interval_base_map::add_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 499 · prototype

```
void boost::icl::interval_base_map::add_rear(const interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669325)

<a id="sym-1669299"></a>

## boost::icl::interval_base_map::add_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 501 · prototype

```
void boost::icl::interval_base_map::add_front(const interval_type & inter_val,iterator & first_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669322)

<a id="sym-1669300"></a>

## boost::icl::interval_base_map::subtract_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 504 · prototype

```
void boost::icl::interval_base_map::subtract_front(const interval_type & inter_val,iterator & first_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669328)

<a id="sym-1669301"></a>

## boost::icl::interval_base_map::subtract_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 507 · prototype

```
void boost::icl::interval_base_map::subtract_main(const CodomainT & co_val,iterator & it_,const iterator & last_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669329)

<a id="sym-1669302"></a>

## boost::icl::interval_base_map::subtract_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 510 · prototype

```
void boost::icl::interval_base_map::subtract_rear(interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669330)

<a id="sym-1669303"></a>

## boost::icl::interval_base_map::insert_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 513 · prototype

```
void boost::icl::interval_base_map::insert_main(const interval_type &,const CodomainT &,iterator &,const iterator &)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669332)

<a id="sym-1669304"></a>

## boost::icl::interval_base_map::erase_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 514 · prototype

```
void boost::icl::interval_base_map::erase_rest(interval_type &,const CodomainT &,iterator &,const iterator &)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669335)

<a id="sym-1669305"></a>

## boost::icl::interval_base_map::total_add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 517 · function

```
void boost::icl::interval_base_map::total_add_intersection(SubType & section,const FragmentT & fragment) const
```

AST · строки 517–521

```
519 Обновляет section операцией += с *that()
520 Вызывает section.add(fragment)
```

<a id="sym-1669306"></a>

## boost::icl::interval_base_map::partial_add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 523 · function

```
void boost::icl::interval_base_map::partial_add_intersection(SubType & section,const segment_type & operand) const
```

AST · строки 523–542

```
525 Объявляет — interval_type inter_val = operand.first;
526 Если (icl::is_empty(inter_val))
527   Завершает вызов без значения
529 Объявляет — std::pair<const_iterator, const_iterator> exterior = equal_range(inter_val);
530 Если (exterior.first == exterior.second)
531   Завершает вызов без значения
533 Цикл — for(const_iterator it_=exterior.first; it_ != exterior.second; it_++)
535   Объявляет — interval_type common_interval = (*it_).first & inter_val;
536   Если (!icl::is_empty(common_interval))
538     Вызывает section.template _add<codomain_combine> (value_type(common_interval, (*it_).second) )
539     Вызывает section.template _add<codomain_intersect>(value_type(common_interval, operand.second))
```

<a id="sym-1669307"></a>

## boost::icl::interval_base_map::partial_add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 544 · function

```
void boost::icl::interval_base_map::partial_add_intersection(SubType & section,const element_type & operand) const
```

AST · строки 544–547

```
546 Вызывает partial_add_intersection(section, make_segment<type>(operand))
```

<a id="sym-1669308"></a>

## boost::icl::interval_base_map::gap_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 553 · function

```
iterator boost::icl::interval_base_map::gap_insert(iterator prior_,const interval_type & inter_val,const codomain_type & co_val)
```

AST · строки 553–560

```
557 Вызывает BOOST_ASSERT(this->_map.find(inter_val) == this->_map.end())
558 Вызывает BOOST_ASSERT((!on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable(co_val)))
559 Возвращает this->_map.insert(prior_, value_type(inter_val, version<Combiner>()(co_val)))
```

<a id="sym-1669309"></a>

## boost::icl::interval_base_map::add_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 564 · function

```
std::pair<iterator,bool> boost::icl::interval_base_map::add_at(const iterator & prior_,const interval_type & inter_val,const codomain_type & co_val)
```

AST · строки 564–580

```
568 Вызывает BOOST_ASSERT((!(on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable(co_val))))
570 Объявляет — iterator inserted_ = this->_map.insert(prior_, value_type(inter_val, Combiner::identity_element()));
573 Если ((*inserted_).first == inter_val && (*inserted_).second == Combiner::identity_element())
575   Вызывает Combiner()((*inserted_).second, co_val)
576   Возвращает std::pair<iterator,bool>(inserted_, true)
578 Иначе
579   Возвращает std::pair<iterator,bool>(inserted_, false)
```

<a id="sym-1669310"></a>

## boost::icl::interval_base_map::insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 583 · function

```
std::pair<iterator,bool> boost::icl::interval_base_map::insert_at(const iterator & prior_,const interval_type & inter_val,const codomain_type & co_val)
```

AST · строки 583–595

```
586 Объявляет — iterator inserted_ = this->_map.insert(prior_, value_type(inter_val, co_val));
589 Если (inserted_ == prior_)
590   Возвращает std::pair<iterator,bool>(inserted_, false)
591 Иначе
591   Если ((*inserted_).first == inter_val)
592     Возвращает std::pair<iterator,bool>(inserted_, true)
593   Иначе
594     Возвращает std::pair<iterator,bool>(inserted_, false)
```

<a id="sym-1669311"></a>

## boost::icl::interval_base_map::that

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 599 · function

```
sub_type * boost::icl::interval_base_map::that()
```

AST · строки 599–599

```
599 Возвращает static_cast<sub_type*>(this)
```

<a id="sym-1669312"></a>

## boost::icl::interval_base_map::that

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 600 · function

```
const sub_type * boost::icl::interval_base_map::that() const
```

AST · строки 600–600

```
600 Возвращает static_cast<const sub_type*>(this)
```

<a id="sym-1669313"></a>

## boost::icl::interval_base_map::on_invertible::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 617 · function

```
void boost::icl::interval_base_map::on_invertible::subtract(Type & object,const segment_type & operand)
```

AST · строки 617–618

```
618 Вызывает object.template _add<inverse_codomain_combine>(operand)
```

<a id="sym-1669314"></a>

## boost::icl::interval_base_map::on_invertible::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 627 · function

```
void boost::icl::interval_base_map::on_invertible::subtract(Type & object,const segment_type & operand)
```

AST · строки 627–628

```
628 Вызывает object.template _subtract<inverse_codomain_combine>(operand)
```

<a id="sym-1669315"></a>

## boost::icl::interval_base_map::on_definedness::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 642 · function

```
void boost::icl::interval_base_map::on_definedness::add_intersection(Type & section,const Type & object,const segment_type & operand)
```

Передаёт управление object.total_add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 642–644

```
644 Вызывает object.total_add_intersection(section, operand)
```

<a id="sym-1669316"></a>

## boost::icl::interval_base_map::on_definedness::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 650 · function

```
void boost::icl::interval_base_map::on_definedness::add_intersection(Type & section,const Type & object,const segment_type & operand)
```

Передаёт управление object.partial_add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 650–652

```
652 Вызывает object.partial_add_intersection(section, operand)
```

<a id="sym-1669317"></a>

## boost::icl::interval_base_map::on_codomain_model::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 672 · function

```
void boost::icl::interval_base_map::on_codomain_model::add(Type & intersection,interval_type & common_interval,const codomain_type & flip_value,const codomain_type & co_value)
```

AST · строки 672–679

```
675 Объявляет — codomain_type common_value = flip_value;
676 Вызывает inverse_codomain_intersect()(common_value, co_value)
677 Вызывает intersection.template _add<codomain_combine>(segment_type(common_interval, common_value))
```

<a id="sym-1669318"></a>

## boost::icl::interval_base_map::on_codomain_model::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 690 · function

```
void boost::icl::interval_base_map::on_codomain_model::add(Type & intersection,interval_type & common_interval,const codomain_type &,const codomain_type &)
```

AST · строки 690–696

```
693 Вызывает intersection.template _add<codomain_combine>(segment_type(common_interval, identity_element<codomain_type>::value()))
```

<a id="sym-1669319"></a>

## boost::icl::interval_base_map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 711 · function

```
void boost::icl::interval_base_map::on_total_absorbable::flip(Type & object,const typename Type::segment_type &)
```

Передаёт управление icl::clear с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 711–712

```
712 Вызывает icl::clear(object)
```

<a id="sym-1669320"></a>

## boost::icl::interval_base_map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 726 · function

```
void boost::icl::interval_base_map::on_total_absorbable::flip(Type & object,const segment_type & operand)
```

AST с фрагментами · строки 726–734

```
728 Обновляет object операцией += с operand
729 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename Type, it_, object) (*it_).
730 Записывает в second значение identity_element<codomain_type>::value()
732 Если (mpl::not_<is_interval_splitter<Type> >::value)
733   Вызывает icl::join(object)
```

<a id="sym-1669321"></a>

## boost::icl::interval_base_map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 752 · function

```
void boost::icl::interval_base_map::on_total_absorbable::flip(Type & object,const segment_type & interval_value_pair)
```

AST · строки 752–806

```
757 Объявляет — interval_type span = interval_value_pair.first;
758 Объявляет — std::pair<const_iterator, const_iterator> exterior = object.equal_range(span);
761 Объявляет — const_iterator first_ = exterior.first;
762 Объявляет — const_iterator end_ = exterior.second;
764 Объявляет — interval_type covered, left_over, common_interval;
765 Объявляет — const codomain_type& x_value = interval_value_pair.second;
766 Объявляет — const_iterator it_ = first_;
768 Объявляет — set_type eraser;
769 Объявляет — Type intersection;
771 Цикл с условием — while(it_ != end_ )
773   Объявляет — const codomain_type& co_value = (*it_).second;
774   Записывает в covered значение (*it_++).first
778   Записывает в left_over значение right_subtract(span, covered)
781   Записывает в common_interval значение span & covered
782   Если (!icl::is_empty(common_interval))
785     Вызывает icl::add(eraser, common_interval)
787     Вызывает on_codomain_model<Type, has_set_semantics<codomain_type>::value> ::add(intersection, common_interval, x_value, co_value)
791   Вызывает icl::add(object, value_type(left_over, x_value))
797   Записывает в span значение left_subtract(span, covered)
801 Вызывает icl::add(object, value_type(span, x_value))
804 Вызывает icl::erase(object, eraser)
805 Обновляет object операцией += с intersection
```

<a id="sym-1669322"></a>

## boost::icl::interval_base_map::add_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 817 · function

```
void boost::icl::interval_base_map::add_front(const interval_type & inter_val,iterator & first_)
```

AST · строки 817–838

```
824 Объявляет — interval_type left_resid = right_subtract((*first_).first, inter_val);
826 Если (!icl::is_empty(left_resid))
829   Объявляет — iterator prior_ = cyclic_prior(*this, first_);
830   Записывает в const_cast<interval_type&>((*first_).first) значение left_subtract((*first_).first, left_resid)
833   Вызывает this->_map.insert(prior_, segment_type(left_resid, (*first_).second))
```

<a id="sym-1669323"></a>

## boost::icl::interval_base_map::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 843 · function

```
void boost::icl::interval_base_map::add_segment(const interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

AST · строки 843–859

```
845 Объявляет — interval_type lead_gap = right_subtract(inter_val, (*it_).first);
846 Если (!icl::is_empty(lead_gap))
850   Объявляет — iterator prior_ = it_==this->_map.begin()? it_ : prior(it_);
851   Объявляет — iterator inserted_ = this->template gap_insert<Combiner>(prior_, lead_gap, co_val);
852   Вызывает that()->handle_inserted(prior_, inserted_)
857 Вызывает Combiner()((*it_).second, co_val)
858 Вызывает that()->template handle_left_combined<Combiner>(it_++)
```

<a id="sym-1669324"></a>

## boost::icl::interval_base_map::add_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 865 · function

```
void boost::icl::interval_base_map::add_main(interval_type & inter_val,const CodomainT & co_val,iterator & it_,const iterator & last_)
```

AST · строки 865–876

```
868 Объявляет — interval_type cur_interval;
869 Цикл с условием — while(it_!=last_)
871   Записывает в cur_interval значение (*it_).first
872   Вызывает add_segment<Combiner>(inter_val, co_val, it_)
874   Записывает в inter_val значение left_subtract(inter_val, cur_interval)
```

<a id="sym-1669325"></a>

## boost::icl::interval_base_map::add_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 881 · function

```
void boost::icl::interval_base_map::add_rear(const interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

AST · строки 881–930

```
883 Объявляет — iterator prior_ = cyclic_prior(*that(), it_);
884 Объявляет — interval_type cur_itv = (*it_).first ;
886 Объявляет — interval_type lead_gap = right_subtract(inter_val, cur_itv);
887 Если (!icl::is_empty(lead_gap))
890   Объявляет — iterator inserted_ = this->template gap_insert<Combiner>(prior_, lead_gap, co_val);
891   Вызывает that()->handle_inserted(prior_, inserted_)
894 Объявляет — interval_type end_gap = left_subtract(inter_val, cur_itv);
895 Если (!icl::is_empty(end_gap))
899   Вызывает Combiner()((*it_).second, co_val)
900   Вызывает that()->template gap_insert_at<Combiner>(it_, prior_, end_gap, co_val)
902 Иначе
905   Объявляет — interval_type right_resid = left_subtract(cur_itv, inter_val);
907   Если (icl::is_empty(right_resid))
911     Вызывает Combiner()((*it_).second, co_val)
912     Вызывает that()->template handle_preceeded_combined<Combiner>(prior_, it_)
914   Иначе
918     Записывает в const_cast<interval_type&>((*it_).first) значение right_subtract((*it_).first, right_resid)
923     Объявляет — iterator insertion_ = this->_map.insert(it_, value_type(right_resid, (*it_).second));
924     Вызывает that()->handle_reinserted(insertion_)
926     Вызывает Combiner()((*it_).second, co_val)
927     Вызывает that()->template handle_preceeded_combined<Combiner>(insertion_, it_)
```

<a id="sym-1669326"></a>

## boost::icl::interval_base_map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 940 · function

```
interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc>::iterator boost::icl::interval_base_map::_add(const segment_type & addend)
```

AST · строки 940–972

```
942 Операция — typedef typename on_absorbtion<type,Combiner, absorbs_identities<type>::value>::type on_absorbtion_;
945 Объявляет — const interval_type& inter_val = addend.first;
946 Если (icl::is_empty(inter_val))
947   Возвращает this->_map.end()
949 Объявляет — const codomain_type& co_val = addend.second;
950 Если (on_absorbtion_::is_absorbable(co_val))
951   Возвращает this->_map.end()
953 Объявляет — std::pair<iterator,bool> insertion = this->_map.insert(value_type(inter_val, version<Combiner>()(co_val)));
956 Если (insertion.second)
957   Возвращает that()->handle_inserted(insertion.first)
958 Иначе
961   Объявляет — iterator first_ = this->_map.lower_bound(inter_val), last_ = prior(this->_map.upper_bound(inter_val));
964   Объявляет — iterator it_ = first_;
965   Объявляет — interval_type rest_interval = inter_val;
967   Вызывает add_front (rest_interval, it_ )
968   Вызывает add_main<Combiner>(rest_interval, co_val, it_, last_)
969   Вызывает add_rear<Combiner>(rest_interval, co_val, it_ )
970   Возвращает it_
```

<a id="sym-1669327"></a>

## boost::icl::interval_base_map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 978 · function

```
interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc>::iterator boost::icl::interval_base_map::_add(iterator prior_,const segment_type & addend)
```

AST · строки 978–1009

```
980 Операция — typedef typename on_absorbtion<type,Combiner, absorbs_identities<type>::value>::type on_absorbtion_;
983 Объявляет — const interval_type& inter_val = addend.first;
984 Если (icl::is_empty(inter_val))
985   Возвращает prior_
987 Объявляет — const codomain_type& co_val = addend.second;
988 Если (on_absorbtion_::is_absorbable(co_val))
989   Возвращает prior_
991 Объявляет — std::pair<iterator,bool> insertion = add_at<Combiner>(prior_, inter_val, co_val);
994 Если (insertion.second)
995   Возвращает that()->handle_inserted(insertion.first)
996 Иначе
999   Объявляет — std::pair<iterator,iterator> overlap = equal_range(inter_val);
1000   Объявляет — iterator it_ = overlap.first, last_ = prior(overlap.second);
1002   Объявляет — interval_type rest_interval = inter_val;
1004   Вызывает add_front (rest_interval, it_ )
1005   Вызывает add_main<Combiner>(rest_interval, co_val, it_, last_)
1006   Вызывает add_rear<Combiner>(rest_interval, co_val, it_ )
1007   Возвращает it_
```

<a id="sym-1669328"></a>

## boost::icl::interval_base_map::subtract_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1017 · function

```
void boost::icl::interval_base_map::subtract_front(const interval_type & inter_val,iterator & it_)
```

AST · строки 1017–1029

```
1019 Объявляет — interval_type left_resid = right_subtract((*it_).first, inter_val);
1021 Если (!icl::is_empty(left_resid))
1023   Объявляет — iterator prior_ = cyclic_prior(*this, it_);
1024   Записывает в const_cast<interval_type&>((*it_).first) значение left_subtract((*it_).first, left_resid)
1025   Вызывает this->_map.insert(prior_, value_type(left_resid, (*it_).second))
```

<a id="sym-1669329"></a>

## boost::icl::interval_base_map::subtract_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1035 · function

```
void boost::icl::interval_base_map::subtract_main(const CodomainT & co_val,iterator & it_,const iterator & last_)
```

AST · строки 1035–1042

```
1037 Цикл с условием — while(it_ != last_)
1039   Вызывает Combiner()((*it_).second, co_val)
1040   Вызывает that()->template handle_left_combined<Combiner>(it_++)
```

<a id="sym-1669330"></a>

## boost::icl::interval_base_map::subtract_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1047 · function

```
void boost::icl::interval_base_map::subtract_rear(interval_type & inter_val,const CodomainT & co_val,iterator & it_)
```

AST · строки 1047–1063

```
1049 Объявляет — interval_type right_resid = left_subtract((*it_).first, inter_val);
1051 Если (icl::is_empty(right_resid))
1053   Вызывает Combiner()((*it_).second, co_val)
1054   Вызывает that()->template handle_combined<Combiner>(it_)
1056 Иначе
1058   Записывает в const_cast<interval_type&>((*it_).first) значение right_subtract((*it_).first, right_resid)
1059   Объявляет — iterator next_ = this->_map.insert(it_, value_type(right_resid, (*it_).second));
1060   Вызывает Combiner()((*it_).second, co_val)
1061   Вызывает that()->template handle_succeeded_combined<Combiner>(it_, next_)
```

<a id="sym-1669331"></a>

## boost::icl::interval_base_map::_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1071 · function

```
void boost::icl::interval_base_map::_subtract(const segment_type & minuend)
```

AST · строки 1071–1090

```
1073 Объявляет — interval_type inter_val = minuend.first;
1074 Если (icl::is_empty(inter_val))
1075   Завершает вызов без значения
1077 Объявляет — const codomain_type& co_val = minuend.second;
1078 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable(co_val))
1079   Завершает вызов без значения
1081 Объявляет — std::pair<iterator, iterator> exterior = equal_range(inter_val);
1082 Если (exterior.first == exterior.second)
1083   Завершает вызов без значения
1085 Объявляет — iterator last_ = prior(exterior.second);
1086 Объявляет — iterator it_ = exterior.first;
1087 Вызывает subtract_front (inter_val, it_ )
1088 Вызывает subtract_main <Combiner>( co_val, it_, last_)
1089 Вызывает subtract_rear <Combiner>(inter_val, co_val, it_ )
```

<a id="sym-1669332"></a>

## boost::icl::interval_base_map::insert_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1097 · function

```
void boost::icl::interval_base_map::insert_main(const interval_type & inter_val,const CodomainT & co_val,iterator & it_,const iterator & last_)
```

AST · строки 1097–1131

```
1100 Объявляет — iterator end_ = boost::next(last_);
1101 Объявляет — iterator prior_ = cyclic_prior(*this,it_), inserted_;
1102 Объявляет — interval_type rest_interval = inter_val, left_gap, cur_itv;
1103 Объявляет — interval_type last_interval = last_ ->first;
1105 Цикл с условием — while(it_ != end_ )
1107   Записывает в cur_itv значение (*it_).first
1108   Записывает в left_gap значение right_subtract(rest_interval, cur_itv)
1110   Если (!icl::is_empty(left_gap))
1112     Записывает в inserted_ значение this->_map.insert(prior_, value_type(left_gap, co_val))
1113     Записывает в it_ значение that()->handle_inserted(inserted_)
1117   Записывает в rest_interval значение left_subtract(rest_interval, cur_itv)
1118   Записывает в prior_ значение it_
1119   Операция — ++it_
1123 Объявляет — interval_type end_gap = left_subtract(rest_interval, last_interval);
1124 Если (!icl::is_empty(end_gap))
1126   Записывает в inserted_ значение this->_map.insert(prior_, value_type(end_gap, co_val))
1127   Записывает в it_ значение that()->handle_inserted(inserted_)
1129 Иначе
1130   Записывает в it_ значение prior_
```

<a id="sym-1669333"></a>

## boost::icl::interval_base_map::_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1137 · function

```
interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc>::iterator boost::icl::interval_base_map::_insert(const segment_type & addend)
```

AST · строки 1137–1161

```
1139 Объявляет — interval_type inter_val = addend.first;
1140 Если (icl::is_empty(inter_val))
1141   Возвращает this->_map.end()
1143 Объявляет — const codomain_type& co_val = addend.second;
1144 Если (on_codomain_absorbtion::is_absorbable(co_val))
1145   Возвращает this->_map.end()
1147 Объявляет — std::pair<iterator,bool> insertion = this->_map.insert(addend);
1149 Если (insertion.second)
1150   Возвращает that()->handle_inserted(insertion.first)
1151 Иначе
1154   Объявляет — iterator first_ = this->_map.lower_bound(inter_val), last_ = prior(this->_map.upper_bound(inter_val));
1157   Объявляет — iterator it_ = first_;
1158   Вызывает insert_main(inter_val, co_val, it_, last_)
1159   Возвращает it_
```

<a id="sym-1669334"></a>

## boost::icl::interval_base_map::_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1167 · function

```
interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc>::iterator boost::icl::interval_base_map::_insert(iterator prior_,const segment_type & addend)
```

AST · строки 1167–1189

```
1169 Объявляет — interval_type inter_val = addend.first;
1170 Если (icl::is_empty(inter_val))
1171   Возвращает prior_
1173 Объявляет — const codomain_type& co_val = addend.second;
1174 Если (on_codomain_absorbtion::is_absorbable(co_val))
1175   Возвращает prior_
1177 Объявляет — std::pair<iterator,bool> insertion = insert_at(prior_, inter_val, co_val);
1179 Если (insertion.second)
1180   Возвращает that()->handle_inserted(insertion.first)
1183 Объявляет — std::pair<iterator,iterator> overlap = equal_range(inter_val);
1184 Объявляет — iterator it_ = overlap.first, last_ = prior(overlap.second);
1186 Вызывает insert_main(inter_val, co_val, it_, last_)
1187 Возвращает it_
```

<a id="sym-1669335"></a>

## boost::icl::interval_base_map::erase_rest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1196 · function

```
void boost::icl::interval_base_map::erase_rest(interval_type & inter_val,const CodomainT & co_val,iterator & it_,const iterator & last_)
```

AST · строки 1196–1214

```
1200 Цикл с условием — while(it_ != last_)
1201   Если ((*it_).second == co_val)
1202     Вызывает this->_map.erase(it_++)
1203   Иначе
1203     Операция — it_++
1206 Если ((*it_).second == co_val)
1208   Объявляет — interval_type right_resid = left_subtract((*it_).first, inter_val);
1209   Если (icl::is_empty(right_resid))
1210     Вызывает this->_map.erase(it_)
1211   Иначе
1212     Записывает в const_cast<interval_type&>((*it_).first) значение right_resid
```

<a id="sym-1669336"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1218 · function

```
SubType & boost::icl::interval_base_map::erase(const segment_type & minuend)
```

AST · строки 1218–1273

```
1220 Объявляет — interval_type inter_val = minuend.first;
1221 Если (icl::is_empty(inter_val))
1222   Возвращает *that()
1224 Объявляет — const codomain_type& co_val = minuend.second;
1225 Если (on_codomain_absorbtion::is_absorbable(co_val))
1226   Возвращает *that()
1228 Объявляет — std::pair<iterator,iterator> exterior = equal_range(inter_val);
1229 Если (exterior.first == exterior.second)
1230   Возвращает *that()
1232 Объявляет — iterator first_ = exterior.first, end_ = exterior.second, last_ = cyclic_prior(*this, end_);
1234 Объявляет — iterator second_= first_;
1234 Операция — ++second_
1236 Если (first_ == last_)
1240   Объявляет — interval_type right_resid = left_subtract((*first_).first, inter_val);
1242   Если ((*first_).second == co_val)
1244     Объявляет — interval_type left_resid = right_subtract((*first_).first, inter_val);
1245     Если (!icl::is_empty(left_resid))
1247       Записывает в const_cast<interval_type&>((*first_).first) значение left_resid
1248       Если (!icl::is_empty(right_resid))
1249         Вызывает this->_map.insert(first_, value_type(right_resid, co_val))
1251     Иначе
1251       Если (!icl::is_empty(right_resid))
1252         Записывает в const_cast<interval_type&>((*first_).first) значение right_resid
1253       Иначе
1254         Вызывает this->_map.erase(first_)
1257 Иначе
1260   Если ((*first_).second == co_val)
1262     Объявляет — interval_type left_resid = right_subtract((*first_).first, inter_val);
1263     Если (icl::is_empty(left_resid))
1264       Вызывает this->_map.erase(first_)
1265     Иначе
1266       Записывает в const_cast<interval_type&>((*first_).first) значение left_resid
1269   Вызывает erase_rest(inter_val, co_val, second_, last_)
1272 Возвращает *that()
```

<a id="sym-1669337"></a>

## boost::icl::interval_base_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1280 · function

```
SubType & boost::icl::interval_base_map::erase(const interval_type & minuend)
```

AST · строки 1280–1324

```
1282 Если (icl::is_empty(minuend))
1283   Возвращает *that()
1285 Объявляет — std::pair<iterator, iterator> exterior = equal_range(minuend);
1286 Если (exterior.first == exterior.second)
1287   Возвращает *that()
1289 Объявляет — iterator first_ = exterior.first, end_ = exterior.second, last_ = prior(end_);
1293 Объявляет — interval_type left_resid = right_subtract((*first_).first, minuend);
1294 Объявляет — interval_type right_resid = left_subtract(last_ ->first, minuend);
1296 Если (first_ == last_ )
1297   Если (!icl::is_empty(left_resid))
1299     Записывает в const_cast<interval_type&>((*first_).first) значение left_resid
1300     Если (!icl::is_empty(right_resid))
1301       Вызывает this->_map.insert(first_, value_type(right_resid, (*first_).second))
1303   Иначе
1303     Если (!icl::is_empty(right_resid))
1304       Записывает в const_cast<interval_type&>((*first_).first) значение left_subtract((*first_).first, minuend)
1305     Иначе
1306       Вызывает this->_map.erase(first_)
1307 Иначе
1310   Объявляет — iterator second_= first_;
1310   Операция — ++second_
1312   Объявляет — iterator start_ = icl::is_empty(left_resid)? first_: second_;
1313   Объявляет — iterator stop_ = icl::is_empty(right_resid)? end_ : last_ ;
1314   Вызывает this->_map.erase(start_, stop_)
1316   Если (!icl::is_empty(left_resid))
1317     Записывает в const_cast<interval_type&>((*first_).first) значение left_resid
1319   Если (!icl::is_empty(right_resid))
1320     Записывает в const_cast<interval_type&>(last_ ->first) значение right_resid
1323 Возвращает *that()
```

<a id="sym-1669338"></a>

## boost::icl::is_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1337 · prototype

```
boost::icl::is_map::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669339"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1348 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(has_inverse<CodomainT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669340"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1359 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669341"></a>

## boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1370 · prototype

```
boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT(bool,value=(Traits::absorbs_identities))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669342"></a>

## boost::icl::is_total::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_map.hpp, строка 1381 · prototype

```
boost::icl::is_total::BOOST_STATIC_CONSTANT(bool,value=(Traits::is_total))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669343"></a>

## boost::icl::interval_base_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 155 · prototype

```
boost::icl::interval_base_set::BOOST_STATIC_CONSTANT(int,fineness=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669344"></a>

## boost::icl::interval_base_set::interval_base_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 162 · function

```
boost::icl::interval_base_set::interval_base_set()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1669345"></a>

## boost::icl::interval_base_set::interval_base_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 165 · function

```
boost::icl::interval_base_set::interval_base_set(const interval_base_set & src)
```

AST · строки 165–169

```
165 Инициализирует — : _set(src._set)
167 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
168 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669346"></a>

## boost::icl::interval_base_set::interval_base_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 177 · function

```
boost::icl::interval_base_set::interval_base_set(interval_base_set && src)
```

AST · строки 177–181

```
177 Инициализирует — : _set(boost::move(src._set))
179 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
180 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669347"></a>

## boost::icl::interval_base_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 184 · function

```
interval_base_set & boost::icl::interval_base_set::operator =(interval_base_set src)
```

Границы Ctags · строки 184–188

```
186 Записывает в this->_set значение boost::move(src._set)
187 Возвращает *this
```

<a id="sym-1669348"></a>

## boost::icl::interval_base_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 194 · function

```
interval_base_set & boost::icl::interval_base_set::operator =(const interval_base_set & src)
```

Границы Ctags · строки 194–198

```
196 Записывает в this->_set значение src._set
197 Возвращает *this
```

<a id="sym-1669349"></a>

## boost::icl::interval_base_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 203 · function

```
void boost::icl::interval_base_set::swap(interval_base_set & operand)
```

Передаёт управление _set.swap с аргументами operand._set. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает _set.swap(operand._set)
```

<a id="sym-1669350"></a>

## boost::icl::interval_base_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 209 · function

```
void boost::icl::interval_base_set::clear()
```

AST · строки 209–209

```
209 Вызывает icl::clear(*that())
```

<a id="sym-1669351"></a>

## boost::icl::interval_base_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 211 · function

```
bool boost::icl::interval_base_set::empty() const
```

AST · строки 211–211

```
211 Возвращает icl::is_empty(*that())
```

<a id="sym-1669352"></a>

## boost::icl::interval_base_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 217 · function

```
size_type boost::icl::interval_base_set::size() const
```

AST · строки 217–220

```
219 Возвращает icl::cardinality(*that())
```

<a id="sym-1669353"></a>

## boost::icl::interval_base_set::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 223 · function

```
std::size_t boost::icl::interval_base_set::iterative_size() const
```

Возвращает результат _set.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает _set.size()
```

<a id="sym-1669354"></a>

## boost::icl::interval_base_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 233 · function

```
const_iterator boost::icl::interval_base_set::find(const element_type & key_value) const
```

Возвращает результат icl::find с аргументами *this, key_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–237

```
235 Возвращает icl::find(*this, key_value)
```

<a id="sym-1669355"></a>

## boost::icl::interval_base_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 240 · function

```
const_iterator boost::icl::interval_base_set::find(const interval_type & key_interval) const
```

Возвращает результат this->_set.find с аргументами key_interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает this->_set.find(key_interval)
```

<a id="sym-1669356"></a>

## boost::icl::interval_base_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 250 · function

```
SubType & boost::icl::interval_base_set::add(const element_type & key)
```

Границы Ctags · строки 250–253

```
252 Возвращает icl::add(*that(), key)
```

<a id="sym-1669357"></a>

## boost::icl::interval_base_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 256 · function

```
SubType & boost::icl::interval_base_set::add(const segment_type & inter_val)
```

Границы Ctags · строки 256–260

```
258 Вызывает _add(inter_val)
259 Возвращает *that()
```

<a id="sym-1669358"></a>

## boost::icl::interval_base_set::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 265 · function

```
iterator boost::icl::interval_base_set::add(iterator prior_,const segment_type & inter_val)
```

Возвращает результат _add с аргументами prior_, inter_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает _add(prior_, inter_val)
```

<a id="sym-1669359"></a>

## boost::icl::interval_base_set::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 275 · function

```
SubType & boost::icl::interval_base_set::subtract(const element_type & key)
```

Границы Ctags · строки 275–278

```
277 Возвращает icl::subtract(*that(), key)
```

<a id="sym-1669360"></a>

## boost::icl::interval_base_set::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 281 · prototype

```
SubType & boost::icl::interval_base_set::subtract(const segment_type & inter_val)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669398)

Комментарий исходника

```
Subtract an interval of elements \c inter_val from the set
```

<a id="sym-1669361"></a>

## boost::icl::interval_base_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 287 · function

```
SubType & boost::icl::interval_base_set::insert(const element_type & key)
```

Возвращает результат add с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 287–290

```
289 Возвращает add(key)
```

<a id="sym-1669362"></a>

## boost::icl::interval_base_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 293 · function

```
SubType & boost::icl::interval_base_set::insert(const segment_type & inter_val)
```

Возвращает результат add с аргументами inter_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–296

```
295 Возвращает add(inter_val)
```

<a id="sym-1669363"></a>

## boost::icl::interval_base_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 301 · function

```
iterator boost::icl::interval_base_set::insert(iterator prior_,const segment_type & inter_val)
```

Возвращает результат add с аргументами prior_, inter_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает add(prior_, inter_val)
```

<a id="sym-1669364"></a>

## boost::icl::interval_base_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 312 · function

```
SubType & boost::icl::interval_base_set::erase(const element_type & key)
```

Возвращает результат subtract с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–315

```
314 Возвращает subtract(key)
```

<a id="sym-1669365"></a>

## boost::icl::interval_base_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 318 · function

```
SubType & boost::icl::interval_base_set::erase(const segment_type & inter_val)
```

Возвращает результат subtract с аргументами inter_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–321

```
320 Возвращает subtract(inter_val)
```

<a id="sym-1669366"></a>

## boost::icl::interval_base_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 324 · function

```
void boost::icl::interval_base_set::erase(iterator position)
```

Передаёт управление _set.erase с аргументами position. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает _set.erase(position)
```

<a id="sym-1669367"></a>

## boost::icl::interval_base_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 330 · function

```
void boost::icl::interval_base_set::erase(iterator first,iterator past)
```

Передаёт управление _set.erase с аргументами first, past. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает _set.erase(first, past)
```

<a id="sym-1669368"></a>

## boost::icl::interval_base_set::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 339 · function

```
SubType & boost::icl::interval_base_set::flip(const element_type & key)
```

Границы Ctags · строки 339–342

```
341 Возвращает icl::flip(*that(), key)
```

<a id="sym-1669369"></a>

## boost::icl::interval_base_set::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 345 · function

```
SubType & boost::icl::interval_base_set::flip(const segment_type & inter_val)
```

Границы Ctags · строки 345–348

```
347 Возвращает icl::flip(*that(), inter_val)
```

<a id="sym-1669370"></a>

## boost::icl::interval_base_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 354 · function

```
iterator boost::icl::interval_base_set::begin()
```

Возвращает результат _set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает _set.begin()
```

<a id="sym-1669371"></a>

## boost::icl::interval_base_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 355 · function

```
iterator boost::icl::interval_base_set::end()
```

Возвращает результат _set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает _set.end()
```

<a id="sym-1669372"></a>

## boost::icl::interval_base_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 356 · function

```
const_iterator boost::icl::interval_base_set::begin() const
```

Возвращает результат _set.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает _set.begin()
```

<a id="sym-1669373"></a>

## boost::icl::interval_base_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 357 · function

```
const_iterator boost::icl::interval_base_set::end() const
```

Возвращает результат _set.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает _set.end()
```

<a id="sym-1669374"></a>

## boost::icl::interval_base_set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 358 · function

```
reverse_iterator boost::icl::interval_base_set::rbegin()
```

Возвращает результат _set.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает _set.rbegin()
```

<a id="sym-1669375"></a>

## boost::icl::interval_base_set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 359 · function

```
reverse_iterator boost::icl::interval_base_set::rend()
```

Возвращает результат _set.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает _set.rend()
```

<a id="sym-1669376"></a>

## boost::icl::interval_base_set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 360 · function

```
const_reverse_iterator boost::icl::interval_base_set::rbegin() const
```

Возвращает результат _set.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает _set.rbegin()
```

<a id="sym-1669377"></a>

## boost::icl::interval_base_set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 361 · function

```
const_reverse_iterator boost::icl::interval_base_set::rend() const
```

Возвращает результат _set.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает _set.rend()
```

<a id="sym-1669378"></a>

## boost::icl::interval_base_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 363 · function

```
iterator boost::icl::interval_base_set::lower_bound(const value_type & interval)
```

Возвращает результат _set.lower_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–364

```
364 Возвращает _set.lower_bound(interval)
```

<a id="sym-1669379"></a>

## boost::icl::interval_base_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 366 · function

```
iterator boost::icl::interval_base_set::upper_bound(const value_type & interval)
```

Возвращает результат _set.upper_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–367

```
367 Возвращает _set.upper_bound(interval)
```

<a id="sym-1669380"></a>

## boost::icl::interval_base_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 369 · function

```
const_iterator boost::icl::interval_base_set::lower_bound(const value_type & interval) const
```

Возвращает результат _set.lower_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–370

```
370 Возвращает _set.lower_bound(interval)
```

<a id="sym-1669381"></a>

## boost::icl::interval_base_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 372 · function

```
const_iterator boost::icl::interval_base_set::upper_bound(const value_type & interval) const
```

Возвращает результат _set.upper_bound с аргументами interval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–373

```
373 Возвращает _set.upper_bound(interval)
```

<a id="sym-1669382"></a>

## boost::icl::interval_base_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 375 · function

```
std::pair<iterator,iterator> boost::icl::interval_base_set::equal_range(const key_type & interval)
```

AST · строки 375–379

```
377 Возвращает std::pair<iterator,iterator> (_set.lower_bound(interval), _set.upper_bound(interval))
```

<a id="sym-1669383"></a>

## boost::icl::interval_base_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 382 · function

```
std::pair<const_iterator,const_iterator> boost::icl::interval_base_set::equal_range(const key_type & interval) const
```

AST · строки 382–386

```
384 Возвращает std::pair<const_iterator,const_iterator> (_set.lower_bound(interval), _set.upper_bound(interval))
```

<a id="sym-1669384"></a>

## boost::icl::interval_base_set::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 389 · prototype

```
iterator boost::icl::interval_base_set::_add(const segment_type & addend)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669396)

<a id="sym-1669385"></a>

## boost::icl::interval_base_set::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 390 · prototype

```
iterator boost::icl::interval_base_set::_add(iterator prior,const segment_type & addend)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669397)

<a id="sym-1669386"></a>

## boost::icl::interval_base_set::add_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 393 · prototype

```
void boost::icl::interval_base_set::add_front(const interval_type & inter_val,iterator & first_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669392)

<a id="sym-1669387"></a>

## boost::icl::interval_base_set::add_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 394 · prototype

```
void boost::icl::interval_base_set::add_main(interval_type & inter_val,iterator & it_,const iterator & last_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669394)

<a id="sym-1669388"></a>

## boost::icl::interval_base_set::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 395 · prototype

```
void boost::icl::interval_base_set::add_segment(const interval_type & inter_val,iterator & it_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669393)

<a id="sym-1669389"></a>

## boost::icl::interval_base_set::add_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 396 · prototype

```
void boost::icl::interval_base_set::add_rear(const interval_type & inter_val,iterator & it_)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669395)

<a id="sym-1669390"></a>

## boost::icl::interval_base_set::that

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 399 · function

```
sub_type * boost::icl::interval_base_set::that()
```

AST · строки 399–399

```
399 Возвращает static_cast<sub_type*>(this)
```

<a id="sym-1669391"></a>

## boost::icl::interval_base_set::that

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 400 · function

```
const sub_type * boost::icl::interval_base_set::that() const
```

AST · строки 400–400

```
400 Возвращает static_cast<const sub_type*>(this)
```

<a id="sym-1669392"></a>

## boost::icl::interval_base_set::add_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 409 · function

```
void boost::icl::interval_base_set::add_front(const interval_type & inter_val,iterator & first_)
```

AST · строки 409–430

```
416 Объявляет — interval_type left_resid = right_subtract(*first_, inter_val);
418 Если (!icl::is_empty(left_resid))
421   Объявляет — iterator prior_ = cyclic_prior(*this, first_);
422   Записывает в const_cast<interval_type&>(*first_) значение left_subtract(*first_, left_resid)
424   Вызывает this->_set.insert(prior_, left_resid)
```

<a id="sym-1669393"></a>

## boost::icl::interval_base_set::add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 434 · function

```
void boost::icl::interval_base_set::add_segment(const interval_type & inter_val,iterator & it_)
```

AST · строки 434–445

```
436 Объявляет — interval_type lead_gap = right_subtract(inter_val, *it_);
437 Если (!icl::is_empty(lead_gap))
440   Вызывает this->_set.insert(cyclic_prior(*this, it_), lead_gap)
444 Операция — ++it_
```

<a id="sym-1669394"></a>

## boost::icl::interval_base_set::add_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 449 · function

```
void boost::icl::interval_base_set::add_main(interval_type & rest_interval,iterator & it_,const iterator & last_)
```

AST · строки 449–459

```
451 Объявляет — interval_type cur_interval;
452 Цикл с условием — while(it_ != last_)
454   Записывает в cur_interval значение *it_
455   Вызывает add_segment(rest_interval, it_)
457   Записывает в rest_interval значение left_subtract(rest_interval, cur_interval)
```

<a id="sym-1669395"></a>

## boost::icl::interval_base_set::add_rear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 463 · function

```
void boost::icl::interval_base_set::add_rear(const interval_type & inter_val,iterator & it_)
```

AST · строки 463–492

```
465 Объявляет — iterator prior_ = cyclic_prior(*this, it_);
466 Объявляет — interval_type cur_itv = *it_;
468 Объявляет — interval_type lead_gap = right_subtract(inter_val, cur_itv);
469 Если (!icl::is_empty(lead_gap))
472   Вызывает this->_set.insert(prior_, lead_gap)
474 Объявляет — interval_type end_gap = left_subtract(inter_val, cur_itv);
475 Если (!icl::is_empty(end_gap))
478   Записывает в it_ значение this->_set.insert(it_, end_gap)
479 Иначе
482   Объявляет — interval_type right_resid = left_subtract(cur_itv, inter_val);
484   Если (!icl::is_empty(right_resid))
488     Записывает в const_cast<interval_type&>(*it_) значение right_subtract(*it_, right_resid)
489     Записывает в it_ значение this->_set.insert(it_, right_resid)
```

<a id="sym-1669396"></a>

## boost::icl::interval_base_set::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 500 · function

```
interval_base_set<SubType,DomainT,Compare,Interval,Alloc>::iterator boost::icl::interval_base_set::_add(const segment_type & addend)
```

AST · строки 500–515

```
502 Операция — typedef typename interval_base_set<SubType,DomainT,Compare,Interval,Alloc>::iterator iterator;
503 Если (icl::is_empty(addend))
504   Возвращает this->_set.end()
506 Объявляет — std::pair<iterator,bool> insertion = this->_set.insert(addend);
508 Если (insertion.second)
509   Возвращает that()->handle_inserted(insertion.first)
510 Иначе
512   Объявляет — iterator last_ = prior(this->_set.upper_bound(addend));
513   Возвращает that()->add_over(addend, last_)
```

<a id="sym-1669397"></a>

## boost::icl::interval_base_set::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 520 · function

```
interval_base_set<SubType,DomainT,Compare,Interval,Alloc>::iterator boost::icl::interval_base_set::_add(iterator prior_,const segment_type & addend)
```

AST · строки 520–535

```
522 Операция — typedef typename interval_base_set<SubType,DomainT,Compare,Interval,Alloc>::iterator iterator;
523 Если (icl::is_empty(addend))
524   Возвращает prior_
526 Объявляет — iterator insertion = this->_set.insert(prior_, addend);
528 Если (*insertion == addend)
529   Возвращает that()->handle_inserted(insertion)
530 Иначе
532   Объявляет — iterator last_ = prior(this->_set.upper_bound(addend));
533   Возвращает that()->add_over(addend, last_)
```

<a id="sym-1669398"></a>

## boost::icl::interval_base_set::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 542 · function

```
SubType & boost::icl::interval_base_set::subtract(const segment_type & minuend)
```

AST · строки 542–569

```
544 Если (icl::is_empty(minuend))
545   Возвращает *that()
547 Объявляет — std::pair<iterator, iterator> exterior = equal_range(minuend);
548 Если (exterior.first == exterior.second)
549   Возвращает *that()
551 Объявляет — iterator first_ = exterior.first;
552 Объявляет — iterator end_ = exterior.second;
553 Объявляет — iterator last_ = prior(end_);
555 Объявляет — interval_type left_resid = right_subtract(*first_, minuend);
556 Объявляет — interval_type right_resid;
557 Если (first_ != end_)
558   Записывает в right_resid значение left_subtract(*last_ , minuend)
560 Вызывает this->_set.erase(first_, end_)
562 Если (!icl::is_empty(left_resid))
563   Вызывает this->_set.insert(left_resid)
565 Если (!icl::is_empty(right_resid))
566   Вызывает this->_set.insert(right_resid)
568 Возвращает *that()
```

<a id="sym-1669399"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 579 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669400"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_base_set.hpp, строка 587 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669401"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 22 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,static_open=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669402"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 23 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,static_left_open=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669403"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 24 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,static_right_open=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669404"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 25 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,static_closed=3)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669405"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 26 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,dynamic=4)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669406"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 27 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,undefined=5)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669407"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 29 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_open=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669408"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 30 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_left_open=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669409"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 31 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_right_open=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669410"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 32 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_closed=3)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669411"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 34 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_right=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669412"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 35 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_left=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669413"></a>

## boost::icl::interval_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 36 · prototype

```
boost::icl::interval_bounds::BOOST_STATIC_CONSTANT(bound_type,_all=3)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669414"></a>

## boost::icl::interval_bounds::interval_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 39 · function

```
boost::icl::interval_bounds::interval_bounds()
```

AST · строки 39–39

```
39 Инициализирует — :_bits()
39 Пустое тело функции.
```

<a id="sym-1669415"></a>

## boost::icl::interval_bounds::interval_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 40 · function

```
boost::icl::interval_bounds::interval_bounds(bound_type bounds)
```

AST · строки 40–40

```
40 Инициализирует — : _bits(bounds)
40 Пустое тело функции.
```

<a id="sym-1669416"></a>

## boost::icl::interval_bounds::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 41 · function

```
interval_bounds boost::icl::interval_bounds::all() const
```

Возвращает результат interval_bounds с аргументами _bits & _all . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает interval_bounds(_bits & _all )
```

<a id="sym-1669417"></a>

## boost::icl::interval_bounds::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 42 · function

```
interval_bounds boost::icl::interval_bounds::left() const
```

Возвращает результат interval_bounds с аргументами _bits & _left . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает interval_bounds(_bits & _left )
```

<a id="sym-1669418"></a>

## boost::icl::interval_bounds::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 43 · function

```
interval_bounds boost::icl::interval_bounds::right() const
```

Возвращает результат interval_bounds с аргументами _bits & _right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает interval_bounds(_bits & _right)
```

<a id="sym-1669419"></a>

## boost::icl::interval_bounds::reverse_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 44 · function

```
interval_bounds boost::icl::interval_bounds::reverse_left() const
```

AST · строки 44–44

```
44 Возвращает interval_bounds((bound_type(~_bits)>>1) & _right)
```

<a id="sym-1669420"></a>

## boost::icl::interval_bounds::reverse_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 45 · function

```
interval_bounds boost::icl::interval_bounds::reverse_right() const
```

AST · строки 45–45

```
45 Возвращает interval_bounds((bound_type(~_bits)<<1) & _left )
```

<a id="sym-1669421"></a>

## boost::icl::interval_bounds::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 47 · function

```
bound_type boost::icl::interval_bounds::bits() const
```

AST · строки 47–47

```
47 Возвращает _bits
```

<a id="sym-1669422"></a>

## boost::icl::interval_bounds::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 49 · function

```
interval_bounds boost::icl::interval_bounds::open()
```

Возвращает результат interval_bounds с аргументами _open. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает interval_bounds(_open)
```

<a id="sym-1669423"></a>

## boost::icl::interval_bounds::left_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 50 · function

```
interval_bounds boost::icl::interval_bounds::left_open()
```

Возвращает результат interval_bounds с аргументами _left_open. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает interval_bounds(_left_open)
```

<a id="sym-1669424"></a>

## boost::icl::interval_bounds::right_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 51 · function

```
interval_bounds boost::icl::interval_bounds::right_open()
```

Возвращает результат interval_bounds с аргументами _right_open. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает interval_bounds(_right_open)
```

<a id="sym-1669425"></a>

## boost::icl::interval_bounds::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 52 · function

```
interval_bounds boost::icl::interval_bounds::closed()
```

Возвращает результат interval_bounds с аргументами _closed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает interval_bounds(_closed)
```

<a id="sym-1669426"></a>

## boost::icl::bounded_value::bounded_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 66 · function

```
boost::icl::bounded_value::bounded_value(const domain_type & value,interval_bounds bound)
```

AST · строки 66–67

```
67 Инициализирует — : _value(value), _bound(bound)
67 Пустое тело функции.
```

<a id="sym-1669427"></a>

## boost::icl::bounded_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 69 · function

```
domain_type boost::icl::bounded_value::value() const
```

AST · строки 69–69

```
69 Возвращает _value
```

<a id="sym-1669428"></a>

## boost::icl::bounded_value::bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_bounds.hpp, строка 70 · function

```
interval_bounds boost::icl::bounded_value::bound() const
```

AST · строки 70–70

```
70 Возвращает _bound
```

<a id="sym-1669429"></a>

## boost::icl::interval_combine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_combining_style.hpp, строка 16 · prototype

```
boost::icl::interval_combine::BOOST_STATIC_CONSTANT(int,unknown=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669430"></a>

## boost::icl::interval_combine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_combining_style.hpp, строка 17 · prototype

```
boost::icl::interval_combine::BOOST_STATIC_CONSTANT(int,joining=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669431"></a>

## boost::icl::interval_combine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_combining_style.hpp, строка 18 · prototype

```
boost::icl::interval_combine::BOOST_STATIC_CONSTANT(int,separating=2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669432"></a>

## boost::icl::interval_combine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_combining_style.hpp, строка 19 · prototype

```
boost::icl::interval_combine::BOOST_STATIC_CONSTANT(int,splitting=3)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669433"></a>

## boost::icl::interval_combine::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_combining_style.hpp, строка 20 · prototype

```
boost::icl::interval_combine::BOOST_STATIC_CONSTANT(int,elemental=4)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669434"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 77 · function

```
boost::icl::interval_map::interval_map()
```

AST · строки 77–77

```
77 Инициализирует — : base_type()
77 Пустое тело функции.
```

<a id="sym-1669435"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 80 · function

```
boost::icl::interval_map::interval_map(const interval_map & src)
```

AST · строки 80–80

```
80 Инициализирует — : base_type(src)
80 Пустое тело функции.
```

<a id="sym-1669436"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 84 · function

```
boost::icl::interval_map::interval_map(const interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc> & src)
```

Передаёт управление this->assign с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
87 Вызывает this->assign(src)
```

<a id="sym-1669437"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 89 · function

```
boost::icl::interval_map::interval_map(const domain_mapping_type & base_pair)
```

AST · строки 89–90

```
89 Инициализирует — : base_type()
90 Вызывает this->add(base_pair)
```

<a id="sym-1669438"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 92 · function

```
boost::icl::interval_map::interval_map(const value_type & value_pair)
```

AST · строки 92–93

```
92 Инициализирует — : base_type()
93 Вызывает this->add(value_pair)
```

<a id="sym-1669439"></a>

## boost::icl::interval_map::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 98 · function

```
void boost::icl::interval_map::assign(const interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc> & src)
```

AST с фрагментами · строки 98–107

```
101 Операция — typedef interval_base_map<SubType,DomainT,CodomainT, Traits,Compare,Combine,Section,Interval,Alloc> base_map_type;
103 Вызывает this->clear()
104 Объявляет — iterator prior_ = this->_map.end();
105 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename base_map_type, it_, src)
106 Записывает в prior_ значение this->add(prior_, *it_)
```

<a id="sym-1669440"></a>

## boost::icl::interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 111 · function

```
interval_map & boost::icl::interval_map::operator =(const interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc> & src)
```

Границы Ctags · строки 111–117

```
115 Вызывает this->assign(src)
116 Возвращает *this
```

<a id="sym-1669441"></a>

## boost::icl::interval_map::interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 125 · function

```
boost::icl::interval_map::interval_map(interval_map && src)
```

AST · строки 125–127

```
126 Инициализирует — : base_type(boost::move(src))
127 Пустое тело функции.
```

<a id="sym-1669442"></a>

## boost::icl::interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 130 · function

```
interval_map & boost::icl::interval_map::operator =(interval_map src)
```

Границы Ctags · строки 130–134

```
132 Вызывает base_type::operator=(boost::move(src))
133 Возвращает *this
```

<a id="sym-1669443"></a>

## boost::icl::interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 140 · function

```
interval_map & boost::icl::interval_map::operator =(const interval_map & src)
```

Границы Ctags · строки 140–144

```
142 Вызывает base_type::operator=(src)
143 Возвращает *this
```

<a id="sym-1669444"></a>

## boost::icl::interval_map::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 154 · function

```
iterator boost::icl::interval_map::handle_inserted(iterator it_)
```

Возвращает результат segmental::join_neighbours с аргументами *this, it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает segmental::join_neighbours(*this, it_)
```

<a id="sym-1669445"></a>

## boost::icl::interval_map::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 159 · function

```
void boost::icl::interval_map::handle_inserted(iterator prior_,iterator it_)
```

AST · строки 159–163

```
161 Если (prior_ != this->_map.end() && segmental::joinable(*this, prior_, it_))
162   Вызывает segmental::join_on_right(*this, prior_, it_)
```

<a id="sym-1669446"></a>

## boost::icl::interval_map::handle_left_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 166 · function

```
void boost::icl::interval_map::handle_left_combined(iterator it_)
```

AST · строки 166–172

```
168 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
169   Вызывает this->_map.erase(it_)
170 Иначе
171   Вызывает segmental::join_left(*this, it_)
```

<a id="sym-1669447"></a>

## boost::icl::interval_map::handle_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 175 · function

```
void boost::icl::interval_map::handle_combined(iterator it_)
```

AST · строки 175–181

```
177 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
178   Вызывает this->_map.erase(it_)
179 Иначе
180   Вызывает segmental::join_neighbours(*this, it_)
```

<a id="sym-1669448"></a>

## boost::icl::interval_map::handle_preceeded_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 184 · function

```
void boost::icl::interval_map::handle_preceeded_combined(iterator prior_,iterator & it_)
```

AST · строки 184–193

```
186 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
188   Вызывает this->_map.erase(it_)
189   Записывает в it_ значение prior_
191 Иначе
192   Вызывает segmental::join_neighbours(*this, it_)
```

<a id="sym-1669449"></a>

## boost::icl::interval_map::handle_succeeded_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 196 · function

```
void boost::icl::interval_map::handle_succeeded_combined(iterator it_,iterator next_)
```

AST · строки 196–208

```
198 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
200   Вызывает this->_map.erase(it_)
201   Вызывает segmental::join_right(*this, next_)
203 Иначе
205   Вызывает segmental::join_left(*this, it_)
206   Вызывает segmental::join_neighbours(*this, next_)
```

<a id="sym-1669450"></a>

## boost::icl::interval_map::handle_reinserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 212 · function

```
void boost::icl::interval_map::handle_reinserted(iterator insertion_)
```

Передаёт управление segmental::join_right с аргументами *this, insertion_. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает segmental::join_right(*this, insertion_)
```

<a id="sym-1669451"></a>

## boost::icl::interval_map::gap_insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 219 · function

```
void boost::icl::interval_map::gap_insert_at(iterator & it_,iterator prior_,const interval_type & end_gap,const codomain_type & co_val)
```

AST · строки 219–234

```
222 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
224   Вызывает this->_map.erase(it_)
225   Записывает в it_ значение this->template gap_insert<Combiner>(prior_, end_gap, co_val)
226   Вызывает segmental::join_right(*this, it_)
228 Иначе
230   Вызывает segmental::join_left(*this, it_)
231   Объявляет — iterator inserted_ = this->template gap_insert<Combiner>(it_, end_gap, co_val);
232   Записывает в it_ значение segmental::join_neighbours(*this, inserted_)
```

<a id="sym-1669452"></a>

## boost::icl::is_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 246 · prototype

```
boost::icl::is_map::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669453"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 253 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(has_inverse<CodomainT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669454"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 261 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669455"></a>

## boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 268 · prototype

```
boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT(bool,value=(Traits::absorbs_identities))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669456"></a>

## boost::icl::is_total::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 275 · prototype

```
boost::icl::is_total::BOOST_STATIC_CONSTANT(bool,value=(Traits::is_total))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669457"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_map.hpp, строка 285 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_INTERVAL_MAP_HPP_JOFA_080705
```

AST · строки 285–290

```
287 Возвращает "itv_map<"+ type_to_string<DomainT>::apply() + "," + type_to_string<CodomainT>::apply() + "," + type_to_string<Traits>::apply() + ">"
```

<a id="sym-1669458"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 95 · function

```
boost::icl::interval_set::interval_set()
```

AST · строки 95–95

```
95 Инициализирует — : base_type()
95 Пустое тело функции.
```

<a id="sym-1669459"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 98 · function

```
boost::icl::interval_set::interval_set(const interval_set & src)
```

AST · строки 98–98

```
98 Инициализирует — : base_type(src)
98 Пустое тело функции.
```

<a id="sym-1669460"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 102 · function

```
boost::icl::interval_set::interval_set(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Передаёт управление this->assign с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 102–106

```
105 Вызывает this->assign(src)
```

<a id="sym-1669461"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 109 · function

```
boost::icl::interval_set::interval_set(const domain_type & value)
```

AST · строки 109–110

```
109 Инициализирует — : base_type()
110 Вызывает this->add(interval_type(value))
```

<a id="sym-1669462"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 113 · function

```
boost::icl::interval_set::interval_set(const interval_type & itv)
```

AST · строки 113–116

```
113 Инициализирует — : base_type()
115 Вызывает this->add(itv)
```

<a id="sym-1669463"></a>

## boost::icl::interval_set::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 120 · function

```
void boost::icl::interval_set::assign(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

AST с фрагментами · строки 120–128

```
122 Операция — typedef interval_base_set<SubType,DomainT,Compare,Interval,Alloc> base_set_type;
123 Вызывает this->clear()
125 Объявляет — iterator prior_ = this->_set.end();
126 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename base_set_type, it_, src)
127 Записывает в prior_ значение this->add(prior_, *it_)
```

<a id="sym-1669464"></a>

## boost::icl::interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 132 · function

```
interval_set & boost::icl::interval_set::operator =(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Границы Ctags · строки 132–137

```
135 Вызывает this->assign(src)
136 Возвращает *this
```

<a id="sym-1669465"></a>

## boost::icl::interval_set::interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 145 · function

```
boost::icl::interval_set::interval_set(interval_set && src)
```

AST · строки 145–147

```
146 Инициализирует — : base_type(boost::move(src))
147 Пустое тело функции.
```

<a id="sym-1669466"></a>

## boost::icl::interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 150 · function

```
interval_set & boost::icl::interval_set::operator =(interval_set src)
```

Границы Ctags · строки 150–154

```
152 Вызывает base_type::operator=(boost::move(src))
153 Возвращает *this
```

<a id="sym-1669467"></a>

## boost::icl::interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 159 · function

```
interval_set & boost::icl::interval_set::operator =(const interval_set & src)
```

Границы Ctags · строки 159–163

```
161 Вызывает base_type::operator=(src)
162 Возвращает *this
```

<a id="sym-1669468"></a>

## boost::icl::interval_set::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 173 · function

```
iterator boost::icl::interval_set::handle_inserted(iterator it_)
```

Возвращает результат segmental::join_neighbours с аргументами *this, it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает segmental::join_neighbours(*this, it_)
```

<a id="sym-1669469"></a>

## boost::icl::interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 178 · function

```
iterator boost::icl::interval_set::add_over(const interval_type & addend,iterator last_)
```

AST · строки 178–182

```
180 Объявляет — iterator joined_ = segmental::join_under(*this, addend, last_);
181 Возвращает segmental::join_neighbours(*this, joined_)
```

<a id="sym-1669470"></a>

## boost::icl::interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 184 · function

```
iterator boost::icl::interval_set::add_over(const interval_type & addend)
```

AST · строки 184–188

```
186 Объявляет — iterator joined_ = segmental::join_under(*this, addend);
187 Возвращает segmental::join_neighbours(*this, joined_)
```

<a id="sym-1669471"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 200 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669472"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 207 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669473"></a>

## boost::icl::is_interval_joiner::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 214 · prototype

```
boost::icl::is_interval_joiner::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669474"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_set.hpp, строка 224 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_INTERVAL_SET_HPP_JOFA_990223
```

AST · строки 224–225

```
225 Возвращает "itv_set<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669475"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_traits.hpp, строка 34 · prototype

```
Type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669476"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_traits.hpp, строка 36 · prototype

```
domain_type boost::icl::interval_traits::upper(const Type & inter_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669477"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/interval_traits.hpp, строка 37 · prototype

```
domain_type boost::icl::interval_traits::lower(const Type & inter_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669478"></a>

## boost::icl::add_iterator::add_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 30 · function

```
boost::icl::add_iterator::add_iterator(ContainerT & cont,typename ContainerT::iterator iter)
```

AST · строки 30–31

```
31 Инициализирует — : _cont(&cont), _iter(iter)
31 Пустое тело функции.
```

<a id="sym-1669479"></a>

## boost::icl::add_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 35 · function

```
add_iterator & boost::icl::add_iterator::operator =(typename ContainerT::const_reference value)
```

Границы Ctags · строки 35–41

```
37 Записывает в _iter значение icl::add(*_cont, _iter, value)
38 Если (_iter != _cont->end())
39   Операция — ++_iter
40 Возвращает *this
```

<a id="sym-1669480"></a>

## boost::icl::add_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 43 · function

```
add_iterator & boost::icl::add_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 43–43

```
43 Возвращает *this
```

<a id="sym-1669481"></a>

## boost::icl::add_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 44 · function

```
add_iterator & boost::icl::add_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 44–44

```
44 Возвращает *this
```

<a id="sym-1669482"></a>

## boost::icl::add_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 45 · function

```
add_iterator & boost::icl::add_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–45

```
45 Возвращает *this
```

<a id="sym-1669483"></a>

## boost::icl::adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 55 · function

```
add_iterator<ContainerT> boost::icl::adder(ContainerT & cont,IteratorT iter_)
```

AST с фрагментами · строки 55–58

```
57 Возвращает add_iterator<ContainerT>(cont, typename ContainerT::iterator(iter_))
```

<a id="sym-1669484"></a>

## boost::icl::insert_iterator::insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 74 · function

```
boost::icl::insert_iterator::insert_iterator(ContainerT & cont,typename ContainerT::iterator iter)
```

AST · строки 74–75

```
75 Инициализирует — : _cont(&cont), _iter(iter)
75 Пустое тело функции.
```

<a id="sym-1669485"></a>

## boost::icl::insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 79 · function

```
insert_iterator & boost::icl::insert_iterator::operator =(typename ContainerT::const_reference value)
```

Границы Ctags · строки 79–85

```
81 Записывает в _iter значение _cont->insert(_iter, value)
82 Если (_iter != _cont->end())
83   Операция — ++_iter
84 Возвращает *this
```

<a id="sym-1669486"></a>

## boost::icl::insert_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 87 · function

```
insert_iterator & boost::icl::insert_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 87–87

```
87 Возвращает *this
```

<a id="sym-1669487"></a>

## boost::icl::insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 88 · function

```
insert_iterator & boost::icl::insert_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 88–88

```
88 Возвращает *this
```

<a id="sym-1669488"></a>

## boost::icl::insert_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 89 · function

```
insert_iterator & boost::icl::insert_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 89–89

```
89 Возвращает *this
```

<a id="sym-1669489"></a>

## boost::icl::inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/iterator.hpp, строка 99 · function

```
insert_iterator<ContainerT> boost::icl::inserter(ContainerT & cont,IteratorT iter_)
```

AST с фрагментами · строки 99–102

```
101 Возвращает insert_iterator<ContainerT>(cont, typename ContainerT::iterator(iter_))
```

<a id="sym-1669490"></a>

## boost::icl::left_open_interval::left_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 37 · function

```
boost::icl::left_open_interval::left_open_interval()
```

AST · строки 37–42

```
38 Инициализирует — : _lwb(identity_element<DomainT>::value()), _upb(identity_element<DomainT>::value())
40 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
41 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669491"></a>

## boost::icl::left_open_interval::left_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 47 · function

```
boost::icl::left_open_interval::left_open_interval(const DomainT & val)
```

AST · строки 47–57

```
48 Инициализирует — : _lwb(predecessor<DomainT,domain_compare>::apply(val)), _upb(val)
50 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
51 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
54 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
55 Вызывает BOOST_ASSERT((numeric_minimum<DomainT, domain_compare, is_numeric<DomainT>::value > ::is_less_than(val) ))
```

<a id="sym-1669492"></a>

## boost::icl::left_open_interval::left_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 60 · function

```
boost::icl::left_open_interval::left_open_interval(const DomainT & low,const DomainT & up)
```

AST · строки 60–65

```
60 Инициализирует — : _lwb(low), _upb(up)
63 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
64 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669493"></a>

## boost::icl::left_open_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 67 · function

```
DomainT boost::icl::left_open_interval::lower() const
```

AST · строки 67–67

```
67 Возвращает _lwb
```

<a id="sym-1669494"></a>

## boost::icl::left_open_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 68 · function

```
DomainT boost::icl::left_open_interval::upper() const
```

AST · строки 68–68

```
68 Возвращает _upb
```

<a id="sym-1669495"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 85 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает interval_type(lo, up)
```

<a id="sym-1669496"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 90 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает inter_val.lower()
```

<a id="sym-1669497"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 91 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает inter_val.upper()
```

<a id="sym-1669498"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 102 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::static_left_open)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669499"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 108 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_LEFT_OPEN_INTERVAL_HPP_JOFA_100930
```

AST · строки 108–109

```
109 Возвращает "(I]<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669500"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/left_open_interval.hpp, строка 115 · function

```
std::size_t boost::icl::value_size::apply(const icl::left_open_interval<DomainT> &)
```

AST · строки 115–116

```
116 Возвращает 2
```

<a id="sym-1669501"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 50 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_MAP_HPP_JOFA_070519
```

AST · строки 50–50

```
50 Возвращает "@0"
```

<a id="sym-1669502"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 59 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_MAP_HPP_JOFA_070519
```

AST · строки 59–59

```
59 Возвращает "e0"
```

<a id="sym-1669503"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 68 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_MAP_HPP_JOFA_070519
```

AST · строки 68–68

```
68 Возвращает "^0"
```

<a id="sym-1669504"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 77 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_MAP_HPP_JOFA_070519
```

AST · строки 77–77

```
77 Возвращает "e^0"
```

<a id="sym-1669505"></a>

## boost::icl::map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 130 · prototype

```
boost::icl::map::BOOST_STATIC_CONSTANT(bool,_total=(Traits::is_total))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669506"></a>

## boost::icl::map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 131 · prototype

```
boost::icl::map::BOOST_STATIC_CONSTANT(bool,_absorbs=(Traits::absorbs_identities))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669507"></a>

## boost::icl::map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 132 · prototype

```
boost::icl::map::BOOST_STATIC_CONSTANT(bool,total_invertible=(mpl::and_<is_total<type>,has_inverse<codomain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669508"></a>

## boost::icl::map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 151 · prototype

```
boost::icl::map::BOOST_STATIC_CONSTANT(bool,is_total_invertible=(Traits::is_total && has_inverse<codomain_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669509"></a>

## boost::icl::map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 155 · prototype

```
boost::icl::map::BOOST_STATIC_CONSTANT(int,fineness=4)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669510"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 161 · function

```
boost::icl::map::map()
```

AST · строки 161–167

```
163 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
164 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
165 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
166 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669511"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 169 · function

```
boost::icl::map::map(const key_compare & comp)
```

AST · строки 169–169

```
169 Инициализирует — : base_type(comp)
169 Пустое тело функции.
```

<a id="sym-1669512"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 172 · function

```
boost::icl::map::map(InputIterator first,InputIterator past)
```

AST · строки 172–173

```
173 Инициализирует — : base_type(first,past)
173 Пустое тело функции.
```

<a id="sym-1669513"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 176 · function

```
boost::icl::map::map(InputIterator first,InputIterator past,const key_compare & comp)
```

AST · строки 176–178

```
177 Инициализирует — : base_type(first,past,comp)
178 Пустое тело функции.
```

<a id="sym-1669514"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 180 · function

```
boost::icl::map::map(const map & src)
```

AST · строки 180–187

```
181 Инициализирует — : base_type(src)
183 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
184 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
185 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
186 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669515"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 189 · function

```
boost::icl::map::map(const element_type & key_value_pair)
```

AST · строки 189–192

```
189 Инициализирует — : base_type::map()
191 Вызывает insert(key_value_pair)
```

<a id="sym-1669516"></a>

## boost::icl::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 199 · function

```
boost::icl::map::map(map && src)
```

AST · строки 199–206

```
200 Инициализирует — : base_type(boost::move(src))
202 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
203 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
204 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<CodomainT>))
205 Вызывает BOOST_CONCEPT_ASSERT((EqualComparableConcept<CodomainT>))
```

<a id="sym-1669517"></a>

## boost::icl::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 208 · function

```
map & boost::icl::map::operator =(map src)
```

Границы Ctags · строки 208–212

```
210 Вызывает base_type::operator=(boost::move(src))
211 Возвращает *this
```

<a id="sym-1669518"></a>

## boost::icl::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 216 · function

```
map & boost::icl::map::operator =(const map & src)
```

Границы Ctags · строки 216–220

```
218 Вызывает base_type::operator=(src)
219 Возвращает *this
```

<a id="sym-1669519"></a>

## boost::icl::map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 224 · function

```
void boost::icl::map::swap(map & src)
```

Передаёт управление base_type::swap с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает base_type::swap(src)
```

<a id="sym-1669520"></a>

## boost::icl::map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 257 · function

```
bool boost::icl::map::contains(const SubObject & sub) const
```

Возвращает результат icl::contains с аргументами *this, sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–258

```
258 Возвращает icl::contains(*this, sub)
```

<a id="sym-1669521"></a>

## boost::icl::map::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 260 · function

```
bool boost::icl::map::within(const map & super) const
```

Возвращает результат icl::contains с аргументами super, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–261

```
261 Возвращает icl::contains(super, *this)
```

<a id="sym-1669522"></a>

## boost::icl::map::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 269 · function

```
std::size_t boost::icl::map::iterative_size() const
```

Возвращает результат base_type::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает base_type::size()
```

<a id="sym-1669523"></a>

## boost::icl::map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 276 · function

```
codomain_type boost::icl::map::operator ()(const domain_type & key) const
```

AST · строки 276–281

```
278 Объявляет — const_iterator it = find(key);
279 Возвращает it==end() ? identity_element<codomain_type>::value() : it->second
```

<a id="sym-1669524"></a>

## boost::icl::map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 290 · function

```
map & boost::icl::map::add(const value_type & value_pair)
```

Границы Ctags · строки 290–293

```
292 Возвращает _add<codomain_combine>(value_pair)
```

<a id="sym-1669525"></a>

## boost::icl::map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 297 · function

```
iterator boost::icl::map::add(iterator prior,const value_type & value_pair)
```

AST · строки 297–300

```
299 Возвращает _add<codomain_combine>(prior, value_pair)
```

<a id="sym-1669526"></a>

## boost::icl::map::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 307 · function

```
map & boost::icl::map::subtract(const element_type & value_pair)
```

Границы Ctags · строки 307–312

```
309 Вызывает on_invertible<type, is_total_invertible> ::subtract(*this, value_pair)
311 Возвращает *this
```

<a id="sym-1669527"></a>

## boost::icl::map::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 314 · function

```
map & boost::icl::map::subtract(const domain_type & key)
```

Границы Ctags · строки 314–318

```
316 Вызывает icl::erase(*this, key)
317 Возвращает *this
```

<a id="sym-1669528"></a>

## boost::icl::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 323 · function

```
std::pair<iterator,bool> boost::icl::map::insert(const value_type & value_pair)
```

AST · строки 323–329

```
325 Если (on_identity_absorbtion::is_absorbable(value_pair.second))
326   Возвращает std::pair<iterator,bool>(end(),true)
327 Иначе
328   Возвращает base_type::insert(value_pair)
```

<a id="sym-1669529"></a>

## boost::icl::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 331 · function

```
iterator boost::icl::map::insert(iterator prior,const value_type & value_pair)
```

AST · строки 331–337

```
333 Если (on_identity_absorbtion::is_absorbable(value_pair.second))
334   Возвращает end()
335 Иначе
336   Возвращает base_type::insert(prior, value_pair)
```

<a id="sym-1669530"></a>

## boost::icl::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 340 · function

```
iterator boost::icl::map::insert(Iterator first,Iterator last)
```

AST · строки 340–345

```
342 Объявляет — iterator prior = end(), it = first;
343 Цикл с условием — while(it != last)
344   Записывает в prior значение this->insert(prior, *it++)
```

<a id="sym-1669531"></a>

## boost::icl::map::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 348 · function

```
map & boost::icl::map::set(const element_type & key_value_pair)
```

Возвращает результат icl::set_at с аргументами *this, key_value_pair. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 348–351

```
350 Возвращает icl::set_at(*this, key_value_pair)
```

<a id="sym-1669532"></a>

## boost::icl::map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 355 · function

```
size_type boost::icl::map::erase(const element_type & key_value_pair)
```

Возвращает результат icl::erase с аргументами *this, key_value_pair. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает icl::erase(*this, key_value_pair)
```

<a id="sym-1669533"></a>

## boost::icl::map::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 364 · function

```
void boost::icl::map::add_intersection(map & section,const element_type & key_value_pair) const
```

AST · строки 364–368

```
366 Вызывает on_definedness<type, Traits::is_total> ::add_intersection(section, *this, key_value_pair)
```

<a id="sym-1669534"></a>

## boost::icl::map::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 374 · function

```
map & boost::icl::map::flip(const element_type & operand)
```

Границы Ctags · строки 374–378

```
376 Вызывает on_total_absorbable<type,_total,_absorbs>::flip(*this, operand)
377 Возвращает *this
```

<a id="sym-1669535"></a>

## boost::icl::map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 382 · prototype

```
map & boost::icl::map::_add(const element_type & value_pair)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669536"></a>

## boost::icl::map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 385 · prototype

```
iterator boost::icl::map::_add(iterator prior,const element_type & value_pair)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669537"></a>

## boost::icl::map::_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 388 · prototype

```
map & boost::icl::map::_subtract(const element_type & value_pair)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669538"></a>

## boost::icl::map::total_add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 391 · function

```
void boost::icl::map::total_add_intersection(type & section,const FragmentT & fragment) const
```

AST · строки 391–395

```
393 Обновляет section операцией += с *this
394 Вызывает section.add(fragment)
```

<a id="sym-1669539"></a>

## boost::icl::map::partial_add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 397 · function

```
void boost::icl::map::partial_add_intersection(type & section,const element_type & operand) const
```

AST · строки 397–405

```
399 Объявляет — const_iterator it_ = find(operand.first);
400 Если (it_ != end())
402   Вызывает section.template _add<codomain_combine >(*it_)
403   Вызывает section.template _add<codomain_intersect>(operand)
```

<a id="sym-1669540"></a>

## boost::icl::map::on_invertible::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 419 · function

```
void boost::icl::map::on_invertible::subtract(Type & object,const element_type & operand)
```

AST · строки 419–420

```
420 Вызывает object.template _add<inverse_codomain_combine>(operand)
```

<a id="sym-1669541"></a>

## boost::icl::map::on_invertible::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 429 · function

```
void boost::icl::map::on_invertible::subtract(Type & object,const element_type & operand)
```

AST · строки 429–430

```
430 Вызывает object.template _subtract<inverse_codomain_combine>(operand)
```

<a id="sym-1669542"></a>

## boost::icl::map::on_definedness::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 444 · function

```
void boost::icl::map::on_definedness::add_intersection(Type & section,const Type & object,const element_type & operand)
```

Передаёт управление object.total_add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 444–446

```
446 Вызывает object.total_add_intersection(section, operand)
```

<a id="sym-1669543"></a>

## boost::icl::map::on_definedness::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 452 · function

```
void boost::icl::map::on_definedness::add_intersection(Type & section,const Type & object,const element_type & operand)
```

Передаёт управление object.partial_add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 452–454

```
454 Вызывает object.partial_add_intersection(section, operand)
```

<a id="sym-1669544"></a>

## boost::icl::map::on_codomain_model::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 468 · function

```
void boost::icl::map::on_codomain_model::subtract(Type &,typename Type::iterator it_,const typename Type::codomain_type &)
```

AST · строки 468–470

```
470 Записывает в (*it_).second значение identity_element<typename Type::codomain_type>::value()
```

<a id="sym-1669545"></a>

## boost::icl::map::on_codomain_model::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 476 · function

```
void boost::icl::map::on_codomain_model::subtract(Type & object,typename Type::iterator it_,const typename Type::codomain_type &)
```

Передаёт управление object.erase с аргументами it_. Сам вызов записан как отдельная инструкция.

AST · строки 476–478

```
478 Вызывает object.erase(it_)
```

<a id="sym-1669546"></a>

## boost::icl::map::on_codomain_model::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 485 · function

```
void boost::icl::map::on_codomain_model::subtract(Type &,typename Type::iterator it_,const typename Type::codomain_type & co_value)
```

AST · строки 485–489

```
488 Вызывает inverse_codomain_intersect()((*it_).second, co_value)
```

<a id="sym-1669547"></a>

## boost::icl::map::on_codomain_model::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 496 · function

```
void boost::icl::map::on_codomain_model::subtract(Type & object,typename Type::iterator it_,const typename Type::codomain_type & co_value)
```

AST · строки 496–502

```
499 Вызывает inverse_codomain_intersect()((*it_).second, co_value)
500 Если ((*it_).second == identity_element<codomain_type>::value())
501   Вызывает object.erase(it_)
```

<a id="sym-1669548"></a>

## boost::icl::map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 514 · function

```
void boost::icl::map::on_total_absorbable::flip(Type & object,const typename Type::element_type &)
```

Передаёт управление icl::clear с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 514–515

```
515 Вызывает icl::clear(object)
```

<a id="sym-1669549"></a>

## boost::icl::map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 524 · function

```
void boost::icl::map::on_total_absorbable::flip(Type & object,const element_type & operand)
```

AST с фрагментами · строки 524–529

```
526 Вызывает object.add(operand)
527 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename Type, it_, object) (*it_).
528 Записывает в second значение identity_element<codomain_type>::value()
```

<a id="sym-1669550"></a>

## boost::icl::map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 540 · function

```
void boost::icl::map::on_total_absorbable::flip(Type & object,const element_type & operand)
```

AST · строки 540–546

```
542 Объявляет — std::pair<iterator,bool> insertion = object.insert(operand);
543 Если (!insertion.second)
544   Вызывает on_codomain_model<Type, has_set_semantics<codomain_type>::value, true> ::subtract(object, insertion.first, operand.second)
```

<a id="sym-1669551"></a>

## boost::icl::map::on_total_absorbable::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 557 · function

```
void boost::icl::map::on_total_absorbable::flip(Type & object,const element_type & operand)
```

AST · строки 557–563

```
559 Объявляет — std::pair<iterator,bool> insertion = object.insert(operand);
560 Если (!insertion.second)
561   Вызывает on_codomain_model<Type, has_set_semantics<codomain_type>::value, false> ::subtract(object, insertion.first, operand.second)
```

<a id="sym-1669552"></a>

## boost::icl::map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 582 · function

```
map<DomainT,CodomainT,Traits,Compare,Combine,Section,Alloc> & boost::icl::map::_add(const element_type & addend)
```

AST · строки 582–603

```
584 Операция — typedef typename on_absorbtion <type,Combiner,absorbs_identities<type>::value>::type on_absorbtion_;
587 Объявляет — const codomain_type& co_val = addend.second;
588 Если (on_absorbtion_::is_absorbable(co_val))
589   Возвращает *this
591 Объявляет — std::pair<iterator,bool> insertion = base_type::insert(value_type(addend.first, version<Combiner>()(co_val)));
594 Если (!insertion.second)
596   Объявляет — iterator it = insertion.first;
597   Вызывает Combiner()((*it).second, co_val)
599   Если (on_absorbtion_::is_absorbable((*it).second))
600     Вызывает erase(it)
602 Возвращает *this
```

<a id="sym-1669553"></a>

## boost::icl::map::_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 610 · function

```
map<DomainT,CodomainT,Traits,Compare,Combine,Section,Alloc>::iterator boost::icl::map::_add(iterator prior_,const value_type & addend)
```

AST · строки 610–631

```
612 Операция — typedef typename on_absorbtion <type,Combiner,absorbs_identities<type>::value>::type on_absorbtion_;
615 Объявляет — const codomain_type& co_val = addend.second;
616 Если (on_absorbtion_::is_absorbable(co_val))
617   Возвращает end()
619 Объявляет — iterator inserted_ = base_type::insert(prior_, value_type(addend.first, Combiner::identity_element()));
622 Вызывает Combiner()((*inserted_).second, addend.second)
624 Если (on_absorbtion_::is_absorbable((*inserted_).second))
626   Вызывает erase(inserted_)
627   Возвращает end()
629 Иначе
630   Возвращает inserted_
```

<a id="sym-1669554"></a>

## boost::icl::map::_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 640 · function

```
map<DomainT,CodomainT,Traits,Compare,Combine,Section,Alloc> & boost::icl::map::_subtract(const value_type & minuend)
```

AST · строки 640–653

```
642 Операция — typedef typename on_absorbtion <type,Combiner,absorbs_identities<type>::value>::type on_absorbtion_;
645 Объявляет — iterator it_ = find(minuend.first);
646 Если (it_ != end())
648   Вызывает Combiner()((*it_).second, minuend.second)
649   Если (on_absorbtion_::is_absorbable((*it_).second))
650     Вызывает erase(it_)
652 Возвращает *this
```

<a id="sym-1669555"></a>

## boost::icl::is_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 663 · prototype

```
boost::icl::is_map::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669556"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 670 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(has_inverse<CodomainT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669557"></a>

## boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 677 · prototype

```
boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT(int,value=Traits::absorbs_identities)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669558"></a>

## boost::icl::is_total::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 684 · prototype

```
boost::icl::is_total::BOOST_STATIC_CONSTANT(int,value=Traits::is_total)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669559"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/map.hpp, строка 690 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_MAP_HPP_JOFA_070519
```

AST · строки 690–695

```
692 Возвращает "map<"+ type_to_string<DomainT>::apply() + "," + type_to_string<CodomainT>::apply() + "," + type_to_string<Traits>::apply() +">"
```

<a id="sym-1669560"></a>

## boost::icl::open_interval::open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 37 · function

```
boost::icl::open_interval::open_interval()
```

AST · строки 37–42

```
38 Инициализирует — : _lwb(identity_element<DomainT>::value()), _upb(identity_element<DomainT>::value())
40 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
41 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669561"></a>

## boost::icl::open_interval::open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 47 · function

```
boost::icl::open_interval::open_interval(const DomainT & val)
```

AST · строки 47–57

```
48 Инициализирует — : _lwb(pred(val)), _upb(succ(val))
50 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
51 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
54 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
55 Вызывает BOOST_ASSERT((numeric_minimum<DomainT, domain_compare, is_numeric<DomainT>::value > ::is_less_than(val) ))
```

<a id="sym-1669562"></a>

## boost::icl::open_interval::open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 60 · function

```
boost::icl::open_interval::open_interval(const DomainT & low,const DomainT & up)
```

AST · строки 60–65

```
60 Инициализирует — : _lwb(low), _upb(up)
63 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
64 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669563"></a>

## boost::icl::open_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 67 · function

```
DomainT boost::icl::open_interval::lower() const
```

AST · строки 67–67

```
67 Возвращает _lwb
```

<a id="sym-1669564"></a>

## boost::icl::open_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 68 · function

```
DomainT boost::icl::open_interval::upper() const
```

AST · строки 68–68

```
68 Возвращает _upb
```

<a id="sym-1669565"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 85 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает interval_type(lo, up)
```

<a id="sym-1669566"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 90 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает inter_val.lower()
```

<a id="sym-1669567"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 91 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает inter_val.upper()
```

<a id="sym-1669568"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 102 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::static_open)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669569"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 108 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_OPEN_INTERVAL_HPP_JOFA_100930
```

AST · строки 108–109

```
109 Возвращает "(I)<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669570"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/open_interval.hpp, строка 115 · function

```
std::size_t boost::icl::value_size::apply(const icl::open_interval<DomainT> &)
```

AST · строки 115–116

```
116 Возвращает 2
```

<a id="sym-1669571"></a>

## boost::icl::distinct_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/distinct_equal.hpp, строка 19 · function

```
bool boost::icl::distinct_equal::operator ()(const Type & lhs,const Type & rhs) const
```

Возвращает результат is_distinct_equal с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает is_distinct_equal(lhs, rhs)
```

<a id="sym-1669572"></a>

## boost::icl::unary_template_to_string::distinct_equal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/distinct_equal.hpp, строка 26 · function

```
std::string boost::icl::unary_template_to_string::distinct_equal::apply()
```

AST · строки 26–27

```
27 Возвращает "==/0"
```

<a id="sym-1669573"></a>

## boost::icl::element_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/element_equal.hpp, строка 19 · function

```
bool boost::icl::element_equal::operator ()(const Type & lhs,const Type & rhs) const
```

Возвращает результат is_element_equal с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает is_element_equal(lhs, rhs)
```

<a id="sym-1669574"></a>

## boost::icl::unary_template_to_string::element_equal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/element_equal.hpp, строка 26 · function

```
std::string boost::icl::unary_template_to_string::element_equal::apply()
```

AST · строки 26–27

```
27 Возвращает "="
```

<a id="sym-1669575"></a>

## boost::icl::std_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/std_equal.hpp, строка 18 · function

```
bool boost::icl::std_equal::operator ()(const Type & lhs,const Type & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 18–21

```
20 Возвращает lhs == rhs
```

<a id="sym-1669576"></a>

## boost::icl::unary_template_to_string::std_equal::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/std_equal.hpp, строка 27 · function

```
std::string boost::icl::unary_template_to_string::std_equal::apply()
```

AST · строки 27–28

```
28 Возвращает "=="
```

<a id="sym-1669577"></a>

## boost::icl::sub_super_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/sub_super_set.hpp, строка 24 · function

```
bool boost::icl::sub_super_set::operator ()(const Type & sub,const Type & super) const
```

Возвращает результат contains с аргументами super, sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает contains(super, sub)
```

<a id="sym-1669578"></a>

## boost::icl::unary_template_to_string::sub_super_set::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/sub_super_set.hpp, строка 31 · function

```
std::string boost::icl::unary_template_to_string::sub_super_set::apply()
```

AST · строки 31–32

```
32 Возвращает "C="
```

<a id="sym-1669579"></a>

## boost::icl::super_sub_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/sub_super_set.hpp, строка 41 · function

```
bool boost::icl::super_sub_set::operator ()(const Type & super,const Type & sub) const
```

Возвращает результат contains с аргументами super, sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает contains(super, sub)
```

<a id="sym-1669580"></a>

## boost::icl::unary_template_to_string::super_sub_set::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/predicates/sub_super_set.hpp, строка 48 · function

```
std::string boost::icl::unary_template_to_string::super_sub_set::apply()
```

AST · строки 48–49

```
49 Возвращает "D="
```

<a id="sym-1669581"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 50 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669582"></a>

## boost::icl::identity_element::posix_time::ptime::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 54 · function

```
boost::posix_time::ptime boost::icl::identity_element::posix_time::ptime::value()
```

Возвращает результат boost::posix_time::ptime с аргументами boost::posix_time::min_date_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает boost::posix_time::ptime(boost::posix_time::min_date_time)
```

<a id="sym-1669583"></a>

## boost::icl::has_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 63 · prototype

```
boost::icl::has_difference::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669584"></a>

## boost::icl::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 79 · function

```
boost::posix_time::ptime boost::icl::operator ++(boost::posix_time::ptime & x)
```

AST · строки 79–82

```
81 Возвращает x += boost::posix_time::ptime::time_duration_type::unit()
```

<a id="sym-1669585"></a>

## boost::icl::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 84 · function

```
boost::posix_time::ptime boost::icl::operator --(boost::posix_time::ptime & x)
```

AST · строки 84–87

```
86 Возвращает x -= boost::posix_time::ptime::time_duration_type::unit()
```

<a id="sym-1669586"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 93 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669587"></a>

## boost::icl::has_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 100 · prototype

```
boost::icl::has_difference::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669588"></a>

## boost::icl::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 109 · function

```
boost::posix_time::time_duration boost::icl::operator ++(boost::posix_time::time_duration & x)
```

AST · строки 109–112

```
111 Возвращает x += boost::posix_time::ptime::time_duration_type::unit()
```

<a id="sym-1669589"></a>

## boost::icl::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/ptime.hpp, строка 114 · function

```
boost::posix_time::time_duration boost::icl::operator --(boost::posix_time::time_duration & x)
```

AST · строки 114–117

```
116 Возвращает x -= boost::posix_time::ptime::time_duration_type::unit()
```

<a id="sym-1669590"></a>

## boost::icl::is_numeric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/rational.hpp, строка 41 · prototype

```
boost::icl::is_numeric::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669591"></a>

## boost::icl::is_continuous::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/rational.hpp, строка 48 · prototype

```
boost::icl::is_continuous::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669592"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/rational.hpp, строка 55 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669593"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/rational.hpp, строка 62 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(boost::is_signed<Integral>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669594"></a>

## boost::icl::right_open_interval::right_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 37 · function

```
boost::icl::right_open_interval::right_open_interval()
```

AST · строки 37–42

```
38 Инициализирует — : _lwb(identity_element<DomainT>::value()), _upb(identity_element<DomainT>::value())
40 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
41 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669595"></a>

## boost::icl::right_open_interval::right_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 47 · function

```
boost::icl::right_open_interval::right_open_interval(const DomainT & val)
```

AST · строки 47–55

```
48 Инициализирует — : _lwb(val), _upb(icl::successor<DomainT,domain_compare>::apply(val))
50 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
51 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
54 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
```

<a id="sym-1669596"></a>

## boost::icl::right_open_interval::right_open_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 58 · function

```
boost::icl::right_open_interval::right_open_interval(const DomainT & low,const DomainT & up)
```

AST · строки 58–63

```
58 Инициализирует — : _lwb(low), _upb(up)
61 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
62 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1669597"></a>

## boost::icl::right_open_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 65 · function

```
domain_type boost::icl::right_open_interval::lower() const
```

AST · строки 65–65

```
65 Возвращает _lwb
```

<a id="sym-1669598"></a>

## boost::icl::right_open_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 66 · function

```
domain_type boost::icl::right_open_interval::upper() const
```

AST · строки 66–66

```
66 Возвращает _upb
```

<a id="sym-1669599"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 83 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает interval_type(lo, up)
```

<a id="sym-1669600"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 88 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает inter_val.lower()
```

<a id="sym-1669601"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 89 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает inter_val.upper()
```

<a id="sym-1669602"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 100 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::static_right_open)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669603"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 106 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_RIGHT_OPEN_INTERVAL_HPP_JOFA_100323
```

AST · строки 106–107

```
107 Возвращает "[I)<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669604"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/right_open_interval.hpp, строка 113 · function

```
std::size_t boost::icl::value_size::apply(const icl::right_open_interval<DomainT> &)
```

AST · строки 113–114

```
114 Возвращает 2
```

<a id="sym-1669605"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 92 · function

```
boost::icl::separate_interval_set::separate_interval_set()
```

AST · строки 92–92

```
92 Инициализирует — : base_type()
92 Пустое тело функции.
```

<a id="sym-1669606"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 94 · function

```
boost::icl::separate_interval_set::separate_interval_set(const separate_interval_set & src)
```

AST · строки 94–94

```
94 Инициализирует — : base_type(src)
94 Пустое тело функции.
```

<a id="sym-1669607"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 98 · function

```
boost::icl::separate_interval_set::separate_interval_set(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Передаёт управление this->assign с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 98–102

```
101 Вызывает this->assign(src)
```

<a id="sym-1669608"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 105 · function

```
boost::icl::separate_interval_set::separate_interval_set(const domain_type & elem)
```

AST · строки 105–105

```
105 Инициализирует — : base_type()
105 Вызывает this->add(elem)
```

<a id="sym-1669609"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 107 · function

```
boost::icl::separate_interval_set::separate_interval_set(const interval_type & itv)
```

AST · строки 107–107

```
107 Инициализирует — : base_type()
107 Вызывает this->add(itv)
```

<a id="sym-1669610"></a>

## boost::icl::separate_interval_set::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 111 · function

```
void boost::icl::separate_interval_set::assign(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

AST · строки 111–115

```
113 Вызывает this->clear()
114 Вызывает this->_set.insert(src.begin(), src.end())
```

<a id="sym-1669611"></a>

## boost::icl::separate_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 119 · function

```
separate_interval_set & boost::icl::separate_interval_set::operator =(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Границы Ctags · строки 119–124

```
122 Вызывает this->assign(src)
123 Возвращает *this
```

<a id="sym-1669612"></a>

## boost::icl::separate_interval_set::separate_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 132 · function

```
boost::icl::separate_interval_set::separate_interval_set(separate_interval_set && src)
```

AST · строки 132–134

```
133 Инициализирует — : base_type(boost::move(src))
134 Пустое тело функции.
```

<a id="sym-1669613"></a>

## boost::icl::separate_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 137 · function

```
separate_interval_set & boost::icl::separate_interval_set::operator =(separate_interval_set src)
```

Границы Ctags · строки 137–141

```
139 Вызывает base_type::operator=(boost::move(src))
140 Возвращает *this
```

<a id="sym-1669614"></a>

## boost::icl::separate_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 146 · function

```
separate_interval_set & boost::icl::separate_interval_set::operator =(const separate_interval_set & src)
```

Границы Ctags · строки 146–150

```
148 Вызывает base_type::operator=(src)
149 Возвращает *this
```

<a id="sym-1669615"></a>

## boost::icl::separate_interval_set::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 160 · function

```
iterator boost::icl::separate_interval_set::handle_inserted(iterator inserted_)
```

AST · строки 160–163

```
162 Возвращает inserted_
```

<a id="sym-1669616"></a>

## boost::icl::separate_interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 165 · function

```
iterator boost::icl::separate_interval_set::add_over(const interval_type & addend,iterator last_)
```

Возвращает результат segmental::join_under с аргументами *this, addend, last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает segmental::join_under(*this, addend, last_)
```

<a id="sym-1669617"></a>

## boost::icl::separate_interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 170 · function

```
iterator boost::icl::separate_interval_set::add_over(const interval_type & addend)
```

Возвращает результат segmental::join_under с аргументами *this, addend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает segmental::join_under(*this, addend)
```

<a id="sym-1669618"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 186 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669619"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 193 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669620"></a>

## boost::icl::is_interval_separator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 200 · prototype

```
boost::icl::is_interval_separator::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669621"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/separate_interval_set.hpp, строка 209 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_SEPARATE_INTERVAL_SET_HPP_JOFA_080608
```

AST · строки 209–210

```
210 Возвращает "se_itv_set<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669622"></a>

## boost::icl::split_interval_map::split_interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 70 · function

```
boost::icl::split_interval_map::split_interval_map()
```

AST · строки 70–70

```
70 Инициализирует — : base_type()
70 Пустое тело функции.
```

<a id="sym-1669623"></a>

## boost::icl::split_interval_map::split_interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 73 · function

```
boost::icl::split_interval_map::split_interval_map(const split_interval_map & src)
```

AST · строки 73–73

```
73 Инициализирует — : base_type(src)
73 Пустое тело функции.
```

<a id="sym-1669624"></a>

## boost::icl::split_interval_map::split_interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 75 · function

```
boost::icl::split_interval_map::split_interval_map(const domain_mapping_type & base_pair)
```

AST · строки 75–76

```
75 Инициализирует — : base_type()
76 Вызывает this->add(base_pair)
```

<a id="sym-1669625"></a>

## boost::icl::split_interval_map::split_interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 78 · function

```
boost::icl::split_interval_map::split_interval_map(const value_type & value_pair)
```

AST · строки 78–79

```
78 Инициализирует — : base_type()
79 Вызывает this->add(value_pair)
```

<a id="sym-1669626"></a>

## boost::icl::split_interval_map::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 83 · function

```
void boost::icl::split_interval_map::assign(const interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc> & src)
```

AST · строки 83–88

```
86 Вызывает this->clear()
87 Вызывает this->_map.insert(src.begin(), src.end())
```

<a id="sym-1669627"></a>

## boost::icl::split_interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 92 · function

```
split_interval_map & boost::icl::split_interval_map::operator =(const interval_base_map<SubType,DomainT,CodomainT,Traits,Compare,Combine,Section,Interval,Alloc> & src)
```

Границы Ctags · строки 92–98

```
96 Вызывает this->assign(src)
97 Возвращает *this
```

<a id="sym-1669628"></a>

## boost::icl::split_interval_map::split_interval_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 106 · function

```
boost::icl::split_interval_map::split_interval_map(split_interval_map && src)
```

AST · строки 106–108

```
107 Инициализирует — : base_type(boost::move(src))
108 Пустое тело функции.
```

<a id="sym-1669629"></a>

## boost::icl::split_interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 111 · function

```
split_interval_map & boost::icl::split_interval_map::operator =(split_interval_map src)
```

Границы Ctags · строки 111–115

```
113 Вызывает base_type::operator=(boost::move(src))
114 Возвращает *this
```

<a id="sym-1669630"></a>

## boost::icl::split_interval_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 121 · function

```
split_interval_map & boost::icl::split_interval_map::operator =(const split_interval_map & src)
```

Границы Ctags · строки 121–125

```
123 Вызывает base_type::operator=(src)
124 Возвращает *this
```

<a id="sym-1669631"></a>

## boost::icl::split_interval_map::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 135 · function

```
iterator boost::icl::split_interval_map::handle_inserted(iterator it_) const
```

AST · строки 135–135

```
135 Возвращает it_
```

<a id="sym-1669632"></a>

## boost::icl::split_interval_map::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 136 · function

```
void boost::icl::split_interval_map::handle_inserted(iterator,iterator) const
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1669633"></a>

## boost::icl::split_interval_map::handle_left_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 139 · function

```
void boost::icl::split_interval_map::handle_left_combined(iterator it_)
```

AST · строки 139–143

```
141 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
142   Вызывает this->_map.erase(it_)
```

<a id="sym-1669634"></a>

## boost::icl::split_interval_map::handle_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 146 · function

```
void boost::icl::split_interval_map::handle_combined(iterator it_)
```

AST · строки 146–150

```
148 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
149   Вызывает this->_map.erase(it_)
```

<a id="sym-1669635"></a>

## boost::icl::split_interval_map::handle_preceeded_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 153 · function

```
void boost::icl::split_interval_map::handle_preceeded_combined(iterator prior_,iterator & it_)
```

AST · строки 153–160

```
155 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
157   Вызывает this->_map.erase(it_)
158   Записывает в it_ значение prior_
```

<a id="sym-1669636"></a>

## boost::icl::split_interval_map::handle_succeeded_combined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 163 · function

```
void boost::icl::split_interval_map::handle_succeeded_combined(iterator it_,iterator)
```

AST · строки 163–167

```
165 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
166   Вызывает this->_map.erase(it_)
```

<a id="sym-1669637"></a>

## boost::icl::split_interval_map::handle_reinserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 169 · function

```
void boost::icl::split_interval_map::handle_reinserted(iterator)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1669638"></a>

## boost::icl::split_interval_map::gap_insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 172 · function

```
void boost::icl::split_interval_map::gap_insert_at(iterator & it_,iterator prior_,const interval_type & end_gap,const codomain_type & co_val)
```

AST · строки 172–182

```
175 Если (on_absorbtion<type,Combiner,Traits::absorbs_identities>::is_absorbable((*it_).second))
177   Вызывает this->_map.erase(it_)
178   Записывает в it_ значение this->template gap_insert<Combiner>(prior_, end_gap, co_val)
180 Иначе
181   Записывает в it_ значение this->template gap_insert<Combiner>(it_, end_gap, co_val)
```

<a id="sym-1669639"></a>

## boost::icl::is_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 192 · prototype

```
boost::icl::is_map::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669640"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 199 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(has_inverse<CodomainT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669641"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 206 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669642"></a>

## boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 213 · prototype

```
boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669643"></a>

## boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 220 · prototype

```
boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT(bool,value=(Traits::absorbs_identities))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669644"></a>

## boost::icl::is_total::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 227 · prototype

```
boost::icl::is_total::BOOST_STATIC_CONSTANT(bool,value=(Traits::is_total))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669645"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_map.hpp, строка 234 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_SPLIT_INTERVAL_MAP_HPP_JOFA_000706
```

AST · строки 234–239

```
236 Возвращает "sp_itv_map<"+ type_to_string<DomainT>::apply() + "," + type_to_string<CodomainT>::apply() + "," + type_to_string<Traits>::apply() +">"
```

<a id="sym-1669646"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 91 · function

```
boost::icl::split_interval_set::split_interval_set()
```

AST · строки 91–91

```
91 Инициализирует — : base_type()
91 Пустое тело функции.
```

<a id="sym-1669647"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 94 · function

```
boost::icl::split_interval_set::split_interval_set(const split_interval_set & src)
```

AST · строки 94–94

```
94 Инициализирует — : base_type(src)
94 Пустое тело функции.
```

<a id="sym-1669648"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 98 · function

```
boost::icl::split_interval_set::split_interval_set(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Передаёт управление this->assign с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
100 Вызывает this->assign(src)
```

<a id="sym-1669649"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 103 · function

```
boost::icl::split_interval_set::split_interval_set(const interval_type & elem)
```

AST · строки 103–103

```
103 Инициализирует — : base_type()
103 Вызывает this->add(elem)
```

<a id="sym-1669650"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 105 · function

```
boost::icl::split_interval_set::split_interval_set(const domain_type & itv)
```

AST · строки 105–105

```
105 Инициализирует — : base_type()
105 Вызывает this->add(itv)
```

<a id="sym-1669651"></a>

## boost::icl::split_interval_set::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 109 · function

```
void boost::icl::split_interval_set::assign(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

AST · строки 109–113

```
111 Вызывает this->clear()
112 Вызывает this->_set.insert(src.begin(), src.end())
```

<a id="sym-1669652"></a>

## boost::icl::split_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 117 · function

```
split_interval_set & boost::icl::split_interval_set::operator =(const interval_base_set<SubType,DomainT,Compare,Interval,Alloc> & src)
```

Границы Ctags · строки 117–122

```
120 Вызывает this->assign(src)
121 Возвращает *this
```

<a id="sym-1669653"></a>

## boost::icl::split_interval_set::split_interval_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 130 · function

```
boost::icl::split_interval_set::split_interval_set(split_interval_set && src)
```

AST · строки 130–132

```
131 Инициализирует — : base_type(boost::move(src))
132 Пустое тело функции.
```

<a id="sym-1669654"></a>

## boost::icl::split_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 135 · function

```
split_interval_set & boost::icl::split_interval_set::operator =(split_interval_set src)
```

Границы Ctags · строки 135–139

```
137 Вызывает base_type::operator=(boost::move(src))
138 Возвращает *this
```

<a id="sym-1669655"></a>

## boost::icl::split_interval_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 144 · function

```
split_interval_set & boost::icl::split_interval_set::operator =(const split_interval_set & src)
```

Границы Ctags · строки 144–148

```
146 Вызывает base_type::operator=(src)
147 Возвращает *this
```

<a id="sym-1669656"></a>

## boost::icl::split_interval_set::handle_inserted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 158 · function

```
iterator boost::icl::split_interval_set::handle_inserted(iterator inserted_)
```

AST · строки 158–161

```
160 Возвращает inserted_
```

<a id="sym-1669657"></a>

## boost::icl::split_interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 163 · function

```
iterator boost::icl::split_interval_set::add_over(const interval_type & addend,iterator last_)
```

AST · строки 163–175

```
165 Объявляет — iterator first_ = this->_set.lower_bound(addend);
168 Объявляет — iterator it_ = first_;
169 Объявляет — interval_type rest_interval = addend;
171 Вызывает this->add_front(rest_interval, it_)
172 Вызывает this->add_main (rest_interval, it_, last_)
173 Вызывает this->add_rear (rest_interval, it_)
174 Возвращает it_
```

<a id="sym-1669658"></a>

## boost::icl::split_interval_set::add_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 177 · function

```
iterator boost::icl::split_interval_set::add_over(const interval_type & addend)
```

AST · строки 177–192

```
179 Объявляет — std::pair<iterator,iterator> overlap = this->equal_range(addend);
180 Объявляет — iterator first_ = overlap.first, end_ = overlap.second, last_ = end_;
182 Операция — --last_
184 Объявляет — iterator it_ = first_;
185 Объявляет — interval_type rest_interval = addend;
187 Вызывает this->add_front(rest_interval, it_)
188 Вызывает this->add_main (rest_interval, it_, last_)
189 Вызывает this->add_rear (rest_interval, it_)
191 Возвращает it_
```

<a id="sym-1669659"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 204 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669660"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 211 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669661"></a>

## boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 218 · prototype

```
boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669662"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/split_interval_set.hpp, строка 227 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_SPLIT_INTERVAL_SET_HPP_JOFA_990223
```

AST · строки 227–228

```
228 Возвращает "sp_itv_set<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1669663"></a>

## boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/absorbs_identities.hpp, строка 16 · prototype

```
boost::icl::absorbs_identities::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669664"></a>

## boost::icl::adds_inversely::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/adds_inversely.hpp, строка 21 · prototype

```
boost::icl::adds_inversely::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<has_inverse<Type>,is_negative<Combiner>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669665"></a>

## boost::icl::is_subtraction_closed::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/difference_type_of.hpp, строка 39 · prototype

```
boost::icl::is_subtraction_closed::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_numeric<Type>,mpl::and_<has_rep_type<Type>,mpl::not_<has_difference_type<Type>>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669666"></a>

## boost::icl::has_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/difference_type_of.hpp, строка 53 · prototype

```
boost::icl::has_difference::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_subtraction_closed<Type>,is_pointer<Type>,has_difference_type<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669667"></a>

## boost::icl::has_inverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/has_inverse.hpp, строка 20 · prototype

```
boost::icl::has_inverse::BOOST_STATIC_CONSTANT(bool,value=(boost::is_signed<Type>::value||is_floating_point<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669668"></a>

## boost::icl::has_set_semantics::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/has_set_semantics.hpp, строка 22 · prototype

```
boost::icl::has_set_semantics::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_set<Type>,mpl::and_<is_map<Type>,has_set_semantics<typename codomain_type_of<Type>::type>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669669"></a>

## boost::icl::identity_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/identity_element.hpp, строка 17 · prototype

```
Type boost::icl::identity_element::value()
```

[Разбор связанной реализации](symbols-1670.md#sym-1669671)

<a id="sym-1669670"></a>

## boost::icl::identity_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/identity_element.hpp, строка 18 · function

```
Type boost::icl::identity_element::operator ()() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает value()
```

<a id="sym-1669671"></a>

## boost::icl::identity_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/identity_element.hpp, строка 22 · function

```
Type boost::icl::identity_element::value()
```

AST · строки 22–26

```
24 Объявляет — static Type _value;
25 Возвращает _value
```

<a id="sym-1669672"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/identity_element.hpp, строка 29 · function

```
std::string boost::icl::unary_template_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TRAITS_IDENTITY_ELEMENT_HPP_JOFA_080912
```

AST · строки 29–29

```
29 Возвращает "0"
```

<a id="sym-1669673"></a>

## boost::icl::has_std_infinity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 25 · prototype

```
boost::icl::has_std_infinity::BOOST_STATIC_CONSTANT(bool,value=(is_numeric<Type>::value && std::numeric_limits<Type>::has_infinity))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669674"></a>

## boost::icl::has_max_infinity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 35 · prototype

```
boost::icl::has_max_infinity::BOOST_STATIC_CONSTANT(bool,value=(is_numeric<Type>::value &&!std::numeric_limits<Type>::has_infinity))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669675"></a>

## boost::icl::get_numeric_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 50 · function

```
Type boost::icl::get_numeric_infinity::value()
```

AST · строки 50–53

```
52 Возвращает (std::numeric_limits<Type>::infinity)()
```

<a id="sym-1669676"></a>

## boost::icl::get_numeric_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 60 · function

```
Type boost::icl::get_numeric_infinity::value()
```

AST · строки 60–63

```
62 Возвращает (std::numeric_limits<Type>::max)()
```

<a id="sym-1669677"></a>

## boost::icl::get_numeric_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 70 · function

```
Type boost::icl::get_numeric_infinity::value()
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Type()
```

<a id="sym-1669678"></a>

## boost::icl::numeric_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 80 · function

```
Type boost::icl::numeric_infinity::value()
```

AST · строки 80–85

```
82 Возвращает get_numeric_infinity< Type , has_std_infinity<Type>::value , has_max_infinity<Type>::value >::value()
```

<a id="sym-1669679"></a>

## boost::icl::get_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 98 · function

```
Type boost::icl::get_infinity::value()
```

AST · строки 98–101

```
100 Возвращает numeric_infinity<Type>::value()
```

<a id="sym-1669680"></a>

## boost::icl::get_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 109 · function

```
Type boost::icl::get_infinity::value()
```

AST · строки 109–112

```
111 Возвращает Type(numeric_infinity<typename Type::rep>::value())
```

<a id="sym-1669681"></a>

## boost::icl::get_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 121 · function

```
Type boost::icl::get_infinity::value()
```

AST · строки 121–124

```
123 Возвращает Type(numeric_infinity<size_type>::value())
```

<a id="sym-1669682"></a>

## boost::icl::get_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 133 · function

```
Type boost::icl::get_infinity::value()
```

AST · строки 133–136

```
135 Возвращает identity_element<difference_type>::value()
```

<a id="sym-1669683"></a>

## boost::icl::get_infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 144 · function

```
Type boost::icl::get_infinity::value()
```

AST · строки 144–147

```
146 Возвращает identity_element<Type>::value()
```

<a id="sym-1669684"></a>

## boost::icl::infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 154 · function

```
Type boost::icl::infinity::value()
```

AST · строки 154–163

```
156 Возвращает get_infinity< Type , is_numeric<Type>::value , has_rep_type<Type>::value , has_size_type<Type>::value , has_difference_type<Type>::value >::value()
```

<a id="sym-1669685"></a>

## boost::icl::infinity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/infinity.hpp, строка 171 · function

```
std::string boost::icl::infinity::value()
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает std::string()
```

<a id="sym-1669686"></a>

## boost::icl::is_associative_element_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_associative_element_container.hpp, строка 23 · prototype

```
boost::icl::is_associative_element_container::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_element_set<Type>,is_element_map<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669687"></a>

## boost::icl::is_asymmetric_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_asymmetric_interval.hpp, строка 19 · prototype

```
boost::icl::is_asymmetric_interval::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval<Type>,has_static_bounds<Type>,has_asymmetric_bounds<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669688"></a>

## boost::icl::is_continuous_asymmetric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_asymmetric_interval.hpp, строка 31 · prototype

```
boost::icl::is_continuous_asymmetric::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_asymmetric_interval<Type>,is_continuous<typename domain_type_of<interval_traits<Type>>::type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669689"></a>

## boost::icl::is_discrete_asymmetric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_asymmetric_interval.hpp, строка 42 · prototype

```
boost::icl::is_discrete_asymmetric::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_asymmetric_interval<Type>,mpl::not_<is_continuous<typename domain_type_of<interval_traits<Type>>::type>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669690"></a>

## boost::icl::is_overloadable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 27 · prototype

```
boost::icl::is_overloadable::BOOST_STATIC_CONSTANT(bool,value=(boost::is_same<Type,typename Type::overloadable_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669691"></a>

## boost::icl::is_codomain_equal::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 38 · prototype

```
boost::icl::is_codomain_equal::BOOST_STATIC_CONSTANT(bool,value=(boost::is_same<typename LeftT::codomain_type,typename RightT::codomain_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669692"></a>

## boost::icl::is_key_compare_equal::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 49 · prototype

```
boost::icl::is_key_compare_equal::BOOST_STATIC_CONSTANT(bool,value=(boost::is_same<typename LeftT::key_compare,typename RightT::key_compare>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669693"></a>

## boost::icl::is_codomain_type_equal::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 59 · prototype

```
boost::icl::is_codomain_type_equal::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_key_compare_equal<LeftT,RightT>,is_codomain_equal<LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669694"></a>

## boost::icl::is_concept_compatible::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 71 · prototype

```
boost::icl::is_concept_compatible::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<IsConcept<LeftT>,IsConcept<RightT>,is_codomain_type_equal<LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669695"></a>

## boost::icl::is_concept_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 86 · prototype

```
boost::icl::is_concept_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<LeftConcept<LeftT>,RightConcept<RightT>,is_key_compare_equal<LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669696"></a>

## boost::icl::is_intra_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 99 · prototype

```
boost::icl::is_intra_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_concept_compatible<is_interval_set,LeftT,RightT>,is_concept_compatible<is_interval_map,LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669697"></a>

## boost::icl::is_cross_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 115 · prototype

```
boost::icl::is_cross_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_concept_combinable<is_interval_set,is_interval_map,LeftT,RightT>,is_concept_combinable<is_interval_map,is_interval_set,LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669698"></a>

## boost::icl::is_inter_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 127 · prototype

```
boost::icl::is_inter_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_intra_combinable<LeftT,RightT>,is_cross_combinable<LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669699"></a>

## boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 140 · prototype

```
boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669700"></a>

## boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 147 · prototype

```
boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669701"></a>

## boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 154 · prototype

```
boost::icl::is_fragment_of::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669702"></a>

## boost::icl::is_key_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 164 · prototype

```
boost::icl::is_key_of::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669703"></a>

## boost::icl::is_key_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 171 · prototype

```
boost::icl::is_key_of::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669704"></a>

## boost::icl::is_key_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 178 · prototype

```
boost::icl::is_key_of::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669705"></a>

## boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 191 · prototype

```
boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT(bool,value=(is_interval_container<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669706"></a>

## boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 198 · prototype

```
boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT(bool,value=(is_interval_container<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669707"></a>

## boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 205 · prototype

```
boost::icl::is_interval_set_derivative::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669708"></a>

## boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 218 · prototype

```
boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT(bool,value=(is_interval_container<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669709"></a>

## boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 225 · prototype

```
boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT(bool,value=(is_interval_container<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669710"></a>

## boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 232 · prototype

```
boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT(bool,value=(is_interval_container<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669711"></a>

## boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 239 · prototype

```
boost::icl::is_interval_map_derivative::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669712"></a>

## boost::icl::is_intra_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 249 · prototype

```
boost::icl::is_intra_derivative::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<mpl::and_<is_interval_set<Type>,is_interval_set_derivative<Type,AssociateT>>,mpl::and_<is_interval_map<Type>,is_interval_map_derivative<Type,AssociateT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669713"></a>

## boost::icl::is_cross_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 264 · prototype

```
boost::icl::is_cross_derivative::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_map<Type>,is_interval_set_derivative<Type,AssociateT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669714"></a>

## boost::icl::is_inter_derivative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 276 · prototype

```
boost::icl::is_inter_derivative::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_intra_derivative<Type,AssociateT>,is_cross_derivative<Type,AssociateT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669715"></a>

## boost::icl::is_interval_set_right_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 292 · prototype

```
boost::icl::is_interval_set_right_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_set<GuideT>,mpl::or_<is_interval_set_derivative<GuideT,CompanionT>,is_concept_compatible<is_interval_set,GuideT,CompanionT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669716"></a>

## boost::icl::is_interval_map_right_intra_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 309 · prototype

```
boost::icl::is_interval_map_right_intra_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_map<GuideT>,mpl::or_<is_interval_map_derivative<GuideT,CompanionT>,is_concept_compatible<is_interval_map,GuideT,CompanionT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669717"></a>

## boost::icl::is_interval_map_right_cross_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 326 · prototype

```
boost::icl::is_interval_map_right_cross_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_map<GuideT>,mpl::or_<is_cross_derivative<GuideT,CompanionT>,is_concept_combinable<is_interval_map,is_interval_set,GuideT,CompanionT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669718"></a>

## boost::icl::is_interval_map_right_inter_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 343 · prototype

```
boost::icl::is_interval_map_right_inter_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_interval_map_right_intra_combinable<GuideT,CompanionT>,is_interval_map_right_cross_combinable<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669719"></a>

## boost::icl::is_right_intra_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 356 · prototype

```
boost::icl::is_right_intra_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_interval_set_right_combinable<GuideT,CompanionT>,is_interval_map_right_intra_combinable<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669720"></a>

## boost::icl::is_right_inter_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 369 · prototype

```
boost::icl::is_right_inter_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_interval_set_right_combinable<GuideT,CompanionT>,is_interval_map_right_inter_combinable<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669721"></a>

## boost::icl::combines_right_to_interval_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 382 · prototype

```
boost::icl::combines_right_to_interval_set::BOOST_STATIC_CONSTANT(bool,value=(is_concept_combinable<is_interval_container,is_interval_set,GuideT,IntervalSetT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669722"></a>

## boost::icl::combines_right_to_interval_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 392 · prototype

```
boost::icl::combines_right_to_interval_map::BOOST_STATIC_CONSTANT(bool,value=(is_concept_compatible<is_interval_map,GuideT,IntervalMapT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669723"></a>

## boost::icl::combines_right_to_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 400 · prototype

```
boost::icl::combines_right_to_interval_container::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<combines_right_to_interval_set<GuideT,IntervalContainerT>,combines_right_to_interval_map<GuideT,IntervalContainerT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669724"></a>

## boost::icl::is_interval_set_companion::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 443 · prototype

```
boost::icl::is_interval_set_companion::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<combines_right_to_interval_set<GuideT,CompanionT>,is_interval_set_derivative<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669725"></a>

## boost::icl::is_interval_map_companion::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 460 · prototype

```
boost::icl::is_interval_map_companion::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<combines_right_to_interval_map<GuideT,CompanionT>,is_interval_map_derivative<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669726"></a>

## boost::icl::is_coarser_interval_set_companion::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 477 · prototype

```
boost::icl::is_coarser_interval_set_companion::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_set_companion<GuideT,CompanionT>,mpl::bool_<(segmentational_fineness<GuideT>::value> segmentational_fineness<CompanionT>::value)>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669727"></a>

## boost::icl::is_coarser_interval_map_companion::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 491 · prototype

```
boost::icl::is_coarser_interval_map_companion::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_map_companion<GuideT,CompanionT>,mpl::bool_<(segmentational_fineness<GuideT>::value> segmentational_fineness<CompanionT>::value)>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669728"></a>

## boost::icl::is_binary_intra_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 528 · prototype

```
boost::icl::is_binary_intra_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_binary_interval_set_combinable<GuideT,CompanionT>,is_binary_interval_map_combinable<GuideT,CompanionT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669729"></a>

## boost::icl::is_binary_cross_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 539 · prototype

```
boost::icl::is_binary_cross_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_map<GuideT>,mpl::or_<is_coarser_interval_map_companion<GuideT,CompanionT>,is_interval_set_companion<GuideT,CompanionT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669730"></a>

## boost::icl::is_binary_inter_combinable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_combinable.hpp, строка 552 · prototype

```
boost::icl::is_binary_inter_combinable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<mpl::and_<is_interval_map<GuideT>,is_binary_cross_combinable<GuideT,CompanionT>>,mpl::and_<is_interval_set<GuideT>,is_binary_intra_combinable<GuideT,CompanionT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669731"></a>

## boost::icl::is_concept_equivalent::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_concept_equivalent.hpp, строка 20 · prototype

```
boost::icl::is_concept_equivalent::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<IsConcept<LeftT>,IsConcept<RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669732"></a>

## boost::icl::has_same_concept::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_concept_equivalent.hpp, строка 29 · prototype

```
boost::icl::has_same_concept::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<IsConcept<LeftT>,is_concept_equivalent<IsConcept,LeftT,RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669733"></a>

## boost::icl::is_std_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_container.hpp, строка 42 · prototype

```
boost::icl::is_std_set::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_container<Type>,detail::has_key_type<Type>,boost::is_same<typename key_type_of<Type>::type,typename value_type_of<Type>::type>,mpl::not_<detail::has_segment_type<Type>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669734"></a>

## boost::icl::is_continuous::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_continuous.hpp, строка 20 · prototype

```
boost::icl::is_continuous::BOOST_STATIC_CONSTANT(bool,value=mpl::not_<is_discrete<Type>>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669735"></a>

## boost::icl::is_continuous_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_continuous_interval.hpp, строка 19 · prototype

```
boost::icl::is_continuous_interval::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669736"></a>

## boost::icl::is_discrete::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_discrete.hpp, строка 37 · prototype

```
boost::icl::is_discrete::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<boost::detail::is_incrementable<Type>,mpl::or_<mpl::and_<mpl::not_<has_rep_type<Type>>,is_non_floating_point<Type>>,mpl::and_<has_rep_type<Type>,is_discrete<typename rep_type_of<Type>::type>>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669737"></a>

## boost::icl::is_discrete_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_discrete_interval.hpp, строка 19 · prototype

```
boost::icl::is_discrete_interval::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669738"></a>

## boost::icl::is_element_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_element_container.hpp, строка 24 · prototype

```
boost::icl::is_element_map::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_map<Type>,mpl::not_<is_interval_container<Type>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669739"></a>

## boost::icl::is_element_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_element_container.hpp, строка 33 · prototype

```
boost::icl::is_element_set::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<mpl::and_<is_set<Type>,mpl::not_<is_interval_container<Type>>>,is_std_set<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669740"></a>

## boost::icl::is_element_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_element_container.hpp, строка 45 · prototype

```
boost::icl::is_element_container::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_element_set<Type>,is_element_map<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669741"></a>

## boost::icl::is_icl_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_icl_container.hpp, строка 24 · prototype

```
boost::icl::is_icl_container::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_element_container<Type>,is_interval_container<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669742"></a>

## boost::icl::is_increasing::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_increasing.hpp, строка 20 · prototype

```
boost::icl::is_increasing::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669743"></a>

## boost::icl::is_increasing::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_increasing.hpp, строка 27 · prototype

```
boost::icl::is_increasing::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669744"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 22 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=(interval_bounds::undefined))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669745"></a>

## boost::icl::is_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 28 · prototype

```
boost::icl::is_interval::BOOST_STATIC_CONSTANT(bool,value=((interval_bound_type<Type>::value)<interval_bounds::undefined))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669746"></a>

## boost::icl::has_static_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 36 · prototype

```
boost::icl::has_static_bounds::BOOST_STATIC_CONSTANT(bool,value=((interval_bound_type<Type>::value)<interval_bounds::dynamic))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669747"></a>

## boost::icl::has_dynamic_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 43 · prototype

```
boost::icl::has_dynamic_bounds::BOOST_STATIC_CONSTANT(bool,value=(interval_bound_type<Type>::value==interval_bounds::dynamic))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669748"></a>

## boost::icl::has_asymmetric_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 50 · prototype

```
boost::icl::has_asymmetric_bounds::BOOST_STATIC_CONSTANT(bound_type,bounds=(interval_bound_type<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669749"></a>

## boost::icl::has_asymmetric_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 51 · prototype

```
boost::icl::has_asymmetric_bounds::BOOST_STATIC_CONSTANT(bool,value=(bounds==interval_bounds::static_left_open||bounds==interval_bounds::static_right_open))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669750"></a>

## boost::icl::has_symmetric_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 59 · prototype

```
boost::icl::has_symmetric_bounds::BOOST_STATIC_CONSTANT(bound_type,bounds=(interval_bound_type<Type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669751"></a>

## boost::icl::has_symmetric_bounds::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 60 · prototype

```
boost::icl::has_symmetric_bounds::BOOST_STATIC_CONSTANT(bool,value=(bounds==interval_bounds::static_closed||bounds==interval_bounds::static_open))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669752"></a>

## boost::icl::is_discrete_static::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 70 · prototype

```
boost::icl::is_discrete_static::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<has_static_bounds<Type>,is_discrete<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669753"></a>

## boost::icl::is_continuous_static::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 80 · prototype

```
boost::icl::is_continuous_static::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<has_static_bounds<Type>,is_continuous<domain_type>,has_asymmetric_bounds<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669754"></a>

## boost::icl::is_static_right_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 90 · prototype

```
boost::icl::is_static_right_open::BOOST_STATIC_CONSTANT(bool,value=(interval_bound_type<Type>::value==interval_bounds::static_right_open))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669755"></a>

## boost::icl::is_static_left_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 97 · prototype

```
boost::icl::is_static_left_open::BOOST_STATIC_CONSTANT(bool,value=(interval_bound_type<Type>::value==interval_bounds::static_left_open))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669756"></a>

## boost::icl::is_static_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 104 · prototype

```
boost::icl::is_static_open::BOOST_STATIC_CONSTANT(bool,value=(interval_bound_type<Type>::value==interval_bounds::static_open))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669757"></a>

## boost::icl::is_static_closed::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 111 · prototype

```
boost::icl::is_static_closed::BOOST_STATIC_CONSTANT(bool,value=(interval_bound_type<Type>::value==interval_bounds::static_closed))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669758"></a>

## boost::icl::is_discrete_static_closed::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 120 · prototype

```
boost::icl::is_discrete_static_closed::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_static_closed<Type>,is_discrete<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669759"></a>

## boost::icl::is_discrete_static_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 130 · prototype

```
boost::icl::is_discrete_static_open::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_static_open<Type>,is_discrete<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669760"></a>

## boost::icl::is_continuous_right_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 140 · prototype

```
boost::icl::is_continuous_right_open::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_static_right_open<Type>,is_continuous<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669761"></a>

## boost::icl::is_continuous_left_open::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 148 · prototype

```
boost::icl::is_continuous_left_open::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_static_left_open<Type>,is_continuous<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669762"></a>

## boost::icl::is_singelizable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval.hpp, строка 159 · prototype

```
boost::icl::is_singelizable::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<has_dynamic_bounds<Type>,is_discrete<domain_type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669763"></a>

## boost::icl::is_interval_container::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_container.hpp, строка 20 · prototype

```
boost::icl::is_interval_container::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669764"></a>

## boost::icl::is_interval_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_container.hpp, строка 27 · prototype

```
boost::icl::is_interval_map::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_container<Type>,is_map<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669765"></a>

## boost::icl::is_interval_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_container.hpp, строка 36 · prototype

```
boost::icl::is_interval_set::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_interval_container<Type>,mpl::not_<is_interval_map<Type>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669766"></a>

## boost::icl::is_interval_joiner::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_joiner.hpp, строка 18 · prototype

```
boost::icl::is_interval_joiner::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669767"></a>

## boost::icl::is_interval_separator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_separator.hpp, строка 18 · prototype

```
boost::icl::is_interval_separator::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669768"></a>

## boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_interval_splitter.hpp, строка 18 · prototype

```
boost::icl::is_interval_splitter::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669769"></a>

## boost::icl::is_strict_key_container_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_key_container_of.hpp, строка 66 · prototype

```
boost::icl::is_strict_key_container_of::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<is_map<ObjectT>,boost::is_same<KeyT,typename key_container_type_of<ObjectT>::type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669770"></a>

## boost::icl::is_key_container_of::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_key_container_of.hpp, строка 76 · prototype

```
boost::icl::is_key_container_of::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_strict_key_container_of<KeyT,ObjectT>,mpl::and_<mpl::or_<is_set<ObjectT>,is_map<ObjectT>>,boost::is_same<ObjectT,KeyT>>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669771"></a>

## boost::icl::is_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_map.hpp, строка 18 · prototype

```
boost::icl::is_map::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669772"></a>

## boost::icl::is_fixed_numeric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 23 · prototype

```
boost::icl::is_fixed_numeric::BOOST_STATIC_CONSTANT(bool,value=(0<std::numeric_limits<Type>::digits))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669773"></a>

## boost::icl::is_std_numeric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 29 · prototype

```
boost::icl::is_std_numeric::BOOST_STATIC_CONSTANT(bool,value=(std::numeric_limits<Type>::is_specialized))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669774"></a>

## boost::icl::is_std_integral::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 36 · prototype

```
boost::icl::is_std_integral::BOOST_STATIC_CONSTANT(bool,value=(std::numeric_limits<Type>::is_integer))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669775"></a>

## boost::icl::is_numeric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 43 · prototype

```
boost::icl::is_numeric::BOOST_STATIC_CONSTANT(bool,value=(mpl::or_<is_std_numeric<Type>,boost::is_integral<Type>,is_std_integral<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669776"></a>

## boost::icl::is_numeric::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 53 · prototype

```
boost::icl::is_numeric::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669777"></a>

## boost::icl::numeric_minimum::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 60 · function

```
bool boost::icl::numeric_minimum::is_less_than(Type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1669778"></a>

## boost::icl::numeric_minimum::is_less_than_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 61 · function

```
bool boost::icl::numeric_minimum::is_less_than_or(Type,bool)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-1669779"></a>

## boost::icl::numeric_minimum::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 67 · function

```
bool boost::icl::numeric_minimum::is_less_than(Type value)
```

AST · строки 67–68

```
68 Возвращает std::less<Type>()((std::numeric_limits<Type>::min)(), value)
```

<a id="sym-1669780"></a>

## boost::icl::numeric_minimum::is_less_than_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 70 · function

```
bool boost::icl::numeric_minimum::is_less_than_or(Type value,bool cond)
```

AST · строки 70–71

```
71 Возвращает cond || is_less_than(value)
```

<a id="sym-1669781"></a>

## boost::icl::numeric_minimum::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 77 · function

```
bool boost::icl::numeric_minimum::is_less_than(Type value)
```

AST · строки 77–78

```
78 Возвращает std::greater<Type>()((std::numeric_limits<Type>::max)(), value)
```

<a id="sym-1669782"></a>

## boost::icl::numeric_minimum::is_less_than_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 80 · function

```
bool boost::icl::numeric_minimum::is_less_than_or(Type value,bool cond)
```

AST · строки 80–81

```
81 Возвращает cond || is_less_than(value)
```

<a id="sym-1669783"></a>

## boost::icl::is_non_floating_point::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_numeric.hpp, строка 89 · prototype

```
boost::icl::is_non_floating_point::BOOST_STATIC_CONSTANT(bool,value=(mpl::not_<is_floating_point<Type>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669784"></a>

## boost::icl::is_set::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_set.hpp, строка 19 · prototype

```
boost::icl::is_set::BOOST_STATIC_CONSTANT(bool,value=is_std_set<Type>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669785"></a>

## boost::icl::is_total::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/is_total.hpp, строка 16 · prototype

```
boost::icl::is_total::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669786"></a>

## boost::icl::member_property::member_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/predicate.hpp, строка 32 · function

```
boost::icl::member_property::member_property(bool (Type::* pred)()const)
```

AST · строки 32–32

```
32 Инициализирует — : property<Type>(), m_pred(pred)
32 Пустое тело функции.
```

<a id="sym-1669787"></a>

## boost::icl::member_property::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/predicate.hpp, строка 33 · function

```
bool boost::icl::member_property::operator ()(const Type & x) const
```

AST · строки 33–33

```
33 Возвращает (x.*m_pred)()
```

<a id="sym-1669788"></a>

## boost::icl::represents::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/rep_type_of.hpp, строка 37 · prototype

```
boost::icl::represents::BOOST_STATIC_CONSTANT(bool,value=(mpl::and_<has_rep_type<Type>,boost::is_same<typename Type::rep,Rep>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669789"></a>

## boost::icl::succ

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 16 · function

```
IncrementableT boost::icl::succ(IncrementableT x)
```

AST · строки 16–16

```
16 Возвращает ++x
```

<a id="sym-1669790"></a>

## boost::icl::pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 19 · function

```
DecrementableT boost::icl::pred(DecrementableT x)
```

AST · строки 19–19

```
19 Возвращает --x
```

<a id="sym-1669791"></a>

## boost::icl::detail::successor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 30 · function

```
DomainT boost::icl::detail::successor::apply(DomainT value)
```

AST · строки 30–30

```
30 Возвращает ++value
```

<a id="sym-1669792"></a>

## boost::icl::detail::successor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 37 · function

```
DomainT boost::icl::detail::successor::apply(DomainT value)
```

AST · строки 37–37

```
37 Возвращает --value
```

<a id="sym-1669793"></a>

## boost::icl::detail::predecessor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 47 · function

```
DomainT boost::icl::detail::predecessor::apply(DomainT value)
```

AST · строки 47–47

```
47 Возвращает --value
```

<a id="sym-1669794"></a>

## boost::icl::detail::predecessor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 54 · function

```
DomainT boost::icl::detail::predecessor::apply(DomainT value)
```

AST · строки 54–54

```
54 Возвращает ++value
```

<a id="sym-1669795"></a>

## boost::icl::successor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 62 · function

```
DomainT boost::icl::successor::apply(DomainT value)
```

AST · строки 62–66

```
64 Возвращает detail::successor <DomainT, is_increasing<DomainT,Compare>::value>::apply(value)
```

<a id="sym-1669796"></a>

## boost::icl::predecessor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/succ_pred.hpp, строка 72 · function

```
DomainT boost::icl::predecessor::apply(DomainT value)
```

AST · строки 72–76

```
74 Возвращает detail::predecessor <DomainT, is_increasing<DomainT,Compare>::value>::apply(value)
```

<a id="sym-1669797"></a>

## boost::icl::to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/to_string.hpp, строка 31 · function

```
std::string boost::icl::to_string::apply(const Type & value)
```

AST · строки 31–36

```
33 Объявляет — std::stringstream repr;
34 Операция — repr << value
35 Возвращает repr.str()
```

<a id="sym-1669798"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 26 · prototype

```
std::string boost::icl::type_to_string::apply()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1669.md#sym-1668521) · [вариант 2](symbols-1669.md#sym-1668983) · [вариант 3](symbols-1670.md#sym-1669131) · [вариант 4](symbols-1670.md#sym-1669132) · [вариант 5](symbols-1670.md#sym-1669163) · [вариант 6](symbols-1670.md#sym-1669457) · [вариант 7](symbols-1670.md#sym-1669474) · [вариант 8](symbols-1670.md#sym-1669499) · [вариант 9](symbols-1670.md#sym-1669501) · [вариант 10](symbols-1670.md#sym-1669502) · [вариант 11](symbols-1670.md#sym-1669503) · [вариант 12](symbols-1670.md#sym-1669504) · [вариант 13](symbols-1670.md#sym-1669559) · [вариант 14](symbols-1670.md#sym-1669569) · [вариант 15](symbols-1670.md#sym-1669603) · [вариант 16](symbols-1670.md#sym-1669621) · [вариант 17](symbols-1670.md#sym-1669645) · [вариант 18](symbols-1670.md#sym-1669662) · [вариант 19](symbols-1670.md#sym-1669799) · [вариант 20](symbols-1670.md#sym-1669800) · [вариант 21](symbols-1670.md#sym-1669801) · [вариант 22](symbols-1670.md#sym-1669802) · [вариант 23](symbols-1670.md#sym-1669803) · [вариант 24](symbols-1670.md#sym-1669804) · [вариант 25](symbols-1670.md#sym-1669805) · [вариант 26](symbols-1670.md#sym-1669806) · [вариант 27](symbols-1670.md#sym-1669807) · [вариант 28](symbols-1670.md#sym-1669808) · [вариант 29](symbols-1670.md#sym-1669809) · [вариант 30](symbols-1670.md#sym-1669810) · [вариант 31](symbols-1670.md#sym-1669811) · [вариант 32](symbols-1670.md#sym-1669815) · [вариант 33](symbols-1670.md#sym-1669816)

Комментарий исходника

```
Convert the type to it's typestring
```

<a id="sym-1669799"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 31 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 31–31

```
31 Возвращает "bool"
```

<a id="sym-1669800"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 32 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 32–32

```
32 Возвращает "char"
```

<a id="sym-1669801"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 33 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 33–33

```
33 Возвращает "short"
```

<a id="sym-1669802"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 34 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 34–34

```
34 Возвращает "int"
```

<a id="sym-1669803"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 35 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 35–35

```
35 Возвращает "long"
```

<a id="sym-1669804"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 36 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 36–36

```
36 Возвращает "Long"
```

<a id="sym-1669805"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 38 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 38–38

```
38 Возвращает "char+"
```

<a id="sym-1669806"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 39 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 39–39

```
39 Возвращает "short+"
```

<a id="sym-1669807"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 40 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 40–40

```
40 Возвращает "int+"
```

<a id="sym-1669808"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 41 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 41–41

```
41 Возвращает "long+"
```

<a id="sym-1669809"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 42 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 42–42

```
42 Возвращает "Long+"
```

<a id="sym-1669810"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 44 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 44–44

```
44 Возвращает "flt"
```

<a id="sym-1669811"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 45 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 45–45

```
45 Возвращает "dbl"
```

<a id="sym-1669812"></a>

## boost::icl::unary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 51 · prototype

```
std::string boost::icl::unary_template_to_string::apply()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1670.md#sym-1669170) · [вариант 2](symbols-1670.md#sym-1669172) · [вариант 3](symbols-1670.md#sym-1669175) · [вариант 4](symbols-1670.md#sym-1669177) · [вариант 5](symbols-1670.md#sym-1669180) · [вариант 6](symbols-1670.md#sym-1669182) · [вариант 7](symbols-1670.md#sym-1669184) · [вариант 8](symbols-1670.md#sym-1669187) · [вариант 9](symbols-1670.md#sym-1669189) · [вариант 10](symbols-1670.md#sym-1669191) · [вариант 11](symbols-1670.md#sym-1669193) · [вариант 12](symbols-1670.md#sym-1669195) · [вариант 13](symbols-1670.md#sym-1669197) · [вариант 14](symbols-1670.md#sym-1669199) · [вариант 15](symbols-1670.md#sym-1669201) · [вариант 16](symbols-1670.md#sym-1669672)

<a id="sym-1669813"></a>

## boost::icl::type_to_string::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 57 · function

```
std::string boost::icl::type_to_string::to_string()
```

AST · строки 57–60

```
59 Возвращает unary_template_to_string<Unary>::apply()+"<"+type_to_string<Type>::apply()+">"
```

<a id="sym-1669814"></a>

## boost::icl::binary_template_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 67 · prototype

```
std::string boost::icl::binary_template_to_string::apply()
```

Реализация для этой записи пока не установлена.

<a id="sym-1669815"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 73 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 73–77

```
75 Возвращает binary_template_to_string<Binary>::apply()+ "<"+type_to_string<Type1>::apply()+","+type_to_string<Type2>::apply()+">"
```

<a id="sym-1669816"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/type_to_string.hpp, строка 84 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_TYPE_TO_STRING_HPP_JOFA_080416
```

AST · строки 84–84

```
84 Возвращает "string"
```

<a id="sym-1669817"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 17 · prototype

```
Type boost::icl::unit_element::value()
```

[Разбор связанной реализации](symbols-1670.md#sym-1669823)

<a id="sym-1669818"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 19 · function

```
bool boost::icl::unit_element::value()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1669819"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 20 · function

```
float boost::icl::unit_element::value()
```

AST · строки 20–20

```
20 Возвращает 1.0
```

<a id="sym-1669820"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 21 · function

```
double boost::icl::unit_element::value()
```

AST · строки 21–21

```
21 Возвращает 1.0
```

<a id="sym-1669821"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 22 · function

```
long double boost::icl::unit_element::value()
```

AST · строки 22–23

```
23 Возвращает 1.0
```

<a id="sym-1669822"></a>

## boost::icl::unit_element::string::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 27 · function

```
std::string boost::icl::unit_element::string::value()
```

Возвращает результат std::string с аргументами " ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–28

```
28 Возвращает std::string(" ")
```

<a id="sym-1669823"></a>

## boost::icl::unit_element::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/unit_element.hpp, строка 31 · function

```
Type boost::icl::unit_element::value()
```

AST · строки 31–32

```
32 Возвращает icl::succ(identity_element<Type>::value())
```

<a id="sym-1669824"></a>

## boost::icl::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/value_size.hpp, строка 17 · function

```
Type boost::icl::abs(Type val)
```

AST · строки 17–17

```
17 Возвращает val < 0 ? -val : val
```

<a id="sym-1669825"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/value_size.hpp, строка 32 · prototype

```
std::size_t boost::icl::value_size::apply(const Type & val)
```

[Разбор связанной реализации](symbols-1670.md#sym-1669828)

Комментарий исходника

```
The size of a value is used to be able to order values according to
their simplicity
```

<a id="sym-1669826"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/value_size.hpp, строка 36 · function

```
std::size_t boost::icl::value_size::apply(const int & value)
```

Возвращает результат abs с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает abs(value)
```

<a id="sym-1669827"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/value_size.hpp, строка 39 · function

```
std::size_t boost::icl::value_size::apply(const double & value)
```

AST · строки 39–40

```
40 Возвращает static_cast<int>(abs(value))
```

<a id="sym-1669828"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/type_traits/value_size.hpp, строка 43 · function

```
std::size_t boost::icl::value_size::apply(const Type & value)
```

Возвращает результат icl::iterative_size с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–44

```
44 Возвращает icl::iterative_size(value)
```

<a id="sym-1669829"></a>

## boost::implicit_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/implicit_cast.hpp, строка 31 · function

```
T boost::implicit_cast(typename boost::detail::icast_identity<T>::type x)
```

AST · строки 31–33

```
32 Возвращает x
```

<a id="sym-1669830"></a>

## boost::uint_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer.hpp, строка 142 · prototype

```
boost::uint_t::BOOST_STATIC_CONSTANT(int,s=6+(Bits<=::std::numeric_limits<unsigned long>::digits)+(Bits<=::std::numeric_limits<unsigned int>::digits)+(Bits<=::std::numeric_limits<unsigned short>::digits)+(Bits<=::std::numeric_limits<unsigned char>::digits))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
It's really not clear why this workaround should be needed... shrug I guess!  JM
```

<a id="sym-1669831"></a>

## boost::uint_value_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer.hpp, строка 225 · prototype

```
boost::uint_value_t::BOOST_STATIC_CONSTANT(unsigned,which=1+(MaxValue<=::boost::integer_traits<unsigned long>::const_max)+(MaxValue<=::boost::integer_traits<unsigned int>::const_max)+(MaxValue<=::boost::integer_traits<unsigned short>::const_max)+(MaxValue<=::boost::integer_traits<unsigned char>::const_max))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669832"></a>

## boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 30 · prototype

```
boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,new_value1=Value2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669833"></a>

## boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 31 · prototype

```
boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,new_value2=Value1%Value2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669834"></a>

## boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 46 · prototype

```
boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,value=next_step_type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669835"></a>

## boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 53 · prototype

```
boost::integer::detail::static_gcd_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,value=Value1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669836"></a>

## boost::integer::detail::static_lcm_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 62 · prototype

```
boost::integer::detail::static_lcm_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,value=Value1/gcd_type::value * Value2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669837"></a>

## boost::integer::detail::static_lcm_helper_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 70 · prototype

```
boost::integer::detail::static_lcm_helper_t::BOOST_STATIC_CONSTANT(static_gcd_type,value=0UL)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669838"></a>

## boost::integer::static_gcd::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 80 · prototype

```
boost::integer::static_gcd::BOOST_STATIC_CONSTANT(static_gcd_type,value=(detail::static_gcd_helper_t<Value1,Value2>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669839"></a>

## boost::integer::static_lcm::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_ct.hpp, строка 91 · prototype

```
boost::integer::static_lcm::BOOST_STATIC_CONSTANT(static_gcd_type,value=(detail::static_lcm_helper_t<Value1,Value2>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669840"></a>

## boost::integer::gcd_detail::constexpr_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 55 · function

```
BOOST_CONSTEXPR T boost::integer::gcd_detail::constexpr_min(T const & a,T const & b)
```

Границы Ctags · строки 55–58

```
57 Возвращает a < b ? a : b
```

<a id="sym-1669841"></a>

## boost::integer::gcd_detail::constexpr_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 62 · function

```
auto boost::integer::gcd_detail::constexpr_swap(T & a,T & b)
```

Возвращает результат a.swap с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает a.swap(b)
```

<a id="sym-1669842"></a>

## boost::integer::gcd_detail::constexpr_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 67 · function

```
void boost::integer::gcd_detail::constexpr_swap(T & a,U & b,...)
```

Границы Ctags · строки 67–72

```
69 Объявляет — T t(static_cast<T&&>(a));
70 Записывает в a значение static_cast<T&&>(b)
71 Записывает в b значение static_cast<T&&>(t)
```

<a id="sym-1669843"></a>

## boost::integer::gcd_detail::constexpr_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 75 · function

```
void boost::integer::gcd_detail::constexpr_swap(T & a,T & b)
```

Границы Ctags · строки 75–79

```
77 Объявляет — using std::swap;
78 Вызывает swap(a, b)
```

<a id="sym-1669844"></a>

## boost::integer::gcd_detail::gcd_traits_abs_defaults::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 89 · function

```
BOOST_CXX14_CONSTEXPR const T & boost::integer::gcd_detail::gcd_traits_abs_defaults::abs(const T & val)
```

Границы Ctags · строки 89–89

```
89 Возвращает val
```

<a id="sym-1669845"></a>

## boost::integer::gcd_detail::gcd_traits_abs_defaults::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 94 · function

```
T BOOST_CXX14_CONSTEXPR boost::integer::gcd_detail::gcd_traits_abs_defaults::abs(const T & val)
```

Границы Ctags · строки 94–98

```
97 Возвращает val < T(0) ? -val : val
```

<a id="sym-1669846"></a>

## boost::integer::gcd_detail::any_convert::any_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 111 · prototype

```
boost::integer::gcd_detail::any_convert::any_convert(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669847"></a>

## boost::integer::gcd_detail::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 119 · prototype

```
unlikely_size boost::integer::gcd_detail::operator <<=(any_convert,any_convert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669848"></a>

## boost::integer::gcd_detail::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 120 · prototype

```
unlikely_size boost::integer::gcd_detail::operator >>=(any_convert,any_convert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669849"></a>

## boost::integer::gcd_detail::gcd_traits_defaults::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 125 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits_defaults::make_odd(T & val)
```

Границы Ctags · строки 125–138

```
127 Объявляет — unsigned r = 0;
128 Цикл с условием — while (T(0) == (val & 1u))
130   Ветка препроцессора — #ifdef _MSC_VER // VC++ can't handle operator >>= in constexpr code for some reason
131     Записывает в val значение val >> 1
132     Ветка препроцессора — #else
133       Обновляет val операцией >>= с 1
135   Операция — ++r
137 Возвращает r
```

<a id="sym-1669850"></a>

## boost::integer::gcd_detail::gcd_traits_defaults::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 139 · function

```
BOOST_CXX14_CONSTEXPR bool boost::integer::gcd_detail::gcd_traits_defaults::less(const T & a,const T & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

Границы Ctags · строки 139–142

```
141 Возвращает a < b
```

<a id="sym-1669851"></a>

## boost::integer::gcd_detail::gcd_traits_defaults::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 144 · prototype

```
T & boost::integer::gcd_detail::gcd_traits_defaults::get_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1669852"></a>

## boost::integer::gcd_detail::gcd_traits::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 171 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::find_lsb(unsigned long val)
```

Границы Ctags · строки 171–176

```
173 Объявляет — unsigned long result;
174 Вызывает _BitScanForward(&result, val)
175 Возвращает result
```

<a id="sym-1669853"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 177 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned long & val)
```

Границы Ctags · строки 177–182

```
179 Объявляет — unsigned result = find_lsb(val);
180 Обновляет val операцией >>= с result
181 Возвращает result
```

<a id="sym-1669854"></a>

## boost::integer::gcd_detail::gcd_traits::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 190 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::find_lsb(unsigned __int64 mask)
```

Границы Ctags · строки 190–195

```
192 Объявляет — unsigned long result;
193 Вызывает _BitScanForward64(&result, mask)
194 Возвращает result
```

<a id="sym-1669855"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 196 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned __int64 & val)
```

Границы Ctags · строки 196–201

```
198 Объявляет — unsigned result = find_lsb(val);
199 Обновляет val операцией >>= с result
200 Возвращает result
```

<a id="sym-1669856"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 210 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(long & val)
```

Текст тела в диапазоне Ctags · строки 210–210

```
210 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669857"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 212 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned int & val)
```

Текст тела в диапазоне Ctags · строки 212–212

```
212 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669858"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 214 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(int & val)
```

Текст тела в диапазоне Ctags · строки 214–214

```
214 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669859"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 216 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned short & val)
```

Текст тела в диапазоне Ctags · строки 216–216

```
216 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669860"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 218 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(short & val)
```

Текст тела в диапазоне Ctags · строки 218–218

```
218 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669861"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 220 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned char & val)
```

Текст тела в диапазоне Ctags · строки 220–220

```
220 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669862"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 222 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(signed char & val)
```

Текст тела в диапазоне Ctags · строки 222–222

```
222 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669863"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 224 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(char & val)
```

Текст тела в диапазоне Ctags · строки 224–224

```
224 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669864"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 227 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(wchar_t & val)
```

Текст тела в диапазоне Ctags · строки 227–227

```
227 Строка реализации — unsigned result = gcd_traits<unsigned long>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669865"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 231 · function

```
BOOST_FORCEINLINE unsigned boost::integer::gcd_detail::gcd_traits::make_odd(__int64 & val)
```

Текст тела в диапазоне Ctags · строки 231–231

```
231 Строка реализации — unsigned result = gcd_traits<unsigned __int64>::find_lsb(val); val >>= result; return result; }
```

<a id="sym-1669866"></a>

## boost::integer::gcd_detail::gcd_traits::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 239 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::find_lsb(unsigned mask)
```

Возвращает результат __builtin_ctz с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает __builtin_ctz(mask)
```

<a id="sym-1669867"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 243 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned & val)
```

Границы Ctags · строки 243–248

```
245 Объявляет — unsigned result = find_lsb(val);
246 Обновляет val операцией >>= с result
247 Возвращает result
```

<a id="sym-1669868"></a>

## boost::integer::gcd_detail::gcd_traits::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 253 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::find_lsb(unsigned long mask)
```

Возвращает результат __builtin_ctzl с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–256

```
255 Возвращает __builtin_ctzl(mask)
```

<a id="sym-1669869"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 257 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned long & val)
```

Границы Ctags · строки 257–262

```
259 Объявляет — unsigned result = find_lsb(val);
260 Обновляет val операцией >>= с result
261 Возвращает result
```

<a id="sym-1669870"></a>

## boost::integer::gcd_detail::gcd_traits::find_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 267 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::find_lsb(boost::ulong_long_type mask)
```

Возвращает результат __builtin_ctzll с аргументами mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–270

```
269 Возвращает __builtin_ctzll(mask)
```

<a id="sym-1669871"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 271 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(boost::ulong_long_type & val)
```

Границы Ctags · строки 271–276

```
273 Объявляет — unsigned result = find_lsb(val);
274 Обновляет val операцией >>= с result
275 Возвращает result
```

<a id="sym-1669872"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 285 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(boost::long_long_type & val)
```

Границы Ctags · строки 285–285

```
285 Объявляет — unsigned result = gcd_traits<boost::ulong_long_type>::find_lsb(val);
285 Обновляет val операцией >>= с result
285 Возвращает result
```

<a id="sym-1669873"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 289 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(long & val)
```

Границы Ctags · строки 289–289

```
289 Объявляет — unsigned result = gcd_traits<unsigned long>::find_lsb(val);
289 Обновляет val операцией >>= с result
289 Возвращает result
```

<a id="sym-1669874"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 293 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(int & val)
```

Границы Ctags · строки 293–293

```
293 Объявляет — unsigned result = gcd_traits<unsigned long>::find_lsb(val);
293 Обновляет val операцией >>= с result
293 Возвращает result
```

<a id="sym-1669875"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 297 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned short & val)
```

Границы Ctags · строки 297–297

```
297 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
297 Обновляет val операцией >>= с result
297 Возвращает result
```

<a id="sym-1669876"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 301 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(short & val)
```

Границы Ctags · строки 301–301

```
301 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
301 Обновляет val операцией >>= с result
301 Возвращает result
```

<a id="sym-1669877"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 305 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(unsigned char & val)
```

Границы Ctags · строки 305–305

```
305 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
305 Обновляет val операцией >>= с result
305 Возвращает result
```

<a id="sym-1669878"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 309 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(signed char & val)
```

Границы Ctags · строки 309–309

```
309 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
309 Обновляет val операцией >>= с result
309 Возвращает result
```

<a id="sym-1669879"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 313 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(char & val)
```

Границы Ctags · строки 313–313

```
313 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
313 Обновляет val операцией >>= с result
313 Возвращает result
```

<a id="sym-1669880"></a>

## boost::integer::gcd_detail::gcd_traits::make_odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 318 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR unsigned boost::integer::gcd_detail::gcd_traits::make_odd(wchar_t & val)
```

Границы Ctags · строки 318–318

```
318 Объявляет — unsigned result = gcd_traits<unsigned>::find_lsb(val);
318 Обновляет val операцией >>= с result
318 Возвращает result
```

<a id="sym-1669881"></a>

## boost::integer::gcd_detail::mixed_binary_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 328 · function

```
BOOST_CXX14_CONSTEXPR T boost::integer::gcd_detail::mixed_binary_gcd(T u,T v)
```

Границы Ctags · строки 328–356

```
330 Если (gcd_traits<T>::less(u, v))
331   Вызывает constexpr_swap(u, v)
333 Объявляет — unsigned shifts = 0;
335 Если (u == T(0))
336   Возвращает v
337 Если (v == T(0))
338   Возвращает u
340 Записывает в shifts значение constexpr_min(gcd_traits<T>::make_odd(u), gcd_traits<T>::make_odd(v))
342 Цикл с условием — while(gcd_traits<T>::less(1, v))
344   Обновляет u операцией %= с v
345   Обновляет v операцией -= с u
346   Если (u == T(0))
347     Возвращает v << shifts
348   Если (v == T(0))
349     Возвращает u << shifts
350   Вызывает gcd_traits<T>::make_odd(u)
351   Вызывает gcd_traits<T>::make_odd(v)
352   Если (gcd_traits<T>::less(u, v))
353     Вызывает constexpr_swap(u, v)
355 Возвращает (v == 1 ? v : u) << shifts
```

<a id="sym-1669882"></a>

## boost::integer::gcd_detail::Stein_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 363 · function

```
BOOST_CXX14_CONSTEXPR SteinDomain boost::integer::gcd_detail::Stein_gcd(SteinDomain m,SteinDomain n)
```

Границы Ctags · строки 363–385

```
365 Вызывает BOOST_ASSERT(m >= 0)
366 Вызывает BOOST_ASSERT(n >= 0)
367 Если (m == SteinDomain(0))
368   Возвращает n
369 Если (n == SteinDomain(0))
370   Возвращает m
372 Объявляет — unsigned d_m = gcd_traits<SteinDomain>::make_odd(m);
373 Объявляет — unsigned d_n = gcd_traits<SteinDomain>::make_odd(n);
375 Цикл с условием — while (m != n)
377   Если (n > m)
378     Вызывает constexpr_swap(n, m)
379   Обновляет m операцией -= с n
380   Вызывает gcd_traits<SteinDomain>::make_odd(m)
383 Обновляет m операцией <<= с constexpr_min(d_m, d_n)
384 Возвращает m
```

<a id="sym-1669883"></a>

## boost::integer::gcd_detail::Euclid_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 394 · function

```
BOOST_CXX14_CONSTEXPR EuclideanDomain boost::integer::gcd_detail::Euclid_gcd(EuclideanDomain a,EuclideanDomain b)
```

Границы Ctags · строки 394–402

```
396 Цикл с условием — while (b != EuclideanDomain(0))
398   Обновляет a операцией %= с b
399   Вызывает constexpr_swap(a, b)
401 Возвращает a
```

<a id="sym-1669884"></a>

## boost::integer::gcd_detail::optimal_gcd_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 407 · function

```
BOOST_CXX14_CONSTEXPR BOOST_DEDUCED_TYPENAME enable_if_c<gcd_traits<T>::method==method_mixed,T>::type boost::integer::gcd_detail::optimal_gcd_select(T const & a,T const & b)
```

Возвращает результат gcd_detail::mixed_binary_gcd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–410

```
409 Возвращает gcd_detail::mixed_binary_gcd(a, b)
```

<a id="sym-1669885"></a>

## boost::integer::gcd_detail::optimal_gcd_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 414 · function

```
BOOST_CXX14_CONSTEXPR BOOST_DEDUCED_TYPENAME enable_if_c<gcd_traits<T>::method==method_binary,T>::type boost::integer::gcd_detail::optimal_gcd_select(T const & a,T const & b)
```

Возвращает результат gcd_detail::Stein_gcd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 414–417

```
416 Возвращает gcd_detail::Stein_gcd(a, b)
```

<a id="sym-1669886"></a>

## boost::integer::gcd_detail::optimal_gcd_select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 421 · function

```
BOOST_CXX14_CONSTEXPR BOOST_DEDUCED_TYPENAME enable_if_c<gcd_traits<T>::method==method_euclid,T>::type boost::integer::gcd_detail::optimal_gcd_select(T const & a,T const & b)
```

Возвращает результат gcd_detail::Euclid_gcd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 421–424

```
423 Возвращает gcd_detail::Euclid_gcd(a, b)
```

<a id="sym-1669887"></a>

## boost::integer::gcd_detail::lcm_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 427 · function

```
BOOST_CXX14_CONSTEXPR T boost::integer::gcd_detail::lcm_imp(const T & a,const T & b)
```

Границы Ctags с фрагментами · строки 427–435

```
429 Объявляет — T temp = boost::integer::gcd_detail::optimal_gcd_select(a, b);
430 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_GCC_VERSION, < 40500)
431   Возвращает (temp != T(0)) ? T(a / temp * b) : T(0)
432   Ветка препроцессора — #else
433     Возвращает temp != T(0) ? T(a / temp * b) : T(0)
```

<a id="sym-1669888"></a>

## boost::integer::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 441 · function

```
BOOST_CXX14_CONSTEXPR Integer boost::integer::gcd(Integer const & a,Integer const & b)
```

Границы Ctags · строки 441–448

```
443 Если (a == (std::numeric_limits<Integer>::min)())
444   Возвращает a == static_cast<Integer>(0) ? gcd_detail::gcd_traits<Integer>::abs(b) : boost::integer::gcd(static_cast<Integer>(a % b), b)
445 Иначе
445   Если (b == (std::numeric_limits<Integer>::min)())
446     Возвращает b == static_cast<Integer>(0) ? gcd_detail::gcd_traits<Integer>::abs(a) : boost::integer::gcd(a, static_cast<Integer>(b % a))
447 Возвращает gcd_detail::optimal_gcd_select(static_cast<Integer>(gcd_detail::gcd_traits<Integer>::abs(a)), static_cast<Integer>(gcd_detail::gcd_traits<Integer>::abs(b)))
```

<a id="sym-1669889"></a>

## boost::integer::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 451 · function

```
BOOST_CXX14_CONSTEXPR Integer boost::integer::lcm(Integer const & a,Integer const & b)
```

Границы Ctags · строки 451–454

```
453 Возвращает gcd_detail::lcm_imp(static_cast<Integer>(gcd_detail::gcd_traits<Integer>::abs(a)), static_cast<Integer>(gcd_detail::gcd_traits<Integer>::abs(b)))
```

<a id="sym-1669890"></a>

## boost::integer::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 461 · function

```
BOOST_CXX14_CONSTEXPR Integer boost::integer::gcd(Integer const & a,Integer const & b,const Integer & c,Args const &...args)
```

Границы Ctags · строки 461–465

```
463 Объявляет — Integer t = gcd(b, c, args...);
464 Возвращает t == 1 ? 1 : gcd(a, t)
```

<a id="sym-1669891"></a>

## boost::integer::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 468 · function

```
BOOST_CXX14_CONSTEXPR Integer boost::integer::lcm(Integer const & a,Integer const & b,Integer const & c,Args const &...args)
```

Границы Ctags · строки 468–471

```
470 Возвращает lcm(a, lcm(b, c, args...))
```

<a id="sym-1669892"></a>

## boost::integer::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 477 · function

```
boost::enable_if_c<std::numeric_limits<Integer>::is_specialized,boost::rational<Integer>>::type boost::integer::gcd(boost::rational<Integer> const & a,boost::rational<Integer> const & b)
```

AST · строки 477–480

```
479 Возвращает boost::rational<Integer>(static_cast<Integer>(gcd(a.numerator(), b.numerator())), static_cast<Integer>(lcm(a.denominator(), b.denominator())))
```

<a id="sym-1669893"></a>

## boost::integer::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 483 · function

```
boost::enable_if_c<std::numeric_limits<Integer>::is_specialized,boost::rational<Integer>>::type boost::integer::lcm(boost::rational<Integer> const & a,boost::rational<Integer> const & b)
```

AST · строки 483–486

```
485 Возвращает boost::rational<Integer>(static_cast<Integer>(lcm(a.numerator(), b.numerator())), static_cast<Integer>(gcd(a.denominator(), b.denominator())))
```

<a id="sym-1669894"></a>

## boost::integer::gcd_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 502 · function

```
std::pair<typename std::iterator_traits<I>::value_type,I> boost::integer::gcd_range(I first,I last)
```

Границы Ctags · строки 502–515

```
504 Вызывает BOOST_ASSERT(first != last)
505 Операция — typedef typename std::iterator_traits<I>::value_type T;
507 Объявляет — T d = *first;
508 Операция — ++first
509 Цикл с условием — while (d != T(1) && first != last)
511   Записывает в d значение gcd(d, *first)
512   Операция — ++first
514 Возвращает std::make_pair(d, first)
```

<a id="sym-1669895"></a>

## boost::integer::lcm_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 518 · function

```
std::pair<typename std::iterator_traits<I>::value_type,I> boost::integer::lcm_range(I first,I last)
```

Границы Ctags · строки 518–531

```
520 Вызывает BOOST_ASSERT(first != last)
521 Операция — typedef typename std::iterator_traits<I>::value_type T;
523 Объявляет — T d = *first;
524 Операция — ++first
525 Цикл с условием — while (d != T(0) && first != last)
527   Записывает в d значение lcm(d, *first)
528   Операция — ++first
530 Возвращает std::make_pair(d, first)
```

<a id="sym-1669896"></a>

## boost::integer::gcd_evaluator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 545 · function

```
IntegerType boost::integer::gcd_evaluator::operator ()(IntegerType const & a,IntegerType const & b) const
```

Возвращает результат boost::integer::gcd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает boost::integer::gcd(a, b)
```

<a id="sym-1669897"></a>

## boost::integer::lcm_evaluator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/common_factor_rt.hpp, строка 563 · function

```
IntegerType boost::integer::lcm_evaluator::operator ()(IntegerType const & a,IntegerType const & b) const
```

Возвращает результат boost::integer::lcm с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает boost::integer::lcm(a, b)
```

<a id="sym-1669898"></a>

## boost::integer::extended_euclidean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/extended_euclidean.hpp, строка 30 · function

```
boost::enable_if_c<std::numeric_limits<Z>::is_signed,euclidean_result_t<Z>>::type boost::integer::extended_euclidean(Z m,Z n)
```

AST · строки 30–80

```
32 Если (m < 1 || n < 1)
34   Вызывает BOOST_THROW_EXCEPTION(std::domain_error("extended_euclidean: arguments must be strictly positive"))
37 Объявляет — bool swapped = false;
38 Если (m < n)
40   Записывает в swapped значение true
41   Вызывает boost::core::invoke_swap(m, n)
43 Объявляет — Z u0 = m;
44 Объявляет — Z u1 = 1;
45 Объявляет — Z u2 = 0;
46 Объявляет — Z v0 = n;
47 Объявляет — Z v1 = 0;
48 Объявляет — Z v2 = 1;
49 Объявляет — Z w0;
50 Объявляет — Z w1;
51 Объявляет — Z w2;
52 Цикл с условием — while(v0 > 0)
54   Объявляет — Z q = u0/v0;
55   Записывает в w0 значение u0 - q*v0
56   Записывает в w1 значение u1 - q*v1
57   Записывает в w2 значение u2 - q*v2
58   Записывает в u0 значение v0
59   Записывает в u1 значение v1
60   Записывает в u2 значение v2
61   Записывает в v0 значение w0
62   Записывает в v1 значение w1
63   Записывает в v2 значение w2
66 Объявляет — euclidean_result_t< Z > result;
67 Записывает в result.gcd значение u0
68 Если (!swapped)
70   Записывает в result.x значение u1
71   Записывает в result.y значение u2
73 Иначе
75   Записывает в result.x значение u2
76   Записывает в result.y значение u1
79 Возвращает result
```

<a id="sym-1669899"></a>

## boost::detail::max_pow2_less::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 43 · prototype

```
boost::detail::max_pow2_less::BOOST_STATIC_CONSTANT(unsigned int,value=n)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669900"></a>

## boost::detail::integer_log2_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 47 · function

```
boost::disable_if<boost::is_integral<T>,int>::type boost::detail::integer_log2_impl(T x)
```

AST · строки 47–71

```
49 Объявляет — unsigned int n = detail::max_pow2_less< std::numeric_limits< T >::digits, CHAR_BIT / 2u >::value;
54 Объявляет — int result = 0;
55 Цикл с условием — while (x != 1)
57   Объявляет — T t(x >> n);
58   Если (t)
60     Обновляет result операцией += с static_cast< int >(n)
61     Ветка препроцессора — #if !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
62       Записывает в x значение static_cast< T&& >(t)
63       Ветка препроцессора — #else
64         Записывает в x значение t
67   Обновляет n операцией >>= с 1u
70 Возвращает result
```

<a id="sym-1669901"></a>

## boost::detail::integer_log2_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 74 · function

```
boost::enable_if<boost::is_integral<T>,int>::type boost::detail::integer_log2_impl(T x)
```

AST · строки 74–82

```
80 Возвращает static_cast< int >((sizeof(T) * CHAR_BIT - 1u) - boost::core::countl_zero(static_cast< typename boost::make_unsigned< T >::type >(x)))
```

<a id="sym-1669902"></a>

## boost::detail::integer_log2_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 87 · function

```
int boost::detail::integer_log2_impl(boost::uint128_type x)
```

AST · строки 87–94

```
89 Объявляет — const boost::uint64_t x_hi = static_cast< boost::uint64_t >(x >> 64u);
90 Если (x_hi != 0u)
91   Возвращает 127 - boost::core::countl_zero(x_hi)
92 Иначе
93   Возвращает 63 - boost::core::countl_zero(static_cast< boost::uint64_t >(x))
```

<a id="sym-1669903"></a>

## boost::detail::integer_log2_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 96 · function

```
int boost::detail::integer_log2_impl(boost::int128_type x)
```

AST · строки 96–99

```
98 Возвращает detail::integer_log2_impl(static_cast< boost::uint128_type >(x))
```

<a id="sym-1669904"></a>

## boost::integer_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_log2.hpp, строка 109 · function

```
int boost::integer_log2(T x)
```

AST · строки 109–113

```
111 Вызывает BOOST_ASSERT(x > 0)
112 Возвращает detail::integer_log2_impl(x)
```

<a id="sym-1669905"></a>

## boost::high_bit_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 48 · prototype

```
boost::high_bit_mask_t::BOOST_STATIC_CONSTANT(least,high_bit=(least (1u)<<Bit))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669906"></a>

## boost::high_bit_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 49 · prototype

```
boost::high_bit_mask_t::BOOST_STATIC_CONSTANT(fast,high_bit_fast=(fast (1u)<<Bit))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669907"></a>

## boost::high_bit_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 51 · prototype

```
boost::high_bit_mask_t::BOOST_STATIC_CONSTANT(std::size_t,bit_position=Bit)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669908"></a>

## boost::low_bits_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 71 · prototype

```
boost::low_bits_mask_t::BOOST_STATIC_CONSTANT(least,sig_bits=least (~(least (~(least (0u)))<<Bits)))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669909"></a>

## boost::low_bits_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 72 · prototype

```
boost::low_bits_mask_t::BOOST_STATIC_CONSTANT(fast,sig_bits_fast=fast (sig_bits))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669910"></a>

## boost::low_bits_mask_t::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 74 · prototype

```
boost::low_bits_mask_t::BOOST_STATIC_CONSTANT(std::size_t,bit_count=Bits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669911"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 97 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669912"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 100 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669913"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 104 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669914"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 108 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669915"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 116 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(boost::ulong_long_type)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669916"></a>

## boost::BOOST_LOW_BITS_MASK_SPECIALIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/integer_mask.hpp, строка 120 · prototype

```
boost::BOOST_LOW_BITS_MASK_SPECIALIZE(unsigned __int64)
```

[Одноимённые определения макроса](macros.md#macro-103)

<a id="sym-1669917"></a>

## boost::integer::mod_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/mod_inverse.hpp, строка 23 · function

```
Z boost::integer::mod_inverse(Z a,Z modulus)
```

AST · строки 23–50

```
25 Если (modulus < Z(2))
27   Вызывает BOOST_THROW_EXCEPTION(std::domain_error("mod_inverse: modulus must be > 1"))
30 Записывает в a значение a % modulus
31 Если (a == Z(0))
34   Возвращает Z(0)
36 Объявляет — boost::integer::euclidean_result_t<Z> u = boost::integer::extended_euclidean(a, modulus);
37 Если (u.gcd > Z(1))
39   Возвращает Z(0)
42 Цикл с условием — while (u.x <= Z(0))
44   Обновляет u.x операцией += с modulus
49 Возвращает u.x
```

<a id="sym-1669918"></a>

## boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 51 · prototype

```
boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT(bool,c=(argument_type (1)<<n<<n)!=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669919"></a>

## boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 52 · prototype

```
boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT(result_type,value=!c * n+choose_initial_n<2* c * n>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669920"></a>

## boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 61 · prototype

```
boost::detail::static_log2_impl::choose_initial_n::BOOST_STATIC_CONSTANT(result_type,value=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669921"></a>

## boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 88 · prototype

```
boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT(bool,c=(x>> n)>0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669922"></a>

## boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 89 · prototype

```
boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT(result_type,value=c * n+(static_log2_impl<(x>> c * n),n/2>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669923"></a>

## boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 98 · prototype

```
boost::detail::static_log2_impl::static_log2_impl::BOOST_STATIC_CONSTANT(result_type,value=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669924"></a>

## boost::static_log2::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_log2.hpp, строка 113 · prototype

```
boost::static_log2::BOOST_STATIC_CONSTANT(static_log2_result_type,value=detail::static_log2_impl::static_log2_impl<x>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669925"></a>

## boost::static_signed_min::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_min_max.hpp, строка 25 · prototype

```
boost::static_signed_min::BOOST_STATIC_CONSTANT(static_min_max_signed_type,value=(Value1> Value2)?Value2:Value1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669926"></a>

## boost::static_signed_max::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_min_max.hpp, строка 31 · prototype

```
boost::static_signed_max::BOOST_STATIC_CONSTANT(static_min_max_signed_type,value=(Value1<Value2)?Value2:Value1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669927"></a>

## boost::static_unsigned_min::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_min_max.hpp, строка 37 · prototype

```
boost::static_unsigned_min::BOOST_STATIC_CONSTANT(static_min_max_unsigned_type,value=(Value1> Value2)?Value2:Value1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669928"></a>

## boost::static_unsigned_max::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer/static_min_max.hpp, строка 44 · prototype

```
boost::static_unsigned_max::BOOST_STATIC_CONSTANT(static_min_max_unsigned_type,value=(Value1<Value2)?Value2:Value1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669929"></a>

## boost::integer_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer_traits.hpp, строка 47 · prototype

```
boost::integer_traits::BOOST_STATIC_CONSTANT(bool,is_integral=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669930"></a>

## boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer_traits.hpp, строка 55 · prototype

```
boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT(bool,is_integral=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669931"></a>

## boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer_traits.hpp, строка 56 · prototype

```
boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT(T,const_min=min_val)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669932"></a>

## boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/integer_traits.hpp, строка 57 · prototype

```
boost::detail::integer_traits_base::BOOST_STATIC_CONSTANT(T,const_max=max_val)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669933"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::node_pool::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 81 · function

```
type * boost::interprocess::ipcdetail::adaptive_pool_base::node_pool::get(void * p)
```

AST · строки 81–82

```
82 Возвращает static_cast<type*>(p)
```

<a id="sym-1669934"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 120 · prototype

```
adaptive_pool_base & boost::interprocess::ipcdetail::adaptive_pool_base::operator =(const adaptive_pool_base<Version2,T2,SegmentManager2,N2,F2,O2> &)
```

Комментарий исходника

```
!Not assignable from related adaptive_pool_base
```

<a id="sym-1669935"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 129 · function

```
boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base(segment_manager * segment_mngr)
```

AST · строки 129–130

```
130 Инициализирует — : mp_node_pool(ipcdetail::get_or_create_node_pool<typename node_pool<0>::type>(segment_mngr))
130 Пустое тело функции.
```

<a id="sym-1669936"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 134 · function

```
boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base(const adaptive_pool_base & other)
```

AST · строки 134–138

```
135 Инициализирует — : mp_node_pool(other.get_node_pool())
137 Вызывает node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool))->inc_ref_count()
```

<a id="sym-1669937"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 141 · function

```
adaptive_pool_base & boost::interprocess::ipcdetail::adaptive_pool_base::operator =(const adaptive_pool_base & other)
```

Границы Ctags · строки 141–146

```
143 Объявляет — adaptive_pool_base c(other);
144 Вызывает boost::adl_move_swap(*this, c)
145 Возвращает *this
```

<a id="sym-1669938"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 152 · function

```
boost::interprocess::ipcdetail::adaptive_pool_base::adaptive_pool_base(const adaptive_pool_base<Version,T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 152–154

```
154 Инициализирует — : mp_node_pool(ipcdetail::get_or_create_node_pool<typename node_pool<0>::type>(other.get_segment_manager()))
154 Пустое тело функции.
```

<a id="sym-1669939"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::~adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 158 · function

```
boost::interprocess::ipcdetail::adaptive_pool_base::~adaptive_pool_base()
```

AST · строки 158–159

```
159 Вызывает ipcdetail::destroy_node_pool_if_last_link(node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool)))
```

<a id="sym-1669940"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 163 · function

```
void * boost::interprocess::ipcdetail::adaptive_pool_base::get_node_pool() const
```

Возвращает результат ipcdetail::to_raw_pointer с аргументами mp_node_pool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–164

```
164 Возвращает ipcdetail::to_raw_pointer(mp_node_pool)
```

<a id="sym-1669941"></a>

## boost::interprocess::ipcdetail::adaptive_pool_base::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 168 · function

```
segment_manager * boost::interprocess::ipcdetail::adaptive_pool_base::get_segment_manager() const
```

AST · строки 168–169

```
169 Возвращает node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool))->get_segment_manager()
```

<a id="sym-1669942"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 173 · function

```
void boost::interprocess::ipcdetail::swap(self_t & alloc1,self_t & alloc2)
```

Передаёт управление boost::adl_move_swap с аргументами alloc1.mp_node_pool, alloc2.mp_node_pool. Сам вызов записан как отдельная инструкция.

AST · строки 173–174

```
174 Вызывает boost::adl_move_swap(alloc1.mp_node_pool, alloc2.mp_node_pool)
```

<a id="sym-1669943"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 185 · function

```
bool boost::interprocess::ipcdetail::operator ==(const adaptive_pool_base<V,T,S,NPC,F,OP> & alloc1,const adaptive_pool_base<V,T,S,NPC,F,OP> & alloc2)
```

AST · строки 185–187

```
187 Возвращает alloc1.get_node_pool() == alloc2.get_node_pool()
```

<a id="sym-1669944"></a>

## boost::interprocess::ipcdetail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 192 · function

```
bool boost::interprocess::ipcdetail::operator !=(const adaptive_pool_base<V,T,S,NPC,F,OP> & alloc1,const adaptive_pool_base<V,T,S,NPC,F,OP> & alloc2)
```

AST · строки 192–194

```
194 Возвращает alloc1.get_node_pool() != alloc2.get_node_pool()
```

<a id="sym-1669945"></a>

## boost::interprocess::ipcdetail::adaptive_pool_v1::adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 222 · function

```
boost::interprocess::ipcdetail::adaptive_pool_v1::adaptive_pool_v1(SegmentManager * segment_mngr)
```

AST · строки 222–224

```
223 Инициализирует — : base_t(segment_mngr)
224 Пустое тело функции.
```

<a id="sym-1669946"></a>

## boost::interprocess::ipcdetail::adaptive_pool_v1::adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 227 · function

```
boost::interprocess::ipcdetail::adaptive_pool_v1::adaptive_pool_v1(const adaptive_pool_v1<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 227–230

```
229 Инициализирует — : base_t(other)
230 Пустое тело функции.
```

<a id="sym-1669947"></a>

## boost::interprocess::adaptive_pool::adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 282 · function

```
boost::interprocess::adaptive_pool::adaptive_pool(SegmentManager * segment_mngr)
```

AST · строки 282–284

```
283 Инициализирует — : base_t(segment_mngr)
284 Пустое тело функции.
```

<a id="sym-1669948"></a>

## boost::interprocess::adaptive_pool::adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 287 · function

```
boost::interprocess::adaptive_pool::adaptive_pool(const adaptive_pool<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 287–290

```
289 Инициализирует — : base_t(other)
290 Пустое тело функции.
```

<a id="sym-1669949"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 452 · prototype

```
bool boost::interprocess::operator ==(const adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of adaptive_pool
```

<a id="sym-1669950"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/adaptive_pool.hpp, строка 458 · prototype

```
bool boost::interprocess::operator !=(const adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of adaptive_pool
```

<a id="sym-1669951"></a>

## boost::interprocess::allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 83 · prototype

```
allocator & boost::interprocess::allocator::operator =(const allocator<T2,SegmentManager2> &)
```

Комментарий исходника

```
Not assignable from related allocator
```

<a id="sym-1669952"></a>

## boost::interprocess::allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 86 · prototype

```
allocator & boost::interprocess::allocator::operator =(const allocator &)
```

Комментарий исходника

```
Not assignable from other allocator
```

<a id="sym-1669953"></a>

## boost::interprocess::allocator::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 126 · function

```
segment_manager * boost::interprocess::allocator::get_segment_manager() const
```

Возвращает результат ipcdetail::to_raw_pointer с аргументами mp_mngr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–127

```
127 Возвращает ipcdetail::to_raw_pointer(mp_mngr)
```

<a id="sym-1669954"></a>

## boost::interprocess::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 131 · function

```
boost::interprocess::allocator::allocator(segment_manager * segment_mngr)
```

AST · строки 131–132

```
132 Инициализирует — : mp_mngr(segment_mngr)
132 Пустое тело функции.
```

<a id="sym-1669955"></a>

## boost::interprocess::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 136 · function

```
boost::interprocess::allocator::allocator(const allocator & other)
```

AST · строки 136–137

```
137 Инициализирует — : mp_mngr(other.get_segment_manager())
137 Пустое тело функции.
```

<a id="sym-1669956"></a>

## boost::interprocess::allocator::allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 142 · function

```
boost::interprocess::allocator::allocator(const allocator<T2,SegmentManager> & other)
```

AST · строки 142–143

```
143 Инициализирует — : mp_mngr(other.get_segment_manager())
143 Пустое тело функции.
```

<a id="sym-1669957"></a>

## boost::interprocess::allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 147 · function

```
pointer boost::interprocess::allocator::allocate(size_type count,cvoid_ptr hint=0)
```

AST · строки 147–154

```
149 Операция — (void)hint
150 Если (size_overflows<sizeof(T)>(count))
151   Выбрасывает исключение — throw bad_alloc();
153 Возвращает pointer(static_cast<value_type*>(mp_mngr->allocate(count*sizeof(T))))
```

<a id="sym-1669958"></a>

## boost::interprocess::allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 158 · function

```
void boost::interprocess::allocator::deallocate(const pointer & ptr,size_type)
```

AST · строки 158–159

```
159 Вызывает mp_mngr->deallocate((void*)ipcdetail::to_raw_pointer(ptr))
```

<a id="sym-1669959"></a>

## boost::interprocess::allocator::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 163 · function

```
size_type boost::interprocess::allocator::max_size() const
```

AST · строки 163–164

```
164 Возвращает mp_mngr->get_size()/sizeof(T)
```

<a id="sym-1669960"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 168 · function

```
void boost::interprocess::swap(self_t & alloc1,self_t & alloc2)
```

Передаёт управление boost::adl_move_swap с аргументами alloc1.mp_mngr, alloc2.mp_mngr. Сам вызов записан как отдельная инструкция.

AST · строки 168–169

```
169 Вызывает boost::adl_move_swap(alloc1.mp_mngr, alloc2.mp_mngr)
```

<a id="sym-1669961"></a>

## boost::interprocess::allocator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 174 · function

```
size_type boost::interprocess::allocator::size(const pointer & p) const
```

AST · строки 174–177

```
176 Возвращает (size_type)mp_mngr->size(ipcdetail::to_raw_pointer(p))/sizeof(T)
```

<a id="sym-1669962"></a>

## boost::interprocess::allocator::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 179 · function

```
pointer boost::interprocess::allocator::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 179–186

```
182 Объявляет — value_type *reuse_raw = ipcdetail::to_raw_pointer(reuse);
183 Объявляет — pointer const p = mp_mngr->allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse_raw);
184 Записывает в reuse значение reuse_raw
185 Возвращает p
```

<a id="sym-1669963"></a>

## boost::interprocess::allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 194 · function

```
void boost::interprocess::allocator::allocate_many(size_type elem_size,size_type num_elements,multiallocation_chain & chain)
```

AST · строки 194–200

```
196 Если (size_overflows<sizeof(T)>(elem_size))
197   Выбрасывает исключение — throw bad_alloc();
199 Вызывает mp_mngr->allocate_many(elem_size*sizeof(T), num_elements, chain)
```

<a id="sym-1669964"></a>

## boost::interprocess::allocator::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 205 · function

```
void boost::interprocess::allocator::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 205–208

```
207 Вызывает mp_mngr->allocate_many(elem_sizes, n_elements, sizeof(T), chain)
```

<a id="sym-1669965"></a>

## boost::interprocess::allocator::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 216 · function

```
void boost::interprocess::allocator::deallocate_many(multiallocation_chain & chain)
```

Передаёт управление mp_mngr->deallocate_many с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 216–217

```
217 Вызывает mp_mngr->deallocate_many(chain)
```

<a id="sym-1669966"></a>

## boost::interprocess::allocator::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 222 · function

```
pointer boost::interprocess::allocator::allocate_one()
```

Возвращает результат this->allocate с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–223

```
223 Возвращает this->allocate(1)
```

<a id="sym-1669967"></a>

## boost::interprocess::allocator::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 231 · function

```
void boost::interprocess::allocator::allocate_individual(size_type num_elements,multiallocation_chain & chain)
```

Передаёт управление this->allocate_many с аргументами 1, num_elements, chain. Сам вызов записан как отдельная инструкция.

AST · строки 231–232

```
232 Вызывает this->allocate_many(1, num_elements, chain)
```

<a id="sym-1669968"></a>

## boost::interprocess::allocator::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 237 · function

```
void boost::interprocess::allocator::deallocate_one(const pointer & p)
```

Возвращает результат this->deallocate с аргументами p, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–238

```
238 Возвращает this->deallocate(p, 1)
```

<a id="sym-1669969"></a>

## boost::interprocess::allocator::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 246 · function

```
void boost::interprocess::allocator::deallocate_individual(multiallocation_chain & chain)
```

Передаёт управление this->deallocate_many с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 246–247

```
247 Вызывает this->deallocate_many(chain)
```

<a id="sym-1669970"></a>

## boost::interprocess::allocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 251 · function

```
pointer boost::interprocess::allocator::address(reference value) const
```

AST · строки 251–252

```
252 Возвращает pointer(boost::container::dtl::addressof(value))
```

<a id="sym-1669971"></a>

## boost::interprocess::allocator::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 256 · function

```
const_pointer boost::interprocess::allocator::address(const_reference value) const
```

AST · строки 256–257

```
257 Возвращает const_pointer(boost::container::dtl::addressof(value))
```

<a id="sym-1669972"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 263 · function

```
bool boost::interprocess::operator ==(const allocator<T,SegmentManager> & alloc1,const allocator<T,SegmentManager> & alloc2)
```

AST · строки 263–265

```
265 Возвращает alloc1.get_segment_manager() == alloc2.get_segment_manager()
```

<a id="sym-1669973"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/allocator.hpp, строка 270 · function

```
bool boost::interprocess::operator !=(const allocator<T,SegmentManager> & alloc1,const allocator<T,SegmentManager> & alloc2)
```

AST · строки 270–272

```
272 Возвращает alloc1.get_segment_manager() != alloc2.get_segment_manager()
```

<a id="sym-1669974"></a>

## boost::interprocess::ipcdetail::cached_adaptive_pool_v1::cached_adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 83 · function

```
boost::interprocess::ipcdetail::cached_adaptive_pool_v1::cached_adaptive_pool_v1(SegmentManager * segment_mngr,size_type max_cached_nodes=base_t::DEFAULT_MAX_CACHED_NODES)
```

AST · строки 83–86

```
85 Инициализирует — : base_t(segment_mngr, max_cached_nodes)
86 Пустое тело функции.
```

<a id="sym-1669975"></a>

## boost::interprocess::ipcdetail::cached_adaptive_pool_v1::cached_adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 89 · function

```
boost::interprocess::ipcdetail::cached_adaptive_pool_v1::cached_adaptive_pool_v1(const cached_adaptive_pool_v1<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 89–93

```
92 Инициализирует — : base_t(other)
93 Пустое тело функции.
```

<a id="sym-1669976"></a>

## boost::interprocess::cached_adaptive_pool::cached_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 161 · function

```
boost::interprocess::cached_adaptive_pool::cached_adaptive_pool(SegmentManager * segment_mngr,std::size_t max_cached_nodes=base_t::DEFAULT_MAX_CACHED_NODES)
```

AST · строки 161–164

```
163 Инициализирует — : base_t(segment_mngr, max_cached_nodes)
164 Пустое тело функции.
```

<a id="sym-1669977"></a>

## boost::interprocess::cached_adaptive_pool::cached_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 167 · function

```
boost::interprocess::cached_adaptive_pool::cached_adaptive_pool(const cached_adaptive_pool<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 167–170

```
169 Инициализирует — : base_t(other)
170 Пустое тело функции.
```

<a id="sym-1669978"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 339 · prototype

```
bool boost::interprocess::operator ==(const cached_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const cached_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of cached_adaptive_pool
```

<a id="sym-1669979"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_adaptive_pool.hpp, строка 345 · prototype

```
bool boost::interprocess::operator !=(const cached_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const cached_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of cached_adaptive_pool
```

<a id="sym-1669980"></a>

## boost::interprocess::ipcdetail::cached_node_allocator_v1::cached_node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 78 · function

```
boost::interprocess::ipcdetail::cached_node_allocator_v1::cached_node_allocator_v1(SegmentManager * segment_mngr,size_type max_cached_nodes=base_t::DEFAULT_MAX_CACHED_NODES)
```

AST · строки 78–81

```
80 Инициализирует — : base_t(segment_mngr, max_cached_nodes)
81 Пустое тело функции.
```

<a id="sym-1669981"></a>

## boost::interprocess::ipcdetail::cached_node_allocator_v1::cached_node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 84 · function

```
boost::interprocess::ipcdetail::cached_node_allocator_v1::cached_node_allocator_v1(const cached_node_allocator_v1<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 84–88

```
87 Инициализирует — : base_t(other)
88 Пустое тело функции.
```

<a id="sym-1669982"></a>

## boost::interprocess::cached_node_allocator::cached_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 133 · function

```
boost::interprocess::cached_node_allocator::cached_node_allocator(SegmentManager * segment_mngr,size_type max_cached_nodes=base_t::DEFAULT_MAX_CACHED_NODES)
```

AST · строки 133–136

```
135 Инициализирует — : base_t(segment_mngr, max_cached_nodes)
136 Пустое тело функции.
```

<a id="sym-1669983"></a>

## boost::interprocess::cached_node_allocator::cached_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 139 · function

```
boost::interprocess::cached_node_allocator::cached_node_allocator(const cached_node_allocator<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 139–142

```
141 Инициализирует — : base_t(other)
142 Пустое тело функции.
```

<a id="sym-1669984"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 311 · prototype

```
bool boost::interprocess::operator ==(const cached_node_allocator<T,S,NPC> & alloc1,const cached_node_allocator<T,S,NPC> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of cached_node_allocator
```

<a id="sym-1669985"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/cached_node_allocator.hpp, строка 317 · prototype

```
bool boost::interprocess::operator !=(const cached_node_allocator<T,S,NPC> & alloc1,const cached_node_allocator<T,S,NPC> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of cached_node_allocator
```

<a id="sym-1669986"></a>

## boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1669987"></a>

## boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool(const private_adaptive_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669988"></a>

## boost::interprocess::ipcdetail::private_adaptive_node_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 65 · prototype

```
private_adaptive_node_pool & boost::interprocess::ipcdetail::private_adaptive_node_pool::operator =(const private_adaptive_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1669989"></a>

## boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 74 · function

```
boost::interprocess::ipcdetail::private_adaptive_node_pool::private_adaptive_node_pool(segment_manager * segment_mngr)
```

AST · строки 74–76

```
75 Инициализирует — : base_t(segment_mngr, NodeSize, NodesPerBlock, MaxFreeBlocks, OverheadPercent)
76 Пустое тело функции.
```

<a id="sym-1669990"></a>

## boost::interprocess::ipcdetail::private_adaptive_node_pool::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 79 · function

```
segment_manager * boost::interprocess::ipcdetail::private_adaptive_node_pool::get_segment_manager() const
```

AST · строки 79–80

```
80 Возвращает static_cast<segment_manager*>(base_t::get_segment_manager_base())
```

<a id="sym-1669991"></a>

## boost::interprocess::ipcdetail::shared_adaptive_node_pool::shared_adaptive_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/adaptive_node_pool.hpp, строка 104 · function

```
boost::interprocess::ipcdetail::shared_adaptive_node_pool::shared_adaptive_node_pool(SegmentManager * segment_mgnr)
```

AST · строки 104–106

```
105 Инициализирует — : base_t(segment_mgnr)
106 Пустое тело функции.
```

<a id="sym-1669992"></a>

## boost::interprocess::ipcdetail::get_or_create_node_pool_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 86 · function

```
void boost::interprocess::ipcdetail::get_or_create_node_pool_func::operator ()()
```

AST · строки 86–94

```
89 Записывает в mp_node_pool значение mp_segment_manager->template find_or_construct <NodePool>(boost::interprocess::unique_instance)(mp_segment_manager)
92 Если (mp_node_pool != 0)
93   Вызывает mp_node_pool->inc_ref_count()
```

<a id="sym-1669993"></a>

## boost::interprocess::ipcdetail::get_or_create_node_pool_func::get_or_create_node_pool_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 98 · function

```
boost::interprocess::ipcdetail::get_or_create_node_pool_func::get_or_create_node_pool_func(typename NodePool::segment_manager * mngr)
```

AST · строки 98–99

```
99 Инициализирует — : mp_segment_manager(mngr)
99 Пустое тело функции.
```

<a id="sym-1669994"></a>

## boost::interprocess::ipcdetail::get_or_create_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 106 · function

```
NodePool * boost::interprocess::ipcdetail::get_or_create_node_pool(typename NodePool::segment_manager * mgnr)
```

AST · строки 106–111

```
108 Объявляет — ipcdetail::get_or_create_node_pool_func<NodePool> func(mgnr);
109 Вызывает mgnr->atomic_func(func)
110 Возвращает func.mp_node_pool
```

<a id="sym-1669995"></a>

## boost::interprocess::ipcdetail::destroy_if_last_link_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 121 · function

```
void boost::interprocess::ipcdetail::destroy_if_last_link_func::operator ()()
```

AST · строки 121–128

```
124 Если (mp_node_pool->dec_ref_count() != 0)
124   Завершает вызов без значения
127 Вызывает mp_node_pool->get_segment_manager()->template destroy<NodePool>(boost::interprocess::unique_instance)
```

<a id="sym-1669996"></a>

## boost::interprocess::ipcdetail::destroy_if_last_link_func::destroy_if_last_link_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 132 · function

```
boost::interprocess::ipcdetail::destroy_if_last_link_func::destroy_if_last_link_func(NodePool * pool)
```

AST · строки 132–134

```
133 Инициализирует — : mp_node_pool(pool)
134 Пустое тело функции.
```

<a id="sym-1669997"></a>

## boost::interprocess::ipcdetail::destroy_node_pool_if_last_link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 142 · function

```
void boost::interprocess::ipcdetail::destroy_node_pool_if_last_link(NodePool * pool)
```

AST · строки 142–149

```
145 Объявляет — typename NodePool::segment_manager *mngr = pool->get_segment_manager();
147 Объявляет — destroy_if_last_link_func<NodePool>func(pool);
148 Вызывает mngr->atomic_func(func)
```

<a id="sym-1669998"></a>

## boost::interprocess::ipcdetail::cache_impl::cache_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 168 · function

```
boost::interprocess::ipcdetail::cache_impl::cache_impl(segment_manager * segment_mngr,size_type max_cached_nodes)
```

AST · строки 168–171

```
169 Инициализирует — : mp_node_pool(get_or_create_node_pool<NodePool>(segment_mngr)) , m_max_cached_nodes(max_cached_nodes)
171 Пустое тело функции.
```

<a id="sym-1669999"></a>

## boost::interprocess::ipcdetail::cache_impl::cache_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 173 · function

```
boost::interprocess::ipcdetail::cache_impl::cache_impl(const cache_impl & other)
```

AST · строки 173–178

```
174 Инициализирует — : mp_node_pool(other.get_node_pool()) , m_max_cached_nodes(other.get_max_cached_nodes())
177 Вызывает mp_node_pool->inc_ref_count()
```

<a id="sym-1670000"></a>

## boost::interprocess::ipcdetail::cache_impl::~cache_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 180 · function

```
boost::interprocess::ipcdetail::cache_impl::~cache_impl()
```

AST · строки 180–184

```
182 Вызывает this->deallocate_all_cached_nodes()
183 Вызывает ipcdetail::destroy_node_pool_if_last_link(ipcdetail::to_raw_pointer(mp_node_pool))
```

