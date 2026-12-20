# Записи 826001–827000

[По модулям](README.md) · [Предыдущий том](symbols-0826.md) · [Следующий том](symbols-0828.md)

<a id="sym-826001"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 356 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_one_impl(Matcher,Current &&)
```

AST · строки 356–358

```
356 Пустое тело функции.
```

<a id="sym-826002"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 364 · function

```
traits::void_t<decltype(std::declval<Frame> ()->traverse (* current)) > cti::detail::traversal::async_traversal_point::async_traverse_one_impl(container_category_tag<false,false>,Current && current)
```

AST · строки 364–383

```
369 Если (!frame_->traverse(*current))
372   Объявляет — auto hierarchy = std::tuple_cat(std::make_tuple(current.next()), hierarchy_);
376   Вызывает detach()
381   Вызывает frame_->async_continue(*current, std::move(hierarchy))
```

<a id="sym-826003"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 388 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_one_impl(container_category_tag<true,IsTupleLike>,Current && current)
```

AST · строки 388–392

```
390 Объявляет — auto range = make_dynamic_async_range(*current);
391 Вызывает fork(std::move(range), std::forward<Current>(current))
```

<a id="sym-826004"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 396 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_one_impl(container_category_tag<false,true>,Current && current)
```

AST · строки 396–400

```
398 Объявляет — auto range = make_static_range(*current);
399 Вызывает fork(std::move(range), std::forward<Current>(current))
```

<a id="sym-826005"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 404 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_one(Current && current)
```

AST · строки 404–408

```
405 Операция — using ElementType = std::decay_t<decltype(*current)>;
406 Возвращает async_traverse_one_impl(container_category_of_t<ElementType>{}, std::forward<Current>(current))
```

<a id="sym-826006"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_one_checked

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 413 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_one_checked(Current && current)
```

AST · строки 413–417

```
414 Если (!is_detached())
415   Вызывает async_traverse_one(std::forward<Current>(current))
```

<a id="sym-826007"></a>

## cti::detail::traversal::async_traversal_point::async_traverse_static_async_range

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 420 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse_static_async_range(std::integer_sequence<std::size_t,Sequence...>,Current && current)
```

AST · строки 420–427

```
422 Объявляет — int dummy[] = {0, (async_traverse_one_checked(current.relocate( std::integral_constant<std::size_t, Sequence>{})), 0)...};
425 Операция — (void)dummy
426 Операция — (void)current
```

<a id="sym-826008"></a>

## cti::detail::traversal::async_traversal_point::async_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 431 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse(static_async_range<Target,Begin,End> current)
```

Передаёт управление async_traverse_static_async_range с аргументами  explicit_range_sequence_of_t<Begin, End>{}, current. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
432 Вызывает async_traverse_static_async_range( explicit_range_sequence_of_t<Begin, End>{}, current)
```

<a id="sym-826009"></a>

## cti::detail::traversal::async_traversal_point::async_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 438 · function

```
void cti::detail::traversal::async_traversal_point::async_traverse(dynamic_async_range<Begin,Sentinel> range)
```

AST · строки 438–446

```
439 Если (!is_detached())
440   Цикл — for (/**/; !range.is_finished(); ++range)
441     Вызывает async_traverse_one(range)
442     Если (is_detached())
443       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-826010"></a>

## cti::detail::traversal::resume_state_callable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 461 · function

```
void cti::detail::traversal::resume_state_callable::operator ()(Frame && frame,Current && current,Hierarchy &&...hierarchy) const
```

AST · строки 461–466

```
463 Объявляет — bool detached = false;
464 Вызывает next(detached, std::forward<Frame>(frame), std::forward<Current>(current), std::forward<Hierarchy>(hierarchy)...)
```

<a id="sym-826011"></a>

## cti::detail::traversal::resume_state_callable::next

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 469 · function

```
void cti::detail::traversal::resume_state_callable::next(bool & detached,Frame && frame,Current && current) const
```

AST · строки 469–484

```
472 Если (!current.is_finished())
473   Объявляет — traversal_point_of_t<Frame> point(frame, std::make_tuple(), detached);
475   Вызывает point.async_traverse(std::forward<Current>(current))
478   Если (detached)
479     Завершает вызов без значения
483 Вызывает frame->async_complete()
```

<a id="sym-826012"></a>

## cti::detail::traversal::resume_state_callable::next

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 490 · function

```
void cti::detail::traversal::resume_state_callable::next(bool & detached,Frame && frame,Current && current,Parent && parent,Hierarchy &&...hierarchy) const
```

AST · строки 490–513

```
494 Если (!current.is_finished())
497   Объявляет — traversal_point_of_t<Frame, Parent, Hierarchy...> point( frame, std::make_tuple(parent, hierarchy...), detached);
500   Вызывает point.async_traverse(std::forward<Current>(current))
503   Если (detached)
504     Завершает вызов без значения
510 Вызывает next(detached, std::forward<Frame>(frame), std::forward<Parent>(parent).next(), std::forward<Hierarchy>(hierarchy)...)
```

<a id="sym-826013"></a>

## cti::detail::traversal::resume_traversal_callable::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 517 · function

```
void cti::detail::traversal::resume_traversal_callable::operator ()()
```

AST · строки 517–520

```
518 Объявляет — auto hierarchy = std::tuple_cat(std::make_tuple(frame_), state_);
519 Вызывает traits::unpack(resume_state_callable{}, std::move(hierarchy))
```

<a id="sym-826014"></a>

## cti::detail::traversal::apply_pack_transform_async

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse-async.hpp, строка 541 · function

```
auto cti::detail::traversal::apply_pack_transform_async(Visitor && visitor,Args &&...args)
```

AST · строки 541–575

```
544 Операция — using types = async_traversal_types<Visitor, Args...>;
545 Операция — using frame_t = typename types::frame_t;
546 Операция — using visitor_t = typename types::visitor_t;
549 Операция — static_assert(std::is_base_of<std::enable_shared_from_this<visitor_t>, visitor_t>::value, "The visitor must inherit std::enable_shared_from_this!");
554 Операция — static_assert(std::has_virtual_destructor<visitor_t>::value, "The visitor must have a virtual destructor!");
560 Объявляет — auto frame = std::make_shared<frame_t>(std::forward<Visitor>(visitor), std::forward<Args>(args)...);
564 Объявляет — auto range = std::make_tuple(make_static_range(frame->head()));
567 Объявляет — auto resumer = make_resume_traversal_callable(frame, std::move(range));
570 Вызывает resumer()
574 Возвращает std::static_pointer_cast<visitor_t>(std::move(frame))
```

<a id="sym-826015"></a>

## cti::detail::traversal::spreading::spread_box::spread_box

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 55 · function

```
cti::detail::traversal::spreading::spread_box::spread_box(std::tuple<T...> boxed)
```

AST · строки 55–57

```
56 Инициализирует — : boxed_(std::move(boxed))
56 Пустое тело функции.
```

<a id="sym-826016"></a>

## cti::detail::traversal::spreading::spread_box::unbox

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 59 · function

```
std::tuple<T...> cti::detail::traversal::spreading::spread_box::unbox()
```

Возвращает результат std::move с аргументами boxed_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает std::move(boxed_)
```

<a id="sym-826017"></a>

## cti::detail::traversal::spreading::spread_box::spread_box

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 66 · function

```
cti::detail::traversal::spreading::spread_box::spread_box()
```

AST · строки 66–67

```
66 Пустое тело функции.
```

<a id="sym-826018"></a>

## cti::detail::traversal::spreading::spread_box::spread_box

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 68 · function

```
cti::detail::traversal::spreading::spread_box::spread_box(std::tuple<>)
```

AST · строки 68–69

```
68 Пустое тело функции.
```

<a id="sym-826019"></a>

## cti::detail::traversal::spreading::spread_box::unbox

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 71 · function

```
std::tuple<> cti::detail::traversal::spreading::spread_box::unbox() const
```

AST · строки 71–73

```
72 Возвращает std::tuple<>{}
```

<a id="sym-826020"></a>

## cti::detail::traversal::spreading::empty_spread

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 78 · function

```
spread_box<> cti::detail::traversal::spreading::empty_spread()
```

AST · строки 78–80

```
79 Возвращает spread_box<>{}
```

<a id="sym-826021"></a>

## cti::detail::traversal::spreading::unpack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 98 · function

```
T cti::detail::traversal::spreading::unpack(T && type)
```

AST · строки 98–100

```
99 Возвращает std::forward<T>(type)
```

<a id="sym-826022"></a>

## cti::detail::traversal::spreading::unpack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 102 · function

```
decltype(type.unbox ()) cti::detail::traversal::spreading::unpack(spread_box<T...> type)
```

Возвращает результат type.unbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
103 Возвращает type.unbox()
```

<a id="sym-826023"></a>

## cti::detail::traversal::spreading::unpack_or_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 115 · function

```
decltype(unpack (std::forward<T> (type))) cti::detail::traversal::spreading::unpack_or_void(T && type)
```

AST · строки 115–118

```
117 Возвращает unpack(std::forward<T>(type))
```

<a id="sym-826024"></a>

## cti::detail::traversal::spreading::unpack_or_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 119 · function

```
void cti::detail::traversal::spreading::unpack_or_void(spread_box<>)
```

AST · строки 119–120

```
119 Пустое тело функции.
```

<a id="sym-826025"></a>

## cti::detail::traversal::spreading::undecorate

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 125 · function

```
std::tuple<T> cti::detail::traversal::spreading::undecorate(T && type)
```

AST · строки 125–127

```
126 Возвращает std::tuple<T>{std::forward<T>(type)}
```

<a id="sym-826026"></a>

## cti::detail::traversal::spreading::undecorate

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 129 · function

```
decltype(type.unbox ()) cti::detail::traversal::spreading::undecorate(spread_box<T...> type)
```

Возвращает результат type.unbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает type.unbox()
```

<a id="sym-826027"></a>

## cti::detail::traversal::spreading::tupelizer_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 140 · function

```
Type<First,T...> cti::detail::traversal::spreading::tupelizer_base::operator ()(First && first,T &&...args) const
```

AST · строки 140–143

```
141 Возвращает Type<First, T...>{std::forward<First>(first), std::forward<T>(args)...}
```

<a id="sym-826028"></a>

## cti::detail::traversal::spreading::tupelizer_base::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 147 · function

```
EmptyType cti::detail::traversal::spreading::tupelizer_base::operator ()() const
```

AST · строки 147–149

```
148 Возвращает EmptyType{}
```

<a id="sym-826029"></a>

## cti::detail::traversal::spreading::flat_arraylizer::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 177 · function

```
array_type_of_t<First,T...> cti::detail::traversal::spreading::flat_arraylizer::operator ()(First && first,T &&...args) const
```

AST · строки 177–181

```
179 Возвращает array_type_of_t<First, T...>{ {std::forward<First>(first), std::forward<T>(args)...}}
```

<a id="sym-826030"></a>

## cti::detail::traversal::spreading::flat_arraylizer::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 183 · function

```
auto cti::detail::traversal::spreading::flat_arraylizer::operator ()() const
```

Возвращает результат empty_spread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает empty_spread()
```

<a id="sym-826031"></a>

## cti::detail::traversal::spreading::apply_spread_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 191 · function

```
decltype(traits::unpack (std::forward<C> (callable),std::tuple_cat (undecorate (std::forward<T> (args))...))) cti::detail::traversal::spreading::apply_spread_impl(std::true_type,C && callable,T &&...args)
```

AST · строки 191–197

```
195 Возвращает traits::unpack(std::forward<C>(callable), std::tuple_cat(undecorate(std::forward<T>(args))...))
```

<a id="sym-826032"></a>

## cti::detail::traversal::spreading::apply_spread_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 202 · function

```
decltype(std::forward<C> (callable)(std::forward<T> (args)...)) cti::detail::traversal::spreading::apply_spread_impl(std::false_type,C && callable,T &&...args)
```

AST · строки 202–205

```
204 Возвращает std::forward<C>(callable)(std::forward<T>(args)...)
```

<a id="sym-826033"></a>

## cti::detail::traversal::spreading::map_spread

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 213 · function

```
decltype(apply_spread_impl (is_any_spread_t<T...>{},std::forward<C> (callable),std::forward<T> (args)...)) cti::detail::traversal::spreading::map_spread(C && callable,T &&...args)
```

AST · строки 213–222

```
220 Возвращает apply_spread_impl(is_any_spread_t<T...>{}, std::forward<C>(callable), std::forward<T>(args)...)
```

<a id="sym-826034"></a>

## cti::detail::traversal::spreading::tupelize

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 227 · function

```
decltype(map_spread (tupelizer_of_t<>{},std::forward<T> (args)...)) cti::detail::traversal::spreading::tupelize(T &&...args)
```

AST · строки 227–230

```
229 Возвращает map_spread(tupelizer_of_t<>{}, std::forward<T>(args)...)
```

<a id="sym-826035"></a>

## cti::detail::traversal::spreading::flat_tupelize_to

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 237 · function

```
decltype(map_spread (flat_tupelizer_of_t<Type>{},std::forward<T> (args)...)) cti::detail::traversal::spreading::flat_tupelize_to(T &&...args)
```

AST · строки 237–241

```
240 Возвращает map_spread(flat_tupelizer_of_t<Type>{}, std::forward<T>(args)...)
```

<a id="sym-826036"></a>

## cti::detail::traversal::spreading::flat_arraylize_to

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 249 · function

```
decltype(map_spread (flat_arraylizer<Type>{},std::forward<T> (args)...)) cti::detail::traversal::spreading::flat_arraylize_to(T &&...args)
```

AST · строки 249–252

```
251 Возвращает map_spread(flat_arraylizer<Type>{}, std::forward<T>(args)...)
```

<a id="sym-826037"></a>

## cti::detail::traversal::spreading::voidify_empty_tuple

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 257 · function

```
std::tuple<First,Rest...> cti::detail::traversal::spreading::voidify_empty_tuple(std::tuple<First,Rest...> val)
```

Возвращает результат std::move с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает std::move(val)
```

<a id="sym-826038"></a>

## cti::detail::traversal::spreading::voidify_empty_tuple

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 260 · function

```
void cti::detail::traversal::spreading::voidify_empty_tuple(std::tuple<>)
```

AST · строки 260–261

```
260 Пустое тело функции.
```

<a id="sym-826039"></a>

## cti::detail::traversal::spreading::tupelize_or_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 268 · function

```
decltype(auto) cti::detail::traversal::spreading::tupelize_or_void(T &&...args)
```

AST · строки 268–270

```
269 Возвращает voidify_empty_tuple(tupelize(std::forward<T>(args)...))
```

<a id="sym-826040"></a>

## cti::detail::traversal::container_remapping::rebind_container

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 318 · function

```
Base<NewType> cti::detail::traversal::container_remapping::rebind_container(Base<OldType> const &)
```

AST · строки 318–320

```
319 Возвращает Base<NewType>()
```

<a id="sym-826041"></a>

## cti::detail::traversal::container_remapping::rebind_container

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 335 · function

```
Base<NewType,NewAllocator> cti::detail::traversal::container_remapping::rebind_container(Base<OldType,OldAllocator> const & container)
```

AST · строки 335–340

```
339 Возвращает Base<NewType, NewAllocator>(NewAllocator(container.get_allocator()))
```

<a id="sym-826042"></a>

## cti::detail::traversal::container_remapping::container_accessor::container_accessor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 353 · function

```
cti::detail::traversal::container_remapping::container_accessor::container_accessor(C container)
```

AST · строки 353–354

```
353 Инициализирует — : container_(container)
353 Пустое тело функции.
```

<a id="sym-826043"></a>

## cti::detail::traversal::container_remapping::container_accessor::begin

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 356 · function

```
decltype(container_.begin ()) cti::detail::traversal::container_remapping::container_accessor::begin()
```

Возвращает результат container_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–358

```
357 Возвращает container_.begin()
```

<a id="sym-826044"></a>

## cti::detail::traversal::container_remapping::container_accessor::end

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 360 · function

```
decltype(container_.end ()) cti::detail::traversal::container_remapping::container_accessor::end()
```

Возвращает результат container_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–362

```
361 Возвращает container_.end()
```

<a id="sym-826045"></a>

## cti::detail::traversal::container_remapping::container_accessor::container_accessor

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 370 · function

```
cti::detail::traversal::container_remapping::container_accessor::container_accessor(C && container)
```

AST · строки 370–371

```
370 Инициализирует — : container_(std::move(container))
370 Пустое тело функции.
```

<a id="sym-826046"></a>

## cti::detail::traversal::container_remapping::container_accessor::begin

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 373 · function

```
decltype(std::make_move_iterator (container_.begin ())) cti::detail::traversal::container_remapping::container_accessor::begin()
```

AST · строки 373–375

```
374 Возвращает std::make_move_iterator(container_.begin())
```

<a id="sym-826047"></a>

## cti::detail::traversal::container_remapping::container_accessor::end

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 377 · function

```
decltype(std::make_move_iterator (container_.end ())) cti::detail::traversal::container_remapping::container_accessor::end()
```

AST · строки 377–379

```
378 Возвращает std::make_move_iterator(container_.end())
```

<a id="sym-826048"></a>

## cti::detail::traversal::container_remapping::container_accessor_of

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 383 · function

```
container_accessor<T> cti::detail::traversal::container_remapping::container_accessor_of(T && container)
```

AST · строки 383–386

```
385 Возвращает container_accessor<T>(std::forward<T>(container))
```

<a id="sym-826049"></a>

## cti::detail::traversal::container_remapping::reserve_if

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 459 · function

```
void cti::detail::traversal::container_remapping::reserve_if(std::true_type,Dest && dest,Source && source)
```

AST · строки 459–462

```
461 Вызывает dest.reserve(source.size())
```

<a id="sym-826050"></a>

## cti::detail::traversal::container_remapping::reserve_if

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 464 · function

```
void cti::detail::traversal::container_remapping::reserve_if(std::false_type,Dest &&,Source &&)
```

AST · строки 464–466

```
464 Пустое тело функции.
```

<a id="sym-826051"></a>

## cti::detail::traversal::container_remapping::remap_container

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 470 · function

```
decltype(rebind_container<mapped_type_from_t<T,M>> (container)) cti::detail::traversal::container_remapping::remap_container(container_mapping_tag<false,false>,M && mapper,T && container)
```

AST · строки 470–497

```
473 Операция — static_assert(has_push_back<std::decay_t<T>, element_of_t<T>>::value, "Can only remap containers that provide a push_back " "method!");
479 Объявляет — auto remapped = rebind_container<mapped_type_from_t<T, M>>(container);
483 Вызывает reserve_if( is_reservable_from<std::decay_t<T>, std::decay_t<decltype(remapped)>>{}, remapped, container)
491 Перебор — for (auto&& val : container_accessor_of(std::forward<T>(container)))
492   Вызывает remapped.push_back(spreading::unpack( std::forward<M>(mapper)(std::forward<decltype(val)>(val))))
496 Возвращает remapped
```

<a id="sym-826052"></a>

## cti::detail::traversal::container_remapping::remap_container

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 502 · function

```
std::decay_t<T> cti::detail::traversal::container_remapping::remap_container(container_mapping_tag<false,true>,M && mapper,T && container)
```

AST · строки 502–509

```
504 Перебор — for (auto&& val : container_accessor_of(std::forward<T>(container)))
505   Записывает в val значение spreading::unpack( std::forward<M>(mapper)(std::forward<decltype(val)>(val)))
508 Возвращает std::forward<T>(container)
```

<a id="sym-826053"></a>

## cti::detail::traversal::container_remapping::remap_container

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 513 · function

```
decltype(spreading::empty_spread ()) cti::detail::traversal::container_remapping::remap_container(container_mapping_tag<true,false>,M && mapper,T && container)
```

AST · строки 513–522

```
515 Перебор — for (auto&& val : container_accessor_of(std::forward<T>(container)))
518   Вызывает std::forward<M>(mapper)(std::forward<decltype(val)>(val))
521 Возвращает spreading::empty_spread()
```

<a id="sym-826054"></a>

## cti::detail::traversal::container_remapping::remap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 529 · function

```
decltype(remap_container (container_mapping_tag_of_t<T,M>{},std::forward<M> (mapper),std::forward<T> (container))) cti::detail::traversal::container_remapping::remap(strategy_remap_tag,T && container,M && mapper,typename std::enable_if<is_effective_t<M,element_of_t<T>>::value>::type * =nullptr)
```

AST · строки 529–537

```
535 Возвращает remap_container(container_mapping_tag_of_t<T, M>{}, std::forward<M>(mapper), std::forward<T>(container))
```

<a id="sym-826055"></a>

## cti::detail::traversal::container_remapping::remap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 542 · function

```
void cti::detail::traversal::container_remapping::remap(strategy_traverse_tag,T && container,M && mapper,typename std::enable_if<is_effective_t<M,element_of_t<T>>::value>::type * =nullptr)
```

AST · строки 542–549

```
546 Перебор — for (auto&& element : container_accessor_of(std::forward<T>(container)))
547   Вызывает std::forward<M>(mapper)(std::forward<decltype(element)>(element))
```

<a id="sym-826056"></a>

## cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 569 · function

```
decltype(spreading::flat_tupelize_to<Base> (std::declval<M> ()(std::forward<Args> (args))...)) cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()(Args &&...args)
```

AST · строки 569–573

```
571 Возвращает spreading::flat_tupelize_to<Base>( mapper_(std::forward<Args>(args))...)
```

<a id="sym-826057"></a>

## cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 583 · function

```
traits::void_t<decltype(std::declval<M> ()(std::declval<OldArgs> ())) ...> cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()(Args &&...args)
```

AST · строки 583–587

```
585 Объявляет — int dummy[] = {0, ((void)mapper_(std::forward<Args>(args)), 0)...};
586 Операция — (void)dummy
```

<a id="sym-826058"></a>

## cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 601 · function

```
decltype(spreading::flat_arraylize_to<Base> (mapper_ (std::forward<Args> (args))...)) cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()(Args &&...args)
```

AST · строки 601–606

```
604 Возвращает spreading::flat_arraylize_to<Base>( mapper_(std::forward<Args>(args))...)
```

<a id="sym-826059"></a>

## cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 617 · function

```
decltype((std::declval<M> ()(std::declval<OldArg> ()))()) cti::detail::traversal::tuple_like_remapping::tuple_like_remapper::operator ()(Args &&...args)
```

AST · строки 617–621

```
619 Объявляет — int dummy[] = {0, ((void)mapper_(std::forward<Args>(args)), 0)...};
620 Операция — (void)dummy
```

<a id="sym-826060"></a>

## cti::detail::traversal::tuple_like_remapping::remap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 628 · function

```
decltype(traits::unpack (std::declval<tuple_like_remapper<Strategy,std::decay_t<M>,std::decay_t<T>>> (),std::forward<T> (container))) cti::detail::traversal::tuple_like_remapping::remap(Strategy,T && container,M && mapper)
```

AST · строки 628–636

```
632 Возвращает traits::unpack( tuple_like_remapper<Strategy, std::decay_t<M>, std::decay_t<T>>{ std::forward<M>(mapper)}, std::forward<T>(container))
```

<a id="sym-826061"></a>

## cti::detail::traversal::mapping_strategy_base::may_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 644 · function

```
std::decay_t<T> cti::detail::traversal::mapping_strategy_base::may_void(T && element) const
```

AST · строки 644–646

```
645 Возвращает std::forward<T>(element)
```

<a id="sym-826062"></a>

## cti::detail::traversal::mapping_strategy_base::may_void

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 651 · function

```
void cti::detail::traversal::mapping_strategy_base::may_void(T &&) const
```

AST · строки 651–652

```
651 Пустое тело функции.
```

<a id="sym-826063"></a>

## cti::detail::traversal::mapping_helper::traversal_callable_base::traversal_callable_base

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 665 · function

```
cti::detail::traversal::mapping_helper::traversal_callable_base::traversal_callable_base(mapping_helper * helper)
```

AST · строки 665–666

```
665 Инициализирует — : helper_(helper)
665 Пустое тело функции.
```

<a id="sym-826064"></a>

## cti::detail::traversal::mapping_helper::traversal_callable_base::get_helper

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 669 · function

```
mapping_helper * cti::detail::traversal::mapping_helper::traversal_callable_base::get_helper()
```

AST · строки 669–671

```
670 Возвращает helper_
```

<a id="sym-826065"></a>

## cti::detail::traversal::mapping_helper::traversor::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 682 · prototype

```
decltype(std::declval<traversor> ().get_helper ()->traverse (Strategy{},std::forward<T> (element))) cti::detail::traversal::mapping_helper::traversor::operator ()(T && element)
```

Комментарий исходника

```
SFINAE helper
```

<a id="sym-826066"></a>

## cti::detail::traversal::mapping_helper::try_traversor::operator ()

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 701 · function

```
decltype(std::declval<try_traversor> ().get_helper ()->try_traverse (Strategy{},std::forward<T> (element))) cti::detail::traversal::mapping_helper::try_traversor::operator ()(T && element)
```

AST · строки 701–706

```
704 Возвращает this->get_helper()->try_traverse(Strategy{}, std::forward<T>(element))
```

<a id="sym-826067"></a>

## cti::detail::traversal::mapping_helper::invoke_mapper

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 714 · function

```
decltype(std::declval<mapping_helper> ().mapper_ (std::forward<T> (element))) cti::detail::traversal::mapping_helper::invoke_mapper(T && element)
```

AST · строки 714–717

```
716 Возвращает mapper_(std::forward<T>(element))
```

<a id="sym-826068"></a>

## cti::detail::traversal::mapping_helper::match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 726 · prototype

```
decltype(std::declval<mapping_helper> ().invoke_mapper (std::forward<T> (element))) cti::detail::traversal::mapping_helper::match(container_category_tag<false,false>,T && element)
```

Комментарий исходника

```
SFINAE helper for plain elements not satisfying the tuple like
or container requirements.

We use the proxy function invoke_mapper here,
because some compilers (MSVC) tend to instantiate the invocation
before matching the tag, which leads to build failures.
```

<a id="sym-826069"></a>

## cti::detail::traversal::mapping_helper::match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 732 · prototype

```
decltype(container_remapping::remap (Strategy{},std::forward<T> (container),std::declval<traversor> ())) cti::detail::traversal::mapping_helper::match(container_category_tag<true,false>,T && container)
```

Комментарий исходника

```
SFINAE helper for elements satisfying the container
requirements, which are not tuple like.
```

<a id="sym-826070"></a>

## cti::detail::traversal::mapping_helper::match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 740 · prototype

```
decltype(tuple_like_remapping::remap (Strategy{},std::forward<T> (tuple_like),std::declval<traversor> ())) cti::detail::traversal::mapping_helper::match(container_category_tag<IsContainer,true>,T && tuple_like)
```

Комментарий исходника

```
SFINAE helper for elements which are tuple like and
that also may satisfy the container requirements
```

<a id="sym-826071"></a>

## cti::detail::traversal::mapping_helper::try_match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 753 · function

```
decltype(std::declval<mapping_helper> ().may_void (std::forward<T> (element))) cti::detail::traversal::mapping_helper::try_match(MatcherTag,T && element)
```

AST · строки 753–756

```
755 Возвращает this->may_void(std::forward<T>(element))
```

<a id="sym-826072"></a>

## cti::detail::traversal::mapping_helper::try_match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 765 · function

```
decltype(std::declval<mapping_helper> ().invoke_mapper (std::forward<T> (element))) cti::detail::traversal::mapping_helper::try_match(container_category_tag<false,false>,T && element)
```

AST · строки 765–770

```
769 Возвращает invoke_mapper(std::forward<T>(element))
```

<a id="sym-826073"></a>

## cti::detail::traversal::mapping_helper::try_match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 775 · function

```
decltype(container_remapping::remap (Strategy{},std::forward<T> (container),std::declval<try_traversor> ())) cti::detail::traversal::mapping_helper::try_match(container_category_tag<true,false>,T && container)
```

AST · строки 775–781

```
779 Возвращает container_remapping::remap(Strategy{}, std::forward<T>(container), try_traversor{this})
```

<a id="sym-826074"></a>

## cti::detail::traversal::mapping_helper::try_match

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 787 · function

```
decltype(tuple_like_remapping::remap (Strategy{},std::forward<T> (tuple_like),std::declval<try_traversor> ())) cti::detail::traversal::mapping_helper::try_match(container_category_tag<IsContainer,true>,T && tuple_like)
```

AST · строки 787–793

```
791 Возвращает tuple_like_remapping::remap(Strategy{}, std::forward<T>(tuple_like), try_traversor{this})
```

<a id="sym-826075"></a>

## cti::detail::traversal::mapping_helper::traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 800 · prototype

```
decltype(std::declval<mapping_helper> ().match (std::declval<container_category_of_t<std::decay_t<T>>> (),std::declval<T> ())) cti::detail::traversal::mapping_helper::traverse(Strategy,T && element)
```

Комментарий исходника

```
Traverses a single element.

SFINAE helper: Doesn't allow routing through elements,
that aren't accepted by the mapper
```

<a id="sym-826076"></a>

## cti::detail::traversal::mapping_helper::try_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 807 · function

```
decltype(std::declval<mapping_helper> ().try_match (std::declval<container_category_of_t<std::decay_t<T>>> (),std::declval<T> ())) cti::detail::traversal::mapping_helper::try_traverse(Strategy,T && element)
```

AST · строки 807–816

```
814 Возвращает try_match(container_category_of_t<std::decay_t<T>>{}, std::forward<T>(element))
```

<a id="sym-826077"></a>

## cti::detail::traversal::mapping_helper::mapping_helper

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 819 · function

```
cti::detail::traversal::mapping_helper::mapping_helper(M mapper)
```

AST · строки 819–820

```
819 Инициализирует — : mapper_(std::move(mapper))
819 Пустое тело функции.
```

<a id="sym-826078"></a>

## cti::detail::traversal::mapping_helper::init_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 824 · function

```
decltype(auto) cti::detail::traversal::mapping_helper::init_traverse(strategy_remap_tag,T && element)
```

AST · строки 824–827

```
825 Возвращает spreading::unpack_or_void( try_traverse(strategy_remap_tag{}, std::forward<T>(element)))
```

<a id="sym-826079"></a>

## cti::detail::traversal::mapping_helper::init_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 829 · function

```
void cti::detail::traversal::mapping_helper::init_traverse(strategy_traverse_tag,T && element)
```

AST · строки 829–831

```
830 Вызывает try_traverse(strategy_traverse_tag{}, std::forward<T>(element))
```

<a id="sym-826080"></a>

## cti::detail::traversal::mapping_helper::init_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 836 · function

```
decltype(auto) cti::detail::traversal::mapping_helper::init_traverse(strategy_remap_tag strategy,First && first,Second && second,T &&...rest)
```

AST · строки 836–842

```
838 Возвращает spreading::tupelize_or_void( try_traverse(strategy, std::forward<First>(first)), try_traverse(strategy, std::forward<Second>(second)), try_traverse(strategy, std::forward<T>(rest))...)
```

<a id="sym-826081"></a>

## cti::detail::traversal::mapping_helper::init_traverse

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 847 · function

```
void cti::detail::traversal::mapping_helper::init_traverse(strategy_traverse_tag strategy,First && first,Second && second,T &&...rest)
```

AST · строки 847–854

```
849 Вызывает try_traverse(strategy, std::forward<First>(first))
850 Вызывает try_traverse(strategy, std::forward<Second>(second))
851 Объявляет — int dummy[] = {0, ((void)try_traverse(strategy, std::forward<T>(rest)), 0)...};
853 Операция — (void)dummy
```

<a id="sym-826082"></a>

## cti::detail::traversal::transform

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/traversal/traverse.hpp, строка 859 · function

```
decltype(auto) cti::detail::traversal::transform(Strategy strategy,Mapper && mapper,T &&...pack)
```

AST · строки 859–863

```
860 Объявляет — mapping_helper<Strategy, std::decay_t<Mapper>> helper( std::forward<Mapper>(mapper));
862 Возвращает helper.init_traverse(strategy, std::forward<T>(pack)...)
```

<a id="sym-826083"></a>

## cti::detail::result_trait::wrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 52 · function

```
surrogate_t cti::detail::result_trait::wrap()
```

AST · строки 52–54

```
53 Возвращает {}
```

<a id="sym-826084"></a>

## cti::detail::result_trait::unwrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 56 · function

```
void cti::detail::result_trait::unwrap(surrogate_t)
```

AST · строки 56–57

```
56 Пустое тело функции.
```

<a id="sym-826085"></a>

## cti::detail::result_trait::wrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 64 · function

```
surrogate_t cti::detail::result_trait::wrap(T arg)
```

Возвращает результат std::move с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает std::move(arg)
```

<a id="sym-826086"></a>

## cti::detail::result_trait::unwrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 69 · function

```
decltype(auto) cti::detail::result_trait::unwrap(R && unwrap)
```

AST · строки 69–71

```
70 Возвращает std::forward<R>(unwrap)
```

<a id="sym-826087"></a>

## cti::detail::result_trait::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 74 · function

```
decltype(auto) cti::detail::result_trait::get(Result && result)
```

AST · строки 74–76

```
75 Возвращает std::forward<Result>(result).get_value()
```

<a id="sym-826088"></a>

## cti::detail::result_trait::wrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 83 · function

```
surrogate_t cti::detail::result_trait::wrap(First first,Second second,Rest...rest)
```

AST · строки 83–86

```
84 Возвращает std::make_tuple(std::move(first), std::move(second), std::move(rest)...)
```

<a id="sym-826089"></a>

## cti::detail::result_trait::unwrap

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 89 · function

```
decltype(auto) cti::detail::result_trait::unwrap(R && unwrap)
```

AST · строки 89–91

```
90 Возвращает std::forward<R>(unwrap)
```

<a id="sym-826090"></a>

## cti::detail::result_trait::get

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-trait.hpp, строка 94 · function

```
decltype(auto) cti::detail::result_trait::get(Result && result)
```

AST · строки 94–96

```
95 Возвращает std::get<I>(std::forward<Result>(result).get_value())
```

<a id="sym-826091"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 67 · prototype

```
cti::detail::result_variant::result_variant()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826092"></a>

## cti::detail::result_variant::~result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 68 · function

```
cti::detail::result_variant::~result_variant()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает destroy()
```

<a id="sym-826093"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 72 · function

```
cti::detail::result_variant::result_variant(init_empty_arg_t)
```

AST · строки 72–73

```
73 Инициализирует — : slot_(container::result_slot_t::slot_empty)
73 Пустое тело функции.
```

<a id="sym-826094"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 74 · function

```
cti::detail::result_variant::result_variant(init_result_arg_t,T value)
```

AST · строки 74–79

```
77 Инициализирует — : slot_(container::result_slot_t::slot_value)
78 Операция — new (value_ptr()) T(std::move(value))
```

<a id="sym-826095"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 80 · function

```
cti::detail::result_variant::result_variant(init_exception_arg_t,exception_t exception)
```

AST · строки 80–85

```
83 Инициализирует — : slot_(container::result_slot_t::slot_exception)
84 Операция — new (exception_ptr()) exception_t(std::move(exception))
```

<a id="sym-826096"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 87 · prototype

```
cti::detail::result_variant::result_variant(result_variant const &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826097"></a>

## cti::detail::result_variant::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 88 · prototype

```
result_variant & cti::detail::result_variant::operator =(result_variant const &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826098"></a>

## cti::detail::result_variant::result_variant

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 90 · function

```
cti::detail::result_variant::result_variant(result_variant && other)
```

AST · строки 90–110

```
92 Инициализирует — : slot_(other.slot_)
94 Выбор ветви — switch (other.slot_)
95   Ветка container::result_slot_t::slot_value
96     Операция — new (value_ptr()) T(std::move(*other.value_ptr()))
97     Выходит из ближайшего цикла или switch — break;
99   Ветка container::result_slot_t::slot_exception
100     Операция — new (exception_ptr()) exception_t(std::move(*other.exception_ptr()))
101     Выходит из ближайшего цикла или switch — break;
103   Ветка default
104     Выходит из ближайшего цикла или switch — break;
108 Вызывает other.destroy()
109 Записывает в other.slot_ значение container::result_slot_t::slot_empty
```

<a id="sym-826099"></a>

## cti::detail::result_variant::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 112 · function

```
result_variant & cti::detail::result_variant::operator =(result_variant && other)
```

Границы Ctags · строки 112–135

```
115 Вызывает destroy()
116 Записывает в slot_ значение other.slot_
118 Выбор ветви — switch (other.slot_)
119   Ветка container::result_slot_t::slot_value
120     Операция — new (value_ptr()) T(std::move(*other.value_ptr()))
121     Выходит из ближайшего цикла или switch — break;
123   Ветка container::result_slot_t::slot_exception
124     Операция — new (exception_ptr()) exception_t(std::move(*other.exception_ptr()))
125     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
132 Вызывает other.destroy()
133 Записывает в other.slot_ значение container::result_slot_t::slot_empty
134 Возвращает *this
```

<a id="sym-826100"></a>

## cti::detail::result_variant::set_empty

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 137 · function

```
void cti::detail::result_variant::set_empty()
```

AST · строки 137–140

```
138 Вызывает destroy()
139 Записывает в slot_ значение container::result_slot_t::slot_empty
```

<a id="sym-826101"></a>

## cti::detail::result_variant::set_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 141 · function

```
void cti::detail::result_variant::set_value(T value)
```

AST · строки 141–145

```
142 Вызывает destroy()
143 Операция — new (value_ptr()) T(std::move(value))
144 Записывает в slot_ значение container::result_slot_t::slot_value
```

<a id="sym-826102"></a>

## cti::detail::result_variant::set_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 146 · function

```
void cti::detail::result_variant::set_exception(exception_t exception)
```

AST · строки 146–150

```
147 Вызывает destroy()
148 Операция — new (exception_ptr()) exception_t(std::move(exception))
149 Записывает в slot_ значение container::result_slot_t::slot_exception
```

<a id="sym-826103"></a>

## cti::detail::result_variant::slot

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 152 · function

```
container::result_slot_t cti::detail::result_variant::slot() const
```

AST · строки 152–154

```
153 Возвращает slot_
```

<a id="sym-826104"></a>

## cti::detail::result_variant::is_empty

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 156 · function

```
bool cti::detail::result_variant::is_empty() const
```

Результат определяет оператор == для левого операнда slot_ и правого операнда container::result_slot_t::slot_empty.

AST · строки 156–158

```
157 Возвращает slot_ == container::result_slot_t::slot_empty
```

<a id="sym-826105"></a>

## cti::detail::result_variant::is_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 159 · function

```
bool cti::detail::result_variant::is_value() const
```

Результат определяет оператор == для левого операнда slot_ и правого операнда container::result_slot_t::slot_value.

AST · строки 159–161

```
160 Возвращает slot_ == container::result_slot_t::slot_value
```

<a id="sym-826106"></a>

## cti::detail::result_variant::is_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 162 · function

```
bool cti::detail::result_variant::is_exception() const
```

Результат определяет оператор == для левого операнда slot_ и правого операнда container::result_slot_t::slot_exception.

AST · строки 162–164

```
163 Возвращает slot_ == container::result_slot_t::slot_exception
```

<a id="sym-826107"></a>

## cti::detail::result_variant::get_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 166 · function

```
T & cti::detail::result_variant::get_value()
```

Границы Ctags · строки 166–169

```
167 Вызывает assert(is_value())
168 Возвращает *reinterpret_cast<T*>(&storage_)
```

<a id="sym-826108"></a>

## cti::detail::result_variant::get_value

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 170 · function

```
T const & cti::detail::result_variant::get_value() const
```

Границы Ctags · строки 170–173

```
171 Вызывает assert(is_value())
172 Возвращает *reinterpret_cast<T const*>(&storage_)
```

<a id="sym-826109"></a>

## cti::detail::result_variant::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 175 · function

```
exception_t & cti::detail::result_variant::get_exception()
```

Границы Ctags · строки 175–178

```
176 Вызывает assert(is_exception())
177 Возвращает *reinterpret_cast<exception_t*>(&storage_)
```

<a id="sym-826110"></a>

## cti::detail::result_variant::get_exception

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 179 · function

```
exception_t const & cti::detail::result_variant::get_exception() const
```

Границы Ctags · строки 179–182

```
180 Вызывает assert(is_exception())
181 Возвращает *reinterpret_cast<exception_t const*>(&storage_)
```

<a id="sym-826111"></a>

## cti::detail::result_variant::value_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 185 · function

```
T * cti::detail::result_variant::value_ptr()
```

AST · строки 185–187

```
186 Возвращает reinterpret_cast<T*>(&storage_)
```

<a id="sym-826112"></a>

## cti::detail::result_variant::exception_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 188 · function

```
exception_t * cti::detail::result_variant::exception_ptr()
```

AST · строки 188–190

```
189 Возвращает reinterpret_cast<exception_t*>(&storage_)
```

<a id="sym-826113"></a>

## cti::detail::result_variant::destroy

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/result-variant.hpp, строка 192 · function

```
void cti::detail::result_variant::destroy()
```

AST · строки 192–206

```
193 Выбор ветви — switch (slot_)
194   Ветка container::result_slot_t::slot_value
195     Вызывает value_ptr()->~T()
196     Выходит из ближайшего цикла или switch — break;
198   Ветка container::result_slot_t::slot_exception
199     Вызывает exception_ptr()->~exception_t()
200     Выходит из ближайшего цикла или switch — break;
202   Ветка default
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-826114"></a>

## cti::detail::traits::make_flat_tuple

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/traits.hpp, строка 69 · function

```
auto cti::detail::traits::make_flat_tuple(T &&...args)
```

AST · строки 69–71

```
70 Возвращает std::tuple<T...>{std::forward<T>(args)...}
```

<a id="sym-826115"></a>

## cti::detail::traits::detail_unpack::unpack_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/traits.hpp, строка 94 · function

```
decltype(std::forward<U> (unpacker)(get<I> (std::forward<F> (first_sequenceable))...)) cti::detail::traits::detail_unpack::unpack_impl(U && unpacker,F && first_sequenceable,std::integer_sequence<std::size_t,I...>)
```

AST · строки 94–101

```
98 Операция — (void)first_sequenceable
99 Возвращает std::forward<U>(unpacker)( get<I>(std::forward<F>(first_sequenceable))...)
```

<a id="sym-826116"></a>

## cti::detail::traits::unpack

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/traits.hpp, строка 111 · function

```
decltype(detail_unpack::unpack_impl (std::forward<Callable> (obj),std::forward<TupleLike> (tuple_like),Sequence{})) cti::detail::traits::unpack(Callable && obj,TupleLike && tuple_like)
```

AST · строки 111–119

```
116 Возвращает detail_unpack::unpack_impl(std::forward<Callable>(obj), std::forward<TupleLike>(tuple_like), Sequence{})
```

<a id="sym-826117"></a>

## cti::detail::util::unreachable_debug

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 85 · function

```
void cti::detail::util::unreachable_debug()
```

AST · строки 85–88

```
86 Вызывает CTI_DETAIL_TRAP()
87 Вызывает std::abort()
```

<a id="sym-826118"></a>

## cti::detail::util::unused

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 93 · function

```
void cti::detail::util::unused(T &&...)
```

AST · строки 93–94

```
93 Пустое тело функции.
```

<a id="sym-826119"></a>

## cti::detail::util::detail::forward_except_last_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 98 · function

```
auto cti::detail::util::detail::forward_except_last_impl(T && tuple,std::integer_sequence<std::size_t,I...>)
```

AST · строки 98–102

```
100 Операция — (void)tuple
101 Возвращает std::forward_as_tuple(std::get<I>(std::forward<T>(tuple))...)
```

<a id="sym-826120"></a>

## cti::detail::util::detail::make_decreased_index_sequence

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 105 · function

```
auto cti::detail::util::detail::make_decreased_index_sequence(std::integral_constant<std::size_t,Size>)
```

AST · строки 105–108

```
107 Возвращает std::make_index_sequence<Size - 1>()
```

<a id="sym-826121"></a>

## cti::detail::util::detail::make_decreased_index_sequence

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 109 · function

```
void cti::detail::util::detail::make_decreased_index_sequence(std::integral_constant<std::size_t,0U>)
```

Передаёт управление CTI_DETAIL_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–115

```
114 Вызывает CTI_DETAIL_UNREACHABLE()
```

<a id="sym-826122"></a>

## cti::detail::util::detail::forward_except_last

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 119 · function

```
auto cti::detail::util::detail::forward_except_last(T && sequenceable)
```

AST · строки 119–132

```
120 Операция — static_assert( std::tuple_size<std::decay_t<T>>::value > 0U, "Attempt to remove a parameter from an empty tuple like type! If you see " "this your compiler could run into possible infinite recursion! Open a " "ticket at https://github.com/Naios/continuable/issues with a small " "reproducible example if your compiler doesn't stop!");
127 Объявляет — constexpr auto size = std::tuple_size<std::decay_t<T>>::value;
128 Объявляет — constexpr auto sequence = make_decreased_index_sequence( std::integral_constant<std::size_t, size>{});
131 Возвращает forward_except_last_impl(std::forward<T>(sequenceable), sequence)
```

<a id="sym-826123"></a>

## cti::detail::util::detail::invocation_env::partial_invoke_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 138 · function

```
auto cti::detail::util::detail::invocation_env::partial_invoke_impl(std::true_type,T && callable,std::tuple<Args...> args)
```

AST · строки 138–141

```
140 Возвращает traits::unpack(std::forward<T>(callable), std::move(args))
```

<a id="sym-826124"></a>

## cti::detail::util::detail::invocation_env::partial_invoke_impl

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 146 · function

```
auto cti::detail::util::detail::invocation_env::partial_invoke_impl(std::false_type,T && callable,std::tuple<Args...> args)
```

AST · строки 146–172

```
156 Операция — static_assert( sizeof...(Args) > Keep, "There is no way to call the given object with these arguments!");
161 Объявляет — auto next = forward_except_last(std::move(args));
164 Объявляет — constexpr std::integral_constant< bool, traits::is_invocable_from_tuple<decltype(callable), decltype(next)>::value || (sizeof...(Args) <= Keep)> is_callable;
170 Возвращает partial_invoke_impl(is_callable, std::forward<T>(callable), std::move(next))
```

<a id="sym-826125"></a>

## cti::detail::util::detail::invocation_env::partial_invoke_impl_shortcut

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 176 · function

```
auto cti::detail::util::detail::invocation_env::partial_invoke_impl_shortcut(std::true_type,T && callable,Args &&...args)
```

AST · строки 176–179

```
178 Возвращает std::forward<T>(callable)(std::forward<Args>(args)...)
```

<a id="sym-826126"></a>

## cti::detail::util::detail::invocation_env::partial_invoke_impl_shortcut

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 184 · function

```
auto cti::detail::util::detail::invocation_env::partial_invoke_impl_shortcut(std::false_type failed,T && callable,Args &&...args)
```

AST · строки 184–191

```
188 Возвращает partial_invoke_impl( failed, std::forward<T>(callable), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-826127"></a>

## cti::detail::util::partial_invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 201 · function

```
auto cti::detail::util::partial_invoke(std::integral_constant<std::size_t,KeepArgs>,T && callable,Args &&...args)
```

AST · строки 201–213

```
204 Объявляет — constexpr traits::is_invocable_from_tuple<decltype(callable), std::tuple<Args...>> is_invocable;
210 Операция — using env = detail::invocation_env<KeepArgs>;
211 Возвращает env::partial_invoke_impl_shortcut( is_invocable, std::forward<T>(callable), std::forward<Args>(args)...)
```

<a id="sym-826128"></a>

## cti::detail::util::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 217 · function

```
auto cti::detail::util::invoke(Callable && callable,Args &&...args)
```

AST · строки 217–222

```
221 Возвращает std::forward<Callable>(callable)(std::forward<Args>(args)...)
```

<a id="sym-826129"></a>

## cti::detail::util::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 225 · function

```
auto cti::detail::util::invoke(Type T::* member,Self && self,Args &&...args)
```

AST · строки 225–230

```
229 Возвращает (std::forward<Self>(self).*member)(std::forward<Args>(args)...)
```

<a id="sym-826130"></a>

## cti::detail::util::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 233 · function

```
auto cti::detail::util::invoke(Type T::* member,Self && self,Args &&...args)
```

AST с фрагментами · строки 233–238

```
237 Возвращает (std::forward<Self>(self)->*member)(std::forward<Args>(args)...)
```

<a id="sym-826131"></a>

## cti::detail::util::as_const

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 242 · function

```
std::add_const_t<T> & cti::detail::util::as_const(T & object)
```

Границы Ctags · строки 242–244

```
243 Возвращает object
```

<a id="sym-826132"></a>

## cti::detail::util::non_copyable::non_copyable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 248 · prototype

```
cti::detail::util::non_copyable::non_copyable()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826133"></a>

## cti::detail::util::non_copyable::non_copyable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 249 · prototype

```
cti::detail::util::non_copyable::non_copyable(non_copyable const &)
```

Явное объявление · строки 249–249

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826134"></a>

## cti::detail::util::non_copyable::non_copyable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 250 · prototype

```
cti::detail::util::non_copyable::non_copyable(non_copyable &&)
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826135"></a>

## cti::detail::util::non_copyable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 251 · prototype

```
non_copyable & cti::detail::util::non_copyable::operator =(non_copyable const &)
```

Явное объявление · строки 251–251

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826136"></a>

## cti::detail::util::non_copyable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 252 · prototype

```
non_copyable & cti::detail::util::non_copyable::operator =(non_copyable &&)
```

Явное объявление · строки 252–252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826137"></a>

## cti::detail::util::non_movable::non_movable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 257 · prototype

```
cti::detail::util::non_movable::non_movable()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826138"></a>

## cti::detail::util::non_movable::non_movable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 258 · prototype

```
cti::detail::util::non_movable::non_movable(non_movable const &)
```

Явное объявление · строки 258–258

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826139"></a>

## cti::detail::util::non_movable::non_movable

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 259 · prototype

```
cti::detail::util::non_movable::non_movable(non_movable &&)
```

Явное объявление · строки 259–259

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826140"></a>

## cti::detail::util::non_movable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 260 · prototype

```
non_movable & cti::detail::util::non_movable::operator =(non_movable const &)
```

Явное объявление · строки 260–260

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826141"></a>

## cti::detail::util::non_movable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 261 · prototype

```
non_movable & cti::detail::util::non_movable::operator =(non_movable &&)
```

Явное объявление · строки 261–261

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826142"></a>

## cti::detail::util::ownership::ownership

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 268 · function

```
cti::detail::util::ownership::ownership(bool acquired,bool frozen)
```

AST · строки 268–270

```
269 Инициализирует — : acquired_(acquired), frozen_(frozen)
269 Пустое тело функции.
```

<a id="sym-826143"></a>

## cti::detail::util::ownership::ownership

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 273 · function

```
cti::detail::util::ownership::ownership()
```

AST · строки 273–274

```
273 Инициализирует — : acquired_(true), frozen_(false)
273 Пустое тело функции.
```

<a id="sym-826144"></a>

## cti::detail::util::ownership::ownership

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 275 · prototype

```
cti::detail::util::ownership::ownership(ownership const &)
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826145"></a>

## cti::detail::util::ownership::ownership

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 276 · function

```
cti::detail::util::ownership::ownership(ownership && right)
```

AST · строки 276–278

```
277 Инициализирует — : acquired_(right.consume()), frozen_(right.is_frozen())
277 Пустое тело функции.
```

<a id="sym-826146"></a>

## cti::detail::util::ownership::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 279 · prototype

```
ownership & cti::detail::util::ownership::operator =(ownership const &)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826147"></a>

## cti::detail::util::ownership::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 280 · function

```
ownership & cti::detail::util::ownership::operator =(ownership && right)
```

Границы Ctags · строки 280–284

```
281 Записывает в acquired_ значение right.consume()
282 Записывает в frozen_ значение right.is_frozen()
283 Возвращает *this
```

<a id="sym-826148"></a>

## cti::detail::util::ownership::operator |

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 287 · function

```
ownership cti::detail::util::ownership::operator |(ownership const & right) const
```

AST · строки 287–290

```
288 Возвращает ownership(is_acquired() && right.is_acquired(), is_frozen() || right.is_frozen())
```

<a id="sym-826149"></a>

## cti::detail::util::ownership::is_acquired

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 292 · function

```
bool cti::detail::util::ownership::is_acquired() const
```

AST · строки 292–294

```
293 Возвращает acquired_
```

<a id="sym-826150"></a>

## cti::detail::util::ownership::is_frozen

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 295 · function

```
bool cti::detail::util::ownership::is_frozen() const
```

AST · строки 295–297

```
296 Возвращает frozen_
```

<a id="sym-826151"></a>

## cti::detail::util::ownership::release

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 299 · function

```
void cti::detail::util::ownership::release()
```

AST · строки 299–302

```
300 Вызывает assert(is_acquired() && "Tried to release the ownership twice!")
301 Записывает в acquired_ значение false
```

<a id="sym-826152"></a>

## cti::detail::util::ownership::freeze

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 303 · function

```
void cti::detail::util::ownership::freeze(bool enabled=true)
```

AST · строки 303–306

```
304 Вызывает assert(is_acquired() && "Tried to freeze a released object!")
305 Записывает в frozen_ значение enabled
```

<a id="sym-826153"></a>

## cti::detail::util::ownership::consume

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/detail/utility/util.hpp, строка 309 · function

```
bool cti::detail::util::ownership::consume()
```

AST · строки 309–315

```
310 Если (is_acquired())
311   Вызывает release()
312   Возвращает true
314 Возвращает false
```

<a id="sym-826154"></a>

## cti::use_continuable_ignoring

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/external/asio.hpp, строка 141 · function

```
auto cti::use_continuable_ignoring(Args &&...args)
```

AST · строки 141–144

```
142 Возвращает use_continuable_t<detail::asio::map_ignore<sizeof...(Args)>>{ {asio_basic_errors_t(std::forward<Args>(args))...}}
```

<a id="sym-826155"></a>

## async_result::initiate

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/external/asio.hpp, строка 158 · function

```
auto async_result::initiate(Initiation initiation,cti::use_continuable_t<Matcher> token,Args...args)
```

AST · строки 158–174

```
160 Возвращает cti::detail::asio::initiate_make_continuable<Signature>{}( [initiation = std::move(initiation), token = std::move(token), init_args = std::make_tuple(std::move(args)...)]( auto&& promise) mutable { cti::detail::traits::unpack( [initiation = std::move(initiation), handler = cti::detail::asio::promise_resolver_handler( std::forward<decltype(promise)>(promise), std::move(token))]( auto&&... args) mutable { std::move(initiation)(std::move(handler), std::forward<decltype(args)>(args)...); }, std::move(init_args)); })
```

<a id="sym-826156"></a>

## async_result::initiate::__anon23b96ec50102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/external/asio.hpp, строка 163 · function

```
async_result::initiate::__anon23b96ec50102( auto&& promise)
```

Лямбда AST · строки 163–173

```
161 Захват лямбды — [initiation = std::move(initiation), token = std::move(token), init_args = std::make_tuple(std::move(args)...)]
164 Вызывает cti::detail::traits::unpack( [initiation = std::move(initiation), handler = cti::detail::asio::promise_resolver_handler( std::forward<decltype(promise)>(promise), std::move(token))]( auto&&... args) mutable { std::move(initiation)(std::move(handler), std::forward<decltype(args)>(args)...); }, std::move(init_args))
```

<a id="sym-826157"></a>

## async_result::initiate::__anon23b96ec50102::__anon23b96ec50202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/external/asio.hpp, строка 168 · function

```
async_result::initiate::__anon23b96ec50102::__anon23b96ec50202( auto&&... args)
```

Лямбда AST · строки 168–171

```
165 Захват лямбды — [initiation = std::move(initiation), handler = cti::detail::asio::promise_resolver_handler( std::forward<decltype(promise)>(promise), std::move(token))]
169 Вызывает std::move(initiation)(std::move(handler), std::forward<decltype(args)>(args)...)
```

<a id="sym-826158"></a>

## cti::async

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/async.hpp, строка 69 · function

```
auto cti::async(Callable && callable,Args &&...args)
```

AST · строки 69–73

```
70 Возвращает detail::operations::async(std::forward<Callable>(callable), detail::types::this_thread_executor_tag{}, std::forward<Args>(args)...)
```

<a id="sym-826159"></a>

## cti::async_on

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/async.hpp, строка 108 · function

```
auto cti::async_on(Callable && callable,Executor && executor,Args &&...args)
```

AST · строки 108–112

```
109 Возвращает detail::operations::async(std::forward<Callable>(callable), std::forward<Executor>(executor), std::forward<Args>(args)...)
```

<a id="sym-826160"></a>

## cti::loop

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/loop.hpp, строка 73 · function

```
auto cti::loop(Callable && callable,Args &&...args)
```

AST · строки 73–76

```
74 Возвращает detail::operations::loop(std::forward<Callable>(callable), std::forward<Args>(args)...)
```

<a id="sym-826161"></a>

## cti::loop_break

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/loop.hpp, строка 93 · function

```
auto cti::loop_break(T &&...args)
```

AST · строки 93–95

```
94 Возвращает make_plain(make_result(std::forward<T>(args)...))
```

<a id="sym-826162"></a>

## cti::loop_continue

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/loop.hpp, строка 102 · function

```
auto cti::loop_continue()
```

AST · строки 102–104

```
103 Возвращает empty_result{}
```

<a id="sym-826163"></a>

## cti::range_loop

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/loop.hpp, строка 132 · function

```
auto cti::range_loop(Callable && callable,Iterator begin,Iterator end)
```

AST · строки 132–136

```
133 Возвращает detail::operations::loop( // detail::operations::make_range_looper(std::forward<Callable>(callable), begin, end))
```

<a id="sym-826164"></a>

## cti::split

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/operations/split.hpp, строка 88 · function

```
auto cti::split(Promises &&...promises)
```

AST · строки 88–92

```
89 Возвращает detail::operations::split_promise< detail::traits::unrefcv_t<Promises>...>( std::forward<Promises>(promises)...)
```

<a id="sym-826165"></a>

## cti::transforms::to_future

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/future.hpp, строка 62 · function

```
auto cti::transforms::to_future()
```

AST · строки 62–67

```
63 Возвращает [](auto&& continuable) { return detail::transforms::to_future( std::forward<decltype(continuable)>(continuable)); }
```

<a id="sym-826166"></a>

## cti::transforms::to_future::__anon57afc7600102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/future.hpp, строка 63 · function

```
cti::transforms::to_future::__anon57afc7600102(auto&& continuable)
```

Лямбда AST · строки 63–66

```
63 Захват лямбды — []
64 Возвращает detail::transforms::to_future( std::forward<decltype(continuable)>(continuable))
```

<a id="sym-826167"></a>

## cti::transforms::wait

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 74 · function

```
auto cti::transforms::wait()
```

AST · строки 74–79

```
75 Возвращает [](auto&& continuable) { return detail::transforms::wait_and_unpack( std::forward<decltype(continuable)>(continuable)); }
```

<a id="sym-826168"></a>

## cti::transforms::wait::__anon7259f07a0102

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 75 · function

```
cti::transforms::wait::__anon7259f07a0102(auto&& continuable)
```

Лямбда AST · строки 75–78

```
75 Захват лямбды — []
76 Возвращает detail::transforms::wait_and_unpack( std::forward<decltype(continuable)>(continuable))
```

<a id="sym-826169"></a>

## cti::transforms::wait_for

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 97 · function

```
auto cti::transforms::wait_for(std::chrono::duration<Rep,Period> duration)
```

AST · строки 97–107

```
98 Возвращает [duration](auto&& continuable) { return detail::transforms::wait_unsafe( std::forward<decltype(continuable)>(continuable), [duration](detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate) { cv.wait_for(lock, duration, std::forward<decltype(predicate)>(predicate)); }); }
```

<a id="sym-826170"></a>

## cti::transforms::wait_for::__anon7259f07a0202

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 98 · function

```
cti::transforms::wait_for::__anon7259f07a0202(auto&& continuable)
```

Лямбда AST · строки 98–106

```
98 Захват лямбды — [duration]
99 Возвращает detail::transforms::wait_unsafe( std::forward<decltype(continuable)>(continuable), [duration](detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate) { cv.wait_for(lock, duration, std::forward<decltype(predicate)>(predicate)); })
```

<a id="sym-826171"></a>

## cti::transforms::wait_for::__anon7259f07a0202::__anon7259f07a0302

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 102 · function

```
cti::transforms::wait_for::__anon7259f07a0202::__anon7259f07a0302(detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate)
```

Лямбда AST · строки 102–105

```
101 Захват лямбды — [duration]
103 Вызывает cv.wait_for(lock, duration, std::forward<decltype(predicate)>(predicate))
```

<a id="sym-826172"></a>

## cti::transforms::wait_until

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 111 · function

```
auto cti::transforms::wait_until(std::chrono::time_point<Clock,Duration> time_point)
```

AST · строки 111–121

```
112 Возвращает [time_point](auto&& continuable) { return detail::transforms::wait_unsafe( std::forward<decltype(continuable)>(continuable), [time_point](detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate) { cv.wait_until(lock, time_point, std::forward<decltype(predicate)>(predicate)); }); }
```

<a id="sym-826173"></a>

## cti::transforms::wait_until::__anon7259f07a0402

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 112 · function

```
cti::transforms::wait_until::__anon7259f07a0402(auto&& continuable)
```

Лямбда AST · строки 112–120

```
112 Захват лямбды — [time_point]
113 Возвращает detail::transforms::wait_unsafe( std::forward<decltype(continuable)>(continuable), [time_point](detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate) { cv.wait_until(lock, time_point, std::forward<decltype(predicate)>(predicate)); })
```

<a id="sym-826174"></a>

## cti::transforms::wait_until::__anon7259f07a0402::__anon7259f07a0502

Plugins/TextureGraph/Source/ThirdParty/inc/continuable/continuable/transforms/wait.hpp, строка 116 · function

```
cti::transforms::wait_until::__anon7259f07a0402::__anon7259f07a0502(detail::transforms::condition_variable_t& cv, detail::transforms::lock_t& lock, auto&& predicate)
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [time_point]
117 Вызывает cv.wait_until(lock, time_point, std::forward<decltype(predicate)>(predicate))
```

<a id="sym-826175"></a>

## fu2::abi_400::detail::copyable::copyable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 172 · prototype

```
fu2::abi_400::detail::copyable::copyable()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826176"></a>

## fu2::abi_400::detail::copyable::~copyable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 173 · prototype

```
fu2::abi_400::detail::copyable::~copyable()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826177"></a>

## fu2::abi_400::detail::copyable::copyable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 174 · prototype

```
fu2::abi_400::detail::copyable::copyable(copyable const &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826178"></a>

## fu2::abi_400::detail::copyable::copyable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 175 · prototype

```
fu2::abi_400::detail::copyable::copyable(copyable &&)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826179"></a>

## fu2::abi_400::detail::copyable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 176 · prototype

```
copyable & fu2::abi_400::detail::copyable::operator =(copyable const &)
```

Явное объявление · строки 176–176

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826180"></a>

## fu2::abi_400::detail::copyable::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 177 · prototype

```
copyable & fu2::abi_400::detail::copyable::operator =(copyable &&)
```

Явное объявление · строки 177–177

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826181"></a>

## fu2::abi_400::detail::unreachable_debug

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 208 · function

```
void fu2::abi_400::detail::unreachable_debug()
```

AST · строки 208–211

```
209 Вызывает FU2_DETAIL_TRAP()
210 Вызывает std::abort()
```

<a id="sym-826182"></a>

## fu2::abi_400::detail::invocation::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 218 · function

```
auto fu2::abi_400::detail::invocation::invoke(Callable && callable,Args &&...args)
```

AST · строки 218–223

```
222 Возвращает std::forward<Callable>(callable)(std::forward<Args>(args)...)
```

<a id="sym-826183"></a>

## fu2::abi_400::detail::invocation::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 226 · function

```
auto fu2::abi_400::detail::invocation::invoke(Type T::* member,Self && self,Args &&...args)
```

AST · строки 226–231

```
230 Возвращает (std::forward<Self>(self).*member)(std::forward<Args>(args)...)
```

<a id="sym-826184"></a>

## fu2::abi_400::detail::invocation::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 234 · function

```
auto fu2::abi_400::detail::invocation::invoke(Type T::* member,Self && self,Args &&...args)
```

AST с фрагментами · строки 234–239

```
238 Возвращает (std::forward<Self>(self)->*member)(std::forward<Args>(args)...)
```

<a id="sym-826185"></a>

## fu2::abi_400::detail::invocation::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 243 · function

```
auto fu2::abi_400::detail::invocation::invoke(Type T::* member,Self && self)
```

AST · строки 243–247

```
246 Возвращает (std::forward<Self>(self).*member)
```

<a id="sym-826186"></a>

## fu2::abi_400::detail::invocation::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 251 · function

```
auto fu2::abi_400::detail::invocation::invoke(Type T::* member,Self && self)
```

AST с фрагментами · строки 251–255

```
254 Возвращает std::forward<Self>(self)->*member
```

<a id="sym-826187"></a>

## fu2::abi_400::detail::overloading::overload_impl::overload_impl

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 312 · function

```
fu2::abi_400::detail::overloading::overload_impl::overload_impl(Current current,Next next,Rest...rest)
```

AST · строки 312–315

```
313 Инициализирует — : Current(std::move(current)), overload_impl<Next, Rest...>( std::move(next), std::move(rest)...)
314 Пустое тело функции.
```

<a id="sym-826188"></a>

## fu2::abi_400::detail::overloading::overload_impl::overload_impl

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 322 · function

```
fu2::abi_400::detail::overloading::overload_impl::overload_impl(Current current)
```

AST · строки 322–323

```
322 Инициализирует — : Current(std::move(current))
322 Пустое тело функции.
```

<a id="sym-826189"></a>

## fu2::abi_400::detail::overloading::overload

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 329 · function

```
auto fu2::abi_400::detail::overloading::overload(T &&...callables)
```

AST · строки 329–331

```
330 Возвращает overload_impl<std::decay_t<T>...>{std::forward<T>(callables)...}
```

<a id="sym-826190"></a>

## fu2::abi_400::detail::type_erasure::address_taker::take

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 341 · function

```
void * fu2::abi_400::detail::type_erasure::address_taker::take(O && obj)
```

Возвращает результат std::addressof с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–343

```
342 Возвращает std::addressof(obj)
```

<a id="sym-826191"></a>

## fu2::abi_400::detail::type_erasure::address_taker::restore

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 344 · function

```
T & fu2::abi_400::detail::type_erasure::address_taker::restore(void * ptr)
```

Границы Ctags · строки 344–346

```
345 Возвращает *static_cast<T*>(ptr)
```

<a id="sym-826192"></a>

## fu2::abi_400::detail::type_erasure::address_taker::restore

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 347 · function

```
T const & fu2::abi_400::detail::type_erasure::address_taker::restore(void const * ptr)
```

Границы Ctags · строки 347–349

```
348 Возвращает *static_cast<T const*>(ptr)
```

<a id="sym-826193"></a>

## fu2::abi_400::detail::type_erasure::address_taker::restore

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 350 · function

```
T volatile & fu2::abi_400::detail::type_erasure::address_taker::restore(void volatile * ptr)
```

Границы Ctags · строки 350–352

```
351 Возвращает *static_cast<T volatile*>(ptr)
```

<a id="sym-826194"></a>

## fu2::abi_400::detail::type_erasure::address_taker::restore

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 353 · function

```
T const volatile & fu2::abi_400::detail::type_erasure::address_taker::restore(void const volatile * ptr)
```

Границы Ctags · строки 353–355

```
354 Возвращает *static_cast<T const volatile*>(ptr)
```

<a id="sym-826195"></a>

## fu2::abi_400::detail::type_erasure::address_taker::take

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 361 · function

```
void * fu2::abi_400::detail::type_erasure::address_taker::take(O && obj)
```

AST · строки 361–363

```
362 Возвращает reinterpret_cast<void*>(obj)
```

<a id="sym-826196"></a>

## fu2::abi_400::detail::type_erasure::address_taker::restore

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 365 · function

```
T fu2::abi_400::detail::type_erasure::address_taker::restore(O ptr)
```

AST · строки 365–367

```
366 Возвращает reinterpret_cast<T>(const_cast<void*>(ptr))
```

<a id="sym-826197"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 379 · function

```
fu2::abi_400::detail::type_erasure::box::box(T value,Allocator allocator_)
```

AST · строки 379–381

```
380 Инициализирует — : Allocator(std::move(allocator_)), value_(std::move(value))
380 Пустое тело функции.
```

<a id="sym-826198"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 383 · prototype

```
fu2::abi_400::detail::type_erasure::box::box(box &&)
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826199"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 384 · prototype

```
fu2::abi_400::detail::type_erasure::box::box(box const &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826200"></a>

## fu2::abi_400::detail::type_erasure::box::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 385 · prototype

```
box & fu2::abi_400::detail::type_erasure::box::operator =(box &&)
```

Явное объявление · строки 385–385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826201"></a>

## fu2::abi_400::detail::type_erasure::box::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 386 · prototype

```
box & fu2::abi_400::detail::type_erasure::box::operator =(box const &)
```

Явное объявление · строки 386–386

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826202"></a>

## fu2::abi_400::detail::type_erasure::box::~box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 387 · prototype

```
fu2::abi_400::detail::type_erasure::box::~box()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826203"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 395 · function

```
fu2::abi_400::detail::type_erasure::box::box(T value,Allocator allocator_)
```

AST · строки 395–397

```
396 Инициализирует — : Allocator(std::move(allocator_)), value_(std::move(value))
396 Пустое тело функции.
```

<a id="sym-826204"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 399 · prototype

```
fu2::abi_400::detail::type_erasure::box::box(box &&)
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826205"></a>

## fu2::abi_400::detail::type_erasure::box::box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 400 · prototype

```
fu2::abi_400::detail::type_erasure::box::box(box const &)
```

Явное объявление · строки 400–400

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-826206"></a>

## fu2::abi_400::detail::type_erasure::box::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 401 · prototype

```
box & fu2::abi_400::detail::type_erasure::box::operator =(box &&)
```

Явное объявление · строки 401–401

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826207"></a>

## fu2::abi_400::detail::type_erasure::box::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 402 · prototype

```
box & fu2::abi_400::detail::type_erasure::box::operator =(box const &)
```

Явное объявление · строки 402–402

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-826208"></a>

## fu2::abi_400::detail::type_erasure::box::~box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 403 · prototype

```
fu2::abi_400::detail::type_erasure::box::~box()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826209"></a>

## fu2::abi_400::detail::type_erasure::box_factory::box_allocate

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 414 · function

```
box<IsCopyable,T,Allocator> * fu2::abi_400::detail::type_erasure::box_factory::box_allocate(box<IsCopyable,T,Allocator> const * me)
```

AST · строки 414–419

```
415 Объявляет — real_allocator allocator_(*static_cast<Allocator const*>(me));
417 Возвращает static_cast<box<IsCopyable, T, Allocator>*>( std::allocator_traits<real_allocator>::allocate(allocator_, 1U))
```

<a id="sym-826210"></a>

## fu2::abi_400::detail::type_erasure::box_factory::box_deallocate

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 422 · function

```
void fu2::abi_400::detail::type_erasure::box_factory::box_deallocate(box<IsCopyable,T,Allocator> * me)
```

AST · строки 422–427

```
423 Объявляет — real_allocator allocator_(*static_cast<Allocator const*>(me));
425 Вызывает me->~box()
426 Вызывает std::allocator_traits<real_allocator>::deallocate(allocator_, me, 1U)
```

<a id="sym-826211"></a>

## fu2::abi_400::detail::type_erasure::make_box

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 432 · function

```
auto fu2::abi_400::detail::type_erasure::make_box(std::integral_constant<bool,IsCopyable>,T && value,Allocator && allocator_)
```

AST · строки 432–436

```
434 Возвращает box<IsCopyable, std::decay_t<T>, std::decay_t<Allocator>>( std::forward<T>(value), std::forward<Allocator>(allocator_))
```

<a id="sym-826212"></a>

## fu2::abi_400::detail::type_erasure::data_accessor::data_accessor

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 446 · prototype

```
fu2::abi_400::detail::type_erasure::data_accessor::data_accessor()
```

Явное объявление · строки 446–446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826213"></a>

## fu2::abi_400::detail::type_erasure::data_accessor::data_accessor

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 447 · function

```
fu2::abi_400::detail::type_erasure::data_accessor::data_accessor(std::nullptr_t)
```

AST · строки 447–448

```
447 Инициализирует — : ptr_(nullptr)
447 Пустое тело функции.
```

<a id="sym-826214"></a>

## fu2::abi_400::detail::type_erasure::data_accessor::data_accessor

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 449 · function

```
fu2::abi_400::detail::type_erasure::data_accessor::data_accessor(void * ptr)
```

AST · строки 449–450

```
449 Инициализирует — : ptr_(ptr)
449 Пустое тело функции.
```

<a id="sym-826215"></a>

## fu2::abi_400::detail::type_erasure::write_empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 459 · function

```
FU2_DETAIL_CXX14_CONSTEXPR void fu2::abi_400::detail::type_erasure::write_empty(data_accessor * accessor,bool empty)
```

AST · строки 459–462

```
461 Записывает в accessor->inplace_storage_ значение std::size_t(empty)
```

<a id="sym-826216"></a>

## fu2::abi_400::detail::type_erasure::retrieve

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 475 · function

```
FU2_DETAIL_CXX14_CONSTEXPR auto fu2::abi_400::detail::type_erasure::retrieve(std::true_type,Accessor from,std::size_t from_capacity)
```

AST · строки 475–484

```
478 Операция — using type = transfer_const_t<Accessor, transfer_volatile_t<Accessor, void>>*;
481 Объявляет — auto storage = &(from->inplace_storage_);
482 Объявляет — auto inplace = const_cast<void*>(static_cast<type>(storage));
483 Возвращает type(std::align(alignof(T), sizeof(T), inplace, from_capacity))
```

<a id="sym-826217"></a>

## fu2::abi_400::detail::type_erasure::retrieve

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 489 · function

```
auto fu2::abi_400::detail::type_erasure::retrieve(std::false_type,Accessor from,std::size_t)
```

AST · строки 489–493

```
492 Возвращает from->ptr_
```

<a id="sym-826218"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::bad_function_call::bad_function_call

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 499 · function

```
fu2::abi_400::detail::type_erasure::invocation_table::bad_function_call::bad_function_call()
```

AST · строки 499–500

```
499 Пустое тело функции.
```

<a id="sym-826219"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::bad_function_call::what

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 502 · function

```
char const * fu2::abi_400::detail::type_erasure::invocation_table::bad_function_call::what() const
```

AST · строки 502–504

```
503 Возвращает "bad function call"
```

<a id="sym-826220"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abortnoexcept

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 558 · function

```
void fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abortnoexcept(std::integral_constant<bool,IsNoexcept>)
```

Передаёт управление std::abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает std::abort()
```

<a id="sym-826221"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abort

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 564 · function

```
void fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abort(std::false_type)
```

Передаёт управление std::abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 564–566

```
565 Вызывает std::abort()
```

<a id="sym-826222"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abort

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 568 · function

```
void fu2::abi_400::detail::type_erasure::invocation_table::throw_or_abort(std::true_type)
```

AST · строки 568–574

```
569 Ветка препроцессора — #ifdef FU2_HAS_DISABLED_EXCEPTIONS
570   Вызывает throw_or_abort(std::false_type{})
571   Ветка препроцессора — #else
572     Выбрасывает исключение — throw bad_function_call{};
```

<a id="sym-826223"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::fetch

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 645 · function

```
auto fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::fetch(type pointer)
```

AST · строки 645–648

```
646 Операция — static_assert(Index == 0U, "The index should be 0 here!");
647 Возвращает pointer
```

<a id="sym-826224"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_table_of

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 652 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_table_of()
```

AST · строки 652–655

```
653 Возвращает &function_trait<First>::template internal_invoker<T, IsInplace>::invoke
```

<a id="sym-826225"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_view_table_of

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 658 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_view_table_of()
```

AST · строки 658–660

```
659 Возвращает &function_trait<First>::template view_invoker<T>::invoke
```

<a id="sym-826226"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_empty_invocation_table

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 663 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_empty_invocation_table()
```

AST · строки 663–665

```
664 Возвращает &function_trait<First>::template empty_invoker<IsThrowing>::invoke
```

<a id="sym-826227"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::fetch

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 676 · function

```
auto fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::fetch(type table)
```

AST · строки 676–678

```
677 Возвращает std::get<Index>(*table)
```

<a id="sym-826228"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::invocation_vtable::invocation_vtable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 685 · function

```
fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::invocation_vtable::invocation_vtable()
```

AST · строки 685–694

```
686 Инициализирует — : std::tuple<function_pointer_of<First>, function_pointer_of<Second>, function_pointer_of<Args>...>(std::make_tuple( &function_trait<First>::template internal_invoker< T, IsInplace>::invoke, &function_trait<Second>::template internal_invoker< T, IsInplace>::invoke, &function_trait<Args>::template internal_invoker< T, IsInplace>::invoke...))
693 Пустое тело функции.
```

<a id="sym-826229"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_table_of

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 699 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_table_of()
```

AST · строки 699–702

```
700 Объявляет — static invocation_vtable<T, IsInplace> const table;
701 Возвращает &table
```

<a id="sym-826230"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::invocation_view_vtable::invocation_view_vtable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 710 · function

```
fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::invocation_view_vtable::invocation_view_vtable()
```

AST · строки 710–716

```
711 Инициализирует — : std::tuple<function_pointer_of<First>, function_pointer_of<Second>, function_pointer_of<Args>...>(std::make_tuple( &function_trait<First>::template view_invoker<T>::invoke, &function_trait<Second>::template view_invoker<T>::invoke, &function_trait<Args>::template view_invoker<T>::invoke...))
715 Пустое тело функции.
```

<a id="sym-826231"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_view_table_of

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 721 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_invocation_view_table_of()
```

AST · строки 721–724

```
722 Объявляет — static invocation_view_vtable<T> const table;
723 Возвращает &table
```

<a id="sym-826232"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::empty_vtable::empty_vtable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 731 · function

```
fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::empty_vtable::empty_vtable()
```

AST · строки 731–740

```
732 Инициализирует — : std::tuple<function_pointer_of<First>, function_pointer_of<Second>, function_pointer_of<Args>...>( std::make_tuple(&function_trait<First>::template empty_invoker< IsThrowing>::invoke, &function_trait<Second>::template empty_invoker< IsThrowing>::invoke, &function_trait<Args>::template empty_invoker< IsThrowing>::invoke...))
739 Пустое тело функции.
```

<a id="sym-826233"></a>

## fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_empty_invocation_table

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 745 · function

```
type fu2::abi_400::detail::type_erasure::invocation_table::invoke_table::get_empty_invocation_table()
```

AST · строки 745–748

```
746 Объявляет — static empty_vtable<IsThrowing> const table;
747 Возвращает &table
```

<a id="sym-826234"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::trait::process_cmd

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 858 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::trait::process_cmd(vtable * to_table,opcode op,data_accessor * from,std::size_t from_capacity,data_accessor * to,std::size_t to_capacity)
```

AST · строки 858–929

```
862 Выбор ветви — switch (op)
863   Ветка opcode::op_move
865     Объявляет — auto box = static_cast<T*>(retrieve<T>( std::integral_constant<bool, IsInplace>{}, from, from_capacity));
867     Вызывает assert(box && "The object must not be over aligned or null!")
869     Если (!IsInplace)
871       Записывает в to->ptr_ значение from->ptr_
873       Ветка препроцессора — #ifndef NDEBUG
877         Записывает в from->ptr_ значение nullptr
880       Вызывает to_table->template set_allocated<T>()
884     Иначе
885       Вызывает construct(std::true_type{}, std::move(*box), to_table, to, to_capacity)
887       Вызывает box->~T()
889     Завершает вызов без значения
891   Ветка opcode::op_copy
892     Объявляет — auto box = static_cast<T const*>(retrieve<T>( std::integral_constant<bool, IsInplace>{}, from, from_capacity));
894     Вызывает assert(box && "The object must not be over aligned or null!")
896     Вызывает assert(std::is_copy_constructible<T>::value && "The box is required to be copyable here!")
900     Вызывает construct(std::is_copy_constructible<T>{}, *box, to_table, to, to_capacity)
902     Завершает вызов без значения
904   Ветка opcode::op_destroy
905   Ветка opcode::op_weak_destroy
907     Вызывает assert(!to && !to_capacity && "Arg overflow!")
908     Объявляет — auto box = static_cast<T*>(retrieve<T>( std::integral_constant<bool, IsInplace>{}, from, from_capacity));
911     Если (IsInplace)
912       Вызывает box->~T()
913     Иначе
914       Вызывает box_factory<T>::box_deallocate(box)
917     Если (op == opcode::op_destroy)
918       Вызывает to_table->set_empty()
920     Завершает вызов без значения
922   Ветка opcode::op_fetch_empty
923     Вызывает write_empty(to, false)
924     Завершает вызов без значения
928 Вызывает FU2_DETAIL_UNREACHABLE()
```

<a id="sym-826235"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::trait::construct

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 933 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::trait::construct(std::true_type,Box && box,vtable * to_table,data_accessor * to,std::size_t to_capacity)
```

AST · строки 933–947

```
937 Объявляет — void* storage = retrieve<T>(std::true_type{}, to, to_capacity);
938 Если (storage)
939   Вызывает to_table->template set_inplace<T>()
940 Иначе
942   Записывает в to->ptr_ значение storage = box_factory<std::decay_t<Box>>::box_allocate(std::addressof(box))
944   Вызывает to_table->template set_allocated<T>()
946 Операция — new (storage) T(std::forward<Box>(box))
```

<a id="sym-826236"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::trait::construct

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 951 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::trait::construct(std::false_type,Box &&,vtable *,data_accessor *,std::size_t)
```

AST · строки 951–954

```
953 Пустое тело функции.
```

<a id="sym-826237"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::empty_cmd

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 958 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::empty_cmd(vtable * to_table,opcode op,data_accessor *,std::size_t,data_accessor * to,std::size_t)
```

AST · строки 958–981

```
962 Выбор ветви — switch (op)
963   Ветка opcode::op_move
964   Ветка opcode::op_copy
965     Вызывает to_table->set_empty()
966     Выходит из ближайшего цикла или switch — break;
968   Ветка opcode::op_destroy
969   Ветка opcode::op_weak_destroy
971     Выходит из ближайшего цикла или switch — break;
973   Ветка opcode::op_fetch_empty
974     Вызывает write_empty(to, true)
975     Выходит из ближайшего цикла или switch — break;
977   Ветка default
978     Вызывает FU2_DETAIL_UNREACHABLE()
```

<a id="sym-826238"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::vtable

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 984 · prototype

```
fu2::abi_400::detail::type_erasure::tables::vtable::vtable()
```

Явное объявление · строки 984–984

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826239"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::init

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 988 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::init(vtable & table,T && object,data_accessor * to,std::size_t to_capacity)
```

AST · строки 988–993

```
991 Вызывает trait<std::decay_t<T>>::construct(std::true_type{}, std::forward<T>(object), &table, to, to_capacity)
```

<a id="sym-826240"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::move

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 996 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::move(vtable & to_table,data_accessor * from,std::size_t from_capacity,data_accessor * to,std::size_t to_capacity)
```

AST · строки 996–1001

```
999 Вызывает cmd_(&to_table, opcode::op_move, from, from_capacity, to, to_capacity)
1000 Вызывает set_empty()
```

<a id="sym-826241"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::copy

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1004 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::copy(vtable & to_table,data_accessor const * from,std::size_t from_capacity,data_accessor * to,std::size_t to_capacity) const
```

AST · строки 1004–1009

```
1007 Вызывает cmd_(&to_table, opcode::op_copy, const_cast<data_accessor*>(from), from_capacity, to, to_capacity)
```

<a id="sym-826242"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::destroy

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1012 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::destroy(data_accessor * from,std::size_t from_capacity)
```

Передаёт управление cmd_ с аргументами this, opcode::op_destroy, from, from_capacity, nullptr, 0U. Сам вызов записан как отдельная инструкция.

AST · строки 1012–1015

```
1014 Вызывает cmd_(this, opcode::op_destroy, from, from_capacity, nullptr, 0U)
```

<a id="sym-826243"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::weak_destroy

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1020 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::weak_destroy(data_accessor * from,std::size_t from_capacity)
```

Передаёт управление cmd_ с аргументами this, opcode::op_weak_destroy, from, from_capacity, nullptr, 0U. Сам вызов записан как отдельная инструкция.

AST · строки 1020–1023

```
1022 Вызывает cmd_(this, opcode::op_weak_destroy, from, from_capacity, nullptr, 0U)
```

<a id="sym-826244"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1026 · function

```
bool fu2::abi_400::detail::type_erasure::tables::vtable::empty() const
```

AST · строки 1026–1030

```
1027 Объявляет — data_accessor data;
1028 Вызывает cmd_(nullptr, opcode::op_fetch_empty, nullptr, 0U, &data, 0U)
1029 Возвращает bool(data.inplace_storage_)
```

<a id="sym-826245"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1034 · function

```
decltype(auto) fu2::abi_400::detail::type_erasure::tables::vtable::invoke(Args &&...args) const
```

AST · строки 1034–1037

```
1035 Объявляет — auto thunk = invoke_table_t::template fetch<Index>(vtable_);
1036 Возвращает thunk(std::forward<Args>(args)...)
```

<a id="sym-826246"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1040 · function

```
decltype(auto) fu2::abi_400::detail::type_erasure::tables::vtable::invoke(Args &&...args) const
```

AST · строки 1040–1043

```
1041 Объявляет — auto thunk = invoke_table_t::template fetch<Index>(vtable_);
1042 Возвращает thunk(std::forward<Args>(args)...)
```

<a id="sym-826247"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::set_inplace

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1046 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::set_inplace()
```

AST · строки 1046–1050

```
1047 Операция — using type = std::decay_t<T>;
1048 Записывает в vtable_ значение invoke_table_t::template get_invocation_table_of<type, true>()
1049 Записывает в cmd_ значение &trait<type>::template process_cmd<true>
```

<a id="sym-826248"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::set_allocated

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1053 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::set_allocated()
```

AST · строки 1053–1057

```
1054 Операция — using type = std::decay_t<T>;
1055 Записывает в vtable_ значение invoke_table_t::template get_invocation_table_of<type, false>()
1056 Записывает в cmd_ значение &trait<type>::template process_cmd<false>
```

<a id="sym-826249"></a>

## fu2::abi_400::detail::type_erasure::tables::vtable::set_empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1059 · function

```
void fu2::abi_400::detail::type_erasure::tables::vtable::set_empty()
```

AST · строки 1059–1062

```
1060 Записывает в vtable_ значение invoke_table_t::template get_empty_invocation_table<IsThrowing>()
1061 Записывает в cmd_ значение &empty_cmd
```

<a id="sym-826250"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::internal_capacity_holder

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1095 · prototype

```
fu2::abi_400::detail::type_erasure::internal_capacity_holder::internal_capacity_holder()
```

Явное объявление · строки 1095–1095

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826251"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1097 · function

```
FU2_DETAIL_CXX14_CONSTEXPR data_accessor * fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr()
```

Применяет унарный оператор & к storage_.accessor_ и возвращает результат.

AST · строки 1097–1099

```
1098 Возвращает &storage_.accessor_
```

<a id="sym-826252"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1100 · function

```
data_accessor const * fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr() const
```

Применяет унарный оператор & к storage_.accessor_ и возвращает результат.

AST · строки 1100–1102

```
1101 Возвращает &storage_.accessor_
```

<a id="sym-826253"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1104 · function

```
FU2_DETAIL_CXX14_CONSTEXPR data_accessor volatile * fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr()
```

Применяет унарный оператор & к storage_.accessor_ и возвращает результат.

AST · строки 1104–1106

```
1105 Возвращает &storage_.accessor_
```

<a id="sym-826254"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1107 · function

```
data_accessor const volatile * fu2::abi_400::detail::type_erasure::internal_capacity_holder::opaque_ptr() const
```

Применяет унарный оператор & к storage_.accessor_ и возвращает результат.

AST · строки 1107–1109

```
1108 Возвращает &storage_.accessor_
```

<a id="sym-826255"></a>

## fu2::abi_400::detail::type_erasure::internal_capacity_holder::capacity

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1111 · function

```
std::size_t fu2::abi_400::detail::type_erasure::internal_capacity_holder::capacity()
```

Возвращает результат sizeof с аргументами storage_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1113

```
1112 Возвращает sizeof(storage_)
```

<a id="sym-826256"></a>

## fu2::abi_400::detail::type_erasure::erasure::capacity

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1130 · function

```
std::size_t fu2::abi_400::detail::type_erasure::erasure::capacity()
```

AST · строки 1130–1132

```
1131 Возвращает internal_capacity_holder<typename Config::capacity>::capacity()
```

<a id="sym-826257"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1134 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure()
```

Передаёт управление vtable_.set_empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1134–1136

```
1135 Вызывает vtable_.set_empty()
```

<a id="sym-826258"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1138 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(std::nullptr_t)
```

Передаёт управление vtable_.set_empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1140

```
1139 Вызывает vtable_.set_empty()
```

<a id="sym-826259"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1143 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(erasure && right)
```

AST · строки 1143–1146

```
1144 Вызывает right.vtable_.move(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
```

<a id="sym-826260"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1148 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(erasure const & right)
```

AST · строки 1148–1151

```
1149 Вызывает right.vtable_.copy(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
```

<a id="sym-826261"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1155 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(erasure<true,OtherConfig,Property> right)
```

AST · строки 1155–1159

```
1157 Вызывает right.vtable_.move(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
```

<a id="sym-826262"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1162 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(std::false_type,T && callable,Allocator && allocator_=Allocator{})
```

AST · строки 1162–1171

```
1165 Вызывает vtable_t::init(vtable_, type_erasure::make_box( std::integral_constant<bool, Config::is_copyable>{}, std::forward<T>(callable), std::forward<Allocator>(allocator_)), this->opaque_ptr(), capacity())
```

<a id="sym-826263"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1173 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(std::true_type,T && callable,Allocator && allocator_=Allocator{})
```

AST · строки 1173–1186

```
1176 Если (!!callable)
1177   Вызывает vtable_t::init(vtable_, type_erasure::make_box( std::integral_constant<bool, Config::is_copyable>{}, std::forward<T>(callable), std::forward<Allocator>(allocator_)), this->opaque_ptr(), capacity())
1183 Иначе
1184   Вызывает vtable_.set_empty()
```

<a id="sym-826264"></a>

## fu2::abi_400::detail::type_erasure::erasure::~erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1188 · function

```
fu2::abi_400::detail::type_erasure::erasure::~erasure()
```

AST · строки 1188–1190

```
1189 Вызывает vtable_.weak_destroy(this->opaque_ptr(), capacity())
```

<a id="sym-826265"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1193 · function

```
FU2_DETAIL_CXX14_CONSTEXPR erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(std::nullptr_t)
```

AST · строки 1193–1196

```
1194 Вызывает vtable_.destroy(this->opaque_ptr(), capacity())
1195 Возвращает *this
```

<a id="sym-826266"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1198 · function

```
FU2_DETAIL_CXX14_CONSTEXPR erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure && right)
```

Границы Ctags · строки 1198–1204

```
1200 Вызывает vtable_.weak_destroy(this->opaque_ptr(), capacity())
1201 Вызывает right.vtable_.move(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
1203 Возвращает *this
```

<a id="sym-826267"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1206 · function

```
FU2_DETAIL_CXX14_CONSTEXPR erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure const & right)
```

Границы Ctags · строки 1206–1211

```
1207 Вызывает vtable_.weak_destroy(this->opaque_ptr(), capacity())
1208 Вызывает right.vtable_.copy(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
1210 Возвращает *this
```

<a id="sym-826268"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1215 · function

```
FU2_DETAIL_CXX14_CONSTEXPR erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure<true,OtherConfig,Property> right)
```

AST · строки 1215–1221

```
1217 Вызывает vtable_.weak_destroy(this->opaque_ptr(), capacity())
1218 Вызывает right.vtable_.move(vtable_, right.opaque_ptr(), right.capacity(), this->opaque_ptr(), capacity())
1220 Возвращает *this
```

<a id="sym-826269"></a>

## fu2::abi_400::detail::type_erasure::erasure::assign

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1224 · function

```
void fu2::abi_400::detail::type_erasure::erasure::assign(std::false_type,T && callable,Allocator && allocator_={})
```

Границы Ctags · строки 1224–1233

```
1226 Вызывает vtable_.weak_destroy(this->opaque_ptr(), capacity())
1227 Вызывает vtable_t::init(vtable_, type_erasure::make_box( std::integral_constant<bool, Config::is_copyable>{}, std::forward<T>(callable), std::forward<Allocator>(allocator_)), this->opaque_ptr(), capacity())
```

<a id="sym-826270"></a>

## fu2::abi_400::detail::type_erasure::erasure::assign

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1236 · function

```
void fu2::abi_400::detail::type_erasure::erasure::assign(std::true_type,T && callable,Allocator && allocator_={})
```

Границы Ctags с фрагментами · строки 1236–1244

```
1238 Если (bool(callable))
1239   Вызывает assign(std::false_type{}, std::forward<T>(callable), std::forward<Allocator>(allocator_))
1241 Иначе
1242   Фрагмент с неоднозначным синтаксисом — operator=(nullptr)
1242   Операция — ;
```

<a id="sym-826271"></a>

## fu2::abi_400::detail::type_erasure::erasure::empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1247 · function

```
bool fu2::abi_400::detail::type_erasure::erasure::empty() const
```

Возвращает результат vtable_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1249

```
1248 Возвращает vtable_.empty()
```

<a id="sym-826272"></a>

## fu2::abi_400::detail::type_erasure::erasure::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1256 · function

```
decltype(auto) fu2::abi_400::detail::type_erasure::erasure::invoke(Erasure && erasure,Args &&...args)
```

AST · строки 1256–1261

```
1257 Объявляет — auto const capacity = erasure.capacity();
1258 Возвращает erasure.vtable_.template invoke<Index>( std::forward<Erasure>(erasure).opaque_ptr(), capacity, std::forward<Args>(args)...)
```

<a id="sym-826273"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1284 · function

```
fu2::abi_400::detail::type_erasure::erasure::erasure()
```

AST · строки 1284–1288

```
1285 Инициализирует — : invoke_table_( invoke_table_t::template get_empty_invocation_table<IsThrowing>()), view_(nullptr)
1287 Пустое тело функции.
```

<a id="sym-826274"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1291 · function

```
fu2::abi_400::detail::type_erasure::erasure::erasure(std::nullptr_t)
```

AST · строки 1291–1295

```
1292 Инициализирует — : invoke_table_( invoke_table_t::template get_empty_invocation_table<IsThrowing>()), view_(nullptr)
1294 Пустое тело функции.
```

<a id="sym-826275"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1298 · function

```
fu2::abi_400::detail::type_erasure::erasure::erasure(erasure && right)
```

AST · строки 1298–1300

```
1299 Инициализирует — : invoke_table_(right.invoke_table_), view_(right.view_)
1299 Пустое тело функции.
```

<a id="sym-826276"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1302 · prototype

```
fu2::abi_400::detail::type_erasure::erasure::erasure(erasure const &)
```

Явное объявление · строки 1302–1302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826277"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1306 · function

```
fu2::abi_400::detail::type_erasure::erasure::erasure(erasure<false,OtherConfig,property_t> right)
```

AST · строки 1306–1308

```
1307 Инициализирует — : invoke_table_(right.invoke_table_), view_(right.view_)
1307 Пустое тело функции.
```

<a id="sym-826278"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1312 · function

```
fu2::abi_400::detail::type_erasure::erasure::erasure(std::false_type,T && object)
```

AST · строки 1312–1316

```
1313 Инициализирует — : invoke_table_(invoke_table_t::template get_invocation_view_table_of< std::decay_t<T>>()), view_(address_taker<std::decay_t<T>>::take(std::forward<T>(object)))
1315 Пустое тело функции.
```

<a id="sym-826279"></a>

## fu2::abi_400::detail::type_erasure::erasure::erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1319 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::type_erasure::erasure::erasure(std::true_type use_bool_op,T && object)
```

AST · строки 1319–1321

```
1320 Вызывает this->assign(use_bool_op, std::forward<T>(object))
```

<a id="sym-826280"></a>

## fu2::abi_400::detail::type_erasure::erasure::~erasure

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1323 · prototype

```
fu2::abi_400::detail::type_erasure::erasure::~erasure()
```

[Разбор связанной реализации](symbols-0827.md#sym-826264)

<a id="sym-826281"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1326 · function

```
erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(std::nullptr_t)
```

AST · строки 1326–1331

```
1327 Записывает в invoke_table_ значение invoke_table_t::template get_empty_invocation_table<IsThrowing>()
1329 Записывает в view_.ptr_ значение nullptr
1330 Возвращает *this
```

<a id="sym-826282"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1333 · function

```
erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure && right)
```

Границы Ctags · строки 1333–1338

```
1334 Записывает в invoke_table_ значение right.invoke_table_
1335 Записывает в view_ значение right.view_
1336 Записывает в right значение nullptr
1337 Возвращает *this
```

<a id="sym-826283"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1340 · prototype

```
erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure const &)
```

Явное объявление · строки 1340–1340

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826284"></a>

## fu2::abi_400::detail::type_erasure::erasure::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1344 · function

```
erasure & fu2::abi_400::detail::type_erasure::erasure::operator =(erasure<true,OtherConfig,property_t> right)
```

AST · строки 1344–1348

```
1345 Записывает в invoke_table_ значение right.invoke_table_
1346 Записывает в view_ значение right.view_
1347 Возвращает *this
```

<a id="sym-826285"></a>

## fu2::abi_400::detail::type_erasure::erasure::assign

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1351 · function

```
void fu2::abi_400::detail::type_erasure::erasure::assign(std::false_type,T && callable)
```

AST · строки 1351–1356

```
1352 Записывает в invoke_table_ значение invoke_table_t::template get_invocation_view_table_of< std::decay_t<T>>()
1354 Записывает в view_.ptr_ значение address_taker<std::decay_t<T>>::take(std::forward<T>(callable))
```

<a id="sym-826286"></a>

## fu2::abi_400::detail::type_erasure::erasure::assign

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1358 · function

```
void fu2::abi_400::detail::type_erasure::erasure::assign(std::true_type,T && callable)
```

AST с фрагментами · строки 1358–1364

```
1359 Если (bool(callable))
1360   Вызывает assign(std::false_type{}, std::forward<T>(callable))
1361 Иначе
1362   Фрагмент с неоднозначным синтаксисом — operator=(nullptr)
1362   Операция — ;
```

<a id="sym-826287"></a>

## fu2::abi_400::detail::type_erasure::erasure::empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1367 · function

```
bool fu2::abi_400::detail::type_erasure::erasure::empty() const
```

Результат определяет оператор == для левого операнда view_.ptr_ и правого операнда nullptr.

AST · строки 1367–1369

```
1368 Возвращает view_.ptr_ == nullptr
```

<a id="sym-826288"></a>

## fu2::abi_400::detail::type_erasure::erasure::invoke

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1372 · function

```
decltype(auto) fu2::abi_400::detail::type_erasure::erasure::invoke(Erasure && erasure,T &&...args)
```

AST · строки 1372–1375

```
1373 Объявляет — auto thunk = invoke_table_t::template fetch<Index>(erasure.invoke_table_);
1374 Возвращает thunk(&(erasure.view_), 0UL, std::forward<T>(args)...)
```

<a id="sym-826289"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1549 · prototype

```
fu2::abi_400::detail::function::function()
```

Явное объявление · строки 1549–1549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826290"></a>

## fu2::abi_400::detail::function::~function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1550 · prototype

```
fu2::abi_400::detail::function::~function()
```

Явное объявление · строки 1550–1550

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826291"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1553 · prototype

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(function const &)
```

Явное объявление · строки 1553–1553

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826292"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1554 · prototype

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(function &&)
```

Явное объявление · строки 1554–1554

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826293"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1562 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(function<RightConfig,property_t> const & right)
```

AST · строки 1562–1564

```
1563 Инициализирует — : erasure_(right.erasure_)
1563 Пустое тело функции.
```

<a id="sym-826294"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1570 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(function<RightConfig,property_t> && right)
```

Границы Ctags · строки 1570–1572

```
1571 Пустое тело функции.
```

<a id="sym-826295"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1580 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(T && callable)
```

Границы Ctags · строки 1580–1582

```
1581 Пустое тело функции.
```

<a id="sym-826296"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1589 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(T && callable,Allocator && allocator_)
```

Границы Ctags · строки 1589–1592

```
1591 Пустое тело функции.
```

<a id="sym-826297"></a>

## fu2::abi_400::detail::function::function

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1595 · function

```
FU2_DETAIL_CXX14_CONSTEXPR fu2::abi_400::detail::function::function(std::nullptr_t np)
```

Границы Ctags · строки 1595–1596

```
1595 Пустое тело функции.
```

<a id="sym-826298"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1598 · prototype

```
function & fu2::abi_400::detail::function::operator =(function const &)
```

Явное объявление · строки 1598–1598

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826299"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1599 · prototype

```
function & fu2::abi_400::detail::function::operator =(function &&)
```

Явное объявление · строки 1599–1599

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-826300"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1606 · function

```
function & fu2::abi_400::detail::function::operator =(function<RightConfig,property_t> const & right)
```

Границы Ctags · строки 1606–1609

```
1607 Записывает в erasure_ значение right.erasure_
1608 Возвращает *this
```

<a id="sym-826301"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1615 · function

```
function & fu2::abi_400::detail::function::operator =(function<RightConfig,property_t> && right)
```

Границы Ctags · строки 1615–1618

```
1616 Записывает в erasure_ значение std::move(right.erasure_)
1617 Возвращает *this
```

<a id="sym-826302"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1626 · function

```
function & fu2::abi_400::detail::function::operator =(T && callable)
```

Границы Ctags · строки 1626–1629

```
1627 Вызывает erasure_.assign(use_bool_op<unrefcv_t<T>>{}, std::forward<T>(callable))
1628 Возвращает *this
```

<a id="sym-826303"></a>

## fu2::abi_400::detail::function::operator =

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1632 · function

```
function & fu2::abi_400::detail::function::operator =(std::nullptr_t np)
```

Границы Ctags · строки 1632–1635

```
1633 Записывает в erasure_ значение np
1634 Возвращает *this
```

<a id="sym-826304"></a>

## fu2::abi_400::detail::function::empty

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1638 · function

```
bool fu2::abi_400::detail::function::empty() const
```

Возвращает результат erasure_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1638–1640

```
1639 Возвращает erasure_.empty()
```

<a id="sym-826305"></a>

## fu2::abi_400::detail::function::operator bool

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1643 · function

```
fu2::abi_400::detail::function::operator bool() const
```

Границы Ctags · строки 1643–1645

```
1644 Возвращает !empty()
```

<a id="sym-826306"></a>

## fu2::abi_400::detail::function::assign

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1653 · function

```
void fu2::abi_400::detail::function::assign(T && callable,Allocator && allocator_=Allocator{})
```

AST · строки 1653–1656

```
1654 Вызывает erasure_.assign(use_bool_op<unrefcv_t<T>>{}, std::forward<T>(callable), std::forward<Allocator>(allocator_))
```

<a id="sym-826307"></a>

## fu2::abi_400::detail::function::swap

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1659 · function

```
void fu2::abi_400::detail::function::swap(function & other)
```

AST · строки 1659–1667

```
1660 Если (&other == this)
1661   Завершает вызов без значения
1664 Объявляет — function cache = std::move(other);
1665 Записывает в other значение std::move(*this)
1666 Записывает в *this значение std::move(cache)
```

<a id="sym-826308"></a>

## fu2::abi_400::detail::swap

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1670 · function

```
void fu2::abi_400::detail::swap(function & left,function & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 1670–1673

```
1672 Вызывает left.swap(right)
```

<a id="sym-826309"></a>

## fu2::abi_400::detail::operator ==

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1681 · function

```
bool fu2::abi_400::detail::operator ==(function<Config,Property> const & f,std::nullptr_t)
```

AST · строки 1681–1683

```
1682 Возвращает !bool(f)
```

<a id="sym-826310"></a>

## fu2::abi_400::detail::operator !=

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1686 · function

```
bool fu2::abi_400::detail::operator !=(function<Config,Property> const & f,std::nullptr_t)
```

Возвращает результат bool с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1686–1688

```
1687 Возвращает bool(f)
```

<a id="sym-826311"></a>

## fu2::abi_400::detail::operator ==

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1691 · function

```
bool fu2::abi_400::detail::operator ==(std::nullptr_t,function<Config,Property> const & f)
```

AST · строки 1691–1693

```
1692 Возвращает !bool(f)
```

<a id="sym-826312"></a>

## fu2::abi_400::detail::operator !=

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1696 · function

```
bool fu2::abi_400::detail::operator !=(std::nullptr_t,function<Config,Property> const & f)
```

Возвращает результат bool с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1696–1698

```
1697 Возвращает bool(f)
```

<a id="sym-826313"></a>

## fu2::overload

Plugins/TextureGraph/Source/ThirdParty/inc/function2/function2/function2.hpp, строка 1816 · function

```
auto fu2::overload(T &&...callables)
```

AST · строки 1816–1818

```
1817 Возвращает detail::overloading::overload(std::forward<T>(callables)...)
```

<a id="sym-826314"></a>

## UE::EditorTraceUtilities::RegisterInsightsStatusWidgetWithToolMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.cpp, строка 16 · prototype

```
void UE::EditorTraceUtilities::RegisterInsightsStatusWidgetWithToolMenu()
```

[Разбор связанной реализации](symbols-0827.md#sym-826329)

Комментарий исходника

```
This function will add the SInsightsStatusBarWidget to the Editor's status bar at the bottom ("LevelEditor.StatusBar.ToolBar").
```

<a id="sym-826315"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::StartupModule

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.cpp, строка 20 · function

```
void UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::StartupModule()
```

AST · строки 20–26

```
22 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights"))
24 Вызывает RegisterInsightsStatusWidgetWithToolMenu()
25 Вызывает FConfigContext::ReadIntoGConfig().Load(TEXT("TraceUtilities"), EditorTraceUtilitiesIni)
```

<a id="sym-826316"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::ShutdownModule

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.cpp, строка 28 · function

```
void UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::ShutdownModule()
```

AST · строки 28–32

```
30 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights"))
31 Вызывает UToolMenus::UnRegisterStartupCallback(RegisterStartupCallbackHandle)
```

<a id="sym-826317"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceSettings

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.cpp, строка 34 · function

```
const FStatusBarTraceSettings & UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceSettings() const
```

Границы Ctags · строки 34–37

```
36 Возвращает SInsightsStatusBarWidget::StatusBarTraceSettings
```

<a id="sym-826318"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::StartupModule

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.h, строка 18 · prototype

```
void UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826315)

Комментарий исходника

```
~ Begin IEditorTraceUtilitiesModule Interface
```

<a id="sym-826319"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::ShutdownModule

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.h, строка 19 · prototype

```
void UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826316)

<a id="sym-826320"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceSettings

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.h, строка 20 · prototype

```
const FStatusBarTraceSettings & UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceSettings() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826317)

<a id="sym-826321"></a>

## UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceUtilitiesIni

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/EditorTraceUtilities.h, строка 23 · function

```
const FString & UE::EditorTraceUtilities::FEditorTraceUtilitiesModule::GetTraceUtilitiesIni()
```

Границы Ctags · строки 23–23

```
23 Возвращает EditorTraceUtilitiesIni
```

<a id="sym-826322"></a>

## FEditorTraceUtilitiesStyle::FEditorTraceUtilitiesStyle

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/EditorTraceUtilitiesStyle.h, строка 14 · function

```
FEditorTraceUtilitiesStyle::FEditorTraceUtilitiesStyle()
```

AST · строки 14–56

```
15 Инициализирует — : FSlateStyleSet("EditorTraceUtilitiesStyle")
17 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
18 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
20 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
21 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
22 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
24 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("/TraceUtilities/Content/Slate"))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Вызывает Set("Icons.OpenLiveSession.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/Session", Icon16x16))
29 Вызывает Set("Icons.UnrealInsights.Menu", new IMAGE_BRUSH_SVG("UnrealInsights_16", Icon16x16))
31 Вызывает Set("Icons.Trace.Menu", new IMAGE_BRUSH_SVG("Trace_16", Icon16x16))
32 Вызывает Set("Icons.Trace.StatusBar", new IMAGE_BRUSH_SVG("Trace_20", Icon16x16))
34 Вызывает Set("Icons.StartTrace.Menu", new IMAGE_BRUSH_SVG("StartTrace_16", Icon16x16))
35 Вызывает Set("Icons.StartTrace.StatusBar", new IMAGE_BRUSH_SVG("StartTrace_20", Icon16x16))
37 Вызывает Set("Icons.TraceSnapshot.Menu", new IMAGE_BRUSH_SVG("TraceSnapshot_16", Icon16x16))
38 Вызывает Set("Icons.TraceSnapshot.StatusBar", new IMAGE_BRUSH_SVG("TraceSnapshot_20", Icon16x16))
40 Вызывает Set("Icons.TraceStore.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceStore", Icon16x16))
41 Вызывает Set("Icons.File.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", Icon16x16))
43 Вызывает Set("Icons.Screenshot.Menu", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/HighResolutionScreenshot", Icon16x16))
44 Вызывает Set("Icons.Bookmark.Menu", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Bookmarks", Icon16x16))
46 Вызывает Set("Icons.TraceServerStart", new CORE_IMAGE_BRUSH_SVG("Starship/Common/play", Icon16x16, FStyleColors::AccentGreen))
47 Вызывает Set("Icons.TraceServerStop", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close", Icon16x16, FStyleColors::AccentRed))
49 Вызывает Set("Icons.PauseTrace.Menu", new IMAGE_BRUSH_SVG("Pause_16", Icon16x16))
50 Вызывает Set("Icons.ResumeTrace.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Common/play", Icon16x16))
52 Вызывает Set("Icons.BeginRegion.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Common/play", Icon16x16))
53 Вызывает Set("Icons.EndRegion.Menu", new CORE_IMAGE_BRUSH_SVG("Starship/Common/stop", Icon16x16))
55 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-826323"></a>

## FEditorTraceUtilitiesStyle::Get

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/EditorTraceUtilitiesStyle.h, строка 58 · function

```
FEditorTraceUtilitiesStyle & FEditorTraceUtilitiesStyle::Get()
```

Границы Ctags · строки 58–62

```
60 Объявляет — static FEditorTraceUtilitiesStyle Inst;
61 Возвращает Inst
```

<a id="sym-826324"></a>

## FEditorTraceUtilitiesStyle::~FEditorTraceUtilitiesStyle

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/EditorTraceUtilitiesStyle.h, строка 64 · function

```
FEditorTraceUtilitiesStyle::~FEditorTraceUtilitiesStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-826325"></a>

## UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::FInsightsStatusBarWidgetCommands

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 75 · function

```
UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::FInsightsStatusBarWidgetCommands()
```

AST · строки 75–82

```
76 Инициализирует — : TCommands<FInsightsStatusBarWidgetCommands>( TEXT("InsightsStatusBarWidgetCommands"), NSLOCTEXT("Contexts", "InsightsStatusBarWidgetCommands", "Insights Status Bar"), NAME_None, FEditorTraceUtilitiesStyle::Get().GetStyleSetName())
81 Пустое тело функции.
```

<a id="sym-826326"></a>

## UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::~FInsightsStatusBarWidgetCommands

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 84 · function

```
UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::~FInsightsStatusBarWidgetCommands()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-826327"></a>

## UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::RegisterCommands

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 90 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::EditorTraceUtilities::FInsightsStatusBarWidgetCommands::RegisterCommands()
```

AST · строки 90–95

```
92 Вызывает UI_COMMAND(Command_TraceScreenshot, "Trace Screenshot", "Takes a screenshot and sends it to the trace.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F9))
93 Вызывает UI_COMMAND(Command_TraceBookmark, "Trace Bookmark", "Traces a bookmark.", EUserInterfaceActionType::Button, FInputChord())
94 Вызывает UI_COMMAND(Command_TraceToggle, "Toggle Trace", "Toggles trace capture.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-826328"></a>

## UE::EditorTraceUtilities::CreateInsightsStatusBarWidget

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 105 · function

```
TSharedRef<SWidget> UE::EditorTraceUtilities::CreateInsightsStatusBarWidget()
```

Возвращает результат SNew с аргументами SInsightsStatusBarWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает SNew(SInsightsStatusBarWidget)
```

<a id="sym-826329"></a>

## UE::EditorTraceUtilities::RegisterInsightsStatusWidgetWithToolMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 110 · function

```
void UE::EditorTraceUtilities::RegisterInsightsStatusWidgetWithToolMenu()
```

AST · строки 110–119

```
112 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(TEXT("LevelEditor.StatusBar.ToolBar"));
114 Объявляет — FToolMenuSection& InsightsSection = Menu->AddSection(TEXT("Insights"), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
116 Вызывает InsightsSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("InsightsStatusBar"), CreateInsightsStatusBarWidget(), FText::GetEmpty(), true, false) )
```

<a id="sym-826330"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Tick

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 121 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 121–141

```
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SInsightsStatusBarWidget::Tick)
125 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
127 Записывает в bShouldUpdateChannels значение true
129 Если (bShouldTryOpenLiveSession)
131   Объявляет — constexpr double Delay = 1.0;
132   Записывает в OpenLiveSessionScheduledTime значение InCurrentTime + Delay
133   Записывает в bShouldTryOpenLiveSession значение false
136 Если (OpenLiveSessionScheduledTime > 0.0 && OpenLiveSessionScheduledTime <= InCurrentTime)
138   Записывает в OpenLiveSessionScheduledTime значение 0.0
139   Вызывает FUnrealInsightsLauncher::Get()->TryOpenTraceFromDestination(FTraceAuxiliary::GetTraceDestinationString())
```

<a id="sym-826331"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 143 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct(const FArguments & InArgs)
```

AST · строки 143–237

```
145 Вызывает FModuleManager::LoadModuleChecked<UE::TraceTools::ITraceToolsModule>("TraceTools")
147 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &SInsightsStatusBarWidget::MakeTraceMenu) .HasDownArrow(true) .ToolTipText(this, &SInsightsStatusBarWidget::GetTitleToolTipText) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 3.0f, 0.0f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FEditorTraceUtilitiesStyle::Get().GetBrush("Icons.Trace.StatusBar")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Trace", "Trace")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(UE::TraceTools::SToggleTraceButton) .OnToggleTraceRequested(this, &SInsightsStatusBarWidget::ToggleTrace_OnClicked) .IsTraceRunning_Lambda([]() { return UE::Trace::IsTracing(); }) .ButtonSize(UE::TraceTools::SToggleTraceButton::EButtonSize::StatusBar) .IsEnabled(this, &SInsightsStatusBarWidget::ToggleTrace_CanExecute) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(4.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .OnClicked_Lambda([this]() { SaveSnapshot(); return FReply::Handled(); }) .IsEnabled(this, &SInsightsStatusBarWidget::SaveSnapshot_CanExecute) .Content() [ SNew(SImage) .DesiredSizeOverride(CoreStyleConstants::Icon16x16) .Image(FEditorTraceUtilitiesStyle::Get().GetBrush("Icons.TraceSnapshot.StatusBar")) .ToolTipText(LOCTEXT("SaveSnapShot","Snapshot: Save Current Trace Buffer to active destination.")) ] ] ]
214 Если (FTraceAuxiliary::GetConnectionType() == FTraceAuxiliary::EConnectionType::Network)
216   Записывает в StatusBarTraceSettings.TraceDestination значение ETraceDestination::TraceStore
218 Если (FTraceAuxiliary::GetConnectionType() == FTraceAuxiliary::EConnectionType::File)
220   Записывает в StatusBarTraceSettings.TraceDestination значение ETraceDestination::File
223 Записывает в LogListingName значение TEXT("UnrealInsights")
224 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
225 Если (!MessageLogModule.IsRegisteredLogListing(LogListingName))
227   Вызывает MessageLogModule.RegisterLogListing(LogListingName, LOCTEXT("UnrealInsights", "Unreal Insights"))
230 Вызывает FTraceAuxiliary::OnTraceStarted.AddSP(this, &SInsightsStatusBarWidget::OnTraceStarted)
231 Вызывает FTraceAuxiliary::OnTraceStopped.AddSP(this, &SInsightsStatusBarWidget::OnTraceStopped)
232 Вызывает FTraceAuxiliary::OnSnapshotSaved.AddSP(this, &SInsightsStatusBarWidget::OnSnapshotSaved)
234 Записывает в LiveSessionTracker значение MakeShared<FLiveSessionTracker>()
236 Вызывает InitCommandList()
```

<a id="sym-826332"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct::__anon3531e3f20102

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 189 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct::__anon3531e3f20102()
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает UE::Trace::IsTracing()
```

<a id="sym-826333"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct::__anon3531e3f20202

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 202 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::Construct::__anon3531e3f20202()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — [this]
202 Вызывает SaveSnapshot()
202 Возвращает FReply::Handled()
```

<a id="sym-826334"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 239 · function

```
TSharedRef<SWidget> UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu()
```

AST · строки 239–494

```
241 Вызывает LiveSessionTracker->StartQuery()
243 Если (ServerControls.IsEmpty())
245   Вызывает ServerControls.Emplace(TEXT("127.0.0.1"), 0, FEditorTraceUtilitiesStyle::Get().GetStyleSetName())
248 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
250 Вызывает MenuBuilder.BeginSection("TraceData", LOCTEXT("TraceMenu_Section_Data", "Trace Data"))
252 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("Channels", "Channels"), LOCTEXT("Channels_Desc", "Select what trace channels to enable when tracing."), FNewMenuDelegate::CreateSP(this, &SInsightsStatusBarWidget::Channels_BuildMenu), false, FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), ("Icons.Trace.Menu")) )
261 Вызывает MenuBuilder.AddMenuEntry ( FInsightsStatusBarWidgetCommands::Get().Command_TraceScreenshot, NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetTraceScreenshotTooltipText), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.Screenshot.Menu") )
270 Вызывает MenuBuilder.AddMenuEntry ( FInsightsStatusBarWidgetCommands::Get().Command_TraceBookmark, NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetTraceBookmarkTooltipText), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.Bookmark.Menu") )
279 Вызывает MenuBuilder.AddEditableText(LOCTEXT("TraceRegionNameLabel", "Region Name:"), GetTraceRegionNameDesc(), FSlateIcon(), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SInsightsStatusBarWidget::GetTraceRegionName)), FOnTextCommitted::CreateLambda( [](const FText& NewRegionName, ETextCommit::Type) { GConfig->SetText(SettingsCategory, TraceRegionSettingName, NewRegionName, FEditorTraceUtilitiesModule::GetTraceUtilitiesIni()); }), FOnTextChanged(), RegionIsActive())
291 Вызывает MenuBuilder.AddMenuEntry( GetRegionSwitchLabelText(), TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetRegionSwitchDescText), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), RegionIsActive() ? "Icons.EndRegion.Menu" : "Icons.BeginRegion.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleRegion_Execute), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleRegion_CanExecute)), NAME_None, EUserInterfaceActionType::Button )
301 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StatNamedEventsLabel", "Stat Named Events"), LOCTEXT("StatNamedEventsDesc", "Significantly increases the number of CPU profiler events by activating tracing for the named events system."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { GCycleStatsShouldEmitNamedEvents = GCycleStatsShouldEmitNamedEvents == 0 ? 1 : 0; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GCycleStatsShouldEmitNamedEvents > 0; })), NAME_None, EUserInterfaceActionType::ToggleButton )
312 Вызывает MenuBuilder.EndSection()
314 Вызывает MenuBuilder.BeginSection("TraceDestination", LOCTEXT("TraceMenu_Section_Destination", "Trace Destination"))
316 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ServerLabel", "Trace Store"), LOCTEXT("ServerLabelDesc", "Set the trace store as the trace destination."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_Execute, ETraceDestination::TraceStore), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_CanExecute), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_IsChecked, ETraceDestination::TraceStore)), NAME_None, EUserInterfaceActionType::RadioButton )
327 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FileLabel", "File"), LOCTEXT("FileLabelDesc", "Set file as the trace destination."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_Execute, ETraceDestination::File), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_CanExecute), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::SetTraceDestination_IsChecked, ETraceDestination::File)), NAME_None, EUserInterfaceActionType::RadioButton )
338 Вызывает MenuBuilder.EndSection()
340 Вызывает MenuBuilder.BeginSection("Tracing", LOCTEXT("TraceMenu_Section_Tracing", "Tracing"))
342 Вызывает MenuBuilder.AddMenuEntry( FInsightsStatusBarWidgetCommands::Get().Command_TraceToggle, NAME_None, TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetTraceMenuItemText), TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetTraceMenuItemTooltipText), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.StartTrace.Menu") )
350 Если (FTraceAuxiliary::IsPaused())
352   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResumeTraceButtonText", "Resume Trace"), LOCTEXT("ResumesTraceButtonTooltip", "Enables all channels that were active when tracing was paused."), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.ResumeTrace.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TogglePauseTrace_OnClicked), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::PauseTrace_CanExecute)), NAME_None, EUserInterfaceActionType::Button )
362 Иначе
364   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PauseTraceButtonText", "Pause Trace"), TAttribute<FText>::CreateSP(this, &SInsightsStatusBarWidget::GetPauseTraceMenuItemTooltipText), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.PauseTrace.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TogglePauseTrace_OnClicked), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::PauseTrace_CanExecute)), NAME_None, EUserInterfaceActionType::Button )
375 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveSnapshotLabel", "Save Trace Snapshot"), LOCTEXT("SaveSnapshotTooltip", "Save the current trace buffer to the selected trace destination."), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.TraceSnapshot.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SaveSnapshot), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::SaveSnapshot_CanExecute)), NAME_None, EUserInterfaceActionType::Button )
385 Вызывает MenuBuilder.EndSection()
387 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("TraceMenu_Section_Options", "Options"))
389 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenLiveSessionOnTraceStart", "Open Live Session on Trace Start"), LOCTEXT("OpenLiveSessionOnTraceStartDesc", "When set, the live session will be automatically opened in Unreal Insights when tracing is started.\nThis option will only apply when tracing to the trace store."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleBooleanSettingValue, OpenLiveSessionOnTraceStartSettingName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::GetBooleanSettingValue, OpenLiveSessionOnTraceStartSettingName)), NAME_None, EUserInterfaceActionType::ToggleButton )
400 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenInsightsAfterTrace", "Open Insights after Trace"), LOCTEXT("OpenInsightsAfterTraceDesc", "When set, the session will be automatically opened in Unreal Insights when tracing is stopped or when a snapshot is saved."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleBooleanSettingValue, OpenInsightsAfterTraceSettingName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::GetBooleanSettingValue, OpenInsightsAfterTraceSettingName)), NAME_None, EUserInterfaceActionType::ToggleButton )
411 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInExplorerAfterTrace", "Show in Explorer after Trace"), LOCTEXT("ShowInExplorerAfterTraceDesc", "When set, folder containing the recorded session will be opened automatically when trace is stopped or when a snapshot is saved."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleBooleanSettingValue, ShowInExplorerAfterTraceSettingName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::GetBooleanSettingValue, ShowInExplorerAfterTraceSettingName)), NAME_None, EUserInterfaceActionType::ToggleButton )
422 Вызывает MenuBuilder.EndSection()
424 Вызывает MenuBuilder.BeginSection("Locations", LOCTEXT("TraceMenu_Section_Locations", "Locations"))
426 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenTraceStoreLabel", "Open Trace Store Directory"), LOCTEXT("OpenTraceStoreTooltip", "Open Trace Store Directory. This is the location where traces saved to the trace server are stored."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::OpenTraceStoreDirectory_OnClicked)), NAME_None, EUserInterfaceActionType::Button )
435 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenProfilingDirectoryLabel", "Open Profiling Directory"), LOCTEXT("OpenProfilingDirectoryTooltip", "Opens the profiling directory of the current project. This is the location where traces to file are stored."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::OpenProfilingDirectory_OnClicked)), NAME_None, EUserInterfaceActionType::Button )
444 Вызывает MenuBuilder.EndSection()
446 Вызывает MenuBuilder.BeginSection("Insights", LOCTEXT("TraceMenu_Section_Insights", "Insights"))
448 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ServerControlLabel", "Unreal Trace Server"), LOCTEXT("ServerControlTooltip", "Info and controls for the Unreal Trace Server instances"), FNewMenuDelegate::CreateLambda( [this](FMenuBuilder& MenuBuilder) { for (auto& ServerControl : ServerControls) { ServerControl.MakeMenu(MenuBuilder); } }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Server") )
463 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenInsightsLabel", "Unreal Insights (Session Browser)"), LOCTEXT("OpenInsightsTooltip", "Launch the Unreal Insights Session Browser."), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.UnrealInsights.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::LaunchUnrealInsights_OnClicked)), NAME_None, EUserInterfaceActionType::Button )
472 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenLiveSessionLabel", "Open Live Session"), LOCTEXT("OpenLiveSessionTooltip", "Opening the live session is possible only while tracing to the trace store."), FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), "Icons.OpenLiveSession.Menu"), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::OpenLiveSession_OnClicked), FCanExecuteAction::CreateLambda([this]() { return FTraceAuxiliary::GetConnectionType() == FTraceAuxiliary::EConnectionType::Network; })), NAME_None, EUserInterfaceActionType::Button )
482 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("RecentTracesLabel", "Recent Traces"), LOCTEXT("RecentTracesTooltip", "Open the latest traces recorded to the trace store or as a file."), FNewMenuDelegate::CreateSP(this, &SInsightsStatusBarWidget::Traces_BuildMenu), false, FSlateIcon(FEditorTraceUtilitiesStyle::Get().GetStyleSetName(), ("Icons.Trace.Menu")) )
491 Вызывает MenuBuilder.EndSection()
493 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-826335"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20302

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 285 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20302(const FText& NewRegionName, ETextCommit::Type)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — []
286 Вызывает GConfig->SetText(SettingsCategory, TraceRegionSettingName, NewRegionName, FEditorTraceUtilitiesModule::GetTraceUtilitiesIni())
```

<a id="sym-826336"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20402

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 305 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20402()
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — []
305 Записывает в GCycleStatsShouldEmitNamedEvents значение GCycleStatsShouldEmitNamedEvents == 0 ? 1 : 0
```

<a id="sym-826337"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20502

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 307 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20502()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — []
307 Возвращает GCycleStatsShouldEmitNamedEvents > 0
```

<a id="sym-826338"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20602

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 453 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 453–458

```
452 Захват лямбды — [this]
454 Перебор — for (auto& ServerControl : ServerControls)
456   Вызывает ServerControl.MakeMenu(MenuBuilder)
```

<a id="sym-826339"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20702

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 477 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu::__anon3531e3f20702()
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [this]
477 Возвращает FTraceAuxiliary::GetConnectionType() == FTraceAuxiliary::EConnectionType::Network
```

<a id="sym-826340"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 496 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 496–528

```
498 Вызывает CreateChannelsInfo()
500 Вызывает MenuBuilder.BeginSection("Channels", LOCTEXT("Channels", "Channels"))
502 Цикл — for (int32 Index = 0; Index < ChannelsInfo.Num(); ++Index)
504   Объявляет — const FChannelData& Data = ChannelsInfo[Index];
506   Объявляет — FString ChannelDisplayName = Data.Name;
507   Вызывает ChannelDisplayName.RemoveFromEnd(TEXT("Channel"), 7)
509   Объявляет — FText ChannelTooltip = FText::FromString(Data.Desc);
510   Если (Data.bIsReadOnly)
512     Записывает в ChannelTooltip значение FText::Format(LOCTEXT("ChannelTooltipFmt", "{0}{1} This channel is readonly and can only be enabled from the command line."), ChannelTooltip, Data.Desc.EndsWith(".") ? FText() : FText::FromString("."))
516   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(ChannelDisplayName), ChannelTooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleChannel_Execute, Index), FCanExecuteAction::CreateLambda([Value = !Data.bIsReadOnly]() { return Value; }), FIsActionChecked::CreateSP(this, &SInsightsStatusBarWidget::ToggleChannel_IsChecked, Index)), NAME_None, EUserInterfaceActionType::ToggleButton)
527 Вызывает MenuBuilder.EndSection()
```

<a id="sym-826341"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu::__anon3531e3f20802

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 521 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu::__anon3531e3f20802()
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [Value = !Data.bIsReadOnly]
521 Возвращает Value
```

<a id="sym-826342"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Traces_BuildMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 530 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Traces_BuildMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 530–545

```
532 Вызывает CacheTraceStorePath()
533 Вызывает PopulateRecentTracesList()
535 Цикл — for (int32 Index = 0; Index < Traces.Num(); ++Index)
537   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::OpenTrace, Index), FCanExecuteAction()), SNew(SRecentTracesListEntry, Traces[Index], TraceStorePath, LiveSessionTracker), NAME_None, FText::FromString(Traces[Index]->FilePath), EUserInterfaceActionType::Button)
```

<a id="sym-826343"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::InitCommandList

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 547 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::InitCommandList()
```

AST · строки 547–568

```
549 Вызывает FInsightsStatusBarWidgetCommands::Register()
551 Записывает в CommandList значение MakeShared<FUICommandList>()
553 Вызывает CommandList->MapAction(FInsightsStatusBarWidgetCommands::Get().Command_TraceScreenshot, FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TraceScreenshot_Execute), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TraceScreenshot_CanExecute))
557 Вызывает CommandList->MapAction(FInsightsStatusBarWidgetCommands::Get().Command_TraceBookmark, FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TraceBookmark_Execute), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::TraceBookmark_CanExecute))
561 Вызывает CommandList->MapAction(FInsightsStatusBarWidgetCommands::Get().Command_TraceToggle, FExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleTrace_OnClicked), FCanExecuteAction::CreateSP(this, &SInsightsStatusBarWidget::ToggleTrace_CanExecute))
566 Объявляет — IMainFrameModule& MainFrame = FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame");
567 Вызывает MainFrame.GetMainFrameCommandBindings()->Append(CommandList.ToSharedRef())
```

<a id="sym-826344"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTitleToolTipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 570 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTitleToolTipText() const
```

AST · строки 570–594

```
572 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
573   Объявляет — FTextBuilder DescBuilder;
575   Объявляет — const FString Dest = FTraceAuxiliary::GetTraceDestinationString();
577   Если (!Dest.IsEmpty())
579     Вызывает DescBuilder.AppendLineFormat(LOCTEXT("TracingToText", "Tracing to: {0}"), FText::FromString(Dest))
581   Иначе
581     Если (UE::Trace::IsTracing())
583       Вызывает DescBuilder.AppendLine(LOCTEXT("TracingToUnknownText", "Tracing to unknown target (externally set)."))
585     Иначе
587       Вызывает DescBuilder.AppendLine(LOCTEXT("NotTracingText","Not currently tracing."))
590   Возвращает DescBuilder.ToText()
591   Ветка препроцессора — #else
592     Возвращает LOCTEXT("TraceStatusDisabled", "Trace system is disabled at compile time. Check the UE_TRACE_MINIMAL_ENABLED define.")
```

<a id="sym-826345"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::LogMessage

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 596 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::LogMessage(const FText & Text)
```

AST · строки 596–602

```
598 Объявляет — FMessageLog ReportMessageLog(LogListingName);
599 Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = FTokenizedMessage::Create(EMessageSeverity::Error, Text);
600 Вызывает ReportMessageLog.AddMessage(TokenizedMessage)
601 Вызывает ReportMessageLog.Notify()
```

<a id="sym-826346"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ShowNotification

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 604 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ShowNotification(const FText & Text,const FText & SubText)
```

AST · строки 604–614

```
606 Объявляет — FNotificationInfo Info(Text);
607 Записывает в Info.bFireAndForget значение true
608 Записывает в Info.FadeOutDuration значение 1.0f
609 Записывает в Info.ExpireDuration значение 4.0f
611 Записывает в Info.SubText значение SubText
613 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-826347"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::LaunchUnrealInsights_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 616 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::LaunchUnrealInsights_OnClicked()
```

AST · строки 616–619

```
618 Вызывает FUnrealInsightsLauncher::Get()->StartUnrealInsights(FUnrealInsightsLauncher::Get()->GetInsightsApplicationPath())
```

<a id="sym-826348"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 621 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession_OnClicked()
```

AST · строки 621–624

```
623 Вызывает OpenLiveSession(FTraceAuxiliary::GetTraceDestinationString())
```

<a id="sym-826349"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 626 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession(const FString & InTraceDestination)
```

AST · строки 626–629

```
628 Вызывает FUnrealInsightsLauncher::Get()->TryOpenTraceFromDestination(InTraceDestination)
```

<a id="sym-826350"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 631 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory_OnClicked()
```

Передаёт управление OpenProfilingDirectory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 631–634

```
633 Вызывает OpenProfilingDirectory()
```

<a id="sym-826351"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 636 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory()
```

AST · строки 636–646

```
638 Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(FPaths::ProfilingDir()));
640 Если (!IFileManager::Get().DirectoryExists(*FullPath))
642   Вызывает IFileManager::Get().MakeDirectory(*FullPath)
645 Вызывает FPlatformProcess::ExploreFolder(*FullPath)
```

<a id="sym-826352"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 648 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory_OnClicked()
```

Передаёт управление OpenTraceStoreDirectory с аргументами ESelectLatestTraceCriteria::None. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает OpenTraceStoreDirectory(ESelectLatestTraceCriteria::None)
```

<a id="sym-826353"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 653 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory(ESelectLatestTraceCriteria Criteria)
```

AST · строки 653–664

```
655 Вызывает CacheTraceStorePath()
656 Объявляет — FString Path = TraceStorePath;
658 Если (Criteria != ESelectLatestTraceCriteria::None)
660   Записывает в Path значение GetLatestTraceFileFromFolder(TraceStorePath, Criteria)
663 Вызывает FPlatformProcess::ExploreFolder(*Path)
```

<a id="sym-826354"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLatestTraceFromFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 666 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLatestTraceFromFolder(const FString & InFolder,ESelectLatestTraceCriteria InCriteria)
```

AST · строки 666–674

```
668 Объявляет — FString Path = GetLatestTraceFileFromFolder(InFolder, InCriteria);
670 Если (!Path.IsEmpty())
672   Вызывает FUnrealInsightsLauncher::Get()->TryOpenTraceFromDestination(Path)
```

<a id="sym-826355"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 676 · function

```
FString UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder(const FString & InFolder,ESelectLatestTraceCriteria InCriteria)
```

AST · строки 676–709

```
678 Объявляет — FString Result;
679 Объявляет — FString MostRecentTraceName;
680 Объявляет — FDateTime LatestDateTime;
682 Объявляет — auto Visitor = [&MostRecentTraceName, &LatestDateTime, InCriteria](const TCHAR* Filename, const FFileStatData& StatData) { if (FPaths::GetExtension(Filename) == TEXT("utrace")) { if (InCriteria == ESelectLatestTraceCriteria::ModifiedTime && LatestDateTime < StatData.ModificationTime) { LatestDateTime = StatData.ModificationTime; MostRecentTraceName = Filename; } if (InCriteria == ESelectLatestTraceCriteria::CreatedTime && LatestDateTime < StatData.CreationTime) { LatestDateTime = StatData.CreationTime; MostRecentTraceName = Filename; } } return true; };
701 Вызывает IFileManager::Get().IterateDirectoryStat(*InFolder, Visitor)
703 Если (!MostRecentTraceName.IsEmpty())
705   Записывает в Result значение FPaths::ConvertRelativePathToFull(MostRecentTraceName)
708 Возвращает Result
```

<a id="sym-826356"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder::__anon3531e3f20902

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 683 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder::__anon3531e3f20902(const TCHAR* Filename, const FFileStatData& StatData)
```

Лямбда AST · строки 683–699

```
682 Захват лямбды — [&MostRecentTraceName, &LatestDateTime, InCriteria]
684 Если (FPaths::GetExtension(Filename) == TEXT("utrace"))
686   Если (InCriteria == ESelectLatestTraceCriteria::ModifiedTime && LatestDateTime < StatData.ModificationTime)
688     Записывает в LatestDateTime значение StatData.ModificationTime
689     Записывает в MostRecentTraceName значение Filename
692   Если (InCriteria == ESelectLatestTraceCriteria::CreatedTime && LatestDateTime < StatData.CreationTime)
694     Записывает в LatestDateTime значение StatData.CreationTime
695     Записывает в MostRecentTraceName значение Filename
698 Возвращает true
```

<a id="sym-826357"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 711 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_Execute(ETraceDestination InDestination)
```

Выполняет присваивание StatusBarTraceSettings.TraceDestination из InDestination. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 711–714

```
713 Записывает в StatusBarTraceSettings.TraceDestination значение InDestination
```

<a id="sym-826358"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_IsChecked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 716 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_IsChecked(ETraceDestination InDestination)
```

Результат определяет оператор == для левого операнда InDestination и правого операнда StatusBarTraceSettings.TraceDestination.

AST · строки 716–719

```
718 Возвращает InDestination == StatusBarTraceSettings.TraceDestination
```

<a id="sym-826359"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 721 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_CanExecute()
```

AST · строки 721–724

```
723 Возвращает !UE::Trace::IsTracing()
```

<a id="sym-826360"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 726 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot()
```

AST · строки 726–747

```
728 Если (StatusBarTraceSettings.TraceDestination == ETraceDestination::File)
730   Объявляет — const bool bResult = FTraceAuxiliary::WriteSnapshot(nullptr);
731   Если (bResult)
733     Вызывает ShowNotification(LOCTEXT("SnapshotSavedHeading", "Insights Snapshot saved."), LOCTEXT("SnapshotSavedFileText", "A snapshot .utrace with the most recent events has been saved to your Saved/Profiling/ directory."))
734     Завершает вызов без значения
737 Иначе
739   Объявляет — const bool bResult = FTraceAuxiliary::SendSnapshot(nullptr);
740   Если (bResult)
742     Вызывает ShowNotification(LOCTEXT("SnapshotSavedHeading", "Insights Snapshot saved."), LOCTEXT("SnapshotSavedServerText", "A snapshot .utrace with the most recent events has been saved to your trace server."))
743     Завершает вызов без значения
746 Вызывает LogMessage(LOCTEXT("SnapshotSavedError", "The snapshot could not be saved."))
```

<a id="sym-826361"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 749 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot_CanExecute() const
```

AST · строки 749–756

```
751 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
752   Возвращает true
753   Ветка препроцессора — #else
754     Возвращает false
```

<a id="sym-826362"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 758 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemText() const
```

AST · строки 758–766

```
760 Если (UE::Trace::IsTracing())
762   Возвращает LOCTEXT("StopTraceButtonText", "Stop Trace")
765 Возвращает LOCTEXT("StartTraceButtonText", "Start Trace")
```

<a id="sym-826363"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 768 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemTooltipText() const
```

AST · строки 768–780

```
770 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
771   Если (UE::Trace::IsTracing())
773     Возвращает LOCTEXT("StopTraceButtonTooltip", "Stop tracing")
776   Возвращает LOCTEXT("StartTraceButtonTooltip", "Start tracing to the selected trace destination.")
777   Ветка препроцессора — #else
778     Возвращает LOCTEXT("StartTraceDisabledButtonTooltip", "Trace system is disabled at compile time. Check the UE_TRACE_MINIMAL_ENABLED define.")
```

<a id="sym-826364"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 782 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_CanExecute() const
```

AST · строки 782–789

```
784 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
785   Возвращает true
786   Ветка препроцессора — #else
787     Возвращает false
```

<a id="sym-826365"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 791 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_OnClicked()
```

AST · строки 791–832

```
793 Если (UE::Trace::IsTracing())
795   Объявляет — FString TraceDestinationStr = FTraceAuxiliary::GetTraceDestinationString();
796   Объявляет — bool bResult = FTraceAuxiliary::Stop();
798   Если (bResult)
800     Вызывает UE_LOGF(LogTraceUtilities, Log, "Stopped tracing to %ls.", *TraceDestinationStr)
802   Иначе
804     Вызывает LogMessage(LOCTEXT("TraceStopFailedMsg", "Failed to stop tracing!"))
807 Иначе
809   Объявляет — bool bResult = StartTracing();
810   Если (bResult)
812     Объявляет — FString TraceDestinationStr = FTraceAuxiliary::GetTraceDestinationString();
813     Если (TraceDestinationStr.IsEmpty())
815       Записывает в TraceDestinationStr значение TEXT("External Target")
818     Вызывает UE_LOGF(LogTraceUtilities, Log, "Trace started. Trace is now active and saving to the following location (file or trace store): %ls", *TraceDestinationStr)
820   Иначе
822     Если (StatusBarTraceSettings.TraceDestination == ETraceDestination::TraceStore)
824       Вызывает LogMessage(LOCTEXT("TraceFailedToStartTraceStoreMsg", "Trace failed to start. The Unreal Trace Server may not be running. Restart it from the Trace status bar menu > Unreal Trace Server > Start."))
826     Иначе
828       Вызывает LogMessage(LOCTEXT("TraceFailedToStartFileMsg", "Trace failed to start. Verify the profiling directory is accessible and writable."))
```

<a id="sym-826366"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PauseTrace_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 834 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::PauseTrace_CanExecute()
```

Возвращает результат UE::Trace::IsTracing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает UE::Trace::IsTracing()
```

<a id="sym-826367"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetPauseTraceMenuItemTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 839 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetPauseTraceMenuItemTooltipText() const
```

AST · строки 839–847

```
841 Если (!UE::Trace::IsTracing())
843   Возвращает LOCTEXT("PauseTraceDisabledButtonTooltip", "Tracing must be running to enable the pause functionality.")
846 Возвращает LOCTEXT("PauseTraceButtonTooltip", "Disables all enabled trace channels. The same channels will be re-enabled when tracing is resumed.")
```

<a id="sym-826368"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TogglePauseTrace_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 849 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TogglePauseTrace_OnClicked()
```

AST · строки 849–864

```
851 Если (!UE::Trace::IsTracing())
853   Завершает вызов без значения
856 Если (FTraceAuxiliary::IsPaused())
858   Вызывает FTraceAuxiliary::Resume()
860 Иначе
862   Вызывает FTraceAuxiliary::Pause()
```

<a id="sym-826369"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::StartTracing

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 866 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::StartTracing()
```

AST · строки 866–878

```
868 Если (StatusBarTraceSettings.TraceDestination == ETraceDestination::TraceStore)
870   Возвращает FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network, TEXT("localhost"), nullptr)
872 Иначе
872   Если (StatusBarTraceSettings.TraceDestination == ETraceDestination::File)
874     Возвращает FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::File, nullptr, nullptr)
877 Возвращает false
```

<a id="sym-826370"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetBooleanSettingValue

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 880 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetBooleanSettingValue(const TCHAR * InSettingName)
```

AST · строки 880–885

```
882 Объявляет — bool Value = false;
883 Вызывает GConfig->GetBool(SettingsCategory, InSettingName, Value, FEditorTraceUtilitiesModule::GetTraceUtilitiesIni())
884 Возвращает Value
```

<a id="sym-826371"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleBooleanSettingValue

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 887 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleBooleanSettingValue(const TCHAR * InSettingName)
```

AST · строки 887–892

```
889 Объявляет — bool Value = false;
890 Вызывает GConfig->GetBool(SettingsCategory, InSettingName, Value, FEditorTraceUtilitiesModule::GetTraceUtilitiesIni())
891 Вызывает GConfig->SetBool(SettingsCategory, InSettingName, !Value, FEditorTraceUtilitiesModule::GetTraceUtilitiesIni())
```

<a id="sym-826372"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStarted

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 894 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStarted(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 894–900

```
896 Если (InTraceType == FTraceAuxiliary::EConnectionType::Network && GetBooleanSettingValue(OpenLiveSessionOnTraceStartSettingName))
898   Записывает в bShouldTryOpenLiveSession значение true
```

<a id="sym-826373"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStopped

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 902 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 902–919

```
904 Если (GetBooleanSettingValue(OpenInsightsAfterTraceSettingName))
906   Вызывает OpenLiveSession(InTraceDestination)
908 Если (GetBooleanSettingValue(ShowInExplorerAfterTraceSettingName))
910   Если (InTraceType == FTraceAuxiliary::EConnectionType::Network)
912     Вызывает OpenTraceStoreDirectory(ESelectLatestTraceCriteria::ModifiedTime)
914   Иначе
914     Если (InTraceType == FTraceAuxiliary::EConnectionType::File)
916       Вызывает FPlatformProcess::ExploreFolder(*InTraceDestination)
```

<a id="sym-826374"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnSnapshotSaved

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 921 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnSnapshotSaved(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 921–946

```
923 Если (GetBooleanSettingValue(OpenInsightsAfterTraceSettingName))
925   Если (InTraceType == FTraceAuxiliary::EConnectionType::Network)
927     Вызывает CacheTraceStorePath()
928     Вызывает OpenLatestTraceFromFolder(TraceStorePath, ESelectLatestTraceCriteria::CreatedTime)
930   Иначе
930     Если (InTraceType == FTraceAuxiliary::EConnectionType::File)
932       Вызывает FUnrealInsightsLauncher::Get()->TryOpenTraceFromDestination(InTraceDestination)
935 Если (GetBooleanSettingValue(ShowInExplorerAfterTraceSettingName))
937   Если (InTraceType == FTraceAuxiliary::EConnectionType::Network)
939     Вызывает OpenTraceStoreDirectory(ESelectLatestTraceCriteria::CreatedTime)
941   Иначе
941     Если (InTraceType == FTraceAuxiliary::EConnectionType::File)
943       Вызывает FPlatformProcess::ExploreFolder(*InTraceDestination)
```

<a id="sym-826375"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CacheTraceStorePath

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 948 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::CacheTraceStorePath()
```

AST · строки 948–969

```
950 Если (TraceStorePath.IsEmpty())
952   Объявляет — using UE::Trace::FStoreClient;
953   Объявляет — TUniquePtr<FStoreClient> StoreClient = FStoreClient::Create(TEXT("localhost"));
955   Если (!StoreClient)
957     Вызывает LogMessage(LOCTEXT("FailedConnectionToStoreMsg", "Failed to connect to the store client."))
958     Завершает вызов без значения
961   Объявляет — const FStoreClient::FStatus* Status = StoreClient->GetStatus();
962   Если (!Status)
964     Вызывает LogMessage(LOCTEXT("FailedToGetStoreStatusMsg", "Failed to get the status of the store client."))
965     Завершает вызов без значения
967   Записывает в TraceStorePath значение FString(Status->GetStoreDir())
```

<a id="sym-826376"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 971 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo()
```

AST · строки 971–1000

```
973 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
974   Вызывает ChannelsInfo.Empty()
976   Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& Info, void* User) { TArray<FChannelData>* Channels = (TArray<FChannelData>*) User; FChannelData NewChannelInfo; NewChannelInfo.Name = Info.Name; NewChannelInfo.Desc = Info.Desc; NewChannelInfo.bIsEnabled = Info.bIsEnabled; NewChannelInfo.bIsReadOnly = Info.bIsReadOnly; Channels->Add(NewChannelInfo); return true; }, &ChannelsInfo)
990   Вызывает Algo::SortBy(ChannelsInfo, [](const FChannelData& Entry) { return Entry.Name; }, [](const FString& Rhs, const FString& Lhs) { return Rhs.Compare(Lhs) < 0; })
```

<a id="sym-826377"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20a02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 977 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20a02(const UE::Trace::FChannelInfo& Info, void* User)
```

Лямбда AST · строки 977–988

```
976 Захват лямбды — []
978 Объявляет — TArray<FChannelData>* Channels = (TArray<FChannelData>*) User;
980 Объявляет — FChannelData NewChannelInfo;
981 Записывает в NewChannelInfo.Name значение Info.Name
982 Записывает в NewChannelInfo.Desc значение Info.Desc
983 Записывает в NewChannelInfo.bIsEnabled значение Info.bIsEnabled
984 Записывает в NewChannelInfo.bIsReadOnly значение Info.bIsReadOnly
986 Вызывает Channels->Add(NewChannelInfo)
987 Возвращает true
```

<a id="sym-826378"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20b02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 992 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20b02(const FChannelData& Entry)
```

Лямбда AST · строки 992–994

```
991 Захват лямбды — []
993 Возвращает Entry.Name
```

<a id="sym-826379"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20c02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 996 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo::__anon3531e3f20c02(const FString& Rhs, const FString& Lhs)
```

Лямбда AST · строки 996–998

```
995 Захват лямбды — []
997 Возвращает Rhs.Compare(Lhs) < 0
```

<a id="sym-826380"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1002 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo()
```

AST · строки 1002–1031

```
1004 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
1005   Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& Info, void* User) { TArray<FChannelData>* Channels = (TArray<FChannelData>*) User; FString Name = Info.Name; int32 Index = Algo::BinarySearchBy(*Channels, Name, [](const FChannelData& Entry) { return Entry.Name; }, [](const FString& Rhs, const FString& Lhs) { return Rhs.Compare(Lhs) < 0; }); if (Index != INDEX_NONE) { FChannelData& Data = (*Channels)[Index]; Data.bIsEnabled = Info.bIsEnabled; } return true; }, &ChannelsInfo)
1029   Записывает в bShouldUpdateChannels значение false
```

<a id="sym-826381"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1006 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02(const UE::Trace::FChannelInfo& Info, void* User)
```

Лямбда AST · строки 1006–1027

```
1005 Захват лямбды — []
1007 Объявляет — TArray<FChannelData>* Channels = (TArray<FChannelData>*) User;
1009 Объявляет — FString Name = Info.Name;
1010 Объявляет — int32 Index = Algo::BinarySearchBy(*Channels, Name, [](const FChannelData& Entry) { return Entry.Name; }, [](const FString& Rhs, const FString& Lhs) { return Rhs.Compare(Lhs) < 0; });
1020 Если (Index != INDEX_NONE)
1022   Объявляет — FChannelData& Data = (*Channels)[Index];
1023   Записывает в Data.bIsEnabled значение Info.bIsEnabled
1026 Возвращает true
```

<a id="sym-826382"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02::__anon3531e3f20e02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1012 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02::__anon3531e3f20e02(const FChannelData& Entry)
```

Лямбда AST · строки 1012–1014

```
1011 Захват лямбды — []
1013 Возвращает Entry.Name
```

<a id="sym-826383"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02::__anon3531e3f20f02

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1016 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo::__anon3531e3f20d02::__anon3531e3f20f02(const FString& Rhs, const FString& Lhs)
```

Лямбда AST · строки 1016–1018

```
1015 Захват лямбды — []
1017 Возвращает Rhs.Compare(Lhs) < 0
```

<a id="sym-826384"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1033 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_Execute(int32 Index)
```

AST · строки 1033–1041

```
1035 Если (Index < ChannelsInfo.Num())
1037   Объявляет — const FString& ChannelName = ChannelsInfo[Index].Name;
1038   Объявляет — bool bChannelShouldBeEnabled = !ChannelsInfo[Index].bIsEnabled;
1039   Вызывает UE::Trace::ToggleChannel(*ChannelName, bChannelShouldBeEnabled)
```

<a id="sym-826385"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_IsChecked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1043 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_IsChecked(int32 Index)
```

AST · строки 1043–1056

```
1045 Если (bShouldUpdateChannels)
1047   Вызывает UpdateChannelsInfo()
1050 Если (Index < ChannelsInfo.Num())
1052   Возвращает ChannelsInfo[Index].bIsEnabled
1055 Возвращает false
```

<a id="sym-826386"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1058 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_CanExecute() const
```

Возвращает результат SHOULD_TRACE_SCREENSHOT без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает SHOULD_TRACE_SCREENSHOT()
```

<a id="sym-826387"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1063 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_Execute()
```

AST · строки 1063–1068

```
1065 Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
1066   Вызывает FTraceScreenshot::RequestScreenshot(TEXT(""), false)
```

<a id="sym-826388"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1070 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_CanExecute() const
```

Возвращает результат SHOULD_TRACE_BOOKMARK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает SHOULD_TRACE_BOOKMARK()
```

<a id="sym-826389"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1075 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_Execute()
```

AST · строки 1075–1079

```
1077 Объявляет — const FString Bookmark = FDateTime::Now().ToString(TEXT("Bookmark_%Y%m%d_%H%M%S"));
1078 Вызывает TRACE_BOOKMARK(TEXT("%s"), *Bookmark)
```

<a id="sym-826390"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionName

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1081 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionName()
```

AST · строки 1081–1084

```
1083 Возвращает GConfig->GetTextOrDefault(SettingsCategory, TraceRegionSettingName, FText::FromString("ToolbarCustomRegion"), FEditorTraceUtilitiesModule::GetTraceUtilitiesIni())
```

<a id="sym-826391"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionNameDesc

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1086 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionNameDesc()
```

AST · строки 1086–1091

```
1088 Возвращает RegionIsActive() ? LOCTEXT("TraceRegionNameDesc_Active", "The name of the region to start or stop. Cannot be edited while a region is active.") : LOCTEXT("TraceRegionNameDesc_Inactive", "The name of the region to start or stop.")
```

<a id="sym-826392"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1093 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_Execute()
```

AST · строки 1093–1104

```
1095 Если (RegionIsActive())
1097   Вызывает TRACE_END_REGION_WITH_ID(RegionId)
1098   Записывает в RegionId значение 0
1100 Иначе
1102   Записывает в RegionId значение TRACE_BEGIN_REGION_WITH_ID(*GetTraceRegionName().ToString())
```

<a id="sym-826393"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1106 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_CanExecute() const
```

Возвращает результат SHOULD_TRACE_REGION без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает SHOULD_TRACE_REGION()
```

<a id="sym-826394"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::RegionIsActive

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1111 · function

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::RegionIsActive() const
```

Результат определяет оператор > для левого операнда RegionId и правого операнда 0.

AST · строки 1111–1114

```
1113 Возвращает RegionId > 0
```

<a id="sym-826395"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchLabelText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1116 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchLabelText() const
```

AST · строки 1116–1123

```
1118 Если (RegionIsActive())
1120   Возвращает LOCTEXT("TraceEndRegionLabel", "End Region")
1122 Возвращает LOCTEXT("TraceBeginRegionLabel", "Begin Region")
```

<a id="sym-826396"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchDescText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1125 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchDescText() const
```

AST · строки 1125–1138

```
1127 Если (!ToggleRegion_CanExecute())
1129   Возвращает LOCTEXT("TraceRegionDisabledDesc", "Regions can only be traced when the Region channel in enabled.")
1132 Если (RegionIsActive())
1134   Возвращает LOCTEXT("TraceEndRegionDesc", "Marks the ending of a trace region with the name input above.")
1137 Возвращает LOCTEXT("TraceBeginRegionDesc", "Marks the beginning of a trace region with the name input above.")
```

<a id="sym-826397"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1140 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList()
```

AST · строки 1140–1171

```
1142 Вызывает Traces.Empty()
1143 Объявляет — bool bIsFromTraceStore = true;
1144 Объявляет — auto Visitor = [this, &bIsFromTraceStore](const TCHAR* Filename, const FFileStatData& StatData) { if (FPaths::GetExtension(Filename) == TEXT("utrace")) { TSharedPtr<FTraceFileInfo> TraceInfo = MakeShared<FTraceFileInfo>(); TraceInfo->FilePath = Filename; TraceInfo->ModifiedTime = StatData.ModificationTime; TraceInfo->bIsFromTraceStore = bIsFromTraceStore; Traces.Add(TraceInfo); } return true; };
1159 Вызывает IFileManager::Get().IterateDirectoryStat(*TraceStorePath, Visitor)
1161 Записывает в bIsFromTraceStore значение false
1162 Вызывает IFileManager::Get().IterateDirectoryStat(*FPaths::ProfilingDir(), Visitor)
1164 Вызывает Algo::SortBy(Traces, [](const TSharedPtr<FTraceFileInfo>& TraceInfo) { return *TraceInfo; })
1166 Объявляет — constexpr int32 MaxRecentTraces = 15;
1167 Если (Traces.Num() > MaxRecentTraces)
1169   Вызывает Traces.RemoveAt(MaxRecentTraces, Traces.Num() - MaxRecentTraces)
```

<a id="sym-826398"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList::__anon3531e3f21002

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1145 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList::__anon3531e3f21002(const TCHAR* Filename, const FFileStatData& StatData)
```

Лямбда AST · строки 1145–1157

```
1144 Захват лямбды — [this, &bIsFromTraceStore]
1146 Если (FPaths::GetExtension(Filename) == TEXT("utrace"))
1148   Объявляет — TSharedPtr<FTraceFileInfo> TraceInfo = MakeShared<FTraceFileInfo>();
1149   Записывает в TraceInfo->FilePath значение Filename
1150   Записывает в TraceInfo->ModifiedTime значение StatData.ModificationTime
1151   Записывает в TraceInfo->bIsFromTraceStore значение bIsFromTraceStore
1153   Вызывает Traces.Add(TraceInfo)
1156 Возвращает true
```

<a id="sym-826399"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList::__anon3531e3f21102

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1164 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList::__anon3531e3f21102(const TSharedPtr<FTraceFileInfo>& TraceInfo)
```

Лямбда AST · строки 1164–1164

```
1164 Захват лямбды — []
1164 Возвращает *TraceInfo
```

<a id="sym-826400"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTrace

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1173 · function

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTrace(int32 Index)
```

AST · строки 1173–1195

```
1175 Если (Index < Traces.Num())
1177   Если (FTraceAuxiliary::GetConnectionType() == FTraceAuxiliary::EConnectionType::Network)
1179     Если (LiveSessionTracker->HasData())
1181       Объявляет — const FLiveSessionsMap& Sessions = LiveSessionTracker->GetLiveSessions();
1182       Объявляет — FString FileName = FPaths::GetBaseFilename(Traces[Index]->FilePath);
1183       Объявляет — const uint32* TraceId = Sessions.Find(FileName);
1185       Если (TraceId)
1187         Вызывает FUnrealInsightsLauncher::Get()->OpenRemoteTrace(TEXT("localhost"), uint16(LiveSessionTracker->GetStorePort()), *TraceId)
1188         Завершает вызов без значения
1193   Вызывает FUnrealInsightsLauncher::Get()->TryOpenTraceFromDestination(Traces[Index]->FilePath)
```

<a id="sym-826401"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceScreenshotTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1197 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceScreenshotTooltipText() const
```

AST · строки 1197–1207

```
1199 Если (TraceScreenshot_CanExecute())
1201   Возвращает LOCTEXT("TraceScreenshotTooltip1", "Takes a screenshot and sends it to the trace.")
1203 Иначе
1205   Возвращает LOCTEXT("TraceScreenshotTooltip2", "Screenshots can only be traced when the Screenshot channel is enabled.")
```

<a id="sym-826402"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceBookmarkTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.cpp, строка 1209 · function

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceBookmarkTooltipText() const
```

AST · строки 1209–1219

```
1211 Если (TraceBookmark_CanExecute())
1213   Возвращает LOCTEXT("TraceBookmarkTooltip1", "Traces a bookmark.")
1215 Иначе
1217   Возвращает LOCTEXT("TraceBookmarkTooltip2", "Bookmarks can only be traced when the Bookmark channel is enabled.")
```

<a id="sym-826403"></a>

## CreateInsightsStatusBarWidget

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 16 · prototype

```
TSharedRef<SWidget> CreateInsightsStatusBarWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-826404"></a>

## UE::EditorTraceUtilities::FTraceFileInfo::operator <

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 26 · function

```
bool UE::EditorTraceUtilities::FTraceFileInfo::operator <(const FTraceFileInfo & rhs)
```

Результат определяет оператор > для левого операнда this->ModifiedTime и правого операнда rhs.ModifiedTime.

AST · строки 26–29

```
28 Возвращает this->ModifiedTime > rhs.ModifiedTime
```

<a id="sym-826405"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SLATE_BEGIN_ARGS

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 58 · function

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::SLATE_BEGIN_ARGS(SInsightsStatusBarWidget)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-826406"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SLATE_END_ARGS

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 59 · prototype

```
UE::EditorTraceUtilities::SInsightsStatusBarWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-826407"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Tick

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 63 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0827.md#sym-826330)

<a id="sym-826408"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTitleToolTipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 66 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTitleToolTipText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826344)

<a id="sym-826409"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::LaunchUnrealInsights_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 68 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::LaunchUnrealInsights_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826347)

<a id="sym-826410"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 70 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826348)

<a id="sym-826411"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 71 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLiveSession(const FString & InTraceDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826349)

<a id="sym-826412"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 73 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826350)

<a id="sym-826413"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 74 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenProfilingDirectory()
```

[Разбор связанной реализации](symbols-0827.md#sym-826351)

<a id="sym-826414"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 76 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826352)

<a id="sym-826415"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 77 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTraceStoreDirectory(ESelectLatestTraceCriteria Criteria)
```

[Разбор связанной реализации](symbols-0827.md#sym-826353)

<a id="sym-826416"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLatestTraceFromFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 79 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenLatestTraceFromFolder(const FString & InFolder,ESelectLatestTraceCriteria InCriteria)
```

[Разбор связанной реализации](symbols-0827.md#sym-826354)

<a id="sym-826417"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 80 · prototype

```
FString UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetLatestTraceFileFromFolder(const FString & InFolder,ESelectLatestTraceCriteria InCriteria)
```

[Разбор связанной реализации](symbols-0827.md#sym-826355)

<a id="sym-826418"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 82 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_Execute(ETraceDestination InDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826357)

<a id="sym-826419"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 83 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_CanExecute()
```

[Разбор связанной реализации](symbols-0827.md#sym-826359)

<a id="sym-826420"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_IsChecked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 84 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SetTraceDestination_IsChecked(ETraceDestination InDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826358)

<a id="sym-826421"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 86 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot()
```

[Разбор связанной реализации](symbols-0827.md#sym-826360)

<a id="sym-826422"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 87 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::SaveSnapshot_CanExecute() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826361)

<a id="sym-826423"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 89 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826362)

<a id="sym-826424"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 90 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceMenuItemTooltipText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826363)

<a id="sym-826425"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 92 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826365)

<a id="sym-826426"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 93 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleTrace_CanExecute() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826364)

<a id="sym-826427"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PauseTrace_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 95 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::PauseTrace_CanExecute()
```

[Разбор связанной реализации](symbols-0827.md#sym-826366)

<a id="sym-826428"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetPauseTraceMenuItemTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 96 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetPauseTraceMenuItemTooltipText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826367)

<a id="sym-826429"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TogglePauseTrace_OnClicked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 97 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TogglePauseTrace_OnClicked()
```

[Разбор связанной реализации](symbols-0827.md#sym-826368)

<a id="sym-826430"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::StartTracing

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 99 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::StartTracing()
```

[Разбор связанной реализации](symbols-0827.md#sym-826369)

<a id="sym-826431"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 101 · prototype

```
TSharedRef<SWidget> UE::EditorTraceUtilities::SInsightsStatusBarWidget::MakeTraceMenu()
```

[Разбор связанной реализации](symbols-0827.md#sym-826334)

<a id="sym-826432"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 102 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Channels_BuildMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0827.md#sym-826340)

<a id="sym-826433"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::Traces_BuildMenu

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 103 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::Traces_BuildMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0827.md#sym-826342)

<a id="sym-826434"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::LogMessage

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 105 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::LogMessage(const FText & Text)
```

[Разбор связанной реализации](symbols-0827.md#sym-826345)

<a id="sym-826435"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ShowNotification

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 106 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ShowNotification(const FText & Text,const FText & SubText)
```

[Разбор связанной реализации](symbols-0827.md#sym-826346)

<a id="sym-826436"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetBooleanSettingValue

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 108 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetBooleanSettingValue(const TCHAR * InSettingName)
```

[Разбор связанной реализации](symbols-0827.md#sym-826370)

<a id="sym-826437"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleBooleanSettingValue

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 109 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleBooleanSettingValue(const TCHAR * InSettingName)
```

[Разбор связанной реализации](symbols-0827.md#sym-826371)

<a id="sym-826438"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStarted

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 111 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826372)

<a id="sym-826439"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStopped

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 112 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826373)

<a id="sym-826440"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnSnapshotSaved

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 113 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OnSnapshotSaved(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826374)

<a id="sym-826441"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CacheTraceStorePath

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 115 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::CacheTraceStorePath()
```

[Разбор связанной реализации](symbols-0827.md#sym-826375)

<a id="sym-826442"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 117 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_Execute(int32 Index)
```

[Разбор связанной реализации](symbols-0827.md#sym-826384)

<a id="sym-826443"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_IsChecked

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 118 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleChannel_IsChecked(int32 Index)
```

[Разбор связанной реализации](symbols-0827.md#sym-826385)

<a id="sym-826444"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 120 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::CreateChannelsInfo()
```

[Разбор связанной реализации](symbols-0827.md#sym-826376)

<a id="sym-826445"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 121 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::UpdateChannelsInfo()
```

[Разбор связанной реализации](symbols-0827.md#sym-826380)

<a id="sym-826446"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::InitCommandList

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 123 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::InitCommandList()
```

[Разбор связанной реализации](symbols-0827.md#sym-826343)

<a id="sym-826447"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 125 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_CanExecute() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826386)

<a id="sym-826448"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 126 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceScreenshot_Execute()
```

[Разбор связанной реализации](symbols-0827.md#sym-826387)

<a id="sym-826449"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceScreenshotTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 127 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceScreenshotTooltipText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826401)

<a id="sym-826450"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 129 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_CanExecute() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826388)

<a id="sym-826451"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 130 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::TraceBookmark_Execute()
```

[Разбор связанной реализации](symbols-0827.md#sym-826389)

<a id="sym-826452"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceBookmarkTooltipText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 131 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceBookmarkTooltipText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826402)

<a id="sym-826453"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionName

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 133 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionName()
```

[Разбор связанной реализации](symbols-0827.md#sym-826390)

<a id="sym-826454"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionNameDesc

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 135 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetTraceRegionNameDesc()
```

[Разбор связанной реализации](symbols-0827.md#sym-826391)

<a id="sym-826455"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_Execute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 137 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_Execute()
```

[Разбор связанной реализации](symbols-0827.md#sym-826392)

<a id="sym-826456"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_CanExecute

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 138 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::ToggleRegion_CanExecute() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826393)

<a id="sym-826457"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::RegionIsActive

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 139 · prototype

```
bool UE::EditorTraceUtilities::SInsightsStatusBarWidget::RegionIsActive() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826394)

<a id="sym-826458"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchLabelText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 140 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchLabelText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826395)

<a id="sym-826459"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchDescText

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 141 · prototype

```
FText UE::EditorTraceUtilities::SInsightsStatusBarWidget::GetRegionSwitchDescText() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826396)

<a id="sym-826460"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 143 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::PopulateRecentTracesList()
```

[Разбор связанной реализации](symbols-0827.md#sym-826397)

<a id="sym-826461"></a>

## UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTrace

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SInsightsStatusBar.h, строка 145 · prototype

```
void UE::EditorTraceUtilities::SInsightsStatusBarWidget::OpenTrace(int32 Index)
```

[Разбор связанной реализации](symbols-0827.md#sym-826400)

<a id="sym-826462"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::Construct

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.cpp, строка 19 · function

```
void UE::EditorTraceUtilities::SRecentTracesListEntry::Construct(const FArguments & InArgs,TSharedPtr<FTraceFileInfo> InTrace,const FString & InStorePath,TSharedPtr<FLiveSessionTracker> InLiveSessionTracker)
```

AST · строки 19–112

```
21 Записывает в TraceInfo значение InTrace
22 Записывает в StorePath значение InStorePath
23 Записывает в LiveSessionTracker значение InLiveSessionTracker
24 Записывает в TraceName значение FPaths::GetBaseFilename(TraceInfo->FilePath)
26 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
27 Объявляет — int32 LastCharacter = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(TraceName, FAppStyle::GetFontStyle("Menu.Label"), 180);
28 Если (LastCharacter < TraceName.Len() - 1 && LastCharacter > 3)
30   Вызывает TraceName.LeftInline(LastCharacter - 3)
31   Обновляет TraceName операцией += с TEXT("...")
34 Объявляет — FString TooltipText = TraceInfo->FilePath;
35 Вызывает FPaths::NormalizeFilename(TooltipText)
36 Записывает в TooltipText значение FPaths::ConvertRelativePathToFull(TooltipText)
38 Объявляет — const FSlateBrush* TraceLocationIcon;
39 Объявляет — FText TraceLocationTooltip;
41 Если (TraceInfo->bIsFromTraceStore)
43   Записывает в TraceLocationIcon значение FEditorTraceUtilitiesStyle::Get().GetBrush("Icons.TraceStore.Menu")
44   Записывает в TraceLocationTooltip значение LOCTEXT("TraceStoreLocationTooltip", "This trace is located in the trace store.")
46 Иначе
48   Записывает в TraceLocationIcon значение FEditorTraceUtilitiesStyle::Get().GetBrush("Icons.File.Menu")
49   Записывает в TraceLocationTooltip значение LOCTEXT("TraceFileLocationTooltip", "This trace was saved to file and is located in the current project's profilling folder.")
52 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(8.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(TraceLocationIcon) .ToolTipText(TraceLocationTooltip) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Label") .Text(FText::FromString(TraceName)) .ToolTipText(FText::FromString(TooltipText)) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(3.0f, 1.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ToolTipText(LOCTEXT("LiveSessionTooltip", "This session is currently recording.")) .Text(LOCTEXT("LiveSessionLabel", "(LIVE)")) .Visibility(this, &SRecentTracesListEntry::GetLiveLabelVisibility) .ColorAndOpacity(FStyleColors::AccentRed) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRecentTracesListEntry::OpenContainingFolder) .ToolTipText(LOCTEXT("ExploreFolderTooltip", "Open the folder containing the trace file.")) .Visibility_Lambda([this]() {return this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Icons.FolderOpen")) ] ] ]
```

<a id="sym-826463"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::Construct::__anon30366a8f0102

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.cpp, строка 103 · function

```
UE::EditorTraceUtilities::SRecentTracesListEntry::Construct::__anon30366a8f0102()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Возвращает this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-826464"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::OpenContainingFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.cpp, строка 114 · function

```
FReply UE::EditorTraceUtilities::SRecentTracesListEntry::OpenContainingFolder()
```

AST · строки 114–120

```
116 Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(TraceInfo->FilePath));
117 Вызывает FPlatformProcess::ExploreFolder(*FullPath)
119 Возвращает FReply::Handled()
```

<a id="sym-826465"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::GetLiveLabelVisibility

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.cpp, строка 122 · function

```
EVisibility UE::EditorTraceUtilities::SRecentTracesListEntry::GetLiveLabelVisibility() const
```

AST · строки 122–133

```
124 Если (LiveSessionTracker.IsValid() && LiveSessionTracker->HasData())
126   Если (LiveSessionTracker->GetLiveSessions().Contains(TraceName))
128     Возвращает EVisibility::Visible
132 Возвращает EVisibility::Collapsed
```

<a id="sym-826466"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::SLATE_BEGIN_ARGS

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.h, строка 19 · function

```
UE::EditorTraceUtilities::SRecentTracesListEntry::SLATE_BEGIN_ARGS(SRecentTracesListEntry)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-826467"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::SLATE_END_ARGS

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.h, строка 20 · prototype

```
UE::EditorTraceUtilities::SRecentTracesListEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-826468"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::OpenContainingFolder

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.h, строка 25 · prototype

```
FReply UE::EditorTraceUtilities::SRecentTracesListEntry::OpenContainingFolder()
```

[Разбор связанной реализации](symbols-0827.md#sym-826464)

<a id="sym-826469"></a>

## UE::EditorTraceUtilities::SRecentTracesListEntry::GetLiveLabelVisibility

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/InsightsStatusBar/SRecentTracesList.h, строка 27 · prototype

```
EVisibility UE::EditorTraceUtilities::SRecentTracesListEntry::GetLiveLabelVisibility() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826465)

<a id="sym-826470"></a>

## FLogMessageOnGameThreadTask::FLogMessageOnGameThreadTask

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 25 · function

```
FLogMessageOnGameThreadTask::FLogMessageOnGameThreadTask(const FText & InMessage)
```

AST · строки 25–27

```
26 Инициализирует — : Message(InMessage)
27 Пустое тело функции.
```

<a id="sym-826471"></a>

## FLogMessageOnGameThreadTask::GetStatId

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 29 · function

```
TStatId FLogMessageOnGameThreadTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLogMessageOnGameThreadTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLogMessageOnGameThreadTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-826472"></a>

## FLogMessageOnGameThreadTask::GetDesiredThread

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 30 · function

```
ENamedThreads::Type FLogMessageOnGameThreadTask::GetDesiredThread()
```

AST · строки 30–30

```
30 Возвращает ENamedThreads::Type::GameThread
```

<a id="sym-826473"></a>

## FLogMessageOnGameThreadTask::GetSubsequentsMode

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 31 · function

```
ESubsequentsMode::Type FLogMessageOnGameThreadTask::GetSubsequentsMode()
```

AST · строки 31–31

```
31 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-826474"></a>

## FLogMessageOnGameThreadTask::DoTask

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 33 · function

```
void FLogMessageOnGameThreadTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 33–36

```
35 Вызывает FUnrealInsightsLauncher::Get()->LogMessage(Message)
```

<a id="sym-826475"></a>

## FLiveSessionQueryTask::FLiveSessionQueryTask

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 45 · function

```
FLiveSessionQueryTask::FLiveSessionQueryTask(TSharedPtr<FLiveSessionTaskData> InOutData)
```

AST · строки 45–47

```
46 Инициализирует — : OutData(InOutData)
47 Пустое тело функции.
```

<a id="sym-826476"></a>

## FLiveSessionQueryTask::GetStatId

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 49 · function

```
TStatId FLiveSessionQueryTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLiveSessionQueryTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLiveSessionQueryTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-826477"></a>

## FLiveSessionQueryTask::GetDesiredThread

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 50 · function

```
ENamedThreads::Type FLiveSessionQueryTask::GetDesiredThread()
```

AST · строки 50–50

```
50 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-826478"></a>

## FLiveSessionQueryTask::GetSubsequentsMode

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 51 · function

```
ESubsequentsMode::Type FLiveSessionQueryTask::GetSubsequentsMode()
```

AST · строки 51–51

```
51 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-826479"></a>

## FLiveSessionQueryTask::DoTask

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 53 · function

```
void FLiveSessionQueryTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 53–90

```
55 Объявляет — using namespace UE::Trace;
56 Объявляет — TUniquePtr<FStoreClient> StoreClient = FStoreClient::Create(TEXT("localhost"));
58 Вызывает OutData->TaskLiveSessionData.Empty()
60 Если (!StoreClient)
62   Завершает вызов без значения
65 Объявляет — uint32 SessionCount = StoreClient->GetSessionCount();
66 Если (!SessionCount)
68   Завершает вызов без значения
71 Записывает в OutData->StorePort значение StoreClient->GetStorePort()
73 Цикл — for (uint32 Index = 0; Index < SessionCount; ++Index)
75   Объявляет — const FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(Index);
77   Если (!SessionInfo)
79     Переходит к следующей итерации — continue;
82   Объявляет — uint32 TraceId = SessionInfo->GetTraceId();
83   Объявляет — const FStoreClient::FTraceInfo* Info = StoreClient->GetTraceInfoById(TraceId);
85   Если (Info)
87     Вызывает OutData->TaskLiveSessionData.Add(FString(Info->GetName()), TraceId)
```

<a id="sym-826480"></a>

## FUnrealInsightsLauncher::FUnrealInsightsLauncher

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 96 · function

```
FUnrealInsightsLauncher::FUnrealInsightsLauncher()
```

AST · строки 96–100

```
97 Инициализирует — : LogListingName(TEXT("UnrealInsights"))
98 Пустое тело функции.
```

<a id="sym-826481"></a>

## FUnrealInsightsLauncher::~FUnrealInsightsLauncher

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 102 · function

```
FUnrealInsightsLauncher::~FUnrealInsightsLauncher()
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-826482"></a>

## FUnrealInsightsLauncher::GetInsightsApplicationPath

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 107 · function

```
FString FUnrealInsightsLauncher::GetInsightsApplicationPath()
```

AST · строки 107–111

```
109 Объявляет — FString Path = FPlatformProcess::GenerateApplicationPath(TEXT("UnrealInsights"), EBuildConfiguration::Development);
110 Возвращает FPaths::ConvertRelativePathToFull(Path)
```

<a id="sym-826483"></a>

## FUnrealInsightsLauncher::StartUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 113 · function

```
void FUnrealInsightsLauncher::StartUnrealInsights(const FString & Path,const FString & Parameters)
```

AST · строки 113–117

```
115 Объявляет — auto Callback = [](const EStartInsightsResult Result) {};
116 Вызывает StartUnrealInsights(Path, Parameters, Callback)
```

<a id="sym-826484"></a>

## FUnrealInsightsLauncher::StartUnrealInsights::__anon0bb4d6ae0102

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 115 · function

```
FUnrealInsightsLauncher::StartUnrealInsights::__anon0bb4d6ae0102(const EStartInsightsResult Result)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Пустое тело функции.
```

<a id="sym-826485"></a>

## FUnrealInsightsLauncher::StartUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 119 · function

```
void FUnrealInsightsLauncher::StartUnrealInsights(const FString & Path,const FString & Parameters,StartUnrealInsightsCallback Callback)
```

AST · строки 119–152

```
121 Если (!FPaths::FileExists(Path))
123   Вызывает BuildUnrealInsights(Path, Parameters, Callback)
124   Завершает вызов без значения
127 Объявляет — constexpr bool bLaunchDetached = true;
128 Объявляет — constexpr bool bLaunchHidden = false;
129 Объявляет — constexpr bool bLaunchReallyHidden = false;
131 Объявляет — uint32 ProcessID = 0;
132 Объявляет — const int32 PriorityModifier = 0;
134 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
136 Объявляет — void* PipeWriteChild = nullptr;
137 Объявляет — void* PipeReadChild = nullptr;
138 Записывает в UnrealInsightsHandle значение FPlatformProcess::CreateProc(*Path, *Parameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild)
140 Если (UnrealInsightsHandle.IsValid())
142   Вызывает UE_LOGF(LogTraceUtilities, Log, "Launched Unreal Insights executable: %ls %ls", *Path, *Parameters)
143   Вызывает Callback(EStartInsightsResult::Completed)
145 Иначе
147   Объявляет — const FText MessageBoxTextFmt = LOCTEXT("ExecutableNotFound_TextFmt", "Could not start Unreal Insights executable at path: {0}");
148   Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::FromString(Path));
149   Вызывает LogMessageOnGameThread(MessageBoxText)
150   Вызывает Callback(EStartInsightsResult::LaunchFailed)
```

<a id="sym-826486"></a>

## FUnrealInsightsLauncher::CloseUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 154 · function

```
void FUnrealInsightsLauncher::CloseUnrealInsights()
```

AST · строки 154–164

```
156 Если (UnrealInsightsHandle.IsValid())
158   Вызывает FPlatformProcess::TerminateProc(UnrealInsightsHandle)
160 Иначе
162   Вызывает UE_LOGF(LogTraceUtilities, Log, "Could not find the Unreal Insights process handler")
```

<a id="sym-826487"></a>

## FUnrealInsightsLauncher::BuildUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 166 · function

```
void FUnrealInsightsLauncher::BuildUnrealInsights(const FString & Path,const FString & LaunchParameters,StartUnrealInsightsCallback Callback)
```

AST · строки 166–201

```
168 Вызывает UE_LOGF(LogTraceUtilities, Log, "Could not find the Unreal Insights executable: %ls. Attempting to build UnrealInsights.", *Path)
170 Объявляет — FString Arguments;
171 Ветка препроцессора — #if PLATFORM_WINDOWS
172   Объявляет — FText PlatformName = LOCTEXT("PlatformName_Windows", "Windows");
173   Записывает в Arguments значение TEXT("BuildTarget -Target=UnrealInsights -Platform=Win64")
174   Ветка препроцессора — #elif PLATFORM_MAC
175     Объявляет — FText PlatformName = LOCTEXT("PlatformName_Mac", "Mac");
176     Записывает в Arguments значение TEXT("BuildTarget -Target=UnrealInsights -Platform=Mac")
177     Ветка препроцессора — #elif PLATFORM_LINUX
178       Объявляет — FText PlatformName = LOCTEXT("PlatformName_Linux", "Linux");
179       Записывает в Arguments значение TEXT("BuildTarget -Target=UnrealInsights -Platform=Linux")
182 Вызывает IUATHelperModule::Get().CreateUatTask(Arguments, PlatformName, LOCTEXT("BuildingUnrealInsights", "Building Unreal Insights"), LOCTEXT("BuildUnrealInsightsTask", "Build Unreal Insights Task"), FAppStyle::GetBrush(TEXT("MainFrame.CookContent")), nullptr, [this, Path, LaunchParameters, Callback](FString Result, double Time) { if (Result.Equals(TEXT("Completed"))) { #if PLATFORM_MAC // On Mac we generate the path again so that it includes the newly built executable. FString NewPath = GetInsightsApplicationPath(); this->StartUnrealInsights(NewPath, LaunchParameters, Callback); #else this->StartUnrealInsights(Path, LaunchParameters, Callback); #endif } else { Callback(EStartInsightsResult::BuildFailed); } })
```

<a id="sym-826488"></a>

## FUnrealInsightsLauncher::BuildUnrealInsights::__anon0bb4d6ae0202

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 185 · function

```
FUnrealInsightsLauncher::BuildUnrealInsights::__anon0bb4d6ae0202(FString Result, double Time)
```

Лямбда AST · строки 185–200

```
184 Захват лямбды — [this, Path, LaunchParameters, Callback]
186 Если (Result.Equals(TEXT("Completed")))
188   Ветка препроцессора — #if PLATFORM_MAC
190     Объявляет — FString NewPath = GetInsightsApplicationPath();
191     Вызывает this->StartUnrealInsights(NewPath, LaunchParameters, Callback)
192     Ветка препроцессора — #else
193       Вызывает this->StartUnrealInsights(Path, LaunchParameters, Callback)
196 Иначе
198   Вызывает Callback(EStartInsightsResult::BuildFailed)
```

<a id="sym-826489"></a>

## FUnrealInsightsLauncher::LogMessage

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 203 · function

```
void FUnrealInsightsLauncher::LogMessage(const FText & Message)
```

AST · строки 203–215

```
205 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
206 Если (!MessageLogModule.IsRegisteredLogListing(LogListingName))
208   Вызывает MessageLogModule.RegisterLogListing(LogListingName, LOCTEXT("UnrealInsights", "Unreal Insights"))
211 Объявляет — FMessageLog ReportMessageLog(LogListingName);
212 Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = FTokenizedMessage::Create(EMessageSeverity::Error, Message);
213 Вызывает ReportMessageLog.AddMessage(TokenizedMessage)
214 Вызывает ReportMessageLog.Notify()
```

<a id="sym-826490"></a>

## FUnrealInsightsLauncher::LogMessageOnGameThread

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 217 · function

```
void FUnrealInsightsLauncher::LogMessageOnGameThread(const FText & Message)
```

AST · строки 217–220

```
219 Вызывает TGraphTask<FLogMessageOnGameThreadTask>::CreateTask().ConstructAndDispatchWhenReady(Message)
```

<a id="sym-826491"></a>

## FUnrealInsightsLauncher::TryOpenTraceFromDestination

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 222 · function

```
bool FUnrealInsightsLauncher::TryOpenTraceFromDestination(const FString & Destination)
```

AST · строки 222–242

```
224 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TryOpenTraceFromDestination)
226 Если (Destination.IsEmpty())
227   Возвращает false
229 Если (FPaths::GetExtension(Destination).Equals(TEXT("utrace")))
231   Если (FPaths::FileExists(Destination))
233     Возвращает OpenTraceFile(Destination)
236   Возвращает false
241 Возвращает OpenActiveTraceFromStore(Destination)
```

<a id="sym-826492"></a>

## FUnrealInsightsLauncher::OpenTraceFile

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 244 · function

```
bool FUnrealInsightsLauncher::OpenTraceFile(const FString & FilePath)
```

AST · строки 244–260

```
246 Если (!FilePath.StartsWith(TEXT("\"")) && !FilePath.EndsWith(TEXT("\"")))
248   Объявляет — TStringBuilder<1024> StringBuilder;
250   Вызывает StringBuilder.AppendChar(TEXT('"'))
251   Вызывает StringBuilder.Append(FilePath)
252   Вызывает StringBuilder.AppendChar(TEXT('"'))
254   Вызывает StartUnrealInsights(GetInsightsApplicationPath(), StringBuilder.ToString())
255   Возвращает true
258 Вызывает StartUnrealInsights(GetInsightsApplicationPath(), FilePath)
259 Возвращает true
```

<a id="sym-826493"></a>

## FUnrealInsightsLauncher::OpenRemoteTrace

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 262 · function

```
bool FUnrealInsightsLauncher::OpenRemoteTrace(const FString & TraceHostAddress,const uint16 TraceHostPort,uint32 TraceID)
```

AST · строки 262–274

```
264 Объявляет — TStringBuilder<512> ParamsSB;
265 Обновляет ParamsSB операцией += с TEXT("-Store=")
266 Обновляет ParamsSB операцией += с TraceHostAddress
267 Обновляет ParamsSB операцией += с TEXT(":")
268 Вызывает ParamsSB.Appendf(TEXT("%u"), TraceHostPort)
269 Обновляет ParamsSB операцией += с TEXT(" -OpenTraceID=")
270 Вызывает ParamsSB.Appendf(TEXT("%u"), TraceID)
272 Вызывает StartUnrealInsights(GetInsightsApplicationPath(), ParamsSB.ToString())
273 Возвращает true
```

<a id="sym-826494"></a>

## FUnrealInsightsLauncher::OpenActiveTraceFromStore

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 276 · function

```
bool FUnrealInsightsLauncher::OpenActiveTraceFromStore(const FString & TraceHostAddress)
```

AST · строки 276–340

```
278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenActiveTraceFromStore)
280 Объявляет — TUniquePtr<UE::Trace::FStoreClient> StoreClient = UE::Trace::FStoreClient::Create(*TraceHostAddress);
282 Если (!StoreClient)
284   Объявляет — const FText MessageBoxTextFmt = LOCTEXT("StoreClientConnectFailed_TextFmt", "Could not connect to StoreClient at {0}");
286   Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::FromString(TraceHostAddress));
287   Вызывает LogMessage(MessageBoxText)
289   Возвращает false
292 Объявляет — int SessionCount = StoreClient->GetSessionCount();
293 Если (!SessionCount)
295   Объявляет — const FText MessageBoxTextFmt = LOCTEXT("StoreClientNoSession_TextFmt", "No active session found in StoreClient at {0}");
297   Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::FromString(TraceHostAddress));
298   Вызывает LogMessage(MessageBoxText)
299   Возвращает false
302 Объявляет — FGuid SessionGuid, TraceGuid;
303 Если (!FTraceAuxiliary::IsConnected(SessionGuid, TraceGuid))
305   Возвращает false
309 Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfoByGuid(TraceGuid);
312 Если (!SessionInfo)
314   Вызывает UE_LOGF(LogTraceUtilities, Warning, "Unable to find session using guid. Possibly running with older server version. Falling back to last active session.")
315   Записывает в SessionInfo значение StoreClient->GetSessionInfo(0)
318 Если (!SessionInfo)
321   Объявляет — const FText MessageBoxTextFmt = LOCTEXT("StoreClientFailedToRetrieve_TextFmt", "Failed to retrieve active session in StoreClient at {0}");
323   Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::FromString(TraceHostAddress));
324   Вызывает LogMessage(MessageBoxText)
325   Возвращает false
328 Объявляет — uint32 TraceId = SessionInfo->GetTraceId();
330 Если (TraceId == 0 || !OpenRemoteTrace(TraceHostAddress, (uint16)StoreClient->GetStorePort(), TraceId))
332   Объявляет — const FText MessageBoxTextFmt = LOCTEXT("StoreClientFailedToOpenRemote_TextFmt", "Failed to open remote session from address {0} with TraceId: {1}");
334   Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::FromString(TraceHostAddress), FText::AsNumber(TraceId));
335   Вызывает LogMessage(MessageBoxText)
336   Возвращает false
339 Возвращает true
```

<a id="sym-826495"></a>

## FLiveSessionTracker::FLiveSessionTracker

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 342 · function

```
FLiveSessionTracker::FLiveSessionTracker()
```

AST · строки 342–345

```
344 Записывает в TaskLiveSessionData значение MakeShared<FLiveSessionTaskData>()
```

<a id="sym-826496"></a>

## FLiveSessionTracker::Update

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 347 · function

```
void FLiveSessionTracker::Update()
```

AST · строки 347–360

```
349 Если (bIsQueryInProgress && Event.IsValid() && Event->IsComplete())
351   Записывает в bIsQueryInProgress значение false
352   Записывает в LiveSessionMap значение TaskLiveSessionData->TaskLiveSessionData
353   Записывает в StorePort значение TaskLiveSessionData->StorePort
355   Если (!LiveSessionMap.IsEmpty())
357     Записывает в bHasData значение true
```

<a id="sym-826497"></a>

## FLiveSessionTracker::StartQuery

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 362 · function

```
void FLiveSessionTracker::StartQuery()
```

AST · строки 362–369

```
364 Если (!bIsQueryInProgress)
366   Записывает в Event значение TGraphTask<FLiveSessionQueryTask>::CreateTask().ConstructAndDispatchWhenReady(TaskLiveSessionData)
367   Записывает в bIsQueryInProgress значение true
```

<a id="sym-826498"></a>

## FLiveSessionTracker::GetLiveSessions

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 371 · function

```
const FLiveSessionsMap & FLiveSessionTracker::GetLiveSessions()
```

Границы Ctags · строки 371–375

```
373 Вызывает Update()
374 Возвращает LiveSessionMap
```

<a id="sym-826499"></a>

## FLiveSessionTracker::HasData

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 377 · function

```
bool FLiveSessionTracker::HasData()
```

AST · строки 377–381

```
379 Вызывает Update()
380 Возвращает bHasData
```

<a id="sym-826500"></a>

## FLiveSessionTracker::GetStorePort

Plugins/TraceUtilities/Source/EditorTraceUtilities/Private/UnrealInsightsLauncher.cpp, строка 383 · function

```
uint32 FLiveSessionTracker::GetStorePort()
```

AST · строки 383–387

```
385 Вызывает Update()
386 Возвращает StorePort
```

<a id="sym-826501"></a>

## UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::Get

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/IEditorTraceUtilitiesModule.h, строка 31 · function

```
IEditorTraceUtilitiesModule & UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static const FName ModuleName = "EditorTraceUtilities";
34 Возвращает FModuleManager::LoadModuleChecked<IEditorTraceUtilitiesModule>(ModuleName)
```

<a id="sym-826502"></a>

## UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::IsAvailable

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/IEditorTraceUtilitiesModule.h, строка 42 · function

```
bool UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::IsAvailable()
```

AST · строки 42–46

```
44 Объявляет — static const FName ModuleName = "EditorTraceUtilities";
45 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-826503"></a>

## UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::GetTraceSettings

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/IEditorTraceUtilitiesModule.h, строка 49 · prototype

```
const FStatusBarTraceSettings & UE::EditorTraceUtilities::IEditorTraceUtilitiesModule::GetTraceSettings() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-826504"></a>

## FUnrealInsightsLauncher::FUnrealInsightsLauncher

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 25 · prototype

```
UE_API FUnrealInsightsLauncher::FUnrealInsightsLauncher()
```

[Разбор связанной реализации](symbols-0827.md#sym-826480)

<a id="sym-826505"></a>

## FUnrealInsightsLauncher::~FUnrealInsightsLauncher

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 26 · prototype

```
UE_API FUnrealInsightsLauncher::~FUnrealInsightsLauncher()
```

[Разбор связанной реализации](symbols-0827.md#sym-826481)

<a id="sym-826506"></a>

## FUnrealInsightsLauncher::Get

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 30 · function

```
const TSharedPtr<FUnrealInsightsLauncher> & FUnrealInsightsLauncher::Get()
```

Границы Ctags · строки 30–37

```
32 Если (!Instance)
34   Записывает в Instance значение MakeShared<FUnrealInsightsLauncher>()
36 Возвращает Instance
```

<a id="sym-826507"></a>

## FUnrealInsightsLauncher::GetInsightsApplicationPath

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 42 · prototype

```
UE_API FString FUnrealInsightsLauncher::GetInsightsApplicationPath()
```

[Разбор связанной реализации](symbols-0827.md#sym-826482)

Комментарий исходника

```
Returns the full path to UnrealInsights.exe for the current engine installation
```

<a id="sym-826508"></a>

## FUnrealInsightsLauncher::StartUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 50 · prototype

```
UE_API void FUnrealInsightsLauncher::StartUnrealInsights(const FString & Path,const FString & Parameters=TEXT (""))
```

[Разбор связанной реализации](symbols-0827.md#sym-826483)

Комментарий исходника

```
Launches the UnrealInsights executable from the given Path, displays an editor message if it fails.
If the executable is not found, a build process is started.
@param Path The full filename of UnrealInsights.exe to launch
@param Parameters The command line parameters to use when launching the exe
```

<a id="sym-826509"></a>

## FUnrealInsightsLauncher::StartUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 59 · prototype

```
UE_API void FUnrealInsightsLauncher::StartUnrealInsights(const FString & Path,const FString & Parameters,StartUnrealInsightsCallback Callback)
```

[Разбор связанной реализации](symbols-0827.md#sym-826485)

Комментарий исходника

```
Launches the UnrealInsights executable from the given Path, displays an editor message if it fails.
If the executable is not found, a build process is started.
@param Path The full filename of UnrealInsights.exe to launch
@param Parameters The command line parameters to use when launching the exe
@param Callback A Callback that will be called when the launch process is completed.
```

<a id="sym-826510"></a>

## FUnrealInsightsLauncher::CloseUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 64 · prototype

```
UE_API void FUnrealInsightsLauncher::CloseUnrealInsights()
```

[Разбор связанной реализации](symbols-0827.md#sym-826486)

Комментарий исходника

```
Closes UnrealInsights.exe.
```

<a id="sym-826511"></a>

## FUnrealInsightsLauncher::TryOpenTraceFromDestination

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 72 · prototype

```
UE_API bool FUnrealInsightsLauncher::TryOpenTraceFromDestination(const FString & Destination)
```

[Разбор связанной реализации](symbols-0827.md#sym-826491)

Комментарий исходника

```
Try to open a trace file from the trace target returned by UE::Trace::GetTraceDestination().
Destination may contain a file name or IP address of a trace server. In the latter case we try to query the
file name of the active/live trace through the storebrowser API and open the remote trace in Insights.
@param Destination The trace destination of the currently running trace session.
```

<a id="sym-826512"></a>

## FUnrealInsightsLauncher::OpenTraceFile

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 79 · prototype

```
UE_API bool FUnrealInsightsLauncher::OpenTraceFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0827.md#sym-826492)

Комментарий исходника

```
Launches UnrealInsights.exe with FilePath as the only parameter
@param  FilePath Full file name and path to a .utrace file on the local machine
@return
```

<a id="sym-826513"></a>

## FUnrealInsightsLauncher::OpenRemoteTrace

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 88 · prototype

```
UE_API bool FUnrealInsightsLauncher::OpenRemoteTrace(const FString & TraceHostAddress,const uint16 TraceHostPort,uint32 TraceID)
```

[Разбор связанной реализации](symbols-0827.md#sym-826493)

Комментарий исходника

```
Launches UnrealInsights.exe with the -Store and -OpenTraceID parameters
@param  TraceHostAddress hostname or ip address of the trace host
@param  TraceHostPort Port the Trace Host is running on
@param  TraceID ID of the Trace to open, can be obtained through the UE::Trace::FStoreBrowser interface
@return
```

<a id="sym-826514"></a>

## FUnrealInsightsLauncher::OpenActiveTraceFromStore

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 94 · prototype

```
UE_API bool FUnrealInsightsLauncher::OpenActiveTraceFromStore(const FString & TraceHostAddress)
```

[Разбор связанной реализации](symbols-0827.md#sym-826494)

Комментарий исходника

```
This function tries to query the file name of the active/live trace through the storebrowser API
@param Hostname hostname or ip of the target UnrealTraceServerX
```

<a id="sym-826515"></a>

## FUnrealInsightsLauncher::BuildUnrealInsights

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 101 · prototype

```
UE_API void FUnrealInsightsLauncher::BuildUnrealInsights(const FString & Path,const FString & LaunchParameters,StartUnrealInsightsCallback Callback)
```

[Разбор связанной реализации](symbols-0827.md#sym-826487)

Комментарий исходника

```
Attempts building UnrealInsights via UAT, will launch with forwarded parameters if successful.
Assumes that the Insights Executable in path belongs to this engine.
```

<a id="sym-826516"></a>

## FUnrealInsightsLauncher::LogMessage

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 104 · prototype

```
UE_API void FUnrealInsightsLauncher::LogMessage(const FText & Message)
```

[Разбор связанной реализации](symbols-0827.md#sym-826489)

Комментарий исходника

```
Logs an error message to the MessageLog window
```

<a id="sym-826517"></a>

## FUnrealInsightsLauncher::LogMessageOnGameThread

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 107 · prototype

```
UE_API void FUnrealInsightsLauncher::LogMessageOnGameThread(const FText & Message)
```

[Разбор связанной реализации](symbols-0827.md#sym-826490)

Комментарий исходника

```
Logs an error message to the MessageLog window using a task that is ran on the Game Thread.
```

<a id="sym-826518"></a>

## FLiveSessionTracker::FLiveSessionTracker

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 128 · prototype

```
FLiveSessionTracker::FLiveSessionTracker()
```

[Разбор связанной реализации](symbols-0827.md#sym-826495)

<a id="sym-826519"></a>

## FLiveSessionTracker::~FLiveSessionTracker

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 129 · prototype

```
FLiveSessionTracker::~FLiveSessionTracker()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826520"></a>

## FLiveSessionTracker::Update

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 131 · prototype

```
void FLiveSessionTracker::Update()
```

[Разбор связанной реализации](symbols-0827.md#sym-826496)

<a id="sym-826521"></a>

## FLiveSessionTracker::StartQuery

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 132 · prototype

```
void FLiveSessionTracker::StartQuery()
```

[Разбор связанной реализации](symbols-0827.md#sym-826497)

<a id="sym-826522"></a>

## FLiveSessionTracker::HasData

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 134 · prototype

```
bool FLiveSessionTracker::HasData()
```

[Разбор связанной реализации](symbols-0827.md#sym-826499)

<a id="sym-826523"></a>

## FLiveSessionTracker::GetLiveSessions

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 135 · prototype

```
const FLiveSessionsMap & FLiveSessionTracker::GetLiveSessions()
```

[Разбор связанной реализации](symbols-0827.md#sym-826498)

<a id="sym-826524"></a>

## FLiveSessionTracker::GetStorePort

Plugins/TraceUtilities/Source/EditorTraceUtilities/Public/UnrealInsightsLauncher.h, строка 136 · prototype

```
uint32 FLiveSessionTracker::GetStorePort()
```

[Разбор связанной реализации](symbols-0827.md#sym-826500)

<a id="sym-826525"></a>

## DEFINE_LOG_CATEGORY

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogInsightsEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-826526"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartupModule

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 27 · function

```
void UE::InsightsEditor::FInsightsEditorModule::StartupModule()
```

AST · строки 27–121

```
29 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/InsightsEditor"))
31 Объявляет — FInsightsMajorTabConfig TimingProfilerConfig;
33 Записывает в TimingProfilerConfig.Layout значение FTabManager::NewLayout("EditorTimingInsightsLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FTimingProfilerTabs::ToolbarID, ETabState::ClosedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.7f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::FramesTrackID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::TimingViewID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab("DocumentTab", ETabState::ClosedTab) ->AddTab(FTimingProfilerTabs::TimersID, ETabState::ClosedTab) ->AddTab(FTimingProfilerTabs::StatsCountersID, ETabState::ClosedTab) ->AddTab(FTimingProfilerTabs::CallersID, ETabState::ClosedTab) ->AddTab(FTimingProfilerTabs::CalleesID, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewStack() ->AddTab(FTimingProfilerTabs::LogViewID, ETabState::ClosedTab) ) )
86 Записывает в TimingProfilerConfig.WorkspaceGroup значение WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory()
88 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
90 Вызывает UnrealInsightsModule.RegisterMajorTabConfig(FInsightsManagerTabs::TimingProfilerTabId, TimingProfilerConfig)
91 Вызывает UnrealInsightsModule.RegisterMajorTabConfig(FInsightsManagerTabs::SessionInfoTabId, FInsightsMajorTabConfig::Unavailable())
92 Вызывает UnrealInsightsModule.RegisterMajorTabConfig(FInsightsManagerTabs::LoadingProfilerTabId, FInsightsMajorTabConfig::Unavailable())
93 Вызывает UnrealInsightsModule.RegisterMajorTabConfig(FInsightsManagerTabs::NetworkingProfilerTabId, FInsightsMajorTabConfig::Unavailable())
95 Вызывает UnrealInsightsModule.SetUnrealInsightsLayoutIni(GEditorLayoutIni)
97 Вызывает UnrealInsightsModule.OnMajorTabCreated().AddLambda([this](const FName& InMajorTabId, TSharedPtr<FTabManager> InTabManager) { if (bStartAnalysisOnInsightsWindowCreated && InMajorTabId != FInsightsManagerTabs::MemoryProfilerTabId) { StartTraceAnalysis(); } })
106 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this] { IConsoleVariable* CVarEnableUEFNMode = IConsoleManager::Get().FindConsoleVariable(TEXT("Insights.EnableUEFNMode")); if (CVarEnableUEFNMode && CVarEnableUEFNMode->GetBool() == false) { LLM_SCOPE_BYNAME(TEXT("Insights/InsightsEditor")); IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); if (!UnrealInsightsModule.GetStoreClient()) { UE_LOGF(LogCore, Display, "InsightsEditor module auto-connecting to local trace server..."); UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1")); UnrealInsightsModule.CreateSessionViewer(false); } } })
```

<a id="sym-826527"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartupModule::__anon6cc0f8a00102

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 98 · function

```
UE::InsightsEditor::FInsightsEditorModule::StartupModule::__anon6cc0f8a00102(const FName& InMajorTabId, TSharedPtr<FTabManager> InTabManager)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Если (bStartAnalysisOnInsightsWindowCreated && InMajorTabId != FInsightsManagerTabs::MemoryProfilerTabId)
101   Вызывает StartTraceAnalysis()
```

<a id="sym-826528"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartupModule::__anon6cc0f8a00202

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 107 · function

```
UE::InsightsEditor::FInsightsEditorModule::StartupModule::__anon6cc0f8a00202
```

Лямбда AST · строки 107–120

```
106 Захват лямбды — [this]
108 Объявляет — IConsoleVariable* CVarEnableUEFNMode = IConsoleManager::Get().FindConsoleVariable(TEXT("Insights.EnableUEFNMode"));
109 Если (CVarEnableUEFNMode && CVarEnableUEFNMode->GetBool() == false)
111   Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/InsightsEditor"))
112   Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
113   Если (!UnrealInsightsModule.GetStoreClient())
115     Вызывает UE_LOGF(LogCore, Display, "InsightsEditor module auto-connecting to local trace server...")
116     Вызывает UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1"))
117     Вызывает UnrealInsightsModule.CreateSessionViewer(false)
```

<a id="sym-826529"></a>

## UE::InsightsEditor::FInsightsEditorModule::ShutdownModule

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 123 · function

```
void UE::InsightsEditor::FInsightsEditorModule::ShutdownModule()
```

AST · строки 123–126

```
125 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/InsightsEditor"))
```

<a id="sym-826530"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartTraceAnalysis

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.cpp, строка 128 · function

```
void UE::InsightsEditor::FInsightsEditorModule::StartTraceAnalysis()
```

AST · строки 128–137

```
130 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/InsightsEditor"))
132 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
133 Если (!UnrealInsightsModule.GetAnalysisSession().IsValid())
135   Вызывает UnrealInsightsModule.StartAnalysisForLastLiveSession()
```

<a id="sym-826531"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartupModule

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.h, строка 17 · prototype

```
void UE::InsightsEditor::FInsightsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826526)

Комментарий исходника

```
~ Begin IInsightsEditorModule Interface
```

<a id="sym-826532"></a>

## UE::InsightsEditor::FInsightsEditorModule::ShutdownModule

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.h, строка 18 · prototype

```
void UE::InsightsEditor::FInsightsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826529)

<a id="sym-826533"></a>

## UE::InsightsEditor::FInsightsEditorModule::SetStartAnalysisOnInsightsWindowCreated

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.h, строка 19 · function

```
void UE::InsightsEditor::FInsightsEditorModule::SetStartAnalysisOnInsightsWindowCreated(bool InValue)
```

Выполняет присваивание bStartAnalysisOnInsightsWindowCreated из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в bStartAnalysisOnInsightsWindowCreated значение InValue
```

<a id="sym-826534"></a>

## UE::InsightsEditor::FInsightsEditorModule::StartTraceAnalysis

Plugins/TraceUtilities/Source/InsightsEditor/Private/InsightsEditorModule.h, строка 23 · prototype

```
void UE::InsightsEditor::FInsightsEditorModule::StartTraceAnalysis()
```

[Разбор связанной реализации](symbols-0827.md#sym-826530)

<a id="sym-826535"></a>

## UE::InsightsEditor::IInsightsEditorModule::Get

Plugins/TraceUtilities/Source/InsightsEditor/Public/IInsightsEditorModule.h, строка 20 · function

```
IInsightsEditorModule & UE::InsightsEditor::IInsightsEditorModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FName ModuleName = "InsightsEditor";
23 Возвращает FModuleManager::LoadModuleChecked<IInsightsEditorModule>(ModuleName)
```

<a id="sym-826536"></a>

## UE::InsightsEditor::IInsightsEditorModule::IsAvailable

Plugins/TraceUtilities/Source/InsightsEditor/Public/IInsightsEditorModule.h, строка 31 · function

```
bool UE::InsightsEditor::IInsightsEditorModule::IsAvailable()
```

AST · строки 31–35

```
33 Объявляет — static const FName ModuleName = "InsightsEditor";
34 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-826537"></a>

## UE::InsightsEditor::IInsightsEditorModule::SetStartAnalysisOnInsightsWindowCreated

Plugins/TraceUtilities/Source/InsightsEditor/Public/IInsightsEditorModule.h, строка 37 · prototype

```
void UE::InsightsEditor::IInsightsEditorModule::SetStartAnalysisOnInsightsWindowCreated(bool InValue)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-826538"></a>

## IMPLEMENT_MODULE

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FDefaultModuleImpl,TraceUtilities)
```

Границы Ctags · строки 11–17

```
15 Объявляет — FString ChannelString = FString::Join(Channels, TEXT(","));
16 Возвращает FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::File ,*FileName, *ChannelString)
```

<a id="sym-826539"></a>

## UTraceUtilLibrary::StartTraceSendTo

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 19 · function

```
bool UTraceUtilLibrary::StartTraceSendTo(const FString & Target,const TArray<FString> & Channels)
```

AST · строки 19–23

```
21 Объявляет — FString ChannelString = FString::Join(Channels, TEXT(","));
22 Возвращает FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network ,*Target, *ChannelString)
```

<a id="sym-826540"></a>

## UTraceUtilLibrary::StopTracing

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 25 · function

```
bool UTraceUtilLibrary::StopTracing()
```

Возвращает результат FTraceAuxiliary::Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FTraceAuxiliary::Stop()
```

<a id="sym-826541"></a>

## UTraceUtilLibrary::PauseTracing

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 30 · function

```
bool UTraceUtilLibrary::PauseTracing()
```

Возвращает результат FTraceAuxiliary::Pause без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FTraceAuxiliary::Pause()
```

<a id="sym-826542"></a>

## UTraceUtilLibrary::ResumeTracing

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 35 · function

```
bool UTraceUtilLibrary::ResumeTracing()
```

Возвращает результат FTraceAuxiliary::Resume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FTraceAuxiliary::Resume()
```

<a id="sym-826543"></a>

## UTraceUtilLibrary::IsTracing

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 40 · function

```
bool UTraceUtilLibrary::IsTracing()
```

Возвращает результат FTraceAuxiliary::IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FTraceAuxiliary::IsConnected()
```

<a id="sym-826544"></a>

## UTraceUtilLibrary::ToggleChannel

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 45 · function

```
bool UTraceUtilLibrary::ToggleChannel(const FString & ChannelName,bool enabled)
```

Возвращает результат UE::Trace::ToggleChannel с аргументами *ChannelName, enabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UE::Trace::ToggleChannel(*ChannelName, enabled)
```

<a id="sym-826545"></a>

## UTraceUtilLibrary::IsChannelEnabled

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 50 · function

```
bool UTraceUtilLibrary::IsChannelEnabled(const FString & ChannelName)
```

Возвращает результат UE::Trace::IsChannel с аргументами *ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UE::Trace::IsChannel(*ChannelName)
```

<a id="sym-826546"></a>

## UTraceUtilLibrary::GetEnabledChannels

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 55 · function

```
TArray<FString> UTraceUtilLibrary::GetEnabledChannels()
```

AST · строки 55–63

```
57 Объявляет — TStringBuilder<256> StringBuilder;
58 Вызывает FTraceAuxiliary::GetActiveChannelsString(StringBuilder)
59 Объявляет — TArray<FString> Out;
60 Объявляет — FString ChannelsString(StringBuilder.ToView());
61 Вызывает ChannelsString.ParseIntoArray(Out, TEXT(","))
62 Возвращает Out
```

<a id="sym-826547"></a>

## UTraceUtilLibrary::GetAllChannels

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 65 · function

```
TArray<FString> UTraceUtilLibrary::GetAllChannels()
```

AST · строки 65–75

```
67 Объявляет — TArray<FString> Channels;
69 Вызывает UE::Trace::EnumerateChannels([](const ANSICHAR* Name, bool IsEnabled, void* Channels) { static_cast<TArray<FString>*>(Channels)->Add(ANSI_TO_TCHAR(Name)); }, &Channels)
74 Возвращает Channels
```

<a id="sym-826548"></a>

## UTraceUtilLibrary::GetAllChannels::__anon14d67b670102

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 70 · function

```
UTraceUtilLibrary::GetAllChannels::__anon14d67b670102(const ANSICHAR* Name, bool IsEnabled, void* Channels)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает static_cast<TArray<FString>*>(Channels)->Add(ANSI_TO_TCHAR(Name))
```

<a id="sym-826549"></a>

## UTraceUtilLibrary::TraceBookmark

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 77 · function

```
void UTraceUtilLibrary::TraceBookmark(const FString & Name)
```

AST · строки 77–80

```
79 Вызывает TRACE_BOOKMARK(TEXT("%s"), *Name)
```

<a id="sym-826550"></a>

## UTraceUtilLibrary::TraceMarkRegionStart

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 82 · function

```
void UTraceUtilLibrary::TraceMarkRegionStart(const FString & Name)
```

Передаёт управление TRACE_BEGIN_REGION с аргументами *Name. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает TRACE_BEGIN_REGION(*Name)
```

<a id="sym-826551"></a>

## UTraceUtilLibrary::TraceMarkRegionEnd

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 87 · function

```
void UTraceUtilLibrary::TraceMarkRegionEnd(const FString & Name)
```

Передаёт управление TRACE_END_REGION с аргументами *Name. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает TRACE_END_REGION(*Name)
```

<a id="sym-826552"></a>

## UTraceUtilLibrary::TraceScreenshot

Plugins/TraceUtilities/Source/TraceUtilities/Private/TraceUtilLibrary.cpp, строка 92 · function

```
void UTraceUtilLibrary::TraceScreenshot(const FString & Name,bool bShowUI)
```

AST · строки 92–97

```
94 Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
95   Вызывает FTraceScreenshot::RequestScreenshot(Name, bShowUI)
```

<a id="sym-826553"></a>

## UTraceUtilLibrary::StartTraceToFile

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 17 · prototype

```
UE_API bool UTraceUtilLibrary::StartTraceToFile(const FString & FileName,const TArray<FString> & Channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-826554"></a>

## UTraceUtilLibrary::StartTraceSendTo

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 20 · prototype

```
UE_API bool UTraceUtilLibrary::StartTraceSendTo(const FString & Target,const TArray<FString> & Channels)
```

[Разбор связанной реализации](symbols-0827.md#sym-826539)

<a id="sym-826555"></a>

## UTraceUtilLibrary::StopTracing

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 23 · prototype

```
UE_API bool UTraceUtilLibrary::StopTracing()
```

[Разбор связанной реализации](symbols-0827.md#sym-826540)

<a id="sym-826556"></a>

## UTraceUtilLibrary::PauseTracing

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 26 · prototype

```
UE_API bool UTraceUtilLibrary::PauseTracing()
```

[Разбор связанной реализации](symbols-0827.md#sym-826541)

<a id="sym-826557"></a>

## UTraceUtilLibrary::ResumeTracing

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 29 · prototype

```
UE_API bool UTraceUtilLibrary::ResumeTracing()
```

[Разбор связанной реализации](symbols-0827.md#sym-826542)

<a id="sym-826558"></a>

## UTraceUtilLibrary::IsTracing

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 32 · prototype

```
UE_API bool UTraceUtilLibrary::IsTracing()
```

[Разбор связанной реализации](symbols-0827.md#sym-826543)

<a id="sym-826559"></a>

## UTraceUtilLibrary::ToggleChannel

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 35 · prototype

```
UE_API bool UTraceUtilLibrary::ToggleChannel(const FString & ChannelName,bool enabled)
```

[Разбор связанной реализации](symbols-0827.md#sym-826544)

<a id="sym-826560"></a>

## UTraceUtilLibrary::IsChannelEnabled

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 38 · prototype

```
UE_API bool UTraceUtilLibrary::IsChannelEnabled(const FString & ChannelName)
```

[Разбор связанной реализации](symbols-0827.md#sym-826545)

<a id="sym-826561"></a>

## UTraceUtilLibrary::GetEnabledChannels

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 41 · prototype

```
UE_API TArray<FString> UTraceUtilLibrary::GetEnabledChannels()
```

[Разбор связанной реализации](symbols-0827.md#sym-826546)

<a id="sym-826562"></a>

## UTraceUtilLibrary::GetAllChannels

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 44 · prototype

```
UE_API TArray<FString> UTraceUtilLibrary::GetAllChannels()
```

[Разбор связанной реализации](symbols-0827.md#sym-826547)

<a id="sym-826563"></a>

## UTraceUtilLibrary::TraceBookmark

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 50 · prototype

```
UE_API void UTraceUtilLibrary::TraceBookmark(const FString & Name)
```

[Разбор связанной реализации](symbols-0827.md#sym-826549)

Комментарий исходника

```
Traces a bookmark with specified name.
```

<a id="sym-826564"></a>

## UTraceUtilLibrary::TraceMarkRegionStart

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 56 · prototype

```
UE_API void UTraceUtilLibrary::TraceMarkRegionStart(const FString & Name)
```

[Разбор связанной реализации](symbols-0827.md#sym-826550)

Комментарий исходника

```
Traces a begin event for a region with specified name.
```

<a id="sym-826565"></a>

## UTraceUtilLibrary::TraceMarkRegionEnd

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 62 · prototype

```
UE_API void UTraceUtilLibrary::TraceMarkRegionEnd(const FString & Name)
```

[Разбор связанной реализации](symbols-0827.md#sym-826551)

Комментарий исходника

```
Traces an end event for a region with specified name.
```

<a id="sym-826566"></a>

## UTraceUtilLibrary::TraceScreenshot

Plugins/TraceUtilities/Source/TraceUtilities/Public/TraceUtilLibrary.h, строка 68 · prototype

```
UE_API void UTraceUtilLibrary::TraceScreenshot(const FString & Name,bool bShowUI)
```

[Разбор связанной реализации](symbols-0827.md#sym-826552)

Комментарий исходника

```
Triggers an Unreal Insights screenshot
```

<a id="sym-826567"></a>

## DEFINE_LOG_CATEGORY

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogUbaController)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-826568"></a>

## UbaControllerModule::MakeAndGetDebugInfoPath

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 29 · function

```
FString UbaControllerModule::MakeAndGetDebugInfoPath()
```

AST · строки 29–48

```
32 Объявляет — FString BaseDebugInfoPath = FPaths::ProjectSavedDir();
33 Если (GIsBuildMachine)
35   Записывает в BaseDebugInfoPath значение FPaths::Combine(*FPaths::EngineDir(), TEXT("Programs"), TEXT("AutomationTool"), TEXT("Saved"), TEXT("Logs"))
38 Объявляет — FString AbsoluteDebugInfoDirectory = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(BaseDebugInfoPath / TEXT("UbaController")));
39 Вызывает FPaths::NormalizeDirectoryName(AbsoluteDebugInfoDirectory)
42 Если (!IFileManager::Get().DirectoryExists(*AbsoluteDebugInfoDirectory))
44   Вызывает IFileManager::Get().MakeDirectory(*AbsoluteDebugInfoDirectory, true)
47 Возвращает AbsoluteDebugInfoDirectory
```

<a id="sym-826569"></a>

## UbaControllerModule::GetTempDir

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 50 · function

```
const FString UbaControllerModule::GetTempDir()
```

AST · строки 50–56

```
52 Объявляет — static FString HordeSharedDir = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_SHARED_DIR"));
53 Если (HordeSharedDir.IsEmpty())
54   Записывает в HordeSharedDir значение FPlatformProcess::UserTempDir()
55 Возвращает HordeSharedDir
```

<a id="sym-826570"></a>

## FUbaControllerModule::FUbaControllerModule

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 60 · function

```
FUbaControllerModule::FUbaControllerModule()
```

AST · строки 60–69

```
61 Инициализирует — : bSupported(false) , bModuleInitialized(false) , bControllerInitialized(false) , RootWorkingDirectory(FPaths::Combine(*UbaControllerModule::GetTempDir(), TEXT("UbaControllerWorkingDir"))) , WorkingDirectory(FPaths::Combine(RootWorkingDirectory, FGuid::NewGuid().ToString(EGuidFormats::Digits))) , NextFileID(0) , NextTaskID(0)
68 Пустое тело функции.
```

<a id="sym-826571"></a>

## FUbaControllerModule::GetTempDir

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 71 · function

```
FString FUbaControllerModule::GetTempDir()
```

Возвращает результат UbaControllerModule::GetTempDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UbaControllerModule::GetTempDir()
```

<a id="sym-826572"></a>

## FUbaControllerModule::~FUbaControllerModule

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 76 · function

```
FUbaControllerModule::~FUbaControllerModule()
```

AST · строки 76–80

```
78 Вызывает StopAndWaitForDispatcherThread()
79 Вызывает CleanWorkingDirectory()
```

<a id="sym-826573"></a>

## IsUbaControllerEnabled

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 82 · function

```
bool IsUbaControllerEnabled()
```

AST · строки 82–100

```
84 Если (FParse::Param(FCommandLine::Get(), TEXT("NoUbaController")) || // Compatibility to old terminology FParse::Param(FCommandLine::Get(), TEXT("NoUbaShaderCompile")) || // Same terminology as other shader controllers FParse::Param(FCommandLine::Get(), TEXT("NoShaderWorker")))
88   Возвращает false
92 Если (FParse::Param(FCommandLine::Get(), TEXT("UBA")) || FParse::Param(FCommandLine::Get(), TEXT("UBAEnableHorde")))
95   Возвращает true
99 Возвращает FUbaHordeConfig::Get().bIsProviderEnabled
```

<a id="sym-826574"></a>

## FUbaControllerModule::IsSupported

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 102 · function

```
bool FUbaControllerModule::IsSupported()
```

AST · строки 102–113

```
104 Если (bControllerInitialized)
106   Возвращает bSupported
109 Объявляет — const bool bEnabled = IsUbaControllerEnabled();
111 Записывает в bSupported значение FPlatformProcess::SupportsMultithreading() && bEnabled
112 Возвращает bSupported
```

<a id="sym-826575"></a>

## FUbaControllerModule::CleanWorkingDirectory

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 115 · function

```
void FUbaControllerModule::CleanWorkingDirectory() const
```

AST · строки 115–131

```
117 Если (UE::GetMultiprocessId() != 0)
119   Завершает вызов без значения
122 Объявляет — IFileManager& FileManager = IFileManager::Get();
124 Если (!RootWorkingDirectory.IsEmpty())
126   Если (!FileManager.DeleteDirectory(*RootWorkingDirectory, false, true))
128     Вызывает UE_LOGF(LogUbaController, Log, "%ls => Failed to delete current working Directory => %ls", ANSI_TO_TCHAR(__FUNCTION__), *RootWorkingDirectory)
```

<a id="sym-826576"></a>

## GetUbaBinariesPath

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 133 · function

```
FString GetUbaBinariesPath()
```

AST · строки 133–149

```
135 Ветка препроцессора — #if PLATFORM_WINDOWS
136   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
137     Объявляет — const TCHAR* BinariesArch = TEXT("arm64");
138     Ветка препроцессора — #else
139       Объявляет — const TCHAR* BinariesArch = TEXT("x64");
141   Возвращает FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), TEXT("Win64"), TEXT("UnrealBuildAccelerator"), BinariesArch)
142   Ветка препроцессора — #elif PLATFORM_MAC
143     Возвращает FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), TEXT("Mac"), TEXT("UnrealBuildAccelerator"))
144     Ветка препроцессора — #elif PLATFORM_LINUX
145       Возвращает FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), TEXT("Linux"), TEXT("UnrealBuildAccelerator"))
146       Ветка препроцессора — #else
147         Операция — #error Unsupported platform to compile UbaController plugin. Only Win64, Mac, and Linux are supported!
```

<a id="sym-826577"></a>

## FUbaControllerModule::LoadDependencies

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 151 · function

```
void FUbaControllerModule::LoadDependencies()
```

AST · строки 151–160

```
153 Объявляет — const FString UbaBinariesPath = GetUbaBinariesPath();
154 Вызывает FPlatformProcess::AddDllDirectory(*UbaBinariesPath)
155 Ветка препроцессора — #if PLATFORM_WINDOWS
156   Вызывает FPlatformProcess::GetDllHandle(*(FPaths::Combine(UbaBinariesPath, "UbaHost.dll")))
157   Ветка препроцессора — #elif PLATFORM_LINUX
158     Вызывает FPlatformProcess::GetDllHandle(*(FPaths::Combine(UbaBinariesPath, "libUbaHost.so")))
```

<a id="sym-826578"></a>

## FUbaControllerModule::StartupModule

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 162 · function

```
void FUbaControllerModule::StartupModule()
```

AST · строки 162–179

```
164 Вызывает check(!bModuleInitialized)
166 Вызывает LoadDependencies()
168 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureType(), this)
170 Записывает в bModuleInitialized значение true
172 Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([&]() { if (bControllerInitialized) { StopAndWaitForDispatcherThread(); } })
```

<a id="sym-826579"></a>

## FUbaControllerModule::StartupModule::__anon48e9abde0102

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 173 · function

```
FUbaControllerModule::StartupModule::__anon48e9abde0102()
```

Лямбда AST · строки 173–178

```
172 Захват лямбды — [&]
174 Если (bControllerInitialized)
176   Вызывает StopAndWaitForDispatcherThread()
```

<a id="sym-826580"></a>

## FUbaControllerModule::ShutdownModule

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 181 · function

```
void FUbaControllerModule::ShutdownModule()
```

AST · строки 181–206

```
183 Вызывает check(bModuleInitialized)
185 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureType(), this)
187 Если (bControllerInitialized)
190   Вызывает StopAndWaitForDispatcherThread()
192   Объявляет — FDistributedBuildTask* Task;
193   Цикл с условием — while (PendingRequestedCompilationTasks.Dequeue(Task))
195     Вызывает Task->Cancel()
196     Операция — delete Task
199   Вызывает PendingRequestedCompilationTasks.Empty()
200   Записывает в PendingRequestedCompilationCount значение 0
203 Вызывает CleanWorkingDirectory()
204 Записывает в bModuleInitialized значение false
205 Записывает в bControllerInitialized значение false
```

<a id="sym-826581"></a>

## FUbaControllerModule::InitializeController

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 208 · function

```
void FUbaControllerModule::InitializeController()
```

AST · строки 208–241

```
210 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUbaControllerModule::InitializeController)
213 Если (ensureAlwaysMsgf(!bControllerInitialized, TEXT("Multiple initialization of UBA controller!")))
215   Вызывает CleanWorkingDirectory()
217   Если (IsSupported())
219     Вызывает IFileManager::Get().MakeDirectory(*WorkingDirectory, true)
222     Цикл — for (int32 FolderIndex = 0; FolderIndex < UbaControllerModule::SubFolderCount; ++FolderIndex)
224       Вызывает IFileManager::Get().MakeDirectory(*FPaths::Combine(WorkingDirectory, FString::FromInt(FolderIndex)))
227     Если (UbaControllerModule::bDumpTraceFiles)
229       Записывает в DebugInfoPath значение UbaControllerModule::MakeAndGetDebugInfoPath()
233     Вызывает FModuleManager::LoadModuleChecked<FHttpModule>("HTTP")
234     Вызывает FModuleManager::LoadModuleChecked<FHttpModule>("Sockets")
236     Вызывает StartDispatcherThread()
239   Записывает в bControllerInitialized значение true
```

<a id="sym-826582"></a>

## FUbaControllerModule::SupportsLocalWorkers

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 243 · function

```
bool FUbaControllerModule::SupportsLocalWorkers()
```

AST · строки 243–248

```
246 Объявляет — const int32 MaxLocalCores = FUbaHordeConfig::Get().MaxParallelActions;
247 Возвращает MaxLocalCores > 0 || MaxLocalCores == -1
```

<a id="sym-826583"></a>

## FUbaControllerModule::CreateUniqueFilePath

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 250 · function

```
FString FUbaControllerModule::CreateUniqueFilePath()
```

AST · строки 250–256

```
252 Вызывает check(bSupported)
253 Объявляет — const int32 FileID = NextFileID++;
254 Объявляет — const int32 FolderID = FileID % UbaControllerModule::SubFolderCount;
255 Возвращает FPaths::Combine(WorkingDirectory, FString::FromInt(FolderID), FString::Printf(TEXT("%d.uba"), FileID))
```

<a id="sym-826584"></a>

## FUbaControllerModule::SupportsVirtualFiles

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 258 · function

```
bool FUbaControllerModule::SupportsVirtualFiles() const
```

AST · строки 258–261

```
260 Возвращает JobDispatcherThread != nullptr && JobDispatcherThread->IsUsingVirtualFiles()
```

<a id="sym-826585"></a>

## FUbaControllerModule::EnqueueTask

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 263 · function

```
TFuture<FDistributedBuildTaskResult> FUbaControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

AST · строки 263–279

```
265 Вызывает check(bSupported)
267 Объявляет — TPromise<FDistributedBuildTaskResult> Promise;
268 Объявляет — TFuture<FDistributedBuildTaskResult> Future = Promise.GetFuture();
271 Объявляет — FDistributedBuildTask* Task = new FDistributedBuildTask(NextTaskID++, CommandData, MoveTemp(Promise));
273 Вызывает PendingRequestedCompilationTasks.Enqueue(Task)
274 Операция — PendingRequestedCompilationCount++
275 Вызывает ProcessorWakeEvent->Trigger()
278 Возвращает MoveTemp(Future)
```

<a id="sym-826586"></a>

## FUbaControllerModule::PollStats

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 281 · function

```
bool FUbaControllerModule::PollStats(FDistributedBuildStats & OutStats)
```

AST · строки 281–284

```
283 Возвращает JobDispatcherThread != nullptr && JobDispatcherThread->PollStats(OutStats)
```

<a id="sym-826587"></a>

## FUbaControllerModule::Get

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 286 · function

```
FUbaControllerModule & FUbaControllerModule::Get()
```

Границы Ctags · строки 286–289

```
288 Возвращает FModuleManager::LoadModuleChecked<FUbaControllerModule>(TEXT("UbaController"))
```

<a id="sym-826588"></a>

## FUbaControllerModule::StartDispatcherThread

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 291 · function

```
void FUbaControllerModule::StartDispatcherThread()
```

AST · строки 291–296

```
293 Вызывает checkf(JobDispatcherThread == nullptr, TEXT("UBA job dispatcher thread was not previoulsy shut down before starting it again"))
294 Записывает в JobDispatcherThread значение MakeUnique<FUbaJobProcessor>(*this)
295 Вызывает JobDispatcherThread->StartThread()
```

<a id="sym-826589"></a>

## FUbaControllerModule::StopAndWaitForDispatcherThread

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 298 · function

```
void FUbaControllerModule::StopAndWaitForDispatcherThread()
```

AST · строки 298–308

```
300 Если (JobDispatcherThread)
302   Вызывает JobDispatcherThread->Stop()
303   Вызывает ProcessorWakeEvent->Trigger()
305   Вызывает FPlatformProcess::ConditionalSleep([&]() { return !JobDispatcherThread || JobDispatcherThread->IsWorkDone(); }, 0.1f)
306   Записывает в JobDispatcherThread значение nullptr
```

<a id="sym-826590"></a>

## FUbaControllerModule::StopAndWaitForDispatcherThread::__anon48e9abde0202

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 305 · function

```
FUbaControllerModule::StopAndWaitForDispatcherThread::__anon48e9abde0202()
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [&]
305 Возвращает !JobDispatcherThread || JobDispatcherThread->IsWorkDone()
```

<a id="sym-826591"></a>

## IMPLEMENT_MODULE

Plugins/UbaController/Source/Private/UbaControllerModule.cpp, строка 310 · prototype

```
IMPLEMENT_MODULE(FUbaControllerModule,UbaController)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-826592"></a>

## UbaJobProcessorOptions::ReplaceEnvironmentVariablesInPath

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 112 · function

```
FString UbaJobProcessorOptions::ReplaceEnvironmentVariablesInPath(const FString & ExtraFilePartialPath)
```

AST · строки 112–147

```
114 Объявляет — FString ParsedPath;
118 Если (ExtraFilePartialPath.Contains(TEXT("%")))
120   Объявляет — TArray<FString> PathSections;
121   Вызывает ExtraFilePartialPath.ParseIntoArray(PathSections, TEXT("/"))
123   Перебор — for (FString& Section : PathSections)
125     Если (Section.Contains(TEXT("%")))
127       Вызывает Section.RemoveFromStart(TEXT("%"))
128       Вызывает Section.RemoveFromEnd(TEXT("%"))
129       Записывает в Section значение FPlatformMisc::GetEnvironmentVariable(*Section)
133   Перебор — for (FString& Section : PathSections)
135     Обновляет ParsedPath операцией /= с Section
138   Вызывает FPaths::NormalizeDirectoryName(ParsedPath)
141 Если (ParsedPath.IsEmpty())
143   Записывает в ParsedPath значение ExtraFilePartialPath
146 Возвращает ParsedPath
```

<a id="sym-826593"></a>

## __anon36a805af0102

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 158 · function

```
__anon36a805af0102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-826593)

<a id="sym-826594"></a>

## __anon36a805af0202

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 158 · function

```
__anon36a805af0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-826594)

<a id="sym-826595"></a>

## __anon36a805af0302

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 159 · function

```
__anon36a805af0302(uba::LogEntryType type, const uba::tchar* str, uba::u32 )
```

Лямбда AST · строки 159–181

```
158 Захват лямбды — []
160 Выбор ветви — switch (type)
162   Ветка uba::LogEntryType_Error
163     Вызывает UE_LOGF(LogUbaController, Error, "%ls", UBASTRING_TO_TCHAR(str))
164     Выходит из ближайшего цикла или switch — break;
165   Ветка uba::LogEntryType_Warning
166     Вызывает UE_LOGF(LogUbaController, Warning, "%ls", UBASTRING_TO_TCHAR(str))
167     Выходит из ближайшего цикла или switch — break;
168   Ветка uba::LogEntryType_Info
169     Если (UbaJobProcessorOptions::UbaLogVerbosity >= UbaJobProcessorOptions::UbaLogVerbosity_High)
171       Вызывает UE_LOGF(LogUbaController, Display, "%ls", UBASTRING_TO_TCHAR(str))
173     Выходит из ближайшего цикла или switch — break;
174   Ветка default
175     Если (UbaJobProcessorOptions::UbaLogVerbosity >= UbaJobProcessorOptions::UbaLogVerbosity_Max)
177       Вызывает UE_LOGF(LogUbaController, Display, "%ls", UBASTRING_TO_TCHAR(str))
179     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-826596"></a>

## FUbaJobProcessor::FUbaJobProcessor

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 150 · function

```
FUbaJobProcessor::FUbaJobProcessor(FUbaControllerModule & InControllerModule)
```

AST · строки 150–189

```
151 Инициализирует — : Thread(nullptr), ControllerModule(InControllerModule), bForceStop(false), LastTimeCheckedForTasks(0), bIsWorkDone(false), LogWriter([]() {}, []() {}, [](uba::LogEntryType type, const uba::tchar* str, uba::u32 /*strlen*/) { switch (type) { case uba::LogEntryType_Error: UE_LOGF(LogUbaController, Error, "%ls", UBASTRING_TO_TCHAR(str)); break; case uba::LogEntryType_Warning: UE_LOGF(LogUbaController, Warning, "%ls", UBASTRING_TO_TCHAR(str)); break; case uba::LogEntryType_Info: if (UbaJobProcessorOptions::UbaLogVerbosity >= UbaJobProcessorOptions::UbaLogVerbosity_High) { UE_LOGF(LogUbaController, Display, "%ls", UBASTRING_TO_TCHAR(str)); } break; default: if (UbaJobProcessorOptions::UbaLogVerbosity >= UbaJobProcessorOptions::UbaLogVerbosity_Max) { UE_LOGF(LogUbaController, Display, "%ls", UBASTRING_TO_TCHAR(str)); } break; } })
183 Вызывает Uba_SetCustomAssertHandler([](const uba::tchar* text) { checkf(false, TEXT("%s"), UBASTRING_TO_TCHAR(text)); })
188 Вызывает UpdateMaxLocalParallelJobs()
```

<a id="sym-826597"></a>

## FUbaJobProcessor::FUbaJobProcessor::__anon36a805af0402

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 184 · function

```
FUbaJobProcessor::FUbaJobProcessor::__anon36a805af0402(const uba::tchar* text)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — []
185 Вызывает checkf(false, TEXT("%s"), UBASTRING_TO_TCHAR(text))
```

<a id="sym-826598"></a>

## FUbaJobProcessor::~FUbaJobProcessor

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 191 · function

```
FUbaJobProcessor::~FUbaJobProcessor()
```

AST · строки 191–194

```
193 Операция — delete Thread
```

<a id="sym-826599"></a>

## FUbaJobProcessor::UpdateMaxLocalParallelJobs

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 196 · function

```
void FUbaJobProcessor::UpdateMaxLocalParallelJobs()
```

AST · строки 196–211

```
199 Записывает в MaxLocalParallelJobs значение FUbaHordeConfig::Get().MaxParallelActions
200 Если (MaxLocalParallelJobs == -1)
202   Записывает в MaxLocalParallelJobs значение FPlatformMisc::NumberOfCoresIncludingHyperthreads()
206 Объявляет — const int32 MaxNumLocalWorkers = ControllerModule.GetMaxNumLocalWorkers();
207 Если (MaxNumLocalWorkers != -1)
209   Записывает в MaxLocalParallelJobs значение FMath::Min(MaxLocalParallelJobs, MaxNumLocalWorkers)
```

<a id="sym-826600"></a>

## FUbaJobProcessor::CalculateKnownInputs

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 213 · function

```
void FUbaJobProcessor::CalculateKnownInputs()
```

AST · строки 213–290

```
219 Если (KnownInputsCount)
221   Завершает вызов без значения
224 Объявляет — auto AddKnownInput = [&](const FString& file) { #if PLATFORM_WINDOWS auto& fileData = file.GetCharArray(); const uba::tchar* fileName = fileData.GetData(); size_t fileNameLen = fileData.Num(); #else FStringToUbaStringConversion conv(*file); const uba::tchar* fileName = conv.Get(); size_t fileNameLen = strlen(fileName) + 1; #endif auto num = KnownInputsBuffer.Num(); KnownInputsBuffer.SetNum(num + fileNameLen); memcpy(KnownInputsBuffer.GetData() + num, fileName, fileNameLen * sizeof(uba::tchar)); ++KnownInputsCount; };
242 Объявляет — TArray<FString> KnownFileNames;
243 Объявляет — FString BinDir = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory());
245 Ветка препроцессора — #if PLATFORM_WINDOWS
246   Вызывает AddKnownInput(*FPaths::Combine(BinDir, TEXT("ShaderCompileWorker.exe")))
247   Ветка препроцессора — #else
248     Вызывает AddKnownInput(*FPaths::Combine(BinDir, TEXT("ShaderCompileWorker")))
251 Вызывает IFileManager::Get().FindFilesRecursive(KnownFileNames, *BinDir, TEXT("ShaderCompileWorker-*.*"), true, false)
252 Перебор — for (const FString& file : KnownFileNames)
254   Если (file.EndsWith(FPlatformProcess::GetModuleExtension()))
256     Вызывает AddKnownInput(file)
261 Если (ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager())
263   Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatformManager->GetTargetPlatforms())
265     Вызывает KnownFileNames.Empty()
266     Вызывает TargetPlatform->GetShaderCompilerDependencies(KnownFileNames)
268     Перебор — for (const FString& ExtraFilePartialPath : KnownFileNames)
270       Если (!ExtraFilePartialPath.Contains(TEXT("*")))
272         Вызывает AddKnownInput(UbaJobProcessorOptions::ReplaceEnvironmentVariablesInPath(ExtraFilePartialPath))
279 Перебор — for (const FString& ConfigDir : FPaths::GetExtensionDirs(FPaths::EngineDir(), TEXT("Config")))
281   Вызывает KnownFileNames.Empty()
282   Вызывает IFileManager::Get().FindFilesRecursive(KnownFileNames, *ConfigDir, TEXT("*.ini"), true, false)
283   Перебор — for (const FString& file : KnownFileNames)
285     Вызывает AddKnownInput(file)
289 Вызывает KnownInputsBuffer.Add(0)
```

<a id="sym-826601"></a>

## FUbaJobProcessor::CalculateKnownInputs::__anon36a805af0502

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 225 · function

```
FUbaJobProcessor::CalculateKnownInputs::__anon36a805af0502(const FString& file)
```

Лямбда AST · строки 225–239

```
224 Захват лямбды — [&]
226 Ветка препроцессора — #if PLATFORM_WINDOWS
227   Объявляет — auto& fileData = file.GetCharArray();
228   Объявляет — const uba::tchar* fileName = fileData.GetData();
229   Объявляет — size_t fileNameLen = fileData.Num();
230   Ветка препроцессора — #else
231     Объявляет — FStringToUbaStringConversion conv(*file);
232     Объявляет — const uba::tchar* fileName = conv.Get();
233     Объявляет — size_t fileNameLen = strlen(fileName) + 1;
235 Объявляет — auto num = KnownInputsBuffer.Num();
236 Вызывает KnownInputsBuffer.SetNum(num + fileNameLen)
237 Вызывает memcpy(KnownInputsBuffer.GetData() + num, fileName, fileNameLen * sizeof(uba::tchar))
238 Операция — ++KnownInputsCount
```

<a id="sym-826602"></a>

## FUbaJobProcessor::RunTaskWithUba

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 292 · function

```
void FUbaJobProcessor::RunTaskWithUba(FDistributedBuildTask * Task)
```

AST с фрагментами · строки 292–453

```
294 Объявляет — FTaskCommandData& Data = Task->CommandData;
296 Объявляет — FString InputFileName = FPaths::GetCleanFilename(Data.InputFileName);
297 Объявляет — FString AppDir = FPaths::GetPath(Data.Command);
298 Объявляет — FStringToUbaStringConversion UbaInputFileNameStr(*InputFileName);
299 Объявляет — const float TimeToLive = UbaJobProcessorOptions::bAllowProcessReuse ? UbaJobProcessorOptions::ProcessIdleTime : 0.0f;
301 Объявляет — const FString Parameters = FString::Printf(TEXT("%s -TimeToLive=%.1f"), *Data.ExtraCommandArgs, TimeToLive);
303 Объявляет — uba::Config* Config = Config_Create();
304 Объявляет — uba::ConfigTable* RootTable = Config_RootTable(*Config);
305 Вызывает ConfigTable_AddValueString(*RootTable, TC("Application"), FStringToUbaStringConversion(*Data.Command).Get())
306 Вызывает ConfigTable_AddValueString(*RootTable, TC("Arguments"), FStringToUbaStringConversion(*Parameters).Get())
307 Вызывает ConfigTable_AddValueString(*RootTable, TC("Description"), UbaInputFileNameStr.Get())
308 Вызывает ConfigTable_AddValueString(*RootTable, TC("WorkingDir"), FStringToUbaStringConversion(*AppDir).Get())
309 Вызывает ConfigTable_AddValueString(*RootTable, TC("Breadcrumbs"), FStringToUbaStringConversion(*Data.Description).Get())
310 Вызывает ConfigTable_AddValueBool(*RootTable, TC("WriteOutputFilesOnFail"), true)
312 Если (UbaJobProcessorOptions::bProcessLogEnabled)
314   Вызывает ConfigTable_AddValueString(*RootTable, TC("LogFile"), UbaInputFileNameStr.Get())
317 Объявляет — uint32 SourceVirtualFileCount = 0;
318 Если (UbaJobProcessorOptions::bUseVirtualFiles)
322   Объявляет — TStringBuilder<512> OverlayFiles;
323   Операция — OverlayFiles << Data.InputFileName
326   Если (!SessionServer_CreateVirtualFile(UbaSessionServer, TCHAR_TO_UBASTRING(*Data.InputFileName), Data.InputFileData.GetData(), (uint64)Data.InputFileData.NumBytes(), true, false))
328     Вызывает UE_LOGF(LogUbaController, Warning, "SessionServer_CreateVirtualFile failed (%ls)", *Data.InputFileName)
332   Объявляет — TStringBuilder<512> SourceVirtualFileName;
333   Перебор — for (const FMemoryView& Source : Data.SourceData)
335     Вызывает SourceVirtualFileName.Reset()
336     Операция — SourceVirtualFileName << Data.InputFileName << SourceVirtualFileCount++
338     Операция — OverlayFiles << ';' << SourceVirtualFileName
340     Если (!SessionServer_CreateVirtualFile(UbaSessionServer, TCHAR_TO_UBASTRING(SourceVirtualFileName.ToString()), Source.GetData(), Source.GetSize(), true, false))
342       Вызывает UE_LOGF(LogUbaController, Warning, "SessionServer_CreateVirtualFile failed (%ls)", *SourceVirtualFileName)
346   Вызывает ConfigTable_AddValueString(*RootTable, TC("OverlayFiles"), FStringToUbaStringConversion(*OverlayFiles).Get())
348 Иначе
350   Вызывает SessionServer_RegisterNewFile(UbaSessionServer, TCHAR_TO_UBASTRING(*Data.InputFileName))
353 Перебор — for (const FString& AdditionalOutputFolder : Data.AdditionalOutputFolders)
355   Вызывает SessionServer_RegisterNewDirectory(UbaSessionServer, TCHAR_TO_UBASTRING(*AdditionalOutputFolder))
358 Операция — struct FUbaProcessData { FUbaJobProcessor* Processor; FString InputFile; FString OutputFile; FDistributedBuildTask* Task; uint32 SourceVirtualFileCount; }
367 Объявляет — auto ProcessData = new FUbaProcessData;
368 Записывает в ProcessData->Processor значение this
369 Записывает в ProcessData->InputFile значение Data.InputFileName
370 Записывает в ProcessData->OutputFile значение Data.OutputFileName
371 Записывает в ProcessData->SourceVirtualFileCount значение SourceVirtualFileCount
372 Записывает в ProcessData->Task значение Task
374 Объявляет — static auto ExitedFunc = [](void* UserData, const uba::ProcessHandle& Process) { for (uint32 LogLineIndex = 0; const uba::tchar* LogLine = ProcessHandle_GetLogLine(&Process, LogLineIndex); ++LogLineIndex) { UE_LOGF(LogUbaController, Display, "%ls", UBASTRING_TO_TCHAR(LogLine)); } if (FUbaProcessData* ProcessData = static_cast<FUbaProcessData*>(UserData)) // It can be null if custom message has already handled all of them { struct FProcessOutputData { FUbaProcessData* ProcessData; TArray<uint8> OutputFileBytes; }; FProcessOutputData OutputData{ ProcessData }; if (UbaJobProcessorOptions::bUseVirtualFiles) { SessionServer_DeleteVirtualFile(ProcessData->Processor->UbaSessionServer, TCHAR_TO_UBASTRING(*ProcessData->InputFile), false); TStringBuilder<512> SourceVirtualFileName; for (uint32 SourceIndex = 0; SourceIndex < ProcessData->SourceVirtualFileCount; ++SourceIndex) { SourceVirtualFileName.Reset(); SourceVirtualFileName << ProcessData->InputFile << SourceIndex; SessionServer_DeleteVirtualFile(ProcessData->Processor->UbaSessionServer, TCHAR_TO_UBASTRING(SourceVirtualFileName.ToString()), false); } // since we set ShouldWriteToDisk to false in the configuration, we need to manually process the output files from the job batch // the main output file never needs to be written to disk; we process the data directly in-memory. all other outputs are debug // artifacts, so those should be written out to disk if they exist in the process data auto OutputFileCallback = [](void* InUserData, const uba::tchar* OutputFileName) { FProcessOutputData* UserData = static_cast<FProcessOutputData*>(InUserData); FUbaProcessData* ProcessData = UserData->ProcessData; FString OutputFileNameStr = UBASTRING_TO_TCHAR(OutputFileName); FStringView BaseOutputFileName = FPathViews::GetCleanFilename(ProcessData->OutputFile); if (OutputFileNameStr.EndsWith(BaseOutputFileName)) { uint64 OutputFileSize = 0; SessionServer_GetOutputFileSize(ProcessData->Processor->UbaSessionServer, OutputFileSize, OutputFileName); checkf(OutputFileSize < INT_MAX, TEXT("SCW output file size too large for a 32-bit indexed TArray (%llu)"), OutputFileSize); UserData->OutputFileBytes.SetNumUninitialized(OutputFileSize); SessionServer_GetOutputFileData(ProcessData->Processor->UbaSessionServer, UserData->OutputFileBytes.GetData(), OutputFileName, true); } else { SessionServer_WriteOutputFile(ProcessData->Processor->UbaSessionServer, OutputFileName, true); } }; ProcessHandle_TraverseOutputFiles(const_cast<uba::ProcessHandle*>(&Process), OutputFileCallback, &OutputData); }
428 Операция — else { IFileManager::Get().Delete(*ProcessData->InputFile)
431 Объявляет — FStringToUbaStringConversion InputFileUba(*ProcessData->InputFile);
432 Вызывает SessionServer_RegisterDeleteFile(ProcessData->Processor->UbaSessionServer, InputFileUba.Get())
433 Вызывает StorageServer_DeleteFile(ProcessData->Processor->UbaStorageServer, InputFileUba.Get())
435 Вызывает FFileHelper::LoadFileToArray(OutputData.OutputFileBytes, *ProcessData->OutputFile)
436 Вызывает StorageServer_DeleteFile(ProcessData->Processor->UbaStorageServer, TCHAR_TO_UBASTRING(*ProcessData->OutputFile))
```

<a id="sym-826603"></a>

## FUbaJobProcessor::RunTaskWithUba::__anon36a805af0602

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 375 · function

```
FUbaJobProcessor::RunTaskWithUba::__anon36a805af0602(void* UserData, const uba::ProcessHandle& Process)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-826603)

<a id="sym-826604"></a>

## FUbaJobProcessor::RunTaskWithUba::__anon36a805af0602::__anon36a805af0702

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 407 · function

```
FUbaJobProcessor::RunTaskWithUba::__anon36a805af0602::__anon36a805af0702(void* InUserData, const uba::tchar* OutputFileName)
```

Лямбда AST · строки 407–425

```
406 Захват лямбды — []
408 Объявляет — FProcessOutputData* UserData = static_cast<FProcessOutputData*>(InUserData);
409 Объявляет — FUbaProcessData* ProcessData = UserData->ProcessData;
410 Объявляет — FString OutputFileNameStr = UBASTRING_TO_TCHAR(OutputFileName);
411 Объявляет — FStringView BaseOutputFileName = FPathViews::GetCleanFilename(ProcessData->OutputFile);
412 Если (OutputFileNameStr.EndsWith(BaseOutputFileName))
414   Объявляет — uint64 OutputFileSize = 0;
415   Вызывает SessionServer_GetOutputFileSize(ProcessData->Processor->UbaSessionServer, OutputFileSize, OutputFileName)
416   Вызывает checkf(OutputFileSize < INT_MAX, TEXT("SCW output file size too large for a 32-bit indexed TArray (%llu)"), OutputFileSize)
417   Вызывает UserData->OutputFileBytes.SetNumUninitialized(OutputFileSize)
419   Вызывает SessionServer_GetOutputFileData(ProcessData->Processor->UbaSessionServer, UserData->OutputFileBytes.GetData(), OutputFileName, true)
421 Иначе
423   Вызывает SessionServer_WriteOutputFile(ProcessData->Processor->UbaSessionServer, OutputFileName, true)
```

<a id="sym-826605"></a>

## GetUbaBinariesPath

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 455 · prototype

```
FString GetUbaBinariesPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-826606"></a>

## FUbaJobProcessor::StartUba

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 457 · function

```
void FUbaJobProcessor::StartUba()
```

AST · строки 457–567

```
459 Объявляет — static uint32 UbaSessionCounter = 0;
460 Объявляет — const uint32 ThisSession = UbaSessionCounter++;
461 Объявляет — const uint32 MultiprocessId = UE::GetMultiprocessId();
462 Объявляет — const uint32 EditorPid = FPlatformProcess::GetCurrentProcessId();
463 Объявляет — const FString TraceChannelName = (MultiprocessId == 0) ? FString(TEXT("UbaController")) : FString::Printf(TEXT("UbaController_Worker%u"), MultiprocessId);
468 Объявляет — FString TraceName = FString::Printf(TEXT("%s_%u_%u"), *TraceChannelName, EditorPid, ThisSession);
469 Вызывает UE_LOGF(LogUbaController, Display, "Starting up UBA/Horde connection for session %ls", *TraceName)
471 Вызывает checkf(UbaServer == nullptr, TEXT("FUbaJobProcessor::StartUba() was called twice before FUbaJobProcessor::ShutDownUba()"))
473 Объявляет — FString RootDir;
474 Объявляет — int32 FolderIndex = 0;
475 Цикл с условием — while (true)
477   Записывает в RootDir значение FPaths::Combine(*FUbaControllerModule::GetTempDir(), TEXT("UbaControllerStorageDir"), FString::FromInt(FolderIndex))
478   Если (Uba_GetExclusiveAccess(TCHAR_TO_UBASTRING(*RootDir)))
480     Выходит из ближайшего цикла или switch — break;
482   Операция — ++FolderIndex
484 Вызывает IFileManager::Get().MakeDirectory(*RootDir, true)
486 Если (!ControllerModule.GetDebugInfoPath().IsEmpty())
488   Записывает в TraceOutputFilename значение ControllerModule.GetDebugInfoPath() / FString::Printf(TEXT("UbaController.MultiprocessId-%u.Session-%u.uba"), MultiprocessId, ThisSession)
491 Объявляет — uba::Config* Config = Config_Create();
493 Объявляет — uba::ConfigTable* RootTable = Config_RootTable(*Config);
494 Вызывает ConfigTable_AddValueString(*RootTable, TC("RootDir"), TCHAR_TO_UBASTRING(*RootDir))
496 Объявляет — uba::ConfigTable* StorageTable = Config_AddTable(*Config, TC("Storage"));
497 Объявляет — const uint64 CasSizeMb = UbaJobProcessorOptions::bUseVirtualFiles ? 512 : 32 * 1024;
498 Вызывает ConfigTable_AddValueU64(*StorageTable, TC("CasCapacityBytes"), CasSizeMb * 1024 * 1024)
500 Объявляет — uba::ConfigTable* SessionTable = Config_AddTable(*Config, TC("Session"));
501 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("LaunchVisualizer"), UbaJobProcessorOptions::bAutoLaunchVisualizer)
502 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("AllowMemoryMaps"), UbaJobProcessorOptions::bUseVirtualFiles)
503 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("RemoteLogEnabled"), UbaJobProcessorOptions::bProcessLogEnabled)
504 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("TraceEnabled"), true)
505 Вызывает ConfigTable_AddValueString(*SessionTable, TC("TraceOutputFile"), TCHAR_TO_UBASTRING(*TraceOutputFilename))
506 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("DetailedTrace"), UbaJobProcessorOptions::bDetailedTrace)
507 Вызывает ConfigTable_AddValueString(*SessionTable, TC("TraceName"), TCHAR_TO_UBASTRING(*TraceName))
508 Если (UbaJobProcessorOptions::bUseTraceChannel)
510   Вызывает ConfigTable_AddValueString(*SessionTable, TC("TraceChannel"), TCHAR_TO_UBASTRING(*TraceChannelName))
512 Вызывает ConfigTable_AddValueBool(*SessionTable, TC("ShouldWriteToDisk"), !UbaJobProcessorOptions::bUseVirtualFiles)
516 Объявляет — uba::ConfigTable* SchedulerTable = Config_AddTable(*Config, TC("Scheduler"));
517 Вызывает ConfigTable_AddValueU32(*SchedulerTable, TC("MaxLocalProcessors"), MaxLocalParallelJobs)
518 Вызывает ConfigTable_AddValueBool(*SchedulerTable, TC("EnableProcessReuse"), UbaJobProcessorOptions::bAllowProcessReuse)
522 Записывает в UbaServer значение NetworkServer_Create(LogWriter)
523 Записывает в UbaStorageServer значение StorageServer_Create2(*UbaServer, *Config, LogWriter)
524 Записывает в UbaSessionServer значение SessionServer_Create2(*UbaStorageServer, *UbaServer, *Config, LogWriter)
525 Записывает в UbaScheduler значение Scheduler_Create2(*UbaSessionServer, *Config)
527 Вызывает Config_Destroy(Config)
531 Объявляет — uba::Config* ClientConfig = Config_Create();
532 Объявляет — uba::ConfigTable* StorageTable = Config_AddTable(*ClientConfig, TC("Storage"));
533 Вызывает ConfigTable_AddValueBool(*StorageTable, TC("ResendCas"), true)
534 Вызывает NetworkServer_SetClientsConfig(UbaServer, *ClientConfig)
535 Вызывает Config_Destroy(ClientConfig)
538 Вызывает CalculateKnownInputs()
539 Вызывает UpdateMaxLocalParallelJobs()
541 Вызывает Scheduler_Start(UbaScheduler)
543 Если (FolderIndex == 0)
545   Вызывает NetworkServer_StartListen(UbaServer, uba::DefaultPort, nullptr)
549 Если (FUbaHordeConfig::Get().bIsProviderEnabled)
551   Вызывает SessionServer_UpdateStatus(UbaSessionServer, 0, 1, TC("Horde"), uba::LogEntryType_Info, nullptr)
552   Вызывает SessionServer_UpdateStatus(UbaSessionServer, 0, 6, TC("Starting"), uba::LogEntryType_Info, nullptr)
553   Записывает в HordeAgentManager значение MakeUnique<FUbaHordeAgentManager>(ControllerModule.GetWorkingDirectory(), GetUbaBinariesPath())
555   Вызывает HordeAgentManager->SetAddClientCallback([](void* UserData, const uba::tchar* Ip, uint16 Port, const uba::tchar* Crypto16Characters) { return NetworkServer_AddClient(reinterpret_cast<uba::NetworkServer*>(UserData), Ip, Port, Crypto16Characters); }, UbaServer)
560   Вызывает HordeAgentManager->SetUpdateStatusCallback([](void* UserData, const TCHAR* Status) { SessionServer_UpdateStatus(static_cast<uba::SessionServer*>(UserData), 0, 6, TCHAR_TO_UBASTRING(Status), uba::LogEntryType_Info, nullptr); }, UbaSessionServer)
566 Вызывает UE_LOGF(LogUbaController, Display, "Created UBA storage server: RootDir=%ls", *RootDir)
```

<a id="sym-826607"></a>

## FUbaJobProcessor::StartUba::__anon36a805af0802

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 556 · function

```
FUbaJobProcessor::StartUba::__anon36a805af0802(void* UserData, const uba::tchar* Ip, uint16 Port, const uba::tchar* Crypto16Characters)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — []
557 Возвращает NetworkServer_AddClient(reinterpret_cast<uba::NetworkServer*>(UserData), Ip, Port, Crypto16Characters)
```

<a id="sym-826608"></a>

## FUbaJobProcessor::StartUba::__anon36a805af0902

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 561 · function

```
FUbaJobProcessor::StartUba::__anon36a805af0902(void* UserData, const TCHAR* Status)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — []
562 Вызывает SessionServer_UpdateStatus(static_cast<uba::SessionServer*>(UserData), 0, 6, TCHAR_TO_UBASTRING(Status), uba::LogEntryType_Info, nullptr)
```

<a id="sym-826609"></a>

## FUbaJobProcessor::ShutDownUba

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 569 · function

```
void FUbaJobProcessor::ShutDownUba()
```

AST · строки 569–591

```
571 Вызывает UE_LOGF(LogUbaController, Display, "Shutting down UBA/Horde connection")
573 Записывает в HordeAgentManager значение nullptr
575 Если (UbaSessionServer == nullptr)
577   Завершает вызов без значения
580 Вызывает NetworkServer_Stop(UbaServer)
582 Вызывает Scheduler_Destroy(UbaScheduler)
583 Вызывает SessionServer_Destroy(UbaSessionServer)
584 Вызывает StorageServer_Destroy(UbaStorageServer)
585 Вызывает NetworkServer_Destroy(UbaServer)
587 Записывает в UbaScheduler значение nullptr
588 Записывает в UbaSessionServer значение nullptr
589 Записывает в UbaStorageServer значение nullptr
590 Записывает в UbaServer значение nullptr
```

<a id="sym-826610"></a>

## FUbaJobProcessor::Run

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 593 · function

```
uint32 FUbaJobProcessor::Run()
```

AST · строки 593–712

```
595 Записывает в bIsWorkDone значение false
597 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
598 Объявляет — double LastTimeSinceHadJobs = CurrentTime;
599 Объявляет — double LastHeartBeat = CurrentTime;
600 Объявляет — double LastTraceSnapshot = CurrentTime;
602 Цикл с условием — while (!bForceStop)
604   Объявляет — const double ElapsedSeconds = (FPlatformTime::Seconds() - LastTimeSinceHadJobs);
606   Объявляет — uint32 NumUbaQueuedJobs = 0;
607   Объявляет — uint32 NumActiveLocalJobs = 0;
608   Объявляет — uint32 NumActiveRemoteJobs = 0;
609   Объявляет — uint32 NumFinishedJobs = 0;
610   Объявляет — bool bNewTasks = !ControllerModule.PendingRequestedCompilationTasks.IsEmpty();
612   Объявляет — bool bIsEmpty = !bNewTasks;
614   Объявляет — const double HeartBeatElapsedSeconds = (FPlatformTime::Seconds() - LastHeartBeat);
616   Если (UbaScheduler)
618     Вызывает Scheduler_GetStats(UbaScheduler, NumUbaQueuedJobs, NumActiveLocalJobs, NumActiveRemoteJobs, NumFinishedJobs)
619     Обновляет bIsEmpty операцией &= с Scheduler_IsEmpty(UbaScheduler)
621   Объявляет — const uint32 NumActiveJobs = NumActiveLocalJobs + NumActiveRemoteJobs;
624   Если (UbaScheduler && bIsEmpty && ElapsedSeconds > UbaJobProcessorOptions::MaxTimeWithoutTasks)
627     Вызывает ShutDownUba()
631   Если (!bIsEmpty)
633     Если (!UbaScheduler)
636       Вызывает StartUba()
639     Записывает в LastTimeSinceHadJobs значение FPlatformTime::Seconds()
642   Если (UbaScheduler)
644     Вызывает Scheduler_SetMaxLocalProcessors(UbaScheduler, MaxLocalParallelJobs)
646     Объявляет — const int32 MaxRemoteCoresToRequest = FMath::Max(0, (int32)(NumUbaQueuedJobs + NumActiveJobs + ControllerModule.PendingRequestedCompilationCount) - MaxLocalParallelJobs);
647     Если (HordeAgentManager)
649       Вызывает HordeAgentManager->SetTargetCoreCount(MaxRemoteCoresToRequest)
652     Вызывает SessionServer_SetMaxRemoteProcessCount(UbaSessionServer, MaxRemoteCoresToRequest)
655     Объявляет — const float TaskProcessTimeSliceSeconds = 3.0f;
656     Объявляет — float TaskProcessTimeStart = FPlatformTime::Seconds();
658     Если (bNewTasks)
660       Цикл с условием — while (true)
662         Объявляет — FDistributedBuildTask* Task = nullptr;
666         Если ((FPlatformTime::Seconds() > (TaskProcessTimeStart + TaskProcessTimeSliceSeconds)) || !ControllerModule.PendingRequestedCompilationTasks.Dequeue(Task) || !Task)
670           Выходит из ближайшего цикла или switch — break;
672         Операция — ControllerModule.PendingRequestedCompilationCount--
673         Вызывает RunTaskWithUba(Task)
678     Вызывает UpdateStats()
680     Если (HeartBeatElapsedSeconds > UbaJobProcessorOptions::HeartBeatInterval)
683       Вызывает UE_LOGF(LogUbaController, Display, "Task Status -- Queued: %u submitted, %u pending -- Active: %u local, %u remote -- Completed: %u", NumUbaQueuedJobs, ControllerModule.PendingRequestedCompilationCount.load(), NumActiveLocalJobs, NumActiveRemoteJobs, NumFinishedJobs)
684       Записывает в LastHeartBeat значение FPlatformTime::Seconds()
688     Если (UbaJobProcessorOptions::SaveUbaTraceSnapshotInterval > 0 && UbaSessionServer)
690       Объявляет — const int32 SnapshotIntervalElapsedSeconds = (int32)(FPlatformTime::Seconds() - LastTraceSnapshot);
691       Если (SnapshotIntervalElapsedSeconds >= UbaJobProcessorOptions::SaveUbaTraceSnapshotInterval)
693         Вызывает SaveSnapshotOfTrace()
694         Записывает в LastTraceSnapshot значение FPlatformTime::Seconds()
699   Если (ControllerModule.PendingRequestedCompilationTasks.IsEmpty())
704     Вызывает ControllerModule.ProcessorWakeEvent->Wait(UbaJobProcessorOptions::MaxTimeWithoutTasks * 1000)
708 Вызывает ShutDownUba()
710 Записывает в bIsWorkDone значение true
711 Возвращает 0
```

<a id="sym-826611"></a>

## FUbaJobProcessor::Stop

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 714 · function

```
void FUbaJobProcessor::Stop()
```

Выполняет присваивание bForceStop из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 714–717

```
716 Записывает в bForceStop значение true
```

<a id="sym-826612"></a>

## FUbaJobProcessor::IsUsingVirtualFiles

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 719 · function

```
bool FUbaJobProcessor::IsUsingVirtualFiles() const
```

AST · строки 719–722

```
721 Возвращает UbaJobProcessorOptions::bUseVirtualFiles
```

<a id="sym-826613"></a>

## FUbaJobProcessor::StartThread

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 724 · function

```
void FUbaJobProcessor::StartThread()
```

AST · строки 724–727

```
726 Записывает в Thread значение FRunnableThread::Create(this, TEXT("UbaJobProcessor"), 0, TPri_SlightlyBelowNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-826614"></a>

## FUbaJobProcessor::HandleUbaJobFinished

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 729 · function

```
void FUbaJobProcessor::HandleUbaJobFinished(FDistributedBuildTask * CompileTask,TArray<uint8> && OutputFileData,uint32 ExitCode)
```

AST · строки 729–781

```
731 Вызывает checkf(CompileTask, TEXT("Invalid FDistributedBuildTask processing finished UBA job"))
733 Объявляет — const FOutputDataValidator& CustomValidator = CompileTask->CommandData.OutputValidator;
734 Объявляет — bool bValidOutput = false;
735 Объявляет — int64 FileSize = 0;
737 Если (CustomValidator)
740   Записывает в bValidOutput значение CustomValidator(OutputFileData)
742 Иначе
745   Объявляет — constexpr uint64 VersionAndFileSizeSize = sizeof(uint32) + sizeof(uint64);
746   Если (OutputFileData.Num() > VersionAndFileSizeSize)
748     Объявляет — FMemoryReader OutputFile(OutputFileData);
749     Объявляет — int32 OutputVersion;
750     Операция — OutputFile << OutputVersion
751     Операция — OutputFile << FileSize
752     Если ((FileSize > 0) && (OutputFile.TotalSize() >= FileSize))
754       Записывает в bValidOutput значение true
759 Если (!bValidOutput)
761   Объявляет — TStringBuilder<64> ExpectedFileSizeStr;
762   Если (FileSize > 0)
764     Операция — ExpectedFileSizeStr << FileSize
766   Иначе
768     Операция — ExpectedFileSizeStr << TEXT("Unknown")
770   Вызывает UE_LOGF(LogUbaController, Display, "Output virtual file [%ls] size is not correct (task %ls, exit code %d) (Expected Size : [%ls], Actual Size : [%d]); job will retry locally", *CompileTask->CommandData.OutputFileName, *CompileTask->CommandData.Command, ExitCode, ExpectedFileSizeStr.ToString(), OutputFileData.Num())
773   Вызывает SaveSnapshotOfTrace()
777   Вызывает OutputFileData.Empty()
780 Вызывает CompileTask->Finalize(0, MoveTemp(OutputFileData))
```

<a id="sym-826615"></a>

## FUbaJobProcessor::HasJobsInFlight

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 783 · function

```
bool FUbaJobProcessor::HasJobsInFlight() const
```

AST · строки 783–791

```
785 Если (!UbaScheduler)
787   Возвращает false
790 Возвращает !Scheduler_IsEmpty(UbaScheduler)
```

<a id="sym-826616"></a>

## FUbaJobProcessor::PollStats

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 793 · function

```
bool FUbaJobProcessor::PollStats(FDistributedBuildStats & OutStats)
```

AST · строки 793–800

```
796 Объявляет — FScopeLock StatsLockGuard(&StatsLock);
797 Записывает в OutStats значение Stats
798 Записывает в Stats значение FDistributedBuildStats()
799 Возвращает true
```

<a id="sym-826617"></a>

## FUbaJobProcessor::UpdateStats

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 802 · function

```
void FUbaJobProcessor::UpdateStats()
```

AST · строки 802–812

```
804 Если (HordeAgentManager)
806   Объявляет — FScopeLock StatsLockGuard(&StatsLock);
809   Записывает в Stats.MaxRemoteAgents значение FMath::Max(Stats.MaxRemoteAgents, (uint32)HordeAgentManager->GetAgentCount())
810   Записывает в Stats.MaxActiveAgentCores значение FMath::Max(Stats.MaxActiveAgentCores, HordeAgentManager->GetActiveCoreCount())
```

<a id="sym-826618"></a>

## FUbaJobProcessor::SaveSnapshotOfTrace

Plugins/UbaController/Source/Private/UbaJobProcessor.cpp, строка 814 · function

```
void FUbaJobProcessor::SaveSnapshotOfTrace()
```

AST · строки 814–821

```
816 Если (!TraceOutputFilename.IsEmpty())
818   Вызывает UE_LOGF(LogUbaController, Display, "Saving snapshot of UBA trace: %ls", *TraceOutputFilename)
819   Вызывает SessionServer_SaveSnapshotOfTrace(UbaSessionServer)
```

<a id="sym-826619"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUbaController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-826620"></a>

## FUbaControllerModule::FUbaControllerModule

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 16 · prototype

```
FUbaControllerModule::FUbaControllerModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826570)

<a id="sym-826621"></a>

## FUbaControllerModule::Get

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 19 · prototype

```
FUbaControllerModule & FUbaControllerModule::Get()
```

[Разбор связанной реализации](symbols-0827.md#sym-826587)

<a id="sym-826622"></a>

## FUbaControllerModule::IsSupported

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 20 · prototype

```
bool FUbaControllerModule::IsSupported()
```

[Разбор связанной реализации](symbols-0827.md#sym-826574)

<a id="sym-826623"></a>

## FUbaControllerModule::GetName

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 22 · function

```
const FString FUbaControllerModule::GetName()
```

Возвращает результат FString с аргументами "UBA Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FString("UBA Controller")
```

<a id="sym-826624"></a>

## FUbaControllerModule::StartupModule

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 24 · prototype

```
void FUbaControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826578)

<a id="sym-826625"></a>

## FUbaControllerModule::ShutdownModule

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 25 · prototype

```
void FUbaControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826580)

<a id="sym-826626"></a>

## FUbaControllerModule::InitializeController

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 26 · prototype

```
void FUbaControllerModule::InitializeController()
```

[Разбор связанной реализации](symbols-0827.md#sym-826581)

<a id="sym-826627"></a>

## FUbaControllerModule::SupportsLocalWorkers

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 27 · prototype

```
bool FUbaControllerModule::SupportsLocalWorkers()
```

[Разбор связанной реализации](symbols-0827.md#sym-826582)

<a id="sym-826628"></a>

## FUbaControllerModule::CreateUniqueFilePath

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 28 · prototype

```
FString FUbaControllerModule::CreateUniqueFilePath()
```

[Разбор связанной реализации](symbols-0827.md#sym-826583)

<a id="sym-826629"></a>

## FUbaControllerModule::SupportsVirtualFiles

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 29 · prototype

```
bool FUbaControllerModule::SupportsVirtualFiles() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826584)

<a id="sym-826630"></a>

## FUbaControllerModule::EnqueueTask

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 30 · prototype

```
TFuture<FDistributedBuildTaskResult> FUbaControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

[Разбор связанной реализации](symbols-0827.md#sym-826585)

<a id="sym-826631"></a>

## FUbaControllerModule::PollStats

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 31 · prototype

```
bool FUbaControllerModule::PollStats(FDistributedBuildStats & OutStats)
```

[Разбор связанной реализации](symbols-0827.md#sym-826586)

<a id="sym-826632"></a>

## FUbaControllerModule::CleanWorkingDirectory

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 33 · prototype

```
void FUbaControllerModule::CleanWorkingDirectory() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826575)

<a id="sym-826633"></a>

## FUbaControllerModule::GetRootWorkingDirectory

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 35 · function

```
const FString & FUbaControllerModule::GetRootWorkingDirectory() const
```

Границы Ctags · строки 35–35

```
35 Возвращает RootWorkingDirectory
```

<a id="sym-826634"></a>

## FUbaControllerModule::GetWorkingDirectory

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 36 · function

```
const FString & FUbaControllerModule::GetWorkingDirectory() const
```

Границы Ctags · строки 36–36

```
36 Возвращает WorkingDirectory
```

<a id="sym-826635"></a>

## FUbaControllerModule::GetDebugInfoPath

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 37 · function

```
const FString & FUbaControllerModule::GetDebugInfoPath() const
```

Границы Ctags · строки 37–37

```
37 Возвращает DebugInfoPath
```

<a id="sym-826636"></a>

## FUbaControllerModule::SetMaxLocalWorkers

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 46 · function

```
void FUbaControllerModule::SetMaxLocalWorkers(int32 InMaxNumLocalWorkers)
```

Выполняет присваивание MaxNumLocalWorkers из InMaxNumLocalWorkers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в MaxNumLocalWorkers значение InMaxNumLocalWorkers
```

<a id="sym-826637"></a>

## FUbaControllerModule::GetMaxNumLocalWorkers

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 51 · function

```
int32 FUbaControllerModule::GetMaxNumLocalWorkers() const
```

AST · строки 51–54

```
53 Возвращает MaxNumLocalWorkers
```

<a id="sym-826638"></a>

## FUbaControllerModule::GetTempDir

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 56 · prototype

```
FString FUbaControllerModule::GetTempDir()
```

[Разбор связанной реализации](symbols-0827.md#sym-826571)

<a id="sym-826639"></a>

## FUbaControllerModule::LoadDependencies

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 59 · prototype

```
void FUbaControllerModule::LoadDependencies()
```

[Разбор связанной реализации](symbols-0827.md#sym-826577)

<a id="sym-826640"></a>

## FUbaControllerModule::StartDispatcherThread

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 61 · prototype

```
void FUbaControllerModule::StartDispatcherThread()
```

[Разбор связанной реализации](symbols-0827.md#sym-826588)

<a id="sym-826641"></a>

## FUbaControllerModule::StopAndWaitForDispatcherThread

Plugins/UbaController/Source/Public/UbaControllerModule.h, строка 62 · prototype

```
void FUbaControllerModule::StopAndWaitForDispatcherThread()
```

[Разбор связанной реализации](symbols-0827.md#sym-826589)

<a id="sym-826642"></a>

## FUbaJobProcessor::FUbaJobProcessor

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 18 · prototype

```
FUbaJobProcessor::FUbaJobProcessor(FUbaControllerModule & InControllerModule)
```

[Разбор связанной реализации](symbols-0827.md#sym-826596)

<a id="sym-826643"></a>

## FUbaJobProcessor::Run

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 23 · prototype

```
uint32 FUbaJobProcessor::Run()
```

[Разбор связанной реализации](symbols-0827.md#sym-826610)

Комментарий исходника

```
Main loop
```

<a id="sym-826644"></a>

## FUbaJobProcessor::Stop

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 26 · prototype

```
void FUbaJobProcessor::Stop()
```

[Разбор связанной реализации](symbols-0827.md#sym-826611)

Комментарий исходника

```
Aborts the main loop as soon as possible
```

<a id="sym-826645"></a>

## FUbaJobProcessor::IsUsingVirtualFiles

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 29 · prototype

```
bool FUbaJobProcessor::IsUsingVirtualFiles() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826612)

Комментарий исходника

```
Indicates whether the job processor instance is using the UBA virtual file mechanism
```

<a id="sym-826646"></a>

## FUbaJobProcessor::StartThread

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 32 · prototype

```
void FUbaJobProcessor::StartThread()
```

[Разбор связанной реализации](symbols-0827.md#sym-826613)

Комментарий исходника

```
Creates the threads and starts the main loop
```

<a id="sym-826647"></a>

## FUbaJobProcessor::HandleUbaJobFinished

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 33 · prototype

```
void FUbaJobProcessor::HandleUbaJobFinished(FDistributedBuildTask * CompileTask,TArray<uint8> && OutputFileData,uint32 ExitCode)
```

[Разбор связанной реализации](symbols-0827.md#sym-826614)

<a id="sym-826648"></a>

## FUbaJobProcessor::IsWorkDone

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 36 · function

```
bool FUbaJobProcessor::IsWorkDone() const
```

AST · строки 36–36

```
36 Возвращает bIsWorkDone
```

<a id="sym-826649"></a>

## FUbaJobProcessor::HasJobsInFlight

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 38 · prototype

```
bool FUbaJobProcessor::HasJobsInFlight() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826615)

<a id="sym-826650"></a>

## FUbaJobProcessor::PollStats

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 40 · prototype

```
bool FUbaJobProcessor::PollStats(FDistributedBuildStats & OutStats)
```

[Разбор связанной реализации](symbols-0827.md#sym-826616)

<a id="sym-826651"></a>

## FUbaJobProcessor::UpdateMaxLocalParallelJobs

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 44 · prototype

```
void FUbaJobProcessor::UpdateMaxLocalParallelJobs()
```

[Разбор связанной реализации](symbols-0827.md#sym-826599)

<a id="sym-826652"></a>

## FUbaJobProcessor::CalculateKnownInputs

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 45 · prototype

```
void FUbaJobProcessor::CalculateKnownInputs()
```

[Разбор связанной реализации](symbols-0827.md#sym-826600)

<a id="sym-826653"></a>

## FUbaJobProcessor::RunTaskWithUba

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 46 · prototype

```
void FUbaJobProcessor::RunTaskWithUba(FDistributedBuildTask * Task)
```

[Разбор связанной реализации](symbols-0827.md#sym-826602)

<a id="sym-826654"></a>

## FUbaJobProcessor::StartUba

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 48 · prototype

```
void FUbaJobProcessor::StartUba()
```

[Разбор связанной реализации](symbols-0827.md#sym-826606)

<a id="sym-826655"></a>

## FUbaJobProcessor::ShutDownUba

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 49 · prototype

```
void FUbaJobProcessor::ShutDownUba()
```

[Разбор связанной реализации](symbols-0827.md#sym-826609)

<a id="sym-826656"></a>

## FUbaJobProcessor::UpdateStats

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 51 · prototype

```
void FUbaJobProcessor::UpdateStats()
```

[Разбор связанной реализации](symbols-0827.md#sym-826617)

<a id="sym-826657"></a>

## FUbaJobProcessor::SaveSnapshotOfTrace

Plugins/UbaController/Source/Public/UbaJobProcessor.h, строка 53 · prototype

```
void FUbaJobProcessor::SaveSnapshotOfTrace()
```

[Разбор связанной реализации](symbols-0827.md#sym-826618)

<a id="sym-826658"></a>

## LuminanceSRGB

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 94 · function

```
float LuminanceSRGB(float3 InColor)
```

AST · строки 94–97

```
96 Возвращает dot(InColor, float3(0.2126390059, 0.7151686788, 0.0721923154))
```

<a id="sym-826659"></a>

## ComputeCocRadiusToBokehEdgeFactor

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 104 · function

```
float ComputeCocRadiusToBokehEdgeFactor(float PixelAngle)
```

AST · строки 104–141

```
106 Если (BokehShape == BOKEH_SHAPE_CIRCLE)
108   Возвращает 1.0
111 Объявляет — float EdgeId = floor(PixelAngle * rcp(2.0 * PI) * float(DiaphragmBladeCount));
112 Объявляет — float EdgeAngle = (EdgeId + 0.5) * (2.0 * PI) * rcp(float(DiaphragmBladeCount));
114 Объявляет — float Alpha = PixelAngle - EdgeAngle;
116 Если (BokehShape == BOKEH_SHAPE_STRAIGHT_BLADES)
118   Возвращает CocRadiusToIncircleRadius / cos(Alpha)
120 Иначе
130   Объявляет — float b = 2.0 * DiaphragmBladeCenterOffset * cos(Alpha);
131   Объявляет — float c = DiaphragmBladeCenterOffset * DiaphragmBladeCenterOffset - DiaphragmBladeRadius * DiaphragmBladeRadius;
133   Объявляет — float Delta = b * b - 4.0 * c;
139   Возвращает (-b + sqrt(Delta)) * 0.5
```

<a id="sym-826660"></a>

## ComputeBladeMask

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 148 · function

```
float ComputeBladeMask(float2 DiskPos,float EdgeSoftness)
```

AST · строки 148–198

```
150 Если (BokehShape == BOKEH_SHAPE_CIRCLE)
154   Объявляет — float Radius = length(DiskPos);
156   Если (EdgeSoftness <= 0.0)
158     Возвращает Radius <= 1.0 ? 1.0 : 0.0
161   Объявляет — float EdgeStart = 1.0 - EdgeSoftness;
162   Объявляет — float EdgeFalloff = 1.0 - saturate((Radius - EdgeStart) / max(EdgeSoftness, 0.001));
163   Возвращает smoothstep(0.0, 1.0, EdgeFalloff)
166 Объявляет — float Radius = length(DiskPos);
169 Если (Radius < 0.0001)
171   Возвращает 1.0
176 Объявляет — float Angle = atan2(DiskPos.y, DiskPos.x) + DiaphragmRotationRad + PI;
179 Записывает в Angle значение fmod(Angle + 2.0 * PI, 2.0 * PI)
182 Объявляет — float EdgeFactor = ComputeCocRadiusToBokehEdgeFactor(Angle);
186 Объявляет — float NormalizedRadius = Radius / max(EdgeFactor, 0.0001);
189 Если (EdgeSoftness <= 0.0)
191   Возвращает NormalizedRadius <= 1.0 ? 1.0 : 0.0
195 Объявляет — float EdgeStart = 1.0 - EdgeSoftness;
196 Объявляет — float EdgeFalloff = 1.0 - saturate((NormalizedRadius - EdgeStart) / max(EdgeSoftness, 0.001));
197 Возвращает smoothstep(0.0, 1.0, EdgeFalloff)
```

<a id="sym-826661"></a>

## ApplyPetzvalDistortion

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 210 · function

```
float2 ApplyPetzvalDistortion(float2 BokehCenterUV,float2 SamplePos)
```

AST · строки 210–255

```
212 Если (Petzval != 0)
215   Объявляет — float2 BokehCenter = BokehCenterUV * 2.0 - 1.0;
218   Обновляет BokehCenter.y операцией *= с -1.0
221   Объявляет — const float Radius = PetzvalExclusionBoxRadius * min(PetzvalExclusionBoxExtents.x, PetzvalExclusionBoxExtents.y);
222   Объявляет — const float2 BoxToBokeh = sign(BokehCenter) * max(abs(BokehCenter) - PetzvalExclusionBoxExtents + Radius, 0.0);
223   Объявляет — float BokehDistance = max(0.0, length(BoxToBokeh));
224   Объявляет — const float2 Normal = (BokehDistance > 0) ? (BoxToBokeh / BokehDistance) : float2(0, 0);
225   Записывает в BokehDistance значение max(0.0, BokehDistance - Radius)
227   Если (BokehDistance > 0)
230     Объявляет — const float2 Tangent = float2(Normal.y, -Normal.x);
233     Объявляет — const float Intensity = pow(BokehDistance, PetzvalFalloffPower);
238     Объявляет — const float Stretch = 1.0 + abs(Petzval) * Intensity;
241     Объявляет — float2x2 ToSaggitalSpace = { Normal.x, Normal.y, Tangent.x, Tangent.y };
243     Объявляет — float2 SagittalPos = mul(SamplePos, ToSaggitalSpace);
246     Объявляет — bool bMask = Petzval > 0;
247     Обновляет SagittalPos.x операцией *= с bMask ? Stretch : 1.0
248     Обновляет SagittalPos.y операцией *= с !bMask ? Stretch : 1.0
251     Возвращает mul(SagittalPos, transpose(ToSaggitalSpace))
254 Возвращает SamplePos
```

<a id="sym-826662"></a>

## ComputeBarrelOcclusion

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 269 · function

```
float ComputeBarrelOcclusion(float2 BokehCenterUV,float2 ApertureOffsetCm,float ApertureRadiusCm,float EdgeSoftness)
```

AST · строки 269–360

```
271 Если (BarrelLengthCm <= 0.0)
273   Возвращает 1.0
277 Объявляет — float2 ScreenNDC = BokehCenterUV * 2.0 - 1.0;
278 Обновляет ScreenNDC.y операцией *= с -1.0
282 Объявляет — float2 FocusPlaneHalfSizeCm = SensorHalfSizeCm * (FocusDistanceCm / FocalLengthCm);
283 Объявляет — float3 PixelAtFocusPlaneCm = float3(ScreenNDC * FocusPlaneHalfSizeCm, FocusDistanceCm);
287 Объявляет — float3 RayOrigin = float3(ApertureOffsetCm, 0.0);
288 Объявляет — float3 RayDir = normalize(PixelAtFocusPlaneCm - RayOrigin);
312 Объявляет — float A = dot(RayDir.xy, RayDir.xy);
313 Объявляет — float B = 2.0 * dot(RayDir.xy, RayOrigin.xy);
314 Объявляет — float C = dot(RayOrigin.xy, RayOrigin.xy) - BarrelRadiusCm * BarrelRadiusCm;
315 Объявляет — float Det = B * B - 4.0 * A * C;
317 Если (Det < 0.0)
321   Возвращает 1.0
325 Объявляет — float SqrtDet = sqrt(Det);
326 Объявляет — float Inv2A = rcp(2.0 * A);
327 Объявляет — float RayParam1 = (-B + SqrtDet) * Inv2A;
328 Объявляет — float RayParam2 = (-B - SqrtDet) * Inv2A;
331 Объявляет — float Z1 = RayParam1 * RayDir.z;
332 Объявляет — float Z2 = RayParam2 * RayDir.z;
335 Объявляет — bool Hit1Valid = (RayParam1 > 0.0) && (Z1 > 0.0) && (Z1 < BarrelLengthCm);
336 Объявляет — bool Hit2Valid = (RayParam2 > 0.0) && (Z2 > 0.0) && (Z2 < BarrelLengthCm);
339 Если (!Hit1Valid && !Hit2Valid)
341   Возвращает 1.0
347 Если (EdgeSoftness <= 0.0)
349   Возвращает 0.0
353 Объявляет — float HitZ = Hit1Valid ? Z1 : Z2;
354 Объявляет — float ZEdgeDist = min(HitZ, BarrelLengthCm - HitZ);
356 Объявляет — float BarrelSoftZone = BarrelLengthCm * EdgeSoftness;
357 Объявляет — float NormalizedZEdge = ZEdgeDist / max(BarrelSoftZone, 0.001);
359 Возвращает 1.0 - smoothstep(0.0, 1.0, saturate(NormalizedZEdge))
```

<a id="sym-826663"></a>

## ComputeComaShift

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFAccumulate.usf, строка 370 · function

```
float2 ComputeComaShift(float2 ScreenUV,float2 NormPupil)
```

AST · строки 370–402

```
372 Если (ComaStrength <= 0.0 || FocalLengthCm <= 0.0 || ApertureRadiusCm <= 0.0001)
374   Возвращает float2(0.0, 0.0)
378 Объявляет — float2 ScreenNDC = ScreenUV * 2.0 - 1.0;
379 Обновляет ScreenNDC.y операцией *= с -1.0
380 Объявляет — float2 FieldPosCm = ScreenNDC * SensorHalfSizeCm;
381 Объявляет — float FieldHeightCm = length(FieldPosCm);
382 Объявляет — float FieldNorm = FieldHeightCm / max(length(SensorHalfSizeCm), 0.0001);
384 Если (FieldNorm < 0.0001)
386   Возвращает float2(0.0, 0.0)
390 Объявляет — float2 FieldDir = FieldPosCm / FieldHeightCm;
391 Объявляет — float2 SagDir = float2(-FieldDir.y, FieldDir.x);
392 Объявляет — float PupilT = dot(NormPupil, FieldDir);
393 Объявляет — float PupilS = dot(NormPupil, SagDir);
396 Объявляет — float ShiftT = FieldNorm * (PupilS * PupilS + 3.0 * PupilT * PupilT);
397 Объявляет — float ShiftS = FieldNorm * 2.0 * PupilS * PupilT;
398 Объявляет — float2 ShiftDir = ShiftT * FieldDir + ShiftS * SagDir;
401 Возвращает float2(-ShiftDir.x, ShiftDir.y) * ComaStrength / (2.0 * SensorHalfSizeCm)
```

<a id="sym-826664"></a>

## InterleavedGradientNoise

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFCopy.usf, строка 23 · function

```
float InterleavedGradientNoise(float2 PixelPos,uint FrameId)
```

AST · строки 23–27

```
25 Объявляет — float FrameOffset = float(FrameId) * 1.61803398875;
26 Возвращает frac(52.9829189 * frac(0.06711056 * PixelPos.x + 0.00583715 * PixelPos.y + FrameOffset))
```

<a id="sym-826665"></a>

## InterleavedGradientNoise

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFInject.usf, строка 75 · function

```
float InterleavedGradientNoise(float2 PixelPos,uint FrameId)
```

AST · строки 75–79

```
77 Объявляет — float FrameOffset = float(FrameId) * 1.61803398875;
78 Возвращает frac(52.9829189 * frac(0.06711056 * PixelPos.x + 0.00583715 * PixelPos.y + FrameOffset))
```

<a id="sym-826666"></a>

## SpectralWeight

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFLateralCA.usf, строка 86 · function

```
float3 SpectralWeight(float NormalizedSpectralPosition)
```

AST · строки 86–93

```
88 Объявляет — float IndexFloat = saturate(NormalizedSpectralPosition) * SPECTRAL_LUT_MAX_INDEX;
89 Объявляет — int Index0 = (int)IndexFloat;
90 Объявляет — int Index1 = min(Index0 + 1, SPECTRAL_LUT_MAX_INDEX);
91 Объявляет — float T = IndexFloat - (float)Index0;
92 Возвращает lerp(SpectralLUT[Index0], SpectralLUT[Index1], T)
```

<a id="sym-826667"></a>

## LMHOperator

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFMedian.usf, строка 42 · function

```
void LMHOperator(float4 A,float4 B,float4 C,out float4 L,out float4 M,out float4 H)
```

AST · строки 42–52

```
44 Объявляет — float4 X = min(B, C);
45 Объявляет — float4 Y = max(B, C);
47 Записывает в L значение min(A, X)
48 Объявляет — float4 Z = max(A, X);
50 Записывает в M значение min(Z, Y)
51 Записывает в H значение max(Z, Y)
```

<a id="sym-826668"></a>

## Median3

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFMedian.usf, строка 55 · function

```
float4 Median3(float4 A,float4 B,float4 C)
```

AST · строки 55–60

```
57 Объявляет — float4 L, M, H;
58 Вызывает LMHOperator(A, B, C, L, M, H)
59 Возвращает M
```

<a id="sym-826669"></a>

## Median9

Plugins/VirtualProduction/AccumulationDOF/Shaders/Private/AccumulationDOFMedian.usf, строка 63 · function

```
float4 Median9(float4 In[9])
```

AST · строки 63–82

```
66 Объявляет — float4 L0[3];
67 Объявляет — float4 M0[3];
68 Объявляет — float4 H0[3];
69 Цикл — for (uint j = 0; j < 3; j++)
71   Вызывает LMHOperator(In[j * 3 + 0], In[j * 3 + 1], In[j * 3 + 2], L0[j], M0[j], H0[j])
75 Объявляет — float4 M1[3];
76 Записывает в M1[0] значение max(max(L0[0], L0[1]), L0[2])
77 Записывает в M1[1] значение Median3(M0[0], M0[1], M0[2])
78 Записывает в M1[2] значение min(min(H0[0], H0[1]), H0[2])
81 Возвращает Median3(M1[0], M1[1], M1[2])
```

<a id="sym-826670"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/AccumulationDOF.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogAccumulationDOF)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-826671"></a>

## FAccumulationDOFModule::StartupModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/AccumulationDOF.cpp, строка 27 · function

```
void FAccumulationDOFModule::StartupModule()
```

AST · строки 27–99

```
29 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("AccumulationDOF"));
31 Если (Plugin.IsValid())
33   Объявляет — FString PluginShaderDirectory = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders"));
34   Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/AccumulationDOF"), PluginShaderDirectory)
37 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39   Вызывает PropertyModule.RegisterCustomClassLayout("MovieGraphAccumulationDOFModifierNode", FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphAccumulationDOFModifierCustomization::MakeInstance))
46 Вызывает UMovieGraphDeferredRenderPassNode::RegisterPassInstanceFactory( MRGPassFactoryPassName, [](const UMovieGraphDeferredRenderPassNode::FPassInstanceFactoryContext& InContext) -> TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> { if (!InContext.Renderer) { return nullptr; } const TSharedPtr<const FMovieGraphRenderCameraSource> CameraSource = InContext.LayerData.RenderPassNode.IsValid() ? InContext.LayerData.RenderPassNode->GetRenderCameraSource() : nullptr; const UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = InContext.Renderer->GetCameraInfo(InContext.LayerData.CameraIndex, CameraSource.Get()); const ACineCameraActor* CineCamera = Cast<ACineCameraActor>(CameraInfo.ViewActor); if (!CineCamera) { return nullptr; } // Use the component's current active state if available, otherwise default to disabled const UAccumulationDOFComponent* DOFComponent = CineCamera->FindComponentByClass<UAccumulationDOFComponent>(); bool bDOFEnabled = DOFComponent && DOFComponent->IsActive(); // Check if an Accumulation DOF modifier on this layer is overriding the enable state. // This allows enabling Accumulation DOF even if no component exists on the camera, // or disabling it even if the component is active. Checking the modifier is not ideal. // However, the modifier is applied *after* pass instantiation, so we cannot solely // rely on the component active state. if (InContext.EvaluatedConfig) { constexpr bool bIncludeCDOs = false; constexpr bool bExactMatch = true; const UMovieGraphAccumulationDOFModifierNode* ModNode = InContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphAccumulationDOFModifierNode>( InContext.LayerData.BranchName, bIncludeCDOs, bExactMatch); if (ModNode && ModNode->bOverride_EnableAccumulationDepthOfField && ModNode->EnableAccumulationDepthOfField.Type == EMovieGraphAccumulationDOFEnableType::CustomValue) { bDOFEnabled = ModNode->EnableAccumulationDepthOfField.Value; } } if (bDOFEnabled) { return MakeUnique<FMovieGraphAccumulationDOFPass>(); } return nullptr; })
```

<a id="sym-826672"></a>

## FAccumulationDOFModule::StartupModule::__anon9f8673c60102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/AccumulationDOF.cpp, строка 50 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> FAccumulationDOFModule::StartupModule::__anon9f8673c60102(const UMovieGraphDeferredRenderPassNode::FPassInstanceFactoryContext& InContext)
```

Лямбда AST · строки 50–98

```
48 Захват лямбды — []
51 Если (!InContext.Renderer)
53   Возвращает nullptr
56 Объявляет — const TSharedPtr<const FMovieGraphRenderCameraSource> CameraSource = InContext.LayerData.RenderPassNode.IsValid() ? InContext.LayerData.RenderPassNode->GetRenderCameraSource() : nullptr;
60 Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = InContext.Renderer->GetCameraInfo(InContext.LayerData.CameraIndex, CameraSource.Get());
61 Объявляет — const ACineCameraActor* CineCamera = Cast<ACineCameraActor>(CameraInfo.ViewActor);
62 Если (!CineCamera)
64   Возвращает nullptr
68 Объявляет — const UAccumulationDOFComponent* DOFComponent = CineCamera->FindComponentByClass<UAccumulationDOFComponent>();
69 Объявляет — bool bDOFEnabled = DOFComponent && DOFComponent->IsActive();
76 Если (InContext.EvaluatedConfig)
78   Объявляет — constexpr bool bIncludeCDOs = false;
79   Объявляет — constexpr bool bExactMatch = true;
80   Объявляет — const UMovieGraphAccumulationDOFModifierNode* ModNode = InContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphAccumulationDOFModifierNode>( InContext.LayerData.BranchName, bIncludeCDOs, bExactMatch);
84   Если (ModNode && ModNode->bOverride_EnableAccumulationDepthOfField && ModNode->EnableAccumulationDepthOfField.Type == EMovieGraphAccumulationDOFEnableType::CustomValue)
88     Записывает в bDOFEnabled значение ModNode->EnableAccumulationDepthOfField.Value
92 Если (bDOFEnabled)
94   Возвращает MakeUnique<FMovieGraphAccumulationDOFPass>()
97 Возвращает nullptr
```

<a id="sym-826673"></a>

## FAccumulationDOFModule::ShutdownModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/AccumulationDOF.cpp, строка 101 · function

```
void FAccumulationDOFModule::ShutdownModule()
```

AST · строки 101–111

```
103 Ветка препроцессора — #if WITH_EDITOR
104   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
106     Вызывает PropertyModule->UnregisterCustomClassLayout("MovieGraphAccumulationDOFModifierNode")
110 Вызывает UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory(MRGPassFactoryPassName)
```

<a id="sym-826674"></a>

## FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.cpp, строка 9 · function

```
FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState(UAccumulationDOFComponent * InComponent)
```

AST · строки 9–18

```
10 Инициализирует — : DOFComponent(InComponent)
12 Если (DOFComponent.IsValid())
14   Записывает в bEnableAccumulationDepthOfField значение DOFComponent->IsActive()
15   Записывает в NumSamples значение DOFComponent->NumSamples
16   Записывает в DOFSplatSize значение DOFComponent->DOFSplatSize
```

<a id="sym-826675"></a>

## UMovieGraphAccumulationDOFModifier::ApplyModifier

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.cpp, строка 20 · function

```
void UMovieGraphAccumulationDOFModifier::ApplyModifier(const UWorld * World)
```

AST · строки 20–82

```
22 Вызывает OriginalComponentState.Reset()
24 Цикл — for (TActorIterator<ACameraActor> It(World); It; ++It)
26   Объявляет — ACameraActor* CameraActor = *It;
27   Если (!CameraActor)
29     Переходит к следующей итерации — continue;
32   Объявляет — UAccumulationDOFComponent* AccumulationDOFComponent = CameraActor->FindComponentByClass<UAccumulationDOFComponent>();
33   Объявляет — bool bComponentWasAdded = false;
35   Если (!AccumulationDOFComponent)
39     Объявляет — const bool bWantsEnable = bOverride_EnableDOFComponents && EnableDOFComponents.Type == EMovieGraphAccumulationDOFEnableType::CustomValue && EnableDOFComponents.Value;
44     Если (!bWantsEnable)
46       Переходит к следующей итерации — continue;
49     Записывает в AccumulationDOFComponent значение NewObject<UAccumulationDOFComponent>(CameraActor, NAME_None, RF_Transient)
50     Вызывает AccumulationDOFComponent->RegisterComponent()
51     Записывает в bComponentWasAdded значение true
55   Объявляет — FMovieGraphAccumulationDOFModifier_ComponentState CachedState(AccumulationDOFComponent);
56   Записывает в CachedState.bComponentWasAdded значение bComponentWasAdded
57   Вызывает OriginalComponentState.Add(CachedState)
61   Если (bOverride_EnableDOFComponents)
63     Если (EnableDOFComponents.Type == EMovieGraphAccumulationDOFEnableType::CustomValue)
65       Вызывает AccumulationDOFComponent->SetActive(EnableDOFComponents.Value)
69   Если (bOverride_NumSamples)
71     Записывает в AccumulationDOFComponent->NumSamples значение NumSamples
74   Если (bOverride_DOFSplatSize)
76     Записывает в AccumulationDOFComponent->DOFSplatSize значение DOFSplatSize
80   Вызывает AccumulationDOFComponent->MarkRenderStateDirty()
```

<a id="sym-826676"></a>

## UMovieGraphAccumulationDOFModifier::UndoModifier

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.cpp, строка 84 · function

```
void UMovieGraphAccumulationDOFModifier::UndoModifier()
```

AST · строки 84–116

```
86 Перебор — for (const FMovieGraphAccumulationDOFModifier_ComponentState& ComponentState : OriginalComponentState)
88   Если (UAccumulationDOFComponent* CachedDOFComponent = ComponentState.DOFComponent.Get())
90     Если (ComponentState.bComponentWasAdded)
92       Вызывает CachedDOFComponent->DestroyComponent()
93       Переходит к следующей итерации — continue;
96     Если (bOverride_EnableDOFComponents)
98       Вызывает CachedDOFComponent->SetActive(ComponentState.bEnableAccumulationDepthOfField)
101     Если (bOverride_NumSamples)
103       Записывает в CachedDOFComponent->NumSamples значение ComponentState.NumSamples
106     Если (bOverride_DOFSplatSize)
108       Записывает в CachedDOFComponent->DOFSplatSize значение ComponentState.DOFSplatSize
111     Вызывает CachedDOFComponent->MarkRenderStateDirty()
115 Вызывает OriginalComponentState.Reset()
```

<a id="sym-826677"></a>

## UMovieGraphAccumulationDOFModifier::GetModifierName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.cpp, строка 118 · function

```
FText UMovieGraphAccumulationDOFModifier::GetModifierName()
```

AST · строки 118–122

```
120 Объявляет — static const FText ModifierName = NSLOCTEXT("MovieGraph", "AccumulationDOFModifierName", "Accumulation DOF");
121 Возвращает ModifierName
```

<a id="sym-826678"></a>

## FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 20 · prototype

```
FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826679"></a>

## FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 21 · prototype

```
FMovieGraphAccumulationDOFModifier_ComponentState::FMovieGraphAccumulationDOFModifier_ComponentState(UAccumulationDOFComponent * InComponent)
```

[Разбор связанной реализации](symbols-0827.md#sym-826674)

<a id="sym-826680"></a>

## UMovieGraphAccumulationDOFModifier::UMovieGraphAccumulationDOFModifier

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 48 · prototype

```
UMovieGraphAccumulationDOFModifier::UMovieGraphAccumulationDOFModifier()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826681"></a>

## UMovieGraphAccumulationDOFModifier::ApplyModifier

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 51 · prototype

```
UE_API void UMovieGraphAccumulationDOFModifier::ApplyModifier(const UWorld * World)
```

[Разбор связанной реализации](symbols-0827.md#sym-826675)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-826682"></a>

## UMovieGraphAccumulationDOFModifier::UndoModifier

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 52 · prototype

```
UE_API void UMovieGraphAccumulationDOFModifier::UndoModifier()
```

[Разбор связанной реализации](symbols-0827.md#sym-826676)

<a id="sym-826683"></a>

## UMovieGraphAccumulationDOFModifier::GetModifierName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifier.h, строка 53 · prototype

```
UE_API FText UMovieGraphAccumulationDOFModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0827.md#sym-826677)

<a id="sym-826684"></a>

## FMovieGraphAccumulationDOFModifierCustomization::MakeInstance

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FMovieGraphAccumulationDOFModifierCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FMovieGraphAccumulationDOFModifierCustomization>()
```

<a id="sym-826685"></a>

## FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.cpp, строка 20 · function

```
void FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 20–55

```
22 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
23 Вызывает InDetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
26 Объявляет — bool bFoundModifierNode = false;
27 Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : CustomizedObjects)
29   Если (CustomizedObject.IsValid() && CustomizedObject->IsA<UMovieGraphAccumulationDOFModifierNode>())
31     Записывает в bFoundModifierNode значение true
32     Выходит из ближайшего цикла или switch — break;
36 Если (!bFoundModifierNode)
38   Завершает вызов без значения
42 Объявляет — IDetailCategoryBuilder& CollectionsCategory = InDetailBuilder.EditCategory(FName("Collections"), FText::GetEmpty(), ECategoryPriority::Important);
45 Операция — CollectionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowWidget .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Margin(FMargin(0, 5, 0, 5)) .Text(LOCTEXT("AllCameras", "Modifies the Accumulation DOF component on all active cameras")) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ]
```

<a id="sym-826686"></a>

## FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.cpp, строка 57 · function

```
void FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 57–61

```
59 Записывает в DetailBuilder значение InDetailBuilder
60 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-826687"></a>

## FMovieGraphAccumulationDOFModifierCustomization::MakeInstance

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMovieGraphAccumulationDOFModifierCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0827.md#sym-826684)

<a id="sym-826688"></a>

## FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.h, строка 18 · prototype

```
void FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0827.md#sym-826685)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-826689"></a>

## FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierCustomization.h, строка 19 · prototype

```
void FMovieGraphAccumulationDOFModifierCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0827.md#sym-826686)

<a id="sym-826690"></a>

## UMovieGraphAccumulationDOFModifierNode::UMovieGraphAccumulationDOFModifierNode

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 11 · function

```
UMovieGraphAccumulationDOFModifierNode::UMovieGraphAccumulationDOFModifierNode()
```

AST · строки 11–14

```
13 Записывает в Modifier значение CreateDefaultSubobject<UMovieGraphAccumulationDOFModifier>(TEXT("AccumulationDOFModifier"))
```

<a id="sym-826691"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeTitle

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 17 · function

```
FText UMovieGraphAccumulationDOFModifierNode::GetNodeTitle(const bool bGetDescriptive) const
```

AST · строки 17–22

```
19 Объявляет — static const FText NodeName = LOCTEXT("NodeName_AccumulationDOFModifier", "Accumulation DOF Modifier");
21 Возвращает NodeName
```

<a id="sym-826692"></a>

## UMovieGraphAccumulationDOFModifierNode::GetMenuCategory

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 24 · function

```
FText UMovieGraphAccumulationDOFModifierNode::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AccumulationDOFModifierNode_Category", "Utility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("AccumulationDOFModifierNode_Category", "Utility")
```

<a id="sym-826693"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeTitleColor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 29 · function

```
FLinearColor UMovieGraphAccumulationDOFModifierNode::GetNodeTitleColor() const
```

AST · строки 29–33

```
31 Объявляет — static const FLinearColor ModifierNodeColor = FLinearColor(0.6f, 0.113f, 0.113f);
32 Возвращает ModifierNodeColor
```

<a id="sym-826694"></a>

## UMovieGraphAccumulationDOFModifierNode::GetIconAndTint

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 35 · function

```
FSlateIcon UMovieGraphAccumulationDOFModifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 35–41

```
37 Объявляет — static const FSlateIcon ModifierIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.ToggleActorPilotCameraView");
39 Записывает в OutColor значение FLinearColor::White
40 Возвращает ModifierIcon
```

<a id="sym-826695"></a>

## UMovieGraphAccumulationDOFModifierNode::GetAllModifiers

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 44 · function

```
TArray<UMovieGraphModifierBase * > UMovieGraphAccumulationDOFModifierNode::GetAllModifiers() const
```

AST · строки 44–55

```
46 Записывает в Modifier->bOverride_EnableDOFComponents значение bOverride_EnableAccumulationDepthOfField
47 Записывает в Modifier->bOverride_NumSamples значение bOverride_NumSamples
48 Записывает в Modifier->bOverride_DOFSplatSize значение bOverride_DOFSplatSize
50 Записывает в Modifier->EnableDOFComponents значение EnableAccumulationDepthOfField
51 Записывает в Modifier->NumSamples значение NumSamples
52 Записывает в Modifier->DOFSplatSize значение DOFSplatSize
54 Возвращает { Modifier }
```

<a id="sym-826696"></a>

## UMovieGraphAccumulationDOFModifierNode::SupportsCollections

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 57 · function

```
bool UMovieGraphAccumulationDOFModifierNode::SupportsCollections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-826697"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeInstanceName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFModifierNode.cpp, строка 62 · function

```
FString UMovieGraphAccumulationDOFModifierNode::GetNodeInstanceName() const
```

Возвращает результат TEXT с аргументами "AccumulationDOF". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("AccumulationDOF")
```

<a id="sym-826698"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogAccumulationDOFMRG)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-826699"></a>

## FMovieGraphAccumulationDOFPass::FMovieGraphAccumulationDOFPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 32 · function

```
FMovieGraphAccumulationDOFPass::FMovieGraphAccumulationDOFPass()
```

AST · строки 32–35

```
33 Инициализирует — : FMovieGraphDeferredPass()
34 Пустое тело функции.
```

<a id="sym-826700"></a>

## FMovieGraphAccumulationDOFPass::~FMovieGraphAccumulationDOFPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 37 · function

```
FMovieGraphAccumulationDOFPass::~FMovieGraphAccumulationDOFPass()
```

AST · строки 37–44

```
39 Если (ApertureSampler)
41   Вызывает ApertureSampler->Shutdown()
42   Записывает в ApertureSampler значение nullptr
```

<a id="sym-826701"></a>

## FMovieGraphAccumulationDOFPass::Setup

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 46 · function

```
void FMovieGraphAccumulationDOFPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

AST · строки 46–99

```
48 Вызывает FMovieGraphDeferredPass::Setup(InRenderer, InRenderPassNode, InLayer)
53 Записывает в bAutoRestoreViewStateMirror значение false
56 Записывает в CachedActualNumSamples значение 0
57 Записывает в CachedEffectiveDOFSplatSize значение 0.f
59 Объявляет — const UWorld* World = InRenderer->GetWorld();
60 Если (!World)
62   Вызывает UE_LOGF(LogAccumulationDOFMRG, Warning, "Invalid world found. Accumulation DOF pass will not be set up properly.")
63   Завершает вызов без значения
73 Объявляет — const UMovieGraphImagePassBaseNode* ParentNode = Cast<UMovieGraphImagePassBaseNode>(InLayer.RenderPassNode);
74 Вызывает check(ParentNode)
75 Записывает в CurrentTileCount значение ParentNode->GetTileCount()
76 Цикл — for (int32 TileY = 0; TileY < CurrentTileCount.Y; ++TileY)
78   Цикл — for (int32 TileX = 0; TileX < CurrentTileCount.X; ++TileX)
80     Вызывает InjectionViewStates.Add(FIntPoint(TileX, TileY))
83 Перебор — for (TPair<FIntPoint, FSceneViewStateReference>& Pair : InjectionViewStates)
86   Вызывает Pair.Value.Allocate(World->GetFeatureLevel())
87   Если (FSceneViewStateInterface* ViewStateInterface = Pair.Value.GetReference())
89     Если (World->Scene)
91       Вызывает ViewStateInterface->AddLumenSceneData(World->Scene, 1.0f)
97 Объявляет — constexpr bool bForceColorGradingLUTSize64 = true;
98 Записывает в SavedLUTSize значение AccumulationDOFUtils::OverrideLUTSizeIfNeeded(bForceColorGradingLUTSize64)
```

<a id="sym-826702"></a>

## FMovieGraphAccumulationDOFPass::Teardown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 101 · function

```
void FMovieGraphAccumulationDOFPass::Teardown()
```

AST · строки 101–131

```
103 Если (ApertureSampler)
105   Вызывает ApertureSampler->Shutdown()
106   Записывает в ApertureSampler значение nullptr
110 Вызывает AccumulationDOFUtils::RestoreLUTSize(SavedLUTSize)
111 Записывает в SavedLUTSize значение 0
113 Вызывает CachedCineCameraComponent.Reset()
114 Вызывает CachedDOFComponent.Reset()
115 Вызывает CaptureExtension.Reset()
116 Вызывает InjectionExtension.Reset()
118 Перебор — for (TPair<FIntPoint, FSceneViewStateReference>& Pair : InjectionViewStates)
120   Если (FSceneViewStateInterface* ViewStateInterface = Pair.Value.GetReference())
122     Вызывает ViewStateInterface->ClearMIDPool()
124   Вызывает Pair.Value.Destroy()
127 Вызывает InjectionViewStates.Empty()
128 Вызывает InjectionStatesInitialized.Empty()
130 Вызывает FMovieGraphDeferredPass::Teardown()
```

<a id="sym-826703"></a>

## FMovieGraphAccumulationDOFPass::AddReferencedObjects

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 133 · function

```
void FMovieGraphAccumulationDOFPass::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 133–150

```
135 Вызывает FMovieGraphDeferredPass::AddReferencedObjects(Collector)
140 Вызывает Collector.AddReferencedObject(ApertureSampler)
143 Перебор — for (TPair<FIntPoint, FSceneViewStateReference>& Pair : InjectionViewStates)
145   Если (FSceneViewStateInterface* InjectionViewRef = Pair.Value.GetReference())
147     Вызывает InjectionViewRef->AddReferencedObjects(Collector)
```

<a id="sym-826704"></a>

## FMovieGraphAccumulationDOFPass::UpdateRenderPassTelemetry

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 152 · function

```
void FMovieGraphAccumulationDOFPass::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

AST · строки 152–162

```
154 Если (CachedActualNumSamples <= 0)
156   Завершает вызов без значения
159 Записывает в InOutTelemetry.bUsesAccumulationDepthOfField значение true
160 Записывает в InOutTelemetry.AccumulationDepthOfFieldSampleCount значение FMath::Max(InOutTelemetry.AccumulationDepthOfFieldSampleCount, CachedActualNumSamples)
161 Записывает в InOutTelemetry.AccumulationDepthOfFieldSplatSize значение FMath::Max(InOutTelemetry.AccumulationDepthOfFieldSplatSize, CachedEffectiveDOFSplatSize)
```

<a id="sym-826705"></a>

## FMovieGraphAccumulationDOFPass::UpdateCameraDependentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 164 · function

```
void FMovieGraphAccumulationDOFPass::UpdateCameraDependentState()
```

AST · строки 164–185

```
167 Если (!CachedCineCameraComponent.IsValid())
169   Записывает в CachedCineCameraComponent значение FindCineCameraComponent()
170   Вызывает FindAccumulationDOFComponent()
174 Если (ApertureSampler && CachedCineCameraComponent.IsValid())
176   Объявляет — AccumulationDOF::FApertureSamplerCameraState CameraState = BuildCameraState();
177   Вызывает ApertureSampler->UpdateCameraState(CameraState)
178   Записывает в bCameraParamsInitialized значение true
180 Иначе
180   Если (!bCameraParamsInitialized)
182     Вызывает UE_LOGF(LogAccumulationDOFMRG, Warning, "No CineCameraActor found. Using default values.")
183     Записывает в bCameraParamsInitialized значение true
```

<a id="sym-826706"></a>

## FMovieGraphAccumulationDOFPass::Render

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 187 · function

```
void FMovieGraphAccumulationDOFPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 187–323

```
189 Записывает в CachedMotionBlurFraction значение InTimeData.MotionBlurFraction
191 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
192 Если (!GraphRenderer)
194   Завершает вызов без значения
197 Объявляет — const FResolutionAndCameraInfo ResolutionAndCameraInfo = GetResolutionAndCameraInfo(InTimeData.EvaluatedConfig.Get());
198 Объявляет — const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams RenderTargetInitParams = GetRenderTargetInitParams(InTimeData, ResolutionAndCameraInfo.BackbufferResolution);
202 Если (ApertureSampler && ApertureSampler->GetConfig().Resolution != ResolutionAndCameraInfo.BackbufferResolution)
204   Вызывает ApertureSampler->Shutdown()
205   Записывает в ApertureSampler значение nullptr
209 Если (!ApertureSampler)
211   Вызывает InitializeSampler(InTimeData.EvaluatedConfig.Get())
214 Если (!ApertureSampler || !ApertureSampler->IsInitialized())
216   Вызывает UE_LOGF(LogAccumulationDOFMRG, Error, "ApertureSampler not initialized")
217   Завершает вызов без значения
220 Вызывает UpdateCameraDependentState()
222 Объявляет — UMovieGraphImagePassBaseNode* ParentNodeThisFrame = GetParentNode(InTimeData.EvaluatedConfig);
223 Если (!ParentNodeThisFrame)
225   Завершает вызов без значения
231 Объявляет — const FIntPoint LiveTileCount = ParentNodeThisFrame->GetTileCount();
232 Если (!ensureMsgf(LiveTileCount == CurrentTileCount, TEXT("AccumulationDOF: TileCount changed mid-shot from [%d,%d] to [%d,%d]. Frame skipped - mid-shot tile-count changes are unsupported."), CurrentTileCount.X, CurrentTileCount.Y, LiveTileCount.X, LiveTileCount.Y))
236   Завершает вызов без значения
239 Объявляет — const float TileOverlapFraction = ParentNodeThisFrame->GetTileOverlapPercentage() / 100.f;
240 Записывает в CurrentTileOverlappedPad значение FIntPoint( FMath::CeilToInt(ResolutionAndCameraInfo.TileSize.X * TileOverlapFraction), FMath::CeilToInt(ResolutionAndCameraInfo.TileSize.Y * TileOverlapFraction))
244 Цикл — for (int32 TileY = 0; TileY < CurrentTileCount.Y; ++TileY)
246   Цикл — for (int32 TileX = 0; TileX < CurrentTileCount.X; ++TileX)
248     Записывает в CurrentTileIndex значение FIntPoint(TileX, TileY)
253     Объявляет — const bool bMirrorViewStates = ParentNodeThisFrame->GetEnableHistoryPerTile() && ParentNodeThisFrame->GetEnablePageToSystemMemory();
255     Если (bMirrorViewStates)
257       Если (FSceneViewStateInterface* CaptureViewState = FMovieGraphDeferredPass::GetSceneViewState(ParentNodeThisFrame, CurrentTileIndex.X, CurrentTileIndex.Y))
259         Вызывает CaptureViewState->SystemMemoryMirrorRestore(SystemMemoryMirror.Get())
263     Если (InTimeData.bDiscardOutput)
266       Записывает в CurrentApertureSampleIndex значение 0
268       Объявляет — UTextureRenderTarget2D* RenderTarget = GraphRenderer->GetOrCreateViewRenderTarget(RenderTargetInitParams, RenderDataIdentifier);
269       Объявляет — FRenderTarget* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
270       Вызывает check(RenderTargetResource)
272       Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
273       Записывает в CameraInfo.bAllowCameraAspectRatio значение true
274       Записывает в CameraInfo.TilingParams.TileCount значение CurrentTileCount
275       Записывает в CameraInfo.TilingParams.TileIndexes значение CurrentTileIndex
276       Записывает в CameraInfo.TilingParams.TileSize значение ResolutionAndCameraInfo.TileSize
277       Записывает в CameraInfo.TilingParams.OverlapPad значение CurrentTileOverlappedPad
278       Записывает в CameraInfo.ProjectionMatrixJitterAmount значение ComputeProjectionMatrixJitter(FVector2D::ZeroVector, ResolutionAndCameraInfo.BackbufferResolution)
279       Записывает в CameraInfo.bUseCameraManagerPostProcess значение !ResolutionAndCameraInfo.bRenderAllCameras
281       Объявляет — const FIntPoint OutputResolution = UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(InTimeData.EvaluatedConfig.Get(), ResolutionAndCameraInfo.CameraAspectRatio);
282       Вызывает ReapplyOverscanPreservingEngineScaling(CameraInfo, ResolutionAndCameraInfo.OverscanFraction, ResolutionAndCameraInfo.AccumulatorResolution, OutputResolution)
285       Объявляет — UE::MovieGraph::Rendering::FViewFamilyInitData ViewFamilyInitData;
286       Записывает в ViewFamilyInitData.RenderTarget значение RenderTargetResource
287       Записывает в ViewFamilyInitData.World значение GraphRenderer->GetWorld()
288       Записывает в ViewFamilyInitData.TimeData значение InTimeData
289       Записывает в ViewFamilyInitData.SceneCaptureSource значение ESceneCaptureSource::SCS_FinalToneCurveHDR
290       Записывает в ViewFamilyInitData.bWorldIsPaused значение false
291       Записывает в ViewFamilyInitData.FrameIndex значение InTimeData.RenderedFrameNumber
292       Записывает в ViewFamilyInitData.AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
293       Записывает в ViewFamilyInitData.ShowFlags значение ParentNodeThisFrame->GetShowFlags()
294       Записывает в ViewFamilyInitData.ViewModeIndex значение ParentNodeThisFrame->GetViewModeIndex()
295       Записывает в ViewFamilyInitData.ProjectionMode значение CameraInfo.ViewInfo.ProjectionMode
297       Объявляет — FCreateViewResult ViewResult = CreateConfiguredView(CameraInfo, ViewFamilyInitData, ResolutionAndCameraInfo.BackbufferResolution, ResolutionAndCameraInfo.AccumulatorResolution, ParentNodeThisFrame, CurrentTileIndex.X, CurrentTileIndex.Y);
299       Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, nullptr, GraphRenderer->GetWorld(), GraphRenderer->GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
300       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewResult.ViewFamily.ToSharedPtr().Get())
302       Записывает в CurrentApertureSampleIndex значение -1
304     Иначе
307       Вызывает ApertureSampler->ResetAccumulation()
308       Вызывает RenderSamples(InFrameTraversalContext, InTimeData, ResolutionAndCameraInfo, RenderTargetInitParams)
314     Если (bMirrorViewStates)
316       Если (FSceneViewStateInterface* CaptureViewState = FMovieGraphDeferredPass::GetSceneViewState(ParentNodeThisFrame, CurrentTileIndex.X, CurrentTileIndex.Y))
318         Вызывает CaptureViewState->SystemMemoryMirrorBackup(SystemMemoryMirror.Get())
```

<a id="sym-826707"></a>

## FMovieGraphAccumulationDOFPass::CreateSceneViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 325 · function

```
TSharedRef<FSceneViewFamilyContext> FMovieGraphAccumulationDOFPass::CreateSceneViewFamily(const UE::MovieGraph::Rendering::FViewFamilyInitData & InInitData) const
```

AST · строки 325–357

```
327 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = FMovieGraphDeferredPass::CreateSceneViewFamily(InInitData);
330 Объявляет — const bool bDOFSplatsEnabled = GetEffectiveDOFSplatSize() > UE_KINDA_SMALL_NUMBER;
331 Вызывает ViewFamily->EngineShowFlags.SetDepthOfField(bDOFSplatsEnabled)
334 Объявляет — const bool bWantsMotionBlur = CachedDOFComponent.IsValid() && CachedDOFComponent->bEnableMotionBlur;
335 Объявляет — const bool bMotionBlurEnabled = bWantsMotionBlur && !FMath::IsNearlyZero(CachedMotionBlurFraction);
336 Вызывает ViewFamily->EngineShowFlags.SetMotionBlur(bMotionBlurEnabled)
341 Объявляет — const bool bUseJitterAA = CachedDOFComponent.IsValid() ? CachedDOFComponent->bUseJitterAA : true;
342 Вызывает ViewFamily->EngineShowFlags.SetTemporalAA(!bUseJitterAA)
343 Вызывает ViewFamily->EngineShowFlags.SetAntiAliasing(!bUseJitterAA)
346 Если (bInCapturePass && CaptureExtension.IsValid())
348   Вызывает ViewFamily->ViewExtensions.Add(CaptureExtension.ToSharedRef())
351 Если (bInInjectionPass && InjectionExtension.IsValid())
353   Вызывает ViewFamily->ViewExtensions.Add(InjectionExtension.ToSharedRef())
356 Возвращает ViewFamily
```

<a id="sym-826708"></a>

## FMovieGraphAccumulationDOFPass::ComputeProjectionMatrixJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 359 · function

```
FVector2D FMovieGraphAccumulationDOFPass::ComputeProjectionMatrixJitter(const FVector2D & InDefaultJitter,const FIntPoint & InBackbufferResolution) const
```

AST · строки 359–367

```
361 Если (ApertureSampler && CurrentApertureSampleIndex >= 0)
363   Возвращает ApertureSampler->GetJitterForProjectionMatrix(CurrentApertureSampleIndex, InBackbufferResolution)
366 Возвращает FVector2D::ZeroVector
```

<a id="sym-826709"></a>

## FMovieGraphAccumulationDOFPass::CreateViewInitOptions

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 369 · function

```
FSceneViewInitOptions FMovieGraphAccumulationDOFPass::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateInterface * InViewStateInterface) const
```

AST · строки 369–392

```
374 Объявляет — FSceneViewInitOptions ViewInitOptions = FMovieGraphDeferredPass::CreateViewInitOptions(InCameraInfo, InViewFamily, InViewStateInterface);
377 Если (ApertureSampler && CurrentApertureSampleIndex >= 0 && CurrentApertureSampleIndex < ApertureSampler->GetActualNumSamples())
379   Объявляет — const FVector2f ApertureOffset = ApertureSampler->GetApertureOffset(CurrentApertureSampleIndex);
381   Объявляет — const FRotator CameraRotation = InCameraInfo.ViewInfo.Rotation;
382   Объявляет — const FVector CameraRight = FRotationMatrix(CameraRotation).GetUnitAxis(EAxis::Y);
383   Объявляет — const FVector CameraUp = FRotationMatrix(CameraRotation).GetUnitAxis(EAxis::Z);
385   Объявляет — const FVector OffsetLocation = InCameraInfo.ViewInfo.Location + CameraRight * ApertureOffset.X + CameraUp * ApertureOffset.Y;
387   Записывает в ViewInitOptions.ViewOrigin значение OffsetLocation
388   Записывает в ViewInitOptions.ViewLocation значение OffsetLocation
391 Возвращает ViewInitOptions
```

<a id="sym-826710"></a>

## FMovieGraphAccumulationDOFPass::CalculateProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 394 · function

```
void FMovieGraphAccumulationDOFPass::CalculateProjectionMatrix(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,FSceneViewProjectionData & InOutProjectionData,const FIntPoint InBackbufferResolution,const FIntPoint InAccumulatorResolution) const
```

AST · строки 394–417

```
400 Если (ApertureSampler && CurrentApertureSampleIndex >= 0 && CurrentApertureSampleIndex < ApertureSampler->GetActualNumSamples())
402   Объявляет — FMatrix ProjectionMatrix;
404   Если (ApertureSampler->ComputeProjectionMatrix(CurrentApertureSampleIndex, CurrentFocusDistanceOverride, InOutCameraInfo.ViewInfo, ProjectionMatrix))
406     Записывает в InOutProjectionData.ProjectionMatrix значение ProjectionMatrix
410     Вызывает InOutCameraInfo.ViewInfo.PreviousViewTransform.Reset()
411     Завершает вызов без значения
416 Вызывает FMovieGraphDeferredPass::CalculateProjectionMatrix(InOutCameraInfo, InOutProjectionData, InBackbufferResolution, InAccumulatorResolution)
```

<a id="sym-826711"></a>

## FMovieGraphAccumulationDOFPass::ApplyMovieGraphOverridesToSceneView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 419 · function

```
void FMovieGraphAccumulationDOFPass::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const UE::MovieGraph::Rendering::FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 419–458

```
424 Вызывает FMovieGraphDeferredPass::ApplyMovieGraphOverridesToSceneView(InOutFamily, InInitData, InCameraInfo)
426 Объявляет — FSceneView* View = const_cast<FSceneView*>(InOutFamily->Views[0]);
428 Объявляет — const bool bUseJitterAA = CachedDOFComponent.IsValid() ? CachedDOFComponent->bUseJitterAA : true;
429 Объявляет — const bool bWantsMotionBlur = CachedDOFComponent.IsValid() && CachedDOFComponent->bEnableMotionBlur;
430 Объявляет — const bool bMotionBlurInjection = bInInjectionPass && bWantsMotionBlur && !FMath::IsNearlyZero(CachedMotionBlurFraction);
434 Объявляет — const bool bCanUseTAA = (!bUseJitterAA || bMotionBlurInjection) && View->State != nullptr;
435 Записывает в View->AntiAliasingMethod значение bCanUseTAA ? AAM_TemporalAA : AAM_None
438 Если (!bInInjectionPass)
440   Записывает в View->FinalPostProcessSettings.MotionBlurAmount значение 0.0f
441   Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurAmount значение true
445 Если (bInInjectionPass)
447   Объявляет — const bool bUseSpectralLateralCA = CachedDOFComponent.IsValid() ? CachedDOFComponent->bSpectralLateralChromaticAberration : true;
451   Объявляет — const bool bAppliedOurSpectralCA = bUseSpectralLateralCA && (CachedSceneFringeIntensity > UE_KINDA_SMALL_NUMBER);
453   Если (bAppliedOurSpectralCA)
455     Записывает в View->FinalPostProcessSettings.SceneFringeIntensity значение 0.0f
```

<a id="sym-826712"></a>

## FMovieGraphAccumulationDOFPass::GetSceneViewState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 460 · function

```
FSceneViewStateInterface * FMovieGraphAccumulationDOFPass::GetSceneViewState(UMovieGraphImagePassBaseNode * ParentNodeThisFrame,int32_t TileX,int32_t TileY)
```

AST · строки 460–479

```
463 Если (bInInjectionPass)
465   Объявляет — FSceneViewStateReference* Ref = InjectionViewStates.Find(FIntPoint(TileX, TileY));
466   Если (ensureMsgf(Ref, TEXT("AccumulationDOF: missing per-tile injection view state for [%d,%d] (CurrentTileCount [%d,%d]). Falling back to base view state — temporal history will be wrong."), TileX, TileY, CurrentTileCount.X, CurrentTileCount.Y))
469     Если (FSceneViewStateInterface* ViewStateInterface = Ref->GetReference())
471       Возвращает ViewStateInterface
476 Объявляет — FSceneViewStateInterface* BaseState = FMovieGraphDeferredPass::GetSceneViewState(ParentNodeThisFrame, TileX, TileY);
478 Возвращает BaseState
```

<a id="sym-826713"></a>

## FMovieGraphAccumulationDOFPass::GetPreviewBannerMessages

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 481 · function

```
void FMovieGraphAccumulationDOFPass::GetPreviewBannerMessages(TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

AST · строки 481–486

```
483 Объявляет — FMovieGraphPreviewBannerMessage& Message = OutMessages.AddDefaulted_GetRef();
484 Записывает в Message.Message значение NSLOCTEXT("AccumulationDOF", "PreviewBanner_AccumulationDOF", "Accumulation DOF")
485 Записывает в Message.TextColor значение FSlateColor(EStyleColor::AccentOrange).GetSpecifiedColor()
```

<a id="sym-826714"></a>

## FMovieGraphAccumulationDOFPass::RenderSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 488 · function

```
void FMovieGraphAccumulationDOFPass::RenderSamples(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

AST · строки 488–580

```
494 Объявляет — const int32 ActualNumSamples = ApertureSampler->GetActualNumSamples();
499 Объявляет — const float AxialCAIntensity = CachedDOFComponent.IsValid() ? CachedDOFComponent->AxialChromaticAberrationIntensity : 0.0f;
503 Объявляет — const int32 EffectiveBands = ApertureSampler->GetEffectiveBands();
504 Объявляет — const bool bHasAxialCA = (AxialCAIntensity > UE_KINDA_SMALL_NUMBER) && (EffectiveBands > 1);
506 Если (bHasAxialCA)
509   Объявляет — const FVector3f TotalSpectralWeight = ApertureSampler->GetTotalSpectralWeightPerChannel();
511   Объявляет — const FVector3f InvTotal( (TotalSpectralWeight.X > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeight.X) : 0.0f, (TotalSpectralWeight.Y > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeight.Y) : 0.0f, (TotalSpectralWeight.Z > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeight.Z) : 0.0f );
518   Объявляет — const float NominalFocusDistanceCm = CachedCineCameraComponent.IsValid() ? CachedCineCameraComponent->CurrentFocusDistance : 1000.0f;
522   Объявляет — int32 IterationCount = 0;
524   Цикл — for (int32 SampleIndex = 0; SampleIndex < ActualNumSamples; ++SampleIndex)
526     Цикл — for (int32 Band = 0; Band < EffectiveBands; ++Band)
528       Записывает в CurrentApertureSampleIndex значение SampleIndex
531       Объявляет — const float NormalizedSpectralPosition = (EffectiveBands == 1) ? 0.5f : static_cast<float>(Band) / static_cast<float>(EffectiveBands - 1);
535       Записывает в CurrentFocusDistanceOverride значение ApertureSampler->ComputeSpectralFocusDistance( NominalFocusDistanceCm, NormalizedSpectralPosition)
538       Объявляет — const FVector3f RawWeight = ApertureSampler->ComputeSpectralWeight(NormalizedSpectralPosition);
539       Записывает в CurrentAxialCAWeight значение RawWeight * InvTotal
541       Вызывает RenderSingleApertureSample(SampleIndex, InFrameTraversalContext, InTimeData, InResolutionInfo, InRenderTargetInitParams)
543       Операция — IterationCount++
546       Если ((IterationCount % AccumulationDOFUtils::RenderingMemoryFlushBatchSize) == 0)
548         Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
553 Иначе
556   Записывает в CurrentFocusDistanceOverride значение -1.0f
557   Записывает в CurrentAxialCAWeight значение FVector3f(1.0f)
559   Цикл — for (int32 SampleIndex = 0; SampleIndex < ActualNumSamples; ++SampleIndex)
561     Записывает в CurrentApertureSampleIndex значение SampleIndex
562     Вызывает RenderSingleApertureSample(SampleIndex, InFrameTraversalContext, InTimeData, InResolutionInfo, InRenderTargetInitParams)
567 Записывает в CurrentApertureSampleIndex значение -1
568 Записывает в CurrentFocusDistanceOverride значение -1.0f
569 Записывает в CurrentAxialCAWeight значение FVector3f(1.0f)
570 Вызывает CaptureExtension.Reset()
573 Вызывает ApertureSampler->UpdateCameraState(BuildCameraState())
576 Вызывает ApertureSampler->FinalizeAccumulation()
579 Вызывает RenderInjectionAndSubmit(InFrameTraversalContext, InTimeData, InResolutionInfo, InRenderTargetInitParams)
```

<a id="sym-826715"></a>

## FMovieGraphAccumulationDOFPass::RenderSingleApertureSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 582 · function

```
void FMovieGraphAccumulationDOFPass::RenderSingleApertureSample(int32 SampleIndex,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

AST · строки 582–771

```
589 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
590 Если (!GraphRenderer)
592   Завершает вызов без значения
595 Объявляет — UMovieGraphImagePassBaseNode* ParentNodeThisFrame = GetParentNode(InTimeData.EvaluatedConfig);
596 Объявляет — const FIntPoint BackbufferResolution = InResolutionInfo.BackbufferResolution;
597 Объявляет — const FIntPoint AccumulatorResolution = InResolutionInfo.AccumulatorResolution;
600 Объявляет — UTextureRenderTarget2D* SampleRT = ApertureSampler->GetSampleRT();
602 Если (SampleRT)
604   Объявляет — FAccumulationDOFSVESettings SVESettings = FAccumulationDOFSVESettings::FromCineCameraComponent(CachedCineCameraComponent.Get());
606   Записывает в CaptureExtension значение MakeShared<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe>( SampleRT, EAccumulationDOFSVEMode::Capture, SVESettings )
613   Объявляет — const float EffectiveDOFSplatSize = GetEffectiveDOFSplatSize();
615   Если (EffectiveDOFSplatSize > UE_KINDA_SMALL_NUMBER)
617     Объявляет — const AccumulationDOFUtils::FCameraParams& CamParams = ApertureSampler->GetConfig().NumSamples > 0 ? AccumulationDOFUtils::ExtractCameraParams(CachedCineCameraComponent.Get()) : AccumulationDOFUtils::FCameraParams();
621     Объявляет — const float DOFSplatsFStop = AccumulationDOFMath::ComputeDOFSplatsFStop( CamParams.ApertureRadiusCm, CamParams.FocalLengthMm, EffectiveDOFSplatSize );
627     Объявляет — const float SafeSqueezeFactor = FMath::Max(CamParams.SqueezeFactor, UE_KINDA_SMALL_NUMBER);
628     Если (DOFSplatsFStop > UE_KINDA_SMALL_NUMBER)
630       Объявляет — const float SensorWidthMm = CamParams.SensorWidthMm / SafeSqueezeFactor;
631       Объявляет — const bool bForceNeutralBokeh = true;
633       Вызывает CaptureExtension->SetDOFSplatsSettings(DOFSplatsFStop, CamParams.FocusDistanceCm, SensorWidthMm, CamParams.SqueezeFactor, bForceNeutralBokeh)
637 Иначе
639   Вызывает CaptureExtension.Reset()
643 Объявляет — UTextureRenderTarget2D* RenderTarget = GraphRenderer->GetOrCreateViewRenderTarget(InRenderTargetInitParams, RenderDataIdentifier);
644 Объявляет — FRenderTarget* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
645 Вызывает check(RenderTargetResource)
648 Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
649 Записывает в CameraInfo.bAllowCameraAspectRatio значение true
650 Записывает в CameraInfo.TilingParams.TileSize значение InResolutionInfo.TileSize
651 Записывает в CameraInfo.TilingParams.TileCount значение CurrentTileCount
652 Записывает в CameraInfo.TilingParams.TileIndexes значение CurrentTileIndex
653 Записывает в CameraInfo.TilingParams.OverlapPad значение CurrentTileOverlappedPad
654 Записывает в CameraInfo.SamplingParams.TemporalSampleIndex значение InTimeData.TemporalSampleIndex
655 Записывает в CameraInfo.SamplingParams.TemporalSampleCount значение InTimeData.TemporalSampleCount
656 Записывает в CameraInfo.SamplingParams.SpatialSampleIndex значение 0
657 Записывает в CameraInfo.SamplingParams.SpatialSampleCount значение 1
658 Записывает в CameraInfo.ProjectionMatrixJitterAmount значение ComputeProjectionMatrixJitter(FVector2D::ZeroVector, BackbufferResolution)
659 Записывает в CameraInfo.bUseCameraManagerPostProcess значение !InResolutionInfo.bRenderAllCameras
661 Объявляет — const FIntPoint OutputResolution = UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(InTimeData.EvaluatedConfig.Get(), InResolutionInfo.CameraAspectRatio);
662 Вызывает ReapplyOverscanPreservingEngineScaling(CameraInfo, InResolutionInfo.OverscanFraction, InResolutionInfo.AccumulatorResolution, OutputResolution)
666 Объявляет — const int32 FrameIndex = InTimeData.RenderedFrameNumber;
667 Объявляет — const ESceneCaptureSource SceneCaptureSource = ParentNodeThisFrame->GetDisableToneCurve() ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR;
669 Объявляет — UE::MovieGraph::Rendering::FViewFamilyInitData ViewFamilyInitData;
670 Записывает в ViewFamilyInitData.RenderTarget значение RenderTargetResource
671 Записывает в ViewFamilyInitData.World значение GraphRenderer->GetWorld()
672 Записывает в ViewFamilyInitData.TimeData значение InTimeData
673 Записывает в ViewFamilyInitData.SceneCaptureSource значение SceneCaptureSource
674 Записывает в ViewFamilyInitData.bWorldIsPaused значение false
675 Записывает в ViewFamilyInitData.FrameIndex значение FrameIndex
676 Записывает в ViewFamilyInitData.AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
677 Записывает в ViewFamilyInitData.ShowFlags значение ParentNodeThisFrame->GetShowFlags()
678 Записывает в ViewFamilyInitData.ViewModeIndex значение ParentNodeThisFrame->GetViewModeIndex()
679 Записывает в ViewFamilyInitData.ProjectionMode значение CameraInfo.ViewInfo.ProjectionMode
681 Записывает в bInCapturePass значение true
682 Объявляет — FCreateViewResult ViewResult = CreateConfiguredView(CameraInfo, ViewFamilyInitData, BackbufferResolution, AccumulatorResolution, ParentNodeThisFrame, CurrentTileIndex.X, CurrentTileIndex.Y);
683 Записывает в bInCapturePass значение false
685 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = ViewResult.ViewFamily;
686 Объявляет — FSceneView* View = ViewResult.View;
688 Если (!View)
690   Вызывает UE_LOGF(LogAccumulationDOFMRG, Error, "Failed to create view for aperture sample %d", SampleIndex)
691   Вызывает CaptureExtension.Reset()
692   Завершает вызов без значения
697 Объявляет — const int32 ActualNumSamples = ApertureSampler->GetActualNumSamples();
698 Если (View->OverrideFrameIndexValue.IsSet())
700   Объявляет — const int32 TotalTiles = FMath::Max(1, CurrentTileCount.X * CurrentTileCount.Y);
701   Объявляет — const int32 TileLinearIndex = CurrentTileIndex.Y * CurrentTileCount.X + CurrentTileIndex.X;
702   Объявляет — const int64 BaseFrameIndex = View->OverrideFrameIndexValue.GetValue();
703   Объявляет — const int64 CombinedIndex = BaseFrameIndex * static_cast<int64>(ActualNumSamples) * static_cast<int64>(TotalTiles) + static_cast<int64>(TileLinearIndex) * static_cast<int64>(ActualNumSamples) + static_cast<int64>(SampleIndex);
706   Записывает в View->OverrideFrameIndexValue значение static_cast<int32>(CombinedIndex & 0x7FFFFFFF)
710 Объявляет — const bool bIsFirstApertureSample = (SampleIndex == 0);
711 Объявляет — const bool bIsLastApertureSample = (SampleIndex == ActualNumSamples - 1);
713 Объявляет — const ETemporalHistoryMode HistoryMode = CachedDOFComponent.IsValid() ? CachedDOFComponent->TemporalHistoryMode : ETemporalHistoryMode::LastSampleOnly;
716 Выбор ветви — switch (HistoryMode)
718   Ветка ETemporalHistoryMode::AllSamplesUpdate
719     Записывает в ViewFamily->bWorldIsPaused значение false
720     Выходит из ближайшего цикла или switch — break;
721   Ветка ETemporalHistoryMode::FirstSampleOnly
722     Записывает в ViewFamily->bWorldIsPaused значение !bIsFirstApertureSample
723     Выходит из ближайшего цикла или switch — break;
724   Ветка ETemporalHistoryMode::LastSampleOnly
725     Записывает в ViewFamily->bWorldIsPaused значение !bIsLastApertureSample
726     Выходит из ближайшего цикла или switch — break;
727   Ветка ETemporalHistoryMode::NoSamplesUpdate
728     Записывает в ViewFamily->bWorldIsPaused значение true
729     Выходит из ближайшего цикла или switch — break;
730   Ветка default
731     Вызывает checkNoEntry()
732     Выходит из ближайшего цикла или switch — break;
736 Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, nullptr, GraphRenderer->GetWorld(), GraphRenderer->GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
737 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
741 Вызывает ENQUEUE_RENDER_COMMAND(TransitionApertureSampleRTToSRV)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) mutable { RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
751 Если (SampleIndex == 0 && CaptureExtension.IsValid())
753   Объявляет — const float CapturedValue = CaptureExtension->GetCapturedSceneFringeIntensity();
754   Если (FMath::Abs(CapturedValue - CachedSceneFringeIntensity) > UE_KINDA_SMALL_NUMBER)
756     Записывает в CachedSceneFringeIntensity значение CapturedValue
761 Объявляет — const FVector2f ApertureOffset = ApertureSampler->GetApertureOffset(SampleIndex);
762 Вызывает ApertureSampler->AccumulateExternalSample(SampleIndex, ApertureOffset, CurrentAxialCAWeight)
765 Если (((SampleIndex + 1) % AccumulationDOFUtils::RenderingMemoryFlushBatchSize) == 0)
767   Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
770 Вызывает CaptureExtension.Reset()
```

<a id="sym-826716"></a>

## FMovieGraphAccumulationDOFPass::RenderSingleApertureSample::__anon970637af0102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 743 · function

```
FMovieGraphAccumulationDOFPass::RenderSingleApertureSample::__anon970637af0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [RenderTargetResource]
744 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-826717"></a>

## FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 773 · function

```
void FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData,const FResolutionAndCameraInfo & InResolutionInfo,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams)
```

AST · строки 773–984

```
779 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
780 Если (!GraphRenderer)
782   Завершает вызов без значения
785 Объявляет — UMovieGraphImagePassBaseNode* ParentNodeThisFrame = GetParentNode(InTimeData.EvaluatedConfig);
786 Объявляет — const FIntPoint BackbufferResolution = InResolutionInfo.BackbufferResolution;
787 Объявляет — const FIntPoint AccumulatorResolution = InResolutionInfo.AccumulatorResolution;
790 Объявляет — UTextureRenderTarget2D* NormalizedRT = ApertureSampler->GetAccumulatedResult();
792 Если (!NormalizedRT)
794   Вызывает UE_LOGF(LogAccumulationDOFMRG, Error, "No normalized render target available for injection pass")
795   Завершает вызов без значения
799 Объявляет — const bool bWantsMotionBlur = CachedDOFComponent.IsValid() && CachedDOFComponent->bEnableMotionBlur;
800 Объявляет — const bool bMotionBlurEnabled = bWantsMotionBlur && !FMath::IsNearlyZero(CachedMotionBlurFraction);
804 Объявляет — const EAccumulationDOFSVEMode InjectionMode = bMotionBlurEnabled ? EAccumulationDOFSVEMode::InjectViaTemporalUpscaler : EAccumulationDOFSVEMode::Inject;
808 Записывает в InjectionExtension значение MakeShared<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe>( NormalizedRT, InjectionMode )
813 Объявляет — const bool bUseSpectralLateralCA = CachedDOFComponent.IsValid() ? CachedDOFComponent->bSpectralLateralChromaticAberration : true;
818 Объявляет — const bool bAppliedOurSpectralCA = bUseSpectralLateralCA && (CachedSceneFringeIntensity > UE_KINDA_SMALL_NUMBER);
819 Вызывает InjectionExtension->SetAllowSceneFringe(!bAppliedOurSpectralCA)
823 Объявляет — UTextureRenderTarget2D* RenderTarget = GraphRenderer->GetOrCreateViewRenderTarget(InRenderTargetInitParams, RenderDataIdentifier);
824 Объявляет — FRenderTarget* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
825 Вызывает check(RenderTargetResource)
828 Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
829 Записывает в CameraInfo.bAllowCameraAspectRatio значение true
830 Записывает в CameraInfo.TilingParams.TileSize значение InResolutionInfo.TileSize
831 Записывает в CameraInfo.TilingParams.TileCount значение CurrentTileCount
832 Записывает в CameraInfo.TilingParams.TileIndexes значение CurrentTileIndex
833 Записывает в CameraInfo.TilingParams.OverlapPad значение CurrentTileOverlappedPad
834 Записывает в CameraInfo.SamplingParams.TemporalSampleIndex значение InTimeData.TemporalSampleIndex
835 Записывает в CameraInfo.SamplingParams.TemporalSampleCount значение InTimeData.TemporalSampleCount
836 Записывает в CameraInfo.SamplingParams.SpatialSampleIndex значение 0
837 Записывает в CameraInfo.SamplingParams.SpatialSampleCount значение 1
838 Записывает в CameraInfo.ProjectionMatrixJitterAmount значение FVector2D::ZeroVector
839 Записывает в CameraInfo.bUseCameraManagerPostProcess значение !InResolutionInfo.bRenderAllCameras
841 Объявляет — const FIntPoint OutputResolution = UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(InTimeData.EvaluatedConfig.Get(), InResolutionInfo.CameraAspectRatio);
842 Вызывает ReapplyOverscanPreservingEngineScaling(CameraInfo, InResolutionInfo.OverscanFraction, InResolutionInfo.AccumulatorResolution, OutputResolution)
846 Объявляет — const ESceneCaptureSource SceneCaptureSource = ParentNodeThisFrame->GetDisableToneCurve() ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR;
848 Объявляет — UE::MovieGraph::Rendering::FViewFamilyInitData ViewFamilyInitData;
849 Записывает в ViewFamilyInitData.RenderTarget значение RenderTargetResource
850 Записывает в ViewFamilyInitData.World значение GraphRenderer->GetWorld()
851 Записывает в ViewFamilyInitData.TimeData значение InTimeData
852 Записывает в ViewFamilyInitData.SceneCaptureSource значение SceneCaptureSource
853 Записывает в ViewFamilyInitData.bWorldIsPaused значение false
854 Записывает в ViewFamilyInitData.FrameIndex значение InTimeData.RenderedFrameNumber
855 Записывает в ViewFamilyInitData.AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
856 Записывает в ViewFamilyInitData.ShowFlags значение ParentNodeThisFrame->GetShowFlags()
857 Записывает в ViewFamilyInitData.ViewModeIndex значение ParentNodeThisFrame->GetViewModeIndex()
858 Записывает в ViewFamilyInitData.ProjectionMode значение CameraInfo.ViewInfo.ProjectionMode
863 Если (ParentNodeThisFrame->GetEnableHistoryPerTile() && ParentNodeThisFrame->GetEnablePageToSystemMemory())
865   Если (FSceneViewStateReference* InjectionRef = InjectionViewStates.Find(CurrentTileIndex))
867     Если (FSceneViewStateInterface* InjectionViewState = InjectionRef->GetReference())
869       Вызывает InjectionViewState->SystemMemoryMirrorRestore(SystemMemoryMirror.Get())
874 Записывает в bInInjectionPass значение true
875 Объявляет — FCreateViewResult ViewResult = CreateConfiguredView(CameraInfo, ViewFamilyInitData, BackbufferResolution, AccumulatorResolution, ParentNodeThisFrame, CurrentTileIndex.X, CurrentTileIndex.Y);
876 Записывает в bInInjectionPass значение false
878 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = ViewResult.ViewFamily;
879 Объявляет — FSceneView* View = ViewResult.View;
881 Если (!View)
883   Вызывает InjectionExtension.Reset()
884   Вызывает UE_LOGF(LogAccumulationDOFMRG, Error, "Failed to create view for injection pass")
885   Завершает вызов без значения
892 Если (!InjectionStatesInitialized.Contains(CurrentTileIndex))
894   Записывает в View->bCameraCut значение true
895   Вызывает InjectionStatesInitialized.Add(CurrentTileIndex)
899 Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, nullptr, GraphRenderer->GetWorld(), GraphRenderer->GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
900 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
906 Вызывает ENQUEUE_RENDER_COMMAND(TransitionInjectionRTToSRV)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) mutable { RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
913 Если (ParentNodeThisFrame->GetEnableHistoryPerTile() && ParentNodeThisFrame->GetEnablePageToSystemMemory())
915   Если (FSceneViewStateReference* InjectionRef = InjectionViewStates.Find(CurrentTileIndex))
917     Если (FSceneViewStateInterface* InjectionViewState = InjectionRef->GetReference())
919       Вызывает InjectionViewState->SystemMemoryMirrorBackup(SystemMemoryMirror.Get())
924 Вызывает InjectionExtension.Reset()
927 Объявляет — UE::MovieGraph::FMovieGraphSampleState SampleState;
929 Объявляет — FMovieGraphTraversalContext UpdatedTraversalContext = InFrameTraversalContext;
930 Записывает в UpdatedTraversalContext.Time значение InTimeData
931 Записывает в UpdatedTraversalContext.Time.SpatialSampleIndex значение 0
932 Записывает в UpdatedTraversalContext.Time.SpatialSampleCount значение 1
933 Записывает в UpdatedTraversalContext.RenderDataIdentifier значение RenderDataIdentifier
935 Объявляет — const bool bHasTiles = (CurrentTileCount.X * CurrentTileCount.Y) > 1;
936 Объявляет — const bool bIsLastTile = (CurrentTileIndex == CurrentTileCount - FIntPoint(1, 1));
937 Объявляет — const FIntPoint OverlappedOffset = FIntPoint( CurrentTileIndex.X * InResolutionInfo.TileSize.X - CurrentTileOverlappedPad.X, CurrentTileIndex.Y * InResolutionInfo.TileSize.Y - CurrentTileOverlappedPad.Y);
941 Записывает в SampleState.TraversalContext значение MoveTemp(UpdatedTraversalContext)
942 Записывает в SampleState.OverscannedResolution значение AccumulatorResolution
943 Записывает в SampleState.UnpaddedTileSize значение InResolutionInfo.TileSize
944 Записывает в SampleState.BackbufferResolution значение BackbufferResolution
945 Записывает в SampleState.AccumulatorResolution значение AccumulatorResolution
946 Записывает в SampleState.bWriteSampleToDisk значение false
947 Записывает в SampleState.bRequiresAccumulator значение InTimeData.bRequiresAccumulator || bHasTiles
948 Записывает в SampleState.bFetchFromAccumulator значение InTimeData.bIsLastTemporalSampleForFrame && bIsLastTile
949 Записывает в SampleState.OverlappedPad значение CurrentTileOverlappedPad
950 Записывает в SampleState.OverlappedOffset значение OverlappedOffset
951 Записывает в SampleState.OverlappedSubpixelShift значение FVector2D(0.5, 0.5)
952 Записывает в SampleState.OverscanFraction значение CameraInfo.ViewInfo.GetOverscan()
953 Записывает в SampleState.CropRectangle значение InResolutionInfo.AccumulatorResolutionCropRect
954 Записывает в SampleState.bAllowOCIO значение ParentNodeThisFrame->GetAllowOCIO()
955 Записывает в SampleState.bForceLosslessCompression значение ParentNodeThisFrame->GetForceLosslessCompression()
956 Записывает в SampleState.bAllowsCompositing значение ParentNodeThisFrame->GetAllowsCompositing()
957 Записывает в SampleState.bIsBeautyPass значение true
958 Записывает в SampleState.SceneCaptureSource значение SceneCaptureSource
959 Записывает в SampleState.CompositingSortOrder значение 10
960 Записывает в SampleState.RenderLayerIndex значение LayerData.LayerIndex
963 Вызывает ApplyMovieGraphOverridesToSampleState(SampleState)
964 Вызывает WritePerViewMetadata(SampleState.AdditionalFileMetadata, *View, ViewResult.SceneViewInitOptions, CameraInfo, RenderDataIdentifier)
968 Объявляет — const FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(RenderDataIdentifier);
969 Объявляет — const int32 ActualNumSamples = ApertureSampler ? ApertureSampler->GetActualNumSamples() : 0;
970 Вызывает SampleState.AdditionalFileMetadata.Add( FString::Printf(TEXT("%s/accumulationDof/numSamples"), *MetadataPrefix), FString::FromInt(ActualNumSamples))
972 Вызывает SampleState.AdditionalFileMetadata.Add( FString::Printf(TEXT("%s/accumulationDof/splatSize"), *MetadataPrefix), FString::SanitizeFloat(GetEffectiveDOFSplatSize()))
976 Вызывает PostRendererSubmission(SampleState, InRenderTargetInitParams, Canvas, CameraInfo)
983 Вызывает FlushRenderingCommands()
```

<a id="sym-826718"></a>

## FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit::__anon970637af0202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 908 · function

```
FMovieGraphAccumulationDOFPass::RenderInjectionAndSubmit::__anon970637af0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [RenderTargetResource]
909 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-826719"></a>

## FMovieGraphAccumulationDOFPass::BuildSamplerConfig

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 986 · function

```
AccumulationDOF::FApertureSamplerConfig FMovieGraphAccumulationDOFPass::BuildSamplerConfig(UMovieGraphEvaluatedConfig * InEvaluatedConfig) const
```

AST · строки 986–1023

```
988 Объявляет — AccumulationDOF::FApertureSamplerConfig Config;
990 Записывает в Config.World значение GetRenderer()->GetWorld()
993 Объявляет — const FResolutionAndCameraInfo ResolutionAndCameraInfo = GetResolutionAndCameraInfo(InEvaluatedConfig);
994 Записывает в Config.Resolution значение ResolutionAndCameraInfo.BackbufferResolution
995 Записывает в Config.OverscanFraction значение ResolutionAndCameraInfo.OverscanFraction
998 Записывает в Config.Mode значение AccumulationDOF::EApertureSamplerMode::OneShot
1001 Если (CachedDOFComponent.IsValid())
1003   Записывает в Config.NumSamples значение CachedDOFComponent->NumSamples
1004   Записывает в Config.SamplingPattern значение CachedDOFComponent->SamplingPattern
1005   Записывает в Config.DOFSplatSize значение CachedDOFComponent->DOFSplatSize
1006   Записывает в Config.AxialChromaticAberrationIntensity значение CachedDOFComponent->AxialChromaticAberrationIntensity
1007   Записывает в Config.AxialChromaticAberrationNumBands значение CachedDOFComponent->AxialChromaticAberrationNumBands
1008   Записывает в Config.bSpectralLateralChromaticAberration значение CachedDOFComponent->bSpectralLateralChromaticAberration
1009   Записывает в Config.SphericalAberration значение CachedDOFComponent->SphericalAberration
1010   Записывает в Config.ComaAberration значение CachedDOFComponent->ComaAberration
1011   Записывает в Config.BokehTexture значение CachedDOFComponent->BokehTexture
1012   Записывает в Config.bEnableBokehTexture значение CachedDOFComponent->bEnableBokehTexture
1013   Записывает в Config.WeightChannel значение CachedDOFComponent->WeightChannel
1014   Записывает в Config.TintStrength значение CachedDOFComponent->TintStrength
1015   Записывает в Config.BokehEdgeSoftness значение CachedDOFComponent->BokehEdgeSoftness
1016   Записывает в Config.TemporalHistoryMode значение CachedDOFComponent->TemporalHistoryMode
1017   Записывает в Config.bUseJitterAA значение CachedDOFComponent->bUseJitterAA
1020 Записывает в Config.ViewModeIndex значение VMI_Lit
1022 Возвращает Config
```

<a id="sym-826720"></a>

## FMovieGraphAccumulationDOFPass::BuildCameraState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 1025 · function

```
AccumulationDOF::FApertureSamplerCameraState FMovieGraphAccumulationDOFPass::BuildCameraState() const
```

AST · строки 1025–1041

```
1027 Объявляет — AccumulationDOF::FApertureSamplerCameraState State;
1029 Записывает в State.CineCameraComponent значение CachedCineCameraComponent
1031 Если (CachedCineCameraComponent.IsValid())
1033   Записывает в State.CameraLocation значение CachedCineCameraComponent->GetComponentLocation()
1034   Записывает в State.CameraRotation значение CachedCineCameraComponent->GetComponentRotation()
1035   Записывает в State.bInitialized значение true
1038 Записывает в State.SceneFringeIntensity значение CachedSceneFringeIntensity
1040 Возвращает State
```

<a id="sym-826721"></a>

## FMovieGraphAccumulationDOFPass::InitializeSampler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 1043 · function

```
void FMovieGraphAccumulationDOFPass::InitializeSampler(UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

AST · строки 1043–1068

```
1046 Записывает в CachedCineCameraComponent значение FindCineCameraComponent()
1047 Вызывает FindAccumulationDOFComponent()
1050 Объявляет — const AccumulationDOF::FApertureSamplerConfig Config = BuildSamplerConfig(InEvaluatedConfig);
1051 Объявляет — const AccumulationDOF::FApertureSamplerCameraState CameraState = BuildCameraState();
1054 Записывает в ApertureSampler значение NewObject<UApertureSampler>(WeakGraphRenderer.Get())
1056 Если (!ApertureSampler->Initialize(Config, CameraState))
1058   Вызывает UE_LOGF(LogAccumulationDOFMRG, Error, "Failed to initialize ApertureSampler")
1060   Вызывает ApertureSampler->Shutdown()
1061   Записывает в ApertureSampler значение nullptr
1063 Иначе
1065   Записывает в CachedActualNumSamples значение ApertureSampler->GetActualNumSamples()
1066   Записывает в CachedEffectiveDOFSplatSize значение Config.DOFSplatSize
```

<a id="sym-826722"></a>

## FMovieGraphAccumulationDOFPass::FindCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 1070 · function

```
UCineCameraComponent * FMovieGraphAccumulationDOFPass::FindCineCameraComponent() const
```

AST · строки 1070–1081

```
1072 Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
1074 Объявляет — const ACineCameraActor* CineCameraActor = Cast<ACineCameraActor>(CameraInfo.ViewActor);
1075 Если (!CineCameraActor)
1077   Возвращает nullptr
1080 Возвращает CineCameraActor->GetCineCameraComponent()
```

<a id="sym-826723"></a>

## FMovieGraphAccumulationDOFPass::FindAccumulationDOFComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 1083 · function

```
UAccumulationDOFComponent * FMovieGraphAccumulationDOFPass::FindAccumulationDOFComponent()
```

AST · строки 1083–1106

```
1085 Если (CachedDOFComponent.IsValid())
1087   Возвращает CachedDOFComponent.Get()
1090 Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
1092 Объявляет — const ACineCameraActor* CineCameraActor = Cast<ACineCameraActor>(CameraInfo.ViewActor);
1093 Если (!CineCameraActor)
1095   Вызывает UE_LOGF(LogAccumulationDOFMRG, Warning, "FindAccumulationDOFComponent: No CineCameraActor available")
1096   Возвращает nullptr
1099 Объявляет — UAccumulationDOFComponent* DOFComponent = CineCameraActor->FindComponentByClass<UAccumulationDOFComponent>();
1100 Если (DOFComponent)
1102   Записывает в CachedDOFComponent значение DOFComponent
1105 Возвращает DOFComponent
```

<a id="sym-826724"></a>

## FMovieGraphAccumulationDOFPass::GetEffectiveDOFSplatSize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/MovieGraphAccumulationDOFPass.cpp, строка 1108 · function

```
float FMovieGraphAccumulationDOFPass::GetEffectiveDOFSplatSize() const
```

AST · строки 1108–1117

```
1110 Если (CachedDOFComponent.IsValid())
1112   Возвращает CachedDOFComponent->DOFSplatSize
1116 Возвращает 0.125f
```

<a id="sym-826725"></a>

## FAccumulationDOFSVESettings::FromCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 22 · function

```
FAccumulationDOFSVESettings FAccumulationDOFSVESettings::FromCineCameraComponent(UCineCameraComponent * CineCamera)
```

AST · строки 22–28

```
24 Объявляет — FAccumulationDOFSVESettings OutSettings;
25 Записывает в OutSettings.CineCameraComponent значение CineCamera
27 Возвращает OutSettings
```

<a id="sym-826726"></a>

## FAccumulationDOFSceneViewExtension::FAccumulationDOFSceneViewExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 30 · function

```
FAccumulationDOFSceneViewExtension::FAccumulationDOFSceneViewExtension(UTextureRenderTarget2D * InRenderTarget,EAccumulationDOFSVEMode InMode,const FAccumulationDOFSVESettings & InSettings)
```

AST · строки 30–38

```
34 Инициализирует — : Mode(InMode) , RenderTarget(InRenderTarget) , Settings(InSettings)
37 Пустое тело функции.
```

<a id="sym-826727"></a>

## FAccumulationDOFSceneViewExtension::SetDOFSplatsSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 40 · function

```
void FAccumulationDOFSceneViewExtension::SetDOFSplatsSettings(float InFStop,float InFocusDistanceCm,float InSensorWidthMm,float InSqueezeFactor,bool bInForceNeutralBokeh)
```

AST · строки 40–47

```
42 Записывает в DOFSplatsFStop значение InFStop
43 Записывает в DOFSplatsFocusDistanceCm значение InFocusDistanceCm
44 Записывает в DOFSplatsSensorWidthMm значение InSensorWidthMm
45 Записывает в DOFSplatsSqueezeFactor значение InSqueezeFactor
46 Записывает в bDOFSplatsForceNeutralBokeh значение bInForceNeutralBokeh
```

<a id="sym-826728"></a>

## FAccumulationDOFSceneViewExtension::SetupView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 49 · function

```
void FAccumulationDOFSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 49–121

```
53 Объявляет — UCineCameraComponent* CineCamera = Settings.CineCameraComponent.Get();
55 Если (CineCamera)
57   Объявляет — FMinimalViewInfo DesiredView;
58   Вызывает CineCamera->GetCameraView(0.0f, DesiredView)
60   Вызывает InView.OverridePostProcessSettings(DesiredView.PostProcessSettings, DesiredView.PostProcessBlendWeight)
65 Если (Mode == EAccumulationDOFSVEMode::Inject || Mode == EAccumulationDOFSVEMode::InjectViaTemporalUpscaler)
68   Вызывает const_cast<FSceneViewFamily*>(InView.Family)->EngineShowFlags.SetDepthOfField(false)
71   Если (!bAllowSceneFringe)
73     Записывает в InView.FinalPostProcessSettings.SceneFringeIntensity значение 0.0f
77   Если (Mode == EAccumulationDOFSVEMode::InjectViaTemporalUpscaler)
80     Записывает в InView.AntiAliasingMethod значение EAntiAliasingMethod::AAM_TemporalAA
81     Записывает в InView.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
84 Иначе
88   Записывает в CapturedSceneFringeIntensity значение InView.FinalPostProcessSettings.SceneFringeIntensity
90   Записывает в InView.FinalPostProcessSettings.SceneFringeIntensity значение 0.0f
92   Если (DOFSplatsFStop > UE_KINDA_SMALL_NUMBER)
96     Объявляет — const float CameraFStop = InView.FinalPostProcessSettings.DepthOfFieldFstop;
97     Объявляет — const bool bManualExposure = (InView.FinalPostProcessSettings.AutoExposureMethod == EAutoExposureMethod::AEM_Manual);
99     Если (bManualExposure && InView.FinalPostProcessSettings.AutoExposureApplyPhysicalCameraExposure && CameraFStop > UE_KINDA_SMALL_NUMBER)
101       Объявляет — const float ExposureCompensation = 2.0f * FMath::Log2(DOFSplatsFStop / CameraFStop);
102       Обновляет InView.FinalPostProcessSettings.AutoExposureBias операцией += с ExposureCompensation
105     Записывает в InView.FinalPostProcessSettings.DepthOfFieldFstop значение DOFSplatsFStop
106     Записывает в InView.FinalPostProcessSettings.DepthOfFieldFocalDistance значение DOFSplatsFocusDistanceCm
107     Записывает в InView.FinalPostProcessSettings.DepthOfFieldSensorWidth значение DOFSplatsSensorWidthMm
108     Записывает в InView.FinalPostProcessSettings.DepthOfFieldSqueezeFactor значение DOFSplatsSqueezeFactor
111     Если (bDOFSplatsForceNeutralBokeh)
113       Записывает в InView.FinalPostProcessSettings.DepthOfFieldPetzvalBokeh значение 0.0f
114       Записывает в InView.FinalPostProcessSettings.DepthOfFieldPetzvalBokehFalloff значение 0.0f
115       Записывает в InView.FinalPostProcessSettings.DepthOfFieldBladeCount значение 16
116       Записывает в InView.FinalPostProcessSettings.DepthOfFieldBarrelRadius значение 0.0f
117       Записывает в InView.FinalPostProcessSettings.DepthOfFieldBarrelLength значение 0.0f
```

<a id="sym-826729"></a>

## FAccumulationDOFSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 123 · function

```
void FAccumulationDOFSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 123–143

```
128 Если (Mode == EAccumulationDOFSVEMode::InjectViaTemporalUpscaler && RenderTarget.IsValid())
130   Объявляет — TRefCountPtr<FRHITexture> RHITexture;
131   Если (FTextureRenderTargetResource* Resource = RenderTarget->GameThread_GetRenderTargetResource())
133     Записывает в RHITexture значение Resource->GetRenderTargetTexture()
136   Объявляет — FAccumulationDOFTemporalUpscaler* Upscaler = new FAccumulationDOFTemporalUpscaler( RHITexture, bDrawProgressBar ? ProgressBarFraction : -1.0f );
141   Вызывает InViewFamily.SetTemporalUpscalerInterface(Upscaler)
```

<a id="sym-826730"></a>

## FAccumulationDOFSceneViewExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 145 · function

```
void FAccumulationDOFSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass Pass,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 145–162

```
151 Если (Mode == EAccumulationDOFSVEMode::InjectViaTemporalUpscaler)
153   Завершает вызов без значения
156 Если (Pass == EPostProcessingPass::MotionBlur)
158   Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw( this, &FAccumulationDOFSceneViewExtension::ProcessAtMotionBlurPass_RenderThread) )
```

<a id="sym-826731"></a>

## FAccumulationDOFSceneViewExtension::ProcessAtMotionBlurPass_RenderThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.cpp, строка 164 · function

```
FScreenPassTexture FAccumulationDOFSceneViewExtension::ProcessAtMotionBlurPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 164–289

```
169 Объявляет — UTextureRenderTarget2D* RenderTargetObj = RenderTarget.Get();
170 Если (!RenderTargetObj)
172   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "AccumulationDOFSVE: No render target available")
173   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
176 Объявляет — FTextureRenderTargetResource* TextureResource = RenderTargetObj->GetRenderTargetResource();
177 Если (!TextureResource)
179   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "AccumulationDOFSVE: No texture resource available")
180   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
184 Объявляет — const FScreenPassTexture SceneColor = FScreenPassTexture::CopyFromSlice( GraphBuilder, InOutInputs.GetInput(EPostProcessMaterialInput::SceneColor) );
188 Если (!SceneColor.IsValid())
190   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "AccumulationDOFSVE: Invalid scene color input")
191   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
194 Объявляет — FRHITexture* RHITexture = TextureResource->GetRenderTargetTexture();
195 Если (!RHITexture)
197   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "AccumulationDOFSVE: Failed to get RHI texture from resource")
198   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
201 Если (Mode == EAccumulationDOFSVEMode::Capture)
205   Объявляет — FIntVector TextureSize = RHITexture->GetSizeXYZ();
208   Объявляет — FRDGTextureRef DestRDG = GraphBuilder.RegisterExternalTexture( CreateRenderTarget(RHITexture, TEXT("AccumulationDOFCaptureTarget")) );
213   Объявляет — FScreenPassRenderTarget DestTarget( DestRDG, FIntRect(0, 0, TextureSize.X, TextureSize.Y), ERenderTargetLoadAction::ENoAction );
221   Вызывает AddDrawTexturePass( GraphBuilder, FScreenPassViewInfo(View), FScreenPassTextureSlice::CreateFromScreenPassTexture(GraphBuilder, SceneColor), DestTarget )
229   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
231 Иначе
238   Объявляет — FRDGTextureRef AccumulatedRDG = GraphBuilder.RegisterExternalTexture( CreateRenderTarget(RHITexture, TEXT("AccumulationDOFAccumulated")) );
243   Объявляет — FScreenPassRenderTarget Output = InOutInputs.OverrideOutput;
246   Если (!Output.IsValid())
248     Записывает в Output значение FScreenPassRenderTarget::CreateFromInput( GraphBuilder, SceneColor, View.GetOverwriteLoadAction(), TEXT("AccumulationDOFOutput") )
257   Объявляет — const FIntRect ViewRect = SceneColor.ViewRect;
267   Объявляет — const FLensDistortionLUT& LensDistortionLUT = LensDistortion::GetLUTUnsafe(View);
268   Объявляет — const FLensDistortionLUT* const LUTToApplyInShader = (LensDistortion::GetPassLocationUnsafe(View) == LensDistortion::EPassLocation::TSR) ? &LensDistortionLUT : nullptr;
273   Вызывает AccumulationDOF::InjectToSceneColor( GraphBuilder, AccumulatedRDG, Output.Texture, ViewRect, ProgressBarFraction, bDrawProgressBar, /*OverscanFraction=*/0.0f, /*bDrawPreviewLabel=*/false, /*bIsFrozen=*/false, /*bApplyAspectFit=*/false, LUTToApplyInShader )
287   Возвращает MoveTemp(Output)
```

<a id="sym-826732"></a>

## FAccumulationDOFSVESettings::FromCineCameraComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 40 · prototype

```
FAccumulationDOFSVESettings FAccumulationDOFSVESettings::FromCineCameraComponent(UCineCameraComponent * CineCamera)
```

[Разбор связанной реализации](symbols-0827.md#sym-826725)

Комментарий исходника

```
Create settings from a CineCameraComponent.
```

<a id="sym-826733"></a>

## FAccumulationDOFSceneViewExtension::FAccumulationDOFSceneViewExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 64 · prototype

```
FAccumulationDOFSceneViewExtension::FAccumulationDOFSceneViewExtension(UTextureRenderTarget2D * InRenderTarget,EAccumulationDOFSVEMode InMode,const FAccumulationDOFSVESettings & InSettings=FAccumulationDOFSVESettings ())
```

[Разбор связанной реализации](symbols-0827.md#sym-826726)

Комментарий исходника

```
@param InRenderTarget - The render target (dst in Capture mode, src in Inject modes)
@param InMode         - The operating mode
@param InSettings     - Optional camera/post-process settings (empty = no PP override)
```

<a id="sym-826734"></a>

## FAccumulationDOFSceneViewExtension::~FAccumulationDOFSceneViewExtension

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 70 · prototype

```
FAccumulationDOFSceneViewExtension::~FAccumulationDOFSceneViewExtension()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826735"></a>

## FAccumulationDOFSceneViewExtension::SetupViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 74 · function

```
void FAccumulationDOFSceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-826736"></a>

## FAccumulationDOFSceneViewExtension::SetupView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 75 · prototype

```
void FAccumulationDOFSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0827.md#sym-826728)

<a id="sym-826737"></a>

## FAccumulationDOFSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 76 · prototype

```
void FAccumulationDOFSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0827.md#sym-826729)

<a id="sym-826738"></a>

## FAccumulationDOFSceneViewExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 78 · prototype

```
void FAccumulationDOFSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass Pass,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0827.md#sym-826730)

<a id="sym-826739"></a>

## FAccumulationDOFSceneViewExtension::GetPriority

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 84 · function

```
int32 FAccumulationDOFSceneViewExtension::GetPriority() const
```

AST · строки 84–87

```
86 Возвращает -10
```

<a id="sym-826740"></a>

## FAccumulationDOFSceneViewExtension::GetMode

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 92 · function

```
EAccumulationDOFSVEMode FAccumulationDOFSceneViewExtension::GetMode() const
```

AST · строки 92–95

```
94 Возвращает Mode
```

<a id="sym-826741"></a>

## FAccumulationDOFSceneViewExtension::SetDOFSplatsSettings

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 106 · prototype

```
void FAccumulationDOFSceneViewExtension::SetDOFSplatsSettings(float InFStop,float InFocusDistanceCm,float InSensorWidthMm,float InSqueezeFactor,bool bInForceNeutralBokeh=false)
```

[Разбор связанной реализации](symbols-0827.md#sym-826727)

Комментарий исходника

```
Set DOFSplats parameters for the current sample.

@param InFStop              - FStop for DOFSplats (0 = disabled)
@param InFocusDistanceCm    - Focus distance in cm
@param InSensorWidthMm      - Sensor width in mm
@param InSqueezeFactor      - Anamorphic squeeze factor
@param bInForceNeutralBokeh - If true, forces petzval=0, circular aperture, and no cat's eye
```

<a id="sym-826742"></a>

## FAccumulationDOFSceneViewExtension::SetAllowSceneFringe

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 113 · function

```
void FAccumulationDOFSceneViewExtension::SetAllowSceneFringe(bool bAllow)
```

Выполняет присваивание bAllowSceneFringe из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в bAllowSceneFringe значение bAllow
```

<a id="sym-826743"></a>

## FAccumulationDOFSceneViewExtension::SetProgressBar

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 124 · function

```
void FAccumulationDOFSceneViewExtension::SetProgressBar(float InProgress)
```

AST · строки 124–128

```
126 Записывает в ProgressBarFraction значение InProgress
127 Записывает в bDrawProgressBar значение true
```

<a id="sym-826744"></a>

## FAccumulationDOFSceneViewExtension::GetProgressBarFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 131 · function

```
float FAccumulationDOFSceneViewExtension::GetProgressBarFraction() const
```

AST · строки 131–134

```
133 Возвращает ProgressBarFraction
```

<a id="sym-826745"></a>

## FAccumulationDOFSceneViewExtension::ShouldDrawProgressBar

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 137 · function

```
bool FAccumulationDOFSceneViewExtension::ShouldDrawProgressBar() const
```

AST · строки 137–140

```
139 Возвращает bDrawProgressBar
```

<a id="sym-826746"></a>

## FAccumulationDOFSceneViewExtension::GetCapturedSceneFringeIntensity

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 143 · function

```
float FAccumulationDOFSceneViewExtension::GetCapturedSceneFringeIntensity() const
```

AST · строки 143–146

```
145 Возвращает CapturedSceneFringeIntensity
```

<a id="sym-826747"></a>

## FAccumulationDOFSceneViewExtension::ProcessAtMotionBlurPass_RenderThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFSceneViewExtension.h, строка 155 · prototype

```
FScreenPassTexture FAccumulationDOFSceneViewExtension::ProcessAtMotionBlurPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0827.md#sym-826731)

Комментарий исходника

```
Callback for the MotionBlur post-processing pass (@todo possibly move to before)

In Capture mode: copies scene color to target RT
In Inject mode: replaces scene color with accumulated texture
```

<a id="sym-826748"></a>

## FAccumulationDOFTemporalUpscaler::FAccumulationDOFTemporalUpscaler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.cpp, строка 11 · function

```
FAccumulationDOFTemporalUpscaler::FAccumulationDOFTemporalUpscaler(TRefCountPtr<FRHITexture> InAccumulatedRHITexture,float InProgressBarFraction)
```

AST · строки 11–15

```
12 Инициализирует — : AccumulatedRHITexture(InAccumulatedRHITexture) , ProgressBarFraction(InProgressBarFraction)
14 Пустое тело функции.
```

<a id="sym-826749"></a>

## FAccumulationDOFTemporalUpscaler::AddPasses

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.cpp, строка 17 · function

```
UE::Renderer::Private::ITemporalUpscaler::FOutputs FAccumulationDOFTemporalUpscaler::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

AST · строки 17–77

```
22 Объявляет — const FIntRect OutputViewRect = Inputs.OutputViewRect;
25 Если (!AccumulatedRHITexture || OutputViewRect.Width() <= 0 || OutputViewRect.Height() <= 0 || !Inputs.SceneColor.IsValid() || Inputs.SceneColor.Texture == nullptr)
29   Объявляет — FOutputs Outputs;
30   Записывает в Outputs.FullRes значение Inputs.SceneColor
31   Записывает в Outputs.NewHistory значение MakeRefCount<FHistory>()
32   Возвращает Outputs
35 Объявляет — FRDGTextureRef AccumulatedRDG = GraphBuilder.RegisterExternalTexture( CreateRenderTarget(AccumulatedRHITexture.GetReference(), TEXT("AccumulationDOFAccumulated")) );
39 Объявляет — const FIntPoint OutputExtent = Inputs.SceneColor.Texture->Desc.Extent;
40 Объявляет — const EPixelFormat OutputFormat = Inputs.SceneColor.Texture->Desc.Format;
42 Объявляет — FRDGTextureDesc OutputDesc = FRDGTextureDesc::Create2D( OutputExtent, OutputFormat, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource );
49 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(OutputDesc, TEXT("AccumulationDOFUpscalerOutput"));
51 Объявляет — const bool bDrawProgressBar = ProgressBarFraction >= 0.0f;
58 Вызывает InjectToSceneColor( GraphBuilder, AccumulatedRDG, OutputTexture, OutputViewRect, ProgressBarFraction, bDrawProgressBar, /*OverscanFraction=*/0.0f, /*bDrawPreviewLabel=*/false, /*bIsFrozen=*/false, /*bApplyAspectFit=*/false )
71 Объявляет — FOutputs Outputs;
73 Записывает в Outputs.FullRes значение FScreenPassTexture(OutputTexture, OutputViewRect)
74 Записывает в Outputs.NewHistory значение MakeRefCount<FHistory>()
76 Возвращает Outputs
```

<a id="sym-826750"></a>

## FAccumulationDOFTemporalUpscaler::Fork_GameThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.cpp, строка 79 · function

```
UE::Renderer::Private::ITemporalUpscaler * FAccumulationDOFTemporalUpscaler::Fork_GameThread(const FSceneViewFamily & ViewFamily) const
```

AST · строки 79–83

```
82 Возвращает new FAccumulationDOFTemporalUpscaler(AccumulatedRHITexture, ProgressBarFraction)
```

<a id="sym-826751"></a>

## FAccumulationDOFTemporalUpscaler::FHistory::GetDebugName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 32 · function

```
const TCHAR * FAccumulationDOFTemporalUpscaler::FHistory::GetDebugName() const
```

Возвращает результат GetUpscalerDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetUpscalerDebugName()
```

<a id="sym-826752"></a>

## FAccumulationDOFTemporalUpscaler::FHistory::GetGPUSizeBytes

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 37 · function

```
uint64 FAccumulationDOFTemporalUpscaler::FHistory::GetGPUSizeBytes() const
```

AST · строки 37–40

```
39 Возвращает 0
```

<a id="sym-826753"></a>

## FAccumulationDOFTemporalUpscaler::FHistory::AddRef

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 42 · function

```
void FAccumulationDOFTemporalUpscaler::FHistory::AddRef() const
```

AST · строки 42–45

```
44 Вызывает TRefCountingMixin<FHistory>::AddRef()
```

<a id="sym-826754"></a>

## FAccumulationDOFTemporalUpscaler::FHistory::Release

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 47 · function

```
FReturnedRefCountValue FAccumulationDOFTemporalUpscaler::FHistory::Release() const
```

AST · строки 47–50

```
49 Возвращает TRefCountingMixin<FHistory>::Release()
```

<a id="sym-826755"></a>

## FAccumulationDOFTemporalUpscaler::FHistory::GetRefCount

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 52 · function

```
FReturnedRefCountValue FAccumulationDOFTemporalUpscaler::FHistory::GetRefCount() const
```

AST · строки 52–55

```
54 Возвращает TRefCountingMixin<FHistory>::GetRefCount()
```

<a id="sym-826756"></a>

## FAccumulationDOFTemporalUpscaler::GetUpscalerDebugName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 59 · function

```
const TCHAR * FAccumulationDOFTemporalUpscaler::GetUpscalerDebugName()
```

Возвращает результат TEXT с аргументами "AccumulationDOF". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("AccumulationDOF")
```

<a id="sym-826757"></a>

## FAccumulationDOFTemporalUpscaler::FAccumulationDOFTemporalUpscaler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 64 · prototype

```
FAccumulationDOFTemporalUpscaler::FAccumulationDOFTemporalUpscaler(TRefCountPtr<FRHITexture> InAccumulatedRHITexture,float InProgressBarFraction=-1.0f)
```

[Разбор связанной реализации](symbols-0827.md#sym-826748)

<a id="sym-826758"></a>

## FAccumulationDOFTemporalUpscaler::~FAccumulationDOFTemporalUpscaler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 66 · prototype

```
FAccumulationDOFTemporalUpscaler::~FAccumulationDOFTemporalUpscaler()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826759"></a>

## FAccumulationDOFTemporalUpscaler::GetDebugName

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 69 · function

```
const TCHAR * FAccumulationDOFTemporalUpscaler::GetDebugName() const
```

Возвращает результат GetUpscalerDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает GetUpscalerDebugName()
```

<a id="sym-826760"></a>

## FAccumulationDOFTemporalUpscaler::AddPasses

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 77 · prototype

```
FOutputs FAccumulationDOFTemporalUpscaler::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826749)

Комментарий исходника

```
Add the injection pass to the render graph.
```

<a id="sym-826761"></a>

## FAccumulationDOFTemporalUpscaler::GetMinUpsampleResolutionFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 82 · function

```
float FAccumulationDOFTemporalUpscaler::GetMinUpsampleResolutionFraction() const
```

AST · строки 82–85

```
84 Возвращает 1.0f
```

<a id="sym-826762"></a>

## FAccumulationDOFTemporalUpscaler::GetMaxUpsampleResolutionFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 87 · function

```
float FAccumulationDOFTemporalUpscaler::GetMaxUpsampleResolutionFraction() const
```

AST · строки 87–90

```
89 Возвращает 1.0f
```

<a id="sym-826763"></a>

## FAccumulationDOFTemporalUpscaler::Fork_GameThread

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/AccumulationDOFTemporalUpscaler.h, строка 92 · prototype

```
ITemporalUpscaler * FAccumulationDOFTemporalUpscaler::Fork_GameThread(const class FSceneViewFamily & ViewFamily) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826750)

<a id="sym-826764"></a>

## UApertureSampler::UApertureSampler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 143 · function

```
UApertureSampler::UApertureSampler()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-826765"></a>

## UApertureSampler::Initialize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 147 · function

```
bool UApertureSampler::Initialize(const FApertureSamplerConfig & InConfig,const FApertureSamplerCameraState & InCameraState)
```

AST · строки 147–228

```
149 Записывает в Config значение InConfig
150 Записывает в CameraState значение InCameraState
151 Записывает в BokehTextureRef значение Config.BokehTexture
155 Если (!Config.World.IsValid())
157   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::Initialize: World is null")
158   Возвращает false
161 Если (Config.NumSamples < 1)
163   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::Initialize: NumSamples must be >= 1")
164   Возвращает false
167 Если (Config.Resolution.X < 64 || Config.Resolution.Y < 64)
169   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::Initialize: Invalid resolution")
170   Возвращает false
173 Вызывает SetupRenderTargets()
175 Если (!SampleRT || !AccumA || !AccumB || !PrefilterRT)
177   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::Initialize: Failed to create render targets")
178   Возвращает false
181 Вызывает InitializeRenderer()
183 Если (!Renderer || !Renderer->IsInitialized())
185   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::Initialize: Failed to initialize renderer")
186   Возвращает false
189 Вызывает GenerateApertureOffsets()
192 Если (Progress.ActualNumSamples == 0 || ApertureOffsetsCm.IsEmpty())
194   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "UApertureSampler::Initialize: Failed to generate aperture samples")
195   Возвращает false
198 Вызывает PrecomputeSpectralWeights()
201 Записывает в Progress.CurrentIteration значение 0
202 Записывает в Progress.TotalIterations значение GetTotalIterations()
203 Записывает в Progress.bComplete значение false
206 Вызывает CacheCurrentState()
207 Записывает в bLastChangeDetectionValid значение true
210 Если (Config.DOFSplatSize > UE_KINDA_SMALL_NUMBER)
212   Объявляет — static IConsoleVariable* DOFGatherResDivisorCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DOF.Gather.ResolutionDivisor"));
213   Если (DOFGatherResDivisorCVar)
215     Записывает в SavedDOFGatherResDivisor значение DOFGatherResDivisorCVar->GetInt()
216     Если (SavedDOFGatherResDivisor != 1)
218       Вызывает DOFGatherResDivisorCVar->Set(1, ECVF_SetByCode)
219       Записывает в bModifiedDOFGatherResDivisor значение true
224 Записывает в bIsInitialized значение true
225 Записывает в bHasValidAccumulatedData значение false
227 Возвращает true
```

<a id="sym-826766"></a>

## UApertureSampler::Shutdown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 230 · function

```
void UApertureSampler::Shutdown()
```

AST · строки 230–267

```
232 Если (Renderer)
234   Вызывает Renderer->Shutdown()
238 Если (bModifiedDOFGatherResDivisor)
240   Объявляет — static IConsoleVariable* DOFGatherResDivisorCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DOF.Gather.ResolutionDivisor"));
241   Если (DOFGatherResDivisorCVar)
243     Вызывает DOFGatherResDivisorCVar->Set(SavedDOFGatherResDivisor, ECVF_SetByCode)
245   Записывает в bModifiedDOFGatherResDivisor значение false
248 Вызывает ApertureOffsetsCm.Empty()
250 Записывает в Progress значение AccumulationDOF::FApertureSamplerProgress()
251 Записывает в TotalSpectralWeightPerChannel значение FVector3f::ZeroVector
252 Записывает в CameraState.SceneFringeIntensity значение 0.0f
254 Если (SampleRT || AccumA || AccumB || PrefilterRT || PostProcessRT)
256   Вызывает FlushRenderingCommands()
259 Записывает в SampleRT значение nullptr
260 Записывает в AccumA значение nullptr
261 Записывает в AccumB значение nullptr
262 Записывает в PrefilterRT значение nullptr
263 Записывает в PostProcessRT значение nullptr
265 Записывает в bIsInitialized значение false
266 Записывает в bHasValidAccumulatedData значение false
```

<a id="sym-826767"></a>

## UApertureSampler::SetupRenderTargets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 269 · function

```
void UApertureSampler::SetupRenderTargets()
```

AST · строки 269–324

```
271 Объявляет — const int32 Width = Config.Resolution.X;
272 Объявляет — const int32 Height = Config.Resolution.Y;
275 Объявляет — ETextureRenderTargetFormat TargetFormat = RTF_RGBA32f;
277 Объявляет — UWorld* World = Config.World.Get();
278 Если (!World)
280   Завершает вызов без значения
284 Объявляет — auto CreateRT = [&](TObjectPtr<UTextureRenderTarget2D>& RT, const TCHAR* Name) -> bool { if (!RT || RT->SizeX != Width || RT->SizeY != Height) { RT = NewObject<UTextureRenderTarget2D>(this, Name); if (RT) { RT->RenderTargetFormat = TargetFormat; RT->ClearColor = FLinearColor::Transparent; RT->bAutoGenerateMips = false; RT->InitAutoFormat(Width, Height); RT->UpdateResourceImmediate(true); } } return RT != nullptr; };
301 Если (!CreateRT(SampleRT, TEXT("AccumulationDOF_SampleRT")))
303   Вызывает UE_LOGF(LogAccumulationDOF, Error, "Failed to create SampleRT")
304   Завершает вызов без значения
307 Если (!CreateRT(AccumA, TEXT("AccumulationDOF_AccumA")))
309   Вызывает UE_LOGF(LogAccumulationDOF, Error, "Failed to create AccumA")
310   Завершает вызов без значения
313 Если (!CreateRT(AccumB, TEXT("AccumulationDOF_AccumB")))
315   Вызывает UE_LOGF(LogAccumulationDOF, Error, "Failed to create AccumB")
316   Завершает вызов без значения
319 Если (!CreateRT(PrefilterRT, TEXT("AccumulationDOF_PrefilterRT")))
321   Вызывает UE_LOGF(LogAccumulationDOF, Error, "Failed to create PrefilterRT")
322   Завершает вызов без значения
```

<a id="sym-826768"></a>

## UApertureSampler::SetupRenderTargets::__anon19de7ff10102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 285 · function

```
bool UApertureSampler::SetupRenderTargets::__anon19de7ff10102(TObjectPtr<UTextureRenderTarget2D>& RT, const TCHAR* Name)
```

Лямбда AST · строки 285–299

```
284 Захват лямбды — [&]
286 Если (!RT || RT->SizeX != Width || RT->SizeY != Height)
288   Записывает в RT значение NewObject<UTextureRenderTarget2D>(this, Name)
289   Если (RT)
291     Записывает в RT->RenderTargetFormat значение TargetFormat
292     Записывает в RT->ClearColor значение FLinearColor::Transparent
293     Записывает в RT->bAutoGenerateMips значение false
294     Вызывает RT->InitAutoFormat(Width, Height)
295     Вызывает RT->UpdateResourceImmediate(true)
298 Возвращает RT != nullptr
```

<a id="sym-826769"></a>

## UApertureSampler::InitializeRenderer

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 326 · function

```
void UApertureSampler::InitializeRenderer()
```

AST · строки 326–363

```
328 Если (!Renderer)
330   Записывает в Renderer значение NewObject<UApertureSamplingRenderer>(this)
334 Вызывает Renderer->Initialize(Config.World.Get(), Config.ExposureViewState)
337 Объявляет — FApertureSamplingConfig RendererConfig;
338 Записывает в RendererConfig.Resolution значение Config.Resolution
339 Записывает в RendererConfig.CaptureSource значение ESceneCaptureSource::SCS_FinalColorHDR
340 Записывает в RendererConfig.bDisableEngineDOF значение true
341 Записывает в RendererConfig.ScreenPercentageFraction значение Config.ScreenPercentage
344 Записывает в RendererConfig.ShowFlags значение FEngineShowFlags(ESFIM_Game)
345 Вызывает RendererConfig.ShowFlags.SetDepthOfField(false)
346 Вызывает RendererConfig.ShowFlags.SetMotionBlur(false)
349 Если (Config.bUseJitterAA)
351   Вызывает RendererConfig.ShowFlags.SetTemporalAA(false)
352   Вызывает RendererConfig.ShowFlags.SetAntiAliasing(false)
354 Иначе
356   Вызывает RendererConfig.ShowFlags.SetTemporalAA(true)
357   Вызывает RendererConfig.ShowFlags.SetAntiAliasing(true)
360 Записывает в RendererConfig.ViewModeIndex значение Config.ViewModeIndex
362 Вызывает Renderer->SetupRenderTargets(RendererConfig)
```

<a id="sym-826770"></a>

## UApertureSampler::GenerateApertureOffsets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 365 · function

```
void UApertureSampler::GenerateApertureOffsets()
```

AST · строки 365–405

```
367 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
368 Если (!CineCam)
370   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::GenerateApertureOffsets: No camera component")
371   Вызывает ApertureOffsetsCm.Empty()
372   Записывает в Progress.ActualNumSamples значение 0
373   Завершает вызов без значения
376 Объявляет — const float FocalLengthMm = CineCam->CurrentFocalLength;
377 Объявляет — const float FStop = CineCam->CurrentAperture;
378 Объявляет — const float ApertureRadiusCm = AccumulationDOFMath::GetApertureRadiusCm(FocalLengthMm, FStop);
380 Выбор ветви — switch (Config.SamplingPattern)
382   Ветка EApertureSamplingPattern::Hexaweb
384     Объявляет — const int32 NumRings = AccumulationDOFMath::ComputeRingCountForSamples(Config.NumSamples);
385     Записывает в Progress.ActualNumSamples значение AccumulationDOFMath::GetRingSampleCount(NumRings)
386     Вызывает AccumulationDOFMath::GenerateApertureSamplesRing(NumRings, ApertureRadiusCm, ApertureOffsetsCm)
387     Вызывает AccumulationDOFMath::ReorderSamplesForPendulum(ApertureOffsetsCm)
389     Выходит из ближайшего цикла или switch — break;
391   Ветка EApertureSamplingPattern::Vogel
392     Записывает в Progress.ActualNumSamples значение Config.NumSamples
393     Вызывает AccumulationDOFMath::GenerateApertureSamplesVogel(Config.NumSamples, ApertureRadiusCm, ApertureOffsetsCm)
394     Вызывает AccumulationDOFMath::ReorderSamplesForPendulum(ApertureOffsetsCm)
395     Выходит из ближайшего цикла или switch — break;
397   Ветка EApertureSamplingPattern::Halton
398   Ветка default
399     Записывает в Progress.ActualNumSamples значение Config.NumSamples
400     Вызывает AccumulationDOFMath::GenerateApertureSamplesHalton(Config.NumSamples, ApertureRadiusCm, ApertureOffsetsCm)
401     Выходит из ближайшего цикла или switch — break;
404 Записывает в Progress.TotalIterations значение GetTotalIterations()
```

<a id="sym-826771"></a>

## UApertureSampler::PrecomputeSpectralWeights

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 407 · function

```
void UApertureSampler::PrecomputeSpectralWeights()
```

AST · строки 407–424

```
409 Записывает в TotalSpectralWeightPerChannel значение FVector3f(0.0f)
411 Объявляет — const int32 EffectiveBands = GetEffectiveBands();
412 Если (EffectiveBands <= 1)
414   Записывает в TotalSpectralWeightPerChannel значение FVector3f(1.0f)
415   Завершает вызов без значения
418 Цикл — for (int32 Band = 0; Band < EffectiveBands; ++Band)
420   Объявляет — const float NormalizedSpectralPosition = static_cast<float>(Band) / static_cast<float>(EffectiveBands - 1);
421   Объявляет — const FVector3f Weight = ComputeSpectralWeight(NormalizedSpectralPosition);
422   Обновляет TotalSpectralWeightPerChannel операцией += с Weight
```

<a id="sym-826772"></a>

## UApertureSampler::UpdateCameraState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 426 · function

```
bool UApertureSampler::UpdateCameraState(const FApertureSamplerCameraState & InCameraState)
```

AST · строки 426–439

```
428 Записывает в CameraState значение InCameraState
432 Если (HasSignificantChanges())
434   Вызывает ResetAccumulation()
435   Возвращает true
438 Возвращает false
```

<a id="sym-826773"></a>

## UApertureSampler::ResetAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 441 · function

```
void UApertureSampler::ResetAccumulation()
```

AST · строки 441–452

```
443 Вызывает ClearAccumulationBuffers()
444 Вызывает CacheCurrentState()
445 Записывает в bLastChangeDetectionValid значение true
448 Вызывает GenerateApertureOffsets()
451 Вызывает PrecomputeSpectralWeights()
```

<a id="sym-826774"></a>

## UApertureSampler::ClearAccumulationBuffers

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 454 · function

```
void UApertureSampler::ClearAccumulationBuffers()
```

AST · строки 454–475

```
456 Записывает в Progress.CurrentIteration значение 0
457 Записывает в Progress.bComplete значение false
458 Записывает в bHasValidAccumulatedData значение false
459 Записывает в AccumulatedWeightSum значение 0.0f
463 Если (UWorld* World = Config.World.Get())
465   Если (AccumA)
467     Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(World, AccumA, FLinearColor::Transparent)
470   Если (AccumB)
472     Вызывает UKismetRenderingLibrary::ClearRenderTarget2D(World, AccumB, FLinearColor::Transparent)
```

<a id="sym-826775"></a>

## UApertureSampler::HasSignificantChanges

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 477 · function

```
bool UApertureSampler::HasSignificantChanges() const
```

AST · строки 477–519

```
479 Если (!bLastChangeDetectionValid)
481   Возвращает false
484 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
486 Если (!CineCam)
488   Возвращает true
493 Объявляет — FTransform CurrentTransform(CameraState.CameraRotation, CameraState.CameraLocation);
495 Если (!CurrentTransform.Equals(LastCameraTransform, 0.01f))
497   Возвращает true
501 Если (!FMath::IsNearlyEqual(CineCam->CurrentFocusDistance, LastFocusDistance, 0.1f))
503   Возвращает true
507 Если (!FMath::IsNearlyEqual(CineCam->CurrentAperture, LastAperture, 0.01f))
509   Возвращает true
513 Если (!FMath::IsNearlyEqual(CineCam->CurrentFocalLength, LastFocalLength, 0.1f))
515   Возвращает true
518 Возвращает false
```

<a id="sym-826776"></a>

## UApertureSampler::CacheCurrentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 521 · function

```
void UApertureSampler::CacheCurrentState()
```

AST · строки 521–532

```
523 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
524 Если (CineCam)
526   Записывает в LastCameraTransform значение FTransform(CameraState.CameraRotation, CameraState.CameraLocation)
527   Записывает в LastFocusDistance значение CineCam->CurrentFocusDistance
528   Записывает в LastAperture значение CineCam->CurrentAperture
529   Записывает в LastFocalLength значение CineCam->CurrentFocalLength
530   Записывает в bLastChangeDetectionValid значение true
```

<a id="sym-826777"></a>

## UApertureSampler::RenderAllSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 534 · function

```
bool UApertureSampler::RenderAllSamples()
```

AST · строки 534–688

```
536 Если (!bIsInitialized)
538   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::RenderAllSamples: Not initialized")
539   Возвращает false
542 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
543 Если (!CineCam)
545   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::RenderAllSamples: No CineCameraComponent")
546   Возвращает false
549 Записывает в Progress.bWasCancelled значение false
551 Объявляет — const int32 TotalIterations = GetTotalIterations();
552 Объявляет — FScopedSlowTask SlowTask(TotalIterations, FText::FromString(TEXT("Rendering Accumulation DOF...")));
553 Вызывает SlowTask.MakeDialog(true)
556 Вызывает ClearAccumulationBuffers()
558 Объявляет — const bool bHasAxialCA = Config.AxialChromaticAberrationIntensity > UE_KINDA_SMALL_NUMBER;
560 Если (bHasAxialCA)
562   Объявляет — const int32 EffectiveBands = GetEffectiveBands();
565   Объявляет — const FVector3f InvTotal( (TotalSpectralWeightPerChannel.X > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.X) : 0.0f, (TotalSpectralWeightPerChannel.Y > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.Y) : 0.0f, (TotalSpectralWeightPerChannel.Z > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.Z) : 0.0f );
571   Объявляет — int32 IterationCount = 0;
572   Цикл — for (int32 SampleIdx = 0; SampleIdx < Progress.ActualNumSamples && !Progress.bWasCancelled; ++SampleIdx)
574     Цикл — for (int32 Band = 0; Band < EffectiveBands; ++Band)
576       Если (SlowTask.ShouldCancel())
578         Записывает в Progress.bWasCancelled значение true
579         Выходит из ближайшего цикла или switch — break;
582       Объявляет — const float NormalizedSpectralPosition = (EffectiveBands == 1) ? 0.5f : static_cast<float>(Band) / static_cast<float>(EffectiveBands - 1);
583       Объявляет — const float FocusDistBand = ComputeSpectralFocusDistance(CineCam->CurrentFocusDistance, NormalizedSpectralPosition);
585       Объявляет — const FVector3f RawWeight = ComputeSpectralWeight(NormalizedSpectralPosition);
586       Объявляет — const FVector3f SpectralWeight = RawWeight * InvTotal;
588       Объявляет — const FVector2f SampleApertureOffsetCm = GetApertureOffset(SampleIdx);
589       Вызывает RenderSample(SampleIdx, SampleApertureOffsetCm, FocusDistBand)
592       Если (Config.bSaveIntermediateSamples)
594         Вызывает SaveSampleImage(IterationCount, Config.OutputDirectory, Config.OutputFilenamePrefix)
597       Вызывает AccumulateSampleInternal(SampleIdx, SampleApertureOffsetCm, SpectralWeight)
599       Операция — IterationCount++
600       Записывает в Progress.CurrentIteration значение IterationCount
601       Вызывает NotifyProgress()
602       Вызывает SlowTask.EnterProgressFrame(1)
605       Если ((IterationCount % AccumulationDOFUtils::UIFlushBatchSize) == 0)
607         Вызывает FlushRenderingCommands()
609       Если ((IterationCount % AccumulationDOFUtils::RenderingMemoryFlushBatchSize) == 0)
611         Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
616   Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
618   Если (Progress.bWasCancelled)
620     Возвращает false
624   Вызывает NormalizeAccumulation(static_cast<float>(Progress.ActualNumSamples))
626 Иначе
629   Цикл — for (int32 SampleIdx = 0; SampleIdx < Progress.ActualNumSamples; ++SampleIdx)
631     Если (SlowTask.ShouldCancel())
633       Записывает в Progress.bWasCancelled значение true
634       Выходит из ближайшего цикла или switch — break;
637     Объявляет — const FVector2f SampleApertureOffsetCm = GetApertureOffset(SampleIdx);
638     Вызывает RenderSample(SampleIdx, SampleApertureOffsetCm)
641     Если (Config.bSaveIntermediateSamples)
643       Вызывает SaveSampleImage(SampleIdx, Config.OutputDirectory, Config.OutputFilenamePrefix)
646     Вызывает AccumulateSampleInternal(SampleIdx, SampleApertureOffsetCm, FVector3f(1.0f))
648     Записывает в Progress.CurrentIteration значение SampleIdx + 1
649     Вызывает NotifyProgress()
650     Вызывает SlowTask.EnterProgressFrame(1)
653     Если (((SampleIdx + 1) % AccumulationDOFUtils::UIFlushBatchSize) == 0)
655       Вызывает FlushRenderingCommands()
657     Если (((SampleIdx + 1) % AccumulationDOFUtils::RenderingMemoryFlushBatchSize) == 0)
659       Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
663   Вызывает AccumulationDOFUtils::ReleaseRenderingMemory()
665   Если (Progress.bWasCancelled)
667     Возвращает false
670   Вызывает NormalizeAccumulation(static_cast<float>(Progress.ActualNumSamples))
673 Записывает в Progress.bComplete значение true
674 Вызывает NotifyProgress()
677 Если (Config.bSaveFinalAccumulation)
679   Вызывает SaveFinalImage(Config.OutputDirectory, Config.OutputFilenamePrefix)
682 Если (OnCompleteDelegate.IsBound())
684   Вызывает OnCompleteDelegate.Execute(AccumA)
687 Возвращает true
```

<a id="sym-826778"></a>

## UApertureSampler::RenderAmortizedSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 690 · function

```
bool UApertureSampler::RenderAmortizedSamples()
```

AST · строки 690–778

```
692 Если (!bIsInitialized)
694   Возвращает false
697 Если (Progress.bComplete)
699   Возвращает false
702 Если (Config.SamplesPerFrame <= 0)
704   Возвращает false
707 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
708 Если (!CineCam)
710   Возвращает false
713 Объявляет — const bool bHasAxialCA = Config.AxialChromaticAberrationIntensity > UE_KINDA_SMALL_NUMBER;
714 Объявляет — const int32 EffectiveBands = GetEffectiveBands();
715 Объявляет — const int32 TotalIterations = GetTotalIterations();
717 Объявляет — const FVector3f InvTotal( (TotalSpectralWeightPerChannel.X > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.X) : 0.0f, (TotalSpectralWeightPerChannel.Y > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.Y) : 0.0f, (TotalSpectralWeightPerChannel.Z > UE_KINDA_SMALL_NUMBER) ? (1.0f / TotalSpectralWeightPerChannel.Z) : 0.0f );
723 Объявляет — int32 SamplesRendered = 0;
725 Цикл с условием — while (SamplesRendered < Config.SamplesPerFrame && Progress.CurrentIteration < TotalIterations)
727   Объявляет — int32 SampleIndex = Progress.CurrentIteration;
728   Объявляет — int32 Band = 0;
729   Объявляет — float NormalizedSpectralPosition = 0.5f;
731   Если (bHasAxialCA)
733     Записывает в SampleIndex значение Progress.CurrentIteration / EffectiveBands
734     Записывает в Band значение Progress.CurrentIteration % EffectiveBands
735     Записывает в NormalizedSpectralPosition значение (EffectiveBands == 1) ? 0.5f : static_cast<float>(Band) / static_cast<float>(EffectiveBands - 1)
738   Если (SampleIndex >= ApertureOffsetsCm.Num())
740     Выходит из ближайшего цикла или switch — break;
743   Объявляет — const FVector2f ApertureOffsetCm = GetApertureOffset(SampleIndex);
745   Объявляет — FVector3f SpectralWeight(1.0f);
746   Объявляет — float FocusDistanceOverride = -1.0f;
748   Если (bHasAxialCA)
750     Записывает в FocusDistanceOverride значение ComputeSpectralFocusDistance(CineCam->CurrentFocusDistance, NormalizedSpectralPosition)
751     Объявляет — const FVector3f RawWeight = ComputeSpectralWeight(NormalizedSpectralPosition);
752     Записывает в SpectralWeight значение RawWeight * InvTotal
755   Вызывает RenderSample(SampleIndex, ApertureOffsetCm, FocusDistanceOverride)
757   Вызывает AccumulateSampleInternal(SampleIndex, ApertureOffsetCm, SpectralWeight)
759   Операция — SamplesRendered++
760   Операция — Progress.CurrentIteration++
763 Вызывает NotifyProgress()
766 Если (Progress.CurrentIteration >= TotalIterations)
768   Вызывает NormalizeAccumulation(static_cast<float>(Progress.ActualNumSamples))
769   Записывает в Progress.bComplete значение true
771   Если (OnCompleteDelegate.IsBound())
773     Вызывает OnCompleteDelegate.Execute(AccumA)
777 Возвращает true
```

<a id="sym-826779"></a>

## UApertureSampler::RenderSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 780 · function

```
void UApertureSampler::RenderSample(int32 SampleIndex,const FVector2f & ApertureOffsetCm,float FocusDistanceOverride)
```

AST · строки 780–809

```
782 Если (!Renderer || !Renderer->IsInitialized())
784   Вызывает UE_LOGF(LogAccumulationDOF, Error, "UApertureSampler::RenderSample: Renderer not initialized")
785   Завершает вызов без значения
788 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
789 Если (!CineCam || !SampleRT)
791   Завершает вызов без значения
795 Объявляет — FApertureSampleParams Params = ComputeSampleParams(SampleIndex, FocusDistanceOverride);
797 Если (Params.SampleIndex == INDEX_NONE)
799   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "RenderSample: Invalid sample params for SampleIndex=%d (projection computation failed)", SampleIndex)
800   Завершает вызов без значения
804 Объявляет — float CapturedSceneFringe = 0.0f;
805 Если (Renderer->RenderSample(Params, SampleRT, CineCam, &CapturedSceneFringe))
807   Записывает в CameraState.SceneFringeIntensity значение CapturedSceneFringe
```

<a id="sym-826780"></a>

## UApertureSampler::ComputeSampleParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 811 · function

```
FApertureSampleParams UApertureSampler::ComputeSampleParams(int32 SampleIndex,float FocusDistanceOverride) const
```

AST · строки 811–917

```
813 Объявляет — FApertureSampleParams Params;
815 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
816 Если (!CineCam)
818   Возвращает Params
822 Объявляет — FMinimalViewInfo CameraView;
823 Вызывает CineCam->GetCameraView(0.0f, CameraView)
825 Объявляет — const FVector2f ApertureOffsetCm = GetApertureOffset(SampleIndex);
828 Объявляет — FMatrix ProjectionMatrix;
829 Если (!ComputeProjectionMatrix(SampleIndex, FocusDistanceOverride, CameraView, ProjectionMatrix))
831   Возвращает Params
835 Объявляет — const float FocalLengthMm = CineCam->CurrentFocalLength;
836 Объявляет — const float FStop = CineCam->CurrentAperture;
837 Объявляет — const float FocalLengthCm = AccumulationDOFMath::MmToCm(FocalLengthMm);
838 Объявляет — const float ApertureRadiusCm = AccumulationDOFMath::GetApertureRadiusCm(FocalLengthMm, FStop);
841 Объявляет — float FocusDistanceCm = (FocusDistanceOverride >= 0.0f) ? FocusDistanceOverride : CineCam->CurrentFocusDistance;
844 Если (Config.SphericalAberration > UE_KINDA_SMALL_NUMBER)
846   Объявляет — const float DeltaZCm = AccumulationDOFMath::ComputeSphericalAberrationShift( ApertureOffsetCm, ApertureRadiusCm, FocalLengthCm, Config.SphericalAberration );
849   Обновляет FocusDistanceCm операцией += с DeltaZCm
850   Записывает в FocusDistanceCm значение FMath::Max(FocusDistanceCm, 1.0f)
853 Объявляет — const float SensorWidthMm = CineCam->Filmback.SensorWidth;
854 Объявляет — const float SensorHeightMm = CineCam->Filmback.SensorHeight;
855 Объявляет — const float SqueezeFactor = CineCam->LensSettings.SqueezeFactor;
858 Объявляет — float DOFSplatsFStop = 0.0f;
859 Если (Config.DOFSplatSize > UE_KINDA_SMALL_NUMBER)
861   Записывает в DOFSplatsFStop значение AccumulationDOFMath::ComputeDOFSplatsFStop(ApertureRadiusCm, FocalLengthMm, Config.DOFSplatSize)
865 Записывает в Params.CameraLocation значение CameraState.CameraLocation
866 Записывает в Params.CameraRotation значение CameraState.CameraRotation
867 Записывает в Params.ApertureOffsetCm значение ApertureOffsetCm
868 Записывает в Params.ProjectionMatrix значение ProjectionMatrix
869 Записывает в Params.FOVDegrees значение CameraView.FOV
870 Записывает в Params.FocalLengthMm значение FocalLengthMm
871 Записывает в Params.FStop значение FStop
872 Записывает в Params.FocusDistanceCm значение FocusDistanceCm
873 Записывает в Params.SensorWidthMm значение SensorWidthMm
874 Записывает в Params.SensorHeightMm значение SensorHeightMm
875 Записывает в Params.SqueezeFactor значение SqueezeFactor
876 Записывает в Params.DOFSplatsFStop значение DOFSplatsFStop
877 Записывает в Params.bForceNeutralBokeh значение true
880 Объявляет — const bool bIsFirstSample = (SampleIndex == 0);
881 Объявляет — const bool bIsLastSample = (SampleIndex == Progress.ActualNumSamples - 1);
883 Выбор ветви — switch (Config.TemporalHistoryMode)
885   Ветка ETemporalHistoryMode::AllSamplesUpdate
886     Записывает в Params.bWorldIsPaused значение false
887     Выходит из ближайшего цикла или switch — break;
889   Ветка ETemporalHistoryMode::FirstSampleOnly
890     Записывает в Params.bWorldIsPaused значение !bIsFirstSample
891     Выходит из ближайшего цикла или switch — break;
893   Ветка ETemporalHistoryMode::NoSamplesUpdate
894     Записывает в Params.bWorldIsPaused значение true
895     Выходит из ближайшего цикла или switch — break;
897   Ветка ETemporalHistoryMode::LastSampleOnly
898     Записывает в Params.bWorldIsPaused значение !bIsLastSample
899     Выходит из ближайшего цикла или switch — break;
901   Ветка default
902     Вызывает checkNoEntry()
903     Выходит из ближайшего цикла или switch — break;
906 Вызывает UE_LOGF(LogAccumulationDOF, Verbose, "ComputeSampleParams[%d]: TemporalHistoryMode=%d, bWorldIsPaused=%d, bIsFirstSample=%d, bIsLastSample=%d", SampleIndex, (int32)Config.TemporalHistoryMode, Params.bWorldIsPaused, bIsFirstSample, bIsLastSample)
909 Записывает в Params.AntiAliasing значение Config.bUseJitterAA ? EAntiAliasingMethod::AAM_None : EAntiAliasingMethod::AAM_TemporalAA
910 Записывает в Params.bEnableMotionBlur значение false
911 Записывает в Params.bUseRayTracing значение true
912 Записывает в Params.SampleIndex значение SampleIndex
913 Записывает в Params.DOFSensorScale значение 1.0f
914 Записывает в Params.bAllowSceneFringe значение false
916 Возвращает Params
```

<a id="sym-826781"></a>

## UApertureSampler::ComputeProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 919 · function

```
bool UApertureSampler::ComputeProjectionMatrix(int32 SampleIndex,float FocusDistanceOverride,const FMinimalViewInfo & InCameraView,FMatrix & OutMatrix) const
```

AST · строки 919–1056

```
926 Записывает в OutMatrix значение FMatrix::Identity
928 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
930 Если (!CineCam)
932   Возвращает false
935 Объявляет — const FVector2f ApertureOffsetCm = GetApertureOffset(SampleIndex);
938 Объявляет — const FQuat CameraQuat = CameraState.CameraRotation.Quaternion();
939 Объявляет — const FVector RightVec = CameraQuat.GetRightVector();
940 Объявляет — const FVector UpVec = CameraQuat.GetUpVector();
941 Объявляет — const FVector ForwardVec = CameraQuat.GetForwardVector();
944 Объявляет — const float FocalLengthMm = CineCam->CurrentFocalLength;
945 Объявляет — const float FocalLengthCm = AccumulationDOFMath::MmToCm(FocalLengthMm);
946 Объявляет — const float ApertureRadiusCm = AccumulationDOFMath::GetApertureRadiusCm(FocalLengthMm, CineCam->CurrentAperture);
948 Объявляет — float FocusDistanceCm = (FocusDistanceOverride >= 0.0f) ? FocusDistanceOverride : CineCam->CurrentFocusDistance;
951 Если (Config.SphericalAberration > UE_KINDA_SMALL_NUMBER)
953   Объявляет — const float DeltaZCm = AccumulationDOFMath::ComputeSphericalAberrationShift( ApertureOffsetCm, ApertureRadiusCm, FocalLengthCm, Config.SphericalAberration );
956   Обновляет FocusDistanceCm операцией += с DeltaZCm
957   Записывает в FocusDistanceCm значение FMath::Max(FocusDistanceCm, 1.0f)
960 Объявляет — const float NearCm = InCameraView.GetFinalPerspectiveNearClipPlane();
961 Объявляет — const float FarCm = NearCm;
967 Объявляет — const float HalfFOVRad = FMath::DegreesToRadians(0.5f * InCameraView.FOV);
968 Объявляет — const float SensorHalfWidthCm = FocalLengthCm * FMath::Tan(HalfFOVRad);
969 Объявляет — const float ViewAspectRatio = FMath::Max(InCameraView.AspectRatio, UE_KINDA_SMALL_NUMBER);
970 Объявляет — const float EffectiveSensorWidthCm = 2.0f * SensorHalfWidthCm;
971 Объявляет — const float EffectiveSensorHeightCm = EffectiveSensorWidthCm / ViewAspectRatio;
974 Объявляет — FVector LocalSensorCorners[4];
975 Вызывает AccumulationDOFMath::ComputeSensorCorners(EffectiveSensorWidthCm, EffectiveSensorHeightCm, FocalLengthCm, LocalSensorCorners)
978 Если (!InCameraView.OffCenterProjectionOffset.IsNearlyZero())
980   Объявляет — const float SensorOffsetXCm = static_cast<float>(InCameraView.OffCenterProjectionOffset.X) * EffectiveSensorWidthCm * 0.5f;
981   Объявляет — const float SensorOffsetYCm = static_cast<float>(InCameraView.OffCenterProjectionOffset.Y) * EffectiveSensorHeightCm * 0.5f;
983   Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
985     Обновляет LocalSensorCorners[CornerIdx].X операцией += с SensorOffsetXCm
986     Обновляет LocalSensorCorners[CornerIdx].Y операцией += с SensorOffsetYCm
991 Объявляет — FVector FocusCorners_ViewSpace[4];
992 Вызывает AccumulationDOFMath::ComputeFocusPlaneCorners(LocalSensorCorners, FocusDistanceCm, FocusCorners_ViewSpace)
995 Объявляет — const FVector SampleLocation = CameraState.CameraLocation + RightVec * ApertureOffsetCm.X + UpVec * ApertureOffsetCm.Y;
998 Объявляет — FVector FocusCorners_World[4];
999 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
1001   Записывает в FocusCorners_World[Idx] значение CameraState.CameraLocation + RightVec * FocusCorners_ViewSpace[Idx].X + UpVec * FocusCorners_ViewSpace[Idx].Y + ForwardVec * FocusCorners_ViewSpace[Idx].Z
1008 Объявляет — FVector FocusCorners_SampleView[4];
1009 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
1011   Объявляет — FVector WorldOffset = FocusCorners_World[Idx] - SampleLocation;
1012   Записывает в FocusCorners_SampleView[Idx] значение FVector( FVector::DotProduct(WorldOffset, RightVec), FVector::DotProduct(WorldOffset, UpVec), FVector::DotProduct(WorldOffset, ForwardVec) )
1021 Объявляет — float Left = FLT_MAX;
1022 Объявляет — float Right = -FLT_MAX;
1023 Объявляет — float Bottom = FLT_MAX;
1024 Объявляет — float Top = -FLT_MAX;
1026 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
1028   Объявляет — const float Z = FocusCorners_SampleView[Idx].Z;
1030   Если (FMath::Abs(Z) < KINDA_SMALL_NUMBER)
1032     Возвращает false
1035   Объявляет — const float Scale = NearCm / Z;
1036   Объявляет — const float X = FocusCorners_SampleView[Idx].X * Scale;
1037   Объявляет — const float Y = FocusCorners_SampleView[Idx].Y * Scale;
1039   Записывает в Left значение FMath::Min(Left, X)
1040   Записывает в Right значение FMath::Max(Right, X)
1041   Записывает в Bottom значение FMath::Min(Bottom, Y)
1042   Записывает в Top значение FMath::Max(Top, Y)
1047 Записывает в OutMatrix значение AccumulationDOFMath::BuildOffAxisProjectionMatrix(Left, Right, Bottom, Top, NearCm, FarCm)
1050 Если (OutMatrix.Equals(FMatrix::Identity))
1052   Возвращает false
1055 Возвращает true
```

<a id="sym-826782"></a>

## UApertureSampler::AccumulateSampleInternal

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1058 · function

```
void UApertureSampler::AccumulateSampleInternal(int32 SampleIndex,const FVector2f & ApertureOffsetCm,const FVector3f & SpectralWeight)
```

AST · строки 1058–1222

```
1064 Если (!SampleRT || !AccumA || !AccumB || !PrefilterRT)
1066   Завершает вызов без значения
1069 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
1071 Если (!CineCam)
1073   Завершает вызов без значения
1077 Объявляет — const bool bPreMedianEnabled = CVarAccumulationDOFPreMedianFilterEnable.GetValueOnGameThread() > 0;
1078 Если (bPreMedianEnabled)
1080   Объявляет — UTextureRenderTarget2D* SampleObj = SampleRT.Get();
1081   Объявляет — UTextureRenderTarget2D* PrefilterObj = PrefilterRT.Get();
1082   Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFPreMedianFilter)( [SampleObj, PrefilterObj](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* SampleResource = SampleObj ? SampleObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* PrefilterResource = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (SampleResource && PrefilterResource) { AccumulationDOF::ApplyMedianFilter(RHICmdList, SampleResource, PrefilterResource); } } )
1096 Объявляет — UTextureRenderTarget2D* PrevAccumObj = AccumA.Get();
1097 Объявляет — UTextureRenderTarget2D* SampleObj = bPreMedianEnabled ? PrefilterRT.Get() : SampleRT.Get();
1098 Объявляет — UTextureRenderTarget2D* OutputObj = AccumB.Get();
1101 Объявляет — const AccumulationDOFUtils::FCameraParams CamParams = AccumulationDOFUtils::ExtractCameraParams(CineCam);
1104 Объявляет — FRHITexture* BokehTextureRHI = nullptr;
1105 Объявляет — FRHISamplerState* BokehSamplerRHI = nullptr;
1106 Объявляет — bool bBokehEnabled = false;
1108 Если (Config.BokehTexture && Config.bEnableBokehTexture)
1110   Если (FTextureResource* BokehResource = Config.BokehTexture->GetResource())
1112     Записывает в BokehTextureRHI значение BokehResource->TextureRHI
1113     Записывает в BokehSamplerRHI значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1114     Записывает в bBokehEnabled значение (BokehTextureRHI != nullptr)
1119 Объявляет — const AccumulationDOFUtils::FBokehShapeParams BokehShape = AccumulationDOFUtils::ComputeBokehShape( CamParams.FStop, CamParams.MinFstop, CamParams.BladeCountRaw );
1124 Объявляет — FAccumulateSampleParams AccumParams;
1126 Записывает в AccumParams.ApertureOffsetCm значение ApertureOffsetCm
1127 Записывает в AccumParams.SpectralWeight значение SpectralWeight
1129 Записывает в AccumParams.ApertureRadiusCm значение CamParams.ApertureRadiusCm
1130 Записывает в AccumParams.SqueezeFactor значение CamParams.SqueezeFactor
1131 Записывает в AccumParams.Petzval значение CamParams.Petzval
1132 Записывает в AccumParams.PetzvalFalloffPower значение CamParams.PetzvalFalloffPower
1133 Записывает в AccumParams.PetzvalExclusionBoxExtents значение CamParams.PetzvalExclusionBoxExtents
1134 Записывает в AccumParams.PetzvalExclusionBoxRadius значение CamParams.PetzvalExclusionBoxRadius
1135 Записывает в AccumParams.BarrelRadiusCm значение CamParams.BarrelRadiusCm
1136 Записывает в AccumParams.BarrelLengthCm значение CamParams.BarrelLengthCm
1137 Записывает в AccumParams.FocalLengthCm значение CamParams.FocalLengthCm
1138 Записывает в AccumParams.FocusDistanceCm значение CamParams.FocusDistanceCm
1139 Записывает в AccumParams.SensorHalfSizeCm значение FVector2f(CamParams.SensorWidthCm * 0.5f, CamParams.SensorHeightCm * 0.5f)
1140 Записывает в AccumParams.ComaStrength значение Config.ComaAberration * 0.1f
1142 Записывает в AccumParams.bBokehEnabled значение bBokehEnabled
1143 Записывает в AccumParams.BokehWeightChannel значение static_cast<int32>(Config.WeightChannel)
1144 Записывает в AccumParams.bUseTint значение Config.TintStrength > KINDA_SMALL_NUMBER
1145 Записывает в AccumParams.TintStrength значение Config.TintStrength
1146 Записывает в AccumParams.BokehEdgeSoftness значение Config.BokehEdgeSoftness
1148 Записывает в AccumParams.BokehShape значение BokehShape.BokehShape
1149 Записывает в AccumParams.DiaphragmBladeCount значение BokehShape.DiaphragmBladeCount
1150 Записывает в AccumParams.DiaphragmRotationRad значение BokehShape.DiaphragmRotationRad
1151 Записывает в AccumParams.CocRadiusToCircumscribedRadius значение BokehShape.CocRadiusToCircumscribedRadius
1152 Записывает в AccumParams.CocRadiusToIncircleRadius значение BokehShape.CocRadiusToIncircleRadius
1153 Записывает в AccumParams.DiaphragmBladeRadius значение BokehShape.DiaphragmBladeRadius
1154 Записывает в AccumParams.DiaphragmBladeCenterOffset значение BokehShape.DiaphragmBladeCenterOffset
1158 Объявляет — const bool bJitterAAAllowed = !!CVarAccumulationDOFJitterAAAllow.GetValueOnAnyThread();
1159 Объявляет — const bool bMultipleSamples = Progress.ActualNumSamples > 1;
1160 Объявляет — const EAAFilter AAFilter = static_cast<EAAFilter>(CVarAccumulationDOFJitterAAFilter.GetValueOnAnyThread());
1162 Если (Config.bUseJitterAA && bJitterAAAllowed && bMultipleSamples)
1164   Объявляет — const FVector2f JitterOffset = GetJitterOffset(SampleIndex);
1165   Выбор ветви — switch (AAFilter)
1167     Ветка EAAFilter::Mitchell
1168       Записывает в AccumParams.AntiAliasingWeight значение AccumulationDOFMath::MitchellNetravali2D(JitterOffset)
1169       Выходит из ближайшего цикла или switch — break;
1170     Ветка EAAFilter::Box
1171     Ветка default
1172       Записывает в AccumParams.AntiAliasingWeight значение 1.0f
1173       Выходит из ближайшего цикла или switch — break;
1178   Объявляет — const bool bBilinearSplatEnabled = !!CVarAccumulationDOFJitterAABilinearSplat.GetValueOnAnyThread();
1180   Записывает в AccumParams.SubpixelOffset значение bBilinearSplatEnabled ? FVector2f(0.5f, 0.5f) + JitterOffset : FVector2f(0.5f, 0.5f)
1184 Иначе
1186   Записывает в AccumParams.AntiAliasingWeight значение 1.0f
1187   Записывает в AccumParams.SubpixelOffset значение FVector2f(0.5f, 0.5f)
1191 Записывает в AccumParams.TexelSize значение FVector2f( 1.0f / FMath::Max(1.0f, static_cast<float>(Config.Resolution.X)), 1.0f / FMath::Max(1.0f, static_cast<float>(Config.Resolution.Y)) )
1197 Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFAccumulate)( [PrevAccumObj, SampleObj, OutputObj, BokehTextureRHI, BokehSamplerRHI, AccumParams] (FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* PrevAccumResource = PrevAccumObj ? PrevAccumObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* SampleResource = SampleObj ? SampleObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* OutputResource = OutputObj ? OutputObj->GetRenderTargetResource() : nullptr; if (!PrevAccumResource || !SampleResource || !OutputResource) { return; } AccumulationDOF::AccumulateSample( RHICmdList, PrevAccumResource, SampleResource, OutputResource, BokehTextureRHI, BokehSamplerRHI, AccumParams ); } )
1221 Вызывает Swap(AccumA, AccumB)
```

<a id="sym-826783"></a>

## UApertureSampler::AccumulateSampleInternal::__anon19de7ff10202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1084 · function

```
UApertureSampler::AccumulateSampleInternal::__anon19de7ff10202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1084–1091

```
1083 Захват лямбды — [SampleObj, PrefilterObj]
1085 Объявляет — FTextureRenderTargetResource* SampleResource = SampleObj ? SampleObj->GetRenderTargetResource() : nullptr;
1086 Объявляет — FTextureRenderTargetResource* PrefilterResource = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1087 Если (SampleResource && PrefilterResource)
1089   Вызывает AccumulationDOF::ApplyMedianFilter(RHICmdList, SampleResource, PrefilterResource)
```

<a id="sym-826784"></a>

## UApertureSampler::AccumulateSampleInternal::__anon19de7ff10302

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1200 · function

```
UApertureSampler::AccumulateSampleInternal::__anon19de7ff10302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1200–1217

```
1198 Захват лямбды — [PrevAccumObj, SampleObj, OutputObj, BokehTextureRHI, BokehSamplerRHI, AccumParams]
1201 Объявляет — FTextureRenderTargetResource* PrevAccumResource = PrevAccumObj ? PrevAccumObj->GetRenderTargetResource() : nullptr;
1202 Объявляет — FTextureRenderTargetResource* SampleResource = SampleObj ? SampleObj->GetRenderTargetResource() : nullptr;
1203 Объявляет — FTextureRenderTargetResource* OutputResource = OutputObj ? OutputObj->GetRenderTargetResource() : nullptr;
1204 Если (!PrevAccumResource || !SampleResource || !OutputResource)
1206   Завершает вызов без значения
1208 Вызывает AccumulationDOF::AccumulateSample( RHICmdList, PrevAccumResource, SampleResource, OutputResource, BokehTextureRHI, BokehSamplerRHI, AccumParams )
```

<a id="sym-826785"></a>

## UApertureSampler::AccumulateExternalSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1224 · function

```
void UApertureSampler::AccumulateExternalSample(int32 SampleIndex,const FVector2f & ApertureOffsetCm,const FVector3f & SpectralWeight)
```

Передаёт управление AccumulateSampleInternal с аргументами SampleIndex, ApertureOffsetCm, SpectralWeight. Сам вызов записан как отдельная инструкция.

AST · строки 1224–1231

```
1230 Вызывает AccumulateSampleInternal(SampleIndex, ApertureOffsetCm, SpectralWeight)
```

<a id="sym-826786"></a>

## UApertureSampler::FinalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1233 · function

```
void UApertureSampler::FinalizeAccumulation()
```

AST · строки 1233–1238

```
1235 Вызывает NormalizeAccumulation(static_cast<float>(Progress.ActualNumSamples))
1236 Записывает в Progress.bComplete значение true
1237 Записывает в bHasValidAccumulatedData значение true
```

<a id="sym-826787"></a>

## UApertureSampler::NormalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1240 · function

```
void UApertureSampler::NormalizeAccumulation(float TotalWeightSum)
```

AST · строки 1240–1306

```
1242 Если (!AccumA || !PrefilterRT)
1244   Завершает вызов без значения
1247 Если (Progress.ActualNumSamples <= 0 || TotalWeightSum <= 0.0f)
1249   Вызывает UE_LOGF(LogAccumulationDOF, Warning, "NormalizeAccumulation skipped: ActualNumSamples=%d TotalWeightSum=%f", Progress.ActualNumSamples, TotalWeightSum)
1251   Завершает вызов без значения
1254 Объявляет — const float InvWeightSum = 1.0f / FMath::Max(TotalWeightSum, 1e-6f);
1257 Объявляет — UTextureRenderTarget2D* AccumAObj = AccumA.Get();
1258 Объявляет — UTextureRenderTarget2D* PrefilterObj = PrefilterRT.Get();
1259 Объявляет — UTextureRenderTarget2D* AccumBObj = AccumB.Get();
1262 Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFNormalize)( [AccumAObj, PrefilterObj, InvWeightSum](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (AccumA_RT && Normalized_RT) { AccumulationDOF::NormalizeAccumulation(RHICmdList, AccumA_RT, Normalized_RT, InvWeightSum); } } )
1274 Записывает в bHasValidAccumulatedData значение true
1277 Вызывает ApplySpectralLateralCA()
1280 Вызывает ApplyMedianFilter()
1283 Объявляет — const bool bMedianEnabled = Config.bEnableMedianFilter && AccumBObj && Config.MedianFilterIterations > 0 && CVarAccumulationDOFPostMedianFilterEnable.GetValueOnGameThread() > 0;
1285 Объявляет — const int32 MedianIterations = bMedianEnabled ? FMath::Clamp(Config.MedianFilterIterations, 1, 10) : 0;
1287 Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFCopyNormalized)( [AccumAObj, PrefilterObj, AccumBObj, bMedianEnabled, MedianIterations](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* FinalAccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* FilteredSource_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (bMedianEnabled) { FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* Normalized_RT = FilteredSource_RT; FilteredSource_RT = (MedianIterations % 2 == 1) ? AccumB_RT : Normalized_RT; } if (FilteredSource_RT && FinalAccumA_RT && FilteredSource_RT != FinalAccumA_RT) { AccumulationDOF::CopyTexture(RHICmdList, FilteredSource_RT, FinalAccumA_RT); } } )
```

<a id="sym-826788"></a>

## UApertureSampler::NormalizeAccumulation::__anon19de7ff10402

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1264 · function

```
UApertureSampler::NormalizeAccumulation::__anon19de7ff10402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1264–1271

```
1263 Захват лямбды — [AccumAObj, PrefilterObj, InvWeightSum]
1265 Объявляет — FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr;
1266 Объявляет — FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1267 Если (AccumA_RT && Normalized_RT)
1269   Вызывает AccumulationDOF::NormalizeAccumulation(RHICmdList, AccumA_RT, Normalized_RT, InvWeightSum)
```

<a id="sym-826789"></a>

## UApertureSampler::NormalizeAccumulation::__anon19de7ff10502

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1289 · function

```
UApertureSampler::NormalizeAccumulation::__anon19de7ff10502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1289–1304

```
1288 Захват лямбды — [AccumAObj, PrefilterObj, AccumBObj, bMedianEnabled, MedianIterations]
1290 Объявляет — FTextureRenderTargetResource* FinalAccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr;
1291 Объявляет — FTextureRenderTargetResource* FilteredSource_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1293 Если (bMedianEnabled)
1295   Объявляет — FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr;
1296   Объявляет — FTextureRenderTargetResource* Normalized_RT = FilteredSource_RT;
1297   Записывает в FilteredSource_RT значение (MedianIterations % 2 == 1) ? AccumB_RT : Normalized_RT
1300 Если (FilteredSource_RT && FinalAccumA_RT && FilteredSource_RT != FinalAccumA_RT)
1302   Вызывает AccumulationDOF::CopyTexture(RHICmdList, FilteredSource_RT, FinalAccumA_RT)
```

<a id="sym-826790"></a>

## UApertureSampler::ApplySpectralLateralCA

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1308 · function

```
void UApertureSampler::ApplySpectralLateralCA()
```

AST · строки 1308–1363

```
1310 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
1311 Если (!CineCam)
1313   Завершает вызов без значения
1316 Объявляет — const float LateralCAIntensity = CameraState.SceneFringeIntensity;
1317 Объявляет — const bool bDoSpectralCA = Config.bSpectralLateralChromaticAberration && (LateralCAIntensity > UE_KINDA_SMALL_NUMBER);
1319 Если (!bDoSpectralCA || !PrefilterRT || !AccumB)
1321   Завершает вызов без значения
1324 Объявляет — const float StartOffset = CineCam->PostProcessSettings.bOverride_ChromaticAberrationStartOffset ? CineCam->PostProcessSettings.ChromaticAberrationStartOffset : 0.0f;
1328 Объявляет — constexpr float EngineCAScale = 0.01029f;
1329 Объявляет — const float Multiplier = (StartOffset < 1.0f - UE_KINDA_SMALL_NUMBER) ? (1.0f / (1.0f - StartOffset)) : 1.0f;
1330 Объявляет — const float IntensityUV = LateralCAIntensity * EngineCAScale * Multiplier;
1332 Объявляет — const FVector2f Center(0.5f, 0.5f);
1335 Объявляет — UTextureRenderTarget2D* PrefilterObj = PrefilterRT.Get();
1336 Объявляет — UTextureRenderTarget2D* AccumBObj = AccumB.Get();
1339 Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFSpectralLateralCA)( [PrefilterObj, AccumBObj, IntensityUV, StartOffset, Center](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr; if (Normalized_RT && AccumB_RT) { AccumulationDOF::ApplyLateralCA(RHICmdList, Normalized_RT, AccumB_RT, IntensityUV, StartOffset, Center); } } )
1352 Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFCopyCAResult)( [AccumBObj, PrefilterObj](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (AccumB_RT && Normalized_RT) { AccumulationDOF::CopyTexture(RHICmdList, AccumB_RT, Normalized_RT); } } )
```

<a id="sym-826791"></a>

## UApertureSampler::ApplySpectralLateralCA::__anon19de7ff10602

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1341 · function

```
UApertureSampler::ApplySpectralLateralCA::__anon19de7ff10602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1341–1348

```
1340 Захват лямбды — [PrefilterObj, AccumBObj, IntensityUV, StartOffset, Center]
1342 Объявляет — FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1343 Объявляет — FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr;
1344 Если (Normalized_RT && AccumB_RT)
1346   Вызывает AccumulationDOF::ApplyLateralCA(RHICmdList, Normalized_RT, AccumB_RT, IntensityUV, StartOffset, Center)
```

<a id="sym-826792"></a>

## UApertureSampler::ApplySpectralLateralCA::__anon19de7ff10702

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1354 · function

```
UApertureSampler::ApplySpectralLateralCA::__anon19de7ff10702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1354–1361

```
1353 Захват лямбды — [AccumBObj, PrefilterObj]
1355 Объявляет — FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr;
1356 Объявляет — FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1357 Если (AccumB_RT && Normalized_RT)
1359   Вызывает AccumulationDOF::CopyTexture(RHICmdList, AccumB_RT, Normalized_RT)
```

<a id="sym-826793"></a>

## UApertureSampler::ApplyMedianFilter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1365 · function

```
void UApertureSampler::ApplyMedianFilter()
```

AST · строки 1365–1398

```
1367 Если (!Config.bEnableMedianFilter || Config.MedianFilterIterations <= 0 || !PrefilterRT || !AccumB || CVarAccumulationDOFPostMedianFilterEnable.GetValueOnGameThread() <= 0)
1370   Завершает вызов без значения
1373 Объявляет — const int32 NumIterations = FMath::Clamp(Config.MedianFilterIterations, 1, 10);
1376 Объявляет — UTextureRenderTarget2D* PrefilterObj = PrefilterRT.Get();
1377 Объявляет — UTextureRenderTarget2D* AccumBObj = AccumB.Get();
1379 Цикл — for (int32 Iter = 0; Iter < NumIterations; ++Iter)
1381   Объявляет — const bool bEvenIteration = (Iter % 2 == 0);
1383   Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFMedianFilter)( [PrefilterObj, AccumBObj, bEvenIteration](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr; if (!Normalized_RT || !AccumB_RT) { return; } FTextureRenderTargetResource* SrcRT = bEvenIteration ? Normalized_RT : AccumB_RT; FTextureRenderTargetResource* DstRT = bEvenIteration ? AccumB_RT : Normalized_RT; AccumulationDOF::ApplyMedianFilter(RHICmdList, SrcRT, DstRT); } )
```

<a id="sym-826794"></a>

## UApertureSampler::ApplyMedianFilter::__anon19de7ff10802

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1385 · function

```
UApertureSampler::ApplyMedianFilter::__anon19de7ff10802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1385–1395

```
1384 Захват лямбды — [PrefilterObj, AccumBObj, bEvenIteration]
1386 Объявляет — FTextureRenderTargetResource* Normalized_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1387 Объявляет — FTextureRenderTargetResource* AccumB_RT = AccumBObj ? AccumBObj->GetRenderTargetResource() : nullptr;
1388 Если (!Normalized_RT || !AccumB_RT)
1390   Завершает вызов без значения
1392 Объявляет — FTextureRenderTargetResource* SrcRT = bEvenIteration ? Normalized_RT : AccumB_RT;
1393 Объявляет — FTextureRenderTargetResource* DstRT = bEvenIteration ? AccumB_RT : Normalized_RT;
1394 Вызывает AccumulationDOF::ApplyMedianFilter(RHICmdList, SrcRT, DstRT)
```

<a id="sym-826795"></a>

## UApertureSampler::PreparePreviewTexture

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1400 · function

```
UTextureRenderTarget2D * UApertureSampler::PreparePreviewTexture()
```

AST · строки 1400–1455

```
1402 Если (!AccumA || !PrefilterRT)
1404   Возвращает nullptr
1407 Если (Progress.CurrentIteration == 0)
1409   Возвращает nullptr
1413 Объявляет — UTextureRenderTarget2D* AccumAObj = AccumA.Get();
1414 Объявляет — UTextureRenderTarget2D* PrefilterObj = PrefilterRT.Get();
1417 Если (Progress.bComplete)
1420   Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFPreparePreview)( [AccumAObj, PrefilterObj](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* Prefilter_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (AccumA_RT && Prefilter_RT) { AccumulationDOF::CopyTexture(RHICmdList, AccumA_RT, Prefilter_RT); } } )
1432 Иначе
1435   Объявляет — const int32 EffectiveBands = GetEffectiveBands();
1436   Объявляет — const int32 SampleCount = FMath::Max(1, Progress.CurrentIteration / FMath::Max(1, EffectiveBands));
1437   Объявляет — const float InvWeight = 1.0f / static_cast<float>(SampleCount);
1439   Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFPreparePreview)( [AccumAObj, PrefilterObj, InvWeight](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* Prefilter_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr; if (AccumA_RT && Prefilter_RT) { AccumulationDOF::NormalizeAccumulation(RHICmdList, AccumA_RT, Prefilter_RT, InvWeight); } } )
1451   Вызывает ApplySpectralLateralCA()
1454 Возвращает PrefilterRT
```

<a id="sym-826796"></a>

## UApertureSampler::PreparePreviewTexture::__anon19de7ff10902

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1422 · function

```
UApertureSampler::PreparePreviewTexture::__anon19de7ff10902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1422–1429

```
1421 Захват лямбды — [AccumAObj, PrefilterObj]
1423 Объявляет — FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr;
1424 Объявляет — FTextureRenderTargetResource* Prefilter_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1425 Если (AccumA_RT && Prefilter_RT)
1427   Вызывает AccumulationDOF::CopyTexture(RHICmdList, AccumA_RT, Prefilter_RT)
```

<a id="sym-826797"></a>

## UApertureSampler::PreparePreviewTexture::__anon19de7ff10a02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1441 · function

```
UApertureSampler::PreparePreviewTexture::__anon19de7ff10a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1441–1448

```
1440 Захват лямбды — [AccumAObj, PrefilterObj, InvWeight]
1442 Объявляет — FTextureRenderTargetResource* AccumA_RT = AccumAObj ? AccumAObj->GetRenderTargetResource() : nullptr;
1443 Объявляет — FTextureRenderTargetResource* Prefilter_RT = PrefilterObj ? PrefilterObj->GetRenderTargetResource() : nullptr;
1444 Если (AccumA_RT && Prefilter_RT)
1446   Вызывает AccumulationDOF::NormalizeAccumulation(RHICmdList, AccumA_RT, Prefilter_RT, InvWeight)
```

<a id="sym-826798"></a>

## UApertureSampler::CopyToOutput

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1457 · function

```
void UApertureSampler::CopyToOutput(UTextureRenderTarget2D * OutputRT,bool bDrawProgress)
```

AST · строки 1457–1500

```
1459 Если (!OutputRT || !AccumA)
1461   Завершает вызов без значения
1465 Если (OutputRT->SizeX != Config.Resolution.X || OutputRT->SizeY != Config.Resolution.Y)
1467   Вызывает OutputRT->ResizeTarget(Config.Resolution.X, Config.Resolution.Y)
1471 Объявляет — UTextureRenderTarget2D* SourceRT = PreparePreviewTexture();
1472 Если (!SourceRT)
1474   Завершает вызов без значения
1478 Объявляет — const float ProgressFraction = Progress.GetProgressFraction();
1479 Объявляет — const bool bShowProgress = bDrawProgress && !Progress.bComplete;
1481 Вызывает ENQUEUE_RENDER_COMMAND(CopyToOutput)( [SourceRT, OutputRT, ProgressFraction, bShowProgress](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* SrcResource = SourceRT ? SourceRT->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* DstResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr; if (!SrcResource || !DstResource) { return; } if (bShowProgress) { AccumulationDOF::CopyWithProgressBar(RHICmdList, SrcResource, DstResource, ProgressFraction); } else { AccumulationDOF::CopyTexture(RHICmdList, SrcResource, DstResource); } } )
```

<a id="sym-826799"></a>

## UApertureSampler::CopyToOutput::__anon19de7ff10b02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1483 · function

```
UApertureSampler::CopyToOutput::__anon19de7ff10b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1483–1498

```
1482 Захват лямбды — [SourceRT, OutputRT, ProgressFraction, bShowProgress]
1484 Объявляет — FTextureRenderTargetResource* SrcResource = SourceRT ? SourceRT->GetRenderTargetResource() : nullptr;
1485 Объявляет — FTextureRenderTargetResource* DstResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr;
1486 Если (!SrcResource || !DstResource)
1488   Завершает вызов без значения
1490 Если (bShowProgress)
1492   Вызывает AccumulationDOF::CopyWithProgressBar(RHICmdList, SrcResource, DstResource, ProgressFraction)
1494 Иначе
1496   Вызывает AccumulationDOF::CopyTexture(RHICmdList, SrcResource, DstResource)
```

<a id="sym-826800"></a>

## UApertureSampler::CopyToOutputCropped

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1502 · function

```
void UApertureSampler::CopyToOutputCropped(UTextureRenderTarget2D * OutputRT,const FVector2f & SourceUVMin,const FVector2f & SourceUVMax,bool bDrawProgress)
```

AST · строки 1502–1539

```
1509 Если (!OutputRT || !AccumA)
1511   Завершает вызов без значения
1518 Объявляет — UTextureRenderTarget2D* SourceRT = PreparePreviewTexture();
1519 Если (!SourceRT)
1521   Завершает вызов без значения
1525 Объявляет — const FVector2f UVMin = SourceUVMin;
1526 Объявляет — const FVector2f UVMax = SourceUVMax;
1528 Вызывает ENQUEUE_RENDER_COMMAND(CopyToOutputCropped)( [SourceRT, OutputRT, UVMin, UVMax](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* SrcResource = SourceRT ? SourceRT->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* DstResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr; if (SrcResource && DstResource) { AccumulationDOF::CopyCropped(RHICmdList, SrcResource, DstResource, UVMin, UVMax); } } )
```

<a id="sym-826801"></a>

## UApertureSampler::CopyToOutputCropped::__anon19de7ff10c02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1530 · function

```
UApertureSampler::CopyToOutputCropped::__anon19de7ff10c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1530–1537

```
1529 Захват лямбды — [SourceRT, OutputRT, UVMin, UVMax]
1531 Объявляет — FTextureRenderTargetResource* SrcResource = SourceRT ? SourceRT->GetRenderTargetResource() : nullptr;
1532 Объявляет — FTextureRenderTargetResource* DstResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr;
1533 Если (SrcResource && DstResource)
1535   Вызывает AccumulationDOF::CopyCropped(RHICmdList, SrcResource, DstResource, UVMin, UVMax)
```

<a id="sym-826802"></a>

## UApertureSampler::RenderWithPostProcessing

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1541 · function

```
bool UApertureSampler::RenderWithPostProcessing(UTextureRenderTarget2D * OutputRT,bool bAllowSceneFringe,float ProgressBarFraction,float Overscan)
```

AST · строки 1541–1641

```
1548 Если (!bIsInitialized || !Renderer || !OutputRT)
1550   Возвращает false
1553 Объявляет — UCineCameraComponent* CineCam = CameraState.CineCameraComponent.Get();
1554 Если (!CineCam)
1556   Возвращает false
1560 Объявляет — UTextureRenderTarget2D* SourceRT = PreparePreviewTexture();
1561 Если (!SourceRT)
1563   Возвращает false
1567 Объявляет — const bool bNeedsCropping = Overscan > 0.0f;
1568 Объявляет — UTextureRenderTarget2D* PPTargetRT = OutputRT;
1570 Если (bNeedsCropping)
1573   Если (!PostProcessRT)
1575     Записывает в PostProcessRT значение NewObject<UTextureRenderTarget2D>(this, TEXT("PostProcessRT"))
1576     Записывает в PostProcessRT->RenderTargetFormat значение RTF_RGBA16f
1577     Записывает в PostProcessRT->ClearColor значение FLinearColor::Black
1578     Вызывает PostProcessRT->InitAutoFormat(Config.Resolution.X, Config.Resolution.Y)
1579     Вызывает PostProcessRT->UpdateResourceImmediate(true)
1581   Иначе
1581     Если (PostProcessRT->SizeX != Config.Resolution.X || PostProcessRT->SizeY != Config.Resolution.Y)
1583       Вызывает PostProcessRT->ResizeTarget(Config.Resolution.X, Config.Resolution.Y)
1585   Записывает в PPTargetRT значение PostProcessRT
1587 Иначе
1590   Если (OutputRT->SizeX != Config.Resolution.X || OutputRT->SizeY != Config.Resolution.Y)
1592     Вызывает OutputRT->ResizeTarget(Config.Resolution.X, Config.Resolution.Y)
1596   Если (PostProcessRT)
1598     Вызывает PostProcessRT->ReleaseResource()
1599     Записывает в PostProcessRT значение nullptr
1604 Объявляет — const bool bEnableMotionBlur = false;
1606 Объявляет — const bool bSuccess = Renderer->RenderWithInjection( SourceRT, PPTargetRT, CineCam, Config.PostProcessOutputFormat, bAllowSceneFringe, bEnableMotionBlur, false, // bWorldIsPaused ProgressBarFraction );
1618 Если (bSuccess && bNeedsCropping)
1620   Объявляет — const float OverscanScale = 1.0f + Overscan;
1621   Объявляет — const float CropMargin = (OverscanScale - 1.0f) / (2.0f * OverscanScale);
1622   Объявляет — const FVector2f SourceUVMin(CropMargin, CropMargin);
1623   Объявляет — const FVector2f SourceUVMax(1.0f - CropMargin, 1.0f - CropMargin);
1626   Объявляет — UTextureRenderTarget2D* PostProcessObj = PostProcessRT.Get();
1627   Вызывает ENQUEUE_RENDER_COMMAND(AccumulationDOFCropPostProcess)( [PostProcessObj, OutputRT, SourceUVMin, SourceUVMax](FRHICommandListImmediate& RHICmdList) { FTextureRenderTargetResource* PostProcessResource = PostProcessObj ? PostProcessObj->GetRenderTargetResource() : nullptr; FTextureRenderTargetResource* OutputResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr; if (PostProcessResource && OutputResource) { AccumulationDOF::CopyCropped(RHICmdList, PostProcessResource, OutputResource, SourceUVMin, SourceUVMax); } } )
1640 Возвращает bSuccess
```

<a id="sym-826803"></a>

## UApertureSampler::RenderWithPostProcessing::__anon19de7ff10d02

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1629 · function

```
UApertureSampler::RenderWithPostProcessing::__anon19de7ff10d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1629–1636

```
1628 Захват лямбды — [PostProcessObj, OutputRT, SourceUVMin, SourceUVMax]
1630 Объявляет — FTextureRenderTargetResource* PostProcessResource = PostProcessObj ? PostProcessObj->GetRenderTargetResource() : nullptr;
1631 Объявляет — FTextureRenderTargetResource* OutputResource = OutputRT ? OutputRT->GetRenderTargetResource() : nullptr;
1632 Если (PostProcessResource && OutputResource)
1634   Вызывает AccumulationDOF::CopyCropped(RHICmdList, PostProcessResource, OutputResource, SourceUVMin, SourceUVMax)
```

<a id="sym-826804"></a>

## UApertureSampler::SaveSampleImage

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1643 · function

```
void UApertureSampler::SaveSampleImage(int32 SampleIndex,const FString & Directory,const FString & Prefix)
```

AST · строки 1643–1663

```
1645 Если (!SampleRT)
1647   Завершает вызов без значения
1650 Объявляет — FString FullDirectory = FPaths::IsRelative(Directory) ? FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / Directory) : Directory;
1654 Вызывает IFileManager::Get().MakeDirectory(*FullDirectory, true)
1656 Объявляет — FString Filename = FString::Printf(TEXT("%s_Sample_%04d.exr"), *Prefix, SampleIndex);
1658 Объявляет — UWorld* World = Config.World.Get();
1659 Если (World)
1661   Вызывает UKismetRenderingLibrary::ExportRenderTarget(World, SampleRT, FullDirectory, Filename)
```

<a id="sym-826805"></a>

## UApertureSampler::SaveFinalImage

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1665 · function

```
void UApertureSampler::SaveFinalImage(const FString & Directory,const FString & Prefix)
```

AST · строки 1665–1688

```
1667 Если (!AccumA)
1669   Завершает вызов без значения
1673 Вызывает FlushRenderingCommands()
1675 Объявляет — FString FullDirectory = FPaths::IsRelative(Directory) ? FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / Directory) : Directory;
1679 Вызывает IFileManager::Get().MakeDirectory(*FullDirectory, true)
1681 Объявляет — FString FilenamePrePP = FString::Printf(TEXT("%s_Final_PrePP.exr"), *Prefix);
1683 Объявляет — UWorld* World = Config.World.Get();
1684 Если (World)
1686   Вызывает UKismetRenderingLibrary::ExportRenderTarget(World, AccumA, FullDirectory, FilenamePrePP)
```

<a id="sym-826806"></a>

## UApertureSampler::GetApertureOffset

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1690 · function

```
FVector2f UApertureSampler::GetApertureOffset(int32 SampleIndex) const
```

AST · строки 1690–1698

```
1692 Объявляет — const bool bApertureJitterAllowed = !!CVarAccumulationDOFApertureJitterAllowed.GetValueOnAnyThread();
1693 Если (bApertureJitterAllowed && SampleIndex >= 0 && SampleIndex < ApertureOffsetsCm.Num())
1695   Возвращает ApertureOffsetsCm[SampleIndex]
1697 Возвращает FVector2f::ZeroVector
```

<a id="sym-826807"></a>

## UApertureSampler::GetJitterOffset

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1700 · function

```
FVector2f UApertureSampler::GetJitterOffset(int32 SampleIndex) const
```

AST · строки 1700–1713

```
1702 Объявляет — const EJitterSequence JitterSequence = static_cast<EJitterSequence>(CVarAccumulationDOFJitterAASequence.GetValueOnAnyThread());
1704 Выбор ветви — switch (JitterSequence)
1706   Ветка EJitterSequence::Sobol
1707     Возвращает AccumulationDOFMath::GenerateSobolJitter(SampleIndex)
1709   Ветка EJitterSequence::Halton
1710   Ветка default
1711     Возвращает AccumulationDOFMath::GenerateHaltonJitter(SampleIndex)
```

<a id="sym-826808"></a>

## UApertureSampler::GetJitterForProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1715 · function

```
FVector2D UApertureSampler::GetJitterForProjectionMatrix(int32 SampleIndex,const FIntPoint & Resolution) const
```

AST · строки 1715–1737

```
1717 Объявляет — const bool bJitterAAAllowed = !!CVarAccumulationDOFJitterAAAllow.GetValueOnAnyThread();
1719 Если (!Config.bUseJitterAA || !bJitterAAAllowed || Resolution.X <= 0 || Resolution.Y <= 0)
1721   Возвращает FVector2D::ZeroVector
1725 Если (Progress.ActualNumSamples <= 1)
1727   Возвращает FVector2D::ZeroVector
1730 Объявляет — const FVector2f JitterNorm = GetJitterOffset(SampleIndex);
1733 Возвращает FVector2D( JitterNorm.X * 2.0 / Resolution.X, JitterNorm.Y * -2.0 / Resolution.Y )
```

<a id="sym-826809"></a>

## UApertureSampler::ComputeSpectralFocusDistance

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1739 · function

```
float UApertureSampler::ComputeSpectralFocusDistance(float NominalFocusCm,float NormalizedSpectralPosition) const
```

AST · строки 1739–1746

```
1742 Объявляет — float SpectralOffset = -1.0f + 2.0f * NormalizedSpectralPosition;
1743 Обновляет SpectralOffset операцией *= с Config.AxialChromaticAberrationIntensity * 0.01f
1744 Объявляет — const float Result = NominalFocusCm * (1.0f + SpectralOffset);
1745 Возвращает FMath::Max(Result, UE_KINDA_SMALL_NUMBER)
```

<a id="sym-826810"></a>

## UApertureSampler::ComputeSpectralWeight

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1748 · function

```
FVector3f UApertureSampler::ComputeSpectralWeight(float NormalizedSpectralPosition) const
```

AST · строки 1748–1760

```
1750 Объявляет — const float IndexFloat = FMath::Clamp(NormalizedSpectralPosition, 0.0f, 1.0f) * 31.0f;
1751 Объявляет — const int32 Index0 = FMath::FloorToInt32(IndexFloat);
1752 Объявляет — const int32 Index1 = FMath::Min(Index0 + 1, 31);
1753 Объявляет — const float T = IndexFloat - static_cast<float>(Index0);
1755 Возвращает FVector3f( FMath::Lerp(SpectralLUT[Index0][0], SpectralLUT[Index1][0], T), FMath::Lerp(SpectralLUT[Index0][1], SpectralLUT[Index1][1], T), FMath::Lerp(SpectralLUT[Index0][2], SpectralLUT[Index1][2], T) )
```

<a id="sym-826811"></a>

## UApertureSampler::GetEffectiveBands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1762 · function

```
int32 UApertureSampler::GetEffectiveBands() const
```

AST · строки 1762–1766

```
1764 Объявляет — const bool bHasAxialCA = Config.AxialChromaticAberrationIntensity > UE_KINDA_SMALL_NUMBER;
1765 Возвращает bHasAxialCA ? FMath::Min(FMath::Clamp(Config.AxialChromaticAberrationNumBands, 3, 19), Progress.ActualNumSamples) : 1
```

<a id="sym-826812"></a>

## UApertureSampler::GetTotalIterations

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1768 · function

```
int32 UApertureSampler::GetTotalIterations() const
```

AST · строки 1768–1772

```
1770 Объявляет — const int32 EffectiveBands = GetEffectiveBands();
1771 Возвращает Progress.ActualNumSamples * EffectiveBands
```

<a id="sym-826813"></a>

## UApertureSampler::NotifyProgress

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.cpp, строка 1774 · function

```
void UApertureSampler::NotifyProgress()
```

AST · строки 1774–1780

```
1776 Если (OnProgressDelegate.IsBound())
1778   Вызывает OnProgressDelegate.Execute(Progress)
```

<a id="sym-826814"></a>

## AccumulationDOF::FApertureSamplerProgress::GetProgressFraction

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 245 · function

```
float AccumulationDOF::FApertureSamplerProgress::GetProgressFraction() const
```

AST · строки 245–248

```
247 Возвращает TotalIterations > 0 ? static_cast<float>(CurrentIteration) / static_cast<float>(TotalIterations) : 0.0f
```

<a id="sym-826815"></a>

## AccumulationDOF::FApertureSamplerProgress::GetProgressString

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 251 · function

```
FString AccumulationDOF::FApertureSamplerProgress::GetProgressString() const
```

AST · строки 251–258

```
253 Если (bComplete)
255   Возвращает FString::Printf(TEXT("%d/%d (Complete)"), TotalIterations, TotalIterations)
257 Возвращает FString::Printf(TEXT("%d/%d"), CurrentIteration, TotalIterations)
```

<a id="sym-826816"></a>

## AccumulationDOF::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 262 · prototype

```
AccumulationDOF::DECLARE_DELEGATE_OneParam(FOnApertureSamplerProgress,const FApertureSamplerProgress &)
```

Явное объявление · строки 262–262

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApertureSamplerProgress,const FApertureSamplerProgress &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-826817"></a>

## AccumulationDOF::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 265 · prototype

```
AccumulationDOF::DECLARE_DELEGATE_OneParam(FOnApertureSamplerComplete,UTextureRenderTarget2D *)
```

Явное объявление · строки 265–265

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApertureSamplerComplete,UTextureRenderTarget2D *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-826818"></a>

## UApertureSampler::UApertureSampler

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 282 · prototype

```
UApertureSampler::UApertureSampler()
```

[Разбор связанной реализации](symbols-0827.md#sym-826764)

<a id="sym-826819"></a>

## UApertureSampler::Initialize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 293 · prototype

```
bool UApertureSampler::Initialize(const AccumulationDOF::FApertureSamplerConfig & InConfig,const AccumulationDOF::FApertureSamplerCameraState & InCameraState)
```

Комментарий исходника

```
Initialize the sampler with configuration and camera state.
Allocates render targets and generates aperture sample positions.

@param InConfig      - Configuration for sampling behavior
@param InCameraState - Initial camera state

@return true if initialization succeeded
```

<a id="sym-826820"></a>

## UApertureSampler::IsInitialized

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 298 · function

```
bool UApertureSampler::IsInitialized() const
```

AST · строки 298–301

```
300 Возвращает bIsInitialized
```

<a id="sym-826821"></a>

## UApertureSampler::Shutdown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 306 · prototype

```
void UApertureSampler::Shutdown()
```

[Разбор связанной реализации](symbols-0827.md#sym-826766)

Комментарий исходника

```
Release all resources and reset state.
```

<a id="sym-826822"></a>

## UApertureSampler::UpdateCameraState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 317 · prototype

```
bool UApertureSampler::UpdateCameraState(const AccumulationDOF::FApertureSamplerCameraState & InCameraState)
```

Комментарий исходника

```
Update camera state for the current frame.
Call this before RenderAmortizedSamples() in amortized mode.
Detects significant changes and resets accumulation if needed.

@param InCameraState - New camera state

@return true if accumulation was reset due to significant changes
```

<a id="sym-826823"></a>

## UApertureSampler::ResetAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 322 · prototype

```
void UApertureSampler::ResetAccumulation()
```

[Разбор связанной реализации](symbols-0827.md#sym-826773)

Комментарий исходника

```
Force-reset accumulation (use when user clicks on Recapture button because the scene or a setting changed).
```

<a id="sym-826824"></a>

## UApertureSampler::GetConfig

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 327 · function

```
const AccumulationDOF::FApertureSamplerConfig & UApertureSampler::GetConfig() const
```

Границы Ctags · строки 327–330

```
329 Возвращает Config
```

<a id="sym-826825"></a>

## UApertureSampler::GetActualNumSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 335 · function

```
int32 UApertureSampler::GetActualNumSamples() const
```

AST · строки 335–338

```
337 Возвращает Progress.ActualNumSamples
```

<a id="sym-826826"></a>

## UApertureSampler::RenderAllSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 345 · prototype

```
bool UApertureSampler::RenderAllSamples()
```

[Разбор связанной реализации](symbols-0827.md#sym-826777)

Комментарий исходника

```
Render all aperture samples in a blocking fashion.

@return true if rendering succeeded
```

<a id="sym-826827"></a>

## UApertureSampler::RenderAmortizedSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 356 · prototype

```
bool UApertureSampler::RenderAmortizedSamples()
```

[Разбор связанной реализации](symbols-0827.md#sym-826778)

Комментарий исходника

```
Render one frame's worth of samples (SamplesPerFrame).

@return true if samples were rendered (false if complete or error)
```

<a id="sym-826828"></a>

## UApertureSampler::IsComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 361 · function

```
bool UApertureSampler::IsComplete() const
```

AST · строки 361–364

```
363 Возвращает Progress.bComplete
```

<a id="sym-826829"></a>

## UApertureSampler::GetAccumulatedResult

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 376 · function

```
UTextureRenderTarget2D * UApertureSampler::GetAccumulatedResult() const
```

AST · строки 376–379

```
378 Возвращает AccumA
```

<a id="sym-826830"></a>

## UApertureSampler::PreparePreviewTexture

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 388 · prototype

```
UTextureRenderTarget2D * UApertureSampler::PreparePreviewTexture()
```

[Разбор связанной реализации](symbols-0827.md#sym-826795)

Комментарий исходника

```
Prepare and return the texture ready for preview/injection.
Always returns PrefilterRT with normalized data copied/prepared into it.
Call this from the game thread before injection.

@return Normalized texture suitable for display, or nullptr if not ready
```

<a id="sym-826831"></a>

## UApertureSampler::GetPrefilterResult

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 394 · function

```
UTextureRenderTarget2D * UApertureSampler::GetPrefilterResult() const
```

AST · строки 394–397

```
396 Возвращает PrefilterRT
```

<a id="sym-826832"></a>

## UApertureSampler::GetSampleRT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 402 · function

```
UTextureRenderTarget2D * UApertureSampler::GetSampleRT() const
```

AST · строки 402–405

```
404 Возвращает SampleRT
```

<a id="sym-826833"></a>

## UApertureSampler::GetAccumA

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 410 · function

```
UTextureRenderTarget2D * UApertureSampler::GetAccumA() const
```

AST · строки 410–413

```
412 Возвращает AccumA
```

<a id="sym-826834"></a>

## UApertureSampler::GetAccumB

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 418 · function

```
UTextureRenderTarget2D * UApertureSampler::GetAccumB() const
```

AST · строки 418–421

```
420 Возвращает AccumB
```

<a id="sym-826835"></a>

## UApertureSampler::CopyToOutput

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 429 · prototype

```
void UApertureSampler::CopyToOutput(UTextureRenderTarget2D * OutputRT,bool bDrawProgress=false)
```

[Разбор связанной реализации](symbols-0827.md#sym-826798)

Комментарий исходника

```
Copy current normalized result to an external render target.

@param OutputRT        Target render target
@param bDrawProgress   Draw progress bar overlay (for preview)
```

<a id="sym-826836"></a>

## UApertureSampler::CopyToOutputCropped

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 440 · prototype

```
void UApertureSampler::CopyToOutputCropped(UTextureRenderTarget2D * OutputRT,const FVector2f & SourceUVMin,const FVector2f & SourceUVMax,bool bDrawProgress=false)
```

[Разбор связанной реализации](symbols-0827.md#sym-826800)

Комментарий исходника

```
Copy current normalized result to an external render target with cropping.
Used when overscan needs to be cropped from the output.

@param OutputRT       Target render target (should already be sized to cropped dimensions)
@param SourceUVMin    Minimum UV coordinates of source region to copy
@param SourceUVMax    Maximum UV coordinates of source region to copy
@param bDrawProgress  Draw progress bar overlay (for preview)
```

<a id="sym-826837"></a>

## UApertureSampler::RenderWithPostProcessing

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 459 · prototype

```
bool UApertureSampler::RenderWithPostProcessing(UTextureRenderTarget2D * OutputRT,bool bAllowSceneFringe=false,float ProgressBarFraction=-1.0f,float Overscan=0.0f)
```

[Разбор связанной реализации](symbols-0827.md#sym-826802)

Комментарий исходника

```
Render with post-processing injection.
Injects the accumulated result at MotionBlur pass, then captures with the following post process applied.
If Overscan > 0, post-processes at internal resolution then crops to output.

@param OutputRT            - Target render target for post-processed result
@param bAllowSceneFringe   - Whether to allow engine's SceneFringe (lateral CA)
@param ProgressBarFraction - Progress bar value (0-1), negative to disable
@param Overscan            - Overscan fraction (e.g. 0.1 for 10%), 0 for no cropping

@return true if rendering succeeded
```

<a id="sym-826838"></a>

## UApertureSampler::GetProgress

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 469 · function

```
const AccumulationDOF::FApertureSamplerProgress & UApertureSampler::GetProgress() const
```

Границы Ctags · строки 469–472

```
471 Возвращает Progress
```

<a id="sym-826839"></a>

## UApertureSampler::SetOnProgress

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 477 · function

```
void UApertureSampler::SetOnProgress(AccumulationDOF::FOnApertureSamplerProgress InDelegate)
```

AST · строки 477–480

```
479 Записывает в OnProgressDelegate значение MoveTemp(InDelegate)
```

<a id="sym-826840"></a>

## UApertureSampler::SetOnComplete

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 485 · function

```
void UApertureSampler::SetOnComplete(AccumulationDOF::FOnApertureSamplerComplete InDelegate)
```

AST · строки 485–488

```
487 Записывает в OnCompleteDelegate значение MoveTemp(InDelegate)
```

<a id="sym-826841"></a>

## UApertureSampler::SaveSampleImage

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 502 · prototype

```
void UApertureSampler::SaveSampleImage(int32 SampleIndex,const FString & Directory,const FString & Prefix)
```

[Разбор связанной реализации](symbols-0827.md#sym-826804)

Комментарий исходника

```
Save last rendered aperture sample to disk.

@param SampleIndex - Index of sample to save (used for filename suffix)
@param Directory   - Output directory (relative to project or absolute)

@param Prefix       Filename prefix
```

<a id="sym-826842"></a>

## UApertureSampler::SaveFinalImage

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 510 · prototype

```
void UApertureSampler::SaveFinalImage(const FString & Directory,const FString & Prefix)
```

[Разбор связанной реализации](symbols-0827.md#sym-826805)

Комментарий исходника

```
Save final accumulated frame to disk.

@param Directory - Output directory
@param Prefix    - Filename prefix
```

<a id="sym-826843"></a>

## UApertureSampler::AccumulateExternalSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 520 · prototype

```
void UApertureSampler::AccumulateExternalSample(int32 SampleIndex,const FVector2f & ApertureOffsetCm,const FVector3f & SpectralWeight=FVector3f (1.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0827.md#sym-826785)

Комментарий исходника

```
Manually accumulate a sample that was rendered externally to SampleRT.
Used by MRQ which renders via its own view family.

@param SampleIndex      - Index of the sample
@param ApertureOffsetCm - Aperture offset in cm
@param SpectralWeight   - RGB weight
```

<a id="sym-826844"></a>

## UApertureSampler::FinalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 529 · prototype

```
void UApertureSampler::FinalizeAccumulation()
```

[Разбор связанной реализации](symbols-0827.md#sym-826786)

Комментарий исходника

```
Normalize after all samples have been accumulated.
```

<a id="sym-826845"></a>

## UApertureSampler::GetApertureOffset

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 534 · prototype

```
FVector2f UApertureSampler::GetApertureOffset(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826806)

Комментарий исходника

```
Get aperture offset for a specific sample index, per the surrent sampling pattern.
```

<a id="sym-826846"></a>

## UApertureSampler::GetJitterOffset

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 540 · prototype

```
FVector2f UApertureSampler::GetJitterOffset(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826807)

Комментарий исходника

```
Get AA jitter offset for the given specific sample index.
Returns jitter in [-0.5, 0.5] pixel units and using the r.AccumulationDOF.JitterAA.Sequence cvar sequence.
```

<a id="sym-826847"></a>

## UApertureSampler::GetJitterForProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 551 · prototype

```
FVector2D UApertureSampler::GetJitterForProjectionMatrix(int32 SampleIndex,const FIntPoint & Resolution) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826808)

Комментарий исходника

```
Get AA jitter in clip-space format for HackAddTemporalAAProjectionJitter().
This should be called after view creation and applied via View->ViewMatrices.HackAddTemporalAAProjectionJitter().

@param SampleIndex - Index of the aperture sample
@param Resolution  - Render target resolution

@return Jitter offset in clip-space units (matching MRQ convention with negated Y)
```

<a id="sym-826848"></a>

## UApertureSampler::GetApertureOffsetsRef

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 556 · function

```
const TArray<FVector2f> & UApertureSampler::GetApertureOffsetsRef() const
```

Границы Ctags · строки 556–559

```
558 Возвращает ApertureOffsetsCm
```

<a id="sym-826849"></a>

## UApertureSampler::ComputeProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 571 · prototype

```
bool UApertureSampler::ComputeProjectionMatrix(int32 SampleIndex,float FocusDistanceOverride,const FMinimalViewInfo & InCameraView,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826781)

Комментарий исходника

```
Compute off-axis projection matrix for a sample.

@param SampleIndex           - Index of the aperture sample
@param FocusDistanceOverride - Override focus distance (-1 to not override)
@param InCameraView          - Camera view info; the near clip plane is read from here.
@param OutMatrix             - Output projection matrix

@return true if computation succeeded
```

<a id="sym-826850"></a>

## UApertureSampler::ComputeSampleParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 587 · prototype

```
AccumulationDOF::FApertureSampleParams UApertureSampler::ComputeSampleParams(int32 SampleIndex,float FocusDistanceOverride=-1.0f) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826780)

Комментарий исходника

```
Compute sample parameters for UApertureSamplingRenderer.
Centralizes the projection, focus, and lens aberration calculations.

@param SampleIndex           - Index of the aperture sample
@param FocusDistanceOverride - Override focus distance (-1 to not override)

@return Sample parameters struct
```

<a id="sym-826851"></a>

## UApertureSampler::ComputeSpectralFocusDistance

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 597 · prototype

```
float UApertureSampler::ComputeSpectralFocusDistance(float NominalFocusCm,float NormalizedSpectralPosition) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826809)

Комментарий исходника

```
Compute spectral focus distance for axial chromatic aberration.

@param NominalFocusCm             - Camera's nominal focus distance in cm
@param NormalizedSpectralPosition - Position in [0,1]: [blue end, red end]

@return Focus distance for this band in cm
```

<a id="sym-826852"></a>

## UApertureSampler::ComputeSpectralWeight

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 606 · prototype

```
FVector3f UApertureSampler::ComputeSpectralWeight(float NormalizedSpectralPosition) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826810)

Комментарий исходника

```
Computes spectral weight for axial chromatic aberration.

@param NormalizedSpectralPosition - Position in [0,1]: [blue end, red end]

@return RGB weight vector (R+G+B = 1)
```

<a id="sym-826853"></a>

## UApertureSampler::GetEffectiveBands

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 611 · prototype

```
int32 UApertureSampler::GetEffectiveBands() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826811)

Комментарий исходника

```
@return The effective number of spectral bands for axial CA.
```

<a id="sym-826854"></a>

## UApertureSampler::GetTotalIterations

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 616 · prototype

```
int32 UApertureSampler::GetTotalIterations() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826812)

Комментарий исходника

```
@return The total number of iterations (may be more than num samples if aberrations require it)
```

<a id="sym-826855"></a>

## UApertureSampler::GetTotalSpectralWeightPerChannel

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 621 · function

```
FVector3f UApertureSampler::GetTotalSpectralWeightPerChannel() const
```

AST · строки 621–624

```
623 Возвращает TotalSpectralWeightPerChannel
```

<a id="sym-826856"></a>

## UApertureSampler::SetupRenderTargets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 629 · prototype

```
void UApertureSampler::SetupRenderTargets()
```

[Разбор связанной реализации](symbols-0827.md#sym-826767)

Комментарий исходника

```
Setup render targets based on configuration.
```

<a id="sym-826857"></a>

## UApertureSampler::GenerateApertureOffsets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 632 · prototype

```
void UApertureSampler::GenerateApertureOffsets()
```

[Разбор связанной реализации](symbols-0827.md#sym-826770)

Комментарий исходника

```
Generate aperture sample offsets based on pattern.
```

<a id="sym-826858"></a>

## UApertureSampler::InitializeRenderer

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 635 · prototype

```
void UApertureSampler::InitializeRenderer()
```

[Разбор связанной реализации](symbols-0827.md#sym-826769)

Комментарий исходника

```
Initialize the internal renderer.
```

<a id="sym-826859"></a>

## UApertureSampler::RenderSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 638 · prototype

```
void UApertureSampler::RenderSample(int32 SampleIndex,const FVector2f & ApertureOffsetCm,float FocusDistanceOverride=-1.0f)
```

[Разбор связанной реализации](symbols-0827.md#sym-826779)

Комментарий исходника

```
Render a single sample using UApertureSamplingRenderer.
```

<a id="sym-826860"></a>

## UApertureSampler::AccumulateSampleInternal

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 641 · prototype

```
void UApertureSampler::AccumulateSampleInternal(int32 SampleIndex,const FVector2f & ApertureOffsetCm,const FVector3f & SpectralWeight)
```

[Разбор связанной реализации](symbols-0827.md#sym-826782)

Комментарий исходника

```
Accumulate sample into accumulation buffer (internal path).
```

<a id="sym-826861"></a>

## UApertureSampler::NormalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 648 · prototype

```
void UApertureSampler::NormalizeAccumulation(float TotalWeightSum)
```

[Разбор связанной реализации](symbols-0827.md#sym-826787)

Комментарий исходника

```
Normalize accumulated result.
```

<a id="sym-826862"></a>

## UApertureSampler::ApplySpectralLateralCA

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 651 · prototype

```
void UApertureSampler::ApplySpectralLateralCA()
```

[Разбор связанной реализации](symbols-0827.md#sym-826790)

Комментарий исходника

```
Apply spectral lateral chromatic aberration.
```

<a id="sym-826863"></a>

## UApertureSampler::ApplyMedianFilter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 654 · prototype

```
void UApertureSampler::ApplyMedianFilter()
```

[Разбор связанной реализации](symbols-0827.md#sym-826793)

Комментарий исходника

```
Apply median filter.
```

<a id="sym-826864"></a>

## UApertureSampler::ClearAccumulationBuffers

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 657 · prototype

```
void UApertureSampler::ClearAccumulationBuffers()
```

[Разбор связанной реализации](symbols-0827.md#sym-826774)

Комментарий исходника

```
Clear accumulation buffers.
```

<a id="sym-826865"></a>

## UApertureSampler::CacheCurrentState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 660 · prototype

```
void UApertureSampler::CacheCurrentState()
```

[Разбор связанной реализации](symbols-0827.md#sym-826776)

Комментарий исходника

```
Cache current state for change detection.
```

<a id="sym-826866"></a>

## UApertureSampler::HasSignificantChanges

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 663 · prototype

```
bool UApertureSampler::HasSignificantChanges() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826775)

Комментарий исходника

```
Check if camera changed significantly (to restart the capture if so).
```

<a id="sym-826867"></a>

## UApertureSampler::NotifyProgress

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 666 · prototype

```
void UApertureSampler::NotifyProgress()
```

[Разбор связанной реализации](symbols-0827.md#sym-826813)

Комментарий исходника

```
Notify progress delegate.
```

<a id="sym-826868"></a>

## UApertureSampler::PrecomputeSpectralWeights

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSampler.h, строка 669 · prototype

```
void UApertureSampler::PrecomputeSpectralWeights()
```

[Разбор связанной реализации](symbols-0827.md#sym-826771)

Комментарий исходника

```
Pre-compute total spectral weights for normalization.
```

<a id="sym-826869"></a>

## UApertureSamplingRenderer::UApertureSamplingRenderer

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 29 · function

```
UApertureSamplingRenderer::UApertureSamplingRenderer()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-826870"></a>

## UApertureSamplingRenderer::Initialize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 33 · function

```
void UApertureSamplingRenderer::Initialize(UWorld * InWorld,FSceneViewStateInterface * InExposureViewState)
```

AST · строки 33–43

```
35 Если (World.Get() != InWorld)
37   Вызывает SceneViewState.Destroy()
38   Записывает в bIsInitialized значение false
41 Записывает в World значение InWorld
42 Записывает в ExposureViewState значение InExposureViewState
```

<a id="sym-826871"></a>

## UApertureSamplingRenderer::Shutdown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 45 · function

```
void UApertureSamplingRenderer::Shutdown()
```

AST · строки 45–49

```
47 Вызывает SceneViewState.Destroy()
48 Записывает в bIsInitialized значение false
```

<a id="sym-826872"></a>

## UApertureSamplingRenderer::SetupRenderTargets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 51 · function

```
void UApertureSamplingRenderer::SetupRenderTargets(const FApertureSamplingConfig & Config)
```

AST · строки 51–86

```
53 Записывает в CurrentConfig значение Config
55 Если (Config.Resolution.X < 1 || Config.Resolution.Y < 1)
57   Вызывает UE_LOGF(LogAccumulationDOF, Error, "SetupRenderTargets: Invalid resolution %dx%d", Config.Resolution.X, Config.Resolution.Y)
58   Завершает вызов без значения
62 Если (!InternalRT || InternalRT->SizeX != Config.Resolution.X || InternalRT->SizeY != Config.Resolution.Y)
64   Записывает в InternalRT значение NewObject<UTextureRenderTarget2D>(this)
65   Записывает в InternalRT->RenderTargetFormat значение RTF_RGBA16f
66   Записывает в InternalRT->ClearColor значение FLinearColor::Transparent
67   Записывает в InternalRT->bAutoGenerateMips значение false
68   Вызывает InternalRT->InitAutoFormat(Config.Resolution.X, Config.Resolution.Y)
69   Вызывает InternalRT->UpdateResourceImmediate(true)
73 Если (!SceneViewState.GetReference() && World.IsValid())
75   Вызывает SceneViewState.Allocate(World->GetFeatureLevel())
79 Если (SceneViewState.GetReference() && World.IsValid() && World->Scene)
82   Вызывает SceneViewState.GetReference()->AddLumenSceneData(World->Scene, 1.0f)
85 Записывает в bIsInitialized значение true
```

<a id="sym-826873"></a>

## UApertureSamplingRenderer::IsInitialized

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 88 · function

```
bool UApertureSamplingRenderer::IsInitialized() const
```

AST · строки 88–91

```
90 Возвращает bIsInitialized && World.IsValid() && World->Scene && InternalRT && InternalRT->GetResource()
```

<a id="sym-826874"></a>

## UApertureSamplingRenderer::RenderSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 93 · function

```
bool UApertureSamplingRenderer::RenderSample(const FApertureSampleParams & Params,UTextureRenderTarget2D * OutputRT,UCineCameraComponent * CineCamera,float * OutCapturedSceneFringeIntensity)
```

AST · строки 93–180

```
99 Если (!IsInitialized())
101   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderSample: Renderer not initialized")
102   Возвращает false
105 Если (!OutputRT)
107   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderSample: OutputRT is null")
108   Возвращает false
112 Объявляет — FRenderTarget* RenderTargetResource = InternalRT->GameThread_GetRenderTargetResource();
113 Если (!RenderTargetResource)
115   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderSample: Failed to get internal RT resource")
116   Возвращает false
120 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = CreateViewFamily(RenderTargetResource, Params);
123 Объявляет — FSceneViewInitOptions InitOptions = CreateViewInitOptions(Params, ViewFamily.ToSharedPtr().Get());
127 Объявляет — FSceneView* View = CreateSceneView(InitOptions, ViewFamily.ToSharedPtr().Get(), Params, CineCamera);
129 Если (!View)
131   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderSample: Failed to create scene view")
132   Возвращает false
136 Вызывает ConfigureViewPostProcess(View, Params, CineCamera)
139 Объявляет — FAccumulationDOFSVESettings SVESettings = FAccumulationDOFSVESettings::FromCineCameraComponent(CineCamera);
141 Объявляет — TSharedRef<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe> CaptureExtension = MakeShared<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe>( OutputRT, EAccumulationDOFSVEMode::Capture, SVESettings );
147 Если (Params.DOFSplatsFStop > UE_KINDA_SMALL_NUMBER)
149   Вызывает CaptureExtension->SetDOFSplatsSettings( Params.DOFSplatsFStop, Params.FocusDistanceCm, Params.SensorWidthMm, Params.SqueezeFactor, Params.bForceNeutralBokeh )
159 Вызывает CaptureExtension->SetAllowSceneFringe(Params.bAllowSceneFringe)
162 Вызывает ViewFamily->ViewExtensions.Add(CaptureExtension)
165 Вызывает CaptureExtension->SetupView(*ViewFamily, *View)
168 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, World.Get(), World->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
171 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
174 Если (OutCapturedSceneFringeIntensity)
176   Записывает в *OutCapturedSceneFringeIntensity значение CaptureExtension->GetCapturedSceneFringeIntensity()
179 Возвращает true
```

<a id="sym-826875"></a>

## UApertureSamplingRenderer::RenderWithInjection

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 182 · function

```
bool UApertureSamplingRenderer::RenderWithInjection(UTextureRenderTarget2D * AccumulatedRT,UTextureRenderTarget2D * OutputRT,UCineCameraComponent * CineCamera,ESceneCaptureSource CaptureSource,bool bAllowSceneFringe,bool bEnableMotionBlur,bool bWorldIsPaused,float ProgressBarFraction)
```

AST · строки 182–366

```
193 Если (!IsInitialized())
195   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderWithInjection: Renderer not initialized")
196   Возвращает false
199 Если (!AccumulatedRT || !OutputRT || !CineCamera)
201   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderWithInjection: Invalid parameters (AccumulatedRT=%p, OutputRT=%p, CineCamera=%p)", AccumulatedRT, OutputRT, CineCamera)
203   Возвращает false
207 Если (OutputRT->SizeX != CurrentConfig.Resolution.X || OutputRT->SizeY != CurrentConfig.Resolution.Y)
209   Вызывает OutputRT->ResizeTarget(CurrentConfig.Resolution.X, CurrentConfig.Resolution.Y)
213 Объявляет — FRenderTarget* OutputRTResource = OutputRT->GameThread_GetRenderTargetResource();
214 Если (!OutputRTResource)
216   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApertureSamplingRenderer::RenderWithInjection: Failed to get output RT resource")
217   Возвращает false
222 Объявляет — FEngineShowFlags ShowFlags(ESFIM_Game);
223 Вызывает ShowFlags.SetDepthOfField(false)
224 Вызывает ShowFlags.SetMotionBlur(bEnableMotionBlur)
227 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = MakeShared<FSceneViewFamilyContext>( FSceneViewFamily::ConstructionValues( OutputRTResource, World->Scene, ShowFlags ) .SetTime(FGameTime::CreateUndilated(World->GetTimeSeconds(), World->GetDeltaSeconds())) .SetRealtimeUpdate(true) );
237 Записывает в ViewFamily->SceneCaptureSource значение CaptureSource
238 Записывает в ViewFamily->bIsMainViewFamily значение true
239 Записывает в ViewFamily->bWorldIsPaused значение bWorldIsPaused
242 Вызывает ViewFamily->ViewExtensions.Append( GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(World->Scene)) )
247 Перебор — for (FSceneViewExtensionRef& ViewExt : ViewFamily->ViewExtensions)
249   Вызывает ViewExt->SetupViewFamily(*ViewFamily)
253 Если (ViewFamily->GetScreenPercentageInterface() == nullptr)
255   Объявляет — float ResolutionFraction = CurrentConfig.ScreenPercentageFraction;
256   Если (ResolutionFraction < 0.0f)
258     Записывает в ResolutionFraction значение FLegacyScreenPercentageDriver::GetCVarResolutionFraction()
260   Вызывает ViewFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(*ViewFamily, ResolutionFraction))
261   Записывает в ViewFamily->EngineShowFlags.ScreenPercentage значение (ResolutionFraction != 1.0f)
265 Объявляет — const FIntPoint RenderResolution = OutputRTResource->GetSizeXY();
266 Если (RenderResolution.X < 1 || RenderResolution.Y < 1)
268   Вызывает UE_LOGF(LogAccumulationDOF, Error, "RenderWithInjection: Invalid resolution %dx%d", RenderResolution.X, RenderResolution.Y)
269   Возвращает false
272 Объявляет — FSceneViewInitOptions ViewInitOptions;
273 Записывает в ViewInitOptions.ViewFamily значение ViewFamily.ToSharedPtr().Get()
274 Записывает в ViewInitOptions.ViewOrigin значение CineCamera->GetComponentLocation()
275 Записывает в ViewInitOptions.ViewLocation значение CineCamera->GetComponentLocation()
276 Записывает в ViewInitOptions.ViewRotation значение CineCamera->GetComponentRotation()
277 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint(0, 0), RenderResolution))
280 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(CineCamera->GetComponentRotation())
281 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
288 Объявляет — FMinimalViewInfo CameraView;
289 Вызывает CineCamera->GetCameraView(0.0f, CameraView)
292 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(CameraView.FOV * 0.5f);
293 Объявляет — const float AspectRatio = static_cast<float>(RenderResolution.X) / static_cast<float>(RenderResolution.Y);
296 Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( HalfFOVRadians, AspectRatio, 1.0f, CameraView.GetFinalPerspectiveNearClipPlane() )
304 Записывает в ViewInitOptions.FOV значение CameraView.FOV
305 Записывает в ViewInitOptions.DesiredFOV значение CameraView.FOV
308 Записывает в ViewInitOptions.SceneViewStateInterface значение SceneViewState.GetReference()
311 Если (ExposureViewState)
313   Записывает в ViewInitOptions.ExposureSceneViewStateInterface значение ExposureViewState
317 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
318 Вызывает ViewFamily->Views.Add(View)
321 Вызывает View->StartFinalPostprocessSettings(ViewInitOptions.ViewLocation)
322 Вызывает View->OverridePostProcessSettings(CameraView.PostProcessSettings, CameraView.PostProcessBlendWeight)
323 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
326 Записывает в View->bCameraCut значение false
327 Записывает в View->bIsOfflineRender значение true
331 Объявляет — FAccumulationDOFSVESettings SVESettings = FAccumulationDOFSVESettings::FromCineCameraComponent(CineCamera);
332 Объявляет — const EAccumulationDOFSVEMode InjectionMode = bEnableMotionBlur ? EAccumulationDOFSVEMode::InjectViaTemporalUpscaler : EAccumulationDOFSVEMode::Inject;
336 Объявляет — TSharedRef<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe> InjectionExtension = MakeShared<FAccumulationDOFSceneViewExtension, ESPMode::ThreadSafe>( AccumulatedRT, InjectionMode, SVESettings );
342 Вызывает InjectionExtension->SetAllowSceneFringe(bAllowSceneFringe)
345 Если (ProgressBarFraction >= 0.0f)
347   Вызывает InjectionExtension->SetProgressBar(ProgressBarFraction)
351 Вызывает ViewFamily->ViewExtensions.Add(InjectionExtension)
354 Цикл — for (int32 ViewExtIndex = 0; ViewExtIndex < ViewFamily->ViewExtensions.Num(); ViewExtIndex++)
356   Вызывает ViewFamily->ViewExtensions[ViewExtIndex]->SetupView(*ViewFamily, *View)
360 Объявляет — FCanvas Canvas(OutputRTResource, nullptr, World.Get(), World->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
363 Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
365 Возвращает true
```

<a id="sym-826876"></a>

## UApertureSamplingRenderer::CreateViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 368 · function

```
TSharedRef<FSceneViewFamilyContext> UApertureSamplingRenderer::CreateViewFamily(FRenderTarget * RenderTarget,const FApertureSampleParams & Params) const
```

AST · строки 368–451

```
372 Объявляет — FEngineShowFlags ShowFlags = CurrentConfig.ShowFlags;
375 Если (CurrentConfig.bDisableEngineDOF)
378   Вызывает ShowFlags.SetDepthOfField(Params.DOFSplatsFStop > UE_KINDA_SMALL_NUMBER)
381 Вызывает ShowFlags.SetMotionBlur(Params.bEnableMotionBlur)
385 Объявляет — const bool bUseTemporalAA = (Params.AntiAliasing == EAntiAliasingMethod::AAM_TemporalAA) || (Params.AntiAliasing == EAntiAliasingMethod::AAM_TSR);
389 Вызывает ShowFlags.SetTemporalAA(bUseTemporalAA)
390 Вызывает ShowFlags.SetAntiAliasing(bUseTemporalAA)
393 Выбор ветви — switch (CurrentConfig.ViewModeIndex)
395   Ветка VMI_Lit_DetailLighting
396     Вызывает ShowFlags.SetOverrideDiffuseAndSpecular(true)
397     Выходит из ближайшего цикла или switch — break;
398   Ветка VMI_LightingOnly
399     Вызывает ShowFlags.SetLightingOnlyOverride(true)
400     Выходит из ближайшего цикла или switch — break;
401   Ветка VMI_ReflectionOverride
402     Вызывает ShowFlags.SetReflectionOverride(true)
403     Выходит из ближайшего цикла или switch — break;
404   Ветка default
405     Выходит из ближайшего цикла или switch — break;
408 Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = MakeShared<FSceneViewFamilyContext>( FSceneViewFamily::ConstructionValues( RenderTarget, World->Scene, ShowFlags ) .SetTime(FGameTime::CreateUndilated(World->GetTimeSeconds(), World->GetDeltaSeconds())) .SetRealtimeUpdate(true) );
419 Записывает в ViewFamily->bWorldIsPaused значение Params.bWorldIsPaused
422 Записывает в ViewFamily->SceneCaptureSource значение CurrentConfig.CaptureSource
425 Записывает в ViewFamily->bIsMainViewFamily значение true
428 Вызывает ViewFamily->ViewExtensions.Append( GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(World->Scene)) )
433 Перебор — for (FSceneViewExtensionRef& ViewExt : ViewFamily->ViewExtensions)
435   Вызывает ViewExt->SetupViewFamily(*ViewFamily)
439 Если (ViewFamily->GetScreenPercentageInterface() == nullptr)
441   Объявляет — float ResolutionFraction = CurrentConfig.ScreenPercentageFraction;
442   Если (ResolutionFraction < 0.0f)
444     Записывает в ResolutionFraction значение FLegacyScreenPercentageDriver::GetCVarResolutionFraction()
446   Вызывает ViewFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(*ViewFamily, ResolutionFraction))
447   Записывает в ViewFamily->EngineShowFlags.ScreenPercentage значение (ResolutionFraction != 1.0f)
450 Возвращает ViewFamily
```

<a id="sym-826877"></a>

## UApertureSamplingRenderer::CreateViewInitOptions

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 453 · function

```
FSceneViewInitOptions UApertureSamplingRenderer::CreateViewInitOptions(const FApertureSampleParams & Params,FSceneViewFamily * ViewFamily)
```

AST · строки 453–508

```
457 Вызывает check(ViewFamily)
458 Вызывает check(ViewFamily->RenderTarget)
460 Объявляет — const FIntPoint RenderResolution = ViewFamily->RenderTarget->GetSizeXY();
463 Объявляет — const FQuat CameraQuat = Params.CameraRotation.Quaternion();
464 Объявляет — const FVector RightVec = CameraQuat.GetRightVector();
465 Объявляет — const FVector UpVec = CameraQuat.GetUpVector();
467 Объявляет — const FVector SampleLocation = Params.CameraLocation + RightVec * Params.ApertureOffsetCm.X + UpVec * Params.ApertureOffsetCm.Y;
471 Объявляет — FSceneViewInitOptions ViewInitOptions;
472 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
473 Записывает в ViewInitOptions.ViewOrigin значение SampleLocation
474 Записывает в ViewInitOptions.ViewLocation значение SampleLocation
475 Записывает в ViewInitOptions.ViewRotation значение Params.CameraRotation
476 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint(0, 0), RenderResolution))
479 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(Params.CameraRotation)
480 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1) )
488 Записывает в ViewInitOptions.ProjectionMatrix значение Params.ProjectionMatrix
491 Записывает в ViewInitOptions.FOV значение Params.FOVDegrees
492 Записывает в ViewInitOptions.DesiredFOV значение Params.FOVDegrees
495 Записывает в ViewInitOptions.SceneViewStateInterface значение SceneViewState.GetReference()
498 Если (ExposureViewState)
500   Записывает в ViewInitOptions.ExposureSceneViewStateInterface значение ExposureViewState
505 Записывает в ViewInitOptions.bSceneCaptureUsesRayTracing значение Params.bUseRayTracing
507 Возвращает ViewInitOptions
```

<a id="sym-826878"></a>

## UApertureSamplingRenderer::CreateSceneView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 510 · function

```
FSceneView * UApertureSamplingRenderer::CreateSceneView(const FSceneViewInitOptions & InitOptions,FSceneViewFamily * ViewFamily,const FApertureSampleParams & Params,UCineCameraComponent * CineCamera)
```

AST · строки 510–588

```
517 Объявляет — FSceneView* View = new FSceneView(InitOptions);
518 Вызывает ViewFamily->Views.Add(View)
523 Вызывает View->StartFinalPostprocessSettings(InitOptions.ViewLocation)
526 Если (CineCamera)
528   Объявляет — FMinimalViewInfo ViewInfo;
529   Вызывает CineCamera->GetCameraView(0.0f, ViewInfo)
530   Вызывает View->OverridePostProcessSettings(ViewInfo.PostProcessSettings, ViewInfo.PostProcessBlendWeight)
534 Обновляет View->FinalPostProcessSettings.DepthOfFieldSensorWidth операцией *= с Params.DOFSensorScale
536 Вызывает View->EndFinalPostprocessSettings(InitOptions)
539 Если (UApertureSampler* Sampler = GetTypedOuter<UApertureSampler>())
541   Объявляет — const FIntPoint Resolution = ViewFamily->RenderTarget->GetSizeXY();
542   Объявляет — const FVector2D Jitter = Sampler->GetJitterForProjectionMatrix(Params.SampleIndex, Resolution);
543   Если (!Jitter.IsNearlyZero())
545     Вызывает View->ViewMatrices.HackAddTemporalAAProjectionJitter(Jitter)
550 Цикл — for (int ViewExt = 0; ViewExt < ViewFamily->ViewExtensions.Num(); ViewExt++)
552   Вызывает ViewFamily->ViewExtensions[ViewExt]->SetupView(*ViewFamily, *View)
557 Если (ViewFamily->EngineShowFlags.OverrideDiffuseAndSpecular)
559   Записывает в View->DiffuseOverrideParameter значение FVector4f( GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f )
566   Записывает в View->SpecularOverrideParameter значение FVector4f(0.1f, 0.1f, 0.1f, 0.0f)
568 Иначе
568   Если (ViewFamily->EngineShowFlags.LightingOnlyOverride)
570     Записывает в View->DiffuseOverrideParameter значение FVector4f( GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f )
577     Записывает в View->SpecularOverrideParameter значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
579   Иначе
579     Если (ViewFamily->EngineShowFlags.ReflectionOverride)
581       Записывает в View->DiffuseOverrideParameter значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
582       Записывает в View->SpecularOverrideParameter значение FVector4f(1.0f, 1.0f, 1.0f, 0.0f)
583       Записывает в View->NormalOverrideParameter значение FVector4f(0.0f, 0.0f, 1.0f, 0.0f)
584       Записывает в View->RoughnessOverrideParameter значение FVector2f(0.0f, 0.0f)
587 Возвращает View
```

<a id="sym-826879"></a>

## UApertureSamplingRenderer::ConfigureViewPostProcess

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.cpp, строка 590 · function

```
void UApertureSamplingRenderer::ConfigureViewPostProcess(FSceneView * View,const FApertureSampleParams & Params,UCineCameraComponent * CineCamera) const
```

AST · строки 590–612

```
595 Вызывает check(View)
598 Записывает в View->OverrideFrameIndexValue значение Params.SampleIndex
599 Записывает в View->bCameraCut значение false
600 Записывает в View->AntiAliasingMethod значение Params.AntiAliasing
601 Записывает в View->bIsOfflineRender значение true
604 Если (!Params.bEnableMotionBlur)
606   Записывает в View->FinalPostProcessSettings.MotionBlurAmount значение 0.0f
607   Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurAmount значение true
```

<a id="sym-826880"></a>

## UApertureSamplingRenderer::UApertureSamplingRenderer

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 128 · prototype

```
UApertureSamplingRenderer::UApertureSamplingRenderer()
```

[Разбор связанной реализации](symbols-0827.md#sym-826869)

<a id="sym-826881"></a>

## UApertureSamplingRenderer::Initialize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 131 · prototype

```
void UApertureSamplingRenderer::Initialize(UWorld * InWorld,FSceneViewStateInterface * InExposureViewState=nullptr)
```

[Разбор связанной реализации](symbols-0827.md#sym-826870)

Комментарий исходника

```
Initialize with world reference. Must be called after construction.
```

<a id="sym-826882"></a>

## UApertureSamplingRenderer::Shutdown

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 134 · prototype

```
void UApertureSamplingRenderer::Shutdown()
```

[Разбор связанной реализации](symbols-0827.md#sym-826871)

Комментарий исходника

```
Cleanup resources.
```

<a id="sym-826883"></a>

## UApertureSamplingRenderer::SetupRenderTargets

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 140 · prototype

```
void UApertureSamplingRenderer::SetupRenderTargets(const AccumulationDOF::FApertureSamplingConfig & Config)
```

Комментарий исходника

```
Initialize/update render targets based on configuration.
Must be called before RenderSample if resolution changed.
```

<a id="sym-826884"></a>

## UApertureSamplingRenderer::RenderSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 152 · prototype

```
bool UApertureSamplingRenderer::RenderSample(const AccumulationDOF::FApertureSampleParams & Params,UTextureRenderTarget2D * OutputRT,UCineCameraComponent * CineCamera=nullptr,float * OutCapturedSceneFringeIntensity=nullptr)
```

Комментарий исходника

```
Render a single aperture sample.

@param Params     - Sample parameters (location, projection, etc.)
@param OutputRT   - Render target to write result to (via SVE)
@param CineCamera - Optional camera component for PP settings (can be null)
@param OutCapturedSceneFringeIntensity - Optional output for captured SceneFringe value

@return true on success
```

<a id="sym-826885"></a>

## UApertureSamplingRenderer::RenderWithInjection

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 173 · prototype

```
bool UApertureSamplingRenderer::RenderWithInjection(UTextureRenderTarget2D * AccumulatedRT,UTextureRenderTarget2D * OutputRT,UCineCameraComponent * CineCamera,ESceneCaptureSource CaptureSource,bool bAllowSceneFringe=false,bool bEnableMotionBlur=false,bool bWorldIsPaused=false,float ProgressBarFraction=-1.0f)
```

[Разбор связанной реализации](symbols-0827.md#sym-826875)

Комментарий исходника

```
Render scene with injection of accumulated texture into post-processing pipeline.

@param AccumulatedRT         - The accumulated DOF result to inject
@param OutputRT              - Render target to write the final post-processed result to
@param CineCamera            - Camera component for PP settings and location
@param CaptureSource         - What stage of post-processing to capture
@param bAllowSceneFringe     - Whether to allow engine lateral chromatic aberration or not
@param bEnableMotionBlur     - Whether to enable motion blur during injection or not
@param bWorldIsPaused        - Whether temporal history updates are frozen or not
@param ProgressBarFraction   - Optional progress bar value (0-1, -1 to disable)

@return true on success
```

<a id="sym-826886"></a>

## UApertureSamplingRenderer::GetConfig

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 185 · function

```
const AccumulationDOF::FApertureSamplingConfig & UApertureSamplingRenderer::GetConfig() const
```

Границы Ctags · строки 185–188

```
187 Возвращает CurrentConfig
```

<a id="sym-826887"></a>

## UApertureSamplingRenderer::IsInitialized

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 191 · prototype

```
bool UApertureSamplingRenderer::IsInitialized() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826873)

Комментарий исходника

```
Check if renderer is properly initialized.
```

<a id="sym-826888"></a>

## UApertureSamplingRenderer::GetInternalRenderTarget

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 194 · function

```
UTextureRenderTarget2D * UApertureSamplingRenderer::GetInternalRenderTarget() const
```

AST · строки 194–197

```
196 Возвращает InternalRT
```

<a id="sym-826889"></a>

## UApertureSamplingRenderer::CreateViewFamily

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 202 · prototype

```
TSharedRef<FSceneViewFamilyContext> UApertureSamplingRenderer::CreateViewFamily(FRenderTarget * RenderTarget,const AccumulationDOF::FApertureSampleParams & Params) const
```

Комментарий исходника

```
Create FSceneViewFamily with our configuration.
```

<a id="sym-826890"></a>

## UApertureSamplingRenderer::CreateViewInitOptions

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 208 · prototype

```
FSceneViewInitOptions UApertureSamplingRenderer::CreateViewInitOptions(const AccumulationDOF::FApertureSampleParams & Params,FSceneViewFamily * ViewFamily)
```

Комментарий исходника

```
Create FSceneViewInitOptions from parameters.
```

<a id="sym-826891"></a>

## UApertureSamplingRenderer::CreateSceneView

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 214 · prototype

```
FSceneView * UApertureSamplingRenderer::CreateSceneView(const FSceneViewInitOptions & InitOptions,FSceneViewFamily * ViewFamily,const AccumulationDOF::FApertureSampleParams & Params,UCineCameraComponent * CineCamera)
```

Комментарий исходника

```
Create and configure FSceneView.
```

<a id="sym-826892"></a>

## UApertureSamplingRenderer::ConfigureViewPostProcess

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Rendering/ApertureSamplingRenderer.h, строка 222 · prototype

```
void UApertureSamplingRenderer::ConfigureViewPostProcess(FSceneView * View,const AccumulationDOF::FApertureSampleParams & Params,UCineCameraComponent * CineCamera) const
```

Комментарий исходника

```
Apply post-process settings from camera and configure for capture.
```

<a id="sym-826893"></a>

## AccumulationDOF::AccumulateSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 28 · function

```
void AccumulationDOF::AccumulateSample(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * PrevAccumRT,FTextureRenderTargetResource * SampleRT,FTextureRenderTargetResource * OutputRT,FRHITexture * BokehTextureRHI,FRHISamplerState * BokehSamplerRHI,const FAccumulateSampleParams & Params)
```

AST · строки 28–146

```
38 Вызывает check(IsInRenderingThread())
40 Если (!PrevAccumRT || !SampleRT || !OutputRT)
42   Вызывает UE_LOGF(LogAccumulationDOF, Error, "AccumulateSample: Null render target")
43   Завершает вызов без значения
46 Объявляет — FRHITexture* PrevAccumTexture = PrevAccumRT->GetRenderTargetTexture();
47 Объявляет — FRHITexture* SampleTexture = SampleRT->GetRenderTargetTexture();
48 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
50 Если (!PrevAccumTexture || !SampleTexture || !OutputTexture)
52   Вызывает UE_LOGF(LogAccumulationDOF, Error, "AccumulateSample: Failed to get RHI textures")
53   Завершает вызов без значения
56 Если (PrevAccumTexture == OutputTexture || SampleTexture == OutputTexture)
58   Вызывает UE_LOGF(LogAccumulationDOF, Error, "AccumulateSample: Input and output textures must not alias")
59   Завершает вызов без значения
62 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
65 Объявляет — FRDGTextureRef PrevAccumRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(PrevAccumTexture, TEXT("PrevAccum")));
66 Объявляет — FRDGTextureRef SampleRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SampleTexture, TEXT("Sample")));
67 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("AccumOutput")));
70 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
71 Объявляет — TShaderMapRef<FAccumulationDOFAccumulateVS> VertexShader(GlobalShaderMap);
72 Объявляет — TShaderMapRef<FAccumulationDOFAccumulatePS> PixelShader(GlobalShaderMap);
76 Объявляет — FAccumulationDOFAccumulatePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFAccumulatePS::FParameters>();
78 Записывает в PassParameters->PrevAccumTexture значение PrevAccumRDG
79 Записывает в PassParameters->PrevAccumSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
80 Записывает в PassParameters->SampleTexture значение SampleRDG
81 Записывает в PassParameters->SampleSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
82 Записывает в PassParameters->BokehTexture значение BokehTextureRHI ? BokehTextureRHI : GWhiteTexture->TextureRHI.GetReference()
83 Записывает в PassParameters->BokehSampler значение BokehSamplerRHI ? BokehSamplerRHI : TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
84 Записывает в PassParameters->ApertureOffsetCm значение Params.ApertureOffsetCm
85 Записывает в PassParameters->ApertureRadiusCm значение Params.ApertureRadiusCm
86 Записывает в PassParameters->BokehWeightChannel значение Params.BokehWeightChannel
87 Записывает в PassParameters->BokehUseTint значение Params.bUseTint ? 1 : 0
88 Записывает в PassParameters->BokehTintStrength значение Params.TintStrength
89 Записывает в PassParameters->BokehEnabled значение Params.bBokehEnabled ? 1 : 0
90 Записывает в PassParameters->Petzval значение Params.Petzval
91 Записывает в PassParameters->PetzvalFalloffPower значение Params.PetzvalFalloffPower
92 Записывает в PassParameters->PetzvalExclusionBoxExtents значение Params.PetzvalExclusionBoxExtents
93 Записывает в PassParameters->PetzvalExclusionBoxRadius значение Params.PetzvalExclusionBoxRadius
94 Записывает в PassParameters->SqueezeFactor значение Params.SqueezeFactor
95 Записывает в PassParameters->SpectralWeight значение Params.SpectralWeight
96 Записывает в PassParameters->BokehEdgeSoftness значение Params.BokehEdgeSoftness
97 Записывает в PassParameters->BarrelRadiusCm значение Params.BarrelRadiusCm
98 Записывает в PassParameters->BarrelLengthCm значение Params.BarrelLengthCm
99 Записывает в PassParameters->SensorHalfSizeCm значение Params.SensorHalfSizeCm
100 Записывает в PassParameters->FocalLengthCm значение Params.FocalLengthCm
101 Записывает в PassParameters->FocusDistanceCm значение Params.FocusDistanceCm
102 Записывает в PassParameters->DiaphragmBladeCount значение Params.DiaphragmBladeCount
103 Записывает в PassParameters->DiaphragmRotationRad значение Params.DiaphragmRotationRad
104 Записывает в PassParameters->BokehShape значение Params.BokehShape
105 Записывает в PassParameters->CocRadiusToCircumscribedRadius значение Params.CocRadiusToCircumscribedRadius
106 Записывает в PassParameters->CocRadiusToIncircleRadius значение Params.CocRadiusToIncircleRadius
107 Записывает в PassParameters->DiaphragmBladeRadius значение Params.DiaphragmBladeRadius
108 Записывает в PassParameters->DiaphragmBladeCenterOffset значение Params.DiaphragmBladeCenterOffset
109 Записывает в PassParameters->AntiAliasingWeight значение Params.AntiAliasingWeight
110 Записывает в PassParameters->SubpixelOffset значение Params.SubpixelOffset
111 Записывает в PassParameters->TexelSize значение Params.TexelSize
112 Записывает в PassParameters->ComaStrength значение Params.ComaStrength
113 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
115 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
117 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AccumulationDOFAccumulate"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, OutputSize](FRHICommandList& RHICmdListLambda) { RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0); SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters); RHICmdListLambda.DrawPrimitive(0, 1, 1); } )
145 Вызывает GraphBuilder.Execute()
```

<a id="sym-826894"></a>

## AccumulationDOF::AccumulateSample::__anonccfa8be90102

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 122 · function

```
AccumulationDOF::AccumulateSample::__anonccfa8be90102(FRHICommandList& RHICmdListLambda)
```

Лямбда AST · строки 122–142

```
121 Захват лямбды — [VertexShader, PixelShader, PassParameters, OutputSize]
123 Вызывает RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
125 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
127 Вызывает RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit)
129 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
130 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
131 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
132 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
133 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
134 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
135 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
137 Вызывает SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0)
139 Вызывает SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
141 Вызывает RHICmdListLambda.DrawPrimitive(0, 1, 1)
```

<a id="sym-826895"></a>

## AccumulationDOF::NormalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 148 · function

```
void AccumulationDOF::NormalizeAccumulation(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * AccumRT,FTextureRenderTargetResource * OutputRT,float InvWeightSum)
```

AST · строки 148–224

```
155 Вызывает check(IsInRenderingThread())
157 Если (!AccumRT || !OutputRT)
159   Вызывает UE_LOGF(LogAccumulationDOF, Error, "NormalizeAccumulation: Null render target")
160   Завершает вызов без значения
163 Объявляет — FRHITexture* AccumTexture = AccumRT->GetRenderTargetTexture();
164 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
166 Если (!AccumTexture || !OutputTexture)
168   Вызывает UE_LOGF(LogAccumulationDOF, Error, "NormalizeAccumulation: Failed to get RHI textures")
169   Завершает вызов без значения
172 Если (AccumTexture == OutputTexture)
174   Вызывает UE_LOGF(LogAccumulationDOF, Error, "NormalizeAccumulation: Input and output textures must not alias")
175   Завершает вызов без значения
178 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
181 Объявляет — FRDGTextureRef AccumRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(AccumTexture, TEXT("Accum")));
182 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("NormalizeOutput")));
185 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
186 Объявляет — TShaderMapRef<FAccumulationDOFNormalizeVS> VertexShader(GlobalShaderMap);
187 Объявляет — TShaderMapRef<FAccumulationDOFNormalizePS> PixelShader(GlobalShaderMap);
190 Объявляет — FAccumulationDOFNormalizePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFNormalizePS::FParameters>();
191 Записывает в PassParameters->AccumTexture значение AccumRDG
192 Записывает в PassParameters->AccumSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
193 Записывает в PassParameters->InvWeightSum значение InvWeightSum
194 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
196 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
198 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AccumulationDOFNormalize"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, OutputSize](FRHICommandList& RHICmdListLambda) { RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0); SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters); RHICmdListLambda.DrawPrimitive(0, 1, 1); } )
223 Вызывает GraphBuilder.Execute()
```

<a id="sym-826896"></a>

## AccumulationDOF::NormalizeAccumulation::__anonccfa8be90202

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 203 · function

```
AccumulationDOF::NormalizeAccumulation::__anonccfa8be90202(FRHICommandList& RHICmdListLambda)
```

Лямбда AST · строки 203–220

```
202 Захват лямбды — [VertexShader, PixelShader, PassParameters, OutputSize]
204 Вызывает RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
206 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
207 Вызывает RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit)
208 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
209 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
210 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
211 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
212 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
213 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
214 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
215 Вызывает SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0)
217 Вызывает SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
219 Вызывает RHICmdListLambda.DrawPrimitive(0, 1, 1)
```

<a id="sym-826897"></a>

## AccumulationDOF::CopyTexture

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 226 · function

```
void AccumulationDOF::CopyTexture(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT)
```

AST · строки 226–295

```
232 Вызывает check(IsInRenderingThread())
234 Если (!SourceRT || !OutputRT)
236   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyTexture: Null render target")
237   Завершает вызов без значения
240 Объявляет — FRHITexture* SourceTexture = SourceRT->GetRenderTargetTexture();
241 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
243 Если (!SourceTexture || !OutputTexture)
245   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyTexture: Failed to get RHI textures")
246   Завершает вызов без значения
249 Если (SourceTexture == OutputTexture)
251   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyTexture: Source and output textures must not alias")
252   Завершает вызов без значения
256 Объявляет — const bool bFormatsMatch = SourceTexture->GetFormat() == OutputTexture->GetFormat();
257 Объявляет — const bool bSizesMatch = SourceTexture->GetSizeX() == OutputTexture->GetSizeX() && SourceTexture->GetSizeY() == OutputTexture->GetSizeY();
260 Если (bFormatsMatch && bSizesMatch)
262   Объявляет — FRHICopyTextureInfo CopyInfo;
263   Вызывает RHICmdList.CopyTexture(SourceTexture, OutputTexture, CopyInfo)
264   Завершает вызов без значения
268 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
270 Объявляет — FRDGTextureRef SourceRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("CopySource")));
271 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("CopyOutput")));
273 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
274 Объявляет — TShaderMapRef<FAccumulationDOFCopyPS> PixelShader(GlobalShaderMap);
276 Объявляет — FAccumulationDOFCopyPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFCopyPS::FParameters>();
277 Записывает в PassParameters->SourceTexture значение SourceRDG
278 Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
279 Записывает в PassParameters->FrameCounter значение GFrameCounter
280 Записывает в PassParameters->DitherStrength значение (OutputTexture->GetFormat() == PF_FloatRGBA) ? (1.0f / 2048.0f) : 0.0f
281 Записывает в PassParameters->SourceUVMin значение FVector2f(0.0f, 0.0f)
282 Записывает в PassParameters->SourceUVMax значение FVector2f(1.0f, 1.0f)
283 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
285 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
286 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("AccumulationDOFCopy"), PixelShader, PassParameters, FIntRect(0, 0, OutputSize.X, OutputSize.Y))
294 Вызывает GraphBuilder.Execute()
```

<a id="sym-826898"></a>

## AccumulationDOF::CopyCropped

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 297 · function

```
void AccumulationDOF::CopyCropped(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT,const FVector2f & SourceUVMin,const FVector2f & SourceUVMax)
```

AST · строки 297–362

```
305 Вызывает check(IsInRenderingThread())
308 Объявляет — const FVector2f ClampedMin(FMath::Clamp(SourceUVMin.X, 0.0f, 1.0f), FMath::Clamp(SourceUVMin.Y, 0.0f, 1.0f));
309 Объявляет — const FVector2f ClampedMax(FMath::Clamp(SourceUVMax.X, 0.0f, 1.0f), FMath::Clamp(SourceUVMax.Y, 0.0f, 1.0f));
310 Объявляет — const FVector2f FinalUVMin(FMath::Min(ClampedMin.X, ClampedMax.X), FMath::Min(ClampedMin.Y, ClampedMax.Y));
311 Объявляет — const FVector2f FinalUVMax(FMath::Max(ClampedMin.X, ClampedMax.X), FMath::Max(ClampedMin.Y, ClampedMax.Y));
313 Если (!SourceRT || !OutputRT)
315   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyCropped: Null render target")
316   Завершает вызов без значения
319 Объявляет — FRHITexture* SourceTexture = SourceRT->GetRenderTargetTexture();
320 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
322 Если (!SourceTexture || !OutputTexture)
324   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyCropped: Failed to get RHI textures")
325   Завершает вызов без значения
328 Если (SourceTexture == OutputTexture)
330   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyCropped: Source and output textures must not alias")
331   Завершает вызов без значения
335 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
337 Объявляет — FRDGTextureRef SourceRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("CropSource")));
338 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("CropOutput")));
340 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
341 Объявляет — TShaderMapRef<FAccumulationDOFCopyPS> PixelShader(GlobalShaderMap);
343 Объявляет — FAccumulationDOFCopyPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFCopyPS::FParameters>();
344 Записывает в PassParameters->SourceTexture значение SourceRDG
345 Записывает в PassParameters->SourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
346 Записывает в PassParameters->FrameCounter значение GFrameCounter
347 Записывает в PassParameters->DitherStrength значение (OutputTexture->GetFormat() == PF_FloatRGBA) ? (1.0f / 2048.0f) : 0.0f
348 Записывает в PassParameters->SourceUVMin значение FinalUVMin
349 Записывает в PassParameters->SourceUVMax значение FinalUVMax
350 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
352 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
353 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("AccumulationDOFCopyCropped"), PixelShader, PassParameters, FIntRect(0, 0, OutputSize.X, OutputSize.Y))
361 Вызывает GraphBuilder.Execute()
```

<a id="sym-826899"></a>

## AccumulationDOF::ApplyMedianFilter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 381 · function

```
void AccumulationDOF::ApplyMedianFilter(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * InputRT,FTextureRenderTargetResource * OutputRT)
```

AST · строки 381–461

```
387 Вызывает check(IsInRenderingThread())
389 Если (!InputRT || !OutputRT)
391   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyMedianFilter: Null render target")
392   Завершает вызов без значения
395 Объявляет — FRHITexture* InputTexture = InputRT->GetRenderTargetTexture();
396 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
398 Если (!InputTexture || !OutputTexture)
400   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyMedianFilter: Failed to get RHI textures")
401   Завершает вызов без значения
404 Если (InputTexture == OutputTexture)
406   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyMedianFilter: Input and output textures must not alias")
407   Завершает вызов без значения
410 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
413 Объявляет — FRDGTextureRef InputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputTexture, TEXT("MedianInput")));
414 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("MedianOutput")));
417 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
418 Объявляет — TShaderMapRef<FAccumulationDOFMedianVS> VertexShader(GlobalShaderMap);
419 Объявляет — TShaderMapRef<FAccumulationDOFMedianPS> PixelShader(GlobalShaderMap);
422 Объявляет — FAccumulationDOFMedianPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFMedianPS::FParameters>();
423 Записывает в PassParameters->InputTexture значение InputRDG
424 Записывает в PassParameters->InputSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
425 Объявляет — const int32 InputSizeX = FMath::Max(1, static_cast<int32>(InputTexture->GetSizeX()));
426 Объявляет — const int32 InputSizeY = FMath::Max(1, static_cast<int32>(InputTexture->GetSizeY()));
427 Записывает в PassParameters->InputTexelSize значение FVector2f(1.0f / InputSizeX, 1.0f / InputSizeY)
428 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
430 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
432 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AccumulationDOFMedianFilter"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, OutputSize](FRHICommandList& RHICmdListLambda) { RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0); SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters); RHICmdListLambda.DrawPrimitive(0, 1, 1); } )
460 Вызывает GraphBuilder.Execute()
```

<a id="sym-826900"></a>

## AccumulationDOF::ApplyMedianFilter::__anonccfa8be90302

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 437 · function

```
AccumulationDOF::ApplyMedianFilter::__anonccfa8be90302(FRHICommandList& RHICmdListLambda)
```

Лямбда AST · строки 437–457

```
436 Захват лямбды — [VertexShader, PixelShader, PassParameters, OutputSize]
438 Вызывает RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
440 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
442 Вызывает RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit)
444 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
445 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
446 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
447 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
448 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
449 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
450 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
452 Вызывает SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0)
454 Вызывает SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
456 Вызывает RHICmdListLambda.DrawPrimitive(0, 1, 1)
```

<a id="sym-826901"></a>

## AccumulationDOF::InjectToSceneColor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 463 · function

```
void AccumulationDOF::InjectToSceneColor(FRDGBuilder & GraphBuilder,FRDGTextureRef AccumulatedRDG,FRDGTextureRef OutputRDG,const FIntRect & ViewRect,float ProgressBarFraction,bool bDrawProgressBar,float OverscanFraction,bool bDrawPreviewLabel,bool bIsFrozen,bool bApplyAspectFit,const FLensDistortionLUT * LensDistortionLUT)
```

AST · строки 463–578

```
477 Вызывает check(AccumulatedRDG)
478 Вызывает check(OutputRDG)
481 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
482 Объявляет — TShaderMapRef<FAccumulationDOFInjectVS> VertexShader(GlobalShaderMap);
483 Объявляет — TShaderMapRef<FAccumulationDOFInjectPS> PixelShader(GlobalShaderMap);
486 Объявляет — FIntVector AccumSize = AccumulatedRDG->Desc.GetSize();
487 Объявляет — FIntVector OutputSize = OutputRDG->Desc.GetSize();
490 Объявляет — FAccumulationDOFInjectPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFInjectPS::FParameters>();
491 Записывает в PassParameters->AccumulatedTexture значение AccumulatedRDG
492 Записывает в PassParameters->AccumulatedSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
494 Записывает в PassParameters->ViewportRect значение FVector4f( static_cast<float>(ViewRect.Min.X), static_cast<float>(ViewRect.Min.Y), static_cast<float>(ViewRect.Max.X), static_cast<float>(ViewRect.Max.Y) )
501 Записывает в PassParameters->AccumulatedTextureSize значение FVector2f( static_cast<float>(AccumSize.X), static_cast<float>(AccumSize.Y) )
506 Записывает в PassParameters->OutputTextureSize значение FVector2f( static_cast<float>(OutputSize.X), static_cast<float>(OutputSize.Y) )
512 Записывает в PassParameters->ProgressBarFraction значение ProgressBarFraction
513 Записывает в PassParameters->bDrawProgressBar значение bDrawProgressBar ? 1u : 0u
514 Записывает в PassParameters->ViewportSize значение FVector2f( static_cast<float>(ViewRect.Width()), static_cast<float>(ViewRect.Height()) )
518 Записывает в PassParameters->OverscanFraction значение OverscanFraction
519 Записывает в PassParameters->bDrawPreviewLabel значение bDrawPreviewLabel ? 1u : 0u
520 Записывает в PassParameters->bIsFrozen значение bIsFrozen ? 1u : 0u
521 Записывает в PassParameters->bApplyAspectFit значение bApplyAspectFit ? 1u : 0u
527 Объявляет — const bool bApplyLensDistortion = (LensDistortionLUT != nullptr) && LensDistortionLUT->IsEnabled();
529 Записывает в PassParameters->bApplyLensDistortion значение bApplyLensDistortion ? 1u : 0u
530 Записывает в PassParameters->UndistortingDisplacementTexture значение bApplyLensDistortion ? LensDistortionLUT->UndistortingDisplacementTexture : GSystemTextures.GetBlackDummy(GraphBuilder)
534 Записывает в PassParameters->UndistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
537 Записывает в PassParameters->MiniFontTexture значение GSystemTextures.AsciiTexture ? GSystemTextures.AsciiTexture->GetRHI() : GSystemTextures.WhiteDummy->GetRHI()
539 Записывает в PassParameters->FrameCounter значение GFrameCounter
540 Записывает в PassParameters->DitherStrength значение 1.0f / 2048.0f
542 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
544 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AccumulationDOFInject"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, ViewRect](FRHICommandList& RHICmdListLambda) { RHICmdListLambda.SetViewport( static_cast<float>(ViewRect.Min.X), static_cast<float>(ViewRect.Min.Y), 0.0f, static_cast<float>(ViewRect.Max.X), static_cast<float>(ViewRect.Max.Y), 1.0f ); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0); SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters); RHICmdListLambda.DrawPrimitive(0, 1, 1); } )
```

<a id="sym-826902"></a>

## AccumulationDOF::InjectToSceneColor::__anonccfa8be90402

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 549 · function

```
AccumulationDOF::InjectToSceneColor::__anonccfa8be90402(FRHICommandList& RHICmdListLambda)
```

Лямбда AST · строки 549–576

```
548 Захват лямбды — [VertexShader, PixelShader, PassParameters, ViewRect]
550 Вызывает RHICmdListLambda.SetViewport( static_cast<float>(ViewRect.Min.X), static_cast<float>(ViewRect.Min.Y), 0.0f, static_cast<float>(ViewRect.Max.X), static_cast<float>(ViewRect.Max.Y), 1.0f )
559 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
561 Вызывает RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit)
563 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
564 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
565 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
566 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
567 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
568 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
569 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
571 Вызывает SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0)
573 Вызывает SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
575 Вызывает RHICmdListLambda.DrawPrimitive(0, 1, 1)
```

<a id="sym-826903"></a>

## AccumulationDOF::CopyWithProgressBar

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 580 · function

```
void AccumulationDOF::CopyWithProgressBar(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT,float Progress)
```

AST · строки 580–624

```
587 Вызывает check(IsInRenderingThread())
589 Если (!SourceRT || !OutputRT)
591   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyWithProgressBar: Null render target")
592   Завершает вызов без значения
595 Объявляет — FRHITexture* SourceTexture = SourceRT->GetRenderTargetTexture();
596 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
598 Если (!SourceTexture || !OutputTexture)
600   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyWithProgressBar: Failed to get RHI textures")
601   Завершает вызов без значения
604 Если (SourceTexture == OutputTexture)
606   Вызывает UE_LOGF(LogAccumulationDOF, Error, "CopyWithProgressBar: Input and output textures must not alias")
607   Завершает вызов без значения
610 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
613 Объявляет — FRDGTextureRef SourceRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("ProgressBarSource")));
614 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("ProgressBarOutput")));
617 Объявляет — FIntVector OutputSize = OutputRDG->Desc.GetSize();
618 Объявляет — FIntRect ViewRect(0, 0, OutputSize.X, OutputSize.Y);
621 Вызывает InjectToSceneColor(GraphBuilder, SourceRDG, OutputRDG, ViewRect, Progress, true)
623 Вызывает GraphBuilder.Execute()
```

<a id="sym-826904"></a>

## AccumulationDOF::ApplyLateralCA

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 626 · function

```
void AccumulationDOF::ApplyLateralCA(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SampleRT,FTextureRenderTargetResource * OutputRT,float IntensityUV,float StartOffset,const FVector2f & Center)
```

AST · строки 626–709

```
635 Вызывает check(IsInRenderingThread())
637 Если (!SampleRT || !OutputRT)
639   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyLateralCA: Null render target")
640   Завершает вызов без значения
643 Объявляет — FRHITexture* SampleTexture = SampleRT->GetRenderTargetTexture();
644 Объявляет — FRHITexture* OutputTexture = OutputRT->GetRenderTargetTexture();
646 Если (!SampleTexture || !OutputTexture)
648   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyLateralCA: Failed to get RHI textures")
649   Завершает вызов без значения
652 Если (SampleTexture == OutputTexture)
654   Вызывает UE_LOGF(LogAccumulationDOF, Error, "ApplyLateralCA: Input and output textures must not alias")
655   Завершает вызов без значения
658 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
661 Объявляет — FRDGTextureRef SampleRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SampleTexture, TEXT("LateralCASample")));
662 Объявляет — FRDGTextureRef OutputRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputTexture, TEXT("LateralCAOutput")));
665 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
666 Объявляет — TShaderMapRef<FAccumulationDOFLateralCAVS> VertexShader(GlobalShaderMap);
667 Объявляет — TShaderMapRef<FAccumulationDOFLateralCAPS> PixelShader(GlobalShaderMap);
670 Объявляет — FAccumulationDOFLateralCAPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FAccumulationDOFLateralCAPS::FParameters>();
671 Записывает в PassParameters->SampleTexture значение SampleRDG
672 Записывает в PassParameters->SampleSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
673 Записывает в PassParameters->IntensityUV значение IntensityUV
674 Записывает в PassParameters->StartOffset значение StartOffset
675 Записывает в PassParameters->Center значение Center
676 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputRDG, ERenderTargetLoadAction::ENoAction)
678 Объявляет — FIntPoint OutputSize(OutputTexture->GetSizeX(), OutputTexture->GetSizeY());
680 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AccumulationDOFSpectralLateralCA"), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, OutputSize](FRHICommandList& RHICmdListLambda) { RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0); SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters); RHICmdListLambda.DrawPrimitive(0, 1, 1); } )
708 Вызывает GraphBuilder.Execute()
```

<a id="sym-826905"></a>

## AccumulationDOF::ApplyLateralCA::__anonccfa8be90502

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.cpp, строка 685 · function

```
AccumulationDOF::ApplyLateralCA::__anonccfa8be90502(FRHICommandList& RHICmdListLambda)
```

Лямбда AST · строки 685–705

```
684 Захват лямбды — [VertexShader, PixelShader, PassParameters, OutputSize]
686 Вызывает RHICmdListLambda.SetViewport(0, 0, 0.0f, OutputSize.X, OutputSize.Y, 1.0f)
688 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
690 Вызывает RHICmdListLambda.ApplyCachedRenderTargets(GraphicsPSOInit)
692 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
693 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
694 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
695 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
696 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
697 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
698 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
700 Вызывает SetGraphicsPipelineState(RHICmdListLambda, GraphicsPSOInit, 0)
702 Вызывает SetShaderParameters(RHICmdListLambda, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
704 Вызывает RHICmdListLambda.DrawPrimitive(0, 1, 1)
```

<a id="sym-826906"></a>

## FAccumulationDOFAccumulateVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 18 · prototype

```
FAccumulationDOFAccumulateVS::DECLARE_GLOBAL_SHADER(FAccumulationDOFAccumulateVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826907"></a>

## FAccumulationDOFAccumulateVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 19 · prototype

```
FAccumulationDOFAccumulateVS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFAccumulateVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826908"></a>

## FAccumulationDOFAccumulateVS::END_SHADER_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 22 · function

```
FParameters, FAccumulationDOFAccumulateVS::END_SHADER_PARAMETER_STRUCT()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 22–27

```
26 Возвращает true
```

<a id="sym-826909"></a>

## FAccumulationDOFAccumulatePS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 35 · prototype

```
FAccumulationDOFAccumulatePS::DECLARE_GLOBAL_SHADER(FAccumulationDOFAccumulatePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826910"></a>

## FAccumulationDOFAccumulatePS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 36 · prototype

```
FAccumulationDOFAccumulatePS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFAccumulatePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826911"></a>

## FAccumulationDOFAccumulatePS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 39 · function

```
FParameters, FAccumulationDOFAccumulatePS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,PrevAccumTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 39–100

```
99 Возвращает true
```

<a id="sym-826912"></a>

## FAccumulationDOFNormalizeVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 108 · prototype

```
FAccumulationDOFNormalizeVS::DECLARE_GLOBAL_SHADER(FAccumulationDOFNormalizeVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826913"></a>

## FAccumulationDOFNormalizeVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 109 · prototype

```
FAccumulationDOFNormalizeVS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFNormalizeVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826914"></a>

## FAccumulationDOFNormalizeVS::END_SHADER_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 112 · function

```
FParameters, FAccumulationDOFNormalizeVS::END_SHADER_PARAMETER_STRUCT()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 112–117

```
116 Возвращает true
```

<a id="sym-826915"></a>

## FAccumulationDOFNormalizePS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 125 · prototype

```
FAccumulationDOFNormalizePS::DECLARE_GLOBAL_SHADER(FAccumulationDOFNormalizePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826916"></a>

## FAccumulationDOFNormalizePS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 126 · prototype

```
FAccumulationDOFNormalizePS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFNormalizePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826917"></a>

## FAccumulationDOFNormalizePS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 129 · function

```
FParameters, FAccumulationDOFNormalizePS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,AccumTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 129–138

```
137 Возвращает true
```

<a id="sym-826918"></a>

## AccumulationDOF::AccumulateSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 242 · prototype

```
void AccumulationDOF::AccumulateSample(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * PrevAccumRT,FTextureRenderTargetResource * SampleRT,FTextureRenderTargetResource * OutputRT,FRHITexture * BokehTextureRHI,FRHISamplerState * BokehSamplerRHI,const FAccumulateSampleParams & Params)
```

[Разбор связанной реализации](symbols-0827.md#sym-826893)

Комментарий исходника

```
High-level accumulation function
Accumulates a sample into the accumulation buffer using custom shader with bokeh weighting
```

<a id="sym-826919"></a>

## AccumulationDOF::NormalizeAccumulation

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 256 · prototype

```
void AccumulationDOF::NormalizeAccumulation(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * AccumRT,FTextureRenderTargetResource * OutputRT,float InvWeightSum)
```

[Разбор связанной реализации](symbols-0827.md#sym-826895)

Комментарий исходника

```
High-level normalization function
Normalizes accumulated samples by total weight sum
```

<a id="sym-826920"></a>

## AccumulationDOF::CopyTexture

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 266 · prototype

```
void AccumulationDOF::CopyTexture(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT)
```

[Разбор связанной реализации](symbols-0827.md#sym-826897)

Комментарий исходника

```
Copies source texture to output texture.
```

<a id="sym-826921"></a>

## AccumulationDOF::CopyCropped

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 282 · prototype

```
void AccumulationDOF::CopyCropped(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT,const FVector2f & SourceUVMin,const FVector2f & SourceUVMax)
```

[Разбор связанной реализации](symbols-0827.md#sym-826898)

Комментарий исходника

```
Copies a cropped region from source texture to output texture.
Used for overscan cropping where source is larger than destination.

@param RHICmdList  - RHI command list
@param SourceRT    - Source render target (overscanned)
@param OutputRT    - Output render target (nominal size)
@param SourceUVMin - Minimum UV coordinates of source region to copy
@param SourceUVMax - Maximum UV coordinates of source region to copy
```

<a id="sym-826922"></a>

## AccumulationDOF::ApplyMedianFilter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 293 · prototype

```
void AccumulationDOF::ApplyMedianFilter(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * InputRT,FTextureRenderTargetResource * OutputRT)
```

[Разбор связанной реализации](symbols-0827.md#sym-826899)

Комментарий исходника

```
Applies 3x3 median filter for noise reduction (per Life of a Bokeh - Siggraph 2018)
```

<a id="sym-826923"></a>

## AccumulationDOF::InjectToSceneColor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 318 · prototype

```
void AccumulationDOF::InjectToSceneColor(FRDGBuilder & GraphBuilder,FRDGTextureRef AccumulatedRDG,FRDGTextureRef OutputRDG,const FIntRect & ViewRect,float ProgressBarFraction=-1.0f,bool bDrawProgressBar=false,float OverscanFraction=0.0f,bool bDrawPreviewLabel=false,bool bIsFrozen=false,bool bApplyAspectFit=true,const FLensDistortionLUT * LensDistortionLUT=nullptr)
```

[Разбор связанной реализации](symbols-0827.md#sym-826901)

Комментарий исходника

```
Inject accumulated DOF texture into scene color using RDG
Used by the scene view extension to replace scene color with accumulated result

@param GraphBuilder        - The RDG builder
@param AccumulatedRDG      - The accumulated texture
@param OutputRDG           - The output scene color texture
@param ViewRect            - The viewport rectangle
@param ProgressBarFraction - Progress bar fill fraction (0.0 to 1.0), or negative to disable
@param bDrawProgressBar    - Whether to draw the progress bar overlay or not
@param OverscanFraction    - Overscan fraction for progress bar positioning
@param bDrawPreviewLabel   - Whether to draw "Accumulation DOF Preview" label (level editor only)
@param bIsFrozen           - Whether preview is frozen (appends "(FROZEN)" to label)
@param bApplyAspectFit     - When true, letterbox/pillarbox if the accumulator and viewport
                             aspects differ. Set false when the caller has already shrunk
                             the ViewRect to the target aspect.
@param LensDistortionLUT   - When non-null and IsEnabled(), the shader applies the undistorting
                             displacement to warp the accumulated buffer through the lens.
```

<a id="sym-826924"></a>

## AccumulationDOF::CopyWithProgressBar

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 341 · prototype

```
void AccumulationDOF::CopyWithProgressBar(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SourceRT,FTextureRenderTargetResource * OutputRT,float Progress)
```

[Разбор связанной реализации](symbols-0827.md#sym-826903)

Комментарий исходника

```
Copies source texture to output texture with optional progress bar overlay.
Used for preview mode without post-processing.

@param RHICmdList - RHI command list
@param SourceRT   - Source render target
@param OutputRT   - Output render target
@param Progress   - Progress bar fill fraction [0, 1]
```

<a id="sym-826925"></a>

## AccumulationDOF::ApplyLateralCA

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 359 · prototype

```
void AccumulationDOF::ApplyLateralCA(FRHICommandListImmediate & RHICmdList,FTextureRenderTargetResource * SampleRT,FTextureRenderTargetResource * OutputRT,float IntensityUV,float StartOffset,const FVector2f & Center)
```

[Разбор связанной реализации](symbols-0827.md#sym-826904)

Комментарий исходника

```
Apply spectral lateral chromatic aberration.
Uses multi-band spectral sampling for smooth rainbow fringes instead of simple RGB split.

@param RHICmdList  - RHI command list
@param SampleRT    - Input sample render target
@param OutputRT    - Output render target (receives result with spectral chromatic aberration)
@param IntensityUV - Intensity in UV space (SceneFringeIntensity / min dimension)
@param StartOffset - Per-axis threshold where effect begins [0,1]
@param Center      - Center point in UV space
```

<a id="sym-826926"></a>

## FAccumulationDOFCopyPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 375 · prototype

```
FAccumulationDOFCopyPS::DECLARE_GLOBAL_SHADER(FAccumulationDOFCopyPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826927"></a>

## FAccumulationDOFCopyPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 376 · prototype

```
FAccumulationDOFCopyPS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFCopyPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826928"></a>

## FAccumulationDOFCopyPS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 379 · function

```
FParameters, FAccumulationDOFCopyPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,SourceTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 379–393

```
392 Возвращает true
```

<a id="sym-826929"></a>

## FAccumulationDOFMedianVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 401 · prototype

```
FAccumulationDOFMedianVS::DECLARE_GLOBAL_SHADER(FAccumulationDOFMedianVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826930"></a>

## FAccumulationDOFMedianVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 402 · prototype

```
FAccumulationDOFMedianVS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFMedianVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826931"></a>

## FAccumulationDOFMedianVS::END_SHADER_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 405 · function

```
FParameters, FAccumulationDOFMedianVS::END_SHADER_PARAMETER_STRUCT()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 405–410

```
409 Возвращает true
```

<a id="sym-826932"></a>

## FAccumulationDOFMedianPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 418 · prototype

```
FAccumulationDOFMedianPS::DECLARE_GLOBAL_SHADER(FAccumulationDOFMedianPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826933"></a>

## FAccumulationDOFMedianPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 419 · prototype

```
FAccumulationDOFMedianPS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFMedianPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826934"></a>

## FAccumulationDOFMedianPS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 422 · function

```
FParameters, FAccumulationDOFMedianPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,InputTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 422–431

```
430 Возвращает true
```

<a id="sym-826935"></a>

## FAccumulationDOFInjectVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 443 · prototype

```
FAccumulationDOFInjectVS::DECLARE_GLOBAL_SHADER(FAccumulationDOFInjectVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826936"></a>

## FAccumulationDOFInjectVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 444 · prototype

```
FAccumulationDOFInjectVS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFInjectVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826937"></a>

## FAccumulationDOFInjectVS::END_SHADER_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 447 · function

```
FParameters, FAccumulationDOFInjectVS::END_SHADER_PARAMETER_STRUCT()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 447–452

```
451 Возвращает true
```

<a id="sym-826938"></a>

## FAccumulationDOFInjectPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 460 · prototype

```
FAccumulationDOFInjectPS::DECLARE_GLOBAL_SHADER(FAccumulationDOFInjectPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826939"></a>

## FAccumulationDOFInjectPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 461 · prototype

```
FAccumulationDOFInjectPS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFInjectPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826940"></a>

## FAccumulationDOFInjectPS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 464 · function

```
FParameters, FAccumulationDOFInjectPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,AccumulatedTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 464–489

```
488 Возвращает true
```

<a id="sym-826941"></a>

## FAccumulationDOFLateralCAVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 501 · prototype

```
FAccumulationDOFLateralCAVS::DECLARE_GLOBAL_SHADER(FAccumulationDOFLateralCAVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826942"></a>

## FAccumulationDOFLateralCAVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 502 · prototype

```
FAccumulationDOFLateralCAVS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFLateralCAVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826943"></a>

## FAccumulationDOFLateralCAVS::END_SHADER_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 505 · function

```
FParameters, FAccumulationDOFLateralCAVS::END_SHADER_PARAMETER_STRUCT()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 505–510

```
509 Возвращает true
```

<a id="sym-826944"></a>

## FAccumulationDOFLateralCAPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 519 · prototype

```
FAccumulationDOFLateralCAPS::DECLARE_GLOBAL_SHADER(FAccumulationDOFLateralCAPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-826945"></a>

## FAccumulationDOFLateralCAPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 520 · prototype

```
FAccumulationDOFLateralCAPS::SHADER_USE_PARAMETER_STRUCT(FAccumulationDOFLateralCAPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-826946"></a>

## FAccumulationDOFLateralCAPS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Shaders/AccumulationDOFShaders.h, строка 523 · function

```
FParameters, FAccumulationDOFLateralCAPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,SampleTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 523–534

```
533 Возвращает true
```

<a id="sym-826947"></a>

## AccumulationDOFMath::Halton

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 10 · function

```
float AccumulationDOFMath::Halton(int32 Index,int32 Base)
```

AST · строки 10–33

```
16 Если (Base < 2)
18   Возвращает 0.0f
21 Объявляет — float Result = 0.0f;
22 Объявляет — float PositionalWeight = 1.0f;
23 Объявляет — int32 RemainingIndex = Index + 1;
25 Цикл с условием — while (RemainingIndex > 0)
27   Записывает в PositionalWeight значение PositionalWeight / Base
28   Записывает в Result значение Result + PositionalWeight * (RemainingIndex % Base)
29   Записывает в RemainingIndex значение RemainingIndex / Base
32 Возвращает Result
```

<a id="sym-826948"></a>

## AccumulationDOFMath::ConcentricDiskSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 35 · function

```
FVector2f AccumulationDOFMath::ConcentricDiskSample(float U,float V)
```

AST · строки 35–73

```
42 Объявляет — const float A = 2.0f * U - 1.0f;
43 Объявляет — const float B = 2.0f * V - 1.0f;
45 Если (A == 0.0f && B == 0.0f)
47   Возвращает FVector2f(0.0f, 0.0f)
50 Объявляет — float Theta;
51 Объявляет — float R;
58 Если (A * A > B * B)
60   Записывает в R значение A
61   Записывает в Theta значение (PI / 4.0f) * (B / A)
63 Иначе
65   Записывает в R значение B
66   Записывает в Theta значение (PI / 2.0f) - (PI / 4.0f) * (A / B)
69 Возвращает FVector2f( R * FMath::Cos(Theta), R * FMath::Sin(Theta) )
```

<a id="sym-826949"></a>

## AccumulationDOFMath::GenerateApertureSamplesHalton

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 75 · function

```
void AccumulationDOFMath::GenerateApertureSamplesHalton(int32 NumSamples,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

AST · строки 75–103

```
77 Если (NumSamples <= 0)
79   Вызывает OutOffsets.Reset()
80   Завершает вызов без значения
83 Вызывает OutOffsets.Reset(NumSamples)
85 Объявляет — const float EffectiveRadiusCm = ApertureRadiusCm * (1.0f - ApertureSampleMargin);
87 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx)
94   Объявляет — float U = Halton(SampleIdx, 2);
95   Объявляет — float V = Halton(SampleIdx, 3);
98   Объявляет — FVector2f UnitSample = ConcentricDiskSample(U, V);
101   Вызывает OutOffsets.Add(UnitSample * EffectiveRadiusCm)
```

<a id="sym-826950"></a>

## AccumulationDOFMath::ComputeRingCountForSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 105 · function

```
int32 AccumulationDOFMath::ComputeRingCountForSamples(int32 DesiredSamples)
```

AST · строки 105–132

```
122 Если (DesiredSamples <= 1)
124   Возвращает 0
127 Объявляет — const float K = static_cast<float>(RingSamplesIncrement);
128 Объявляет — const float Discriminant = 1.0f + 8.0f * (DesiredSamples - 1) / K;
129 Объявляет — const float R = (-1.0f + FMath::Sqrt(Discriminant)) / 2.0f;
131 Возвращает FMath::CeilToInt32(R)
```

<a id="sym-826951"></a>

## AccumulationDOFMath::GenerateApertureSamplesRing

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 134 · function

```
void AccumulationDOFMath::GenerateApertureSamplesRing(int32 NumRings,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

AST · строки 134–223

```
136 Объявляет — const int32 TotalSamples = GetRingSampleCount(NumRings);
137 Вызывает OutOffsets.Reset(TotalSamples)
140 Вызывает OutOffsets.Add(FVector2f(0.0f, 0.0f))
142 Если (NumRings <= 0)
144   Завершает вызов без значения
147 Объявляет — const float EffectiveRadiusCm = ApertureRadiusCm * (1.0f - ApertureSampleMargin);
150 Цикл — for (int32 RingId = 0; RingId < NumRings; ++RingId)
153   Объявляет — const int32 RingSampleCount = (RingId + 1) * RingSamplesIncrement;
157   Объявляет — const float NormalizedRadius = static_cast<float>(RingId + 1) / static_cast<float>(NumRings);
158   Объявляет — const float RingRadius = NormalizedRadius * EffectiveRadiusCm;
165   Объявляет — const float GoldenRotation = GoldenAngle * static_cast<float>(RingId);
167   Цикл — for (int32 SampleId = 0; SampleId < RingSampleCount; ++SampleId)
171     Объявляет — const float Angle = TWO_PI * static_cast<float>(SampleId) / static_cast<float>(RingSampleCount) + GoldenRotation;
173     Вызывает OutOffsets.Add(FVector2f( RingRadius * FMath::Cos(Angle), RingRadius * FMath::Sin(Angle) ))
184 Объявляет — int32 CurrentRingStart = 1;
186 Цикл — for (int32 RingId = 0; RingId < NumRings; ++RingId)
188   Объявляет — const int32 RingSampleCount = (RingId + 1) * RingSamplesIncrement;
189   Объявляет — const int32 CurrentRingEnd = CurrentRingStart + RingSampleCount;
192   Объявляет — const FVector2f RefPoint = OutOffsets[CurrentRingStart - 1];
195   Объявляет — int32 ClosestIdx = CurrentRingStart;
196   Объявляет — float MinDistSq = FLT_MAX;
198   Цикл — for (int32 SampleIdx = CurrentRingStart; SampleIdx < CurrentRingEnd; ++SampleIdx)
200     Объявляет — const float DistSq = FVector2f::DistSquared(OutOffsets[SampleIdx], RefPoint);
201     Если (DistSq < MinDistSq)
203       Записывает в MinDistSq значение DistSq
204       Записывает в ClosestIdx значение SampleIdx
209   Если (ClosestIdx != CurrentRingStart)
213     Объявляет — const int32 RotateCount = ClosestIdx - CurrentRingStart;
214     Вызывает AlgoImpl::RotateInternal( OutOffsets.GetData() + CurrentRingStart, RingSampleCount, RotateCount )
221   Записывает в CurrentRingStart значение CurrentRingEnd
```

<a id="sym-826952"></a>

## AccumulationDOFMath::GenerateApertureSamplesVogel

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 225 · function

```
void AccumulationDOFMath::GenerateApertureSamplesVogel(int32 NumSamples,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

AST · строки 225–257

```
227 Если (NumSamples <= 0)
229   Вызывает OutOffsets.Reset()
230   Завершает вызов без значения
233 Вызывает OutOffsets.Reset(NumSamples)
236 Вызывает OutOffsets.Add(FVector2f(0.0f, 0.0f))
238 Если (NumSamples == 1)
240   Завершает вызов без значения
243 Объявляет — const float EffectiveRadiusCm = ApertureRadiusCm * (1.0f - ApertureSampleMargin);
244 Объявляет — const float InvMaxIndex = 1.0f / static_cast<float>(NumSamples - 1);
246 Цикл — for (int32 SampleIdx = 1; SampleIdx < NumSamples; ++SampleIdx)
248   Объявляет — const float Theta = GoldenAngle * static_cast<float>(SampleIdx);
249   Объявляет — const float NormalizedRadius = FMath::Sqrt(static_cast<float>(SampleIdx) * InvMaxIndex);
250   Объявляет — const float Radius = NormalizedRadius * EffectiveRadiusCm;
252   Вызывает OutOffsets.Add(FVector2f( Radius * FMath::Cos(Theta), Radius * FMath::Sin(Theta) ))
```

<a id="sym-826953"></a>

## AccumulationDOFMath::ComputeSensorCorners

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 259 · function

```
void AccumulationDOFMath::ComputeSensorCorners(float SensorWidthCm,float SensorHeightCm,float FocalLengthCm,FVector OutCorners[4])
```

AST · строки 259–270

```
261 Объявляет — const float HalfWidth = SensorWidthCm * 0.5f;
262 Объявляет — const float HalfHeight = SensorHeightCm * 0.5f;
266 Записывает в OutCorners[0] значение FVector(-HalfWidth, -HalfHeight, -FocalLengthCm)
267 Записывает в OutCorners[1] значение FVector( HalfWidth, -HalfHeight, -FocalLengthCm)
268 Записывает в OutCorners[2] значение FVector(-HalfWidth, HalfHeight, -FocalLengthCm)
269 Записывает в OutCorners[3] значение FVector( HalfWidth, HalfHeight, -FocalLengthCm)
```

<a id="sym-826954"></a>

## AccumulationDOFMath::ComputeFocusPlaneCorners

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 272 · function

```
void AccumulationDOFMath::ComputeFocusPlaneCorners(const FVector SensorCorners[4],float FocusDistanceCm,FVector OutFocusCorners[4])
```

AST · строки 272–297

```
277 Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
280   Объявляет — const float AbsZ = FMath::Abs(SensorCorners[CornerIdx].Z);
282   Если (AbsZ < KINDA_SMALL_NUMBER)
285     Записывает в OutFocusCorners[CornerIdx] значение FVector(0, 0, FocusDistanceCm)
286     Переходит к следующей итерации — continue;
289   Объявляет — float Scale = FocusDistanceCm / AbsZ;
291   Записывает в OutFocusCorners[CornerIdx] значение FVector( SensorCorners[CornerIdx].X * Scale, SensorCorners[CornerIdx].Y * Scale, FocusDistanceCm )
```

<a id="sym-826955"></a>

## AccumulationDOFMath::ComputeOffAxisFrustum

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 299 · function

```
void AccumulationDOFMath::ComputeOffAxisFrustum(const FVector FocusCorners[4],const FVector2f & ApertureOffsetCm,float NearCm,float & OutLeft,float & OutRight,float & OutBottom,float & OutTop)
```

AST · строки 299–351

```
310 Объявляет — const FVector ApertureSamplePoint(ApertureOffsetCm.X, ApertureOffsetCm.Y, 0.0f);
313 Записывает в OutLeft значение FLT_MAX
314 Записывает в OutRight значение -FLT_MAX
315 Записывает в OutBottom значение FLT_MAX
316 Записывает в OutTop значение -FLT_MAX
320 Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
323   Объявляет — const FVector FrustumEdgeRay = FocusCorners[CornerIdx] - ApertureSamplePoint;
326   Если (FMath::Abs(FrustumEdgeRay.Z) < KINDA_SMALL_NUMBER)
329     Переходит к следующей итерации — continue;
333   Объявляет — const float T = (NearCm - ApertureSamplePoint.Z) / FrustumEdgeRay.Z;
334   Объявляет — const FVector NearPoint = ApertureSamplePoint + T * FrustumEdgeRay;
336   Объявляет — const FVector NearPointRelativeToSamplePoint = NearPoint - ApertureSamplePoint;
338   Записывает в OutLeft значение FMath::Min(OutLeft , NearPointRelativeToSamplePoint.X)
339   Записывает в OutRight значение FMath::Max(OutRight , NearPointRelativeToSamplePoint.X)
340   Записывает в OutBottom значение FMath::Min(OutBottom, NearPointRelativeToSamplePoint.Y)
341   Записывает в OutTop значение FMath::Max(OutTop , NearPointRelativeToSamplePoint.Y)
344 Если (OutLeft >= OutRight || OutBottom >= OutTop)
346   Записывает в OutLeft значение -NearCm
347   Записывает в OutRight значение NearCm
348   Записывает в OutBottom значение -NearCm
349   Записывает в OutTop значение NearCm
```

<a id="sym-826956"></a>

## AccumulationDOFMath::BuildOffAxisProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 353 · function

```
FMatrix AccumulationDOFMath::BuildOffAxisProjectionMatrix(float Left,float Right,float Bottom,float Top,float NearPlane,float FarPlane)
```

AST · строки 353–410

```
365 Объявляет — const float n = NearPlane;
366 Объявляет — const float f = FarPlane;
367 Объявляет — const float r = Right;
368 Объявляет — const float l = Left;
369 Объявляет — const float t = Top;
370 Объявляет — const float b = Bottom;
373 Если (FMath::Abs(r - l) < KINDA_SMALL_NUMBER || FMath::Abs(t - b) < KINDA_SMALL_NUMBER)
376   Возвращает FMatrix::Identity
390 Объявляет — const float mx = 2.0f * n / (r - l);
391 Объявляет — const float my = 2.0f * n / (t - b);
394 Объявляет — const float ma = -(r + l) / (r - l);
395 Объявляет — const float mb = -(t + b) / (t - b);
398 Объявляет — const float mc = FMath::IsNearlyEqual(f, n) ? 0 : n / (n - f);
399 Объявляет — const float md = FMath::IsNearlyEqual(f, n) ? n : -f * n / (n - f);
400 Объявляет — const float me = 1.0f;
402 Объявляет — FMatrix Result( FPlane(mx, 0, 0, 0), FPlane( 0, my, 0, 0), FPlane(ma, mb, mc, me), FPlane( 0, 0, md, 0) );
409 Возвращает Result
```

<a id="sym-826957"></a>

## AccumulationDOFMath::ReorderSamplesForPendulum

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 412 · function

```
void AccumulationDOFMath::ReorderSamplesForPendulum(TArray<FVector2f> & InOutOffsets)
```

AST · строки 412–440

```
416 Объявляет — const int32 N = InOutOffsets.Num();
418 Если (N <= 2)
420   Завершает вызов без значения
423 Объявляет — TArray<FVector2f> Reordered;
424 Вызывает Reordered.Reserve(N)
427 Цикл — for (int32 Idx = 0; Idx < N; Idx += 2)
429   Вызывает Reordered.Add(InOutOffsets[Idx])
433 Объявляет — const int32 LastOddIdx = (N % 2 == 0) ? (N - 1) : (N - 2);
434 Цикл — for (int32 Idx = LastOddIdx; Idx >= 1; Idx -= 2)
436   Вызывает Reordered.Add(InOutOffsets[Idx])
439 Записывает в InOutOffsets значение MoveTemp(Reordered)
```

<a id="sym-826958"></a>

## AccumulationDOFMath::GenerateHaltonJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 442 · function

```
FVector2f AccumulationDOFMath::GenerateHaltonJitter(int32 SampleIndex)
```

AST · строки 442–447

```
444 Объявляет — const float HaltonX = Halton(SampleIndex, 2);
445 Объявляет — const float HaltonY = Halton(SampleIndex, 3);
446 Возвращает FVector2f(HaltonX - 0.5f, HaltonY - 0.5f)
```

<a id="sym-826959"></a>

## AccumulationDOFMath::GenerateSobolJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 449 · function

```
FVector2f AccumulationDOFMath::GenerateSobolJitter(int32 SampleIndex,uint32 RotationSeed)
```

AST · строки 449–461

```
452 Объявляет — const int32 SeedX = static_cast<int32>(RotationSeed & 0xFFFFFF);
453 Объявляет — const int32 SeedY = static_cast<int32>((RotationSeed >> 8) & 0xFFFFFF);
457 Объявляет — const float SobolX = FSobol::Evaluate(SampleIndex, 0, SeedX);
458 Объявляет — const float SobolY = FSobol::Evaluate(SampleIndex, 1, SeedY);
460 Возвращает FVector2f(SobolX - 0.5f, SobolY - 0.5f)
```

<a id="sym-826960"></a>

## AccumulationDOFMath::MitchellNetravali1D

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.cpp, строка 463 · function

```
float AccumulationDOFMath::MitchellNetravali1D(float Distance)
```

AST · строки 463–492

```
468 Объявляет — constexpr float B = 1.0f / 3.0f;
469 Объявляет — constexpr float C = 1.0f / 3.0f;
471 Объявляет — const float AbsD = FMath::Abs(Distance);
473 Если (AbsD < 1.0f)
475   Объявляет — constexpr float Q0_0 = (6.0f - 2.0f * B) / 6.0f;
476   Объявляет — constexpr float Q0_2 = (-18.0f + 12.0f * B + 6.0f * C) / 6.0f;
477   Объявляет — constexpr float Q0_3 = (12.0f - 9.0f * B - 6.0f * C) / 6.0f;
479   Возвращает Q0_0 + AbsD * AbsD * (Q0_2 + AbsD * Q0_3)
481 Иначе
481   Если (AbsD < 2.0f)
483     Объявляет — constexpr float Q1_0 = (8.0f * B + 24.0f * C) / 6.0f;
484     Объявляет — constexpr float Q1_1 = (-12.0f * B - 48.0f * C) / 6.0f;
485     Объявляет — constexpr float Q1_2 = (6.0f * B + 30.0f * C) / 6.0f;
486     Объявляет — constexpr float Q1_3 = (-B - 6.0f * C) / 6.0f;
488     Возвращает Q1_0 + AbsD * (Q1_1 + AbsD * (Q1_2 + AbsD * Q1_3))
491 Возвращает 0.0f
```

<a id="sym-826961"></a>

## AccumulationDOFMath::MmToCm

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 38 · function

```
float AccumulationDOFMath::MmToCm(float Mm)
```

AST · строки 38–41

```
40 Возвращает Mm * 0.1f
```

<a id="sym-826962"></a>

## AccumulationDOFMath::CmToMm

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 44 · function

```
float AccumulationDOFMath::CmToMm(float Cm)
```

AST · строки 44–47

```
46 Возвращает Cm * 10.0f
```

<a id="sym-826963"></a>

## AccumulationDOFMath::GetApertureRadiusCm

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 50 · function

```
float AccumulationDOFMath::GetApertureRadiusCm(float FocalLengthMm,float FStop)
```

AST · строки 50–57

```
55 Объявляет — const float SafeFStop = FMath::Max(FStop, KINDA_SMALL_NUMBER);
56 Возвращает 0.05f * (FocalLengthMm / SafeFStop)
```

<a id="sym-826964"></a>

## AccumulationDOFMath::ComputeSphericalAberrationShift

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 70 · function

```
float AccumulationDOFMath::ComputeSphericalAberrationShift(const FVector2f & ApertureOffsetCm,float ApertureRadiusCm,float FocalLengthCm,float SphericalAberrationCm)
```

AST · строки 70–98

```
76 Если (FMath::IsNearlyZero(SphericalAberrationCm) || ApertureRadiusCm <= KINDA_SMALL_NUMBER || FocalLengthCm <= KINDA_SMALL_NUMBER)
78   Возвращает 0.0f
82 Объявляет — const float OffsetMagnitudeCm = FMath::Sqrt(ApertureOffsetCm.X * ApertureOffsetCm.X + ApertureOffsetCm.Y * ApertureOffsetCm.Y);
83 Объявляет — const float Rho = FMath::Clamp(OffsetMagnitudeCm / ApertureRadiusCm, 0.0f, 1.0f);
84 Объявляет — const float RhoSquared = Rho * Rho;
87 Объявляет — const float NA = ApertureRadiusCm / FocalLengthCm;
88 Объявляет — const float NASquared = FMath::Max(NA * NA, UE_KINDA_SMALL_NUMBER);
91 Объявляет — const float n_image = 1.0f;
95 Объявляет — const float DeltaZCm = -(4.0f / (n_image * NASquared)) * SphericalAberrationCm * RhoSquared;
97 Возвращает DeltaZCm
```

<a id="sym-826965"></a>

## AccumulationDOFMath::ComputeDOFSplatsFStop

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 110 · function

```
float AccumulationDOFMath::ComputeDOFSplatsFStop(float ApertureRadiusCm,float FocalLengthMm,float BaseFraction)
```

AST · строки 110–131

```
115 Если (BaseFraction <= 0.0f || ApertureRadiusCm <= KINDA_SMALL_NUMBER || FocalLengthMm <= KINDA_SMALL_NUMBER)
117   Возвращает 0.0f
121 Объявляет — const float MainApertureDiameterMm = CmToMm(ApertureRadiusCm * 2.0f);
122 Объявляет — const float SplatDiameterMm = MainApertureDiameterMm * BaseFraction;
124 Если (SplatDiameterMm <= KINDA_SMALL_NUMBER)
126   Возвращает 0.0f
130 Возвращает FocalLengthMm / SplatDiameterMm
```

<a id="sym-826966"></a>

## AccumulationDOFMath::Halton

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 136 · prototype

```
float AccumulationDOFMath::Halton(int32 Index,int32 Base)
```

[Разбор связанной реализации](symbols-0827.md#sym-826947)

Комментарий исходника

```
Generate Halton sequence value for given index and base. Index is 0-based.
```

<a id="sym-826967"></a>

## AccumulationDOFMath::ConcentricDiskSample

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 142 · prototype

```
FVector2f AccumulationDOFMath::ConcentricDiskSample(float U,float V)
```

[Разбор связанной реализации](symbols-0827.md#sym-826948)

Комментарий исходника

```
Map uniform [0,1) samples to a unit disk using Shirley-Chiu concentric disk mapping
Returns point on disk with radius <= 1.0
```

<a id="sym-826968"></a>

## AccumulationDOFMath::GenerateApertureSamplesHalton

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 152 · prototype

```
void AccumulationDOFMath::GenerateApertureSamplesHalton(int32 NumSamples,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

[Разбор связанной реализации](symbols-0827.md#sym-826949)

Комментарий исходника

```
Generate aperture sample offsets using Halton sequence for thin-lens camera.
Samples are mapped to a unit disk using Shirley-Chiu concentric disk mapping.

@param NumSamples       - Number of samples to generate
@param ApertureRadiusCm - Aperture radius in cm
@param OutOffsets       - Output array of 2D offsets
```

<a id="sym-826969"></a>

## AccumulationDOFMath::GenerateApertureSamplesRing

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 163 · prototype

```
void AccumulationDOFMath::GenerateApertureSamplesRing(int32 NumRings,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

[Разбор связанной реализации](symbols-0827.md#sym-826951)

Комментарий исходника

```
Generate aperture sample offsets using concentric ring pattern.
Samples are arranged in rings with staggered angular offsets between rings to maximize
minimum distance between samples.

@param NumRings         - Number of rings (0 = center only, 1 = 1 + RingSamplesIncrement samples, 2 = 1 + 2*RingSamplesIncrement samples, etc.)
@param ApertureRadiusCm - Aperture radius in cm
@param OutOffsets       - Output array of 2D offsets
```

<a id="sym-826970"></a>

## AccumulationDOFMath::GenerateApertureSamplesVogel

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 172 · prototype

```
void AccumulationDOFMath::GenerateApertureSamplesVogel(int32 NumSamples,float ApertureRadiusCm,TArray<FVector2f> & OutOffsets)
```

[Разбор связанной реализации](symbols-0827.md#sym-826952)

Комментарий исходника

```
Generate aperture sample offsets using Vogel spiral

@param NumSamples       - Number of samples to generate (uses exact count)
@param ApertureRadiusCm - Aperture radius in cm
@param OutOffsets       - Output array of 2D offsets
```

<a id="sym-826971"></a>

## AccumulationDOFMath::ComputeRingCountForSamples

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 177 · prototype

```
int32 AccumulationDOFMath::ComputeRingCountForSamples(int32 DesiredSamples)
```

[Разбор связанной реализации](symbols-0827.md#sym-826950)

Комментарий исходника

```
Compute the number of rings needed to achieve at least the desired sample count.
```

<a id="sym-826972"></a>

## AccumulationDOFMath::GetRingSampleCount

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 183 · function

```
int32 AccumulationDOFMath::GetRingSampleCount(int32 NumRings)
```

AST · строки 183–193

```
185 Если (NumRings <= 0)
187   Возвращает 1
190 Объявляет — const int64 Rings64 = static_cast<int64>(NumRings);
191 Объявляет — const int64 Samples64 = 1 + (static_cast<int64>(RingSamplesIncrement) * Rings64 * (Rings64 + 1)) / 2;
192 Возвращает static_cast<int32>(FMath::Min(Samples64, static_cast<int64>(MAX_int32)))
```

<a id="sym-826973"></a>

## AccumulationDOFMath::ComputeSensorCorners

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 203 · prototype

```
void AccumulationDOFMath::ComputeSensorCorners(float SensorWidthCm,float SensorHeightCm,float FocalLengthCm,FVector OutCorners[4])
```

[Разбор связанной реализации](symbols-0827.md#sym-826953)

Комментарий исходника

```
Compute sensor corners in camera local space

@param SensorWidthCm  - Sensor width in cm
@param SensorHeightCm - Sensor height in cm
@param FocalLengthCm  - Focal length in cm
@param OutCorners     - Output array of 4 corner positions
```

<a id="sym-826974"></a>

## AccumulationDOFMath::ComputeFocusPlaneCorners

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 213 · prototype

```
void AccumulationDOFMath::ComputeFocusPlaneCorners(const FVector SensorCorners[4],float FocusDistanceCm,FVector OutFocusCorners[4])
```

[Разбор связанной реализации](symbols-0827.md#sym-826954)

Комментарий исходника

```
Compute focus plane corners by intersecting rays from aperture center through sensor corners
with the focus plane at FocusDistanceCm

@param SensorCorners   - 4 sensor corners in camera local space
@param FocusDistanceCm - Focus distance in cm
@param OutFocusCorners - Output array of 4 focus plane corners
```

<a id="sym-826975"></a>

## AccumulationDOFMath::ComputeOffAxisFrustum

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 223 · prototype

```
void AccumulationDOFMath::ComputeOffAxisFrustum(const FVector FocusCorners[4],const FVector2f & ApertureOffsetCm,float NearCm,float & OutLeft,float & OutRight,float & OutBottom,float & OutTop)
```

[Разбор связанной реализации](symbols-0827.md#sym-826955)

Комментарий исходника

```
Compute off-axis frustum bounds at the near plane for a given aperture sample offset

@param FocusCorners     - 4 corners of the focus plane quad
@param ApertureOffsetCm - 2D offset on the lens, in cm
@param NearCm           - Near clipping plane distance
@params OutLeft, OutRight, OutBottom, OutTop - Frustum bounds at near plane
```

<a id="sym-826976"></a>

## AccumulationDOFMath::BuildOffAxisProjectionMatrix

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 236 · prototype

```
FMatrix AccumulationDOFMath::BuildOffAxisProjectionMatrix(float Left,float Right,float Bottom,float Top,float NearPlane,float FarPlane)
```

[Разбор связанной реализации](symbols-0827.md#sym-826956)

Комментарий исходника

```
Build an off-axis perspective projection matrix.
```

<a id="sym-826977"></a>

## AccumulationDOFMath::ReorderSamplesForPendulum

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 251 · prototype

```
void AccumulationDOFMath::ReorderSamplesForPendulum(TArray<FVector2f> & InOutOffsets)
```

[Разбор связанной реализации](symbols-0827.md#sym-826957)

Комментарий исходника

```
Reorder samples in a pendulum (forth and back) pattern to minimize perspective jumps between frames
and also start and end near the center of the lens.

@param InOutOffsets - Array of aperture offsets for in-place reordering.
```

<a id="sym-826978"></a>

## AccumulationDOFMath::GenerateHaltonJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 260 · prototype

```
FVector2f AccumulationDOFMath::GenerateHaltonJitter(int32 SampleIndex)
```

[Разбор связанной реализации](symbols-0827.md#sym-826958)

Комментарий исходника

```
Generate Halton 2D jitter using bases 2 and 3 for AA.

@param SampleIndex - Sample index (0-based)

@return 2D jitter in range [-0.5, 0.5]
```

<a id="sym-826979"></a>

## AccumulationDOFMath::GenerateSobolJitter

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 271 · prototype

```
FVector2f AccumulationDOFMath::GenerateSobolJitter(int32 SampleIndex,uint32 RotationSeed=0x12345678)
```

[Разбор связанной реализации](symbols-0827.md#sym-826959)

Комментарий исходника

```
Generate Sobol 2D jitter with Cranley-Patterson rotation for AA.
Uses a constant seed for temporal stability across frames.

@param SampleIndex  - Sample index (0-based)
@param RotationSeed - Seed for Cranley-Patterson rotation

@return 2D jitter in range [-0.5, 0.5]
```

<a id="sym-826980"></a>

## AccumulationDOFMath::MitchellNetravali1D

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 281 · prototype

```
float AccumulationDOFMath::MitchellNetravali1D(float Distance)
```

[Разбор связанной реализации](symbols-0827.md#sym-826960)

Комментарий исходника

```
Mitchell-Netravali 1D reconstruction filter
Support range: [-2, 2], returns 0 outside.

@param Distance - Distance from filter center in pixels

@return Filter weight
```

<a id="sym-826981"></a>

## AccumulationDOFMath::MitchellNetravali2D

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFMath.h, строка 290 · function

```
float AccumulationDOFMath::MitchellNetravali2D(const FVector2f & OffsetPixels)
```

AST · строки 290–293

```
292 Возвращает MitchellNetravali1D(OffsetPixels.X) * MitchellNetravali1D(OffsetPixels.Y)
```

<a id="sym-826982"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAccumulationDOFUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-826983"></a>

## AccumulationDOFUtils::ComputeBokehShape

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 21 · function

```
FBokehShapeParams AccumulationDOFUtils::ComputeBokehShape(float FStop,float MinFstop,int32 BladeCountRaw)
```

AST · строки 21–87

```
23 Объявляет — FBokehShapeParams Result;
25 Объявляет — const int32 ClampedBladeCount = FMath::Clamp(BladeCountRaw, 4, 16);
26 Записывает в Result.DiaphragmBladeCount значение ClampedBladeCount
28 Объявляет — constexpr float CircumscribedRadius = 1.0f;
29 Объявляет — constexpr float TargetedBokehArea = PI * CircumscribedRadius * CircumscribedRadius;
31 Если (FStop <= MinFstop)
34   Записывает в Result.BokehShape значение 0
35   Записывает в Result.DiaphragmBladeCount значение 0
36   Записывает в Result.CocRadiusToCircumscribedRadius значение 1.0f
37   Записывает в Result.CocRadiusToIncircleRadius значение 1.0f
38   Записывает в Result.DiaphragmRotationRad значение 0.0f
39   Записывает в Result.DiaphragmBladeRadius значение 0.0f
40   Записывает в Result.DiaphragmBladeCenterOffset значение 0.0f
42 Иначе
42   Если (MinFstop <= UE_KINDA_SMALL_NUMBER)
45     Записывает в Result.BokehShape значение 1
47     Объявляет — const float BladeCoverageAngle = PI / ClampedBladeCount;
48     Объявляет — const float TriangleArea = CircumscribedRadius * CircumscribedRadius * FMath::Cos(BladeCoverageAngle) * FMath::Sin(BladeCoverageAngle);
49     Объявляет — const float CircleRadius = FMath::Sqrt(ClampedBladeCount * TriangleArea / TargetedBokehArea);
51     Записывает в Result.CocRadiusToCircumscribedRadius значение CircumscribedRadius / CircleRadius
52     Записывает в Result.CocRadiusToIncircleRadius значение Result.CocRadiusToCircumscribedRadius * FMath::Cos(BladeCoverageAngle)
53     Записывает в Result.DiaphragmRotationRad значение 0.0f
54     Записывает в Result.DiaphragmBladeRadius значение 0.0f
55     Записывает в Result.DiaphragmBladeCenterOffset значение 0.0f
57   Иначе
60     Записывает в Result.BokehShape значение 2
62     Объявляет — const float BladeCoverageAngle = PI / ClampedBladeCount;
63     Объявляет — const float BladeRadius = CircumscribedRadius * FStop / MinFstop;
64     Объявляет — const float AsinArg = FMath::Clamp((CircumscribedRadius / BladeRadius) * FMath::Sin(BladeCoverageAngle), -1.0f, 1.0f);
65     Объявляет — const float BladeVisibleAngle = FMath::Asin(AsinArg);
66     Объявляет — const float BladeCircleOffset = BladeRadius * FMath::Cos(BladeVisibleAngle) - CircumscribedRadius * FMath::Cos(BladeCoverageAngle);
69     Объявляет — const float InscribedTriangleArea = CircumscribedRadius * CircumscribedRadius * FMath::Cos(BladeCoverageAngle) * FMath::Sin(BladeCoverageAngle);
70     Объявляет — const float BladeInscribedTriangleArea = BladeRadius * BladeRadius * FMath::Cos(BladeVisibleAngle) * FMath::Sin(BladeVisibleAngle);
71     Объявляет — const float AdditionalCircleArea = PI * BladeRadius * BladeRadius * (BladeVisibleAngle / PI) - BladeInscribedTriangleArea;
72     Объявляет — const float InscribedBokehArea = ClampedBladeCount * (InscribedTriangleArea + AdditionalCircleArea);
73     Объявляет — const float UpscaleFactor = FMath::Sqrt(TargetedBokehArea / InscribedBokehArea);
76     Объявляет — const float BladePivotCenterX = 0.5f * (BladeRadius - CircumscribedRadius);
77     Объявляет — const float BladePivotCenterY = FMath::Sqrt(BladeRadius * BladeRadius - BladePivotCenterX * BladePivotCenterX);
79     Записывает в Result.DiaphragmRotationRad значение FMath::Atan2(BladePivotCenterX, BladePivotCenterY)
80     Записывает в Result.DiaphragmBladeRadius значение UpscaleFactor * BladeRadius
81     Записывает в Result.DiaphragmBladeCenterOffset значение UpscaleFactor * BladeCircleOffset
82     Записывает в Result.CocRadiusToCircumscribedRadius значение UpscaleFactor * CircumscribedRadius
83     Записывает в Result.CocRadiusToIncircleRadius значение UpscaleFactor * (BladeRadius - BladeCircleOffset)
86 Возвращает Result
```

<a id="sym-826984"></a>

## AccumulationDOFUtils::ExtractCameraParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 93 · function

```
FCameraParams AccumulationDOFUtils::ExtractCameraParams(const UCineCameraComponent * CineCam)
```

AST · строки 93–167

```
95 Объявляет — FCameraParams Result;
97 Если (!CineCam)
99   Возвращает Result
103 Записывает в Result.FocalLengthMm значение CineCam->CurrentFocalLength
104 Записывает в Result.FocalLengthCm значение AccumulationDOFMath::MmToCm(Result.FocalLengthMm)
105 Записывает в Result.FStop значение CineCam->CurrentAperture
106 Записывает в Result.ApertureRadiusCm значение AccumulationDOFMath::GetApertureRadiusCm(Result.FocalLengthMm, Result.FStop)
109 Записывает в Result.SensorWidthMm значение CineCam->Filmback.SensorWidth
110 Записывает в Result.SensorHeightMm значение CineCam->Filmback.SensorHeight
111 Записывает в Result.SensorWidthCm значение AccumulationDOFMath::MmToCm(Result.SensorWidthMm)
112 Записывает в Result.SensorHeightCm значение AccumulationDOFMath::MmToCm(Result.SensorHeightMm)
115 Объявляет — FMinimalViewInfo CameraViewInfo;
116 Вызывает const_cast<UCineCameraComponent*>(CineCam)->GetCameraView(0.0f, CameraViewInfo)
117 Объявляет — const FPostProcessSettings& PP = CameraViewInfo.PostProcessSettings;
121 Записывает в Result.SqueezeFactor значение PP.bOverride_DepthOfFieldSqueezeFactor ? FMath::Max(PP.DepthOfFieldSqueezeFactor, UE_KINDA_SMALL_NUMBER) : 1.0f
126 Записывает в Result.FocusDistanceCm значение PP.bOverride_DepthOfFieldFocalDistance ? PP.DepthOfFieldFocalDistance : CineCam->CurrentFocusDistance
131 Записывает в Result.Petzval значение PP.bOverride_DepthOfFieldPetzvalBokeh ? PP.DepthOfFieldPetzvalBokeh : 0.0f
135 Записывает в Result.PetzvalFalloffPower значение PP.bOverride_DepthOfFieldPetzvalBokehFalloff ? FMath::Clamp(PP.DepthOfFieldPetzvalBokehFalloff, 0.0f, 100.0f) : 1.0f
139 Записывает в Result.PetzvalExclusionBoxExtents значение PP.bOverride_DepthOfFieldPetzvalExclusionBoxExtents ? PP.DepthOfFieldPetzvalExclusionBoxExtents : FVector2f::ZeroVector
143 Записывает в Result.PetzvalExclusionBoxRadius значение PP.bOverride_DepthOfFieldPetzvalExclusionBoxRadius ? PP.DepthOfFieldPetzvalExclusionBoxRadius : 0.0f
148 Записывает в Result.BarrelRadiusCm значение PP.bOverride_DepthOfFieldBarrelRadius ? PP.DepthOfFieldBarrelRadius : 0.0f
152 Записывает в Result.BarrelLengthCm значение PP.bOverride_DepthOfFieldBarrelLength ? PP.DepthOfFieldBarrelLength : 0.0f
157 Если (Result.BarrelLengthCm > UE_KINDA_SMALL_NUMBER)
159   Записывает в Result.BarrelRadiusCm значение FMath::Max(Result.BarrelRadiusCm, Result.ApertureRadiusCm + 0.5f)
163 Записывает в Result.BladeCountRaw значение PP.bOverride_DepthOfFieldBladeCount ? PP.DepthOfFieldBladeCount : 4
164 Записывает в Result.MinFstop значение PP.bOverride_DepthOfFieldMinFstop ? PP.DepthOfFieldMinFstop : 0.0f
166 Возвращает Result
```

<a id="sym-826985"></a>

## AccumulationDOFUtils::OverrideLUTSizeIfNeeded

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 173 · function

```
int32 AccumulationDOFUtils::OverrideLUTSizeIfNeeded(bool bShouldOverride)
```

AST · строки 173–197

```
175 Если (!bShouldOverride)
177   Возвращает 0
180 Объявляет — static IConsoleVariable* CVarLUTSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LUT.Size"));
182 Если (!CVarLUTSize)
184   Возвращает 0
187 Объявляет — const int32 CurrentLUTSize = CVarLUTSize->GetInt();
189 Если (CurrentLUTSize < 64)
191   Вызывает CVarLUTSize->Set(64, ECVF_SetByCode)
192   Вызывает UE_LOGF(LogAccumulationDOFUtils, Verbose, "Overriding r.LUT.Size from %d to 64 to reduce banding", CurrentLUTSize)
193   Возвращает CurrentLUTSize
196 Возвращает 0
```

<a id="sym-826986"></a>

## AccumulationDOFUtils::RestoreLUTSize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 199 · function

```
void AccumulationDOFUtils::RestoreLUTSize(int32 PreviousSize)
```

AST · строки 199–213

```
201 Если (PreviousSize <= 0)
203   Завершает вызов без значения
206 Объявляет — static IConsoleVariable* CVarLUTSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LUT.Size"));
208 Если (CVarLUTSize)
210   Вызывает CVarLUTSize->Set(PreviousSize, ECVF_SetByCode)
211   Вызывает UE_LOGF(LogAccumulationDOFUtils, Verbose, "Restored r.LUT.Size to %d", PreviousSize)
```

<a id="sym-826987"></a>

## AccumulationDOFUtils::ReleaseRenderingMemory

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.cpp, строка 215 · function

```
void AccumulationDOFUtils::ReleaseRenderingMemory()
```

AST · строки 215–224

```
217 Если (GEngine)
219   Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-826988"></a>

## AccumulationDOFUtils::ComputeBokehShape

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.h, строка 40 · prototype

```
FBokehShapeParams AccumulationDOFUtils::ComputeBokehShape(float FStop,float MinFstop,int32 BladeCountRaw)
```

[Разбор связанной реализации](symbols-0827.md#sym-826983)

Комментарий исходника

```
Compute bokeh shape parameters from f-stop and diaphragm settings.
Implements the same logic as DiaphragmDOF::FBokehModel::Compile.

@param FStop         - Current f-stop value
@param MinFstop      - Minimum f-stop before blades become visible
@param BladeCountRaw - Raw blade count (4-16, from PP settings)

@return FBokehShapeParams with computed values
```

<a id="sym-826989"></a>

## AccumulationDOFUtils::ExtractCameraParams

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.h, строка 88 · prototype

```
FCameraParams AccumulationDOFUtils::ExtractCameraParams(const UCineCameraComponent * CineCam)
```

[Разбор связанной реализации](symbols-0827.md#sym-826984)

Комментарий исходника

```
Extract camera parameters from CineCameraComponent.
Reads lens settings and merged PostProcessSettings.

@param CineCam - The CineCameraComponent to extract parameters from.

@return FCameraParams with all relevant values
```

<a id="sym-826990"></a>

## AccumulationDOFUtils::OverrideLUTSizeIfNeeded

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.h, строка 98 · prototype

```
int32 AccumulationDOFUtils::OverrideLUTSizeIfNeeded(bool bShouldOverride)
```

[Разбор связанной реализации](symbols-0827.md#sym-826985)

Комментарий исходника

```
Override engine color grading LUT size to 64 if currently smaller.
Returns the original value so it can be restored later.

@param bShouldOverride - Whether to apply the override

@return Original LUT size value (0 if no override was applied)
```

<a id="sym-826991"></a>

## AccumulationDOFUtils::RestoreLUTSize

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.h, строка 105 · prototype

```
void AccumulationDOFUtils::RestoreLUTSize(int32 PreviousSize)
```

[Разбор связанной реализации](symbols-0827.md#sym-826986)

Комментарий исходника

```
Restore the engine color grading LUT size to a previous value.

@param PreviousSize - The LUT size to restore (from OverrideLUTSizeIfNeeded)
```

<a id="sym-826992"></a>

## AccumulationDOFUtils::ReleaseRenderingMemory

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Private/Utils/AccumulationDOFUtils.h, строка 116 · prototype

```
void AccumulationDOFUtils::ReleaseRenderingMemory()
```

[Разбор связанной реализации](symbols-0827.md#sym-826987)

Комментарий исходника

```
Releases rendering memory to prevent accumulation during long render loops.
```

<a id="sym-826993"></a>

## FAccumulationDOFModule::StartupModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/AccumulationDOF.h, строка 12 · prototype

```
void FAccumulationDOFModule::StartupModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826671)

<a id="sym-826994"></a>

## FAccumulationDOFModule::ShutdownModule

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/AccumulationDOF.h, строка 13 · prototype

```
void FAccumulationDOFModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0827.md#sym-826673)

<a id="sym-826995"></a>

## UAccumulationDOFComponent::UAccumulationDOFComponent

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/AccumulationDOFComponent.h, строка 28 · function

```
UAccumulationDOFComponent::UAccumulationDOFComponent()
```

Выполняет присваивание bAutoActivate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bAutoActivate значение true
```

<a id="sym-826996"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/AccumulationDOFLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAccumulationDOF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-826997"></a>

## FMovieGraphAccumulationDOFEnableState::FMovieGraphAccumulationDOFEnableState

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 29 · prototype

```
UE_API FMovieGraphAccumulationDOFEnableState::FMovieGraphAccumulationDOFEnableState()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-826998"></a>

## UMovieGraphAccumulationDOFModifierNode::UMovieGraphAccumulationDOFModifierNode

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 49 · prototype

```
UE_API UMovieGraphAccumulationDOFModifierNode::UMovieGraphAccumulationDOFModifierNode()
```

[Разбор связанной реализации](symbols-0827.md#sym-826690)

<a id="sym-826999"></a>

## UMovieGraphAccumulationDOFModifierNode::GetNodeTitle

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 53 · prototype

```
UE_API FText UMovieGraphAccumulationDOFModifierNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0827.md#sym-826691)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-827000"></a>

## UMovieGraphAccumulationDOFModifierNode::GetMenuCategory

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/Public/MovieGraphAccumulationDOFModifierNode.h, строка 54 · prototype

```
UE_API FText UMovieGraphAccumulationDOFModifierNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0827.md#sym-826692)

