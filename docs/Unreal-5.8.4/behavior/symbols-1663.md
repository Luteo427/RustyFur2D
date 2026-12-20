# Записи 1662001–1663000

[По модулям](README.md) · [Предыдущий том](symbols-1662.md) · [Следующий том](symbols-1664.md)

<a id="sym-1662001"></a>

## boost::graph::distributed::named_graph::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 259 · function

```
const process_group_type & boost::graph::distributed::named_graph::process_group() const
```

Границы Ctags · строки 259–259

```
259 Возвращает process_group_
```

<a id="sym-1662002"></a>

## boost::graph::distributed::named_graph::named_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 262 · function

```
distribution_type & boost::graph::distributed::named_graph::named_distribution()
```

Границы Ctags · строки 262–262

```
262 Возвращает distribution_
```

<a id="sym-1662003"></a>

## boost::graph::distributed::named_graph::named_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 263 · function

```
const distribution_type & boost::graph::distributed::named_graph::named_distribution() const
```

Границы Ctags · строки 263–263

```
263 Возвращает distribution_
```

<a id="sym-1662004"></a>

## boost::graph::distributed::named_graph::added_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 267 · function

```
void boost::graph::distributed::named_graph::added_vertex(Vertex)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1662005"></a>

## boost::graph::distributed::named_graph::removing_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 272 · function

```
void boost::graph::distributed::named_graph::removing_vertex(Vertex,VertexIterStability)
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1662006"></a>

## boost::graph::distributed::named_graph::clearing_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 275 · function

```
void boost::graph::distributed::named_graph::clearing_graph()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1662007"></a>

## boost::graph::distributed::named_graph::owner_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 280 · prototype

```
process_id_type boost::graph::distributed::named_graph::owner_by_property(const vertex_property_type &)
```

Комментарий исходника

```
Retrieve the owner of a given vertex based on the properties
associated with that vertex. This operation just returns the
number of the local processor, adding all vertices locally.
```

<a id="sym-1662008"></a>

## boost::graph::distributed::named_graph::handle_add_vertex_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 284 · prototype

```
void boost::graph::distributed::named_graph::handle_add_vertex_name(int source,int tag,const vertex_name_type & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662009"></a>

## boost::graph::distributed::named_graph::handle_add_vertex_name_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 288 · prototype

```
vertex_descriptor boost::graph::distributed::named_graph::handle_add_vertex_name_with_reply(int source,int tag,const vertex_name_type & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662010"></a>

## boost::graph::distributed::named_graph::handle_find_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 293 · prototype

```
boost::parallel::detail::untracked_pair<vertex_descriptor,bool> boost::graph::distributed::named_graph::handle_find_vertex(int source,int tag,const vertex_name_type & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662011"></a>

## boost::graph::distributed::named_graph::handle_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 297 · prototype

```
void boost::graph::distributed::named_graph::handle_add_edge(int source,int tag,const boost::parallel::detail::untracked_pair<U,V> & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662012"></a>

## boost::graph::distributed::named_graph::handle_add_edge_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 302 · prototype

```
boost::parallel::detail::untracked_pair<edge_descriptor,bool> boost::graph::distributed::named_graph::handle_add_edge_with_reply(int source,int tag,const boost::parallel::detail::untracked_pair<U,V> & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662013"></a>

## boost::graph::distributed::named_graph::handle_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 307 · prototype

```
void boost::graph::distributed::named_graph::handle_add_edge_with_property(int source,int tag,const pair_with_property<U,V,edge_property_type> & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662014"></a>

## boost::graph::distributed::named_graph::handle_add_edge_with_reply_and_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 314 · prototype

```
boost::parallel::detail::untracked_pair<edge_descriptor,bool> boost::graph::distributed::named_graph::handle_add_edge_with_reply_and_property(int source,int tag,const pair_with_property<U,V,edge_property_type> & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662015"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::lazy_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 342 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::lazy_add_vertex(named_graph & self,const vertex_name_type & name)
```

AST · строки 342–343

```
343 Инициализирует — : self(self), name(name), committed(false)
343 Пустое тело функции.
```

<a id="sym-1662016"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::lazy_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 347 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::lazy_add_vertex(const lazy_add_vertex & other)
```

AST · строки 347–351

```
348 Инициализирует — : self(other.self), name(other.name), committed(other.committed)
350 Записывает в other.committed значение true
```

<a id="sym-1662017"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::~lazy_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 354 · prototype

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::~lazy_add_vertex()
```

[Разбор связанной реализации](symbols-1663.md#sym-1662020)

Комментарий исходника

```
If the vertex has not been added yet, add it
```

<a id="sym-1662018"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::operator vertex_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 359 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::operator vertex_descriptor() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 359–359

```
359 Возвращает commit()
```

<a id="sym-1662019"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 364 · prototype

```
vertex_descriptor boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::commit() const
```

[Разбор связанной реализации](symbols-1663.md#sym-1662021)

Комментарий исходника

```
Add the vertex and return its descriptor. This can only be
called once, and only when this object is responsible for
creating the vertex.
```

<a id="sym-1662020"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::~lazy_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 373 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::~lazy_add_vertex()
```

Границы Ctags · строки 373–392

```
375 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
380 Если (committed || boost::core::uncaught_exceptions() > 0)
381   Завершает вызов без значения
383 Записывает в committed значение true
385 Объявляет — process_id_type owner = self.named_distribution()(name);
386 Если (owner == process_id(self.process_group()))
388   Вызывает add_vertex(self.derived().base().vertex_constructor(name), self.derived())
389 Иначе
391   Вызывает send(self.process_group(), owner, msg_add_vertex_name, name)
```

<a id="sym-1662021"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 396 · function

```
BGL_NAMED_GRAPH::vertex_descriptor boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_vertex::commit() const
```

Границы Ctags · строки 396–414

```
398 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
399 Вызывает BOOST_ASSERT (!committed)
400 Записывает в committed значение true
402 Объявляет — process_id_type owner = self.named_distribution()(name);
403 Если (owner == process_id(self.process_group()))
405   Возвращает add_vertex(self.derived().base().vertex_constructor(name), self.derived())
407 Иначе
409   Объявляет — vertex_descriptor result;
410   Вызывает send_oob_with_reply(self.process_group(), owner, msg_add_vertex_name_with_reply, name, result)
412   Возвращает result
```

<a id="sym-1662022"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 429 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge(BGL_NAMED_GRAPH & self,const vertex_name_type & u_name,const vertex_name_type & v_name)
```

AST · строки 429–432

```
432 Инициализирует — : self(self), u(u_name), v(v_name), committed(false)
432 Пустое тело функции.
```

<a id="sym-1662023"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 435 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge(BGL_NAMED_GRAPH & self,vertex_descriptor u,const vertex_name_type & v_name)
```

AST · строки 435–438

```
438 Инициализирует — : self(self), u(u), v(v_name), committed(false)
438 Пустое тело функции.
```

<a id="sym-1662024"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 441 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge(BGL_NAMED_GRAPH & self,const vertex_name_type & u_name,vertex_descriptor v)
```

AST · строки 441–444

```
444 Инициализирует — : self(self), u(u_name), v(v), committed(false)
444 Пустое тело функции.
```

<a id="sym-1662025"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 447 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge(BGL_NAMED_GRAPH & self,vertex_descriptor u,vertex_descriptor v)
```

AST · строки 447–450

```
450 Инициализирует — : self(self), u(u), v(v), committed(false)
450 Пустое тело функции.
```

<a id="sym-1662026"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 454 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::lazy_add_edge(const lazy_add_edge & other)
```

AST · строки 454–458

```
455 Инициализирует — : self(other.self), u(other.u), v(other.v), committed(other.committed)
457 Записывает в other.committed значение true
```

<a id="sym-1662027"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::~lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 462 · prototype

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::~lazy_add_edge()
```

[Разбор связанной реализации](symbols-1663.md#sym-1662031)

Комментарий исходника

```
If the edge has not yet been added, add the edge but don't wait
for a reply.
```

<a id="sym-1662028"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::operator std::pair<edge_descriptor,bool>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 465 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::operator std::pair<edge_descriptor,bool>() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 465–465

```
465 Возвращает commit()
```

<a id="sym-1662029"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 469 · prototype

```
std::pair<edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::commit() const
```

Комментарий исходника

```
Add the edge. This operation will block if a remote edge is
being added.
```

<a id="sym-1662030"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 479 · prototype

```
void boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::operator =(lazy_add_edge &)
```

Комментарий исходника

```
No copy-assignment semantics
```

<a id="sym-1662031"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::~lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 483 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::~lazy_add_edge()
```

Границы Ctags · строки 483–525

```
485 Объявляет — using boost::parallel::detail::make_untracked_pair;
490 Если (committed || boost::core::uncaught_exceptions() > 0)
491   Завершает вызов без значения
493 Записывает в committed значение true
495 Если (vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
501   Если (vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
502     Вызывает send(self.process_group(), self.distribution_(*v_name), BGL_NAMED_GRAPH::msg_add_edge_name_name, make_untracked_pair(*u_name, *v_name))
505   Иначе
506     Вызывает send(self.process_group(), self.distribution_(*v_name), BGL_NAMED_GRAPH::msg_add_edge_vertex_name, make_untracked_pair(boost::get<vertex_descriptor>(u), *v_name))
509 Иначе
510   Если (vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
514     Вызывает send(self.process_group(), self.distribution_(*u_name), BGL_NAMED_GRAPH::msg_add_edge_name_vertex, make_untracked_pair(*u_name, boost::get<vertex_descriptor>(v)))
517   Иначе
521     Вызывает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), self.derived())
```

<a id="sym-1662032"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 529 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge::commit() const
```

Границы Ctags · строки 529–598

```
531 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
532 Объявляет — using boost::parallel::detail::make_untracked_pair;
534 Вызывает BOOST_ASSERT(!committed)
535 Записывает в committed значение true
539 Объявляет — boost::parallel::detail::untracked_pair<edge_descriptor, bool> result;
542 Объявляет — process_id_type u_owner;
544 Объявляет — process_id_type rank = process_id(self.process_group());
545 Если (const vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
548   Записывает в u_owner значение self.named_distribution()(*u_name)
553   Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
554     Вызывает send_oob_with_reply(self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_name_name_with_reply, make_untracked_pair(*u_name, *v_name), result)
557   Иначе
558     Вызывает send_oob_with_reply(self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_name_vertex_with_reply, make_untracked_pair(*u_name, boost::get<vertex_descriptor>(v)), result)
563 Иначе
566   Записывает в u_owner значение get(vertex_owner, self.derived(), boost::get<vertex_descriptor>(u))
569   Если (u_owner == rank)
571     Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
572       Записывает в v значение add_vertex(*v_name, self.derived())
575     Возвращает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), self.derived())
578   Иначе
582     Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
583       Вызывает send_oob_with_reply (self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_vertex_name_with_reply, make_untracked_pair(boost::get<vertex_descriptor>(u), *v_name), result)
588     Иначе
589       Возвращает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), self.derived())
597 Возвращает result
```

<a id="sym-1662033"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 616 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property(BGL_NAMED_GRAPH & self,const vertex_name_type & u_name,const vertex_name_type & v_name,const edge_property_type & property)
```

AST · строки 616–622

```
620 Инициализирует — : self(self), u(u_name), v(v_name), property(property), committed(false)
621 Пустое тело функции.
```

<a id="sym-1662034"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 625 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property(BGL_NAMED_GRAPH & self,vertex_descriptor u,const vertex_name_type & v_name,const edge_property_type & property)
```

AST · строки 625–629

```
629 Инициализирует — : self(self), u(u), v(v_name), property(property), committed(false)
629 Пустое тело функции.
```

<a id="sym-1662035"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 632 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property(BGL_NAMED_GRAPH & self,const vertex_name_type & u_name,vertex_descriptor v,const edge_property_type & property)
```

AST · строки 632–636

```
636 Инициализирует — : self(self), u(u_name), v(v), property(property), committed(false)
636 Пустое тело функции.
```

<a id="sym-1662036"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 639 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property(BGL_NAMED_GRAPH & self,vertex_descriptor u,vertex_descriptor v,const edge_property_type & property)
```

AST · строки 639–643

```
643 Инициализирует — : self(self), u(u), v(v), property(property), committed(false)
643 Пустое тело функции.
```

<a id="sym-1662037"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 648 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::lazy_add_edge_with_property(const lazy_add_edge_with_property & other)
```

AST · строки 648–653

```
649 Инициализирует — : self(other.self), u(other.u), v(other.v), property(other.property), committed(other.committed)
652 Записывает в other.committed значение true
```

<a id="sym-1662038"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::~lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 657 · prototype

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::~lazy_add_edge_with_property()
```

[Разбор связанной реализации](symbols-1663.md#sym-1662042)

Комментарий исходника

```
If the edge has not yet been added, add the edge but don't wait
for a reply.
```

<a id="sym-1662039"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::operator std::pair<edge_descriptor,bool>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 660 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::operator std::pair<edge_descriptor,bool>() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 660–660

```
660 Возвращает commit()
```

<a id="sym-1662040"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 664 · prototype

```
std::pair<edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::commit() const
```

Комментарий исходника

```
Add the edge. This operation will block if a remote edge is
being added.
```

<a id="sym-1662041"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 675 · prototype

```
void boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::operator =(lazy_add_edge_with_property &)
```

Комментарий исходника

```
No copy-assignment semantics
```

<a id="sym-1662042"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::~lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 679 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::~lazy_add_edge_with_property()
```

Границы Ctags · строки 679–724

```
681 Объявляет — using boost::detail::parallel::make_pair_with_property;
686 Если (committed || boost::core::uncaught_exceptions() > 0)
687   Завершает вызов без значения
689 Записывает в committed значение true
691 Если (vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
697   Если (vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
698     Вызывает send(self.process_group(), self.distribution_(*v_name), BGL_NAMED_GRAPH::msg_add_edge_name_name_with_property, make_pair_with_property(*u_name, *v_name, property))
701   Иначе
702     Вызывает send(self.process_group(), self.distribution_(*v_name), BGL_NAMED_GRAPH::msg_add_edge_vertex_name_with_property, make_pair_with_property(boost::get<vertex_descriptor>(u), *v_name, property))
706 Иначе
707   Если (vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
711     Вызывает send(self.process_group(), self.distribution_(*u_name), BGL_NAMED_GRAPH::msg_add_edge_name_vertex_with_property, make_pair_with_property(*u_name, boost::get<vertex_descriptor>(v), property))
715   Иначе
719     Вызывает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), property, self.derived())
```

<a id="sym-1662043"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 728 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::lazy_add_edge_with_property::commit() const
```

Границы Ctags · строки 728–803

```
730 Объявляет — using boost::detail::parallel::make_pair_with_property;
731 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
732 Вызывает BOOST_ASSERT(!committed)
733 Записывает в committed значение true
737 Объявляет — boost::parallel::detail::untracked_pair<edge_descriptor, bool> result;
740 Объявляет — process_id_type u_owner;
742 Объявляет — process_id_type rank = process_id(self.process_group());
743 Если (const vertex_name_type* u_name = boost::get<vertex_name_type>(&u))
746   Записывает в u_owner значение self.named_distribution()(*u_name)
751   Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
752     Вызывает send_oob_with_reply (self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_name_name_with_reply_and_property, make_pair_with_property(*u_name, *v_name, property), result)
757   Иначе
758     Вызывает send_oob_with_reply (self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_name_vertex_with_reply_and_property, make_pair_with_property(*u_name, boost::get<vertex_descriptor>(v), property), result)
765 Иначе
768   Записывает в u_owner значение get(vertex_owner, self.derived(), boost::get<vertex_descriptor>(u))
771   Если (u_owner == rank)
773     Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
774       Записывает в v значение add_vertex(*v_name, self.derived())
777     Возвращает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), property, self.derived())
781   Иначе
785     Если (const vertex_name_type* v_name = boost::get<vertex_name_type>(&v))
786       Вызывает send_oob_with_reply (self.process_group(), u_owner, BGL_NAMED_GRAPH::msg_add_edge_vertex_name_with_reply_and_property, make_pair_with_property(boost::get<vertex_descriptor>(u), *v_name, property), result)
792     Иначе
793       Возвращает add_edge(boost::get<vertex_descriptor>(u), boost::get<vertex_descriptor>(v), property, self.derived())
802 Возвращает result
```

<a id="sym-1662044"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 807 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::named_graph(const process_group_type & pg)
```

AST · строки 807–812

```
808 Инициализирует — : process_group_(pg, boost::parallel::attach_distributed_object()), distribution_(pg)
811 Вызывает setup_triggers()
```

<a id="sym-1662045"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 817 · function

```
boost::graph::distributed::BGL_NAMED_GRAPH::named_graph(const process_group_type & pg,const base_distribution_type & distribution)
```

AST · строки 817–823

```
819 Инициализирует — : process_group_(pg, boost::parallel::attach_distributed_object()), distribution_(pg, distribution)
822 Вызывает setup_triggers()
```

<a id="sym-1662046"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 827 · function

```
void boost::graph::distributed::BGL_NAMED_GRAPH::setup_triggers()
```

AST · строки 827–879

```
829 Объявляет — using boost::graph::parallel::simple_trigger;
831 Вызывает simple_trigger(process_group_, msg_add_vertex_name, this, &named_graph::handle_add_vertex_name)
833 Вызывает simple_trigger(process_group_, msg_add_vertex_name_with_reply, this, &named_graph::handle_add_vertex_name_with_reply)
835 Вызывает simple_trigger(process_group_, msg_find_vertex, this, &named_graph::handle_find_vertex)
837 Вызывает simple_trigger(process_group_, msg_add_edge_name_name, this, &named_graph::template handle_add_edge<vertex_name_type, vertex_name_type>)
840 Вызывает simple_trigger(process_group_, msg_add_edge_name_name_with_reply, this, &named_graph::template handle_add_edge_with_reply <vertex_name_type, vertex_name_type>)
843 Вызывает simple_trigger(process_group_, msg_add_edge_name_vertex, this, &named_graph::template handle_add_edge<vertex_name_type, vertex_descriptor>)
846 Вызывает simple_trigger(process_group_, msg_add_edge_name_vertex_with_reply, this, &named_graph::template handle_add_edge_with_reply <vertex_name_type, vertex_descriptor>)
849 Вызывает simple_trigger(process_group_, msg_add_edge_vertex_name, this, &named_graph::template handle_add_edge<vertex_descriptor, vertex_name_type>)
852 Вызывает simple_trigger(process_group_, msg_add_edge_vertex_name_with_reply, this, &named_graph::template handle_add_edge_with_reply <vertex_descriptor, vertex_name_type>)
855 Вызывает simple_trigger(process_group_, msg_add_edge_name_name_with_property, this, &named_graph:: template handle_add_edge_with_property<vertex_name_type, vertex_name_type>)
859 Вызывает simple_trigger(process_group_, msg_add_edge_name_name_with_reply_and_property, this, &named_graph::template handle_add_edge_with_reply_and_property <vertex_name_type, vertex_name_type>)
863 Вызывает simple_trigger(process_group_, msg_add_edge_name_vertex_with_property, this, &named_graph:: template handle_add_edge_with_property<vertex_name_type, vertex_descriptor>)
867 Вызывает simple_trigger(process_group_, msg_add_edge_name_vertex_with_reply_and_property, this, &named_graph::template handle_add_edge_with_reply_and_property <vertex_name_type, vertex_descriptor>)
871 Вызывает simple_trigger(process_group_, msg_add_edge_vertex_name_with_property, this, &named_graph:: template handle_add_edge_with_property<vertex_descriptor, vertex_name_type>)
875 Вызывает simple_trigger(process_group_, msg_add_edge_vertex_name_with_reply_and_property, this, &named_graph::template handle_add_edge_with_reply_and_property <vertex_descriptor, vertex_name_type>)
```

<a id="sym-1662047"></a>

## boost::graph::distributed::find_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 884 · function

```
optional<Vertex> boost::graph::distributed::find_vertex(typename BGL_NAMED_GRAPH::vertex_name_type const & name,const BGL_NAMED_GRAPH & g)
```

AST · строки 884–913

```
887 Операция — typedef typename Graph::local_vertex_descriptor local_vertex_descriptor;
888 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
891 Объявляет — typename BGL_NAMED_GRAPH::process_id_type owner = g.named_distribution()(name);
894 Если (owner == process_id(g.process_group()))
896   Объявляет — optional<local_vertex_descriptor> result = find_vertex(name, g.derived().base());
898   Если (result)
899     Возвращает Vertex(owner, *result)
900   Иначе
901     Возвращает optional<Vertex>()
903 Иначе
905   Объявляет — boost::parallel::detail::untracked_pair<vertex_descriptor, bool> result;
906   Вызывает send_oob_with_reply(g.process_group(), owner, BGL_NAMED_GRAPH::msg_find_vertex, name, result)
908   Если (result.second)
909     Возвращает result.first
910   Иначе
911     Возвращает optional<Vertex>()
```

<a id="sym-1662048"></a>

## boost::graph::distributed::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 925 · function

```
Graph::named_graph_type::lazy_add_vertex boost::graph::distributed::add_vertex(typename Graph::vertex_name_type const & name,Graph & g,typename disable_if<not_is_named_graph<typename Graph::vertex_property_type>,void * >::type=0)
```

AST с фрагментами · строки 925–932

```
931 Возвращает typename Graph::named_graph_type::lazy_add_vertex(g, name)
```

<a id="sym-1662049"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 937 · function

```
BGL_NAMED_GRAPH::lazy_add_edge boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,BGL_NAMED_GRAPH & g)
```

AST · строки 937–958

```
941 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge lazy_add_edge;
942 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
944 Объявляет — process_id_type rank = process_id(g.process_group());
945 Объявляет — process_id_type u_owner = g.named_distribution()(u_name);
946 Объявляет — process_id_type v_owner = g.named_distribution()(v_name);
950 Если (u_owner == rank && v_owner == rank)
951   Возвращает lazy_add_edge(g, add_vertex(u_name, g), add_vertex(v_name, g))
952 Иначе
952   Если (u_owner == rank && v_owner != rank)
953     Возвращает lazy_add_edge(g, add_vertex(u_name, g), v_name)
954   Иначе
954     Если (u_owner != rank && v_owner == rank)
955       Возвращает lazy_add_edge(g, u_name, add_vertex(v_name, g))
956     Иначе
957       Возвращает lazy_add_edge(g, u_name, v_name)
```

<a id="sym-1662050"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 962 · function

```
BGL_NAMED_GRAPH::lazy_add_edge boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_descriptor const & v,BGL_NAMED_GRAPH & g)
```

AST · строки 962–973

```
968 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge lazy_add_edge;
969 Если (g.named_distribution()(u_name) == process_id(g.process_group()))
970   Возвращает lazy_add_edge(g, add_vertex(u_name, g), v)
971 Иначе
972   Возвращает lazy_add_edge(g, u_name, v)
```

<a id="sym-1662051"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 977 · function

```
BGL_NAMED_GRAPH::lazy_add_edge boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_descriptor const & u,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,BGL_NAMED_GRAPH & g)
```

AST · строки 977–988

```
983 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge lazy_add_edge;
984 Если (g.named_distribution()(v_name) == process_id(g.process_group()))
985   Возвращает lazy_add_edge(g, u, add_vertex(v_name, g))
986 Иначе
987   Возвращает lazy_add_edge(g, u, v_name)
```

<a id="sym-1662052"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 993 · function

```
BGL_NAMED_GRAPH::lazy_add_edge_with_property boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,typename Graph::edge_property_type const & property,BGL_NAMED_GRAPH & g)
```

AST · строки 993–1016

```
998 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge_with_property lazy_add_edge;
999 Операция — typedef typename BGL_NAMED_GRAPH::process_id_type process_id_type;
1001 Объявляет — process_id_type rank = process_id(g.process_group());
1002 Объявляет — process_id_type u_owner = g.named_distribution()(u_name);
1003 Объявляет — process_id_type v_owner = g.named_distribution()(v_name);
1007 Если (u_owner == rank && v_owner == rank)
1008   Возвращает lazy_add_edge(g, add_vertex(u_name, g), add_vertex(v_name, g), property)
1010 Иначе
1010   Если (u_owner == rank && v_owner != rank)
1011     Возвращает lazy_add_edge(g, add_vertex(u_name, g), v_name, property)
1012   Иначе
1012     Если (u_owner != rank && v_owner == rank)
1013       Возвращает lazy_add_edge(g, u_name, add_vertex(v_name, g), property)
1014     Иначе
1015       Возвращает lazy_add_edge(g, u_name, v_name, property)
```

<a id="sym-1662053"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1020 · function

```
BGL_NAMED_GRAPH::lazy_add_edge_with_property boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_descriptor const & v,typename Graph::edge_property_type const & property,BGL_NAMED_GRAPH & g)
```

AST · строки 1020–1032

```
1027 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge_with_property lazy_add_edge;
1028 Если (g.named_distribution()(u_name) == process_id(g.process_group()))
1029   Возвращает lazy_add_edge(g, add_vertex(u_name, g), v, property)
1030 Иначе
1031   Возвращает lazy_add_edge(g, u_name, v, property)
```

<a id="sym-1662054"></a>

## boost::graph::distributed::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1036 · function

```
BGL_NAMED_GRAPH::lazy_add_edge_with_property boost::graph::distributed::add_edge(typename BGL_NAMED_GRAPH::vertex_descriptor const & u,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,typename Graph::edge_property_type const & property,BGL_NAMED_GRAPH & g)
```

AST · строки 1036–1048

```
1043 Операция — typedef typename BGL_NAMED_GRAPH::lazy_add_edge_with_property lazy_add_edge;
1044 Если (g.named_distribution()(v_name) == process_id(g.process_group()))
1045   Возвращает lazy_add_edge(g, u, add_vertex(v_name, g), property)
1046 Иначе
1047   Возвращает lazy_add_edge(g, u, v_name, property)
```

<a id="sym-1662055"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::owner_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1052 · function

```
BGL_NAMED_GRAPH::process_id_type boost::graph::distributed::BGL_NAMED_GRAPH::owner_by_property(const vertex_property_type & property)
```

AST · строки 1052–1055

```
1054 Возвращает distribution_(derived().base().extract_name(property))
```

<a id="sym-1662056"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_vertex_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1065 · function

```
void boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_vertex_name(int,int,const vertex_name_type & msg,trigger_receive_context)
```

AST · строки 1065–1069

```
1068 Вызывает add_vertex(msg, derived())
```

<a id="sym-1662057"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_vertex_name_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1074 · function

```
BGL_NAMED_GRAPH::vertex_descriptor boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_vertex_name_with_reply(int source,int,const vertex_name_type & msg,trigger_receive_context)
```

AST · строки 1074–1079

```
1078 Возвращает add_vertex(msg, derived())
```

<a id="sym-1662058"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_find_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1084 · function

```
boost::parallel::detail::untracked_pair<typename BGL_NAMED_GRAPH::vertex_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::handle_find_vertex(int source,int,const vertex_name_type & msg,trigger_receive_context)
```

AST · строки 1084–1094

```
1087 Объявляет — using boost::parallel::detail::make_untracked_pair;
1089 Объявляет — optional<vertex_descriptor> v = find_vertex(msg, derived());
1090 Если (v)
1091   Возвращает make_untracked_pair(*v, true)
1092 Иначе
1093   Возвращает make_untracked_pair(graph_traits<Graph>::null_vertex(), false)
```

<a id="sym-1662059"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1100 · function

```
void boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge(int source,int,const boost::parallel::detail::untracked_pair<U,V> & msg,trigger_receive_context)
```

AST · строки 1100–1104

```
1103 Вызывает add_edge(msg.first, msg.second, derived())
```

<a id="sym-1662060"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1110 · function

```
boost::parallel::detail::untracked_pair<typename BGL_NAMED_GRAPH::edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_reply(int source,int,const boost::parallel::detail::untracked_pair<U,V> & msg,trigger_receive_context)
```

AST · строки 1110–1116

```
1113 Объявляет — std::pair<typename BGL_NAMED_GRAPH::edge_descriptor, bool> p = add_edge(msg.first, msg.second, derived());
1115 Возвращает p
```

<a id="sym-1662061"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1122 · function

```
void boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_property(int source,int tag,const pair_with_property<U,V,edge_property_type> & msg,trigger_receive_context)
```

AST · строки 1122–1128

```
1127 Вызывает add_edge(msg.first, msg.second, msg.get_property(), derived())
```

<a id="sym-1662062"></a>

## boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_reply_and_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1134 · function

```
boost::parallel::detail::untracked_pair<typename BGL_NAMED_GRAPH::edge_descriptor,bool> boost::graph::distributed::BGL_NAMED_GRAPH::handle_add_edge_with_reply_and_property(int source,int tag,const pair_with_property<U,V,edge_property_type> & msg,trigger_receive_context)
```

AST · строки 1134–1142

```
1139 Объявляет — std:: pair<typename BGL_NAMED_GRAPH::edge_descriptor, bool> p = add_edge(msg.first, msg.second, msg.get_property(), derived());
1141 Возвращает p
```

<a id="sym-1662063"></a>

## boost::graph::distributed::maybe_named_graph::maybe_named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1171 · function

```
boost::graph::distributed::maybe_named_graph::maybe_named_graph(const process_group_type & pg)
```

AST · строки 1171–1171

```
1171 Инициализирует — : inherited(pg)
1171 Пустое тело функции.
```

<a id="sym-1662064"></a>

## boost::graph::distributed::maybe_named_graph::maybe_named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1173 · function

```
boost::graph::distributed::maybe_named_graph::maybe_named_graph(const process_group_type & pg,const base_distribution_type & distribution)
```

AST · строки 1173–1175

```
1175 Инициализирует — : inherited(pg, distribution)
1175 Пустое тело функции.
```

<a id="sym-1662065"></a>

## boost::graph::distributed::maybe_named_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1177 · function

```
distribution_type & boost::graph::distributed::maybe_named_graph::distribution()
```

Границы Ctags · строки 1177–1177

```
1177 Возвращает this->distribution_
```

<a id="sym-1662066"></a>

## boost::graph::distributed::maybe_named_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1178 · function

```
const distribution_type & boost::graph::distributed::maybe_named_graph::distribution() const
```

Границы Ctags · строки 1178–1178

```
1178 Возвращает this->distribution_
```

<a id="sym-1662067"></a>

## boost::graph::distributed::maybe_named_graph::maybe_named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1201 · function

```
boost::graph::distributed::maybe_named_graph::maybe_named_graph(const process_group_type &)
```

AST · строки 1201–1201

```
1201 Пустое тело функции.
```

<a id="sym-1662068"></a>

## boost::graph::distributed::maybe_named_graph::maybe_named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1203 · function

```
boost::graph::distributed::maybe_named_graph::maybe_named_graph(const process_group_type & pg,const base_distribution_type & distribution)
```

AST · строки 1203–1205

```
1205 Инициализирует — : distribution_(pg, distribution)
1205 Пустое тело функции.
```

<a id="sym-1662069"></a>

## boost::graph::distributed::maybe_named_graph::added_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1209 · function

```
void boost::graph::distributed::maybe_named_graph::added_vertex(Vertex)
```

AST · строки 1209–1209

```
1209 Пустое тело функции.
```

<a id="sym-1662070"></a>

## boost::graph::distributed::maybe_named_graph::removing_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1214 · function

```
void boost::graph::distributed::maybe_named_graph::removing_vertex(Vertex,VertexIterStability)
```

AST · строки 1214–1214

```
1214 Пустое тело функции.
```

<a id="sym-1662071"></a>

## boost::graph::distributed::maybe_named_graph::clearing_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1217 · function

```
void boost::graph::distributed::maybe_named_graph::clearing_graph()
```

AST · строки 1217–1217

```
1217 Пустое тело функции.
```

<a id="sym-1662072"></a>

## boost::graph::distributed::maybe_named_graph::owner_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1222 · function

```
process_id_type boost::graph::distributed::maybe_named_graph::owner_by_property(const vertex_property_type &)
```

Возвращает результат process_id с аргументами pg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1222–1225

```
1224 Возвращает process_id(pg)
```

<a id="sym-1662073"></a>

## boost::graph::distributed::maybe_named_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1227 · function

```
distribution_type & boost::graph::distributed::maybe_named_graph::distribution()
```

Границы Ctags · строки 1227–1227

```
1227 Возвращает distribution_
```

<a id="sym-1662074"></a>

## boost::graph::distributed::maybe_named_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 1228 · function

```
const distribution_type & boost::graph::distributed::maybe_named_graph::distribution() const
```

Границы Ctags · строки 1228–1228

```
1228 Возвращает distribution_
```

<a id="sym-1662075"></a>

## boost::one_bit_color_map::one_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 40 · function

```
boost::one_bit_color_map::one_bit_color_map(std::size_t inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 40–43

```
42 Инициализирует — : inherited(index.process_group(), index.global(), local_map(inital_size, index.base()))
43 Пустое тело функции.
```

<a id="sym-1662076"></a>

## boost::one_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 45 · function

```
inherited & boost::one_bit_color_map::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–45

```
45 Возвращает *this
```

<a id="sym-1662077"></a>

## boost::one_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 46 · function

```
const inherited & boost::one_bit_color_map::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 46–46

```
46 Возвращает *this
```

<a id="sym-1662078"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 51 · function

```
one_bit_color_type boost::get(one_bit_color_map<local_property_map<ProcessGroup,GlobalMap,StorageMap>> const & pm,typename property_traits<GlobalMap>::key_type key)
```

AST · строки 51–56

```
55 Возвращает get(pm.base(), key)
```

<a id="sym-1662079"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 60 · function

```
void boost::put(one_bit_color_map<local_property_map<ProcessGroup,GlobalMap,StorageMap>> const & pm,typename property_traits<GlobalMap>::key_type key,one_bit_color_type value)
```

AST · строки 60–66

```
65 Вызывает put(pm.base(), key, value)
```

<a id="sym-1662080"></a>

## boost::one_bit_color_map::one_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 84 · function

```
boost::one_bit_color_map::one_bit_color_map(std::size_t inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 84–87

```
86 Инициализирует — : inherited(index.process_group(), index.global(), local_map(inital_size, index.base()))
87 Пустое тело функции.
```

<a id="sym-1662081"></a>

## boost::one_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 89 · function

```
inherited & boost::one_bit_color_map::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 89–89

```
89 Возвращает *this
```

<a id="sym-1662082"></a>

## boost::one_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 90 · function

```
const inherited & boost::one_bit_color_map::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 90–90

```
90 Возвращает *this
```

<a id="sym-1662083"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 95 · function

```
one_bit_color_type boost::get(one_bit_color_map<parallel::distributed_property_map<ProcessGroup,GlobalMap,one_bit_color_map<StorageMap>>> const & pm,typename property_traits<GlobalMap>::key_type key)
```

Границы Ctags · строки 95–101

```
100 Возвращает get(pm.base(), key)
```

<a id="sym-1662084"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/one_bit_color_map.hpp, строка 105 · function

```
void boost::put(one_bit_color_map<parallel::distributed_property_map<ProcessGroup,GlobalMap,one_bit_color_map<StorageMap>>> const & pm,typename property_traits<GlobalMap>::key_type key,one_bit_color_type value)
```

Границы Ctags · строки 105–112

```
111 Вызывает put(pm.base(), key, value)
```

<a id="sym-1662085"></a>

## boost::graph::distributed::detail::page_rank_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 34 · function

```
void boost::graph::distributed::detail::page_rank_step(const Graph & g,RankMap from_rank,MPI_Win to_win,typename property_traits<RankMap>::value_type damping,owner_map_t owner)
```

AST с фрагментами · строки 34–65

```
38 Операция — typedef typename property_traits<RankMap>::value_type rank_type;
39 Объявляет — int me, ret;
40 Вызывает MPI_Comm_rank(MPI_COMM_WORLD, &me)
50 Вложенное определение — BGL_FORALL_VERTICES_T(u, g, Graph) {
60 Вызывает MPI_Win_fence(0, to_win)
64 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
64 Вызывает put(from_rank, v, rank_type(1 - damping))
```

<a id="sym-1662086"></a>

## boost::graph::distributed::detail::rank_accumulate_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 70 · prototype

```
boost::graph::distributed::detail::rank_accumulate_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1662087"></a>

## boost::graph::distributed::detail::rank_accumulate_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 73 · function

```
T boost::graph::distributed::detail::rank_accumulate_reducer::operator ()(const K &) const
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает T(0)
```

<a id="sym-1662088"></a>

## boost::graph::distributed::detail::rank_accumulate_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 76 · function

```
T boost::graph::distributed::detail::rank_accumulate_reducer::operator ()(const K &,const T & x,const T & y) const
```

AST · строки 76–76

```
76 Возвращает x + y
```

<a id="sym-1662089"></a>

## boost::graph::distributed::page_rank_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 82 · function

```
void boost::graph::distributed::page_rank_impl(const Graph & g,RankMap rank_map,Done done,typename property_traits<RankMap>::value_type damping,typename graph_traits<Graph>::vertices_size_type n,RankMap2 rank_map2)
```

AST с фрагментами · строки 82–184

```
87 Операция — typedef typename property_traits<RankMap>::value_type rank_type;
89 Объявляет — int me;
90 Вызывает MPI_Comm_rank(MPI_COMM_WORLD, &me)
92 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
94 Операция — (void)owner
96 Операция — typedef typename boost::graph::parallel::process_group_type<Graph> ::type process_group_type;
98 Операция — typedef typename process_group_type::process_id_type process_id_type;
100 Объявляет — process_group_type pg = process_group(g);
101 Объявляет — process_id_type id = process_id(pg);
103 Вызывает BOOST_ASSERT(me == id)
105 Объявляет — rank_type initial_rank = rank_type(rank_type(1) / n);
106 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
106 Вызывает put(rank_map, v, initial_rank)
108 Ветка препроцессора — #ifdef WANT_MPI_ONESIDED
110   Вызывает BOOST_ASSERT(sizeof(rank_type) == sizeof(double))
112   Объявляет — bool to_map_2 = true;
113   Объявляет — MPI_Win win, win2;
115   Вызывает MPI_Win_create(&(rank_map[*(vertices(g).first)]), sizeof(double) * num_vertices(g), sizeof(double), MPI_INFO_NULL, MPI_COMM_WORLD, &win)
119   Вызывает MPI_Win_set_name(win, "rank_map_win")
120   Вызывает MPI_Win_create(&(rank_map2[*(vertices(g).first)]), sizeof(double) * num_vertices(g), sizeof(double), MPI_INFO_NULL, MPI_COMM_WORLD, &win2)
124   Вызывает MPI_Win_set_name(win, "rank_map2_win")
127   Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
127   Вызывает put(rank_map2, v, rank_type(1 - damping))
129   Вызывает MPI_Win_fence(0, win)
130   Вызывает MPI_Win_fence(0, win2)
132   Цикл с условием — while ((to_map_2 && !done(rank_map, g)) || (!to_map_2 && !done(rank_map2, g)))
134     Если (to_map_2)
135       Вызывает graph::distributed::detail::page_rank_step(g, rank_map, win2, damping, owner)
136       Записывает в to_map_2 значение false
137     Иначе
138       Вызывает graph::distributed::detail::page_rank_step(g, rank_map2, win, damping, owner)
139       Записывает в to_map_2 значение true
142   Вызывает synchronize(boost::graph::parallel::process_group(g))
144   Вызывает MPI_Win_free(&win)
145   Вызывает MPI_Win_free(&win2)
147   Ветка препроцессора — #else
149     Вызывает rank_map.set_reduce(detail::rank_accumulate_reducer<rank_type>())
150     Вызывает rank_map2.set_reduce(detail::rank_accumulate_reducer<rank_type>())
151     Вызывает rank_map.set_consistency_model(boost::parallel::cm_flush | boost::parallel::cm_reset)
152     Вызывает rank_map2.set_consistency_model(boost::parallel::cm_flush | boost::parallel::cm_reset)
154     Объявляет — bool to_map_2 = true;
155     Цикл с условием — while ((to_map_2 && !done(rank_map, g)) || (!to_map_2 && !done(rank_map2, g)))
165       Операция — typedef incidence_graph_tag category;
166       Если (to_map_2)
167         Вызывает graph::detail::page_rank_step(g, rank_map, rank_map2, damping, category())
169         Записывает в to_map_2 значение false
170       Иначе
171         Вызывает graph::detail::page_rank_step(g, rank_map2, rank_map, damping, category())
173         Записывает в to_map_2 значение true
175       Объявляет — using boost::graph::parallel::process_group;
176       Вызывает synchronize(process_group(g))
179     Вызывает rank_map.reset()
182 Если (!to_map_2)
183   Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
183 Вызывает put(rank_map, v, get(rank_map2, v))
```

<a id="sym-1662090"></a>

## boost::graph::distributed::page_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 188 · function

```
void boost::graph::distributed::page_rank(const Graph & g,RankMap rank_map,Done done,typename property_traits<RankMap>::value_type damping,typename graph_traits<Graph>::vertices_size_type n,RankMap2 rank_map2 BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 188–195

```
194 Вызывает (page_rank_impl)(g, rank_map, done, damping, n, rank_map2)
```

<a id="sym-1662091"></a>

## boost::graph::distributed::remove_dangling_links

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/page_rank.hpp, строка 199 · function

```
void boost::graph::distributed::remove_dangling_links(MutableGraph & g BOOST_GRAPH_ENABLE_IF_MODELS_PARM (MutableGraph,distributed_graph_tag))
```

Границы Ctags · строки 199–216

```
203 Объявляет — typename graph_traits<MutableGraph>::vertices_size_type old_n;
204 Тело цикла — do
205   Записывает в old_n значение num_vertices(g)
207   Объявляет — typename graph_traits<MutableGraph>::vertex_iterator vi, vi_end;
208   Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; /* in loop */)
209     Объявляет — typename graph_traits<MutableGraph>::vertex_descriptor v = *vi++;
210     Если (out_degree(v, g) == 0)
211       Вызывает clear_vertex(v, g)
212       Вызывает remove_vertex(v, g)
204 Условие продолжения — (num_vertices(g) < old_n)
```

<a id="sym-1662092"></a>

## boost::graph::distributed::always_push::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 26 · function

```
bool boost::graph::distributed::always_push::operator ()(const T &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1662093"></a>

## boost::graph::distributed::distributed_queue::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 120 · prototype

```
boost::graph::distributed::distributed_queue::distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const Buffer & buffer,bool polling=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662094"></a>

## boost::graph::distributed::distributed_queue::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 132 · prototype

```
boost::graph::distributed::distributed_queue::distributed_queue(const ProcessGroup & process_group=ProcessGroup (),const OwnerMap & owner=OwnerMap (),const Buffer & buffer=Buffer (),const UnaryPredicate & pred=UnaryPredicate (),bool polling=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662095"></a>

## boost::graph::distributed::distributed_queue::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 144 · prototype

```
boost::graph::distributed::distributed_queue::distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const UnaryPredicate & pred,bool polling=false)
```

Комментарий исходника

```
Construct a new distributed queue.

Build a new distributed queue that communicates over the given @p
process_group, whose local queue is default-initalized and which
may or may not poll for messages.
```

<a id="sym-1662096"></a>

## boost::graph::distributed::distributed_queue::~distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 150 · function

```
boost::graph::distributed::distributed_queue::~distributed_queue()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1662097"></a>

## boost::graph::distributed::distributed_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 162 · prototype

```
void boost::graph::distributed::distributed_queue::push(const value_type & x)
```

[Одноимённые определения макроса](macros.md#macro-2337)

Комментарий исходника

```
Push an element onto the distributed queue.

The element will be sent to its owner process to be added to that
process's local queue. If polling is enabled for this queue and
the owner process is the current process, the value will be
immediately pushed onto the local queue.

Complexity: O(1) messages of size O(sizeof(value_type)) will be
transmitted.
```

<a id="sym-1662098"></a>

## boost::graph::distributed::distributed_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 168 · function

```
void boost::graph::distributed::distributed_queue::pop()
```

Передаёт управление buffer.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает buffer.pop()
```

<a id="sym-1662099"></a>

## boost::graph::distributed::distributed_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 175 · function

```
value_type & boost::graph::distributed::distributed_queue::top()
```

Возвращает результат buffer.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–175

```
175 Возвращает buffer.top()
```

<a id="sym-1662100"></a>

## boost::graph::distributed::distributed_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 180 · function

```
const value_type & boost::graph::distributed::distributed_queue::top() const
```

Возвращает результат buffer.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–180

```
180 Возвращает buffer.top()
```

<a id="sym-1662101"></a>

## boost::graph::distributed::distributed_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 190 · prototype

```
bool boost::graph::distributed::distributed_queue::empty() const
```

Комментарий исходника

```
Determine if the queue is empty.

When the local queue is nonempty, returns @c true. If the local
queue is empty, synchronizes with all other processes in the
process group until either (1) the local queue is nonempty
(returns @c true) (2) the entire distributed queue is empty
(returns @c false).
```

<a id="sym-1662102"></a>

## boost::graph::distributed::distributed_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 199 · prototype

```
size_type boost::graph::distributed::distributed_queue::size() const
```

Комментарий исходника

```
Determine the size of the local queue.

The behavior of this routine is equivalent to the behavior of
@ref empty, except that when @ref empty returns true this
function returns the size of the local queue and when @ref empty
returns false this function returns zero.
```

<a id="sym-1662103"></a>

## boost::graph::distributed::distributed_queue::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 209 · prototype

```
bool boost::graph::distributed::distributed_queue::do_synchronize() const
```

Комментарий исходника

```
Synchronize the distributed queue and determine if all queues
are empty.

\returns \c true when all local queues are empty, or false if at least
one of the local queues is nonempty.
Defined as virtual for derived classes like depth_limited_distributed_queue.
```

<a id="sym-1662104"></a>

## boost::graph::distributed::distributed_queue::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 213 · prototype

```
void boost::graph::distributed::distributed_queue::setup_triggers()
```

Комментарий исходника

```
Setup triggers
```

<a id="sym-1662105"></a>

## boost::graph::distributed::distributed_queue::handle_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 217 · prototype

```
void boost::graph::distributed::distributed_queue::handle_push(int source,int tag,const value_type & value,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662106"></a>

## boost::graph::distributed::distributed_queue::handle_multipush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 221 · prototype

```
void boost::graph::distributed::distributed_queue::handle_multipush(int source,int tag,const std::vector<value_type> & values,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662107"></a>

## boost::graph::distributed::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 256 · function

```
void boost::graph::distributed::synchronize(const BOOST_DISTRIBUTED_QUEUE_TYPE & Q)
```

Передаёт управление Q.do_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–257

```
257 Вызывает Q.do_synchronize()
```

<a id="sym-1662108"></a>

## boost::graph::distributed::make_distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/queue.hpp, строка 262 · function

```
distributed_queue<ProcessGroup,OwnerMap,Buffer> boost::graph::distributed::make_distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const Buffer & buffer,bool polling=false)
```

AST · строки 262–269

```
267 Операция — typedef distributed_queue<ProcessGroup, OwnerMap, Buffer> result_type;
268 Возвращает result_type(process_group, owner, buffer, polling)
```

<a id="sym-1662109"></a>

## boost::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/reverse_graph.hpp, строка 33 · function

```
graph::parallel::process_group_type<Graph>::type boost::process_group(reverse_graph<Graph,GraphRef> const & g)
```

Возвращает результат process_group с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает process_group(g.m_g)
```

<a id="sym-1662110"></a>

## boost::scalable_rmat_iterator::scalable_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 44 · function

```
boost::scalable_rmat_iterator::scalable_rmat_iterator()
```

AST · строки 44–46

```
45 Инициализирует — : gen(), done(true)
46 Пустое тело функции.
```

<a id="sym-1662111"></a>

## boost::scalable_rmat_iterator::scalable_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 49 · function

```
boost::scalable_rmat_iterator::scalable_rmat_iterator(ProcessGroup pg,Distribution distrib,RandomGenerator & gen,vertices_size_type n,edges_size_type m,double a,double b,double c,double d,bool permute_vertices=true)
```

AST · строки 49–120

```
53 Инициализирует — : gen(), done(false)
55 Вызывает BOOST_ASSERT(a + b + c + d == 1)
56 Объявляет — int id = process_id(pg);
58 Вызывает this->gen.reset(new uniform_01<RandomGenerator>(gen))
60 Объявляет — std::vector<vertices_size_type> vertexPermutation;
61 Если (permute_vertices)
62   Вызывает generate_permutation_vector(gen, vertexPermutation, n)
64 Объявляет — int SCALE = int(floor(log(double(n))/log(2.)));
65 Объявляет — boost::uniform_01<RandomGenerator> prob(gen);
67 Объявляет — std::map<value_type, bool> edge_map;
69 Объявляет — edges_size_type generated = 0, local_edges = 0;
70 Тело цикла — do
71   Объявляет — edges_size_type tossed = 0;
72   Тело цикла — do
73     Объявляет — vertices_size_type u, v;
74     Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
76     Если (permute_vertices)
77       Записывает в u значение vertexPermutation[u]
78       Записывает в v значение vertexPermutation[v]
84     Если (u > v && is_same<directed_category, undirected_tag>::value)
85       Вызывает std::swap(u, v)
87     Если (distrib(u) == id || distrib(v) == id)
88       Если (edge_map.find(std::make_pair(u, v)) == edge_map.end())
89         Записывает в edge_map[std::make_pair(u, v)] значение true
90         Операция — local_edges++
91       Иначе
92         Операция — tossed++
97         Если (distrib(u) == id && distrib(v) == id)
98           Операция — tossed++
101     Операция — generated++
72   Условие продолжения — (generated < m)
104   Записывает в tossed значение all_reduce(pg, tossed, boost::parallel::sum<vertices_size_type>())
105   Обновляет generated операцией -= с (tossed / 2)
70 Условие продолжения — (generated < m)
110 Вызывает values.reserve(local_edges)
111 Объявляет — typename std::map<value_type, bool>::reverse_iterator em_end = edge_map.rend();
112 Цикл — for (typename std::map<value_type, bool>::reverse_iterator em_i = edge_map.rbegin(); em_i != em_end ; ++em_i)
115   Вызывает values.push_back(em_i->first)
118 Записывает в current значение values.back()
119 Вызывает values.pop_back()
```

<a id="sym-1662112"></a>

## boost::scalable_rmat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 122 · function

```
reference boost::scalable_rmat_iterator::operator *() const
```

AST · строки 122–122

```
122 Возвращает current
```

<a id="sym-1662113"></a>

## boost::scalable_rmat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 123 · function

```
pointer boost::scalable_rmat_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 123–123

```
123 Возвращает &current
```

<a id="sym-1662114"></a>

## boost::scalable_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 125 · function

```
scalable_rmat_iterator & boost::scalable_rmat_iterator::operator ++()
```

Границы Ctags · строки 125–134

```
127 Если (!values.empty())
128   Записывает в current значение values.back()
129   Вызывает values.pop_back()
130 Иначе
131   Записывает в done значение true
133 Возвращает *this
```

<a id="sym-1662115"></a>

## boost::scalable_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 136 · function

```
scalable_rmat_iterator boost::scalable_rmat_iterator::operator ++(int)
```

AST · строки 136–141

```
138 Объявляет — scalable_rmat_iterator temp(*this);
139 Операция — ++(*this)
140 Возвращает temp
```

<a id="sym-1662116"></a>

## boost::scalable_rmat_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 143 · function

```
bool boost::scalable_rmat_iterator::operator ==(const scalable_rmat_iterator & other) const
```

AST · строки 143–146

```
145 Возвращает values.empty() && other.values.empty() && done && other.done
```

<a id="sym-1662117"></a>

## boost::scalable_rmat_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/rmat_graph_generator.hpp, строка 148 · function

```
bool boost::scalable_rmat_iterator::operator !=(const scalable_rmat_iterator & other) const
```

AST · строки 148–149

```
149 Возвращает !(*this == other)
```

<a id="sym-1662118"></a>

## boost::graph::distributed::shuffled_distribution::shuffled_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 24 · function

```
boost::graph::distributed::shuffled_distribution::shuffled_distribution(ProcessGroup const & pg,BaseDistribution const & base)
```

AST · строки 24–29

```
25 Инициализирует — : BaseDistribution(base) , n(num_processes(pg)) , mapping_(make_counting_iterator(size_type(0)), make_counting_iterator(n)) , reverse_mapping(mapping_)
29 Пустое тело функции.
```

<a id="sym-1662119"></a>

## boost::graph::distributed::shuffled_distribution::mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 31 · function

```
std::vector<size_type> const & boost::graph::distributed::shuffled_distribution::mapping() const
```

Границы Ctags · строки 31–34

```
33 Возвращает mapping_
```

<a id="sym-1662120"></a>

## boost::graph::distributed::shuffled_distribution::assign_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 37 · function

```
void boost::graph::distributed::shuffled_distribution::assign_mapping(InputIterator first,InputIterator last)
```

AST · строки 37–48

```
39 Вызывает mapping_.assign(first, last)
40 Вызывает BOOST_ASSERT(mapping_.size() == n)
41 Вызывает reverse_mapping.resize(mapping_.size())
43 Цикл — for (std::vector<size_t>::iterator i(mapping_.begin()); i != mapping_.end(); ++i)
46   Записывает в reverse_mapping[*i] значение i - mapping_.begin()
```

<a id="sym-1662121"></a>

## boost::graph::distributed::shuffled_distribution::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 50 · function

```
BaseDistribution & boost::graph::distributed::shuffled_distribution::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 50–53

```
52 Возвращает *this
```

<a id="sym-1662122"></a>

## boost::graph::distributed::shuffled_distribution::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 55 · function

```
BaseDistribution const & boost::graph::distributed::shuffled_distribution::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–58

```
57 Возвращает *this
```

<a id="sym-1662123"></a>

## boost::graph::distributed::shuffled_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 61 · function

```
size_type boost::graph::distributed::shuffled_distribution::block_size(ProcessID id,size_type n) const
```

AST · строки 61–64

```
63 Возвращает base().block_size(reverse_mapping[id], n)
```

<a id="sym-1662124"></a>

## boost::graph::distributed::shuffled_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 67 · function

```
size_type boost::graph::distributed::shuffled_distribution::operator ()(T const & value) const
```

AST · строки 67–70

```
69 Возвращает mapping_[base()(value)]
```

<a id="sym-1662125"></a>

## boost::graph::distributed::shuffled_distribution::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 73 · function

```
size_type boost::graph::distributed::shuffled_distribution::start(ProcessID id) const
```

AST · строки 73–76

```
75 Возвращает base().start(reverse_mapping[id])
```

<a id="sym-1662126"></a>

## boost::graph::distributed::shuffled_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 78 · function

```
size_type boost::graph::distributed::shuffled_distribution::local(size_type i) const
```

AST · строки 78–81

```
80 Возвращает base().local(i)
```

<a id="sym-1662127"></a>

## boost::graph::distributed::shuffled_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 83 · function

```
size_type boost::graph::distributed::shuffled_distribution::global(size_type i) const
```

AST · строки 83–86

```
85 Возвращает base().global(i)
```

<a id="sym-1662128"></a>

## boost::graph::distributed::shuffled_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 89 · function

```
size_type boost::graph::distributed::shuffled_distribution::global(ProcessID id,size_type n) const
```

AST · строки 89–92

```
91 Возвращает base().global(reverse_mapping[id], n)
```

<a id="sym-1662129"></a>

## boost::graph::distributed::shuffled_distribution::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 95 · function

```
void boost::graph::distributed::shuffled_distribution::serialize(Archive & ar,unsigned long)
```

AST · строки 95–98

```
97 Операция — ar & serialization::make_nvp("base", base())
```

<a id="sym-1662130"></a>

## boost::graph::distributed::shuffled_distribution::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/shuffled_distribution.hpp, строка 100 · function

```
void boost::graph::distributed::shuffled_distribution::clear()
```

AST · строки 100–103

```
102 Вызывает base().clear()
```

<a id="sym-1662131"></a>

## boost::graph::distributed::detail::pair_and_or::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/st_connected.hpp, строка 34 · function

```
std::pair<bool,bool> boost::graph::distributed::detail::pair_and_or::operator ()(std::pair<bool,bool> x,std::pair<bool,bool> y) const
```

AST · строки 34–38

```
36 Возвращает std::pair<bool, bool>(x.first && y.first, x.second || y.second)
```

<a id="sym-1662132"></a>

## boost::graph::distributed::st_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/st_connected.hpp, строка 45 · function

```
bool boost::graph::distributed::st_connected(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,typename graph_traits<DistributedGraph>::vertex_descriptor t,ColorMap color,OwnerMap owner)
```

AST с фрагментами · строки 45–162

```
50 Объявляет — using boost::graph::parallel::process_group;
51 Объявляет — using boost::graph::parallel::process_group_type;
52 Объявляет — using boost::parallel::all_reduce;
54 Операция — typedef typename property_traits<ColorMap>::value_type Color;
55 Операция — typedef color_traits<Color> ColorTraits;
56 Операция — typedef typename process_group_type<DistributedGraph>::type ProcessGroup;
57 Операция — typedef typename ProcessGroup::process_id_type ProcessID;
58 Операция — typedef typename graph_traits<DistributedGraph>::vertex_descriptor Vertex;
61 Вызывает BGL_FORALL_VERTICES_T(v, g, DistributedGraph)
62 Вызывает put(color, v, ColorTraits::white())
65 Вызывает set_property_map_role(vertex_color, color)
66 Вызывает color.set_consistency_model(0)
69 Вызывает put(color, s, ColorTraits::gray())
72 Вызывает put(color, t, ColorTraits::green())
74 Объявляет — ProcessGroup pg = process_group(g);
75 Объявляет — ProcessID rank = process_id(pg);
78 Объявляет — queue<Vertex> Q;
79 Если (get(owner, s) == rank)
79   Вызывает Q.push(s)
80 Если (get(owner, t) == rank)
80   Вызывает Q.push(t)
82 Объявляет — queue<Vertex> other_Q;
84 Цикл с условием — while (true)
85   Объявляет — bool found = false;
88   Цикл с условием — while (!found && !Q.empty())
89     Объявляет — Vertex u = Q.top();
89     Вызывает Q.pop()
90     Объявляет — Color u_color = get(color, u);
92     Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, DistributedGraph) {
116     Вызывает put(color, u, ColorTraits::black())
120   Вызывает synchronize(pg)
123   Вызывает other_Q.swap(Q)
125   Если (!found)
127     Цикл с условием — while (optional<std::pair<ProcessID, int> > msg = probe(pg))
128       Объявляет — std::pair<Vertex, bool> data;
129       Вызывает receive(pg, msg->first, msg->second, data)
133       Объявляет — Vertex v = data.first;
134       Объявляет — Color v_color = get(color, v);
135       Объявляет — Color u_color = data.second? ColorTraits::gray() : ColorTraits::green();
136       Если (v_color == ColorTraits::white())
139         Вызывает Q.push(v)
140         Вызывает put(color, v, u_color)
141       Иначе
141         Если (v_color != ColorTraits::black() && u_color != v_color)
143           Записывает в found значение true
144           Выходит из ближайшего цикла или switch — break;
150   Объявляет — std::pair<bool, bool> results = all_reduce(pg, boost::parallel::detail::make_untracked_pair(Q.empty(), found), detail::pair_and_or());
155   Если (results.second)
156     Возвращает true
159   Если (results.first)
160     Возвращает false
```

<a id="sym-1662133"></a>

## boost::graph::distributed::st_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/st_connected.hpp, строка 166 · function

```
bool boost::graph::distributed::st_connected(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,typename graph_traits<DistributedGraph>::vertex_descriptor t,ColorMap color)
```

AST · строки 166–172

```
171 Возвращает st_connected(g, s, t, color, get(vertex_owner, g))
```

<a id="sym-1662134"></a>

## boost::graph::distributed::st_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/st_connected.hpp, строка 176 · function

```
bool boost::graph::distributed::st_connected(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,typename graph_traits<DistributedGraph>::vertex_descriptor t)
```

AST · строки 176–183

```
180 Возвращает st_connected(g, s, t, make_two_bit_color_map(num_vertices(g), get(vertex_index, g)))
```

<a id="sym-1662135"></a>

## boost::graph::distributed::detail::marshal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 71 · function

```
void boost::graph::distributed::detail::marshal_set(std::vector<std::vector<typename graph_traits<Graph>::vertex_descriptor>> in,std::vector<typename graph_traits<Graph>::vertex_descriptor> & out)
```

AST · строки 71–78

```
74 Цикл — for( std::size_t i = 0; i < in.size(); ++i )
75   Вызывает out.insert( out.end(), graph_traits<Graph>::null_vertex() )
76   Вызывает out.insert( out.end(), in[i].begin(), in[i].end() )
```

<a id="sym-1662136"></a>

## boost::graph::distributed::detail::unmarshal_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 83 · function

```
void boost::graph::distributed::detail::unmarshal_set(std::vector<typename graph_traits<Graph>::vertex_descriptor> in,std::vector<std::vector<typename graph_traits<Graph>::vertex_descriptor>> & out)
```

AST · строки 83–100

```
86 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
88 Цикл с условием — while( !in.empty() )
89   Объявляет — typename std::vector<vertex_descriptor>::iterator end = std::find( in.begin(), in.end(), graph_traits<Graph>::null_vertex() );
92   Если ( end == in.begin() )
93     Вызывает in.erase( in.begin() )
94   Иначе
95     Вызывает out.push_back(std::vector<vertex_descriptor>())
96     Вызывает out[out.size() - 1].insert( out[out.size() - 1].end(), in.begin(), end )
97     Вызывает in.erase( in.begin(), end )
```

<a id="sym-1662137"></a>

## boost::graph::distributed::detail::in_subset::in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 105 · function

```
boost::graph::distributed::detail::in_subset::in_subset()
```

AST · строки 105–105

```
105 Инициализирует — : m_s(0)
105 Пустое тело функции.
```

<a id="sym-1662138"></a>

## boost::graph::distributed::detail::in_subset::in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 106 · function

```
boost::graph::distributed::detail::in_subset::in_subset(const Set & s)
```

AST · строки 106–106

```
106 Инициализирует — : m_s(&s)
106 Пустое тело функции.
```

<a id="sym-1662139"></a>

## boost::graph::distributed::detail::in_subset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 109 · function

```
bool boost::graph::distributed::detail::in_subset::operator ()(const Elt & x) const
```

AST · строки 109–111

```
110 Возвращает ((*m_s).find(x) != (*m_s).end())
```

<a id="sym-1662140"></a>

## boost::graph::distributed::detail::vertex_identity_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 126 · function

```
value_type boost::graph::distributed::detail::vertex_identity_property_map::operator [](const key_type & v) const
```

AST · строки 126–126

```
126 Возвращает v
```

<a id="sym-1662141"></a>

## boost::graph::distributed::detail::vertex_identity_property_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 127 · function

```
void boost::graph::distributed::detail::vertex_identity_property_map::clear()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1662142"></a>

## boost::graph::distributed::detail::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 131 · function

```
void boost::graph::distributed::detail::synchronize(vertex_identity_property_map<T> &)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1662143"></a>

## boost::graph::distributed::detail::scc_discovery_visitor::scc_discovery_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 137 · function

```
boost::graph::distributed::detail::scc_discovery_visitor::scc_discovery_visitor(SourceMap & sourceM)
```

AST · строки 137–138

```
138 Инициализирует — : sourceM(sourceM)
138 Пустое тело функции.
```

<a id="sym-1662144"></a>

## boost::graph::distributed::detail::scc_discovery_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 141 · function

```
void boost::graph::distributed::detail::scc_discovery_visitor::tree_edge(Edge e,const Graph & g)
```

AST · строки 141–144

```
143 Вызывает put(sourceM, target(e,g), get(sourceM, source(e,g)))
```

<a id="sym-1662145"></a>

## boost::graph::distributed::fleischer_hendrickson_pinar_strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 160 · function

```
void boost::graph::distributed::fleischer_hendrickson_pinar_strong_components(const Graph & g,VertexComponentMap c,const ReverseGraph & gr,IsoMapFR fr,IsoMapRF rf,VertexIndexMap vertex_index_map)
```

AST · строки 160–720

```
166 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
167 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
168 Операция — typedef typename graph_traits<ReverseGraph>::vertex_iterator rev_vertex_iterator;
169 Операция — typedef typename graph_traits<ReverseGraph>::vertex_descriptor rev_vertex_descriptor;
170 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
172 Операция — typedef typename process_group_type::process_id_type process_id_type;
173 Операция — typedef iterator_property_map<typename std::vector<vertex_descriptor>::iterator, VertexIndexMap> ParentMap;
175 Операция — typedef iterator_property_map<typename std::vector<default_color_type>::iterator, VertexIndexMap> ColorMap;
177 Операция — typedef iterator_property_map<typename std::vector<vertex_descriptor>::iterator, VertexIndexMap> Rev_ParentMap;
179 Операция — typedef std::vector<std::pair<vertex_descriptor, vertex_descriptor> > VertexPairVec;
181 Операция — typedef typename property_map<Graph, vertex_owner_t>::const_type OwnerMap;
184 Объявляет — OwnerMap owner = get(vertex_owner, g);
186 Объявляет — using boost::graph::parallel::process_group;
187 Объявляет — process_group_type pg = process_group(g);
188 Объявляет — process_id_type id = process_id(pg);
189 Объявляет — int num_procs = num_processes(pg);
190 Объявляет — int n = 0;
192 Объявляет — int my_n = num_vertices(g);
193 Вызывает all_reduce(pg, &my_n, &my_n+1, &n, std::plus<int>())
199 Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
200   Объявляет — accounting::time_type start = accounting::get_time();
203 Объявляет — vertex_iterator vstart, vend;
204 Объявляет — rev_vertex_iterator rev_vstart, rev_vend;
205 Объявляет — std::vector<std::vector<vertex_descriptor> > vertex_sets, new_vertex_sets;
207 Вызывает vertex_sets.push_back(std::vector<vertex_descriptor>())
210 Вызывает new_vertex_sets.push_back(std::vector<vertex_descriptor>())
211 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
212   Если ( out_degree( get(fr, *vstart), gr) > 0 && out_degree(*vstart, g) > 0 )
213     Вызывает new_vertex_sets[0].push_back( *vstart )
217 Ветка препроцессора — #ifdef FILTER_LOCAL_COMPONENTS
221   Объявляет — local_subgraph<const Graph> ls(g);
222   Операция — typedef typename property_map<local_subgraph<const Graph>, vertex_index_t>::type local_index_map_type;
224   Объявляет — local_index_map_type local_index = get(vertex_index, ls);
226   Объявляет — std::vector<int> ls_components_vec(num_vertices(ls));
227   Операция — typedef iterator_property_map<std::vector<int>::iterator, local_index_map_type> ls_components_map_type;
229   Объявляет — ls_components_map_type ls_component(ls_components_vec.begin(), local_index);
230   Объявляет — int num_comp = boost::strong_components(ls, ls_component);
233   Объявляет — std::map<int, std::vector<vertex_descriptor> > local_comp_map;
234   Операция — typedef typename graph_traits<local_subgraph<const Graph> >::vertex_iterator ls_vertex_iterator;
235   Объявляет — ls_vertex_iterator vstart, vend;
236   Цикл — for( boost::tie(vstart,vend) = vertices(ls); vstart != vend; vstart++ )
237     Вызывает local_comp_map[get(ls_component, *vstart)].push_back( *vstart )
240   Операция — typedef typename graph_traits<Graph>::adjacency_iterator adjacency_iterator;
241   Операция — typedef typename graph_traits<ReverseGraph>::adjacency_iterator rev_adjacency_iterator;
242   Объявляет — adjacency_iterator abegin, aend;
243   Объявляет — rev_adjacency_iterator rev_abegin, rev_aend;
244   Цикл — for( std::size_t i = 0; i < num_comp; ++i )
245     Объявляет — bool local = true;
246     Цикл — for( std::size_t j = 0; j < local_comp_map[i].size(); j++ )
247       Цикл — for( boost::tie(abegin,aend) = adjacent_vertices(local_comp_map[i][j], g); abegin != aend; abegin++ )
249         Если ( get(owner, *abegin) != id )
250           Записывает в local значение false
251           Выходит из ближайшего цикла или switch — break;
254       Если ( local )
255         Цикл — for( boost::tie(rev_abegin,rev_aend) = adjacent_vertices(get(fr, local_comp_map[i][j]), gr); rev_abegin != rev_aend; rev_abegin++ )
257           Если ( get(owner, *rev_abegin) != id )
258             Записывает в local значение false
259             Выходит из ближайшего цикла или switch — break;
262       Если ( !local )
262         Выходит из ближайшего цикла или switch — break;
265     Если ( local )
266       Цикл — for( std::size_t j = 0; j < local_comp_map[i].size(); j++ )
267         Вызывает put( c, local_comp_map[i][j], local_comp_map[i][0] )
268         Объявляет — typename std::vector<vertex_descriptor>::iterator pos = std::find(new_vertex_sets[0].begin(), new_vertex_sets[0].end(), local_comp_map[i][j]);
270         Если ( pos != new_vertex_sets[0].end() )
271           Вызывает new_vertex_sets[0].erase(pos)
277 Вызывает all_gather( pg, new_vertex_sets[0].begin(), new_vertex_sets[0].end(), vertex_sets[0] )
278 Вызывает new_vertex_sets.clear()
280 Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
281   Объявляет — accounting::time_type end = accounting::get_time();
282   Если (id == 0)
283     Операция — std::cerr << "Trim local SCCs time = " << accounting::print_time(end - start) << " seconds.\n"
286 Если ( vertex_sets[0].empty() )
286   Завершает вызов без значения
292 Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
293   Объявляет — int iterations = 0;
297 Вызывает fr.clear()
299 Тело цикла — do
301   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
302     Если (id == 0)
303       Вызывает printf("\n\nIteration %d:\n\n", iterations++)
305       Если ( iterations > 1 )
306         Записывает в end значение accounting::get_time()
307         Операция — std::cerr << "Running main loop destructors time = " << accounting::print_time(end - start) << " seconds.\n"
310       Записывает в start значение accounting::get_time()
315   Цикл — for (std::size_t i = 0; i < vertex_sets.size(); ++i)
316     Вызывает get(fr, vertex_sets[i][0])
317   Вызывает synchronize(fr)
320   Объявляет — std::vector<vertex_descriptor> local_start;
321   Цикл — for( std::size_t i = id; i < vertex_sets.size(); i += num_procs )
322     Вызывает local_start.push_back(vertex_sets[i][0])
324   Если ( local_start.empty() )
325     Вызывает local_start.push_back(vertex_sets[0][0])
329   Операция — typedef std::set<vertex_descriptor> VertexSet;
330   Операция — typedef std::set<rev_vertex_descriptor> Rev_VertexSet;
332   Объявляет — VertexSet filter_set_g;
333   Объявляет — Rev_VertexSet filter_set_gr;
334   Объявляет — typename VertexSet::iterator fs;
336   Объявляет — int active_vertices = 0;
337   Цикл — for (std::size_t i = 0; i < vertex_sets.size(); i++)
338     Обновляет active_vertices операцией += с vertex_sets[i].size()
341   Если ( active_vertices < 0.05*n )
343     Цикл — for (std::size_t i = 0; i < vertex_sets.size(); i++)
344       Вызывает filter_set_g.insert(vertex_sets[i].begin(), vertex_sets[i].end())
346     Цикл — for (fs = filter_set_g.begin(); fs != filter_set_g.end(); ++fs )
347       Вызывает filter_set_gr.insert(get(fr, *fs))
350   Объявляет — filtered_graph<const Graph, keep_all, detail::in_subset<VertexSet> > fg(g, keep_all(), detail::in_subset<VertexSet>(filter_set_g));
353   Объявляет — filtered_graph<const ReverseGraph, keep_all, detail::in_subset<VertexSet> > fgr(gr, keep_all(), detail::in_subset<VertexSet>(filter_set_gr));
357   Операция — typedef filtered_queue<queue<vertex_descriptor>, boost::detail::has_not_been_seen<VertexIndexMap> > local_queue_type;
359   Операция — typedef boost::graph::distributed::distributed_queue<process_group_type, OwnerMap, local_queue_type> queue_t;
362   Операция — typedef typename property_map<ReverseGraph, vertex_owner_t>::const_type RevOwnerMap;
365   Операция — typedef filtered_queue<queue<rev_vertex_descriptor>, boost::detail::has_not_been_seen<VertexIndexMap> > rev_local_queue_type;
367   Операция — typedef boost::graph::distributed::distributed_queue<process_group_type, RevOwnerMap, rev_local_queue_type> rev_queue_t;
370   Объявляет — queue_t Q(process_group(g), owner, make_filtered_queue(queue<vertex_descriptor>(), boost::detail::has_not_been_seen<VertexIndexMap> (num_vertices(g), vertex_index_map)), false);
377   Объявляет — rev_queue_t Qr(process_group(gr), get(vertex_owner, gr), make_filtered_queue(queue<rev_vertex_descriptor>(), boost::detail::has_not_been_seen<VertexIndexMap> (num_vertices(gr), vertex_index_map)), false);
384   Цикл — for( std::size_t i = 1; i < local_start.size(); ++i )
385     Вызывает Q.push(local_start[i])
386     Вызывает Qr.push(get(fr, local_start[i]))
389   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
390     Записывает в end значение accounting::get_time()
391     Если (id == 0)
392       Операция — std::cerr << "  Initialize BFS time = " << accounting::print_time(end - start) << " seconds.\n"
393     Записывает в start значение accounting::get_time()
396   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
397     Объявляет — accounting::time_type start2 = accounting::get_time();
401   Объявляет — std::vector<default_color_type> color_map_s(num_vertices(g));
402   Объявляет — ColorMap color_map(color_map_s.begin(), vertex_index_map);
403   Объявляет — std::vector<vertex_descriptor> succ_map_s(num_vertices(g), graph_traits<Graph>::null_vertex());
404   Объявляет — ParentMap succ_map(succ_map_s.begin(), vertex_index_map);
406   Цикл — for( std::size_t i = 0; i < vertex_sets.size(); ++i )
407     Вызывает put(succ_map, vertex_sets[i][0], vertex_sets[i][0])
409   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
410     Объявляет — accounting::time_type end2 = accounting::get_time();
411     Если (id == 0)
412       Операция — std::cerr << "  Initialize forward BFS time = " << accounting::print_time(end2 - start2) << " seconds.\n"
415   Если (active_vertices < 0.05*n)
416     Вызывает breadth_first_search(fg, local_start[0], Q, detail::scc_discovery_visitor<filtered_graph<const Graph, keep_all, detail::in_subset<VertexSet> >, ParentMap> (succ_map), color_map)
421   Иначе
422     Вызывает breadth_first_search(g, local_start[0], Q, detail::scc_discovery_visitor<const Graph, ParentMap>(succ_map), color_map)
426   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
427     Записывает в start2 значение accounting::get_time()
431   Вызывает color_map.clear()
432   Объявляет — std::vector<vertex_descriptor> pred_map_s(num_vertices(gr), graph_traits<Graph>::null_vertex());
433   Объявляет — Rev_ParentMap pred_map(pred_map_s.begin(), vertex_index_map);
435   Цикл — for( std::size_t i = 0; i < vertex_sets.size(); ++i )
436     Вызывает put(pred_map, get(fr, vertex_sets[i][0]), vertex_sets[i][0])
438   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
439     Записывает в end2 значение accounting::get_time()
440     Если (id == 0)
441       Операция — std::cerr << "  Initialize reverse BFS time = " << accounting::print_time(end2 - start2) << " seconds.\n"
444   Если (active_vertices < 0.05*n)
445     Вызывает breadth_first_search(fgr, get(fr, local_start[0]), Qr, detail::scc_discovery_visitor<filtered_graph<const ReverseGraph, keep_all, detail::in_subset<Rev_VertexSet> >, Rev_ParentMap> (pred_map), color_map)
451   Иначе
452     Вызывает breadth_first_search(gr, get(fr, local_start[0]), Qr, detail::scc_discovery_visitor<const ReverseGraph, Rev_ParentMap>(pred_map), color_map)
457   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
458     Записывает в end значение accounting::get_time()
459     Если (id == 0)
460       Операция — std::cerr << "  Perform forward and reverse BFS time = " << accounting::print_time(end - start) << " seconds.\n"
461     Записывает в start значение accounting::get_time()
466   Операция — typedef struct detail::v_sets<vertex_descriptor> Vsets;
467   Объявляет — std::map<vertex_descriptor, Vsets> set_map;
469   Объявляет — std::map<vertex_descriptor, int> dest_map;
471   Объявляет — std::vector<VertexPairVec> successors(num_procs);
472   Объявляет — std::vector<VertexPairVec> predecessors(num_procs);
475   Цикл — for (std::size_t i = 0; i < vertex_sets.size(); ++i)
476     Записывает в dest_map[vertex_sets[i][0]] значение i % num_procs
478   Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
479     Объявляет — vertex_descriptor v = get(succ_map, *vstart);
480     Если ( v != graph_traits<Graph>::null_vertex() )
481       Если (dest_map[v] == id)
482         Вызывает set_map[v].succ.push_back(*vstart)
483       Иначе
484         Вызывает successors[dest_map[v]].push_back( std::make_pair(v, *vstart) )
488   Цикл — for( boost::tie(rev_vstart, rev_vend) = vertices(gr); rev_vstart != rev_vend; rev_vstart++ )
489     Объявляет — vertex_descriptor v = get(pred_map, *rev_vstart);
490     Если ( v != graph_traits<Graph>::null_vertex() )
491       Если (dest_map[v] == id)
492         Вызывает set_map[v].pred.push_back(get(rf, *rev_vstart))
493       Иначе
494         Вызывает predecessors[dest_map[v]].push_back( std::make_pair(v, get(rf, *rev_vstart)) )
499   Цикл — for (process_id_type i = 0; i < num_procs; ++i)
500     Если (!successors[i].empty())
501       Вызывает send(pg, i, fhp_succ_size_msg, successors[i].size())
502       Вызывает send(pg, i, fhp_succ_msg, &successors[i][0], successors[i].size())
504     Если (!predecessors[i].empty())
505       Вызывает send(pg, i, fhp_pred_size_msg, predecessors[i].size())
506       Вызывает send(pg, i, fhp_pred_msg, &predecessors[i][0], predecessors[i].size())
509   Вызывает synchronize(pg)
512   Цикл с условием — while (optional<std::pair<process_id_type, int> > m = probe(pg))
513     Вызывает BOOST_ASSERT(m->second == fhp_succ_size_msg || m->second == fhp_pred_size_msg)
514     Объявляет — std::size_t num_requests;
515     Вызывает receive(pg, m->first, m->second, num_requests)
516     Объявляет — VertexPairVec requests(num_requests);
517     Если (m->second == fhp_succ_size_msg)
518       Вызывает receive(pg, m->first, fhp_succ_msg, &requests[0], num_requests)
521       Объявляет — std::map<vertex_descriptor, int> added;
522       Цикл — for (std::size_t i = 0; i < requests.size(); ++i)
523         Вызывает set_map[requests[i].first].succ.push_back(requests[i].second)
524         Операция — added[requests[i].first]++
529       Цикл — for (std::size_t i = 0; i < local_start.size(); ++i)
530         Если (added[local_start[i]] > 0)
531           Вызывает std::inplace_merge(set_map[local_start[i]].succ.begin(), set_map[local_start[i]].succ.end() - added[local_start[i]], set_map[local_start[i]].succ.end(), std::less<vertex_descriptor>())
536     Иначе
537       Вызывает receive(pg, m->first, fhp_pred_msg, &requests[0], num_requests)
540       Объявляет — std::map<vertex_descriptor, int> added;
541       Цикл — for (std::size_t i = 0; i < requests.size(); ++i)
542         Вызывает set_map[requests[i].first].pred.push_back(requests[i].second)
543         Операция — added[requests[i].first]++
546       Если (boost::is_same<detail::vertex_identity_property_map<vertex_descriptor>, IsoMapRF>::value)
547         Цикл — for (std::size_t i = 0; i < local_start.size(); ++i)
548           Если (added[local_start[i]] > 0)
549             Вызывает std::inplace_merge(set_map[local_start[i]].pred.begin(), set_map[local_start[i]].pred.end() - added[local_start[i]], set_map[local_start[i]].pred.end(), std::less<vertex_descriptor>())
556   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
557     Записывает в end значение accounting::get_time()
558     Если (id == 0)
559       Операция — std::cerr << "  All gather successors and predecessors time = " << accounting::print_time(end - start) << " seconds.\n"
560     Записывает в start значение accounting::get_time()
566   Вызывает new_vertex_sets.clear()
568   Если ( std::size_t(id) < vertex_sets.size() )
570     Цикл — for( std::size_t i = 0; i < local_start.size(); ++i )
572       Объявляет — vertex_descriptor v = local_start[i];
575       Если (!boost::is_same<detail::vertex_identity_property_map<vertex_descriptor>, IsoMapRF>::value)
576         Вызывает std::sort(set_map[v].pred.begin(), set_map[v].pred.end(), std::less<vertex_descriptor>())
579       Объявляет — std::vector<vertex_descriptor> temp;
581       Вызывает std::set_intersection( vertex_sets[id + i*num_procs].begin(), vertex_sets[id + i*num_procs].end(), set_map[v].pred.begin(), set_map[v].pred.end(), back_inserter(temp), std::less<vertex_descriptor>())
585       Вызывает set_map[v].pred.clear()
586       Вызывает std::swap(set_map[v].pred, temp)
588       Вызывает std::set_intersection( vertex_sets[id + i*num_procs].begin(), vertex_sets[id + i*num_procs].end(), set_map[v].succ.begin(), set_map[v].succ.end(), back_inserter(temp), std::less<vertex_descriptor>())
592       Вызывает set_map[v].succ.clear()
593       Вызывает std::swap(set_map[v].succ, temp)
596       Вызывает std::set_intersection(set_map[v].pred.begin(), set_map[v].pred.end(), set_map[v].succ.begin(), set_map[v].succ.end(), back_inserter(set_map[v].intersect), std::less<vertex_descriptor>())
602       Вызывает std::set_union(set_map[v].pred.begin(), set_map[v].pred.end(), set_map[v].succ.begin(), set_map[v].succ.end(), back_inserter(set_map[v].ps_union), std::less<vertex_descriptor>())
607       Вызывает new_vertex_sets.push_back(std::vector<vertex_descriptor>())
609       Вызывает std::set_difference(vertex_sets[id + i*num_procs].begin(), vertex_sets[id + i*num_procs].end(), set_map[v].ps_union.begin(), set_map[v].ps_union.end(), back_inserter(new_vertex_sets[new_vertex_sets.size() - 1]), std::less<vertex_descriptor>())
614       Вызывает set_map[v].ps_union.clear()
616       Вызывает new_vertex_sets.push_back(std::vector<vertex_descriptor>())
618       Вызывает std::set_difference(set_map[v].pred.begin(), set_map[v].pred.end(), set_map[v].intersect.begin(), set_map[v].intersect.end(), back_inserter(new_vertex_sets[new_vertex_sets.size() - 1]), std::less<vertex_descriptor>())
623       Вызывает set_map[v].pred.clear()
625       Вызывает new_vertex_sets.push_back(std::vector<vertex_descriptor>())
627       Вызывает std::set_difference(set_map[v].succ.begin(), set_map[v].succ.end(), set_map[v].intersect.begin(), set_map[v].intersect.end(), back_inserter(new_vertex_sets[new_vertex_sets.size() - 1]), std::less<vertex_descriptor>())
632       Вызывает set_map[v].succ.clear()
635       Цикл — for( std::size_t j = 0; j < set_map[v].intersect.size(); j++ )
636         Вызывает put(c, set_map[v].intersect[j], set_map[v].intersect[0])
638       Вызывает set_map[v].intersect.clear()
642   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
643     Записывает в end значение accounting::get_time()
644     Если (id == 0)
645       Операция — std::cerr << "  Perform set arithemetic time = " << accounting::print_time(end - start) << " seconds.\n"
646     Записывает в start значение accounting::get_time()
650   Объявляет — typename std::vector<std::vector<vertex_descriptor> >::iterator vviter;
651   Цикл — for( vviter = new_vertex_sets.begin(); vviter != new_vertex_sets.end(); /*in loop*/ )
652     Если ( (*vviter).size() < 2 )
653       Записывает в vviter значение new_vertex_sets.erase( vviter )
654     Иначе
655       Операция — vviter++
658   Вызывает vertex_sets.clear()
659   Объявляет — std::vector<vertex_descriptor> serial_sets, all_serial_sets;
660   Вызывает detail::marshal_set<Graph>( new_vertex_sets, serial_sets )
661   Вызывает all_gather( pg, serial_sets.begin(), serial_sets.end(), all_serial_sets )
662   Вызывает detail::unmarshal_set<Graph>( all_serial_sets, vertex_sets )
664   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
665     Записывает в end значение accounting::get_time()
666     Если (id == 0)
667       Операция — std::cerr << "  Serialize and gather new vertex sets time = " << accounting::print_time(end - start) << " seconds.\n\n\n"
669       Вызывает printf("Vertex sets: %d\n", (int)vertex_sets.size() )
670       Цикл — for( std::size_t i = 0; i < vertex_sets.size(); ++i )
671         Вызывает printf("  %d: %d\n", i, (int)vertex_sets[i].size() )
673     Записывает в start значение accounting::get_time()
679   Операция — typedef typename graph_traits<Graph>::out_edge_iterator out_edge_iterator;
680   Объявляет — out_edge_iterator estart, eend;
681   Операция — typedef typename graph_traits<ReverseGraph>::out_edge_iterator r_out_edge_iterator;
682   Объявляет — r_out_edge_iterator restart, reend;
683   Цикл — for (std::size_t i = 0; i < vertex_sets.size(); ++i)
684     Объявляет — std::vector<vertex_descriptor> new_set;
685     Цикл — for (std::size_t j = 0; j < vertex_sets[i].size(); ++j)
686       Объявляет — vertex_descriptor v = vertex_sets[i][j];
687       Если (get(owner, v) == id)
688         Записывает в boost::tie(estart, eend) значение out_edges(v, g)
689         Цикл с условием — while (estart != eend && find(vertex_sets[i].begin(), vertex_sets[i].end(), target(*estart,g)) == vertex_sets[i].end())
690           Операция — estart++
691         Если (estart != eend)
692           Записывает в boost::tie(restart, reend) значение out_edges(get(fr, v), gr)
693           Цикл с условием — while (restart != reend && find(vertex_sets[i].begin(), vertex_sets[i].end(), get(rf, target(*restart,gr))) == vertex_sets[i].end())
694             Операция — restart++
695           Если (restart != reend)
696             Вызывает new_set.push_back(v)
700     Вызывает vertex_sets[i].clear()
701     Вызывает all_gather(pg, new_set.begin(), new_set.end(), vertex_sets[i])
702     Вызывает std::sort(vertex_sets[i].begin(), vertex_sets[i].end(), std::less<vertex_descriptor>())
704   Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
705     Записывает в end значение accounting::get_time()
706     Если (id == 0)
707       Операция — std::cerr << "  Trim vertex sets time = " << accounting::print_time(end - start) << " seconds.\n\n\n"
708     Записывает в start значение accounting::get_time()
299 Условие продолжения — ( !vertex_sets.empty() )
715 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
716   Если ( get(c, *vstart) == graph_traits<Graph>::null_vertex() )
717     Вызывает put(c, *vstart, *vstart)
719 Вызывает synchronize(c)
```

<a id="sym-1662146"></a>

## boost::graph::distributed::build_reverse_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 724 · function

```
void boost::graph::distributed::build_reverse_graph(const Graph & g,ReverseGraph & gr,IsoMap & fr,IsoMap & rf)
```

AST · строки 724–801

```
726 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
727 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
728 Операция — typedef typename graph_traits<Graph>::out_edge_iterator out_edge_iterator;
729 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
730 Операция — typedef typename process_group_type::process_id_type process_id_type;
731 Операция — typedef std::vector<std::pair<vertex_descriptor, vertex_descriptor> > VertexPairVec;
733 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
736 Объявляет — process_group_type pg = process_group(g);
737 Объявляет — process_id_type id = process_id(pg);
739 Объявляет — int n;
740 Объявляет — vertex_iterator vstart, vend;
741 Объявляет — int num_procs = num_processes(pg);
743 Объявляет — vertex_descriptor v;
744 Объявляет — out_edge_iterator oestart, oeend;
745 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
747   Записывает в v значение add_vertex(gr)
748   Вызывает put(fr, *vstart, v)
749   Вызывает put(rf, v, *vstart)
752 Записывает в gr.distribution() значение g.distribution()
754 Объявляет — int my_n = num_vertices(g);
755 Вызывает all_reduce(pg, &my_n, &my_n+1, &n, std::plus<int>())
757 Цикл — for (int i = 0; i < n; ++i)
758   Вызывает get(fr, vertex(i,g))
759 Вызывает synchronize(fr)
762 Объявляет — std::vector<std::pair<vertex_descriptor, vertex_descriptor> > new_edges;
763 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
764   Цикл — for( boost::tie(oestart, oeend) = out_edges(*vstart, g); oestart != oeend; oestart++ )
765     Вызывает new_edges.push_back( std::make_pair(get(fr, target(*oestart,g)), get(fr, source(*oestart, g))) )
767 Объявляет — std::vector<VertexPairVec> edge_requests(num_procs);
769 Объявляет — typename std::vector<std::pair<vertex_descriptor, vertex_descriptor> >::iterator iter;
770 Цикл — for( iter = new_edges.begin(); iter != new_edges.end(); iter++ )
771   Объявляет — std::pair<vertex_descriptor, vertex_descriptor> p1 = *iter;
772   Если ( get(owner, p1.first ) == id )
773     Вызывает add_edge( p1.first, p1.second, gr )
774   Иначе
775     Вызывает edge_requests[get(owner, p1.first)].push_back(p1)
777 Вызывает new_edges.clear()
780 Цикл — for (process_id_type p = 0; p < num_procs; ++p)
781   Если (!edge_requests[p].empty())
782     Объявляет — VertexPairVec reqs(edge_requests[p].begin(), edge_requests[p].end());
783     Вызывает send(pg, p, fhp_edges_size_msg, reqs.size())
784     Вызывает send(pg, p, fhp_add_edges_msg, &reqs[0], reqs.size())
787 Вызывает synchronize(pg)
790 Цикл с условием — while (optional<std::pair<process_id_type, int> > m = probe(pg))
791   Вызывает BOOST_ASSERT(m->second == fhp_edges_size_msg)
792   Объявляет — std::size_t num_requests;
793   Вызывает receive(pg, m->first, m->second, num_requests)
794   Объявляет — VertexPairVec requests(num_requests);
795   Вызывает receive(pg, m->first, fhp_add_edges_msg, &requests[0], num_requests)
797   Цикл — for( std::size_t i = 0; i < requests.size(); ++i )
798     Вызывает add_edge( requests[i].first, requests[i].second, gr )
800 Вызывает synchronize(gr)
```

<a id="sym-1662147"></a>

## boost::graph::distributed::number_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 805 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::number_components(const Graph & g,VertexComponentMap r,ComponentMap c)
```

AST · строки 805–848

```
807 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
808 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
809 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
810 Операция — typedef typename property_traits<ComponentMap>::value_type ComponentMapType;
811 Объявляет — std::vector<vertex_descriptor> my_roots, all_roots;
812 Объявляет — vertex_iterator vstart, vend;
814 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
815   Если ( find( my_roots.begin(), my_roots.end(), get(r, *vstart) ) == my_roots.end() )
816     Вызывает my_roots.push_back( get(r, *vstart) )
818 Вызывает all_gather( process_group(g), my_roots.begin(), my_roots.end(), all_roots )
821 Объявляет — std::map<vertex_descriptor, ComponentMapType> comp_numbers;
822 Объявляет — ComponentMapType c_num = 0;
825 Цикл — for (std::size_t i = 0; i < all_roots.size(); ++i )
826   Если ( comp_numbers.count(all_roots[i]) == 0 )
827     Записывает в comp_numbers[all_roots[i]] значение c_num++
830 Цикл — for( boost::tie(vstart, vend) = vertices(g); vstart != vend; vstart++ )
831   Вызывает put( c, *vstart, comp_numbers[get(r,*vstart)] )
834 Если (process_id(process_group(g)) == 0)
835   Операция — typedef typename process_group_type::process_size_type process_size_type;
837   Цикл — for (process_size_type dest = 1, n = num_processes(process_group(g)); dest != n; ++dest)
839     Вызывает send(process_group(g), dest, 0, c_num)
842 Вызывает synchronize(process_group(g))
844 Если (process_id(process_group(g)) != 0)
844   Вызывает receive(process_group(g), 0, 0, c_num)
846 Вызывает synchronize(c)
847 Возвращает c_num
```

<a id="sym-1662148"></a>

## boost::graph::distributed::fleischer_hendrickson_pinar_strong_components_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 854 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::fleischer_hendrickson_pinar_strong_components_impl(const Graph & g,ComponentMap c,VertexComponentMap r,VertexIndexMap vertex_index_map,incidence_graph_tag)
```

AST · строки 854–894

```
861 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
862 Операция — typedef iterator_property_map<typename std::vector<vertex_descriptor>::iterator, VertexIndexMap> IsoMap;
864 Объявляет — typename boost::graph::parallel::process_group_type<Graph>::type pg = process_group(g);
866 Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
867   Объявляет — accounting::time_type start = accounting::get_time();
870 Операция — typedef adjacency_list<listS, distributedS<typename boost::graph::parallel::process_group_type<Graph>::type, vecS>, directedS > ReverseGraph;
874 Объявляет — ReverseGraph gr(0, pg);
875 Объявляет — std::vector<vertex_descriptor> fr_s(num_vertices(g));
876 Объявляет — std::vector<vertex_descriptor> rf_s(num_vertices(g));
877 Объявляет — IsoMap fr(fr_s.begin(), vertex_index_map);
878 Объявляет — IsoMap rf(rf_s.begin(), vertex_index_map);
880 Вызывает build_reverse_graph(g, gr, fr, rf)
882 Ветка препроцессора — #ifdef PBGL_SCC_DEBUG
883   Объявляет — accounting::time_type end = accounting::get_time();
884   Если (process_id(process_group(g)) == 0)
885     Операция — std::cerr << "Reverse graph initialization time = " << accounting::print_time(end - start) << " seconds.\n"
888 Вызывает fleischer_hendrickson_pinar_strong_components(g, r, gr, fr, rf, vertex_index_map)
891 Объявляет — typename property_traits<ComponentMap>::value_type c_num = number_components(g, r, c);
893 Возвращает c_num
```

<a id="sym-1662149"></a>

## boost::graph::distributed::fleischer_hendrickson_pinar_strong_components_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 899 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::fleischer_hendrickson_pinar_strong_components_impl(const Graph & g,ComponentMap c,VertexComponentMap r,VertexIndexMap vertex_index_map,bidirectional_graph_tag)
```

AST · строки 899–918

```
906 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
908 Объявляет — reverse_graph<Graph> gr(g);
909 Объявляет — detail::vertex_identity_property_map<vertex_descriptor> fr, rf;
911 Вызывает fleischer_hendrickson_pinar_strong_components(g, r, gr, fr, rf, vertex_index_map)
914 Объявляет — typename property_traits<ComponentMap>::value_type c_num = number_components(g, r, c);
917 Возвращает c_num
```

<a id="sym-1662150"></a>

## boost::graph::distributed::fleischer_hendrickson_pinar_strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 922 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::fleischer_hendrickson_pinar_strong_components(const Graph & g,ComponentMap c,VertexIndexMap vertex_index_map)
```

AST с фрагментами · строки 922–946

```
927 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
929 Операция — typedef iterator_property_map<typename std::vector<vertex_descriptor>::iterator, VertexIndexMap> VertexComponentMap;
931 Объявляет — typename boost::graph::parallel::process_group_type<Graph>::type pg = process_group(g);
934 Если (num_processes(pg) == 1)
935   Объявляет — local_subgraph<const Graph> ls(g);
936   Возвращает boost::strong_components(ls, c)
940 Объявляет — std::vector<vertex_descriptor> r_s(num_vertices(g), graph_traits<Graph>::null_vertex());
941 Объявляет — VertexComponentMap r(r_s.begin(), vertex_index_map);
943 Возвращает fleischer_hendrickson_pinar_strong_components_impl (g, c, r, vertex_index_map, typename graph_traits<Graph>::traversal_category())
```

<a id="sym-1662151"></a>

## boost::graph::distributed::fleischer_hendrickson_pinar_strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 950 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::fleischer_hendrickson_pinar_strong_components(const Graph & g,ComponentMap c)
```

AST · строки 950–954

```
953 Возвращает fleischer_hendrickson_pinar_strong_components(g, c, get(vertex_index, g))
```

<a id="sym-1662152"></a>

## boost::strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 964 · function

```
property_traits<ComponentMap>::value_type boost::strong_components(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

Возвращает результат graph::fleischer_hendrickson_pinar_strong_components с аргументами g, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–970

```
969 Возвращает graph::fleischer_hendrickson_pinar_strong_components(g, comp)
```

<a id="sym-1662153"></a>

## boost::strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/strong_components.hpp, строка 974 · function

```
property_traits<ComponentMap>::value_type boost::strong_components(const Graph & g,ComponentMap comp BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

Возвращает результат graph::fleischer_hendrickson_pinar_strong_components с аргументами g, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–979

```
978 Возвращает graph::fleischer_hendrickson_pinar_strong_components(g, comp)
```

<a id="sym-1662154"></a>

## boost::two_bit_color_map::two_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 40 · function

```
boost::two_bit_color_map::two_bit_color_map(std::size_t inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 40–43

```
42 Инициализирует — : inherited(index.process_group(), index.global(), local_map(inital_size, index.base()))
43 Пустое тело функции.
```

<a id="sym-1662155"></a>

## boost::two_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 45 · function

```
inherited & boost::two_bit_color_map::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–45

```
45 Возвращает *this
```

<a id="sym-1662156"></a>

## boost::two_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 46 · function

```
const inherited & boost::two_bit_color_map::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 46–46

```
46 Возвращает *this
```

<a id="sym-1662157"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 51 · function

```
two_bit_color_type boost::get(two_bit_color_map<local_property_map<ProcessGroup,GlobalMap,StorageMap>> const & pm,typename property_traits<GlobalMap>::key_type key)
```

AST · строки 51–56

```
55 Возвращает get(pm.base(), key)
```

<a id="sym-1662158"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 60 · function

```
void boost::put(two_bit_color_map<local_property_map<ProcessGroup,GlobalMap,StorageMap>> const & pm,typename property_traits<GlobalMap>::key_type key,two_bit_color_type value)
```

AST · строки 60–66

```
65 Вызывает put(pm.base(), key, value)
```

<a id="sym-1662159"></a>

## boost::two_bit_color_map::two_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 84 · function

```
boost::two_bit_color_map::two_bit_color_map(std::size_t inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 84–87

```
86 Инициализирует — : inherited(index.process_group(), index.global(), local_map(inital_size, index.base()))
87 Пустое тело функции.
```

<a id="sym-1662160"></a>

## boost::two_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 89 · function

```
inherited & boost::two_bit_color_map::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 89–89

```
89 Возвращает *this
```

<a id="sym-1662161"></a>

## boost::two_bit_color_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 90 · function

```
const inherited & boost::two_bit_color_map::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 90–90

```
90 Возвращает *this
```

<a id="sym-1662162"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 95 · function

```
two_bit_color_type boost::get(two_bit_color_map<parallel::distributed_property_map<ProcessGroup,GlobalMap,two_bit_color_map<StorageMap>>> const & pm,typename property_traits<GlobalMap>::key_type key)
```

Границы Ctags · строки 95–101

```
100 Возвращает get(pm.base(), key)
```

<a id="sym-1662163"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/two_bit_color_map.hpp, строка 105 · function

```
void boost::put(two_bit_color_map<parallel::distributed_property_map<ProcessGroup,GlobalMap,two_bit_color_map<StorageMap>>> const & pm,typename property_traits<GlobalMap>::key_type key,two_bit_color_type value)
```

Границы Ctags · строки 105–112

```
111 Вызывает put(pm.base(), key, value)
```

<a id="sym-1662164"></a>

## boost::graph::distribution_global_index_map::distribution_global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 41 · function

```
boost::graph::distribution_global_index_map::distribution_global_index_map(const Distribution & distribution,const OwnerPropertyMap & owner,const LocalPropertyMap & local)
```

AST · строки 41–44

```
44 Инициализирует — : distribution_(distribution), owner(owner), local(local)
44 Пустое тело функции.
```

<a id="sym-1662165"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 56 · function

```
distribution_global_index_map<Distribution,OwnerPropertyMap,LocalPropertyMap>::value_type boost::graph::get(const distribution_global_index_map<Distribution,OwnerPropertyMap,LocalPropertyMap> & p,typename distribution_global_index_map<Distribution,OwnerPropertyMap,LocalPropertyMap>::key_type x)
```

AST · строки 56–63

```
61 Объявляет — using boost::get;
62 Возвращает p.distribution_.global(get(p.owner, x), get(p.local, x))
```

<a id="sym-1662166"></a>

## boost::graph::make_distribution_global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 71 · function

```
distribution_global_index_map<Distribution,typename property_map<Graph,vertex_owner_t>::const_type,typename property_map<Graph,vertex_local_t>::const_type> boost::graph::make_distribution_global_index_map(const Graph & g,const Distribution & d)
```

AST · строки 71–79

```
73 Операция — typedef distribution_global_index_map< Distribution, typename property_map<Graph, vertex_owner_t>::const_type, typename property_map<Graph, vertex_local_t>::const_type> result_type;
78 Возвращает result_type(d, get(vertex_owner, g), get(vertex_local, g))
```

<a id="sym-1662167"></a>

## boost::graph::stored_global_index_map::stored_global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 90 · function

```
boost::graph::stored_global_index_map::stored_global_index_map(const IndexMap & index_map)
```

AST · строки 90–94

```
90 Инициализирует — : IndexMap(index_map)
93 Вызывает this->set_max_ghost_cells(0)
```

<a id="sym-1662168"></a>

## boost::graph::detail::initialize_global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 103 · function

```
void boost::graph::detail::initialize_global_index_map(const PropertyMap &,ForwardIterator,ForwardIterator)
```

AST · строки 103–105

```
105 Пустое тело функции.
```

<a id="sym-1662169"></a>

## boost::graph::detail::initialize_global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 109 · function

```
void boost::graph::detail::initialize_global_index_map(stored_global_index_map<IndexMap> & p,ForwardIterator first,ForwardIterator last)
```

AST · строки 109–118

```
112 Объявляет — using std::distance;
114 Операция — typedef typename property_traits<IndexMap>::value_type size_t;
116 Объявляет — size_t n = distance(first, last);
117 Цикл — for (size_t i = 0; i < n; ++i, ++first)
117   Вызывает local_put(p, *first, i)
```

<a id="sym-1662170"></a>

## boost::graph::vertex_list_adaptor::vertex_list_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 141 · function

```
boost::graph::vertex_list_adaptor::vertex_list_adaptor(const Graph & g,const GlobalIndexMap & index_map=GlobalIndexMap ())
```

AST · строки 141–153

```
143 Инициализирует — : g(&g), index_map(index_map)
145 Объявляет — using boost::vertices;
147 Вызывает all_vertices_.reset(new std::vector<vertex_descriptor>())
148 Вызывает all_gather(process_group(), vertices(g).first, vertices(g).second, *all_vertices_)
150 Вызывает detail::initialize_global_index_map(this->index_map, all_vertices_->begin(), all_vertices_->end())
```

<a id="sym-1662171"></a>

## boost::graph::vertex_list_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 155 · function

```
const Graph & boost::graph::vertex_list_adaptor::base() const
```

Границы Ctags · строки 155–155

```
155 Возвращает *g
```

<a id="sym-1662172"></a>

## boost::graph::vertex_list_adaptor::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 163 · function

```
process_group_type boost::graph::vertex_list_adaptor::process_group() const
```

AST · строки 163–167

```
165 Объявляет — using boost::graph::parallel::process_group;
166 Возвращает process_group(*g)
```

<a id="sym-1662173"></a>

## boost::graph::vertex_list_adaptor::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 169 · function

```
std::pair<vertex_iterator,vertex_iterator> boost::graph::vertex_list_adaptor::vertices() const
```

AST · строки 169–170

```
170 Возвращает std::make_pair(all_vertices_->begin(), all_vertices_->end())
```

<a id="sym-1662174"></a>

## boost::graph::vertex_list_adaptor::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 172 · function

```
vertices_size_type boost::graph::vertex_list_adaptor::num_vertices() const
```

Возвращает результат all_vertices_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает all_vertices_->size()
```

<a id="sym-1662175"></a>

## boost::graph::vertex_list_adaptor::get_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 174 · function

```
GlobalIndexMap boost::graph::vertex_list_adaptor::get_index_map() const
```

AST · строки 174–174

```
174 Возвращает index_map
```

<a id="sym-1662176"></a>

## boost::graph::make_vertex_list_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 184 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap> boost::graph::make_vertex_list_adaptor(const Graph & g,const GlobalIndexMap & index_map)
```

AST · строки 184–185

```
185 Возвращает vertex_list_adaptor<Graph, GlobalIndexMap>(g, index_map)
```

<a id="sym-1662177"></a>

## boost::graph::make_vertex_list_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 204 · function

```
vertex_list_adaptor<Graph,typename detail::default_global_index_map<Graph>::type> boost::graph::make_vertex_list_adaptor(const Graph & g)
```

AST · строки 204–214

```
206 Операция — typedef typename detail::default_global_index_map<Graph>::type GlobalIndexMap;
208 Операция — typedef typename detail::default_global_index_map<Graph>::distributed_map DistributedMap;
210 Операция — typedef vertex_list_adaptor<Graph, GlobalIndexMap> result_type;
211 Возвращает result_type(g, GlobalIndexMap(DistributedMap(num_vertices(g), get(vertex_index, g))))
```

<a id="sym-1662178"></a>

## boost::graph::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 221 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor boost::graph::source(typename vertex_list_adaptor<Graph,GlobalIndexMap>::edge_descriptor e,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 221–223

```
223 Возвращает source(e, g.base())
```

<a id="sym-1662179"></a>

## boost::graph::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 227 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor boost::graph::target(typename vertex_list_adaptor<Graph,GlobalIndexMap>::edge_descriptor e,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 227–229

```
229 Возвращает target(e, g.base())
```

<a id="sym-1662180"></a>

## boost::graph::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 235 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::out_edge_iterator,typename vertex_list_adaptor<Graph,GlobalIndexMap>::out_edge_iterator> boost::graph::out_edges(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 235–237

```
237 Возвращает out_edges(v, g.base())
```

<a id="sym-1662181"></a>

## boost::graph::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 241 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::degree_size_type boost::graph::out_degree(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 241–243

```
243 Возвращает out_degree(v, g.base())
```

<a id="sym-1662182"></a>

## boost::graph::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 252 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::in_edge_iterator,typename vertex_list_adaptor<Graph,GlobalIndexMap>::in_edge_iterator> boost::graph::in_edges(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 252–254

```
254 Возвращает in_edges(v, g.base())
```

<a id="sym-1662183"></a>

## boost::graph::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 258 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::degree_size_type boost::graph::in_degree(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 258–260

```
260 Возвращает in_degree(v, g.base())
```

<a id="sym-1662184"></a>

## boost::graph::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 264 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::degree_size_type boost::graph::degree(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 264–266

```
266 Возвращает degree(v, g.base())
```

<a id="sym-1662185"></a>

## boost::graph::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 275 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::adjacency_iterator,typename vertex_list_adaptor<Graph,GlobalIndexMap>::adjacency_iterator> boost::graph::adjacent_vertices(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 275–277

```
277 Возвращает adjacent_vertices(v, g.base())
```

<a id="sym-1662186"></a>

## boost::graph::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 287 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_iterator,typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_iterator> boost::graph::vertices(const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

Возвращает результат g.vertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–288

```
288 Возвращает g.vertices()
```

<a id="sym-1662187"></a>

## boost::graph::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 293 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::vertices_size_type boost::graph::num_vertices(const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

Возвращает результат g.num_vertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–294

```
294 Возвращает g.num_vertices()
```

<a id="sym-1662188"></a>

## boost::graph::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 303 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::edge_iterator,typename vertex_list_adaptor<Graph,GlobalIndexMap>::edge_iterator> boost::graph::edges(const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 303–304

```
304 Возвращает edges(g.base())
```

<a id="sym-1662189"></a>

## boost::graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 309 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::edges_size_type boost::graph::num_edges(const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 309–310

```
310 Возвращает num_edges(g.base())
```

<a id="sym-1662190"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 317 · function

```
property_map<Graph,PropertyTag>::type boost::graph::get(PropertyTag p,vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 317–318

```
318 Возвращает get(p, g.base())
```

<a id="sym-1662191"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 322 · function

```
property_map<Graph,PropertyTag>::const_type boost::graph::get(PropertyTag p,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 322–323

```
323 Возвращает get(p, g.base())
```

<a id="sym-1662192"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 329 · function

```
property_traits<typename property_map<Graph,PropertyTag>::type>::value_type boost::graph::get(PropertyTag p,const vertex_list_adaptor<Graph,GlobalIndexMap> & g,typename property_traits<typename property_map<Graph,PropertyTag>::type>::key_type const & x)
```

AST · строки 329–333

```
333 Возвращает get(p, g.base(), x)
```

<a id="sym-1662193"></a>

## boost::graph::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 337 · function

```
void boost::graph::put(PropertyTag p,vertex_list_adaptor<Graph,GlobalIndexMap> & g,typename property_traits<typename property_map<Graph,PropertyTag>::type>::key_type const & x,typename property_traits<typename property_map<Graph,PropertyTag>::type>::value_type const & v)
```

AST · строки 337–344

```
344 Возвращает put(p, g.base(), x, v)
```

<a id="sym-1662194"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 351 · function

```
GlobalIndexMap boost::graph::get(vertex_index_t,const vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

Возвращает результат g.get_index_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–352

```
352 Возвращает g.get_index_map()
```

<a id="sym-1662195"></a>

## boost::graph::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 356 · function

```
vertex_list_adaptor<Graph,GlobalIndexMap>::vertices_size_type boost::graph::get(vertex_index_t,const vertex_list_adaptor<Graph,GlobalIndexMap> & g,typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor x)
```

AST · строки 356–358

```
358 Возвращает get(g.get_index_map(), x)
```

<a id="sym-1662196"></a>

## boost::graph::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/vertex_list_adaptor.hpp, строка 366 · function

```
std::pair<typename vertex_list_adaptor<Graph,GlobalIndexMap>::edge_descriptor,bool> boost::graph::edge(typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor u,typename vertex_list_adaptor<Graph,GlobalIndexMap>::vertex_descriptor v,vertex_list_adaptor<Graph,GlobalIndexMap> & g)
```

AST · строки 366–369

```
369 Возвращает edge(u, v, g.base())
```

<a id="sym-1662197"></a>

## boost::detail::time_stamper_with_vertex_vector::time_stamper_with_vertex_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 34 · function

```
boost::detail::time_stamper_with_vertex_vector::time_stamper_with_vertex_vector(TimeMap timeMap,VertexVector & v,TimeT & t)
```

AST · строки 34–38

```
36 Инициализирует — : timeStamper_(timeMap, t), v_(v)
37 Пустое тело функции.
```

<a id="sym-1662198"></a>

## boost::detail::time_stamper_with_vertex_vector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 41 · function

```
void boost::detail::time_stamper_with_vertex_vector::operator ()(const typename property_traits<TimeMap>::key_type & v,const Graph & g)
```

AST · строки 41–46

```
44 Вызывает timeStamper_(v, g)
45 Записывает в v_[timeStamper_.m_time] значение v
```

<a id="sym-1662199"></a>

## boost::detail::stamp_times_with_vertex_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 58 · function

```
time_stamper_with_vertex_vector<TimeMap,VertexVector,TimeT,Tag> boost::detail::stamp_times_with_vertex_vector(TimeMap timeMap,VertexVector & v,TimeT & t,Tag)
```

AST · строки 58–63

```
61 Возвращает time_stamper_with_vertex_vector< TimeMap, VertexVector, TimeT, Tag >(timeMap, v, t)
```

<a id="sym-1662200"></a>

## boost::detail::dominator_visitor::dominator_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 81 · function

```
boost::detail::dominator_visitor::dominator_visitor(const Graph & g,const Vertex & entry,const IndexMap & indexMap,DomTreePredMap domTreePredMap)
```

AST · строки 81–97

```
83 Инициализирует — : semi_(num_vertices(g)) , ancestor_(num_vertices(g), graph_traits< Graph >::null_vertex()) , samedom_(ancestor_) , best_(semi_) , semiMap_(make_iterator_property_map(semi_.begin(), indexMap)) , ancestorMap_(make_iterator_property_map(ancestor_.begin(), indexMap)) , bestMap_(make_iterator_property_map(best_.begin(), indexMap)) , buckets_(num_vertices(g)) , bucketMap_(make_iterator_property_map(buckets_.begin(), indexMap)) , entry_(entry) , domTreePredMap_(domTreePredMap) , numOfVertices_(num_vertices(g)) , samedomMap(make_iterator_property_map(samedom_.begin(), indexMap))
96 Пустое тело функции.
```

<a id="sym-1662201"></a>

## boost::detail::dominator_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 99 · function

```
void boost::detail::dominator_visitor::operator ()(const Vertex & n,const TimeMap & dfnumMap,const PredMap & parentMap,const Graph & g)
```

AST · строки 99–171

```
102 Если (n == entry_)
103   Завершает вызов без значения
105 Объявляет — const Vertex p(get(parentMap, n));
106 Объявляет — Vertex s(p);
122 Объявляет — typename graph_traits< Graph >::in_edge_iterator inItr, inEnd;
123 Цикл — for (boost::tie(inItr, inEnd) = in_edges(n, g); inItr != inEnd; ++inItr)
126   Объявляет — const Vertex v = source(*inItr, g);
128   Если (get(dfnumMap, v) < 0 || get(dfnumMap, v) >= numOfVertices_)
129     Переходит к следующей итерации — continue;
131   Объявляет — Vertex s2;
132   Если (get(dfnumMap, v) <= get(dfnumMap, n))
133     Записывает в s2 значение v
134   Иначе
135     Записывает в s2 значение get(semiMap_, ancestor_with_lowest_semi_(v, dfnumMap))
137   Если (get(dfnumMap, s2) < get(dfnumMap, s))
138     Записывает в s значение s2
140 Вызывает put(semiMap_, n, s)
144 Вызывает get(bucketMap_, s).push_back(n)
145 Записывает в get(ancestorMap_, n) значение p
146 Записывает в get(bestMap_, n) значение n
158 Объявляет — typename std::vector< Vertex >::iterator buckItr;
159 Цикл — for (buckItr = get(bucketMap_, p).begin(); buckItr != get(bucketMap_, p).end(); ++buckItr)
162   Объявляет — const Vertex v(*buckItr);
163   Объявляет — const Vertex y(ancestor_with_lowest_semi_(v, dfnumMap));
164   Если (get(semiMap_, y) == get(semiMap_, v))
165     Вызывает put(domTreePredMap_, v, p)
166   Иначе
167     Вызывает put(samedomMap, v, y)
170 Вызывает get(bucketMap_, p).clear()
```

<a id="sym-1662202"></a>

## boost::detail::dominator_visitor::ancestor_with_lowest_semi_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 177 · function

```
const Vertex boost::detail::dominator_visitor::ancestor_with_lowest_semi_(const Vertex & v,const TimeMap & dfnumMap)
```

AST · строки 177–194

```
180 Объявляет — const Vertex a(get(ancestorMap_, v));
182 Если (get(ancestorMap_, a) != graph_traits< Graph >::null_vertex())
184   Объявляет — const Vertex b(ancestor_with_lowest_semi_(a, dfnumMap));
186   Вызывает put(ancestorMap_, v, get(ancestorMap_, a))
188   Если (get(dfnumMap, get(semiMap_, b)) < get(dfnumMap, get(semiMap_, get(bestMap_, v))))
190     Вызывает put(bestMap_, v, b)
193 Возвращает get(bestMap_, v)
```

<a id="sym-1662203"></a>

## boost::lengauer_tarjan_dominator_tree_without_dfs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 236 · function

```
void boost::lengauer_tarjan_dominator_tree_without_dfs(const Graph & g,const typename graph_traits<Graph>::vertex_descriptor & entry,const IndexMap & indexMap,TimeMap dfnumMap,PredMap parentMap,VertexVector & verticesByDFNum,DomTreePredMap domTreePredMap)
```

AST · строки 236–279

```
242 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
243 Операция — typedef typename graph_traits< Graph >::vertices_size_type VerticesSizeType;
245 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph >))
247 Объявляет — const VerticesSizeType numOfVertices = num_vertices(g);
248 Если (numOfVertices == 0)
249   Завершает вызов без значения
252 Объявляет — detail::dominator_visitor< Graph, IndexMap, TimeMap, PredMap, DomTreePredMap > visitor(g, entry, indexMap, domTreePredMap);
256 Объявляет — VerticesSizeType i;
257 Цикл — for (i = 0; i < numOfVertices; ++i)
259   Объявляет — const Vertex u(verticesByDFNum[numOfVertices - 1 - i]);
260   Если (u != graph_traits< Graph >::null_vertex())
261     Вызывает visitor(u, dfnumMap, parentMap, g)
266 Цикл — for (i = 0; i < numOfVertices; ++i)
268   Объявляет — const Vertex n(verticesByDFNum[i]);
270   Если (n == entry || n == graph_traits< Graph >::null_vertex())
271     Переходит к следующей итерации — continue;
273   Объявляет — Vertex u = get(visitor.samedomMap, n);
274   Если (u != graph_traits< Graph >::null_vertex())
276     Вызывает put(domTreePredMap, n, get(domTreePredMap, u))
```

<a id="sym-1662204"></a>

## boost::lengauer_tarjan_dominator_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 291 · function

```
void boost::lengauer_tarjan_dominator_tree(const Graph & g,const typename graph_traits<Graph>::vertex_descriptor & entry,const IndexMap & indexMap,TimeMap dfnumMap,PredMap parentMap,VertexVector & verticesByDFNum,DomTreePredMap domTreePredMap)
```

AST · строки 291–319

```
297 Операция — typedef typename graph_traits< Graph >::vertices_size_type VerticesSizeType;
299 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph >))
302 Объявляет — const VerticesSizeType numOfVertices = num_vertices(g);
303 Если (numOfVertices == 0)
304   Завершает вызов без значения
306 Объявляет — VerticesSizeType time = (std::numeric_limits< VerticesSizeType >::max)();
307 Объявляет — std::vector< default_color_type > colors( numOfVertices, color_traits< default_color_type >::white());
309 Вызывает depth_first_visit(g, entry, make_dfs_visitor( make_pair(record_predecessors(parentMap, on_tree_edge()), detail::stamp_times_with_vertex_vector( dfnumMap, verticesByDFNum, time, on_discover_vertex()))), make_iterator_property_map(colors.begin(), indexMap))
317 Вызывает lengauer_tarjan_dominator_tree_without_dfs(g, entry, indexMap, dfnumMap, parentMap, verticesByDFNum, domTreePredMap)
```

<a id="sym-1662205"></a>

## boost::lengauer_tarjan_dominator_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 328 · function

```
void boost::lengauer_tarjan_dominator_tree(const Graph & g,const typename graph_traits<Graph>::vertex_descriptor & entry,DomTreePredMap domTreePredMap)
```

AST · строки 328–362

```
333 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
334 Операция — typedef typename graph_traits< Graph >::vertices_size_type VerticesSizeType;
335 Операция — typedef typename property_map< Graph, vertex_index_t >::const_type IndexMap;
336 Операция — typedef iterator_property_map< typename std::vector< VerticesSizeType >::iterator, IndexMap > TimeMap;
339 Операция — typedef iterator_property_map< typename std::vector< Vertex >::iterator, IndexMap > PredMap;
344 Объявляет — const VerticesSizeType numOfVertices = num_vertices(g);
345 Если (numOfVertices == 0)
346   Завершает вызов без значения
348 Объявляет — const IndexMap indexMap = get(vertex_index, g);
350 Объявляет — std::vector< VerticesSizeType > dfnum(numOfVertices, 0);
351 Объявляет — TimeMap dfnumMap(make_iterator_property_map(dfnum.begin(), indexMap));
353 Объявляет — std::vector< Vertex > parent( numOfVertices, graph_traits< Graph >::null_vertex());
355 Объявляет — PredMap parentMap(make_iterator_property_map(parent.begin(), indexMap));
357 Объявляет — std::vector< Vertex > verticesByDFNum(parent);
360 Вызывает lengauer_tarjan_dominator_tree(g, entry, indexMap, dfnumMap, parentMap, verticesByDFNum, domTreePredMap)
```

<a id="sym-1662206"></a>

## boost::iterative_bit_vector_dominator_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 370 · function

```
void boost::iterative_bit_vector_dominator_tree(const Graph & g,const typename graph_traits<Graph>::vertex_descriptor & entry,const IndexMap & indexMap,DomTreePredMap domTreePredMap)
```

AST · строки 370–469

```
374 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
375 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertexItr;
376 Операция — typedef typename graph_traits< Graph >::vertices_size_type VerticesSizeType;
377 Операция — typedef iterator_property_map< typename std::vector< std::set< Vertex > >::iterator, IndexMap > vertexSetMap;
381 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph >))
385 Объявляет — const VerticesSizeType numOfVertices = num_vertices(g);
386 Если (numOfVertices == 0)
387   Завершает вызов без значения
389 Объявляет — vertexItr vi, viend;
390 Записывает в boost::tie(vi, viend) значение vertices(g)
391 Объявляет — const std::set< Vertex > N(vi, viend);
393 Объявляет — bool change = true;
395 Объявляет — std::vector< std::set< Vertex > > dom(numOfVertices, N);
396 Объявляет — vertexSetMap domMap(make_iterator_property_map(dom.begin(), indexMap));
397 Вызывает get(domMap, entry).clear()
398 Вызывает get(domMap, entry).insert(entry)
400 Цикл с условием — while (change)
402   Записывает в change значение false
403   Цикл — for (boost::tie(vi, viend) = vertices(g); vi != viend; ++vi)
405     Если (*vi == entry)
406       Переходит к следующей итерации — continue;
408     Объявляет — std::set< Vertex > T(N);
410     Объявляет — typename graph_traits< Graph >::in_edge_iterator inItr, inEnd;
411     Цикл — for (boost::tie(inItr, inEnd) = in_edges(*vi, g); inItr != inEnd; ++inItr)
414       Объявляет — const Vertex p = source(*inItr, g);
416       Объявляет — std::set< Vertex > tempSet;
417       Вызывает std::set_intersection(T.begin(), T.end(), get(domMap, p).begin(), get(domMap, p).end(), std::inserter(tempSet, tempSet.begin()))
420       Вызывает T.swap(tempSet)
423     Вызывает T.insert(*vi)
424     Если (T != get(domMap, *vi))
426       Записывает в change значение true
427       Вызывает get(domMap, *vi).swap(T)
433 Цикл — for (boost::tie(vi, viend) = vertices(g); vi != viend; ++vi)
434   Вызывает get(domMap, *vi).erase(*vi)
436 Объявляет — Graph domTree(numOfVertices);
438 Цикл — for (boost::tie(vi, viend) = vertices(g); vi != viend; ++vi)
440   Если (*vi == entry)
441     Переходит к следующей итерации — continue;
444   Объявляет — const std::set< Vertex > tempSet(get(domMap, *vi));
445   Объявляет — typename std::set< Vertex >::const_iterator s;
446   Цикл — for (s = tempSet.begin(); s != tempSet.end(); ++s)
448     Объявляет — typename std::set< Vertex >::iterator t;
449     Цикл — for (t = get(domMap, *vi).begin(); t != get(domMap, *vi).end();)
451       Объявляет — typename std::set< Vertex >::iterator old_t = t;
452       Операция — ++t
453       Если (*old_t == *s)
454         Переходит к следующей итерации — continue;
455       Если (get(domMap, *s).find(*old_t) != get(domMap, *s).end())
456         Вызывает get(domMap, *vi).erase(old_t)
461 Цикл — for (boost::tie(vi, viend) = vertices(g); vi != viend; ++vi)
463   Если (*vi != entry && get(domMap, *vi).size() == 1)
465     Объявляет — Vertex temp = *get(domMap, *vi).begin();
466     Вызывает put(domTreePredMap, *vi, temp)
```

<a id="sym-1662207"></a>

## boost::iterative_bit_vector_dominator_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dominator_tree.hpp, строка 472 · function

```
void boost::iterative_bit_vector_dominator_tree(const Graph & g,const typename graph_traits<Graph>::vertex_descriptor & entry,DomTreePredMap domTreePredMap)
```

AST · строки 472–480

```
476 Объявляет — typename property_map< Graph, vertex_index_t >::const_type indexMap = get(vertex_index, g);
479 Вызывает iterative_bit_vector_dominator_tree(g, entry, indexMap, domTreePredMap)
```

<a id="sym-1662208"></a>

## boost::eccentricity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 18 · function

```
property_traits<DistanceMap>::value_type boost::eccentricity(const Graph & g,DistanceMap dist,Combinator combine)
```

AST · строки 18–27

```
21 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
22 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
23 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
24 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
26 Возвращает detail::combine_distances(g, dist, combine, Distance(0))
```

<a id="sym-1662209"></a>

## boost::eccentricity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 30 · function

```
property_traits<DistanceMap>::value_type boost::eccentricity(const Graph & g,DistanceMap dist)
```

AST · строки 30–39

```
33 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
34 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
35 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
36 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
38 Возвращает eccentricity(g, dist, detail::maximize< Distance >())
```

<a id="sym-1662210"></a>

## boost::all_eccentricities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 44 · function

```
std::pair<typename property_traits<EccentricityMap>::value_type,typename property_traits<EccentricityMap>::value_type> boost::all_eccentricities(const Graph & g,const DistanceMatrix & dist,EccentricityMap ecc)
```

AST с фрагментами · строки 44–75

```
47 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
48 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
49 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
50 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMatrix, Vertex >))
52 Операция — typedef typename property_traits< DistanceMatrix >::value_type DistanceMap;
53 Вызывает BOOST_CONCEPT_ASSERT( (WritablePropertyMapConcept< EccentricityMap, Vertex >))
55 Операция — typedef typename property_traits< EccentricityMap >::value_type Eccentricity;
57 Вызывает BOOST_USING_STD_MIN()
58 Вызывает BOOST_USING_STD_MAX()
60 Объявляет — Eccentricity r = numeric_values< Eccentricity >::infinity(), d = numeric_values< Eccentricity >::zero();
62 Объявляет — VertexIterator i, end;
63 Записывает в boost::tie(i, end) значение vertices(g)
64 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
66   Объявляет — DistanceMap dm = get(dist, *i);
67   Объявляет — Eccentricity e = eccentricity(g, dm);
68   Вызывает put(ecc, *i, e)
71   Обновляет r операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(r, e)
72   Обновляет d операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION(d, e)
74 Возвращает std::make_pair(r, d)
```

<a id="sym-1662211"></a>

## boost::radius_and_diameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 80 · function

```
std::pair<typename property_traits<EccentricityMap>::value_type,typename property_traits<EccentricityMap>::value_type> boost::radius_and_diameter(const Graph & g,EccentricityMap ecc)
```

AST с фрагментами · строки 80–103

```
82 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
83 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
84 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
85 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< EccentricityMap, Vertex >))
87 Операция — typedef typename property_traits< EccentricityMap >::value_type Eccentricity;
89 Вызывает BOOST_USING_STD_MIN()
90 Вызывает BOOST_USING_STD_MAX()
92 Объявляет — VertexIterator i, end;
93 Записывает в boost::tie(i, end) значение vertices(g)
94 Объявляет — Eccentricity radius = get(ecc, *i);
95 Объявляет — Eccentricity diameter = get(ecc, *i);
96 Цикл — for (i = boost::next(i); i != end; ++i)
98   Объявляет — Eccentricity cur = get(ecc, *i);
99   Обновляет radius операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(radius, cur)
100   Обновляет diameter операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION(diameter, cur)
102 Возвращает std::make_pair(radius, diameter)
```

<a id="sym-1662212"></a>

## boost::radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 106 · function

```
property_traits<EccentricityMap>::value_type boost::radius(const Graph & g,EccentricityMap ecc)
```

AST · строки 106–110

```
109 Возвращает radius_and_diameter(g, ecc).first
```

<a id="sym-1662213"></a>

## boost::diameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/eccentricity.hpp, строка 113 · function

```
property_traits<EccentricityMap>::value_type boost::diameter(const Graph & g,EccentricityMap ecc)
```

AST · строки 113–117

```
116 Возвращает radius_and_diameter(g, ecc).second
```

<a id="sym-1662214"></a>

## boost::detail::is_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 32 · function

```
bool boost::detail::is_free(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor u,typename boost::property_traits<ColorMap>::value_type free_color)
```

AST · строки 32–47

```
36 Операция — typedef typename boost::property_traits< ColorMap >::value_type color_t;
37 Если (free_color == (std::numeric_limits< color_t >::max)())
38   Возвращает false
39 Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
46 Возвращает true
```

<a id="sym-1662215"></a>

## boost::detail::maximal_fan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 51 · function

```
std::vector<typename boost::graph_traits<Graph>::vertex_descriptor> boost::detail::maximal_fan(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor x,typename boost::graph_traits<Graph>::vertex_descriptor y)
```

AST · строки 51–75

```
55 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_t;
57 Объявляет — std::vector< vertex_t > fan;
58 Вызывает fan.push_back(y)
59 Объявляет — bool extended;
60 Тело цикла — do
62   Записывает в extended значение false
63   Вложенное определение — BGL_FORALL_OUTEDGES_T(x, e, g, Graph)
60 Условие продолжения — (extended)
74 Возвращает fan
```

<a id="sym-1662216"></a>

## boost::detail::find_free_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 77 · function

```
boost::property_traits<ColorMap>::value_type boost::detail::find_free_color(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor u)
```

AST · строки 77–85

```
81 Объявляет — typename boost::property_traits< ColorMap >::value_type c = 0;
82 Цикл с условием — while (!is_free(g, color, u, c))
83   Операция — c++
84 Возвращает c
```

<a id="sym-1662217"></a>

## boost::detail::invert_cd_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 88 · function

```
void boost::detail::invert_cd_path(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor x,typename boost::graph_traits<Graph>::edge_descriptor eold,typename boost::property_traits<ColorMap>::value_type c,typename boost::property_traits<ColorMap>::value_type d)
```

AST · строки 88–103

```
94 Вызывает put(color, eold, d)
95 Вложенное определение — BGL_FORALL_OUTEDGES_T(x, e, g, Graph)
```

<a id="sym-1662218"></a>

## boost::detail::invert_cd_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 106 · function

```
void boost::detail::invert_cd_path(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor x,typename boost::property_traits<ColorMap>::value_type c,typename boost::property_traits<ColorMap>::value_type d)
```

AST · строки 106–119

```
111 Вложенное определение — BGL_FORALL_OUTEDGES_T(x, e, g, Graph)
```

<a id="sym-1662219"></a>

## boost::detail::rotate_fan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 122 · function

```
void boost::detail::rotate_fan(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::vertex_descriptor x,ForwardIterator begin,ForwardIterator end)
```

AST · строки 122–138

```
126 Операция — typedef typename boost::graph_traits< Graph >::edge_descriptor edge_t;
127 Если (begin == end)
129   Завершает вызов без значения
131 Объявляет — edge_t previous = edge(x, *begin, g).first;
132 Цикл — for (begin++; begin != end; begin++)
134   Объявляет — edge_t current = edge(x, *begin, g).first;
135   Вызывает put(color, previous, get(color, current))
136   Записывает в previous значение current
```

<a id="sym-1662220"></a>

## boost::detail::find_free_in_fan::find_free_in_fan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 143 · function

```
boost::detail::find_free_in_fan::find_free_in_fan(const Graph & graph,const ColorMap color,typename boost::property_traits<ColorMap>::value_type d)
```

AST · строки 143–147

```
145 Инициализирует — : graph(graph), color(color), d(d)
146 Пустое тело функции.
```

<a id="sym-1662221"></a>

## boost::detail::find_free_in_fan::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 148 · function

```
bool boost::detail::find_free_in_fan::operator ()(const typename boost::graph_traits<Graph>::vertex_descriptor u) const
```

Возвращает результат is_free с аргументами graph, color, u, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–153

```
152 Возвращает is_free(graph, color, u, d)
```

<a id="sym-1662222"></a>

## boost::color_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 163 · function

```
boost::property_traits<ColorMap>::value_type boost::color_edge(const Graph & g,ColorMap color,typename boost::graph_traits<Graph>::edge_descriptor e)
```

AST · строки 163–181

```
167 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_t;
168 Операция — typedef typename boost::property_traits< ColorMap >::value_type color_t;
169 Операция — typedef typename std::vector< vertex_t >::iterator fan_iterator;
170 Объявляет — using namespace detail;
171 Объявляет — vertex_t x = source(e, g), y = target(e, g);
172 Объявляет — std::vector< vertex_t > fan = maximal_fan(g, color, x, y);
173 Объявляет — color_t c = find_free_color(g, color, x);
174 Объявляет — color_t d = find_free_color(g, color, fan.back());
175 Вызывает invert_cd_path(g, color, x, c, d)
176 Объявляет — fan_iterator w = std::find_if(fan.begin(), fan.end(), find_free_in_fan< Graph, ColorMap >(g, color, d));
178 Вызывает rotate_fan(g, color, x, fan.begin(), w + 1)
179 Вызывает put(color, edge(x, *w, g).first, d)
180 Возвращает (std::max)(c, d)
```

<a id="sym-1662223"></a>

## boost::edge_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_coloring.hpp, строка 184 · function

```
boost::property_traits<ColorMap>::value_type boost::edge_coloring(const Graph & g,ColorMap color)
```

AST · строки 184–198

```
187 Операция — typedef typename boost::property_traits< ColorMap >::value_type color_t;
188 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph)
192 Объявляет — color_t colors = 0;
193 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph)
197 Возвращает colors
```

<a id="sym-1662224"></a>

## boost::detail::min_degree_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_connectivity.hpp, строка 31 · function

```
std::pair<typename graph_traits<Graph>::vertex_descriptor,typename graph_traits<Graph>::degree_size_type> boost::detail::min_degree_vertex(Graph & g)
```

AST · строки 31–46

```
33 Операция — typedef graph_traits< Graph > Traits;
34 Объявляет — typename Traits::vertex_descriptor p;
35 Операция — typedef typename Traits::degree_size_type size_type;
36 Объявляет — size_type delta = (std::numeric_limits< size_type >::max)();
38 Объявляет — typename Traits::vertex_iterator i, iend;
39 Цикл — for (boost::tie(i, iend) = vertices(g); i != iend; ++i)
40   Если (degree(*i, g) < delta)
42     Записывает в delta значение degree(*i, g)
43     Записывает в p значение *i
45 Возвращает std::make_pair(p, delta)
```

<a id="sym-1662225"></a>

## boost::detail::neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_connectivity.hpp, строка 49 · function

```
void boost::detail::neighbors(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,OutputIterator result)
```

AST · строки 49–56

```
53 Объявляет — typename graph_traits< Graph >::adjacency_iterator ai, aend;
54 Цикл — for (boost::tie(ai, aend) = adjacent_vertices(u, g); ai != aend; ++ai)
55   Записывает в *result++ значение *ai
```

<a id="sym-1662226"></a>

## boost::detail::neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_connectivity.hpp, строка 59 · function

```
void boost::detail::neighbors(const Graph & g,VertexIterator first,VertexIterator last,OutputIterator result)
```

AST · строки 59–64

```
62 Цикл — for (; first != last; ++first)
63   Вызывает neighbors(g, *first, result)
```

<a id="sym-1662227"></a>

## boost::edge_connectivity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_connectivity.hpp, строка 70 · function

```
graph_traits<VertexListGraph>::degree_size_type boost::edge_connectivity(VertexListGraph & g,OutputIterator disconnecting_set)
```

AST · строки 70–184

```
75 Операция — typedef graph_traits< VertexListGraph > Traits;
76 Операция — typedef typename Traits::vertex_iterator vertex_iterator;
77 Операция — typedef typename Traits::edge_iterator edge_iterator;
78 Операция — typedef typename Traits::out_edge_iterator out_edge_iterator;
79 Операция — typedef typename Traits::vertex_descriptor vertex_descriptor;
80 Операция — typedef typename Traits::degree_size_type degree_size_type;
81 Операция — typedef color_traits< default_color_type > Color;
83 Операция — typedef adjacency_list_traits< vecS, vecS, directedS > Tr;
84 Операция — typedef typename Tr::edge_descriptor Tr_edge_desc;
85 Операция — typedef adjacency_list< vecS, vecS, directedS, no_property, property< edge_capacity_t, degree_size_type, property< edge_residual_capacity_t, degree_size_type, property< edge_reverse_t, Tr_edge_desc > > > > FlowGraph;
90 Операция — typedef typename graph_traits< FlowGraph >::edge_descriptor edge_descriptor;
94 Объявляет — vertex_descriptor u, v, p, k;
95 Объявляет — edge_descriptor e1, e2;
96 Объявляет — bool inserted;
97 Объявляет — vertex_iterator vi, vi_end;
98 Объявляет — edge_iterator ei, ei_end;
99 Объявляет — degree_size_type delta, alpha_star, alpha_S_k;
100 Объявляет — std::set< vertex_descriptor > S, neighbor_S;
101 Объявляет — std::vector< vertex_descriptor > S_star, non_neighbor_S;
102 Объявляет — std::vector< default_color_type > color(num_vertices(g));
103 Объявляет — std::vector< edge_descriptor > pred(num_vertices(g));
107 Объявляет — FlowGraph flow_g(num_vertices(g));
109 Объявляет — typename property_map< FlowGraph, edge_capacity_t >::type cap = get(edge_capacity, flow_g);
111 Объявляет — typename property_map< FlowGraph, edge_residual_capacity_t >::type res_cap = get(edge_residual_capacity, flow_g);
113 Объявляет — typename property_map< FlowGraph, edge_reverse_t >::type rev_edge = get(edge_reverse, flow_g);
116 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
118   Операция — u = source(*ei, g), v = target(*ei, g)
119   Записывает в boost::tie(e1, inserted) значение add_edge(u, v, flow_g)
120   Записывает в cap[e1] значение 1
121   Записывает в boost::tie(e2, inserted) значение add_edge(v, u, flow_g)
122   Записывает в cap[e2] значение 1
123   Записывает в rev_edge[e1] значение e2
124   Записывает в rev_edge[e2] значение e1
130 Записывает в boost::tie(p, delta) значение detail::min_degree_vertex(g)
131 Вызывает S_star.push_back(p)
132 Записывает в alpha_star значение delta
133 Вызывает S.insert(p)
134 Вызывает neighbor_S.insert(p)
135 Вызывает detail::neighbors( g, S.begin(), S.end(), std::inserter(neighbor_S, neighbor_S.begin()))
138 Записывает в boost::tie(vi, vi_end) значение vertices(g)
139 Вызывает std::set_difference(vi, vi_end, neighbor_S.begin(), neighbor_S.end(), std::back_inserter(non_neighbor_S))
142 Цикл с условием — while (!non_neighbor_S.empty())
144   Записывает в k значение non_neighbor_S.front()
146   Записывает в alpha_S_k значение edmonds_karp_max_flow( flow_g, p, k, cap, res_cap, rev_edge, &color[0], &pred[0])
149   Если (alpha_S_k < alpha_star)
151     Записывает в alpha_star значение alpha_S_k
152     Вызывает S_star.clear()
153     Цикл — for (boost::tie(vi, vi_end) = vertices(flow_g); vi != vi_end; ++vi)
154       Если (color[*vi] != Color::white())
155         Вызывает S_star.push_back(*vi)
157   Вызывает S.insert(k)
158   Вызывает neighbor_S.insert(k)
159   Вызывает detail::neighbors(g, k, std::inserter(neighbor_S, neighbor_S.begin()))
160   Вызывает non_neighbor_S.clear()
161   Записывает в boost::tie(vi, vi_end) значение vertices(g)
162   Вызывает std::set_difference(vi, vi_end, neighbor_S.begin(), neighbor_S.end(), std::back_inserter(non_neighbor_S))
167 Объявляет — std::vector< bool > in_S_star(num_vertices(g), false);
168 Объявляет — typename std::vector< vertex_descriptor >::iterator si;
169 Цикл — for (si = S_star.begin(); si != S_star.end(); ++si)
170   Записывает в in_S_star[*si] значение true
172 Объявляет — degree_size_type c = 0;
173 Цикл — for (si = S_star.begin(); si != S_star.end(); ++si)
175   Объявляет — out_edge_iterator ei, ei_end;
176   Цикл — for (boost::tie(ei, ei_end) = out_edges(*si, g); ei != ei_end; ++ei)
177     Если (!in_S_star[target(*ei, g)])
179       Записывает в *disconnecting_set++ значение *ei
180       Операция — ++c
183 Возвращает c
```

<a id="sym-1662228"></a>

## boost::edge_list_impl::edge_descriptor::edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 60 · function

```
boost::edge_list_impl::edge_descriptor::edge_descriptor()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1662229"></a>

## boost::edge_list_impl::edge_descriptor::edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 61 · function

```
boost::edge_list_impl::edge_descriptor::edge_descriptor(EdgeIter p,edge_id id)
```

AST · строки 61–61

```
61 Инициализирует — : _ptr(p), _id(id)
61 Пустое тело функции.
```

<a id="sym-1662230"></a>

## boost::edge_list_impl::edge_descriptor::operator edge_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 62 · function

```
boost::edge_list_impl::edge_descriptor::operator edge_id()
```

Границы Ctags · строки 62–62

```
62 Возвращает _id
```

<a id="sym-1662231"></a>

## boost::edge_list_impl::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 76 · function

```
boost::edge_list_impl::edge_iterator::edge_iterator()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1662232"></a>

## boost::edge_list_impl::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 77 · function

```
boost::edge_list_impl::edge_iterator::edge_iterator(EdgeIter iter)
```

AST · строки 77–77

```
77 Инициализирует — : _iter(iter), _i(0)
77 Пустое тело функции.
```

<a id="sym-1662233"></a>

## boost::edge_list_impl::edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 78 · function

```
E boost::edge_list_impl::edge_iterator::operator *()
```

Возвращает результат E с аргументами _iter, _i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает E(_iter, _i)
```

<a id="sym-1662234"></a>

## boost::edge_list_impl::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 79 · function

```
self & boost::edge_list_impl::edge_iterator::operator ++()
```

Границы Ctags · строки 79–84

```
81 Операция — ++_iter
82 Операция — ++_i
83 Возвращает *this
```

<a id="sym-1662235"></a>

## boost::edge_list_impl::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 85 · function

```
self boost::edge_list_impl::edge_iterator::operator ++(int)
```

AST · строки 85–90

```
87 Объявляет — self t = *this;
88 Операция — ++(*this)
89 Возвращает t
```

<a id="sym-1662236"></a>

## boost::edge_list_impl::edge_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 91 · function

```
bool boost::edge_list_impl::edge_iterator::operator ==(const self & x)
```

Результат определяет оператор == для левого операнда _iter и правого операнда x._iter.

AST · строки 91–91

```
91 Возвращает _iter == x._iter
```

<a id="sym-1662237"></a>

## boost::edge_list_impl::edge_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 92 · function

```
bool boost::edge_list_impl::edge_iterator::operator !=(const self & x)
```

Результат определяет оператор != для левого операнда _iter и правого операнда x._iter.

AST · строки 92–92

```
92 Возвращает _iter != x._iter
```

<a id="sym-1662238"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 105 · function

```
boost::edges(const edge_list_impl<G,EI,T,D> & g_)
```

AST · строки 105–110

```
107 Объявляет — const G& g = static_cast< const G& >(g_);
108 Операция — typedef typename edge_list_impl< G, EI, T, D >::edge_iterator edge_iterator;
109 Возвращает std::make_pair(edge_iterator(g._first), edge_iterator(g._last))
```

<a id="sym-1662239"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 112 · function

```
edge_list_impl<G,EI,T,D>::vertex_descriptor boost::source(typename edge_list_impl<G,EI,T,D>::edge_descriptor e,const edge_list_impl<G,EI,T,D> &)
```

AST · строки 112–117

```
116 Возвращает (*e._ptr).first
```

<a id="sym-1662240"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 119 · function

```
edge_list_impl<G,EI,T,D>::vertex_descriptor boost::target(typename edge_list_impl<G,EI,T,D>::edge_descriptor e,const edge_list_impl<G,EI,T,D> &)
```

AST · строки 119–124

```
123 Возвращает (*e._ptr).second
```

<a id="sym-1662241"></a>

## boost::el_edge_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 136 · function

```
value_type boost::el_edge_property_map::operator [](key_type e) const
```

AST · строки 136–136

```
136 Возвращает e._i
```

<a id="sym-1662242"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 154 · function

```
property_map<edge_list_impl<G,EI,T,D>,edge_index_t>::type boost::get(edge_index_t,const edge_list_impl<G,EI,T,D> &)
```

AST · строки 154–160

```
157 Операция — typedef typename property_map< edge_list_impl< G, EI, T, D >, edge_index_t >::type EdgeIndexMap;
159 Возвращает EdgeIndexMap()
```

<a id="sym-1662243"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 163 · function

```
D boost::get(edge_index_t,const edge_list_impl<G,EI,T,D> &,typename edge_list_impl<G,EI,T,D>::edge_descriptor e)
```

AST · строки 163–167

```
166 Возвращает e._i
```

<a id="sym-1662244"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 196 · function

```
boost::edges(const edge_list_impl_ra<G,EI,T,D> & g_)
```

AST · строки 196–202

```
198 Объявляет — const G& g = static_cast< const G& >(g_);
199 Операция — typedef typename edge_list_impl_ra< G, EI, T, D >::edge_iterator edge_iterator;
201 Возвращает std::make_pair(edge_iterator(0), edge_iterator(g._last - g._first))
```

<a id="sym-1662245"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 204 · function

```
edge_list_impl_ra<G,EI,T,D>::vertex_descriptor boost::source(typename edge_list_impl_ra<G,EI,T,D>::edge_descriptor e,const edge_list_impl_ra<G,EI,T,D> & g_)
```

AST · строки 204–210

```
208 Объявляет — const G& g = static_cast< const G& >(g_);
209 Возвращает g._first[e].first
```

<a id="sym-1662246"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 212 · function

```
edge_list_impl_ra<G,EI,T,D>::vertex_descriptor boost::target(typename edge_list_impl_ra<G,EI,T,D>::edge_descriptor e,const edge_list_impl_ra<G,EI,T,D> & g_)
```

AST · строки 212–218

```
216 Объявляет — const G& g = static_cast< const G& >(g_);
217 Возвращает g._first[e].second
```

<a id="sym-1662247"></a>

## boost::el_ra_edge_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 229 · function

```
value_type boost::el_ra_edge_property_map::operator [](key_type e) const
```

AST · строки 229–229

```
229 Возвращает e
```

<a id="sym-1662248"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 246 · function

```
property_map<edge_list_impl_ra<G,EI,T,D>,edge_index_t>::type boost::get(edge_index_t,const edge_list_impl_ra<G,EI,T,D> &)
```

AST · строки 246–251

```
248 Операция — typedef typename property_map< edge_list_impl_ra< G, EI, T, D >, edge_index_t >::type EdgeIndexMap;
250 Возвращает EdgeIndexMap()
```

<a id="sym-1662249"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 254 · function

```
D boost::get(edge_index_t,const edge_list_impl_ra<G,EI,T,D> &,typename edge_list_impl_ra<G,EI,T,D>::edge_descriptor e)
```

AST · строки 254–258

```
257 Возвращает e
```

<a id="sym-1662250"></a>

## boost::edge_list::edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 301 · function

```
boost::edge_list::edge_list(EdgeIter first,EdgeIter last)
```

AST · строки 301–304

```
301 Инициализирует — : _first(first), _last(last)
303 Записывает в m_num_edges значение std::distance(first, last)
```

<a id="sym-1662251"></a>

## boost::edge_list::edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 305 · function

```
boost::edge_list::edge_list(EdgeIter first,EdgeIter last,edges_size_type E)
```

AST · строки 305–308

```
306 Инициализирует — : _first(first), _last(last), m_num_edges(E)
307 Пустое тело функции.
```

<a id="sym-1662252"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 315 · function

```
std::size_t boost::num_edges(const edge_list<EdgeIter,T,D,Cat> & el)
```

AST · строки 315–318

```
317 Возвращает el.m_num_edges
```

<a id="sym-1662253"></a>

## boost::make_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edge_list.hpp, строка 322 · function

```
edge_list<EdgeIter> boost::make_edge_list(EdgeIter first,EdgeIter last)
```

AST · строки 322–325

```
324 Возвращает edge_list< EdgeIter >(first, last)
```

<a id="sym-1662254"></a>

## boost::detail::residual_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 35 · function

```
filtered_graph<Graph,is_residual_edge<ResCapMap>> boost::detail::residual_graph(Graph & g,ResCapMap residual_capacity)
```

AST · строки 35–40

```
38 Возвращает filtered_graph< Graph, is_residual_edge< ResCapMap > >( g, is_residual_edge< ResCapMap >(residual_capacity))
```

<a id="sym-1662255"></a>

## boost::detail::augment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 44 · function

```
void boost::detail::augment(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,PredEdgeMap p,ResCapMap residual_capacity,RevEdgeMap reverse_edge)
```

AST с фрагментами · строки 44–75

```
49 Объявляет — typename graph_traits< Graph >::edge_descriptor e;
50 Объявляет — typename graph_traits< Graph >::vertex_descriptor u;
51 Операция — typedef typename property_traits< ResCapMap >::value_type FlowValue;
54 Объявляет — FlowValue delta = (std::numeric_limits< FlowValue >::max)();
55 Записывает в e значение get(p, sink)
56 Тело цикла — do
58   Вызывает BOOST_USING_STD_MIN()
59   Обновляет delta операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( delta, get(residual_capacity, e))
61   Записывает в u значение source(e, g)
62   Записывает в e значение get(p, u)
56 Условие продолжения — (u != src)
66 Записывает в e значение get(p, sink)
67 Тело цикла — do
69   Вызывает put(residual_capacity, e, get(residual_capacity, e) - delta)
70   Вызывает put(residual_capacity, get(reverse_edge, e), get(residual_capacity, get(reverse_edge, e)) + delta)
72   Записывает в u значение source(e, g)
73   Записывает в e значение get(p, u)
67 Условие продолжения — (u != src)
```

<a id="sym-1662256"></a>

## boost::edmonds_karp_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 81 · function

```
property_traits<CapacityEdgeMap>::value_type boost::edmonds_karp_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,CapacityEdgeMap cap,ResidualCapacityEdgeMap res,ReverseEdgeMap rev,ColorMap color,PredEdgeMap pred)
```

AST · строки 81–112

```
87 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
88 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
89 Операция — typedef color_traits< ColorValue > Color;
91 Объявляет — typename graph_traits< Graph >::vertex_iterator u_iter, u_end;
92 Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, e_end;
93 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
94   Цикл — for (boost::tie(ei, e_end) = out_edges(*u_iter, g); ei != e_end; ++ei)
95     Вызывает put(res, *ei, get(cap, *ei))
97 Вызывает put(color, sink, Color::gray())
98 Цикл с условием — while (get(color, sink) != Color::white())
100   Объявляет — boost::queue< vertex_t > Q;
101   Вызывает breadth_first_search(detail::residual_graph(g, res), src, Q, make_bfs_visitor(record_edge_predecessors(pred, on_tree_edge())), color)
104   Если (get(color, sink) != Color::white())
105     Вызывает detail::augment(g, src, sink, pred, res, rev)
108 Объявляет — typename property_traits< CapacityEdgeMap >::value_type flow = 0;
109 Цикл — for (boost::tie(ei, e_end) = out_edges(src, g); ei != e_end; ++ei)
110   Обновляет flow операцией += с (get(cap, *ei) - get(res, *ei))
111 Возвращает flow
```

<a id="sym-1662257"></a>

## boost::detail::edmonds_karp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 123 · function

```
edge_capacity_value<Graph,P,T,R>::type boost::detail::edmonds_karp_dispatch2::apply(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,PredMap pred,const bgl_named_params<P,T,R> & params,ColorMap color)
```

AST · строки 123–137

```
129 Возвращает edmonds_karp_max_flow(g, src, sink, choose_const_pmap( get_param(params, edge_capacity), g, edge_capacity), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap( get_param(params, edge_reverse), g, edge_reverse), color, pred)
```

<a id="sym-1662258"></a>

## boost::detail::edmonds_karp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 142 · function

```
edge_capacity_value<Graph,P,T,R>::type boost::detail::edmonds_karp_dispatch2::apply(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,PredMap pred,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 142–166

```
148 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
150 Объявляет — size_type n = is_default_param(get_param(params, vertex_color)) ? num_vertices(g) : 1;
153 Объявляет — std::vector< default_color_type > color_vec(n);
154 Возвращает edmonds_karp_max_flow(g, src, sink, choose_const_pmap( get_param(params, edge_capacity), g, edge_capacity), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap( get_param(params, edge_reverse), g, edge_reverse), make_iterator_property_map(color_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), color_vec[0]), pred)
```

<a id="sym-1662259"></a>

## boost::detail::edmonds_karp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 176 · function

```
edge_capacity_value<Graph,P,T,R>::type boost::detail::edmonds_karp_dispatch1::apply(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,const bgl_named_params<P,T,R> & params,PredMap pred)
```

AST · строки 176–185

```
181 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params< P, T, R > >::type C;
183 Возвращает edmonds_karp_dispatch2< C >::apply( g, src, sink, pred, params, get_param(params, vertex_color))
```

<a id="sym-1662260"></a>

## boost::detail::edmonds_karp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 191 · function

```
edge_capacity_value<Graph,P,T,R>::type boost::detail::edmonds_karp_dispatch1::apply(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 191–214

```
196 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
198 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
200 Объявляет — size_type n = is_default_param(get_param(params, vertex_predecessor)) ? num_vertices(g) : 1;
204 Объявляет — std::vector< edge_descriptor > pred_vec(n);
206 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params< P, T, R > >::type C;
208 Возвращает edmonds_karp_dispatch2< C >::apply(g, src, sink, make_iterator_property_map(pred_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), pred_vec[0]), params, get_param(params, vertex_color))
```

<a id="sym-1662261"></a>

## boost::edmonds_karp_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 221 · function

```
detail::edge_capacity_value<Graph,P,T,R>::type boost::edmonds_karp_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,const bgl_named_params<P,T,R> & params)
```

AST · строки 221–230

```
226 Операция — typedef typename get_param_type< vertex_predecessor_t, bgl_named_params< P, T, R > >::type Pred;
228 Возвращает detail::edmonds_karp_dispatch1< Pred >::apply( g, src, sink, params, get_param(params, vertex_predecessor))
```

<a id="sym-1662262"></a>

## boost::edmonds_karp_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/edmonds_karp_max_flow.hpp, строка 235 · function

```
property_traits<typename property_map<Graph,edge_capacity_t>::const_type>::value_type boost::edmonds_karp_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 235–241

```
239 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
240 Возвращает edmonds_karp_max_flow(g, src, sink, params)
```

<a id="sym-1662263"></a>

## boost::erdos_renyi_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 42 · prototype

```
boost::erdos_renyi_iterator::BOOST_STATIC_CONSTANT(bool,is_undirected=(is_base_of<undirected_tag,directed_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1662264"></a>

## boost::erdos_renyi_iterator::erdos_renyi_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 47 · function

```
boost::erdos_renyi_iterator::erdos_renyi_iterator()
```

AST · строки 47–47

```
47 Инициализирует — : gen(), n(0), edges(0), allow_self_loops(false)
47 Пустое тело функции.
```

<a id="sym-1662265"></a>

## boost::erdos_renyi_iterator::erdos_renyi_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 48 · function

```
boost::erdos_renyi_iterator::erdos_renyi_iterator(RandomGenerator & gen,vertices_size_type n,double fraction=0.0,bool allow_self_loops=false)
```

AST · строки 48–58

```
50 Инициализирует — : gen(&gen) , n(n) , edges(edges_size_type(fraction * n * n)) , allow_self_loops(allow_self_loops)
55 Если (is_undirected)
56   Записывает в edges значение edges / 2
57 Вызывает next()
```

<a id="sym-1662266"></a>

## boost::erdos_renyi_iterator::erdos_renyi_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 60 · function

```
boost::erdos_renyi_iterator::erdos_renyi_iterator(RandomGenerator & gen,vertices_size_type n,edges_size_type m,bool allow_self_loops=false)
```

AST · строки 60–65

```
62 Инициализирует — : gen(&gen), n(n), edges(m), allow_self_loops(allow_self_loops)
64 Вызывает next()
```

<a id="sym-1662267"></a>

## boost::erdos_renyi_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 68 · function

```
const std::pair<vertices_size_type,vertices_size_type> & boost::erdos_renyi_iterator::dereference() const
```

AST · строки 68–71

```
70 Возвращает current
```

<a id="sym-1662268"></a>

## boost::erdos_renyi_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 73 · function

```
void boost::erdos_renyi_iterator::increment()
```

AST · строки 73–77

```
75 Операция — --edges
76 Вызывает next()
```

<a id="sym-1662269"></a>

## boost::erdos_renyi_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 79 · function

```
bool boost::erdos_renyi_iterator::equal(const erdos_renyi_iterator & other) const
```

Результат определяет оператор == для левого операнда edges и правого операнда other.edges.

AST · строки 79–82

```
81 Возвращает edges == other.edges
```

<a id="sym-1662270"></a>

## boost::erdos_renyi_iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 85 · function

```
void boost::erdos_renyi_iterator::next()
```

AST · строки 85–93

```
87 Объявляет — uniform_int< vertices_size_type > rand_vertex(0, n - 1);
88 Записывает в current.first значение rand_vertex(*gen)
89 Тело цикла — do
91   Записывает в current.second значение rand_vertex(*gen)
89 Условие продолжения — (current.first == current.second && !allow_self_loops)
```

<a id="sym-1662271"></a>

## boost::sorted_erdos_renyi_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 116 · prototype

```
boost::sorted_erdos_renyi_iterator::BOOST_STATIC_CONSTANT(bool,is_undirected=(is_base_of<undirected_tag,directed_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1662272"></a>

## boost::sorted_erdos_renyi_iterator::sorted_erdos_renyi_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 121 · function

```
boost::sorted_erdos_renyi_iterator::sorted_erdos_renyi_iterator()
```

AST · строки 121–130

```
122 Инициализирует — : gen() , rand_vertex(0.5) , n(0) , allow_self_loops(false) , src((std::numeric_limits< vertices_size_type >::max)()) , tgt_index(vertices_size_type(-1)) , prob(.5)
129 Пустое тело функции.
```

<a id="sym-1662273"></a>

## boost::sorted_erdos_renyi_iterator::sorted_erdos_renyi_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 135 · function

```
boost::sorted_erdos_renyi_iterator::sorted_erdos_renyi_iterator(RandomGenerator & gen,vertices_size_type n,double prob=0.5,bool loops=false)
```

AST · строки 135–153

```
137 Инициализирует — : gen() , rand_vertex(1. - prob) , n(n) , allow_self_loops(loops) , src(0) , tgt_index(vertices_size_type(-1)) , prob(prob)
145 Вызывает this->gen.reset(new uniform_01< RandomGenerator* >(&gen))
147 Если (prob == 0.0)
149   Записывает в src значение (std::numeric_limits< vertices_size_type >::max)()
150   Завершает вызов без значения
152 Вызывает next()
```

<a id="sym-1662274"></a>

## boost::sorted_erdos_renyi_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 156 · function

```
const std::pair<vertices_size_type,vertices_size_type> & boost::sorted_erdos_renyi_iterator::dereference() const
```

AST · строки 156–159

```
158 Возвращает current
```

<a id="sym-1662275"></a>

## boost::sorted_erdos_renyi_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 161 · function

```
bool boost::sorted_erdos_renyi_iterator::equal(const sorted_erdos_renyi_iterator & o) const
```

AST · строки 161–164

```
163 Возвращает src == o.src && tgt_index == o.tgt_index
```

<a id="sym-1662276"></a>

## boost::sorted_erdos_renyi_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 166 · function

```
void boost::sorted_erdos_renyi_iterator::increment()
```

Передаёт управление next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает next()
```

<a id="sym-1662277"></a>

## boost::sorted_erdos_renyi_iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/erdos_renyi_generator.hpp, строка 169 · function

```
void boost::sorted_erdos_renyi_iterator::next()
```

AST · строки 169–208

```
179 Вызывает BOOST_ASSERT(src != (std::numeric_limits< vertices_size_type >::max)() && src != n)
181 Цикл с условием — while (src != n)
183   Объявляет — vertices_size_type increment = rand_vertex(*gen);
184   Объявляет — size_t tgt_index_limit = (is_undirected ? src + 1 : n) + (allow_self_loops ? 0 : -1);
186   Если (tgt_index + increment >= tgt_index_limit)
189     Операция — ++src
192     Записывает в tgt_index значение vertices_size_type(-1)
193     Переходит к следующей итерации — continue;
195   Иначе
197     Обновляет tgt_index операцией += с increment
198     Записывает в current.first значение src
199     Записывает в current.second значение tgt_index + (!allow_self_loops && !is_undirected && tgt_index >= src ? 1 : 0)
203     Выходит из ближайшего цикла или switch — break;
206 Если (src == n)
207   Записывает в src значение (std::numeric_limits< vertices_size_type >::max)()
```

<a id="sym-1662278"></a>

## boost::bad_graph::bad_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 23 · function

```
boost::bad_graph::bad_graph(const std::string & what_arg)
```

AST · строки 23–23

```
23 Инициализирует — : std::invalid_argument(what_arg)
23 Пустое тело функции.
```

<a id="sym-1662279"></a>

## boost::not_a_dag::not_a_dag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 28 · function

```
boost::not_a_dag::not_a_dag()
```

AST · строки 28–28

```
28 Инициализирует — : bad_graph("The graph must be a DAG.")
28 Пустое тело функции.
```

<a id="sym-1662280"></a>

## boost::negative_edge::negative_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 33 · function

```
boost::negative_edge::negative_edge()
```

AST · строки 33–36

```
34 Инициализирует — : bad_graph("The graph may not contain an edge with negative weight.")
35 Пустое тело функции.
```

<a id="sym-1662281"></a>

## boost::negative_cycle::negative_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 41 · function

```
boost::negative_cycle::negative_cycle()
```

AST · строки 41–43

```
41 Инициализирует — : bad_graph("The graph may not contain negative cycles.")
42 Пустое тело функции.
```

<a id="sym-1662282"></a>

## boost::not_connected::not_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 48 · function

```
boost::not_connected::not_connected()
```

AST · строки 48–48

```
48 Инициализирует — : bad_graph("The graph must be connected.")
48 Пустое тело функции.
```

<a id="sym-1662283"></a>

## boost::not_complete::not_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 53 · function

```
boost::not_complete::not_complete()
```

AST · строки 53–53

```
53 Инициализирует — : bad_graph("The graph must be complete.")
53 Пустое тело функции.
```

<a id="sym-1662284"></a>

## boost::graph_exception::~graph_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 58 · function

```
boost::graph_exception::~graph_exception()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1662285"></a>

## boost::graph_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 59 · prototype

```
const char * boost::graph_exception::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1662286"></a>

## boost::bad_parallel_edge::bad_parallel_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 67 · function

```
boost::bad_parallel_edge::bad_parallel_edge(const std::string & i,const std::string & j)
```

AST · строки 67–70

```
68 Инициализирует — : from(i), to(j)
69 Пустое тело функции.
```

<a id="sym-1662287"></a>

## boost::bad_parallel_edge::~bad_parallel_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 72 · function

```
boost::bad_parallel_edge::~bad_parallel_edge()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1662288"></a>

## boost::bad_parallel_edge::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 73 · function

```
const char * boost::bad_parallel_edge::what() const
```

AST · строки 73–80

```
75 Если (statement.empty())
76   Записывает в statement значение std::string("Failed to add parallel edge: (") + from + "," + to + ")\n"
79 Возвращает statement.c_str()
```

<a id="sym-1662289"></a>

## boost::directed_graph_error::~directed_graph_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 85 · function

```
boost::directed_graph_error::~directed_graph_error()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1662290"></a>

## boost::directed_graph_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 86 · function

```
const char * boost::directed_graph_error::what() const
```

AST · строки 86–90

```
88 Возвращает "read_graphviz: " "Tried to read a directed graph into an undirected graph."
```

<a id="sym-1662291"></a>

## boost::undirected_graph_error::~undirected_graph_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 95 · function

```
boost::undirected_graph_error::~undirected_graph_error()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1662292"></a>

## boost::undirected_graph_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exception.hpp, строка 96 · function

```
const char * boost::undirected_graph_error::what() const
```

AST · строки 96–100

```
98 Возвращает "read_graphviz: " "Tried to read an undirected graph into a directed graph."
```

<a id="sym-1662293"></a>

## boost::detail::vector_matrix::vector_matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exterior_property.hpp, строка 34 · function

```
boost::detail::vector_matrix::vector_matrix(size_type n)
```

AST · строки 34–34

```
34 Инициализирует — : m_matrix(n, container_type(n))
34 Пустое тело функции.
```

<a id="sym-1662294"></a>

## boost::detail::vector_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exterior_property.hpp, строка 36 · function

```
reference boost::detail::vector_matrix::operator [](size_type n)
```

Возвращает результат индексирования m_matrix значением n. Проверка допустимости индекса внутри оператора [] зависит от типа m_matrix.

AST · строки 36–36

```
36 Возвращает m_matrix[n]
```

<a id="sym-1662295"></a>

## boost::detail::vector_matrix::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exterior_property.hpp, строка 38 · function

```
const_reference boost::detail::vector_matrix::operator [](size_type n) const
```

Возвращает результат индексирования m_matrix значением n. Проверка допустимости индекса внутри оператора [] зависит от типа m_matrix.

AST · строки 38–41

```
40 Возвращает m_matrix[n]
```

<a id="sym-1662296"></a>

## boost::exterior_property::exterior_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exterior_property.hpp, строка 72 · function

```
boost::exterior_property::exterior_property()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1662297"></a>

## boost::exterior_property::exterior_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/exterior_property.hpp, строка 73 · function

```
boost::exterior_property::exterior_property(const exterior_property &)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1662298"></a>

## boost::keep_all::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 27 · function

```
bool boost::keep_all::operator ()(const T &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1662299"></a>

## boost::is_residual_edge::is_residual_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 33 · function

```
boost::is_residual_edge::is_residual_edge()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1662300"></a>

## boost::is_residual_edge::is_residual_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 34 · function

```
boost::is_residual_edge::is_residual_edge(ResidualCapacityEdgeMap rcap)
```

AST · строки 34–34

```
34 Инициализирует — : m_rcap(rcap)
34 Пустое тело функции.
```

<a id="sym-1662301"></a>

## boost::is_residual_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 35 · function

```
bool boost::is_residual_edge::operator ()(const Edge & e) const
```

AST · строки 35–38

```
37 Возвращает 0 < get(m_rcap, e)
```

<a id="sym-1662302"></a>

## boost::is_in_subset::is_in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 44 · function

```
boost::is_in_subset::is_in_subset()
```

AST · строки 44–44

```
44 Инициализирует — : m_s(0)
44 Пустое тело функции.
```

<a id="sym-1662303"></a>

## boost::is_in_subset::is_in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 45 · function

```
boost::is_in_subset::is_in_subset(const Set & s)
```

AST · строки 45–45

```
45 Инициализирует — : m_s(&s)
45 Пустое тело функции.
```

<a id="sym-1662304"></a>

## boost::is_in_subset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 47 · function

```
bool boost::is_in_subset::operator ()(const Elt & x) const
```

Возвращает результат set_contains с аргументами *m_s, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает set_contains(*m_s, x)
```

<a id="sym-1662305"></a>

## boost::is_not_in_subset::is_not_in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 56 · function

```
boost::is_not_in_subset::is_not_in_subset()
```

AST · строки 56–56

```
56 Инициализирует — : m_s(0)
56 Пустое тело функции.
```

<a id="sym-1662306"></a>

## boost::is_not_in_subset::is_not_in_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 57 · function

```
boost::is_not_in_subset::is_not_in_subset(const Set & s)
```

AST · строки 57–57

```
57 Инициализирует — : m_s(&s)
57 Пустое тело функции.
```

<a id="sym-1662307"></a>

## boost::is_not_in_subset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 59 · function

```
bool boost::is_not_in_subset::operator ()(const Elt & x) const
```

AST · строки 59–62

```
61 Возвращает !set_contains(*m_s, x)
```

<a id="sym-1662308"></a>

## boost::detail::out_edge_predicate::out_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 73 · function

```
boost::detail::out_edge_predicate::out_edge_predicate()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1662309"></a>

## boost::detail::out_edge_predicate::out_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 74 · function

```
boost::detail::out_edge_predicate::out_edge_predicate(EdgePredicate ep,VertexPredicate vp,const Graph & g)
```

AST · строки 74–77

```
75 Инициализирует — : m_edge_pred(ep), m_vertex_pred(vp), m_g(&g)
76 Пустое тело функции.
```

<a id="sym-1662310"></a>

## boost::detail::out_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 79 · function

```
bool boost::detail::out_edge_predicate::operator ()(const Edge & e) const
```

AST · строки 79–82

```
81 Возвращает m_edge_pred(e) && m_vertex_pred(target(e, *m_g))
```

<a id="sym-1662311"></a>

## boost::detail::in_edge_predicate::in_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 92 · function

```
boost::detail::in_edge_predicate::in_edge_predicate()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1662312"></a>

## boost::detail::in_edge_predicate::in_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 93 · function

```
boost::detail::in_edge_predicate::in_edge_predicate(EdgePredicate ep,VertexPredicate vp,const Graph & g)
```

AST · строки 93–96

```
94 Инициализирует — : m_edge_pred(ep), m_vertex_pred(vp), m_g(&g)
95 Пустое тело функции.
```

<a id="sym-1662313"></a>

## boost::detail::in_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 98 · function

```
bool boost::detail::in_edge_predicate::operator ()(const Edge & e) const
```

AST · строки 98–101

```
100 Возвращает m_edge_pred(e) && m_vertex_pred(source(e, *m_g))
```

<a id="sym-1662314"></a>

## boost::detail::edge_predicate::edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 111 · function

```
boost::detail::edge_predicate::edge_predicate()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1662315"></a>

## boost::detail::edge_predicate::edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 112 · function

```
boost::detail::edge_predicate::edge_predicate(EdgePredicate ep,VertexPredicate vp,const Graph & g)
```

AST · строки 112–115

```
113 Инициализирует — : m_edge_pred(ep), m_vertex_pred(vp), m_g(&g)
114 Пустое тело функции.
```

<a id="sym-1662316"></a>

## boost::detail::edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 117 · function

```
bool boost::detail::edge_predicate::operator ()(const Edge & e) const
```

AST · строки 117–121

```
119 Возвращает m_edge_pred(e) && m_vertex_pred(source(e, *m_g)) && m_vertex_pred(target(e, *m_g))
```

<a id="sym-1662317"></a>

## boost::filtered_graph_base::filtered_graph_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 145 · function

```
boost::filtered_graph_base::filtered_graph_base(const G & g)
```

AST · строки 145–145

```
145 Инициализирует — : m_g(g)
145 Пустое тело функции.
```

<a id="sym-1662318"></a>

## boost::filtered_graph::filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 168 · function

```
boost::filtered_graph::filtered_graph(const Graph & g,EdgePredicate ep)
```

AST · строки 168–170

```
168 Инициализирует — : Base(g), m_edge_pred(ep)
169 Пустое тело функции.
```

<a id="sym-1662319"></a>

## boost::filtered_graph::filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 172 · function

```
boost::filtered_graph::filtered_graph(const Graph & g,EdgePredicate ep,VertexPredicate vp)
```

AST · строки 172–175

```
173 Инициализирует — : Base(g), m_edge_pred(ep), m_vertex_pred(vp)
174 Пустое тело функции.
```

<a id="sym-1662320"></a>

## boost::filtered_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 213 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type & boost::filtered_graph::operator [](Descriptor x)
```

AST · строки 213–216

```
215 Возвращает const_cast< Graph& >(this->m_g)[x]
```

<a id="sym-1662321"></a>

## boost::filtered_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 220 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type const & boost::filtered_graph::operator [](Descriptor x) const
```

Возвращает результат индексирования this->m_g значением x. Проверка допустимости индекса внутри оператора [] зависит от типа this->m_g.

AST · строки 220–223

```
222 Возвращает this->m_g[x]
```

<a id="sym-1662322"></a>

## boost::filtered_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 225 · function

```
vertex_descriptor boost::filtered_graph::null_vertex()
```

Возвращает результат Traits::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает Traits::null_vertex()
```

<a id="sym-1662323"></a>

## boost::make_filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 280 · function

```
filtered_graph<Graph,EdgePredicate> boost::make_filtered_graph(Graph & g,EdgePredicate ep)
```

AST · строки 280–284

```
283 Возвращает filtered_graph< Graph, EdgePredicate >(g, ep)
```

<a id="sym-1662324"></a>

## boost::make_filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 287 · function

```
filtered_graph<Graph,EdgePredicate,VertexPredicate> boost::make_filtered_graph(Graph & g,EdgePredicate ep,VertexPredicate vp)
```

AST · строки 287–290

```
289 Возвращает filtered_graph< Graph, EdgePredicate, VertexPredicate >(g, ep, vp)
```

<a id="sym-1662325"></a>

## boost::make_filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 293 · function

```
filtered_graph<const Graph,EdgePredicate> boost::make_filtered_graph(const Graph & g,EdgePredicate ep)
```

AST · строки 293–297

```
296 Возвращает filtered_graph< const Graph, EdgePredicate >(g, ep)
```

<a id="sym-1662326"></a>

## boost::make_filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 300 · function

```
filtered_graph<const Graph,EdgePredicate,VertexPredicate> boost::make_filtered_graph(const Graph & g,EdgePredicate ep,VertexPredicate vp)
```

AST · строки 300–304

```
302 Возвращает filtered_graph< const Graph, EdgePredicate, VertexPredicate >( g, ep, vp)
```

<a id="sym-1662327"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 309 · function

```
std::pair<typename filtered_graph<G,EP,VP>::vertex_iterator,typename filtered_graph<G,EP,VP>::vertex_iterator> boost::vertices(const filtered_graph<G,EP,VP> & g)
```

AST · строки 309–317

```
311 Операция — typedef filtered_graph< G, EP, VP > Graph;
312 Объявляет — typename graph_traits< G >::vertex_iterator f, l;
313 Записывает в boost::tie(f, l) значение vertices(g.m_g)
314 Операция — typedef typename Graph::vertex_iterator iter;
315 Возвращает std::make_pair( iter(g.m_vertex_pred, f, l), iter(g.m_vertex_pred, l, l))
```

<a id="sym-1662328"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 322 · function

```
std::pair<typename filtered_graph<G,EP,VP>::edge_iterator,typename filtered_graph<G,EP,VP>::edge_iterator> boost::edges(const filtered_graph<G,EP,VP> & g)
```

AST · строки 322–330

```
324 Операция — typedef filtered_graph< G, EP, VP > Graph;
325 Объявляет — typename Graph::EdgePred pred(g.m_edge_pred, g.m_vertex_pred, g);
326 Объявляет — typename graph_traits< G >::edge_iterator f, l;
327 Записывает в boost::tie(f, l) значение edges(g.m_g)
328 Операция — typedef typename Graph::edge_iterator iter;
329 Возвращает std::make_pair(iter(pred, f, l), iter(pred, l, l))
```

<a id="sym-1662329"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 346 · function

```
filtered_graph<G,EP,VP>::vertices_size_type boost::num_vertices(const filtered_graph<G,EP,VP> & g)
```

Возвращает результат num_vertices с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–350

```
349 Возвращает num_vertices(g.m_g)
```

<a id="sym-1662330"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 353 · function

```
filtered_graph<G,EP,VP>::edges_size_type boost::num_edges(const filtered_graph<G,EP,VP> & g)
```

Возвращает результат num_edges с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–357

```
356 Возвращает num_edges(g.m_g)
```

<a id="sym-1662331"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 360 · function

```
filtered_graph_base<G>::vertex_descriptor boost::source(typename filtered_graph_base<G>::edge_descriptor e,const filtered_graph_base<G> & g)
```

Возвращает результат source с аргументами e, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–365

```
364 Возвращает source(e, g.m_g)
```

<a id="sym-1662332"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 368 · function

```
filtered_graph_base<G>::vertex_descriptor boost::target(typename filtered_graph_base<G>::edge_descriptor e,const filtered_graph_base<G> & g)
```

Возвращает результат target с аргументами e, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–373

```
372 Возвращает target(e, g.m_g)
```

<a id="sym-1662333"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 378 · function

```
std::pair<typename filtered_graph<G,EP,VP>::out_edge_iterator,typename filtered_graph<G,EP,VP>::out_edge_iterator> boost::out_edges(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 378–387

```
381 Операция — typedef filtered_graph< G, EP, VP > Graph;
382 Объявляет — typename Graph::OutEdgePred pred(g.m_edge_pred, g.m_vertex_pred, g);
383 Операция — typedef typename Graph::out_edge_iterator iter;
384 Объявляет — typename graph_traits< G >::out_edge_iterator f, l;
385 Записывает в boost::tie(f, l) значение out_edges(u, g.m_g)
386 Возвращает std::make_pair(iter(pred, f, l), iter(pred, l, l))
```

<a id="sym-1662334"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 390 · function

```
filtered_graph<G,EP,VP>::degree_size_type boost::out_degree(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 390–399

```
394 Объявляет — typename filtered_graph< G, EP, VP >::degree_size_type n = 0;
395 Объявляет — typename filtered_graph< G, EP, VP >::out_edge_iterator f, l;
396 Цикл — for (boost::tie(f, l) = out_edges(u, g); f != l; ++f)
397   Операция — ++n
398 Возвращает n
```

<a id="sym-1662335"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 404 · function

```
std::pair<typename filtered_graph<G,EP,VP>::adjacency_iterator,typename filtered_graph<G,EP,VP>::adjacency_iterator> boost::adjacent_vertices(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 404–413

```
407 Операция — typedef filtered_graph< G, EP, VP > Graph;
408 Операция — typedef typename Graph::adjacency_iterator adjacency_iterator;
409 Объявляет — typename Graph::out_edge_iterator f, l;
410 Записывает в boost::tie(f, l) значение out_edges(u, g)
411 Возвращает std::make_pair(adjacency_iterator(f, const_cast< Graph* >(&g)), adjacency_iterator(l, const_cast< Graph* >(&g)))
```

<a id="sym-1662336"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 418 · function

```
std::pair<typename filtered_graph<G,EP,VP>::in_edge_iterator,typename filtered_graph<G,EP,VP>::in_edge_iterator> boost::in_edges(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 418–427

```
421 Операция — typedef filtered_graph< G, EP, VP > Graph;
422 Объявляет — typename Graph::InEdgePred pred(g.m_edge_pred, g.m_vertex_pred, g);
423 Операция — typedef typename Graph::in_edge_iterator iter;
424 Объявляет — typename graph_traits< G >::in_edge_iterator f, l;
425 Записывает в boost::tie(f, l) значение in_edges(u, g.m_g)
426 Возвращает std::make_pair(iter(pred, f, l), iter(pred, l, l))
```

<a id="sym-1662337"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 430 · function

```
filtered_graph<G,EP,VP>::degree_size_type boost::in_degree(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 430–439

```
434 Объявляет — typename filtered_graph< G, EP, VP >::degree_size_type n = 0;
435 Объявляет — typename filtered_graph< G, EP, VP >::in_edge_iterator f, l;
436 Цикл — for (boost::tie(f, l) = in_edges(u, g); f != l; ++f)
437   Операция — ++n
438 Возвращает n
```

<a id="sym-1662338"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 444 · function

```
enable_if<typename is_directed_graph<G>::type,typename filtered_graph<G,EP,VP>::degree_size_type>::type boost::degree(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

AST · строки 444–448

```
447 Возвращает out_degree(u, g) + in_degree(u, g)
```

<a id="sym-1662339"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 453 · function

```
disable_if<typename is_directed_graph<G>::type,typename filtered_graph<G,EP,VP>::degree_size_type>::type boost::degree(typename filtered_graph<G,EP,VP>::vertex_descriptor u,const filtered_graph<G,EP,VP> & g)
```

Возвращает результат out_degree с аргументами u, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–457

```
456 Возвращает out_degree(u, g)
```

<a id="sym-1662340"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 460 · function

```
std::pair<typename filtered_graph<G,EP,VP>::edge_descriptor,bool> boost::edge(typename filtered_graph<G,EP,VP>::vertex_descriptor u,typename filtered_graph<G,EP,VP>::vertex_descriptor v,const filtered_graph<G,EP,VP> & g)
```

AST · строки 460–469

```
465 Объявляет — typename graph_traits< G >::edge_descriptor e;
466 Объявляет — bool exists;
467 Записывает в boost::tie(e, exists) значение edge(u, v, g.m_g)
468 Возвращает std::make_pair(e, exists && g.m_edge_pred(e))
```

<a id="sym-1662341"></a>

## boost::edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 474 · function

```
std::pair<typename filtered_graph<G,EP,VP>::out_edge_iterator,typename filtered_graph<G,EP,VP>::out_edge_iterator> boost::edge_range(typename filtered_graph<G,EP,VP>::vertex_descriptor u,typename filtered_graph<G,EP,VP>::vertex_descriptor v,const filtered_graph<G,EP,VP> & g)
```

AST · строки 474–484

```
478 Операция — typedef filtered_graph< G, EP, VP > Graph;
479 Объявляет — typename Graph::OutEdgePred pred(g.m_edge_pred, g.m_vertex_pred, g);
480 Операция — typedef typename Graph::out_edge_iterator iter;
481 Объявляет — typename graph_traits< G >::out_edge_iterator f, l;
482 Записывает в boost::tie(f, l) значение edge_range(u, v, g.m_g)
483 Возвращает std::make_pair(iter(pred, f, l), iter(pred, l, l))
```

<a id="sym-1662342"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 496 · function

```
property_map<G,Property>::type boost::get(Property p,filtered_graph<G,EP,VP> & g)
```

AST · строки 496–500

```
499 Возвращает get(p, const_cast< G& >(g.m_g))
```

<a id="sym-1662343"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 503 · function

```
property_map<G,Property>::const_type boost::get(Property p,const filtered_graph<G,EP,VP> & g)
```

AST · строки 503–507

```
506 Возвращает get(p, (const G&)g.m_g)
```

<a id="sym-1662344"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 511 · function

```
property_map_value<G,Property>::type boost::get(Property p,const filtered_graph<G,EP,VP> & g,const Key & k)
```

AST · строки 511–515

```
514 Возвращает get(p, (const G&)g.m_g, k)
```

<a id="sym-1662345"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 519 · function

```
void boost::put(Property p,const filtered_graph<G,EP,VP> & g,const Key & k,const Value & val)
```

AST · строки 519–523

```
522 Вызывает put(p, const_cast< G& >(g.m_g), k, val)
```

<a id="sym-1662346"></a>

## boost::make_vertex_subset_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 534 · function

```
vertex_subset_filter<Graph,Set>::type boost::make_vertex_subset_filter(Graph & g,const Set & s)
```

AST · строки 534–539

```
536 Операция — typedef typename vertex_subset_filter< Graph, Set >::type Filter;
537 Объявляет — is_in_subset< Set > p(s);
538 Возвращает Filter(g, keep_all(), p)
```

<a id="sym-1662347"></a>

## boost::make_vertex_subset_compliment_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 549 · function

```
vertex_subset_compliment_filter<Graph,Set>::type boost::make_vertex_subset_compliment_filter(Graph & g,const Set & s)
```

AST · строки 549–554

```
551 Операция — typedef typename vertex_subset_compliment_filter< Graph, Set >::type Filter;
552 Объявляет — is_not_in_subset< Set > p(s);
553 Возвращает Filter(g, keep_all(), p)
```

<a id="sym-1662348"></a>

## boost::make_vertex_subset_complement_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 562 · function

```
vertex_subset_complement_filter<Graph,Set>::type boost::make_vertex_subset_complement_filter(Graph & g,const Set & s)
```

AST · строки 562–567

```
564 Операция — typedef typename vertex_subset_complement_filter< Graph, Set >::type Filter;
565 Объявляет — is_not_in_subset< Set > p(s);
566 Возвращает Filter(g, keep_all(), p)
```

<a id="sym-1662349"></a>

## boost::property_map_filter::property_map_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 573 · function

```
boost::property_map_filter::property_map_filter()
```

AST · строки 573–573

```
573 Пустое тело функции.
```

<a id="sym-1662350"></a>

## boost::property_map_filter::property_map_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 575 · function

```
boost::property_map_filter::property_map_filter(const PropertyMap & property_map)
```

AST · строки 575–578

```
576 Инициализирует — : m_property_map(property_map)
577 Пустое тело функции.
```

<a id="sym-1662351"></a>

## boost::property_map_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/filtered_graph.hpp, строка 580 · function

```
bool boost::property_map_filter::operator ()(const Key & key) const
```

AST · строки 580–583

```
582 Возвращает (get(m_property_map, key))
```

<a id="sym-1662352"></a>

## boost::find_flow_cost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/find_flow_cost.hpp, строка 18 · function

```
property_traits<Weight>::value_type boost::find_flow_cost(const Graph & g,Capacity capacity,ResidualCapacity residual_capacity,Weight weight)
```

AST · строки 18–33

```
21 Операция — typedef typename property_traits< Weight >::value_type Cost;
23 Объявляет — Cost cost = 0;
24 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph)
32 Возвращает cost
```

<a id="sym-1662353"></a>

## boost::find_flow_cost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/find_flow_cost.hpp, строка 36 · function

```
detail::edge_weight_value<Graph,P,T,R>::type boost::find_flow_cost(const Graph & g,const bgl_named_params<P,T,R> & params)
```

AST · строки 36–44

```
39 Возвращает find_flow_cost(g, choose_const_pmap(get_param(params, edge_capacity), g, edge_capacity), choose_const_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap(get_param(params, edge_weight), g, edge_weight))
```

<a id="sym-1662354"></a>

## boost::find_flow_cost

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/find_flow_cost.hpp, строка 49 · function

```
property_traits<typename property_map<Graph,edge_capacity_t>::type>::value_type boost::find_flow_cost(const Graph & g)
```

AST · строки 49–53

```
51 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
52 Возвращает find_flow_cost(g, params)
```

<a id="sym-1662355"></a>

## boost::detail::min_with_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 43 · function

```
T boost::detail::min_with_compare(const T & x,const T & y,const BinaryPredicate & compare)
```

AST · строки 43–49

```
45 Если (compare(x, y))
46   Возвращает x
47 Иначе
48   Возвращает y
```

<a id="sym-1662356"></a>

## boost::detail::floyd_warshall_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 54 · function

```
bool boost::detail::floyd_warshall_dispatch(const VertexListGraph & g,DistanceMatrix & d,const BinaryPredicate & compare,const BinaryFunction & combine,const Infinity & inf,const Zero & zero)
```

AST · строки 54–73

```
58 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator i, lasti, j, lastj, k, lastk;
61 Цикл — for (boost::tie(k, lastk) = vertices(g); k != lastk; k++)
62   Цикл — for (boost::tie(i, lasti) = vertices(g); i != lasti; i++)
63     Если (d[*i][*k] != inf)
64       Цикл — for (boost::tie(j, lastj) = vertices(g); j != lastj; j++)
65         Если (d[*k][*j] != inf)
66           Записывает в d[*i][*j] значение detail::min_with_compare(d[*i][*j], combine(d[*i][*k], d[*k][*j]), compare)
69 Цикл — for (boost::tie(i, lasti) = vertices(g); i != lasti; i++)
70   Если (compare(d[*i][*i], zero))
71     Возвращает false
72 Возвращает true
```

<a id="sym-1662357"></a>

## boost::floyd_warshall_initialized_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 79 · function

```
bool boost::floyd_warshall_initialized_all_pairs_shortest_paths(const VertexListGraph & g,DistanceMatrix & d,const BinaryPredicate & compare,const BinaryFunction & combine,const Infinity & inf,const Zero & zero)
```

AST · строки 79–86

```
83 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< VertexListGraph >))
85 Возвращает detail::floyd_warshall_dispatch(g, d, compare, combine, inf, zero)
```

<a id="sym-1662358"></a>

## boost::floyd_warshall_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 91 · function

```
bool boost::floyd_warshall_all_pairs_shortest_paths(const VertexAndEdgeListGraph & g,DistanceMatrix & d,const WeightMap & w,const BinaryPredicate & compare,const BinaryFunction & combine,const Infinity & inf,const Zero & zero)
```

AST · строки 91–140

```
95 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< VertexAndEdgeListGraph >))
96 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< VertexAndEdgeListGraph >))
97 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< VertexAndEdgeListGraph >))
99 Объявляет — typename graph_traits< VertexAndEdgeListGraph >::vertex_iterator firstv, lastv, firstv2, lastv2;
101 Объявляет — typename graph_traits< VertexAndEdgeListGraph >::edge_iterator first, last;
103 Цикл — for (boost::tie(firstv, lastv) = vertices(g); firstv != lastv; firstv++)
104   Цикл — for (boost::tie(firstv2, lastv2) = vertices(g); firstv2 != lastv2; firstv2++)
106     Записывает в d[*firstv][*firstv2] значение inf
108 Цикл — for (boost::tie(firstv, lastv) = vertices(g); firstv != lastv; firstv++)
109   Записывает в d[*firstv][*firstv] значение zero
111 Цикл — for (boost::tie(first, last) = edges(g); first != last; first++)
113   Если (d[source(*first, g)][target(*first, g)] != inf)
115     Записывает в d[source(*first, g)][target(*first, g)] значение detail::min_with_compare(get(w, *first), d[source(*first, g)][target(*first, g)], compare)
119   Иначе
120     Записывает в d[source(*first, g)][target(*first, g)] значение get(w, *first)
123 Объявляет — bool is_undirected = is_same< typename graph_traits< VertexAndEdgeListGraph >::directed_category, undirected_tag >::value;
126 Если (is_undirected)
128   Цикл — for (boost::tie(first, last) = edges(g); first != last; first++)
130     Если (d[target(*first, g)][source(*first, g)] != inf)
131       Записывает в d[target(*first, g)][source(*first, g)] значение detail::min_with_compare(get(w, *first), d[target(*first, g)][source(*first, g)], compare)
134     Иначе
135       Записывает в d[target(*first, g)][source(*first, g)] значение get(w, *first)
139 Возвращает detail::floyd_warshall_dispatch(g, d, compare, combine, inf, zero)
```

<a id="sym-1662359"></a>

## boost::detail::floyd_warshall_init_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 146 · function

```
bool boost::detail::floyd_warshall_init_dispatch(const VertexListGraph & g,DistanceMatrix & d,WeightMap,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 146–160

```
150 Операция — typedef typename property_traits< WeightMap >::value_type WM;
151 Объявляет — WM inf = choose_param(get_param(params, distance_inf_t()), std::numeric_limits< WM >::max BOOST_PREVENT_MACRO_SUBSTITUTION());
154 Возвращает floyd_warshall_initialized_all_pairs_shortest_paths(g, d, choose_param( get_param(params, distance_compare_t()), std::less< WM >()), choose_param(get_param(params, distance_combine_t()), closed_plus< WM >(inf)), inf, choose_param(get_param(params, distance_zero_t()), WM()))
```

<a id="sym-1662360"></a>

## boost::detail::floyd_warshall_noninit_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 164 · function

```
bool boost::detail::floyd_warshall_noninit_dispatch(const VertexAndEdgeListGraph & g,DistanceMatrix & d,WeightMap w,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 164–178

```
168 Операция — typedef typename property_traits< WeightMap >::value_type WM;
170 Объявляет — WM inf = choose_param(get_param(params, distance_inf_t()), std::numeric_limits< WM >::max BOOST_PREVENT_MACRO_SUBSTITUTION());
172 Возвращает floyd_warshall_all_pairs_shortest_paths(g, d, w, choose_param( get_param(params, distance_compare_t()), std::less< WM >()), choose_param(get_param(params, distance_combine_t()), closed_plus< WM >(inf)), inf, choose_param(get_param(params, distance_zero_t()), WM()))
```

<a id="sym-1662361"></a>

## boost::floyd_warshall_initialized_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 184 · function

```
bool boost::floyd_warshall_initialized_all_pairs_shortest_paths(const VertexListGraph & g,DistanceMatrix & d,const bgl_named_params<P,T,R> & params)
```

AST · строки 184–191

```
188 Возвращает detail::floyd_warshall_init_dispatch(g, d, choose_const_pmap(get_param(params, edge_weight), g, edge_weight), params)
```

<a id="sym-1662362"></a>

## boost::floyd_warshall_initialized_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 194 · function

```
bool boost::floyd_warshall_initialized_all_pairs_shortest_paths(const VertexListGraph & g,DistanceMatrix & d)
```

AST · строки 194–200

```
197 Объявляет — bgl_named_params< int, int > params(0);
198 Возвращает detail::floyd_warshall_init_dispatch( g, d, get(edge_weight, g), params)
```

<a id="sym-1662363"></a>

## boost::floyd_warshall_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 204 · function

```
bool boost::floyd_warshall_all_pairs_shortest_paths(const VertexAndEdgeListGraph & g,DistanceMatrix & d,const bgl_named_params<P,T,R> & params)
```

AST · строки 204–210

```
207 Возвращает detail::floyd_warshall_noninit_dispatch(g, d, choose_const_pmap(get_param(params, edge_weight), g, edge_weight), params)
```

<a id="sym-1662364"></a>

## boost::floyd_warshall_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/floyd_warshall_shortest.hpp, строка 213 · function

```
bool boost::floyd_warshall_all_pairs_shortest_paths(const VertexAndEdgeListGraph & g,DistanceMatrix & d)
```

AST · строки 213–219

```
216 Объявляет — bgl_named_params< int, int > params(0);
217 Возвращает detail::floyd_warshall_noninit_dispatch( g, d, get(edge_weight, g), params)
```

<a id="sym-1662365"></a>

## boost::square_distance_attractive_force::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 31 · function

```
T boost::square_distance_attractive_force::operator ()(typename graph_traits<Graph>::edge_descriptor,T k,T d,const Graph &) const
```

AST · строки 31–35

```
34 Возвращает d * d / k
```

<a id="sym-1662366"></a>

## boost::square_distance_repulsive_force::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 41 · function

```
T boost::square_distance_repulsive_force::operator ()(typename graph_traits<Graph>::vertex_descriptor,typename graph_traits<Graph>::vertex_descriptor,T k,T d,const Graph &) const
```

AST · строки 41–46

```
45 Возвращает k * k / d
```

<a id="sym-1662367"></a>

## boost::linear_cooling::linear_cooling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 53 · function

```
boost::linear_cooling::linear_cooling(std::size_t iterations)
```

AST · строки 53–56

```
54 Инициализирует — : temp(T(iterations) / T(10)), step(0.1)
55 Пустое тело функции.
```

<a id="sym-1662368"></a>

## boost::linear_cooling::linear_cooling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 58 · function

```
boost::linear_cooling::linear_cooling(std::size_t iterations,T temp)
```

AST · строки 58–61

```
59 Инициализирует — : temp(temp), step(temp / T(iterations))
60 Пустое тело функции.
```

<a id="sym-1662369"></a>

## boost::linear_cooling::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 63 · function

```
T boost::linear_cooling::operator ()()
```

AST · строки 63–70

```
65 Объявляет — T old_temp = temp;
66 Обновляет temp операцией -= с step
67 Если (temp < T(0))
68   Записывает в temp значение T(0)
69 Возвращает old_temp
```

<a id="sym-1662370"></a>

## boost::all_force_pairs::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 80 · function

```
void boost::all_force_pairs::operator ()(const Graph & g,ApplyForce apply_force)
```

AST · строки 80–93

```
82 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
83 Объявляет — vertex_iterator v, end;
84 Цикл — for (boost::tie(v, end) = vertices(g); v != end; ++v)
86   Объявляет — vertex_iterator u = v;
87   Цикл — for (++u; u != end; ++u)
89     Вызывает apply_force(*u, *v)
90     Вызывает apply_force(*v, *u)
```

<a id="sym-1662371"></a>

## boost::grid_force_pairs::grid_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 103 · function

```
boost::grid_force_pairs::grid_force_pairs(const Topology & topology,PositionMap position,const Graph & g)
```

AST · строки 103–109

```
105 Инициализирует — : topology(topology), position(position)
107 Записывает в two_k значение 2. * this->topology.volume(this->topology.extent()) / std::sqrt((double)num_vertices(g))
```

<a id="sym-1662372"></a>

## boost::grid_force_pairs::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 112 · function

```
void boost::grid_force_pairs::operator ()(const Graph & g,ApplyForce apply_force)
```

AST · строки 112–179

```
114 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
115 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
117 Операция — typedef std::list< vertex_descriptor > bucket_t;
118 Операция — typedef std::vector< bucket_t > buckets_t;
120 Объявляет — std::size_t columns = std::size_t(topology.extent()[0] / two_k + 1.);
121 Объявляет — std::size_t rows = std::size_t(topology.extent()[1] / two_k + 1.);
122 Объявляет — buckets_t buckets(rows * columns);
123 Объявляет — vertex_iterator v, v_end;
124 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
126   Объявляет — std::size_t column = std::size_t( (get(position, *v)[0] + topology.extent()[0] / 2) / two_k);
128   Объявляет — std::size_t row = std::size_t( (get(position, *v)[1] + topology.extent()[1] / 2) / two_k);
131   Если (column >= columns)
132     Записывает в column значение columns - 1
133   Если (row >= rows)
134     Записывает в row значение rows - 1
135   Вызывает buckets[row * columns + column].push_back(*v)
138 Цикл — for (std::size_t row = 0; row < rows; ++row)
139   Цикл — for (std::size_t column = 0; column < columns; ++column)
141     Объявляет — bucket_t& bucket = buckets[row * columns + column];
142     Операция — typedef typename bucket_t::iterator bucket_iterator;
143     Цикл — for (bucket_iterator u = bucket.begin(); u != bucket.end(); ++u)
146       Объявляет — bucket_iterator v = u;
147       Цикл — for (++v; v != bucket.end(); ++v)
149         Вызывает apply_force(*u, *v)
150         Вызывает apply_force(*v, *u)
153       Объявляет — std::size_t adj_start_row = row == 0 ? 0 : row - 1;
154       Объявляет — std::size_t adj_end_row = row == rows - 1 ? row : row + 1;
155       Объявляет — std::size_t adj_start_column = column == 0 ? 0 : column - 1;
156       Объявляет — std::size_t adj_end_column = column == columns - 1 ? column : column + 1;
158       Цикл — for (std::size_t other_row = adj_start_row; other_row <= adj_end_row; ++other_row)
160         Цикл — for (std::size_t other_column = adj_start_column; other_column <= adj_end_column; ++other_column)
162           Если (other_row != row || other_column != column)
165             Объявляет — bucket_t& other_bucket = buckets[other_row * columns + other_column];
168             Цикл — for (v = other_bucket.begin(); v != other_bucket.end(); ++v)
171               Объявляет — double dist = topology.distance( get(position, *u), get(position, *v));
173               Если (dist < two_k)
174                 Вызывает apply_force(*u, *v)
```

<a id="sym-1662373"></a>

## boost::make_grid_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 188 · function

```
grid_force_pairs<Topology,PositionMap> boost::make_grid_force_pairs(const Topology & topology,const PositionMap & position,const Graph & g)
```

AST · строки 188–192

```
191 Возвращает grid_force_pairs< Topology, PositionMap >(topology, position, g)
```

<a id="sym-1662374"></a>

## boost::scale_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 195 · function

```
void boost::scale_graph(const Graph & g,PositionMap position,const Topology & topology,typename Topology::point_type upper_left,typename Topology::point_type lower_right)
```

AST · строки 195–228

```
199 Если (num_vertices(g) == 0)
200   Завершает вызов без значения
202 Операция — typedef typename Topology::point_type Point;
203 Операция — typedef typename Topology::point_difference_type point_difference_type;
206 Объявляет — Point min_point = get(position, *vertices(g).first), max_point = min_point;
207 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
213 Объявляет — Point old_origin = topology.move_position_toward(min_point, 0.5, max_point);
214 Объявляет — Point new_origin = topology.move_position_toward(upper_left, 0.5, lower_right);
216 Объявляет — point_difference_type old_size = topology.difference(max_point, min_point);
217 Объявляет — point_difference_type new_size = topology.difference(lower_right, upper_left);
221 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1662375"></a>

## boost::detail::maybe_jitter_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 233 · function

```
void boost::detail::maybe_jitter_point(const Topology & topology,const PropMap & pm,Vertex v,const typename Topology::point_type & p2)
```

AST · строки 233–243

```
236 Объявляет — double too_close = topology.norm(topology.extent()) / 10000.;
237 Если (topology.distance(get(pm, v), p2) < too_close)
239   Вызывает put(pm, v, topology.move_position_toward( get(pm, v), 1. / 200, topology.random_point()))
```

<a id="sym-1662376"></a>

## boost::detail::fr_apply_force::fr_apply_force

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 254 · function

```
boost::detail::fr_apply_force::fr_apply_force(const Topology & topology,const PositionMap & position,const DisplacementMap & displacement,RepulsiveForce repulsive_force,double k,const Graph & g)
```

AST · строки 254–264

```
257 Инициализирует — : topology(topology) , position(position) , displacement(displacement) , repulsive_force(repulsive_force) , k(k) , g(g)
263 Пустое тело функции.
```

<a id="sym-1662377"></a>

## boost::detail::fr_apply_force::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 266 · function

```
void boost::detail::fr_apply_force::operator ()(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 266–294

```
268 Если (u != v)
272   Вызывает maybe_jitter_point(topology, position, u, get(position, v))
274   Объявляет — double dist = topology.distance(get(position, u), get(position, v));
276   Объявляет — typename Topology::point_difference_type dispv = get(displacement, v);
278   Если (dist == 0.)
280     Цикл — for (std::size_t i = 0; i < Point::dimensions; ++i)
282       Обновляет dispv[i] операцией += с 0.01
285   Иначе
287     Объявляет — double fr = repulsive_force(u, v, k, dist, g);
288     Обновляет dispv операцией += с (fr / dist) * topology.difference( get(position, v), get(position, u))
292   Вызывает put(displacement, v, dispv)
```

<a id="sym-1662378"></a>

## boost::fruchterman_reingold_force_directed_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 310 · function

```
void boost::fruchterman_reingold_force_directed_layout(const Graph & g,PositionMap position,const Topology & topology,AttractiveForce attractive_force,RepulsiveForce repulsive_force,ForcePairs force_pairs,Cooling cool,DisplacementMap displacement)
```

AST с фрагментами · строки 310–380

```
315 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
316 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
317 Операция — typedef typename graph_traits< Graph >::edge_iterator edge_iterator;
319 Объявляет — double volume = topology.volume(topology.extent());
322 Объявляет — double k = pow(volume / num_vertices(g), 1. / (double)(Topology::point_difference_type::dimensions));
325 Объявляет — detail::fr_apply_force< Topology, PositionMap, DisplacementMap, RepulsiveForce, Graph > apply_force(topology, position, displacement, repulsive_force, k, g);
329 Тело цикла — do
332   Объявляет — vertex_iterator v, v_end;
333   Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
334     Вызывает put(displacement, *v, typename Topology::point_difference_type())
335   Вызывает force_pairs(g, apply_force)
338   Объявляет — edge_iterator e, e_end;
339   Цикл — for (boost::tie(e, e_end) = edges(g); e != e_end; ++e)
341     Объявляет — vertex_descriptor v = source(*e, g);
342     Объявляет — vertex_descriptor u = target(*e, g);
346     Вызывает ::boost::detail::maybe_jitter_point( topology, position, u, get(position, v))
349     Объявляет — typename Topology::point_difference_type delta = topology.difference(get(position, v), get(position, u));
351     Объявляет — double dist = topology.distance(get(position, u), get(position, v));
352     Объявляет — double fa = attractive_force(*e, k, dist, g);
354     Вызывает put(displacement, v, get(displacement, v) - (fa / dist) * delta)
355     Вызывает put(displacement, u, get(displacement, u) + (fa / dist) * delta)
358   Если (double temp = cool())
361     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
375   Иначе
377     Выходит из ближайшего цикла или switch — break;
329 Условие продолжения — (true)
```

<a id="sym-1662379"></a>

## boost::detail::fr_force_directed_layout::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 390 · function

```
void boost::detail::fr_force_directed_layout::run(const Graph & g,PositionMap position,const Topology & topology,AttractiveForce attractive_force,RepulsiveForce repulsive_force,ForcePairs force_pairs,Cooling cool,DisplacementMap displacement,const bgl_named_params<Param,Tag,Rest> &)
```

Передаёт управление fruchterman_reingold_force_directed_layout с аргументами g, position, topology, attractive_force, repulsive_force, force_pairs, cool, displacement. Сам вызов записан как отдельная инструкция.

AST · строки 390–399

```
396 Вызывает fruchterman_reingold_force_directed_layout(g, position, topology, attractive_force, repulsive_force, force_pairs, cool, displacement)
```

<a id="sym-1662380"></a>

## boost::detail::fr_force_directed_layout::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 408 · function

```
void boost::detail::fr_force_directed_layout::run(const Graph & g,PositionMap position,const Topology & topology,AttractiveForce attractive_force,RepulsiveForce repulsive_force,ForcePairs force_pairs,Cooling cool,param_not_found,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 408–422

```
414 Операция — typedef typename Topology::point_difference_type PointDiff;
415 Объявляет — std::vector< PointDiff > displacements(num_vertices(g));
416 Вызывает fruchterman_reingold_force_directed_layout(g, position, topology, attractive_force, repulsive_force, force_pairs, cool, make_iterator_property_map(displacements.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), PointDiff()))
```

<a id="sym-1662381"></a>

## boost::fruchterman_reingold_force_directed_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 429 · function

```
void boost::fruchterman_reingold_force_directed_layout(const Graph & g,PositionMap position,const Topology & topology,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 429–446

```
433 Операция — typedef typename get_param_type< vertex_displacement_t, bgl_named_params< Param, Tag, Rest > >::type D;
436 Вызывает detail::fr_force_directed_layout< D >::run(g, position, topology, choose_param(get_param(params, attractive_force_t()), square_distance_attractive_force()), choose_param(get_param(params, repulsive_force_t()), square_distance_repulsive_force()), choose_param(get_param(params, force_pairs_t()), make_grid_force_pairs(topology, position, g)), choose_param( get_param(params, cooling_t()), linear_cooling< double >(100)), get_param(params, vertex_displacement_t()), params)
```

<a id="sym-1662382"></a>

## boost::fruchterman_reingold_force_directed_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/fruchterman_reingold.hpp, строка 449 · function

```
void boost::fruchterman_reingold_force_directed_layout(const Graph & g,PositionMap position,const Topology & topology)
```

AST · строки 449–454

```
452 Вызывает fruchterman_reingold_force_directed_layout(g, position, topology, attractive_force(square_distance_attractive_force()))
```

<a id="sym-1662383"></a>

## boost::mean_geodesic_measure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 25 · function

```
result_type boost::mean_geodesic_measure::operator ()(distance_type d,const Graph & g)
```

AST · строки 25–37

```
27 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
28 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< DistanceType >))
29 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< ResultType >))
34 Возвращает (d == base_type::infinite_distance()) ? base_type::infinite_result() : div(result_type(d), result_type(num_vertices(g) - 1))
```

<a id="sym-1662384"></a>

## boost::measure_mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 44 · function

```
mean_geodesic_measure<Graph,typename property_traits<DistanceMap>::value_type,double> boost::measure_mean_geodesic(const Graph &,DistanceMap)
```

AST · строки 44–48

```
46 Возвращает mean_geodesic_measure< Graph, typename property_traits< DistanceMap >::value_type, double >()
```

<a id="sym-1662385"></a>

## boost::measure_mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 53 · function

```
mean_geodesic_measure<Graph,typename property_traits<DistanceMap>::value_type,T> boost::measure_mean_geodesic(const Graph &,DistanceMap)
```

AST · строки 53–57

```
55 Возвращает mean_geodesic_measure< Graph, typename property_traits< DistanceMap >::value_type, T >()
```

<a id="sym-1662386"></a>

## boost::mean_graph_distance_measure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 75 · function

```
result_type boost::mean_graph_distance_measure::operator ()(distance_type d,const Graph & g)
```

AST · строки 75–88

```
77 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
78 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< DistanceType >))
80 Если (d == base_type::infinite_distance())
82   Возвращает base_type::infinite_result()
84 Иначе
86   Возвращает d / result_type(num_vertices(g))
```

<a id="sym-1662387"></a>

## boost::measure_graph_mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 94 · function

```
mean_graph_distance_measure<Graph,typename property_traits<DistanceMap>::value_type> boost::measure_graph_mean_geodesic(const Graph &,DistanceMap)
```

AST · строки 94–98

```
96 Операция — typedef typename property_traits< DistanceMap >::value_type T;
97 Возвращает mean_graph_distance_measure< Graph, T >()
```

<a id="sym-1662388"></a>

## boost::mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 102 · function

```
Measure::result_type boost::mean_geodesic(const Graph & g,DistanceMap dist,Measure measure,Combinator combine)
```

AST · строки 102–110

```
105 Вызывает BOOST_CONCEPT_ASSERT((DistanceMeasureConcept< Measure, Graph >))
106 Операция — typedef typename Measure::distance_type Distance;
108 Объявляет — Distance n = detail::combine_distances(g, dist, combine, Distance(0));
109 Возвращает measure(n, g)
```

<a id="sym-1662389"></a>

## boost::mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 113 · function

```
Measure::result_type boost::mean_geodesic(const Graph & g,DistanceMap dist,Measure measure)
```

AST · строки 113–120

```
116 Вызывает BOOST_CONCEPT_ASSERT((DistanceMeasureConcept< Measure, Graph >))
117 Операция — typedef typename Measure::distance_type Distance;
119 Возвращает mean_geodesic(g, dist, measure, std::plus< Distance >())
```

<a id="sym-1662390"></a>

## boost::mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 123 · function

```
double boost::mean_geodesic(const Graph & g,DistanceMap dist)
```

AST · строки 123–126

```
125 Возвращает mean_geodesic(g, dist, measure_mean_geodesic(g, dist))
```

<a id="sym-1662391"></a>

## boost::mean_geodesic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 129 · function

```
T boost::mean_geodesic(const Graph & g,DistanceMap dist)
```

AST · строки 129–132

```
131 Возвращает mean_geodesic(g, dist, measure_mean_geodesic< T >(g, dist))
```

<a id="sym-1662392"></a>

## boost::all_mean_geodesics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 136 · function

```
property_traits<GeodesicMap>::value_type boost::all_mean_geodesics(const Graph & g,DistanceMatrixMap dist,GeodesicMap geo,Measure measure)
```

AST · строки 136–177

```
139 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
140 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
141 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
142 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMatrixMap, Vertex >))
144 Операция — typedef typename property_traits< DistanceMatrixMap >::value_type DistanceMap;
146 Вызывает BOOST_CONCEPT_ASSERT((DistanceMeasureConcept< Measure, Graph >))
147 Операция — typedef typename Measure::result_type Result;
148 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< GeodesicMap, Vertex >))
149 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< Result >))
155 Объявляет — Result inf = numeric_values< Result >::infinity();
156 Объявляет — Result sum = numeric_values< Result >::zero();
157 Объявляет — VertexIterator i, end;
158 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
160   Объявляет — DistanceMap dm = get(dist, *i);
161   Объявляет — Result r = mean_geodesic(g, dm, measure);
162   Вызывает put(geo, *i, r)
165   Если (r == inf)
167     Записывает в sum значение inf
169   Иначе
169     Если (sum != inf)
171       Обновляет sum операцией += с r
176 Возвращает sum / Result(num_vertices(g))
```

<a id="sym-1662393"></a>

## boost::all_mean_geodesics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 180 · function

```
property_traits<GeodesicMap>::value_type boost::all_mean_geodesics(const Graph & g,DistanceMatrixMap dist,GeodesicMap geo)
```

AST · строки 180–194

```
183 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
184 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
185 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMatrixMap, Vertex >))
187 Операция — typedef typename property_traits< DistanceMatrixMap >::value_type DistanceMap;
189 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< GeodesicMap, Vertex >))
190 Операция — typedef typename property_traits< GeodesicMap >::value_type Result;
192 Возвращает all_mean_geodesics( g, dist, geo, measure_mean_geodesic< Result >(g, DistanceMap()))
```

<a id="sym-1662394"></a>

## boost::small_world_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 197 · function

```
Measure::result_type boost::small_world_distance(const Graph & g,GeodesicMap geo,Measure measure)
```

AST · строки 197–206

```
200 Вызывает BOOST_CONCEPT_ASSERT((DistanceMeasureConcept< Measure, Graph >))
201 Операция — typedef typename Measure::result_type Result;
203 Объявляет — Result sum = detail::combine_distances(g, geo, std::plus< Result >(), Result(0));
205 Возвращает measure(sum, g)
```

<a id="sym-1662395"></a>

## boost::small_world_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/geodesic_distance.hpp, строка 209 · function

```
property_traits<GeodesicMap>::value_type boost::small_world_distance(const Graph & g,GeodesicMap geo)
```

AST · строки 209–213

```
212 Возвращает small_world_distance(g, geo, measure_graph_mean_geodesic(g, geo))
```

<a id="sym-1662396"></a>

## boost::incidence_graph_archetype::edge_descriptor::edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 49 · function

```
boost::incidence_graph_archetype::edge_descriptor::edge_descriptor()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1662397"></a>

## boost::incidence_graph_archetype::edge_descriptor::edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 50 · function

```
boost::incidence_graph_archetype::edge_descriptor::edge_descriptor(const detail::dummy_constructor &)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1662398"></a>

## boost::incidence_graph_archetype::edge_descriptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 51 · function

```
bool boost::incidence_graph_archetype::edge_descriptor::operator ==(const edge_descriptor &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1662399"></a>

## boost::incidence_graph_archetype::edge_descriptor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 52 · function

```
bool boost::incidence_graph_archetype::edge_descriptor::operator !=(const edge_descriptor &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1662400"></a>

## boost::incidence_graph_archetype::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 64 · function

```
vertex_descriptor boost::incidence_graph_archetype::null_vertex()
```

Возвращает результат vertex_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает vertex_descriptor()
```

<a id="sym-1662401"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 67 · function

```
V boost::source(const typename incidence_graph_archetype<V,D,P,B>::edge_descriptor &,const incidence_graph_archetype<V,D,P,B> &)
```

AST · строки 67–72

```
71 Возвращает V(static_object< detail::dummy_constructor >::get())
```

<a id="sym-1662402"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 74 · function

```
V boost::target(const typename incidence_graph_archetype<V,D,P,B>::edge_descriptor &,const incidence_graph_archetype<V,D,P,B> &)
```

AST · строки 74–79

```
78 Возвращает V(static_object< detail::dummy_constructor >::get())
```

<a id="sym-1662403"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 84 · function

```
boost::out_edges(const V &,const incidence_graph_archetype<V,D,P,B> &)
```

AST · строки 84–89

```
86 Операция — typedef typename incidence_graph_archetype< V, D, P, B >::out_edge_iterator Iter;
88 Возвращает std::make_pair(Iter(), Iter())
```

<a id="sym-1662404"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 92 · function

```
incidence_graph_archetype<V,D,P,B>::degree_size_type boost::out_degree(const V &,const incidence_graph_archetype<V,D,P,B> &)
```

AST · строки 92–96

```
95 Возвращает 0
```

<a id="sym-1662405"></a>

## boost::adjacency_graph_archetype::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 122 · function

```
vertex_descriptor boost::adjacency_graph_archetype::null_vertex()
```

Возвращает результат vertex_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает vertex_descriptor()
```

<a id="sym-1662406"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 128 · function

```
boost::adjacent_vertices(const V &,const adjacency_graph_archetype<V,D,P,B> &)
```

AST · строки 128–133

```
130 Операция — typedef typename adjacency_graph_archetype< V, D, P, B >::adjacency_iterator Iter;
132 Возвращает std::make_pair(Iter(), Iter())
```

<a id="sym-1662407"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 136 · function

```
adjacency_graph_archetype<V,D,P,B>::degree_size_type boost::out_degree(const V &,const adjacency_graph_archetype<V,D,P,B> &)
```

AST · строки 136–140

```
139 Возвращает 0
```

<a id="sym-1662408"></a>

## boost::vertex_list_graph_archetype::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 176 · function

```
vertex_descriptor boost::vertex_list_graph_archetype::null_vertex()
```

Возвращает результат vertex_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает vertex_descriptor()
```

<a id="sym-1662409"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 182 · function

```
boost::vertices(const vertex_list_graph_archetype<V,D,P,B> &)
```

AST · строки 182–187

```
184 Операция — typedef typename vertex_list_graph_archetype< V, D, P, B >::vertex_iterator Iter;
186 Возвращает std::make_pair(Iter(), Iter())
```

<a id="sym-1662410"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 191 · function

```
vertex_list_graph_archetype<V,D,P,B>::vertices_size_type boost::num_vertices(const vertex_list_graph_archetype<V,D,P,B> &)
```

AST · строки 191–194

```
193 Возвращает 0
```

<a id="sym-1662411"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 198 · function

```
vertex_list_graph_archetype<V,D,P,B>::degree_size_type boost::out_degree(const V &,const vertex_list_graph_archetype<V,D,P,B> &)
```

AST · строки 198–202

```
201 Возвращает 0
```

<a id="sym-1662412"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 254 · function

```
property_map<property_graph_archetype<G,P,V>,P>::type boost::get(P,property_graph_archetype<G,P,V> &)
```

AST · строки 254–259

```
257 Объявляет — typename property_map< property_graph_archetype< G, P, V >, P >::type pmap;
258 Возвращает pmap
```

<a id="sym-1662413"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 262 · function

```
property_map<property_graph_archetype<G,P,V>,P>::const_type boost::get(P,const property_graph_archetype<G,P,V> &)
```

AST · строки 262–268

```
265 Объявляет — typename property_map< property_graph_archetype< G, P, V >, P >::const_type pmap;
267 Возвращает pmap
```

<a id="sym-1662414"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 273 · function

```
property_traits<typename property_map<property_graph_archetype<G,P,V>,P>::const_type>::value_type boost::get(P p,const property_graph_archetype<G,P,V> & g,K k)
```

AST · строки 273–276

```
275 Возвращает get(get(p, g), k)
```

<a id="sym-1662415"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 279 · function

```
void boost::put(P p,property_graph_archetype<G,P,V> & g,const Key & key,const V & value)
```

AST · строки 279–286

```
282 Операция — typedef typename boost::property_map< property_graph_archetype< G, P, V >, P >::type Map;
284 Объявляет — Map pmap = get(p, g);
285 Вызывает put(pmap, key, value)
```

<a id="sym-1662416"></a>

## boost::color_value_archetype::color_value_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 290 · function

```
boost::color_value_archetype::color_value_archetype()
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1662417"></a>

## boost::color_value_archetype::color_value_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 291 · function

```
boost::color_value_archetype::color_value_archetype(detail::dummy_constructor)
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1662418"></a>

## boost::color_value_archetype::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 292 · function

```
bool boost::color_value_archetype::operator ==(const color_value_archetype &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–292

```
292 Возвращает true
```

<a id="sym-1662419"></a>

## boost::color_value_archetype::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 293 · function

```
bool boost::color_value_archetype::operator !=(const color_value_archetype &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–293

```
293 Возвращает true
```

<a id="sym-1662420"></a>

## boost::color_traits::white

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 297 · function

```
color_value_archetype boost::color_traits::white()
```

AST · строки 297–301

```
299 Возвращает color_value_archetype( static_object< detail::dummy_constructor >::get())
```

<a id="sym-1662421"></a>

## boost::color_traits::gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 302 · function

```
color_value_archetype boost::color_traits::gray()
```

AST · строки 302–306

```
304 Возвращает color_value_archetype( static_object< detail::dummy_constructor >::get())
```

<a id="sym-1662422"></a>

## boost::color_traits::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 307 · function

```
color_value_archetype boost::color_traits::black()
```

AST · строки 307–311

```
309 Возвращает color_value_archetype( static_object< detail::dummy_constructor >::get())
```

<a id="sym-1662423"></a>

## boost::buffer_archetype::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 317 · function

```
void boost::buffer_archetype::push(const T &)
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-1662424"></a>

## boost::buffer_archetype::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 318 · function

```
void boost::buffer_archetype::pop()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1662425"></a>

## boost::buffer_archetype::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 319 · function

```
T & boost::buffer_archetype::top()
```

Границы Ctags · строки 319–319

```
319 Возвращает static_object< T >::get()
```

<a id="sym-1662426"></a>

## boost::buffer_archetype::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 320 · function

```
const T & boost::buffer_archetype::top() const
```

Границы Ctags · строки 320–320

```
320 Возвращает static_object< T >::get()
```

<a id="sym-1662427"></a>

## boost::buffer_archetype::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_archetypes.hpp, строка 321 · function

```
bool boost::buffer_archetype::empty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 321–321

```
321 Возвращает true
```

<a id="sym-1662428"></a>

## boost::graph_as_tree_base::graph_as_tree_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 34 · function

```
boost::graph_as_tree_base::graph_as_tree_base(Graph & g,Node root)
```

AST · строки 34–34

```
34 Инициализирует — : _g(g), _root(root)
34 Пустое тело функции.
```

<a id="sym-1662429"></a>

## boost::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 36 · function

```
Node boost::root(const Tree & t)
```

AST · строки 36–36

```
36 Возвращает t._root
```

<a id="sym-1662430"></a>

## boost::children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 39 · function

```
std::pair<ChIt,ChIt> boost::children(N n,const Tree & t)
```

Возвращает результат adjacent_vertices с аргументами n, t._g. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает adjacent_vertices(n, t._g)
```

<a id="sym-1662431"></a>

## boost::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 44 · function

```
Node boost::parent(N n,const Tree & t)
```

AST · строки 44–47

```
46 Возвращает boost::get(t.parent_pa(), n)
```

<a id="sym-1662432"></a>

## boost::graph_as_tree::graph_as_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 67 · function

```
boost::graph_as_tree::graph_as_tree(Graph & g,Node root)
```

AST · строки 67–67

```
67 Инициализирует — : super(g, root)
67 Пустое тело функции.
```

<a id="sym-1662433"></a>

## boost::graph_as_tree::graph_as_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 69 · function

```
boost::graph_as_tree::graph_as_tree(Graph & g,Node root,ParentMap p)
```

AST · строки 69–74

```
69 Инициализирует — : super(g, root), _p(p)
71 Вызывает breadth_first_search(g, root, visitor(make_bfs_visitor( record_predecessors(p, boost::on_tree_edge()))))
```

<a id="sym-1662434"></a>

## boost::graph_as_tree::parent_pa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 75 · function

```
ParentMap boost::graph_as_tree::parent_pa() const
```

AST · строки 75–75

```
75 Возвращает _p
```

<a id="sym-1662435"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 122 · function

```
property_map<Graph,Property>::type boost::get(Property p,graph_as_tree<Graph,P,N,C> & g)
```

Возвращает результат get с аргументами p, g._g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
125 Возвращает get(p, g._g)
```

<a id="sym-1662436"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 130 · function

```
property_map<Graph,Property>::const_type boost::get(Property p,const graph_as_tree<Graph,P,N,C> & g)
```

AST · строки 130–135

```
133 Объявляет — const Graph& gref = g._g;
134 Возвращает get(p, gref)
```

<a id="sym-1662437"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 141 · function

```
property_traits<typename property_map<Graph,Property>::const_type>::value_type boost::get(Property p,const graph_as_tree<Graph,P,N,C> & g,const Key & k)
```

Возвращает результат get с аргументами p, g._g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает get(p, g._g, k)
```

<a id="sym-1662438"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_as_tree.hpp, строка 148 · function

```
void boost::put(Property p,const graph_as_tree<Graph,P,N,C> & g,const Key & k,const Value & val)
```

Передаёт управление put с аргументами p, g._g, k, val. Сам вызов записан как отдельная инструкция.

AST · строки 148–152

```
151 Вызывает put(p, g._g, k, val)
```

<a id="sym-1662439"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 47 · prototype

```
T::ThereReallyIsNoMemberByThisNameInT boost::vertices(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662440"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 52 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(MultiPassInputIterator)
```

AST файла · строки 52–54

```
53 Вызывает BOOST_CONCEPT_ASSERT((InputIterator< T >))
```

<a id="sym-1662441"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 66 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(Graph)
```

AST · строки 66–71

```
68 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructible< vertex_descriptor >))
69 Вызывает BOOST_CONCEPT_ASSERT((EqualityComparable< vertex_descriptor >))
70 Вызывает BOOST_CONCEPT_ASSERT((Assignable< vertex_descriptor >))
```

<a id="sym-1662442"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 87 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(IncidenceGraph)
```

AST · строки 87–102

```
89 Вызывает BOOST_CONCEPT_ASSERT((MultiPassInputIterator< out_edge_iterator >))
90 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructible< edge_descriptor >))
91 Вызывает BOOST_CONCEPT_ASSERT((EqualityComparable< edge_descriptor >))
92 Вызывает BOOST_CONCEPT_ASSERT((Assignable< edge_descriptor >))
93 Вызывает BOOST_CONCEPT_ASSERT( (Convertible< traversal_category, incidence_graph_tag >))
96 Записывает в p значение out_edges(u, g)
97 Записывает в n значение out_degree(u, g)
98 Записывает в e значение *p.first
99 Записывает в u значение source(e, g)
100 Записывает в v значение target(e, g)
101 Вызывает const_constraints(g)
```

<a id="sym-1662443"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 103 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 103–110

```
105 Записывает в p значение out_edges(u, cg)
106 Записывает в n значение out_degree(u, cg)
107 Записывает в e значение *p.first
108 Записывает в u значение source(e, cg)
109 Записывает в v значение target(e, cg)
```

<a id="sym-1662444"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 123 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(BidirectionalGraph)
```

AST · строки 123–137

```
125 Вызывает BOOST_CONCEPT_ASSERT((MultiPassInputIterator< in_edge_iterator >))
126 Вызывает BOOST_CONCEPT_ASSERT( (Convertible< traversal_category, bidirectional_graph_tag >))
129 Вызывает BOOST_STATIC_ASSERT((boost::mpl::not_< boost::is_same< in_edge_iterator, void > >::value))
132 Записывает в p значение in_edges(v, g)
133 Записывает в n значение in_degree(v, g)
134 Записывает в n значение degree(v, g)
135 Записывает в e значение *p.first
136 Вызывает const_constraints(g)
```

<a id="sym-1662445"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 138 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 138–144

```
140 Записывает в p значение in_edges(v, cg)
141 Записывает в n значение in_degree(v, cg)
142 Записывает в n значение degree(v, cg)
143 Записывает в e значение *p.first
```

<a id="sym-1662446"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 157 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(AdjacencyGraph)
```

AST · строки 157–169

```
159 Вызывает BOOST_CONCEPT_ASSERT((MultiPassInputIterator< adjacency_iterator >))
160 Вызывает BOOST_CONCEPT_ASSERT( (Convertible< traversal_category, adjacency_graph_tag >))
163 Вызывает BOOST_STATIC_ASSERT((boost::mpl::not_< boost::is_same< adjacency_iterator, void > >::value))
166 Записывает в p значение adjacent_vertices(v, g)
167 Записывает в v значение *p.first
168 Вызывает const_constraints(g)
```

<a id="sym-1662447"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 170 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 170–170

```
170 Записывает в p значение adjacent_vertices(v, cg)
```

<a id="sym-1662448"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 182 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(VertexListGraph)
```

AST · строки 182–204

```
184 Вызывает BOOST_CONCEPT_ASSERT((MultiPassInputIterator< vertex_iterator >))
185 Вызывает BOOST_CONCEPT_ASSERT( (Convertible< traversal_category, vertex_list_graph_tag >))
188 Вызывает BOOST_STATIC_ASSERT((boost::mpl::not_< boost::is_same< vertex_iterator, void > >::value))
190 Вызывает BOOST_STATIC_ASSERT((boost::mpl::not_< boost::is_same< vertices_size_type, void > >::value))
193 Ветка препроцессора — #ifdef BOOST_VECTOR_AS_GRAPH_GRAPH_ADL_HACK
199   Объявляет — using boost::vertices;
201 Записывает в p значение vertices(g)
202 Записывает в v значение *p.first
203 Вызывает const_constraints(g)
```

<a id="sym-1662449"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 205 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 205–219

```
207 Ветка препроцессора — #ifdef BOOST_VECTOR_AS_GRAPH_GRAPH_ADL_HACK
213   Объявляет — using boost::vertices;
216 Записывает в p значение vertices(cg)
217 Записывает в v значение *p.first
218 Записывает в V значение num_vertices(cg)
```

<a id="sym-1662450"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 233 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(EdgeListGraph)
```

AST · строки 233–252

```
235 Вызывает BOOST_CONCEPT_ASSERT((MultiPassInputIterator< edge_iterator >))
236 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructible< edge_descriptor >))
237 Вызывает BOOST_CONCEPT_ASSERT((EqualityComparable< edge_descriptor >))
238 Вызывает BOOST_CONCEPT_ASSERT((Assignable< edge_descriptor >))
239 Вызывает BOOST_CONCEPT_ASSERT( (Convertible< traversal_category, edge_list_graph_tag >))
242 Вызывает BOOST_STATIC_ASSERT( (boost::mpl::not_< boost::is_same< edge_iterator, void > >::value))
244 Вызывает BOOST_STATIC_ASSERT((boost::mpl::not_< boost::is_same< edges_size_type, void > >::value))
247 Записывает в p значение edges(g)
248 Записывает в e значение *p.first
249 Записывает в u значение source(e, g)
250 Записывает в v значение target(e, g)
251 Вызывает const_constraints(g)
```

<a id="sym-1662451"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 253 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 253–260

```
255 Записывает в p значение edges(cg)
256 Записывает в E значение num_edges(cg)
257 Записывает в e значение *p.first
258 Записывает в u значение source(e, cg)
259 Записывает в v значение target(e, cg)
```

<a id="sym-1662452"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 279 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(EdgeMutableGraph)
```

AST · строки 279–285

```
281 Записывает в p значение add_edge(u, v, g)
282 Вызывает remove_edge(u, v, g)
283 Вызывает remove_edge(e, g)
284 Вызывает clear_vertex(v, g)
```

<a id="sym-1662453"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 295 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(VertexMutableGraph)
```

AST · строки 295–299

```
297 Записывает в v значение add_vertex(g)
298 Вызывает remove_vertex(v, g)
```

<a id="sym-1662454"></a>

## boost::concepts::dummy_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 309 · function

```
bool boost::concepts::dummy_edge_predicate::operator ()(const edge_descriptor &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–309

```
309 Возвращает false
```

<a id="sym-1662455"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 314 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(MutableIncidenceGraph)
```

AST · строки 314–318

```
316 Вызывает remove_edge(iter, g)
317 Вызывает remove_out_edge_if(u, p, g)
```

<a id="sym-1662456"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 328 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(MutableBidirectionalGraph)
```

Передаёт управление remove_in_edge_if с аргументами u, p, g. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает remove_in_edge_if(u, p, g)
```

<a id="sym-1662457"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 340 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(MutableEdgeListGraph)
```

Передаёт управление remove_edge_if с аргументами p, g. Сам вызов записан как отдельная инструкция.

AST · строки 340–340

```
340 Вызывает remove_edge_if(p, g)
```

<a id="sym-1662458"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 348 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(VertexMutablePropertyGraph)
```

AST · строки 348–348

```
348 Записывает в v значение add_vertex(vp, g)
```

<a id="sym-1662459"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 358 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(EdgeMutablePropertyGraph)
```

AST · строки 358–358

```
358 Записывает в p значение add_edge(u, v, ep, g)
```

<a id="sym-1662460"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 369 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(AdjacencyMatrix)
```

AST · строки 369–373

```
371 Записывает в p значение edge(u, v, g)
372 Вызывает const_constraints(g)
```

<a id="sym-1662461"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 374 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 374–374

```
374 Записывает в p значение edge(u, v, cg)
```

<a id="sym-1662462"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 384 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(ReadablePropertyGraph)
```

AST · строки 384–389

```
386 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< const_Map, X >))
388 Вызывает const_constraints(g)
```

<a id="sym-1662463"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 390 · function

```
void boost::concepts::const_constraints(const G & cg)
```

AST · строки 390–395

```
392 Объявляет — const_Map pmap = get(Property(), cg);
393 Записывает в pval значение get(Property(), cg, x)
394 Вызывает ignore_unused_variable_warning(pmap)
```

<a id="sym-1662464"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 405 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(PropertyGraph)
```

AST · строки 405–413

```
407 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< Map, X >))
409 Объявляет — Map pmap = get(Property(), g);
410 Записывает в pval значение get(Property(), g, x)
411 Вызывает put(Property(), g, x, pval)
412 Вызывает ignore_unused_variable_warning(pmap)
```

<a id="sym-1662465"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 425 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(LvaluePropertyGraph)
```

AST · строки 425–431

```
427 Вызывает BOOST_CONCEPT_ASSERT((LvaluePropertyMapConcept< const_Map, X >))
429 Записывает в pval значение get(Property(), g, x)
430 Вызывает put(Property(), g, x, pval)
```

<a id="sym-1662466"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 448 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(VertexIndexGraph)
```

AST · строки 448–462

```
450 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
451 Операция — typedef typename property_map< Graph, vertex_index_t >::type Map;
452 Операция — typedef unsigned Index;
453 Объявляет — Map m = get(vertex_index, g);
454 Объявляет — Index x = get(vertex_index, g, Vertex());
455 Вызывает ignore_unused_variable_warning(m)
456 Вызывает ignore_unused_variable_warning(x)
459 Вызывает renumber_vertex_indices(g)
461 Вызывает const_constraints(g)
```

<a id="sym-1662467"></a>

## boost::concepts::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_concepts.hpp, строка 463 · function

```
void boost::concepts::const_constraints(const Graph & g_)
```

AST · строки 463–468

```
465 Операция — typedef typename property_map< Graph, vertex_index_t >::const_type Map;
466 Объявляет — Map m = get(vertex_index, g_);
467 Вызывает ignore_unused_variable_warning(m)
```

<a id="sym-1662468"></a>

## boost::graph::sort_edge_by_origin::sort_edge_by_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 29 · function

```
boost::graph::sort_edge_by_origin::sort_edge_by_origin(Graph & g)
```

AST · строки 29–29

```
29 Инициализирует — : g(g)
29 Пустое тело функции.
```

<a id="sym-1662469"></a>

## boost::graph::sort_edge_by_origin::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 31 · function

```
bool boost::graph::sort_edge_by_origin::operator ()(edge_type a,edge_type b)
```

AST · строки 31–35

```
33 Возвращает source(a, g) == source(b, g) ? target(a, g) < target(b, g) : source(a, g) < source(b, g)
```

<a id="sym-1662470"></a>

## boost::graph::equal_edge::equal_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 46 · function

```
boost::graph::equal_edge::equal_edge(Graph & g)
```

AST · строки 46–46

```
46 Инициализирует — : g(g)
46 Пустое тело функции.
```

<a id="sym-1662471"></a>

## boost::graph::equal_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 48 · function

```
bool boost::graph::equal_edge::operator ()(edge_type a,edge_type b)
```

AST · строки 48–51

```
50 Возвращает source(a, g) == source(b, g) && target(a, g) == target(b, g)
```

<a id="sym-1662472"></a>

## boost::graph::num_dup_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 57 · function

```
unsigned long boost::graph::num_dup_edges(Graph & g)
```

AST · строки 57–72

```
59 Операция — typedef typename graph_traits< Graph >::edge_iterator e_iterator_type;
60 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_type;
62 Объявляет — std::list< edge_type > all_edges;
64 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph) { all_edges.push_back(e); }
66 Объявляет — sort_edge_by_origin< Graph > cmp1(g);
67 Вызывает all_edges.sort(cmp1)
68 Объявляет — equal_edge< Graph > cmp2(g);
69 Вызывает all_edges.unique(cmp2)
71 Возвращает num_edges(g) - all_edges.size()
```

<a id="sym-1662473"></a>

## boost::graph::dup_edge_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 75 · function

```
std::map<unsigned long,unsigned long> boost::graph::dup_edge_dist(Graph & g)
```

AST · строки 75–97

```
77 Объявляет — std::map< unsigned long, unsigned long > dist;
78 Операция — typedef typename graph_traits< Graph >::adjacency_iterator a_iterator_type;
80 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_type;
82 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
96 Возвращает dist
```

<a id="sym-1662474"></a>

## boost::graph::degree_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 100 · function

```
std::map<unsigned long,unsigned long> boost::graph::degree_dist(Graph & g)
```

AST · строки 100–110

```
102 Объявляет — std::map< unsigned long, unsigned long > dist;
103 Операция — typedef typename graph_traits< Graph >::adjacency_iterator a_iterator_type;
105 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_type;
107 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) { dist[out_degree(v, g)] += 1; }
109 Возвращает dist
```

<a id="sym-1662475"></a>

## boost::graph::weight_degree_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_stats.hpp, строка 113 · function

```
std::map<unsigned long,double> boost::graph::weight_degree_dist(Graph & g)
```

AST · строки 113–143

```
115 Объявляет — std::map< unsigned long, double > dist, n;
116 Операция — typedef typename graph_traits< Graph >::adjacency_iterator a_iterator_type;
118 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_type;
119 Операция — typedef typename property_map< Graph, edge_weight_t >::const_type edge_map_type;
121 Операция — typedef typename property_traits< edge_map_type >::value_type edge_weight_type;
124 Объявляет — typename property_map< Graph, edge_weight_t >::type em = get(edge_weight, g);
127 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
135 Цикл — for (std::map< unsigned long, double >::iterator iter = dist.begin(); iter != dist.end(); ++iter)
138   Вызывает BOOST_ASSERT(n[iter->first] != 0)
139   Обновляет dist[iter->first] операцией /= с n[iter->first]
142 Возвращает dist
```

<a id="sym-1662476"></a>

## boost::graph_traits::BOOST_GRAPH_PULL_OPT_MEMBER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 75 · prototype

```
vertices_size_type boost::graph_traits::BOOST_GRAPH_PULL_OPT_MEMBER(edges_size_type)
```

[Одноимённые определения макроса](macros.md#macro-76)

<a id="sym-1662477"></a>

## boost::graph_traits::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 84 · function

```
graph_traits<G>::vertex_descriptor boost::graph_traits::null_vertex()
```

Возвращает результат G::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает G::null_vertex()
```

<a id="sym-1662478"></a>

## boost::detail::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 102 · function

```
bool boost::detail::is_directed(directed_tag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1662479"></a>

## boost::detail::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 103 · function

```
bool boost::detail::is_directed(undirected_tag)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1662480"></a>

## boost::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 107 · function

```
bool boost::is_directed(const Graph &)
```

AST · строки 107–111

```
109 Операция — typedef typename graph_traits< Graph >::directed_category Cat;
110 Возвращает detail::is_directed(Cat())
```

<a id="sym-1662481"></a>

## boost::is_undirected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 114 · function

```
bool boost::is_undirected(const Graph & g)
```

AST · строки 114–117

```
116 Возвращает !is_directed(g)
```

<a id="sym-1662482"></a>

## boost::detail::allows_parallel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 153 · function

```
bool boost::detail::allows_parallel(allow_parallel_edge_tag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–153

```
153 Возвращает true
```

<a id="sym-1662483"></a>

## boost::detail::allows_parallel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 154 · function

```
bool boost::detail::allows_parallel(disallow_parallel_edge_tag)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–154

```
154 Возвращает false
```

<a id="sym-1662484"></a>

## boost::allows_parallel_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 157 · function

```
bool boost::allows_parallel_edges(const Graph &)
```

AST · строки 157–161

```
159 Операция — typedef typename graph_traits< Graph >::edge_parallel_category Cat;
160 Возвращает detail::allows_parallel(Cat())
```

<a id="sym-1662485"></a>

## std::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 435 · function

```
T std::source(pair<T,T> p,const G &)
```

AST · строки 435–438

```
437 Возвращает p.first
```

<a id="sym-1662486"></a>

## std::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_traits.hpp, строка 440 · function

```
T std::target(pair<T,T> p,const G &)
```

AST · строки 440–443

```
442 Возвращает p.second
```

<a id="sym-1662487"></a>

## boost::incident

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 37 · function

```
std::pair<typename graph_traits<UndirectedGraph>::vertex_descriptor,typename graph_traits<UndirectedGraph>::vertex_descriptor> boost::incident(typename graph_traits<UndirectedGraph>::edge_descriptor e,UndirectedGraph & g)
```

AST · строки 37–41

```
40 Возвращает std::make_pair(source(e, g), target(e, g))
```

<a id="sym-1662488"></a>

## boost::incident_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 48 · function

```
std::pair<typename graph_traits<Graph>::out_edge_iterator,typename graph_traits<Graph>::out_edge_iterator> boost::incident_edges(typename graph_traits<Graph>::vertex_descriptor u,Graph & g)
```

Возвращает результат out_edges с аргументами u, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает out_edges(u, g)
```

<a id="sym-1662489"></a>

## boost::opposite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 54 · function

```
graph_traits<Graph>::vertex_descriptor boost::opposite(typename graph_traits<Graph>::edge_descriptor e,typename graph_traits<Graph>::vertex_descriptor v,const Graph & g)
```

AST · строки 54–65

```
58 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
59 Если (v == source(e, g))
60   Возвращает target(e, g)
61 Иначе
61   Если (v == target(e, g))
62     Возвращает source(e, g)
63   Иначе
64     Возвращает vertex_descriptor()
```

<a id="sym-1662490"></a>

## boost::incident_from_predicate::incident_from_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 72 · function

```
boost::incident_from_predicate::incident_from_predicate(Vertex u,const Graph & g)
```

AST · строки 72–72

```
72 Инициализирует — : m_u(u), m_g(g)
72 Пустое тело функции.
```

<a id="sym-1662491"></a>

## boost::incident_from_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 73 · function

```
bool boost::incident_from_predicate::operator ()(const Edge & e) const
```

AST · строки 73–76

```
75 Возвращает source(e, m_g) == m_u
```

<a id="sym-1662492"></a>

## boost::incident_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 81 · function

```
incident_from_predicate<Vertex,Graph> boost::incident_from(Vertex u,const Graph & g)
```

AST · строки 81–85

```
84 Возвращает incident_from_predicate< Vertex, Graph >(u, g)
```

<a id="sym-1662493"></a>

## boost::incident_to_predicate::incident_to_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 89 · function

```
boost::incident_to_predicate::incident_to_predicate(Vertex u,const Graph & g)
```

AST · строки 89–89

```
89 Инициализирует — : m_u(u), m_g(g)
89 Пустое тело функции.
```

<a id="sym-1662494"></a>

## boost::incident_to_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 90 · function

```
bool boost::incident_to_predicate::operator ()(const Edge & e) const
```

AST · строки 90–93

```
92 Возвращает target(e, m_g) == m_u
```

<a id="sym-1662495"></a>

## boost::incident_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 98 · function

```
incident_to_predicate<Vertex,Graph> boost::incident_to(Vertex u,const Graph & g)
```

AST · строки 98–102

```
101 Возвращает incident_to_predicate< Vertex, Graph >(u, g)
```

<a id="sym-1662496"></a>

## boost::incident_on_predicate::incident_on_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 106 · function

```
boost::incident_on_predicate::incident_on_predicate(Vertex u,const Graph & g)
```

AST · строки 106–106

```
106 Инициализирует — : m_u(u), m_g(g)
106 Пустое тело функции.
```

<a id="sym-1662497"></a>

## boost::incident_on_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 107 · function

```
bool boost::incident_on_predicate::operator ()(const Edge & e) const
```

AST · строки 107–110

```
109 Возвращает source(e, m_g) == m_u || target(e, m_g) == m_u
```

<a id="sym-1662498"></a>

## boost::incident_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 115 · function

```
incident_on_predicate<Vertex,Graph> boost::incident_on(Vertex u,const Graph & g)
```

AST · строки 115–119

```
118 Возвращает incident_on_predicate< Vertex, Graph >(u, g)
```

<a id="sym-1662499"></a>

## boost::connects_predicate::connects_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 123 · function

```
boost::connects_predicate::connects_predicate(Vertex u,Vertex v,const Graph & g)
```

AST · строки 123–126

```
124 Инициализирует — : m_u(u), m_v(v), m_g(g)
125 Пустое тело функции.
```

<a id="sym-1662500"></a>

## boost::connects_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 127 · function

```
bool boost::connects_predicate::operator ()(const Edge & e) const
```

AST · строки 127–134

```
129 Если (is_directed(m_g))
130   Возвращает source(e, m_g) == m_u && target(e, m_g) == m_v
131 Иначе
132   Возвращает (source(e, m_g) == m_u && target(e, m_g) == m_v) || (source(e, m_g) == m_v && target(e, m_g) == m_u)
```

<a id="sym-1662501"></a>

## boost::connects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 139 · function

```
connects_predicate<Vertex,Graph> boost::connects(Vertex u,Vertex v,const Graph & g)
```

AST · строки 139–143

```
142 Возвращает connects_predicate< Vertex, Graph >(u, v, g)
```

<a id="sym-1662502"></a>

## boost::print_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 149 · function

```
void boost::print_in_edges(const IncidenceGraph & G,Name name,std::ostream & os=std::cout)
```

AST · строки 149–161

```
152 Объявляет — typename graph_traits< IncidenceGraph >::vertex_iterator ui, ui_end;
153 Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
155   Операция — os << get(name, *ui) << " <-- "
156   Объявляет — typename graph_traits< IncidenceGraph >::in_edge_iterator ei, ei_end;
157   Цикл — for (boost::tie(ei, ei_end) = in_edges(*ui, G); ei != ei_end; ++ei)
158     Операция — os << get(name, source(*ei, G)) << " "
159   Операция — os << '\n'
```

<a id="sym-1662503"></a>

## boost::print_graph_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 164 · function

```
void boost::print_graph_dispatch(const IncidenceGraph & G,Name name,directed_tag,std::ostream & os=std::cout)
```

AST · строки 164–176

```
167 Объявляет — typename graph_traits< IncidenceGraph >::vertex_iterator ui, ui_end;
168 Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
170   Операция — os << get(name, *ui) << " --> "
171   Объявляет — typename graph_traits< IncidenceGraph >::out_edge_iterator ei, ei_end;
172   Цикл — for (boost::tie(ei, ei_end) = out_edges(*ui, G); ei != ei_end; ++ei)
173     Операция — os << get(name, target(*ei, G)) << " "
174   Операция — os << '\n'
```

<a id="sym-1662504"></a>

## boost::print_graph_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 178 · function

```
void boost::print_graph_dispatch(const IncidenceGraph & G,Name name,undirected_tag,std::ostream & os=std::cout)
```

AST · строки 178–190

```
181 Объявляет — typename graph_traits< IncidenceGraph >::vertex_iterator ui, ui_end;
182 Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
184   Операция — os << get(name, *ui) << " <--> "
185   Объявляет — typename graph_traits< IncidenceGraph >::out_edge_iterator ei, ei_end;
186   Цикл — for (boost::tie(ei, ei_end) = out_edges(*ui, G); ei != ei_end; ++ei)
187     Операция — os << get(name, target(*ei, G)) << " "
188   Операция — os << '\n'
```

<a id="sym-1662505"></a>

## boost::print_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 192 · function

```
void boost::print_graph(const IncidenceGraph & G,Name name,std::ostream & os=std::cout)
```

AST · строки 192–197

```
195 Операция — typedef typename graph_traits< IncidenceGraph >::directed_category Cat;
196 Вызывает print_graph_dispatch(G, name, Cat(), os)
```

<a id="sym-1662506"></a>

## boost::print_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 199 · function

```
void boost::print_graph(const IncidenceGraph & G,std::ostream & os=std::cout)
```

AST · строки 199–202

```
201 Вызывает print_graph(G, get(vertex_index, G), os)
```

<a id="sym-1662507"></a>

## boost::print_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 205 · function

```
void boost::print_edges(const EdgeListGraph & G,Name name,std::ostream & os=std::cout)
```

AST · строки 205–213

```
208 Объявляет — typename graph_traits< EdgeListGraph >::edge_iterator ei, ei_end;
209 Цикл — for (boost::tie(ei, ei_end) = edges(G); ei != ei_end; ++ei)
210   Операция — os << "(" << get(name, source(*ei, G)) << "," << get(name, target(*ei, G)) << ") "
212 Операция — os << '\n'
```

<a id="sym-1662508"></a>

## boost::print_edges2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 216 · function

```
void boost::print_edges2(const EdgeListGraph & G,VertexName vname,EdgeName ename,std::ostream & os=std::cout)
```

AST · строки 216–224

```
219 Объявляет — typename graph_traits< EdgeListGraph >::edge_iterator ei, ei_end;
220 Цикл — for (boost::tie(ei, ei_end) = edges(G); ei != ei_end; ++ei)
221   Операция — os << get(ename, *ei) << "(" << get(vname, source(*ei, G)) << "," << get(vname, target(*ei, G)) << ") "
223 Операция — os << '\n'
```

<a id="sym-1662509"></a>

## boost::print_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 227 · function

```
void boost::print_vertices(const VertexListGraph & G,Name name,std::ostream & os=std::cout)
```

AST · строки 227–234

```
230 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator vi, vi_end;
231 Цикл — for (boost::tie(vi, vi_end) = vertices(G); vi != vi_end; ++vi)
232   Операция — os << get(name, *vi) << " "
233 Операция — os << '\n'
```

<a id="sym-1662510"></a>

## boost::is_adj_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 237 · function

```
bool boost::is_adj_dispatch(Graph & g,Vertex a,Vertex b,bidirectional_tag)
```

AST · строки 237–258

```
239 Объявляет — typename graph_traits< Graph >::adjacency_iterator vi, viend, adj_found;
240 Записывает в boost::tie(vi, viend) значение adjacent_vertices(a, g)
241 Записывает в adj_found значение std::find(vi, viend, b)
242 Если (adj_found == viend)
243   Возвращает false
245 Объявляет — typename graph_traits< Graph >::out_edge_iterator oi, oiend, out_found;
246 Записывает в boost::tie(oi, oiend) значение out_edges(a, g)
247 Записывает в out_found значение std::find_if(oi, oiend, incident_to(b, g))
248 Если (out_found == oiend)
249   Возвращает false
251 Объявляет — typename graph_traits< Graph >::in_edge_iterator ii, iiend, in_found;
252 Записывает в boost::tie(ii, iiend) значение in_edges(b, g)
253 Записывает в in_found значение std::find_if(ii, iiend, incident_from(a, g))
254 Если (in_found == iiend)
255   Возвращает false
257 Возвращает true
```

<a id="sym-1662511"></a>

## boost::is_adj_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 260 · function

```
bool boost::is_adj_dispatch(Graph & g,Vertex a,Vertex b,directed_tag)
```

AST · строки 260–275

```
262 Объявляет — typename graph_traits< Graph >::adjacency_iterator vi, viend, found;
263 Записывает в boost::tie(vi, viend) значение adjacent_vertices(a, g)
264 Записывает в found значение std::find(vi, viend, b)
265 Если (found == viend)
266   Возвращает false
268 Объявляет — typename graph_traits< Graph >::out_edge_iterator oi, oiend, out_found;
269 Записывает в boost::tie(oi, oiend) значение out_edges(a, g)
271 Записывает в out_found значение std::find_if(oi, oiend, incident_to(b, g))
272 Если (out_found == oiend)
273   Возвращает false
274 Возвращает true
```

<a id="sym-1662512"></a>

## boost::is_adj_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 277 · function

```
bool boost::is_adj_dispatch(Graph & g,Vertex a,Vertex b,undirected_tag)
```

AST · строки 277–280

```
279 Возвращает is_adj_dispatch(g, a, b, directed_tag())
```

<a id="sym-1662513"></a>

## boost::is_adjacent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 283 · function

```
bool boost::is_adjacent(Graph & g,Vertex a,Vertex b)
```

AST · строки 283–287

```
285 Операция — typedef typename graph_traits< Graph >::directed_category Cat;
286 Возвращает is_adj_dispatch(g, a, b, Cat())
```

<a id="sym-1662514"></a>

## boost::in_edge_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 289 · function

```
bool boost::in_edge_set(Graph & g,Edge e)
```

AST · строки 289–295

```
291 Объявляет — typename Graph::edge_iterator ei, ei_end, found;
292 Записывает в boost::tie(ei, ei_end) значение edges(g)
293 Записывает в found значение std::find(ei, ei_end, e)
294 Возвращает found != ei_end
```

<a id="sym-1662515"></a>

## boost::in_vertex_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 297 · function

```
bool boost::in_vertex_set(Graph & g,Vertex v)
```

AST · строки 297–303

```
299 Объявляет — typename Graph::vertex_iterator vi, vi_end, found;
300 Записывает в boost::tie(vi, vi_end) значение vertices(g)
301 Записывает в found значение std::find(vi, vi_end, v)
302 Возвращает found != vi_end
```

<a id="sym-1662516"></a>

## boost::in_edge_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 306 · function

```
bool boost::in_edge_set(Graph & g,Vertex u,Vertex v)
```

AST · строки 306–313

```
308 Объявляет — typename Graph::edge_iterator ei, ei_end;
309 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
310   Если (source(*ei, g) == u && target(*ei, g) == v)
311     Возвращает true
312 Возвращает false
```

<a id="sym-1662517"></a>

## boost::is_descendant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 317 · function

```
bool boost::is_descendant(typename property_traits<ParentMap>::value_type x,typename property_traits<ParentMap>::value_type y,ParentMap parent)
```

AST · строки 317–326

```
320 Если (get(parent, x) == x)
321   Возвращает false
322 Иначе
322   Если (get(parent, x) == y)
323     Возвращает true
324   Иначе
325     Возвращает is_descendant(get(parent, x), y, parent)
```

<a id="sym-1662518"></a>

## boost::is_reachable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 330 · function

```
bool boost::is_reachable(typename graph_traits<IncidenceGraph>::vertex_descriptor x,typename graph_traits<IncidenceGraph>::vertex_descriptor y,const IncidenceGraph & g,VertexColorMap color)
```

AST · строки 330–340

```
336 Операция — typedef typename property_traits< VertexColorMap >::value_type ColorValue;
337 Объявляет — dfs_visitor<> vis;
338 Вызывает depth_first_visit(g, x, vis, color)
339 Возвращает get(color, y) != color_traits< ColorValue >::white()
```

<a id="sym-1662519"></a>

## boost::is_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 345 · function

```
bool boost::is_connected(const VertexListGraph & g,VertexColorMap color)
```

AST · строки 345–361

```
347 Операция — typedef typename property_traits< VertexColorMap >::value_type ColorValue;
348 Операция — typedef color_traits< ColorValue > Color;
349 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end, vi, vi_end, ci, ci_end;
351 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
352   Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
353     Если (*ui != *vi)
355       Цикл — for (boost::tie(ci, ci_end) = vertices(g); ci != ci_end; ++ci)
356         Вызывает put(color, *ci, Color::white())
357       Если (!is_reachable(*ui, *vi, g, color))
358         Возвращает false
360 Возвращает true
```

<a id="sym-1662520"></a>

## boost::is_self_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 364 · function

```
bool boost::is_self_loop(typename graph_traits<Graph>::edge_descriptor e,const Graph & g)
```

AST · строки 364–368

```
367 Возвращает source(e, g) == target(e, g)
```

<a id="sym-1662521"></a>

## boost::make_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 371 · function

```
std::pair<T1,T2> boost::make_list(const T1 & t1,const T2 & t2)
```

Возвращает результат std::make_pair с аргументами t1, t2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает std::make_pair(t1, t2)
```

<a id="sym-1662522"></a>

## boost::make_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 377 · function

```
std::pair<T1,std::pair<T2,T3>> boost::make_list(const T1 & t1,const T2 & t2,const T3 & t3)
```

AST · строки 377–381

```
380 Возвращает std::make_pair(t1, std::make_pair(t2, t3))
```

<a id="sym-1662523"></a>

## boost::make_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 384 · function

```
std::pair<T1,std::pair<T2,std::pair<T3,T4>>> boost::make_list(const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4)
```

AST · строки 384–388

```
387 Возвращает std::make_pair(t1, std::make_pair(t2, std::make_pair(t3, t4)))
```

<a id="sym-1662524"></a>

## boost::make_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 392 · function

```
std::pair<T1,std::pair<T2,std::pair<T3,std::pair<T4,T5>>>> boost::make_list(const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5)
```

AST · строки 392–396

```
394 Возвращает std::make_pair( t1, std::make_pair(t2, std::make_pair(t3, std::make_pair(t4, t5))))
```

<a id="sym-1662525"></a>

## boost::graph::add_removed_edge_property::add_removed_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 405 · function

```
boost::graph::add_removed_edge_property::add_removed_edge_property(EdgeProperty ep)
```

AST · строки 405–405

```
405 Инициализирует — : ep(ep)
405 Пустое тело функции.
```

<a id="sym-1662526"></a>

## boost::graph::add_removed_edge_property::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 407 · function

```
void boost::graph::add_removed_edge_property::operator ()(Edge stay,Edge away)
```

AST · строки 407–410

```
409 Вызывает put(ep, stay, get(ep, stay) + get(ep, away))
```

<a id="sym-1662527"></a>

## boost::graph::add_removed_edge_capacity::add_removed_edge_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 423 · function

```
boost::graph::add_removed_edge_capacity::add_removed_edge_capacity(Graph & g)
```

AST · строки 423–423

```
423 Инициализирует — : base(get(edge_capacity, g))
423 Пустое тело функции.
```

<a id="sym-1662528"></a>

## boost::graph::has_no_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 426 · function

```
bool boost::graph::has_no_vertices(const Graph & g)
```

AST · строки 426–431

```
428 Операция — typedef typename boost::graph_traits< Graph >::vertex_iterator vi;
429 Объявляет — std::pair< vi, vi > p = vertices(g);
430 Возвращает (p.first == p.second)
```

<a id="sym-1662529"></a>

## boost::graph::has_no_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 433 · function

```
bool boost::graph::has_no_edges(const Graph & g)
```

AST · строки 433–438

```
435 Операция — typedef typename boost::graph_traits< Graph >::edge_iterator ei;
436 Объявляет — std::pair< ei, ei > p = edges(g);
437 Возвращает (p.first == p.second)
```

<a id="sym-1662530"></a>

## boost::graph::has_no_out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 441 · function

```
bool boost::graph::has_no_out_edges(const typename boost::graph_traits<Graph>::vertex_descriptor & v,const Graph & g)
```

AST · строки 441–448

```
445 Операция — typedef typename boost::graph_traits< Graph >::out_edge_iterator ei;
446 Объявляет — std::pair< ei, ei > p = out_edges(v, g);
447 Возвращает (p.first == p.second)
```

<a id="sym-1662531"></a>

## boost::copy_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 453 · function

```
void boost::copy_vertex_property(PropertyIn p_in,PropertyOut p_out,Graph & g)
```

AST с фрагментами · строки 453–457

```
455 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
456 Вызывает put(p_out, u, get(p_in, g))
```

<a id="sym-1662532"></a>

## boost::copy_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 460 · function

```
void boost::copy_edge_property(PropertyIn p_in,PropertyOut p_out,Graph & g)
```

AST с фрагментами · строки 460–464

```
462 Вызывает BGL_FORALL_EDGES_T(e, g, Graph)
463 Вызывает put(p_out, e, get(p_in, g))
```

<a id="sym-1662533"></a>

## boost::are_property_maps_different

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graph_utility.hpp, строка 470 · function

```
bool boost::are_property_maps_different(const PropertyMapFirst property_map1,const PropertyMapSecond property_map2,const Graph & graph)
```

AST · строки 470–484

```
474 Вложенное определение — BGL_FORALL_VERTICES_T(vertex, graph, Graph)
483 Возвращает (false)
```

<a id="sym-1662534"></a>

## boost::parse_error::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 43 · function

```
boost::parse_error::parse_error(const std::string & err)
```

AST · строки 43–47

```
45 Записывает в error значение err
46 Записывает в statement значение "parse error: " + error
```

<a id="sym-1662535"></a>

## boost::parse_error::~parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 48 · function

```
boost::parse_error::~parse_error()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1662536"></a>

## boost::parse_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 49 · function

```
const char * boost::parse_error::what() const
```

Возвращает результат statement.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает statement.c_str()
```

<a id="sym-1662537"></a>

## boost::mutate_graph::~mutate_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 57 · function

```
boost::mutate_graph::~mutate_graph()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1662538"></a>

## boost::mutate_graph::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 58 · prototype

```
bool boost::mutate_graph::is_directed() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662539"></a>

## boost::mutate_graph::do_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 60 · prototype

```
boost::any boost::mutate_graph::do_add_vertex()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662540"></a>

## boost::mutate_graph::do_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 61 · prototype

```
std::pair<boost::any,bool> boost::mutate_graph::do_add_edge(boost::any source,boost::any target)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662541"></a>

## boost::mutate_graph::set_graph_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 65 · prototype

```
void boost::mutate_graph::set_graph_property(const std::string & name,const std::string & value,const std::string & value_type)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662542"></a>

## boost::mutate_graph::set_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 69 · prototype

```
void boost::mutate_graph::set_vertex_property(const std::string & name,boost::any vertex,const std::string & value,const std::string & value_type)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662543"></a>

## boost::mutate_graph::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 73 · prototype

```
void boost::mutate_graph::set_edge_property(const std::string & name,boost::any edge,const std::string & value,const std::string & value_type)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662544"></a>

## boost::mutate_graph_impl::mutate_graph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 86 · function

```
boost::mutate_graph_impl::mutate_graph_impl(MutableGraph & g,dynamic_properties & dp)
```

AST · строки 86–89

```
87 Инициализирует — : m_g(g), m_dp(dp)
88 Пустое тело функции.
```

<a id="sym-1662545"></a>

## boost::mutate_graph_impl::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 91 · function

```
bool boost::mutate_graph_impl::is_directed() const
```

AST · строки 91–96

```
93 Возвращает is_convertible< typename graph_traits< MutableGraph >::directed_category, directed_tag >::value
```

<a id="sym-1662546"></a>

## boost::mutate_graph_impl::do_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 98 · function

```
any boost::mutate_graph_impl::do_add_vertex()
```

AST · строки 98–98

```
98 Возвращает any(add_vertex(m_g))
```

<a id="sym-1662547"></a>

## boost::mutate_graph_impl::do_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 100 · function

```
std::pair<any,bool> boost::mutate_graph_impl::do_add_edge(any source,any target)
```

AST · строки 100–106

```
102 Объявляет — std::pair< edge_descriptor, bool > retval = add_edge(any_cast< vertex_descriptor >(source), any_cast< vertex_descriptor >(target), m_g);
105 Возвращает std::make_pair(any(retval.first), retval.second)
```

<a id="sym-1662548"></a>

## boost::mutate_graph_impl::set_graph_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 108 · function

```
void boost::mutate_graph_impl::set_graph_property(const std::string & name,const std::string & value,const std::string & value_type)
```

AST · строки 108–128

```
111 Объявляет — bool type_found = false;
112 Защищённый блок — try
114   Вызывает mpl::for_each< value_types >( put_property< MutableGraph*, value_types >(name, m_dp, &m_g, value, value_type, m_type_names, type_found))
118   Обработчик исключения — catch (const bad_lexical_cast&)
120     Вызывает BOOST_THROW_EXCEPTION(parse_error("invalid value \"" + value + "\" for key " + name + " of type " + value_type))
123 Если (!type_found)
125   Вызывает BOOST_THROW_EXCEPTION(parse_error( "unrecognized type \"" + value_type + "\" for key " + name))
```

<a id="sym-1662549"></a>

## boost::mutate_graph_impl::set_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 130 · function

```
void boost::mutate_graph_impl::set_vertex_property(const std::string & name,any vertex,const std::string & value,const std::string & value_type)
```

AST · строки 130–151

```
133 Объявляет — bool type_found = false;
134 Защищённый блок — try
136   Вызывает mpl::for_each< value_types >( put_property< vertex_descriptor, value_types >(name, m_dp, any_cast< vertex_descriptor >(vertex), value, value_type, m_type_names, type_found))
141   Обработчик исключения — catch (const bad_lexical_cast&)
143     Вызывает BOOST_THROW_EXCEPTION(parse_error("invalid value \"" + value + "\" for key " + name + " of type " + value_type))
146 Если (!type_found)
148   Вызывает BOOST_THROW_EXCEPTION(parse_error( "unrecognized type \"" + value_type + "\" for key " + name))
```

<a id="sym-1662550"></a>

## boost::mutate_graph_impl::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 153 · function

```
void boost::mutate_graph_impl::set_edge_property(const std::string & name,any edge,const std::string & value,const std::string & value_type)
```

AST · строки 153–174

```
156 Объявляет — bool type_found = false;
157 Защищённый блок — try
159   Вызывает mpl::for_each< value_types >( put_property< edge_descriptor, value_types >(name, m_dp, any_cast< edge_descriptor >(edge), value, value_type, m_type_names, type_found))
164   Обработчик исключения — catch (const bad_lexical_cast&)
166     Вызывает BOOST_THROW_EXCEPTION(parse_error("invalid value \"" + value + "\" for key " + name + " of type " + value_type))
169 Если (!type_found)
171   Вызывает BOOST_THROW_EXCEPTION(parse_error( "unrecognized type \"" + value_type + "\" for key " + name))
```

<a id="sym-1662551"></a>

## boost::mutate_graph_impl::put_property::put_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 179 · function

```
boost::mutate_graph_impl::put_property::put_property(const std::string & name,dynamic_properties & dp,const Key & key,const std::string & value,const std::string & value_type,const char ** type_names,bool & type_found)
```

AST · строки 179–191

```
183 Инициализирует — : m_name(name) , m_dp(dp) , m_key(key) , m_value(value) , m_value_type(value_type) , m_type_names(type_names) , m_type_found(type_found)
190 Пустое тело функции.
```

<a id="sym-1662552"></a>

## boost::mutate_graph_impl::put_property::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 192 · function

```
void boost::mutate_graph_impl::put_property::operator ()(Value)
```

AST · строки 192–201

```
194 Если (m_value_type == m_type_names[mpl::find< ValueVector, Value >::type::pos::value])
198   Вызывает put(m_name, m_dp, m_key, lexical_cast< Value >(m_value))
199   Записывает в m_type_found значение true
```

<a id="sym-1662553"></a>

## boost::read_graphml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 225 · prototype

```
void BOOST_GRAPH_DECL boost::read_graphml(std::istream & in,mutate_graph & g,size_t desired_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1662554"></a>

## boost::read_graphml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 229 · function

```
void boost::read_graphml(std::istream & in,MutableGraph & g,dynamic_properties & dp,size_t desired_idx=0)
```

AST · строки 229–234

```
232 Объявляет — mutate_graph_impl< MutableGraph > mg(g, dp);
233 Вызывает read_graphml(in, mg, desired_idx)
```

<a id="sym-1662555"></a>

## boost::get_type_name::get_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 239 · function

```
boost::get_type_name::get_type_name(const std::type_info & type,const char ** type_names,std::string & type_name)
```

AST · строки 239–243

```
241 Инициализирует — : m_type(type), m_type_names(type_names), m_type_name(type_name)
242 Пустое тело функции.
```

<a id="sym-1662556"></a>

## boost::get_type_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 244 · function

```
void boost::get_type_name::operator ()(Type)
```

AST · строки 244–249

```
246 Если (typeid(Type) == m_type)
247   Записывает в m_type_name значение m_type_names[mpl::find< Types, Type >::type::pos::value]
```

<a id="sym-1662557"></a>

## boost::write_graphml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 258 · function

```
void boost::write_graphml(std::ostream & out,const Graph & g,VertexIndexMap vertex_index,const dynamic_properties & dp,bool ordered_vertices=false)
```

AST с фрагментами · строки 258–380

```
262 Операция — typedef typename graph_traits< Graph >::directed_category directed_category;
263 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
264 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
266 Объявляет — using boost::property_tree::xml_parser::encode_char_entities;
268 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(bool, graph_is_directed = (is_convertible< directed_category*, directed_tag* >::value))
270 Операция — ;
272 Операция — out << "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n" << "<graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\" " "xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" " "xsi:schemaLocation=\"http://graphml.graphdrawing.org/xmlns " "http://graphml.graphdrawing.org/xmlns/1.0/graphml.xsd\">\n"
278 Операция — typedef mpl::vector< bool, short, unsigned short, int, unsigned int, long, unsigned long, long long, unsigned long long, float, double, long double, std::string > value_types;
282 Объявляет — const char* type_names[] = { "boolean", "int", "int", "int", "int", "long", "long", "long", "long", "float", "double", "double", "string" };
284 Объявляет — std::map< std::string, std::string > graph_key_ids;
285 Объявляет — std::map< std::string, std::string > vertex_key_ids;
286 Объявляет — std::map< std::string, std::string > edge_key_ids;
287 Объявляет — int key_count = 0;
290 Цикл — for (dynamic_properties::const_iterator i = dp.begin(); i != dp.end(); ++i)
292   Объявляет — std::string key_id = "key" + lexical_cast< std::string >(key_count++);
293   Если (i->second->key() == typeid(Graph*))
294     Записывает в graph_key_ids[i->first] значение key_id
295   Иначе
295     Если (i->second->key() == typeid(vertex_descriptor))
296       Записывает в vertex_key_ids[i->first] значение key_id
297     Иначе
297       Если (i->second->key() == typeid(edge_descriptor))
298         Записывает в edge_key_ids[i->first] значение key_id
299       Иначе
300         Переходит к следующей итерации — continue;
301   Объявляет — std::string type_name = "string";
302   Вызывает mpl::for_each< value_types >(get_type_name< value_types >( i->second->value(), type_names, type_name))
304   Операция — out << "  <key id=\"" << encode_char_entities(key_id) << "\" for=\"" << (i->second->key() == typeid(Graph*) ? "graph" : (i->second->key() == typeid(vertex_descriptor) ? "node" : "edge")) << "\"" << " attr.name=\"" << i->first << "\"" << " attr.type=\"" << type_name << "\"" << " />\n"
316 Операция — out << "  <graph id=\"G\" edgedefault=\"" << (graph_is_directed ? "directed" : "undirected") << "\"" << " parse.nodeids=\"" << (ordered_vertices ? "canonical" : "free") << "\"" << " parse.edgeids=\"canonical\" parse.order=\"nodesfirst\">\n"
323 Цикл — for (dynamic_properties::const_iterator i = dp.begin(); i != dp.end(); ++i)
325   Если (i->second->key() == typeid(Graph*))
329     Операция — out << "   <data key=\"" << graph_key_ids[i->first] << "\">" << encode_char_entities( i->second->get_string(const_cast< Graph* >(&g))) << "</data>\n"
336 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
337 Объявляет — vertex_iterator v, v_end;
338 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
340   Операция — out << "    <node id=\"n" << get(vertex_index, *v) << "\">\n"
342   Цикл — for (dynamic_properties::const_iterator i = dp.begin(); i != dp.end(); ++i)
345     Если (i->second->key() == typeid(vertex_descriptor))
347       Операция — out << "      <data key=\"" << vertex_key_ids[i->first] << "\">" << encode_char_entities(i->second->get_string(*v)) << "</data>\n"
352   Операция — out << "    </node>\n"
355 Операция — typedef typename graph_traits< Graph >::edge_iterator edge_iterator;
356 Объявляет — edge_iterator e, e_end;
357 Объявляет — typename graph_traits< Graph >::edges_size_type edge_count = 0;
358 Цикл — for (boost::tie(e, e_end) = edges(g); e != e_end; ++e)
360   Операция — out << "    <edge id=\"e" << edge_count++ << "\" source=\"n" << get(vertex_index, source(*e, g)) << "\" target=\"n" << get(vertex_index, target(*e, g)) << "\">\n"
365   Цикл — for (dynamic_properties::const_iterator i = dp.begin(); i != dp.end(); ++i)
368     Если (i->second->key() == typeid(edge_descriptor))
370       Операция — out << "      <data key=\"" << edge_key_ids[i->first] << "\">" << encode_char_entities(i->second->get_string(*e)) << "</data>\n"
375   Операция — out << "    </edge>\n"
378 Операция — out << "  </graph>\n" << "</graphml>\n"
```

<a id="sym-1662558"></a>

## boost::write_graphml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphml.hpp, строка 383 · function

```
void boost::write_graphml(std::ostream & out,const Graph & g,const dynamic_properties & dp,bool ordered_vertices=false)
```

AST · строки 383–387

```
386 Вызывает write_graphml(out, g, get(vertex_index, g), dp, ordered_vertices)
```

<a id="sym-1662559"></a>

## boost::graphviz_io_traits::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 44 · function

```
std::string boost::graphviz_io_traits::name()
```

AST · строки 44–44

```
44 Возвращает "digraph"
```

<a id="sym-1662560"></a>

## boost::graphviz_io_traits::delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 45 · function

```
std::string boost::graphviz_io_traits::delimiter()
```

AST · строки 45–45

```
45 Возвращает "->"
```

<a id="sym-1662561"></a>

## boost::graphviz_io_traits::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 50 · function

```
std::string boost::graphviz_io_traits::name()
```

AST · строки 50–50

```
50 Возвращает "graph"
```

<a id="sym-1662562"></a>

## boost::graphviz_io_traits::delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 51 · function

```
std::string boost::graphviz_io_traits::delimiter()
```

AST · строки 51–51

```
51 Возвращает "--"
```

<a id="sym-1662563"></a>

## boost::default_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 56 · function

```
void boost::default_writer::operator ()(std::ostream &) const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1662564"></a>

## boost::default_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 57 · function

```
void boost::default_writer::operator ()(std::ostream &,const VorE &) const
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1662565"></a>

## boost::escape_dot_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 60 · function

```
std::string boost::escape_dot_string(const T & obj)
```

AST · строки 60–75

```
62 Объявляет — using namespace boost::xpressive;
63 Объявляет — static sregex valid_unquoted_id = (((alpha | '_') >> *_w) | (!as_xpr('-') >> (('.' >> *_d) | (+_d >> !('.' >> *_d)))));
65 Объявляет — std::string s(boost::lexical_cast< std::string >(obj));
66 Если (regex_match(s, valid_unquoted_id))
68   Возвращает s
70 Иначе
72   Вызывает boost::algorithm::replace_all(s, "\"", "\\\"")
73   Возвращает "\"" + s + "\""
```

<a id="sym-1662566"></a>

## boost::label_writer::label_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 80 · function

```
boost::label_writer::label_writer(Name _name)
```

AST · строки 80–80

```
80 Инициализирует — : name(_name)
80 Пустое тело функции.
```

<a id="sym-1662567"></a>

## boost::label_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 82 · function

```
void boost::label_writer::operator ()(std::ostream & out,const VertexOrEdge & v) const
```

AST · строки 82–85

```
84 Операция — out << "[label=" << escape_dot_string(get(name, v)) << "]"
```

<a id="sym-1662568"></a>

## boost::make_label_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 90 · function

```
label_writer<Name> boost::make_label_writer(Name n)
```

AST · строки 90–93

```
92 Возвращает label_writer< Name >(n)
```

<a id="sym-1662569"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 116 · prototype

```
boost::BOOST_INSTALL_PROPERTY(edge,attribute)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1662570"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 117 · prototype

```
boost::BOOST_INSTALL_PROPERTY(vertex,attribute)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1662571"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 118 · prototype

```
boost::BOOST_INSTALL_PROPERTY(graph,graph_attribute)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1662572"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 119 · prototype

```
boost::BOOST_INSTALL_PROPERTY(graph,vertex_attribute)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1662573"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 120 · prototype

```
boost::BOOST_INSTALL_PROPERTY(graph,edge_attribute)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1662574"></a>

## boost::write_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 123 · function

```
void boost::write_attributes(const Attribute & attr,std::ostream & out)
```

AST · строки 123–136

```
125 Объявляет — typename Attribute::const_iterator i, iend;
126 Записывает в i значение attr.begin()
127 Записывает в iend значение attr.end()
129 Цикл с условием — while (i != iend)
131   Операция — out << i->first << "=" << escape_dot_string(i->second)
132   Операция — ++i
133   Если (i != iend)
134     Операция — out << ", "
```

<a id="sym-1662575"></a>

## boost::write_all_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 139 · function

```
void boost::write_all_attributes(Attributes attributes,const std::string & name,std::ostream & out)
```

AST · строки 139–150

```
142 Объявляет — typename Attributes::const_iterator i = attributes.begin(), end = attributes.end();
144 Если (i != end)
146   Операция — out << name << " [\n"
147   Вызывает write_attributes(attributes, out)
148   Операция — out << "];\n"
```

<a id="sym-1662576"></a>

## boost::write_all_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 152 · function

```
void boost::write_all_attributes(detail::error_property_not_found,const std::string &,std::ostream &)
```

AST · строки 152–156

```
154 Пустое тело функции.
```

<a id="sym-1662577"></a>

## boost::graph_attributes_writer::graph_attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 162 · function

```
boost::graph_attributes_writer::graph_attributes_writer(GraphGraphAttributes gg,GraphNodeAttributes gn,GraphEdgeAttributes ge)
```

AST · строки 162–166

```
164 Инициализирует — : g_attributes(gg), n_attributes(gn), e_attributes(ge)
165 Пустое тело функции.
```

<a id="sym-1662578"></a>

## boost::graph_attributes_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 168 · function

```
void boost::graph_attributes_writer::operator ()(std::ostream & out) const
```

AST · строки 168–173

```
170 Вызывает write_all_attributes(g_attributes, "graph", out)
171 Вызывает write_all_attributes(n_attributes, "node", out)
172 Вызывает write_all_attributes(e_attributes, "edge", out)
```

<a id="sym-1662579"></a>

## boost::make_graph_attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 181 · function

```
graph_attributes_writer<GAttrMap,NAttrMap,EAttrMap> boost::make_graph_attributes_writer(const GAttrMap & g_attr,const NAttrMap & n_attr,const EAttrMap & e_attr)
```

AST · строки 181–186

```
184 Возвращает graph_attributes_writer< GAttrMap, NAttrMap, EAttrMap >( g_attr, n_attr, e_attr)
```

<a id="sym-1662580"></a>

## boost::make_graph_attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 193 · function

```
boost::make_graph_attributes_writer(const Graph & g)
```

AST · строки 193–207

```
195 Операция — typedef typename graph_property< Graph, graph_graph_attribute_t >::type GAttrMap;
197 Операция — typedef typename graph_property< Graph, graph_vertex_attribute_t >::type NAttrMap;
199 Операция — typedef typename graph_property< Graph, graph_edge_attribute_t >::type EAttrMap;
201 Объявляет — GAttrMap gam = get_property(g, graph_graph_attribute);
202 Объявляет — NAttrMap nam = get_property(g, graph_vertex_attribute);
203 Объявляет — EAttrMap eam = get_property(g, graph_edge_attribute);
204 Объявляет — graph_attributes_writer< GAttrMap, NAttrMap, EAttrMap > writer( gam, nam, eam);
206 Возвращает writer
```

<a id="sym-1662581"></a>

## boost::attributes_writer::attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 211 · function

```
boost::attributes_writer::attributes_writer(AttributeMap attr)
```

AST · строки 211–211

```
211 Инициализирует — : attributes(attr)
211 Пустое тело функции.
```

<a id="sym-1662582"></a>

## boost::attributes_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 214 · function

```
void boost::attributes_writer::operator ()(std::ostream & out,const VorE & e) const
```

Передаёт управление this->write_attribute с аргументами out, attributes[e]. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает this->write_attribute(out, attributes[e])
```

<a id="sym-1662583"></a>

## boost::attributes_writer::write_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 221 · function

```
void boost::attributes_writer::write_attribute(std::ostream & out,const AttributeSequence & seq) const
```

AST · строки 221–229

```
223 Если (!seq.empty())
225   Операция — out << "["
226   Вызывает write_attributes(seq, out)
227   Операция — out << "]"
```

<a id="sym-1662584"></a>

## boost::attributes_writer::write_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 231 · function

```
void boost::attributes_writer::write_attribute(std::ostream &,detail::error_property_not_found) const
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-1662585"></a>

## boost::make_edge_attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 240 · function

```
attributes_writer<typename property_map<Graph,edge_attribute_t>::const_type> boost::make_edge_attributes_writer(const Graph & g)
```

AST · строки 240–245

```
242 Операция — typedef typename property_map< Graph, edge_attribute_t >::const_type EdgeAttributeMap;
244 Возвращает attributes_writer< EdgeAttributeMap >(get(edge_attribute, g))
```

<a id="sym-1662586"></a>

## boost::make_vertex_attributes_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 250 · function

```
attributes_writer<typename property_map<Graph,vertex_attribute_t>::const_type> boost::make_vertex_attributes_writer(const Graph & g)
```

AST · строки 250–255

```
252 Операция — typedef typename property_map< Graph, vertex_attribute_t >::const_type VertexAttributeMap;
254 Возвращает attributes_writer< VertexAttributeMap >(get(vertex_attribute, g))
```

<a id="sym-1662587"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 260 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw,GraphPropertiesWriter gpw,VertexID vertex_id BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 260–294

```
266 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph >))
268 Операция — typedef typename graph_traits< Graph >::directed_category cat_type;
269 Операция — typedef graphviz_io_traits< cat_type > Traits;
270 Объявляет — std::string name = "G";
271 Операция — out << Traits::name() << " " << escape_dot_string(name) << " {" << std::endl
274 Вызывает gpw(out)
276 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
278 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
280   Операция — out << escape_dot_string(get(vertex_id, *i))
281   Вызывает vpw(out, *i)
282   Операция — out << ";" << std::endl
284 Объявляет — typename graph_traits< Graph >::edge_iterator ei, edge_end;
285 Цикл — for (boost::tie(ei, edge_end) = edges(g); ei != edge_end; ++ei)
287   Операция — out << escape_dot_string(get(vertex_id, source(*ei, g))) << Traits::delimiter() << escape_dot_string(get(vertex_id, target(*ei, g))) << " "
290   Вызывает epw(out, *ei)
291   Операция — out << ";" << std::endl
293 Операция — out << "}" << std::endl
```

<a id="sym-1662588"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 298 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw,GraphPropertiesWriter gpw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 298–304

```
303 Вызывает write_graphviz(out, g, vpw, epw, gpw, get(vertex_index, g))
```

<a id="sym-1662589"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 307 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 307–314

```
311 Объявляет — default_writer dw;
312 Объявляет — default_writer gw;
313 Вызывает write_graphviz(out, g, dw, dw, gw)
```

<a id="sym-1662590"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 317 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexWriter vw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 317–324

```
321 Объявляет — default_writer dw;
322 Объявляет — default_writer gw;
323 Вызывает write_graphviz(out, g, vw, dw, gw)
```

<a id="sym-1662591"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 327 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexWriter vw,EdgeWriter ew BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 327–333

```
331 Объявляет — default_writer gw;
332 Вызывает write_graphviz(out, g, vw, ew, gw)
```

<a id="sym-1662592"></a>

## boost::detail::write_graphviz_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 339 · function

```
void boost::detail::write_graphviz_subgraph(std::ostream & out,const subgraph<Graph_> & g,RandomAccessIterator vertex_marker,RandomAccessIterator edge_marker,VertexID vertex_id)
```

AST · строки 339–404

```
343 Операция — typedef subgraph< Graph_ > Graph;
344 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
345 Операция — typedef typename graph_traits< Graph >::directed_category cat_type;
346 Операция — typedef graphviz_io_traits< cat_type > Traits;
348 Операция — typedef typename graph_property< Graph, graph_name_t >::type NameType;
349 Объявляет — const NameType& g_name = get_property(g, graph_name);
351 Если (g.is_root())
352   Операция — out << Traits::name()
353 Иначе
354   Операция — out << "subgraph"
356 Операция — out << " " << escape_dot_string(g_name) << " {" << std::endl
358 Объявляет — typename Graph::const_children_iterator i_child, j_child;
361 Вызывает make_graph_attributes_writer(g)(out)
364 Цикл — for (boost::tie(i_child, j_child) = g.children(); i_child != j_child; ++i_child)
366   Вызывает write_graphviz_subgraph( out, *i_child, vertex_marker, edge_marker, vertex_id)
371 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
372 Объявляет — typename graph_traits< Graph >::edge_iterator ei, edge_end;
374 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
376   Объявляет — Vertex v = g.local_to_global(*i);
377   Объявляет — int pos = get(vertex_id, v);
378   Если (vertex_marker[pos])
380     Записывает в vertex_marker[pos] значение false
381     Операция — out << escape_dot_string(pos)
382     Вызывает make_vertex_attributes_writer(g.root())(out, v)
383     Операция — out << ";" << std::endl
387 Цикл — for (boost::tie(ei, edge_end) = edges(g); ei != edge_end; ++ei)
389   Объявляет — Vertex u = g.local_to_global(source(*ei, g)), v = g.local_to_global(target(*ei, g));
391   Объявляет — int pos = get(get(edge_index, g.root()), g.local_to_global(*ei));
392   Если (edge_marker[pos])
394     Записывает в edge_marker[pos] значение false
395     Операция — out << escape_dot_string(get(vertex_id, u)) << " " << Traits::delimiter() << " " << escape_dot_string(get(vertex_id, v))
398     Вызывает make_edge_attributes_writer(g)( out, *ei)
400     Операция — out << ";" << std::endl
403 Операция — out << "}" << std::endl
```

<a id="sym-1662593"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 409 · function

```
void boost::write_graphviz(std::ostream & out,const subgraph<Graph> & g)
```

AST · строки 409–416

```
411 Объявляет — std::vector< bool > edge_marker(num_edges(g), true);
412 Объявляет — std::vector< bool > vertex_marker(num_vertices(g), true);
414 Вызывает detail::write_graphviz_subgraph(out, g, vertex_marker.begin(), edge_marker.begin(), get(vertex_index, g))
```

<a id="sym-1662594"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 419 · function

```
void boost::write_graphviz(const std::string & filename,const subgraph<Graph> & g)
```

AST · строки 419–427

```
421 Объявляет — std::ofstream out(filename.c_str());
422 Объявляет — std::vector< bool > edge_marker(num_edges(g), true);
423 Объявляет — std::vector< bool > vertex_marker(num_vertices(g), true);
425 Вызывает detail::write_graphviz_subgraph(out, g, vertex_marker.begin(), edge_marker.begin(), get(vertex_index, g))
```

<a id="sym-1662595"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 430 · function

```
void boost::write_graphviz(std::ostream & out,const subgraph<Graph> & g,VertexID vertex_id)
```

AST · строки 430–438

```
433 Объявляет — std::vector< bool > edge_marker(num_edges(g), true);
434 Объявляет — std::vector< bool > vertex_marker(num_vertices(g), true);
436 Вызывает detail::write_graphviz_subgraph( out, g, vertex_marker.begin(), edge_marker.begin(), vertex_id)
```

<a id="sym-1662596"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 441 · function

```
void boost::write_graphviz(const std::string & filename,const subgraph<Graph> & g,VertexID vertex_id)
```

AST · строки 441–450

```
444 Объявляет — std::ofstream out(filename.c_str());
445 Объявляет — std::vector< bool > edge_marker(num_edges(g), true);
446 Объявляет — std::vector< bool > vertex_marker(num_vertices(g), true);
448 Вызывает detail::write_graphviz_subgraph( out, g, vertex_marker.begin(), edge_marker.begin(), vertex_id)
```

<a id="sym-1662597"></a>

## boost::dynamic_properties_writer::dynamic_properties_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 496 · function

```
boost::dynamic_properties_writer::dynamic_properties_writer(const dynamic_properties & dp)
```

AST · строки 496–496

```
496 Инициализирует — : dp(&dp)
496 Пустое тело функции.
```

<a id="sym-1662598"></a>

## boost::dynamic_properties_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 499 · function

```
void boost::dynamic_properties_writer::operator ()(std::ostream & out,Descriptor key) const
```

AST · строки 499–520

```
501 Объявляет — bool first = true;
502 Цикл — for (dynamic_properties::const_iterator i = dp->begin(); i != dp->end(); ++i)
505   Если (typeid(key) == i->second->key())
507     Если (first)
508       Операция — out << " ["
509     Иначе
510       Операция — out << ", "
511     Записывает в first значение false
513     Операция — out << i->first << "=" << escape_dot_string(i->second->get_string(key))
518 Если (!first)
519   Операция — out << "]"
```

<a id="sym-1662599"></a>

## boost::dynamic_vertex_properties_writer::dynamic_vertex_properties_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 529 · function

```
boost::dynamic_vertex_properties_writer::dynamic_vertex_properties_writer(const dynamic_properties & dp,const std::string & node_id)
```

AST · строки 529–533

```
531 Инициализирует — : dp(&dp), node_id(&node_id)
532 Пустое тело функции.
```

<a id="sym-1662600"></a>

## boost::dynamic_vertex_properties_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 536 · function

```
void boost::dynamic_vertex_properties_writer::operator ()(std::ostream & out,Descriptor key) const
```

AST · строки 536–557

```
538 Объявляет — bool first = true;
539 Цикл — for (dynamic_properties::const_iterator i = dp->begin(); i != dp->end(); ++i)
542   Если (typeid(key) == i->second->key() && i->first != *node_id)
544     Если (first)
545       Операция — out << " ["
546     Иначе
547       Операция — out << ", "
548     Записывает в first значение false
550     Операция — out << i->first << "=" << escape_dot_string(i->second->get_string(key))
555 Если (!first)
556   Операция — out << "]"
```

<a id="sym-1662601"></a>

## boost::dynamic_graph_properties_writer::dynamic_graph_properties_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 567 · function

```
boost::dynamic_graph_properties_writer::dynamic_graph_properties_writer(const dynamic_properties & dp,const Graph & g)
```

AST · строки 567–571

```
569 Инициализирует — : g(&g), dp(&dp)
570 Пустое тело функции.
```

<a id="sym-1662602"></a>

## boost::dynamic_graph_properties_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 573 · function

```
void boost::dynamic_graph_properties_writer::operator ()(std::ostream & out) const
```

AST с фрагментами · строки 573–587

```
575 Цикл — for (dynamic_properties::const_iterator i = dp->begin(); i != dp->end(); ++i)
578   Если (typeid(Graph*) == i->second->key())
581     Операция — out << i->first << "=" << escape_dot_string( i->second->get_string(const_cast< Graph* >(g))) << ";\n"
```

<a id="sym-1662603"></a>

## boost::graph::detail::node_id_property_map::node_id_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 606 · function

```
boost::graph::detail::node_id_property_map::node_id_property_map()
```

AST · строки 606–606

```
606 Пустое тело функции.
```

<a id="sym-1662604"></a>

## boost::graph::detail::node_id_property_map::node_id_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 608 · function

```
boost::graph::detail::node_id_property_map::node_id_property_map(const dynamic_properties & dp,const std::string & node_id)
```

AST · строки 608–612

```
610 Инициализирует — : dp(&dp), node_id(&node_id)
611 Пустое тело функции.
```

<a id="sym-1662605"></a>

## boost::graph::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 619 · function

```
std::string boost::graph::detail::get(node_id_property_map<Vertex> pm,typename node_id_property_map<Vertex>::key_type v)
```

Возвращает результат get с аргументами *pm.node_id, *pm.dp, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–623

```
622 Возвращает get(*pm.node_id, *pm.dp, v)
```

<a id="sym-1662606"></a>

## boost::write_graphviz_dp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 629 · function

```
void boost::write_graphviz_dp(std::ostream & out,const Graph & g,const dynamic_properties & dp,const std::string & node_id="node_id"BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 629–637

```
634 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
635 Вызывает write_graphviz_dp(out, g, dp, node_id, graph::detail::node_id_property_map< Vertex >(dp, node_id))
```

<a id="sym-1662607"></a>

## boost::write_graphviz_dp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 640 · function

```
void boost::write_graphviz_dp(std::ostream & out,const Graph & g,const dynamic_properties & dp,const std::string & node_id,VertexID id BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 640–648

```
644 Вызывает write_graphviz(out, g, /*vertex_writer=*/dynamic_vertex_properties_writer(dp, node_id), /*edge_writer=*/dynamic_properties_writer(dp), /*graph_writer=*/dynamic_graph_properties_writer< Graph >(dp, g), id)
```

<a id="sym-1662608"></a>

## boost::bad_graphviz_syntax::bad_graphviz_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 656 · function

```
boost::bad_graphviz_syntax::bad_graphviz_syntax(const std::string & errmsg)
```

AST · строки 656–656

```
656 Инициализирует — : errmsg(errmsg)
656 Пустое тело функции.
```

<a id="sym-1662609"></a>

## boost::bad_graphviz_syntax::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 657 · function

```
const char * boost::bad_graphviz_syntax::what() const
```

Возвращает результат errmsg.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–657

```
657 Возвращает errmsg.c_str()
```

<a id="sym-1662610"></a>

## boost::bad_graphviz_syntax::~bad_graphviz_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 658 · function

```
boost::bad_graphviz_syntax::~bad_graphviz_syntax()
```

AST · строки 658–658

```
658 Пустое тело функции.
```

<a id="sym-1662611"></a>

## boost::detail::graph::edge_t::edge_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 673 · function

```
boost::detail::graph::edge_t::edge_t(int i)
```

AST · строки 673–673

```
673 Инициализирует — : idx_(i)
673 Пустое тело функции.
```

<a id="sym-1662612"></a>

## boost::detail::graph::edge_t::new_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 676 · function

```
edge_t boost::detail::graph::edge_t::new_edge()
```

AST · строки 676–680

```
678 Объявляет — static int idx = 0;
679 Возвращает edge_t(idx++)
```

<a id="sym-1662613"></a>

## boost::detail::graph::edge_t::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 682 · function

```
bool boost::detail::graph::edge_t::operator ==(const edge_t & rhs) const
```

Результат определяет оператор == для левого операнда idx_ и правого операнда rhs.idx_.

AST · строки 682–685

```
684 Возвращает idx_ == rhs.idx_
```

<a id="sym-1662614"></a>

## boost::detail::graph::edge_t::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 686 · function

```
bool boost::detail::graph::edge_t::operator <(const edge_t & rhs) const
```

Результат определяет оператор < для левого операнда idx_ и правого операнда rhs.idx_.

AST · строки 686–686

```
686 Возвращает idx_ < rhs.idx_
```

<a id="sym-1662615"></a>

## boost::detail::graph::mutate_graph::~mutate_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 692 · function

```
boost::detail::graph::mutate_graph::~mutate_graph()
```

AST · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-1662616"></a>

## boost::detail::graph::mutate_graph::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 693 · prototype

```
bool boost::detail::graph::mutate_graph::is_directed() const
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662617"></a>

## boost::detail::graph::mutate_graph::do_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 694 · prototype

```
void boost::detail::graph::mutate_graph::do_add_vertex(const node_t & node)
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662618"></a>

## boost::detail::graph::mutate_graph::do_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 696 · prototype

```
void boost::detail::graph::mutate_graph::do_add_edge(const edge_t & edge,const node_t & source,const node_t & target)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662619"></a>

## boost::detail::graph::mutate_graph::set_node_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 700 · prototype

```
void boost::detail::graph::mutate_graph::set_node_property(const id_t & key,const node_t & node,const id_t & value)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662620"></a>

## boost::detail::graph::mutate_graph::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 704 · prototype

```
void boost::detail::graph::mutate_graph::set_edge_property(const id_t & key,const edge_t & edge,const id_t & value)
```

Явное объявление · строки 704–704

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662621"></a>

## boost::detail::graph::mutate_graph::set_graph_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 710 · prototype

```
void boost::detail::graph::mutate_graph::set_graph_property(const id_t & key,const id_t & value)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662622"></a>

## boost::detail::graph::mutate_graph::finish_building_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 713 · prototype

```
void boost::detail::graph::mutate_graph::finish_building_graph()
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1662623"></a>

## boost::detail::graph::mutate_graph_impl::mutate_graph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 725 · function

```
boost::detail::graph::mutate_graph_impl::mutate_graph_impl(MutableGraph & graph,dynamic_properties & dp,std::string node_id_prop)
```

AST · строки 725–729

```
727 Инициализирует — : graph_(graph), dp_(dp), node_id_prop_(node_id_prop)
728 Пустое тело функции.
```

<a id="sym-1662624"></a>

## boost::detail::graph::mutate_graph_impl::~mutate_graph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 731 · function

```
boost::detail::graph::mutate_graph_impl::~mutate_graph_impl()
```

AST · строки 731–731

```
731 Пустое тело функции.
```

<a id="sym-1662625"></a>

## boost::detail::graph::mutate_graph_impl::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 733 · function

```
bool boost::detail::graph::mutate_graph_impl::is_directed() const
```

AST · строки 733–739

```
735 Возвращает boost::is_convertible< typename boost::graph_traits< MutableGraph >::directed_category, boost::directed_tag >::value
```

<a id="sym-1662626"></a>

## boost::detail::graph::mutate_graph_impl::do_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 741 · function

```
void boost::detail::graph::mutate_graph_impl::do_add_vertex(const node_t & node)
```

AST · строки 741–752

```
744 Объявляет — bgl_vertex_t v = add_vertex(graph_);
747 Вызывает bgl_nodes.insert(std::make_pair(node, v))
751 Вызывает put(node_id_prop_, dp_, v, node)
```

<a id="sym-1662627"></a>

## boost::detail::graph::mutate_graph_impl::do_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 754 · function

```
void boost::detail::graph::mutate_graph_impl::do_add_edge(const edge_t & edge,const node_t & source,const node_t & target)
```

AST · строки 754–769

```
757 Объявляет — std::pair< bgl_edge_t, bool > result = add_edge(bgl_nodes[source], bgl_nodes[target], graph_);
760 Если (!result.second)
763   Вызывает boost::throw_exception(bad_parallel_edge(source, target))
765 Иначе
767   Вызывает bgl_edges.insert(std::make_pair(edge, result.first))
```

<a id="sym-1662628"></a>

## boost::detail::graph::mutate_graph_impl::set_node_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 771 · function

```
void boost::detail::graph::mutate_graph_impl::set_node_property(const id_t & key,const node_t & node,const id_t & value)
```

Передаёт управление put с аргументами key, dp_, bgl_nodes[node], value. Сам вызов записан как отдельная инструкция.

AST · строки 771–775

```
774 Вызывает put(key, dp_, bgl_nodes[node], value)
```

<a id="sym-1662629"></a>

## boost::detail::graph::mutate_graph_impl::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 777 · function

```
void boost::detail::graph::mutate_graph_impl::set_edge_property(const id_t & key,const edge_t & edge,const id_t & value)
```

Передаёт управление put с аргументами key, dp_, bgl_edges[edge], value. Сам вызов записан как отдельная инструкция.

AST · строки 777–781

```
780 Вызывает put(key, dp_, bgl_edges[edge], value)
```

<a id="sym-1662630"></a>

## boost::detail::graph::mutate_graph_impl::set_graph_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 783 · function

```
void boost::detail::graph::mutate_graph_impl::set_graph_property(const id_t & key,const id_t & value)
```

Передаёт управление put с аргументами key, dp_, &graph_, value. Сам вызов записан как отдельная инструкция.

AST · строки 783–788

```
787 Вызывает put(key, dp_, &graph_, value)
```

<a id="sym-1662631"></a>

## boost::detail::graph::mutate_graph_impl::finish_building_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 790 · function

```
void boost::detail::graph::mutate_graph_impl::finish_building_graph()
```

AST · строки 790–790

```
790 Пустое тело функции.
```

<a id="sym-1662632"></a>

## boost::detail::graph::mutate_graph_impl::mutate_graph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 818 · function

```
boost::detail::graph::mutate_graph_impl::mutate_graph_impl(CSRGraph & graph,dynamic_properties & dp,std::string node_id_prop)
```

AST · строки 818–825

```
820 Инициализирует — : graph_(graph) , dp_(dp) , vertex_count(0) , node_id_prop_(node_id_prop)
824 Пустое тело функции.
```

<a id="sym-1662633"></a>

## boost::detail::graph::mutate_graph_impl::~mutate_graph_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 827 · function

```
boost::detail::graph::mutate_graph_impl::~mutate_graph_impl()
```

AST · строки 827–827

```
827 Пустое тело функции.
```

<a id="sym-1662634"></a>

## boost::detail::graph::mutate_graph_impl::finish_building_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 829 · function

```
void boost::detail::graph::mutate_graph_impl::finish_building_graph()
```

AST · строки 829–858

```
831 Операция — typedef compressed_sparse_row_graph< directedS, no_property, bgl_edge_t, GraphProperty, Vertex, EdgeIndex > TempCSRGraph;
834 Объявляет — TempCSRGraph temp(edges_are_unsorted_multi_pass, edges_to_add.begin(), edges_to_add.end(), counting_iterator< bgl_edge_t >(0), vertex_count);
837 Вызывает set_property(temp, graph_all, get_property(graph_, graph_all))
838 Вызывает graph_.assign(temp)
839 Объявляет — std::vector< edge_descriptor > edge_permutation_from_sorting( num_edges(temp));
841 Вложенное определение — BGL_FORALL_EDGES_T(e, temp, TempCSRGraph)
845 Операция — typedef boost::tuple< id_t, bgl_vertex_t, id_t > v_prop;
846 Вложенное определение — BOOST_FOREACH (const v_prop& t, vertex_props)
851 Операция — typedef boost::tuple< id_t, bgl_edge_t, id_t > e_prop;
852 Вложенное определение — BOOST_FOREACH (const e_prop& t, edge_props)
```

<a id="sym-1662635"></a>

## boost::detail::graph::mutate_graph_impl::is_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 860 · function

```
bool boost::detail::graph::mutate_graph_impl::is_directed() const
```

AST · строки 860–865

```
862 Возвращает boost::is_convertible< typename boost::graph_traits< CSRGraph >::directed_category, boost::directed_tag >::value
```

<a id="sym-1662636"></a>

## boost::detail::graph::mutate_graph_impl::do_add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 867 · function

```
void boost::detail::graph::mutate_graph_impl::do_add_vertex(const node_t & node)
```

AST · строки 867–879

```
870 Объявляет — bgl_vertex_t v = vertex_count++;
873 Вызывает bgl_nodes.insert(std::make_pair(node, v))
877 Вызывает vertex_props.push_back( boost::make_tuple(node_id_prop_, v, node))
```

<a id="sym-1662637"></a>

## boost::detail::graph::mutate_graph_impl::do_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 881 · function

```
void boost::detail::graph::mutate_graph_impl::do_add_edge(const edge_t & edge,const node_t & source,const node_t & target)
```

AST · строки 881–888

```
884 Объявляет — bgl_edge_t result = edges_to_add.size();
885 Вызывает edges_to_add.push_back( std::make_pair(bgl_nodes[source], bgl_nodes[target]))
887 Вызывает bgl_edges.insert(std::make_pair(edge, result))
```

<a id="sym-1662638"></a>

## boost::detail::graph::mutate_graph_impl::set_node_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 890 · function

```
void boost::detail::graph::mutate_graph_impl::set_node_property(const id_t & key,const node_t & node,const id_t & value)
```

AST · строки 890–895

```
893 Вызывает vertex_props.push_back( boost::make_tuple(key, bgl_nodes[node], value))
```

<a id="sym-1662639"></a>

## boost::detail::graph::mutate_graph_impl::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 897 · function

```
void boost::detail::graph::mutate_graph_impl::set_edge_property(const id_t & key,const edge_t & edge,const id_t & value)
```

AST · строки 897–902

```
900 Вызывает edge_props.push_back( boost::make_tuple(key, bgl_edges[edge], value))
```

<a id="sym-1662640"></a>

## boost::detail::graph::mutate_graph_impl::set_graph_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 904 · function

```
void boost::detail::graph::mutate_graph_impl::set_graph_property(const id_t & key,const id_t & value)
```

Передаёт управление put с аргументами key, dp_, &graph_, value. Сам вызов записан как отдельная инструкция.

AST · строки 904–909

```
908 Вызывает put(key, dp_, &graph_, value)
```

<a id="sym-1662641"></a>

## boost::read_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 942 · function

```
bool boost::read_graphviz(const std::string & data,MutableGraph & graph,dynamic_properties & dp,std::string const & node_id="node_id")
```

AST · строки 942–950

```
945 Ветка препроцессора — #ifdef BOOST_GRAPH_USE_SPIRIT_PARSER
946   Возвращает read_graphviz_spirit(data.begin(), data.end(), graph, dp, node_id)
947   Ветка препроцессора — #else // Non-Spirit parser
948     Возвращает read_graphviz_new(data, graph, dp, node_id)
```

<a id="sym-1662642"></a>

## boost::read_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 954 · function

```
bool boost::read_graphviz(InputIterator user_first,InputIterator user_last,MutableGraph & graph,dynamic_properties & dp,std::string const & node_id="node_id")
```

AST · строки 954–970

```
958 Ветка препроцессора — #ifdef BOOST_GRAPH_USE_SPIRIT_PARSER
959   Операция — typedef InputIterator is_t;
960   Операция — typedef boost::spirit::classic::multi_pass< is_t > iterator_t;
962   Объявляет — iterator_t first(boost::spirit::classic::make_multi_pass(user_first));
963   Объявляет — iterator_t last(boost::spirit::classic::make_multi_pass(user_last));
965   Возвращает read_graphviz_spirit(first, last, graph, dp, node_id)
966   Ветка препроцессора — #else // Non-Spirit parser
967     Возвращает read_graphviz_new( std::string(user_first, user_last), graph, dp, node_id)
```

<a id="sym-1662643"></a>

## boost::read_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/graphviz.hpp, строка 974 · function

```
bool boost::read_graphviz(std::istream & in,MutableGraph & graph,dynamic_properties & dp,std::string const & node_id="node_id")
```

AST · строки 974–980

```
977 Операция — typedef std::istream_iterator< char > is_t;
978 Операция — in >> std::noskipws
979 Возвращает read_graphviz(is_t(in), is_t(), graph, dp, node_id)
```

<a id="sym-1662644"></a>

## boost::grid_graph_index_map::grid_graph_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 53 · function

```
boost::grid_graph_index_map::grid_graph_index_map()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1662645"></a>

## boost::grid_graph_index_map::grid_graph_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 55 · function

```
boost::grid_graph_index_map::grid_graph_index_map(const Graph & graph)
```

AST · строки 55–55

```
55 Инициализирует — : m_graph(&graph)
55 Пустое тело функции.
```

<a id="sym-1662646"></a>

## boost::grid_graph_index_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 57 · function

```
value_type boost::grid_graph_index_map::operator [](key_type key) const
```

AST · строки 57–60

```
59 Возвращает (m_graph->index_of(key))
```

<a id="sym-1662647"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 62 · function

```
Index boost::get(const grid_graph_index_map<Graph,Descriptor,Index> & index_map,const typename grid_graph_index_map<Graph,Descriptor,Index>::key_type & key)
```

AST · строки 62–68

```
67 Возвращает (index_map[key])
```

<a id="sym-1662648"></a>

## boost::grid_graph_reverse_edge_map::grid_graph_reverse_edge_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 107 · function

```
boost::grid_graph_reverse_edge_map::grid_graph_reverse_edge_map()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1662649"></a>

## boost::grid_graph_reverse_edge_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 109 · function

```
value_type boost::grid_graph_reverse_edge_map::operator [](const key_type & key) const
```

AST · строки 109–112

```
111 Возвращает (value_type(key.second, key.first))
```

<a id="sym-1662650"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 114 · function

```
Descriptor boost::get(const grid_graph_reverse_edge_map<Descriptor> & rev_map,const typename grid_graph_reverse_edge_map<Descriptor>::key_type & key)
```

AST · строки 114–119

```
118 Возвращает (rev_map[key])
```

<a id="sym-1662651"></a>

## boost::detail::grid_graph_vertex_at::grid_graph_vertex_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 144 · function

```
boost::detail::grid_graph_vertex_at::grid_graph_vertex_at()
```

AST · строки 144–144

```
144 Инициализирует — : m_graph(0)
144 Пустое тело функции.
```

<a id="sym-1662652"></a>

## boost::detail::grid_graph_vertex_at::grid_graph_vertex_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 146 · function

```
boost::detail::grid_graph_vertex_at::grid_graph_vertex_at(const Graph * graph)
```

AST · строки 146–146

```
146 Инициализирует — : m_graph(graph)
146 Пустое тело функции.
```

<a id="sym-1662653"></a>

## boost::detail::grid_graph_vertex_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 148 · function

```
result_type boost::detail::grid_graph_vertex_at::operator ()(typename graph_traits<Graph>::vertices_size_type vertex_index) const
```

AST · строки 148–153

```
152 Возвращает (vertex(vertex_index, *m_graph))
```

<a id="sym-1662654"></a>

## boost::detail::grid_graph_out_edge_at::grid_graph_out_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 170 · function

```
boost::detail::grid_graph_out_edge_at::grid_graph_out_edge_at()
```

AST · строки 170–170

```
170 Инициализирует — : m_vertex(), m_graph(0)
170 Пустое тело функции.
```

<a id="sym-1662655"></a>

## boost::detail::grid_graph_out_edge_at::grid_graph_out_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 172 · function

```
boost::detail::grid_graph_out_edge_at::grid_graph_out_edge_at(vertex_descriptor source_vertex,const Graph * graph)
```

AST · строки 172–176

```
174 Инициализирует — : m_vertex(source_vertex), m_graph(graph)
175 Пустое тело функции.
```

<a id="sym-1662656"></a>

## boost::detail::grid_graph_out_edge_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 178 · function

```
result_type boost::detail::grid_graph_out_edge_at::operator ()(typename graph_traits<Graph>::degree_size_type out_edge_index) const
```

AST · строки 178–183

```
182 Возвращает (out_edge_at(m_vertex, out_edge_index, *m_graph))
```

<a id="sym-1662657"></a>

## boost::detail::grid_graph_in_edge_at::grid_graph_in_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 201 · function

```
boost::detail::grid_graph_in_edge_at::grid_graph_in_edge_at()
```

AST · строки 201–201

```
201 Инициализирует — : m_vertex(), m_graph(0)
201 Пустое тело функции.
```

<a id="sym-1662658"></a>

## boost::detail::grid_graph_in_edge_at::grid_graph_in_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 203 · function

```
boost::detail::grid_graph_in_edge_at::grid_graph_in_edge_at(vertex_descriptor target_vertex,const Graph * graph)
```

AST · строки 203–207

```
205 Инициализирует — : m_vertex(target_vertex), m_graph(graph)
206 Пустое тело функции.
```

<a id="sym-1662659"></a>

## boost::detail::grid_graph_in_edge_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 209 · function

```
result_type boost::detail::grid_graph_in_edge_at::operator ()(typename graph_traits<Graph>::degree_size_type in_edge_index) const
```

AST · строки 209–214

```
213 Возвращает (in_edge_at(m_vertex, in_edge_index, *m_graph))
```

<a id="sym-1662660"></a>

## boost::detail::grid_graph_edge_at::grid_graph_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 227 · function

```
boost::detail::grid_graph_edge_at::grid_graph_edge_at()
```

AST · строки 227–227

```
227 Инициализирует — : m_graph(0)
227 Пустое тело функции.
```

<a id="sym-1662661"></a>

## boost::detail::grid_graph_edge_at::grid_graph_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 229 · function

```
boost::detail::grid_graph_edge_at::grid_graph_edge_at(const Graph * graph)
```

AST · строки 229–229

```
229 Инициализирует — : m_graph(graph)
229 Пустое тело функции.
```

<a id="sym-1662662"></a>

## boost::detail::grid_graph_edge_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 231 · function

```
result_type boost::detail::grid_graph_edge_at::operator ()(typename graph_traits<Graph>::edges_size_type edge_index) const
```

AST · строки 231–235

```
234 Возвращает (edge_at(edge_index, *m_graph))
```

<a id="sym-1662663"></a>

## boost::detail::grid_graph_adjacent_vertex_at::grid_graph_adjacent_vertex_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 248 · function

```
boost::detail::grid_graph_adjacent_vertex_at::grid_graph_adjacent_vertex_at(result_type source_vertex,const Graph * graph)
```

AST · строки 248–252

```
250 Инициализирует — : m_vertex(source_vertex), m_graph(graph)
251 Пустое тело функции.
```

<a id="sym-1662664"></a>

## boost::detail::grid_graph_adjacent_vertex_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 254 · function

```
result_type boost::detail::grid_graph_adjacent_vertex_at::operator ()(typename graph_traits<Graph>::degree_size_type adjacent_index) const
```

AST · строки 254–260

```
258 Возвращает (target( out_edge_at(m_vertex, adjacent_index, *m_graph), *m_graph))
```

<a id="sym-1662665"></a>

## boost::grid_graph::grid_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 280 · function

```
boost::grid_graph::grid_graph()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1662666"></a>

## boost::grid_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 335 · function

```
vertex_descriptor boost::grid_graph::null_vertex()
```

AST · строки 335–342

```
337 Объявляет — vertex_descriptor maxed_out_vertex;
338 Вызывает std::fill(maxed_out_vertex.begin(), maxed_out_vertex.end(), (std::numeric_limits< vertices_size_type >::max)())
341 Возвращает (maxed_out_vertex)
```

<a id="sym-1662667"></a>

## boost::grid_graph::grid_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 345 · function

```
boost::grid_graph::grid_graph(vertex_descriptor dimension_lengths)
```

AST · строки 345–352

```
346 Инициализирует — : m_dimension_lengths(dimension_lengths)
349 Вызывает std::fill(m_wrap_dimension.begin(), m_wrap_dimension.end(), false)
351 Вызывает precalculate()
```

<a id="sym-1662668"></a>

## boost::grid_graph::grid_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 356 · function

```
boost::grid_graph::grid_graph(vertex_descriptor dimension_lengths,bool wrap_all_dimensions)
```

AST · строки 356–364

```
357 Инициализирует — : m_dimension_lengths(dimension_lengths)
360 Вызывает std::fill(m_wrap_dimension.begin(), m_wrap_dimension.end(), wrap_all_dimensions)
363 Вызывает precalculate()
```

<a id="sym-1662669"></a>

## boost::grid_graph::grid_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 368 · function

```
boost::grid_graph::grid_graph(vertex_descriptor dimension_lengths,WrapDimensionArray wrap_dimension)
```

AST · строки 368–374

```
370 Инициализирует — : m_dimension_lengths(dimension_lengths), m_wrap_dimension(wrap_dimension)
373 Вызывает precalculate()
```

<a id="sym-1662670"></a>

## boost::grid_graph::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 377 · function

```
std::size_t boost::grid_graph::dimensions() const
```

AST · строки 377–377

```
377 Возвращает (Dimensions)
```

<a id="sym-1662671"></a>

## boost::grid_graph::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 380 · function

```
vertices_size_type boost::grid_graph::length(std::size_t dimension) const
```

AST · строки 380–383

```
382 Возвращает (m_dimension_lengths[dimension])
```

<a id="sym-1662672"></a>

## boost::grid_graph::wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 386 · function

```
bool boost::grid_graph::wrapped(std::size_t dimension) const
```

AST · строки 386–389

```
388 Возвращает (m_wrap_dimension[dimension])
```

<a id="sym-1662673"></a>

## boost::grid_graph::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 393 · function

```
vertex_descriptor boost::grid_graph::next(vertex_descriptor vertex,std::size_t dimension_index,vertices_size_type distance=1) const
```

AST · строки 393–413

```
397 Объявляет — vertices_size_type new_position = vertex[dimension_index] + distance;
399 Если (wrapped(dimension_index))
401   Обновляет new_position операцией %= с length(dimension_index)
403 Иначе
406   Записывает в new_position значение (std::min)( new_position, vertices_size_type(length(dimension_index) - 1))
410 Записывает в vertex[dimension_index] значение new_position
412 Возвращает (vertex)
```

<a id="sym-1662674"></a>

## boost::grid_graph::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 417 · function

```
vertex_descriptor boost::grid_graph::previous(vertex_descriptor vertex,std::size_t dimension_index,vertices_size_type distance=1) const
```

AST · строки 417–430

```
423 Записывает в vertex[dimension_index] значение (distance > vertex[dimension_index]) ? (wrapped(dimension_index) ? (length(dimension_index) - (distance % length(dimension_index))) : 0) : vertex[dimension_index] - distance
429 Возвращает (vertex)
```

<a id="sym-1662675"></a>

## boost::grid_graph::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 434 · function

```
vertices_size_type boost::grid_graph::num_vertices() const
```

AST · строки 434–434

```
434 Возвращает (m_num_vertices)
```

<a id="sym-1662676"></a>

## boost::grid_graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 437 · function

```
edges_size_type boost::grid_graph::num_edges() const
```

AST · строки 437–437

```
437 Возвращает (m_num_edges)
```

<a id="sym-1662677"></a>

## boost::grid_graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 440 · function

```
edges_size_type boost::grid_graph::num_edges(std::size_t dimension_index) const
```

AST · строки 440–443

```
442 Возвращает (m_edge_count[dimension_index])
```

<a id="sym-1662678"></a>

## boost::grid_graph::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 446 · function

```
vertices_size_type boost::grid_graph::index_of(vertex_descriptor vertex) const
```

AST · строки 446–461

```
449 Объявляет — vertices_size_type vertex_index = 0;
450 Объявляет — vertices_size_type index_multiplier = 1;
452 Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
456   Обновляет vertex_index операцией += с (vertex[dimension_index] * index_multiplier)
457   Обновляет index_multiplier операцией *= с length(dimension_index)
460 Возвращает (vertex_index)
```

<a id="sym-1662679"></a>

## boost::grid_graph::vertex_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 465 · function

```
vertex_descriptor boost::grid_graph::vertex_at(vertices_size_type vertex_index) const
```

AST · строки 465–482

```
468 Объявляет — boost::array< vertices_size_type, Dimensions > vertex;
469 Объявляет — vertices_size_type index_divider = 1;
471 Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
475   Записывает в vertex[dimension_index] значение (vertex_index / index_divider) % length(dimension_index)
478   Обновляет index_divider операцией *= с length(dimension_index)
481 Возвращает (vertex)
```

<a id="sym-1662680"></a>

## boost::grid_graph::edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 487 · function

```
edge_descriptor boost::grid_graph::edge_at(edges_size_type edge_index) const
```

AST · строки 487–560

```
491 Объявляет — std::size_t dimension_index = 0;
492 Объявляет — edges_size_type dimension_edges = num_edges(0);
494 Цикл с условием — while (edge_index >= dimension_edges)
496   Обновляет edge_index операцией -= с dimension_edges
497   Операция — ++dimension_index
498   Записывает в dimension_edges значение num_edges(dimension_index)
501 Объявляет — vertex_descriptor vertex_source, vertex_target;
502 Объявляет — bool is_forward = ((edge_index / (num_edges(dimension_index) / 2)) == 0);
505 Если (wrapped(dimension_index))
507   Записывает в vertex_source значение vertex_at(edge_index % num_vertices())
508   Записывает в vertex_target значение is_forward ? next(vertex_source, dimension_index) : previous(vertex_source, dimension_index)
512 Иначе
522   Объявляет — edges_size_type vertex_offset = edge_index % num_edges(dimension_index);
528   Объявляет — vertices_size_type index_divider = 1;
530   Цикл — for (std::size_t dimension_index_iter = 0; dimension_index_iter < Dimensions; ++dimension_index_iter)
534     Объявляет — std::size_t dimension_length = (dimension_index_iter == dimension_index) ? length(dimension_index_iter) - 1 : length(dimension_index_iter);
539     Записывает в vertex_source[dimension_index_iter] значение (vertex_offset / index_divider) % dimension_length
542     Обновляет index_divider операцией *= с dimension_length
545   Если (is_forward)
547     Записывает в vertex_target значение next(vertex_source, dimension_index)
549   Иначе
553     Записывает в vertex_target значение vertex_source
554     Операция — ++vertex_source[dimension_index]
559 Возвращает (std::make_pair(vertex_source, vertex_target))
```

<a id="sym-1662681"></a>

## boost::grid_graph::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 563 · function

```
edges_size_type boost::grid_graph::index_of(edge_descriptor edge) const
```

AST · строки 563–656

```
565 Объявляет — vertex_descriptor source_vertex = source(edge, *this);
566 Объявляет — vertex_descriptor target_vertex = target(edge, *this);
568 Вызывает BOOST_ASSERT(source_vertex != target_vertex)
572 Объявляет — std::size_t different_dimension_index = 0;
574 Цикл с условием — while (source_vertex[different_dimension_index] == target_vertex[different_dimension_index])
578   Операция — ++different_dimension_index
581 Объявляет — edges_size_type edge_index = 0;
585 Цикл — for (std::size_t dimension_index = 0; dimension_index < different_dimension_index; ++dimension_index)
589   Обновляет edge_index операцией += с num_edges(dimension_index)
593 Объявляет — vertices_size_type source_position = source_vertex[different_dimension_index];
595 Объявляет — vertices_size_type target_position = target_vertex[different_dimension_index];
599 Объявляет — bool is_forward = true;
601 Если (wrapped(different_dimension_index))
608   Если (((target_position < source_position) && ((source_position - target_position) == 1)) || ((source_position < target_position) && ((target_position - source_position) > 1)))
614     Записывает в is_forward значение false
617 Иначе
617   Если (target_position < source_position)
619     Записывает в is_forward значение false
623 Если (!is_forward)
625   Обновляет edge_index операцией += с (num_edges(different_dimension_index) / 2)
629 Если (wrapped(different_dimension_index))
631   Обновляет edge_index операцией += с index_of(source_vertex)
633 Иначе
635   Объявляет — vertices_size_type index_multiplier = 1;
637   Если (!is_forward)
639     Операция — --source_vertex[different_dimension_index]
642   Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
646     Обновляет edge_index операцией += с (source_vertex[dimension_index] * index_multiplier)
648     Обновляет index_multiplier операцией *= с (dimension_index == different_dimension_index) ? length(dimension_index) - 1 : length(dimension_index)
655 Возвращает (edge_index)
```

<a id="sym-1662682"></a>

## boost::grid_graph::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 659 · function

```
degree_size_type boost::grid_graph::out_degree(vertex_descriptor vertex) const
```

AST · строки 659–684

```
662 Объявляет — degree_size_type out_edge_count = 0;
664 Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
671   Если ((vertex[dimension_index] == 0) || (vertex[dimension_index] == (length(dimension_index) - 1)))
674     Обновляет out_edge_count операцией += с (wrapped(dimension_index) ? 2 : 1)
676   Иначе
679     Обновляет out_edge_count операцией += с 2
683 Возвращает (out_edge_count)
```

<a id="sym-1662683"></a>

## boost::grid_graph::out_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 688 · function

```
edge_descriptor boost::grid_graph::out_edge_at(vertex_descriptor vertex,degree_size_type out_edge_index) const
```

AST · строки 688–734

```
692 Объявляет — edges_size_type edges_left = out_edge_index + 1;
693 Объявляет — std::size_t dimension_index = 0;
694 Объявляет — bool is_forward = false;
698 Цикл с условием — while (edges_left > 0)
701   Если (!wrapped(dimension_index))
703     Если (!is_forward && (vertex[dimension_index] == 0))
705       Записывает в is_forward значение true
706       Переходит к следующей итерации — continue;
708     Иначе
708       Если (is_forward && (vertex[dimension_index] == (length(dimension_index) - 1)))
712         Записывает в is_forward значение false
713         Операция — ++dimension_index
714         Переходит к следующей итерации — continue;
718   Операция — --edges_left
720   Если (edges_left > 0)
722     Записывает в is_forward значение !is_forward
724     Если (!is_forward)
726       Операция — ++dimension_index
731 Возвращает (std::make_pair(vertex, is_forward ? next(vertex, dimension_index) : previous(vertex, dimension_index)))
```

<a id="sym-1662684"></a>

## boost::grid_graph::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 737 · function

```
degree_size_type boost::grid_graph::in_degree(vertex_descriptor vertex) const
```

AST · строки 737–740

```
739 Возвращает (out_degree(vertex))
```

<a id="sym-1662685"></a>

## boost::grid_graph::in_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 744 · function

```
edge_descriptor boost::grid_graph::in_edge_at(vertex_descriptor vertex,edges_size_type in_edge_index) const
```

AST · строки 744–751

```
748 Объявляет — edge_descriptor out_edge = out_edge_at(vertex, in_edge_index);
749 Возвращает ( std::make_pair(target(out_edge, *this), source(out_edge, *this)))
```

<a id="sym-1662686"></a>

## boost::grid_graph::precalculate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 754 · function

```
void boost::grid_graph::precalculate()
```

AST · строки 754–781

```
756 Записывает в m_num_vertices значение std::accumulate(m_dimension_lengths.begin(), m_dimension_lengths.end(), vertices_size_type(1), std::multiplies< vertices_size_type >())
761 Записывает в m_num_edges значение 0
763 Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
767   Если (wrapped(dimension_index))
769     Записывает в m_edge_count[dimension_index] значение num_vertices() * 2
771   Иначе
773     Записывает в m_edge_count[dimension_index] значение (num_vertices() - (num_vertices() / length(dimension_index))) * 2
779   Обновляет m_num_edges операцией += с num_edges(dimension_index)
```

<a id="sym-1662687"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 797 · function

```
std::pair<typename type::vertex_iterator,typename type::vertex_iterator> boost::vertices(const type & graph)
```

AST · строки 797–807

```
799 Операция — typedef typename type::vertex_iterator vertex_iterator;
800 Операция — typedef typename type::vertex_function vertex_function;
801 Операция — typedef typename type::vertex_index_iterator vertex_index_iterator;
803 Возвращает (std::make_pair( vertex_iterator(vertex_index_iterator(0), vertex_function(&graph)), vertex_iterator(vertex_index_iterator(graph.num_vertices()), vertex_function(&graph))))
```

<a id="sym-1662688"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 809 · function

```
type::vertices_size_type boost::num_vertices(const type & graph)
```

Границы Ctags · строки 809–813

```
812 Возвращает (graph.num_vertices())
```

<a id="sym-1662689"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 815 · function

```
type::vertex_descriptor boost::vertex(typename type::vertices_size_type vertex_index,const type & graph)
```

Границы Ctags · строки 815–820

```
819 Возвращает (graph.vertex_at(vertex_index))
```

<a id="sym-1662690"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 828 · function

```
std::pair<typename type::out_edge_iterator,typename type::out_edge_iterator> boost::out_edges(typename type::vertex_descriptor vertex,const type & graph)
```

AST · строки 828–838

```
830 Операция — typedef typename type::degree_iterator degree_iterator;
831 Операция — typedef typename type::out_edge_function out_edge_function;
832 Операция — typedef typename type::out_edge_iterator out_edge_iterator;
834 Возвращает (std::make_pair(out_edge_iterator(degree_iterator(0), out_edge_function(vertex, &graph)), out_edge_iterator(degree_iterator(graph.out_degree(vertex)), out_edge_function(vertex, &graph))))
```

<a id="sym-1662691"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 840 · function

```
type::degree_size_type boost::out_degree(typename type::vertex_descriptor vertex,const type & graph)
```

Границы Ctags · строки 840–844

```
843 Возвращает (graph.out_degree(vertex))
```

<a id="sym-1662692"></a>

## boost::out_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 846 · function

```
type::edge_descriptor boost::out_edge_at(typename type::vertex_descriptor vertex,typename type::degree_size_type out_edge_index,const type & graph)
```

Границы Ctags · строки 846–851

```
850 Возвращает (graph.out_edge_at(vertex, out_edge_index))
```

<a id="sym-1662693"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 859 · function

```
std::pair<typename type::adjacency_iterator,typename type::adjacency_iterator> boost::adjacent_vertices(typename type::vertex_descriptor vertex,const type & graph)
```

AST · строки 859–871

```
862 Операция — typedef typename type::degree_iterator degree_iterator;
863 Операция — typedef typename type::adjacent_vertex_function adjacent_vertex_function;
865 Операция — typedef typename type::adjacency_iterator adjacency_iterator;
867 Возвращает (std::make_pair(adjacency_iterator(degree_iterator(0), adjacent_vertex_function(vertex, &graph)), adjacency_iterator(degree_iterator(graph.out_degree(vertex)), adjacent_vertex_function(vertex, &graph))))
```

<a id="sym-1662694"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 877 · function

```
type::edges_size_type boost::num_edges(const type & graph)
```

Границы Ctags · строки 877–880

```
879 Возвращает (graph.num_edges())
```

<a id="sym-1662695"></a>

## boost::edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 882 · function

```
type::edge_descriptor boost::edge_at(typename type::edges_size_type edge_index,const type & graph)
```

Границы Ctags · строки 882–886

```
885 Возвращает (graph.edge_at(edge_index))
```

<a id="sym-1662696"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 890 · function

```
std::pair<typename type::edge_iterator,typename type::edge_iterator> boost::edges(const type & graph)
```

AST · строки 890–900

```
892 Операция — typedef typename type::edge_index_iterator edge_index_iterator;
893 Операция — typedef typename type::edge_function edge_function;
894 Операция — typedef typename type::edge_iterator edge_iterator;
896 Возвращает (std::make_pair( edge_iterator(edge_index_iterator(0), edge_function(&graph)), edge_iterator(edge_index_iterator(graph.num_edges()), edge_function(&graph))))
```

<a id="sym-1662697"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 908 · function

```
std::pair<typename type::in_edge_iterator,typename type::in_edge_iterator> boost::in_edges(typename type::vertex_descriptor vertex,const type & graph)
```

AST · строки 908–918

```
910 Операция — typedef typename type::in_edge_function in_edge_function;
911 Операция — typedef typename type::degree_iterator degree_iterator;
912 Операция — typedef typename type::in_edge_iterator in_edge_iterator;
914 Возвращает (std::make_pair(in_edge_iterator(degree_iterator(0), in_edge_function(vertex, &graph)), in_edge_iterator(degree_iterator(graph.in_degree(vertex)), in_edge_function(vertex, &graph))))
```

<a id="sym-1662698"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 920 · function

```
type::degree_size_type boost::in_degree(typename type::vertex_descriptor vertex,const type & graph)
```

Границы Ctags · строки 920–924

```
923 Возвращает (graph.in_degree(vertex))
```

<a id="sym-1662699"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 926 · function

```
type::degree_size_type boost::degree(typename type::vertex_descriptor vertex,const type & graph)
```

Границы Ctags · строки 926–930

```
929 Возвращает (graph.out_degree(vertex) * 2)
```

<a id="sym-1662700"></a>

## boost::in_edge_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 932 · function

```
type::edge_descriptor boost::in_edge_at(typename type::vertex_descriptor vertex,typename type::degree_size_type in_edge_index,const type & graph)
```

Границы Ctags · строки 932–937

```
936 Возвращает (graph.in_edge_at(vertex, in_edge_index))
```

<a id="sym-1662701"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 943 · function

```
std::pair<typename type::edge_descriptor,bool> boost::edge(typename type::vertex_descriptor source_vertex,typename type::vertex_descriptor destination_vertex,const type & graph)
```

Границы Ctags · строки 943–1005

```
948 Объявляет — std::pair< typename type::edge_descriptor, bool > edge_exists = std::make_pair( std::make_pair(source_vertex, destination_vertex), false);
952 Цикл — for (std::size_t dimension_index = 0; dimension_index < Dimensions; ++dimension_index)
956   Объявляет — typename type::vertices_size_type dim_difference = 0;
957   Объявляет — typename type::vertices_size_type source_dim = source_vertex[dimension_index], dest_dim = destination_vertex[dimension_index];
961   Записывает в dim_difference значение (source_dim > dest_dim) ? (source_dim - dest_dim) : (dest_dim - source_dim)
964   Если (dim_difference > 0)
970     Если (edge_exists.second)
972       Записывает в edge_exists.second значение false
973       Выходит из ближайшего цикла или switch — break;
980     Если ((dim_difference == 1) || (graph.wrapped(dimension_index) && (((source_dim == 0) && (dest_dim == (graph.length(dimension_index) - 1))) || ((dest_dim == 0) && (source_dim == (graph.length(dimension_index) - 1))))))
990       Записывает в edge_exists.second значение true
993     Иначе
997       Записывает в edge_exists.second значение false
998       Выходит из ближайшего цикла или switch — break;
1004 Возвращает (edge_exists)
```

<a id="sym-1662702"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 1011 · function

```
type::vertices_size_type boost::get(vertex_index_t,const type & graph,typename type::vertex_descriptor vertex)
```

Границы Ctags · строки 1011–1015

```
1014 Возвращает (graph.index_of(vertex))
```

<a id="sym-1662703"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 1017 · function

```
type::edges_size_type boost::get(edge_index_t,const type & graph,typename type::edge_descriptor edge)
```

Границы Ctags · строки 1017–1021

```
1020 Возвращает (graph.index_of(edge))
```

<a id="sym-1662704"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 1025 · function

```
grid_graph_index_map<type,typename type::vertex_descriptor,typename type::vertices_size_type> boost::get(vertex_index_t,const type & graph)
```

AST · строки 1025–1029

```
1027 Возвращает (grid_graph_index_map< type, typename type::vertex_descriptor, typename type::vertices_size_type >(graph))
```

<a id="sym-1662705"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 1033 · function

```
grid_graph_index_map<type,typename type::edge_descriptor,typename type::edges_size_type> boost::get(edge_index_t,const type & graph)
```

AST · строки 1033–1037

```
1035 Возвращает (grid_graph_index_map< type, typename type::edge_descriptor, typename type::edges_size_type >(graph))
```

<a id="sym-1662706"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/grid_graph.hpp, строка 1040 · function

```
grid_graph_reverse_edge_map<typename type::edge_descriptor> boost::get(edge_reverse_t,const type & graph)
```

AST · строки 1040–1044

```
1042 Возвращает ( grid_graph_reverse_edge_map< typename type::edge_descriptor >())
```

<a id="sym-1662707"></a>

## boost::detail::update_position_visitor::update_position_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 64 · function

```
boost::detail::update_position_visitor::update_position_visitor(PositionMap position_map,NodeDistanceMap node_distance,const Topology & space,const Point & input_vector,double distance_limit,double learning_constant,double falloff_ratio)
```

AST · строки 64–76

```
68 Инициализирует — : position_map(position_map) , node_distance(node_distance) , space(space) , input_vector(input_vector) , distance_limit(distance_limit) , learning_constant(learning_constant) , falloff_ratio(falloff_ratio)
75 Пустое тело функции.
```

<a id="sym-1662708"></a>

## boost::detail::update_position_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 78 · function

```
void boost::detail::update_position_visitor::operator ()(vertex_descriptor v,const Graph &) const
```

AST · строки 78–93

```
80 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
81   Объявляет — using std::pow;
84 Если (get(node_distance, v) > distance_limit)
85   Вызывает BOOST_THROW_EXCEPTION(over_distance_limit())
86 Объявляет — Point old_position = get(position_map, v);
87 Объявляет — double distance = get(node_distance, v);
88 Объявляет — double fraction = learning_constant * pow(falloff_ratio, distance * distance);
90 Вызывает put(position_map, v, space.move_position_toward( old_position, fraction, input_vector))
```

<a id="sym-1662709"></a>

## boost::detail::gursoy_shortest::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 100 · function

```
void boost::detail::gursoy_shortest::run(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,NodeDistanceMap node_distance,UpdatePosition & update_position,EdgeWeightMap weight)
```

AST · строки 100–110

```
105 Вызывает boost::dijkstra_shortest_paths(g, s, weight_map(weight).visitor(boost::make_dijkstra_visitor( std::make_pair(boost::record_distances( node_distance, boost::on_edge_relaxed()), update_position))))
```

<a id="sym-1662710"></a>

## boost::detail::gursoy_shortest::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 117 · function

```
void boost::detail::gursoy_shortest::run(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,NodeDistanceMap node_distance,UpdatePosition & update_position,dummy_property_map)
```

AST · строки 117–127

```
122 Вызывает boost::breadth_first_search(g, s, visitor(boost::make_bfs_visitor( std::make_pair(boost::record_distances( node_distance, boost::on_tree_edge()), update_position))))
```

<a id="sym-1662711"></a>

## boost::gursoy_atun_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 135 · function

```
void boost::gursoy_atun_step(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,Diameter diameter,double learning_constant,VertexIndexMap vertex_index_map,EdgeWeightMap weight)
```

AST · строки 135–198

```
140 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
141   Объявляет — using std::exp;
142   Объявляет — using std::pow;
145 Операция — typedef typename graph_traits< VertexListAndIncidenceGraph >::vertex_iterator vertex_iterator;
148 Операция — typedef typename graph_traits< VertexListAndIncidenceGraph >::vertex_descriptor vertex_descriptor;
151 Операция — typedef typename Topology::point_type point_type;
152 Объявляет — vertex_iterator i, iend;
153 Объявляет — std::vector< double > distance_from_input_vector(num_vertices(graph));
154 Операция — typedef boost::iterator_property_map< std::vector< double >::iterator, VertexIndexMap, double, double& > DistanceFromInputMap;
157 Объявляет — DistanceFromInputMap distance_from_input( distance_from_input_vector.begin(), vertex_index_map);
159 Объявляет — std::vector< double > node_distance_map_vector(num_vertices(graph));
160 Операция — typedef boost::iterator_property_map< std::vector< double >::iterator, VertexIndexMap, double, double& > NodeDistanceMap;
163 Объявляет — NodeDistanceMap node_distance( node_distance_map_vector.begin(), vertex_index_map);
165 Объявляет — point_type input_vector = space.random_point();
166 Объявляет — vertex_descriptor min_distance_loc = graph_traits< VertexListAndIncidenceGraph >::null_vertex();
168 Объявляет — double min_distance = 0.0;
169 Объявляет — bool min_distance_unset = true;
170 Цикл — for (boost::tie(i, iend) = vertices(graph); i != iend; ++i)
172   Объявляет — double this_distance = space.distance(get(position, *i), input_vector);
173   Вызывает put(distance_from_input, *i, this_distance)
174   Если (min_distance_unset || this_distance < min_distance)
176     Записывает в min_distance значение this_distance
177     Записывает в min_distance_loc значение *i
179   Записывает в min_distance_unset значение false
181 Вызывает BOOST_ASSERT(!min_distance_unset)
182 Объявляет — boost::detail::update_position_visitor< PositionMap, NodeDistanceMap, Topology, VertexListAndIncidenceGraph > update_position(position, node_distance, space, input_vector, diameter, learning_constant, exp(-1. / (2 * diameter * diameter)));
186 Вызывает std::fill( node_distance_map_vector.begin(), node_distance_map_vector.end(), 0)
188 Защищённый блок — try
190   Операция — typedef detail::gursoy_shortest< EdgeWeightMap > shortest;
191   Вызывает shortest::run( graph, min_distance_loc, node_distance, update_position, weight)
194   Обработчик исключения — catch (const detail::over_distance_limit&)
```

<a id="sym-1662712"></a>

## boost::gursoy_atun_refine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 202 · function

```
void boost::gursoy_atun_refine(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,int nsteps,double diameter_initial,double diameter_final,double learning_constant_initial,double learning_constant_final,VertexIndexMap vertex_index_map,EdgeWeightMap weight)
```

AST · строки 202–242

```
208 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
209   Объявляет — using std::exp;
210   Объявляет — using std::pow;
213 Операция — typedef typename graph_traits< VertexListAndIncidenceGraph >::vertex_iterator vertex_iterator;
216 Объявляет — vertex_iterator i, iend;
217 Объявляет — double diameter_ratio = (double)diameter_final / diameter_initial;
218 Объявляет — double learning_constant_ratio = learning_constant_final / learning_constant_initial;
220 Объявляет — std::vector< double > distance_from_input_vector(num_vertices(graph));
221 Операция — typedef boost::iterator_property_map< std::vector< double >::iterator, VertexIndexMap, double, double& > DistanceFromInputMap;
224 Объявляет — DistanceFromInputMap distance_from_input( distance_from_input_vector.begin(), vertex_index_map);
226 Объявляет — std::vector< int > node_distance_map_vector(num_vertices(graph));
227 Операция — typedef boost::iterator_property_map< std::vector< int >::iterator, VertexIndexMap, double, double& > NodeDistanceMap;
230 Объявляет — NodeDistanceMap node_distance( node_distance_map_vector.begin(), vertex_index_map);
232 Цикл — for (int round = 0; round < nsteps; ++round)
234   Объявляет — double part_done = (double)round / (nsteps - 1);
236   Объявляет — int diameter = (int)(diameter_initial * pow(diameter_ratio, part_done));
237   Объявляет — double learning_constant = learning_constant_initial * pow(learning_constant_ratio, part_done);
239   Вызывает gursoy_atun_step(graph, space, position, diameter, learning_constant, vertex_index_map, weight)
```

<a id="sym-1662713"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 246 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,int nsteps,double diameter_initial,double diameter_final,double learning_constant_initial,double learning_constant_final,VertexIndexMap vertex_index_map,EdgeWeightMap weight)
```

AST · строки 246–263

```
252 Операция — typedef typename graph_traits< VertexListAndIncidenceGraph >::vertex_iterator vertex_iterator;
255 Объявляет — vertex_iterator i, iend;
256 Цикл — for (boost::tie(i, iend) = vertices(graph); i != iend; ++i)
258   Вызывает put(position, *i, space.random_point())
260 Вызывает gursoy_atun_refine(graph, space, position, nsteps, diameter_initial, diameter_final, learning_constant_initial, learning_constant_final, vertex_index_map, weight)
```

<a id="sym-1662714"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 267 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,int nsteps,double diameter_initial,double diameter_final,double learning_constant_initial,double learning_constant_final,VertexIndexMap vertex_index_map)
```

AST · строки 267–276

```
273 Вызывает gursoy_atun_layout(graph, space, position, nsteps, diameter_initial, diameter_final, learning_constant_initial, learning_constant_final, vertex_index_map, dummy_property_map())
```

<a id="sym-1662715"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 280 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,int nsteps,double diameter_initial,double diameter_final=1.0,double learning_constant_initial=0.8,double learning_constant_final=0.2)
```

AST · строки 280–289

```
286 Вызывает gursoy_atun_layout(graph, space, position, nsteps, diameter_initial, diameter_final, learning_constant_initial, learning_constant_final, get(vertex_index, graph))
```

<a id="sym-1662716"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 293 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,int nsteps)
```

AST · строки 293–302

```
296 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
297   Объявляет — using std::sqrt;
300 Вызывает gursoy_atun_layout( graph, space, position, nsteps, sqrt((double)num_vertices(graph)))
```

<a id="sym-1662717"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 306 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position)
```

AST · строки 306–310

```
309 Вызывает gursoy_atun_layout(graph, space, position, num_vertices(graph))
```

<a id="sym-1662718"></a>

## boost::gursoy_atun_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/gursoy_atun_layout.hpp, строка 314 · function

```
void boost::gursoy_atun_layout(const VertexListAndIncidenceGraph & graph,const Topology & space,PositionMap position,const bgl_named_params<P,T,R> & params)
```

AST · строки 314–334

```
318 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
319   Объявляет — using std::sqrt;
322 Объявляет — std::pair< double, double > diam(sqrt(double(num_vertices(graph))), 1.0);
323 Объявляет — std::pair< double, double > learn(0.8, 0.2);
324 Вызывает gursoy_atun_layout(graph, space, position, choose_param(get_param(params, iterations_t()), num_vertices(graph)), choose_param(get_param(params, diameter_range_t()), diam).first, choose_param(get_param(params, diameter_range_t()), diam).second, choose_param(get_param(params, learning_constant_range_t()), learn) .first, choose_param(get_param(params, learning_constant_range_t()), learn) .second, choose_const_pmap(get_param(params, vertex_index), graph, vertex_index), choose_param(get_param(params, edge_weight), dummy_property_map()))
```

<a id="sym-1662719"></a>

## boost::hawick_circuits_detail::get_all_adjacent_vertices::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 52 · function

```
result<get_all_adjacent_vertices (BOOST_FWD_REF (Vertex),BOOST_FWD_REF (Graph))>::type boost::hawick_circuits_detail::get_all_adjacent_vertices::operator ()(BOOST_FWD_REF (Vertex)v,BOOST_FWD_REF (Graph)g) const
```

AST · строки 52–56

```
54 Возвращает adjacent_vertices( boost::forward< Vertex >(v), boost::forward< Graph >(g))
```

<a id="sym-1662720"></a>

## boost::hawick_circuits_detail::get_unique_adjacent_vertices::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 73 · function

```
result<get_unique_adjacent_vertices (Vertex,Graph const &)>::type boost::hawick_circuits_detail::get_unique_adjacent_vertices::operator ()(Vertex v,Graph const & g) const
```

AST · строки 73–79

```
75 Операция — typedef typename result< get_unique_adjacent_vertices( Vertex, Graph const&) >::type Set;
77 Возвращает Set( adjacent_vertices(v, g).first, adjacent_vertices(v, g).second)
```

<a id="sym-1662721"></a>

## boost::hawick_circuits_detail::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 87 · function

```
bool boost::hawick_circuits_detail::contains(Container const & c,Value const & v)
```

AST · строки 87–90

```
89 Возвращает std::find(boost::begin(c), boost::end(c), v) != boost::end(c)
```

<a id="sym-1662722"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::blocked_false_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 123 · function

```
BlockedColor boost::hawick_circuits_detail::hawick_circuits_from::blocked_false_color()
```

AST · строки 123–126

```
125 Возвращает color_traits< BlockedColor >::white()
```

<a id="sym-1662723"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::blocked_true_color

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 128 · function

```
BlockedColor boost::hawick_circuits_detail::hawick_circuits_from::blocked_true_color()
```

AST · строки 128–131

```
130 Возвращает color_traits< BlockedColor >::black()
```

<a id="sym-1662724"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::blocked_map_starts_all_unblocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 135 · function

```
bool boost::hawick_circuits_detail::hawick_circuits_from::blocked_map_starts_all_unblocked() const
```

AST с фрагментами · строки 135–141

```
137 Фрагмент с неоднозначным синтаксисом — BOOST_FOREACH (Vertex v, vertices(graph_))
138 Если (is_blocked(v))
139   Возвращает false
140 Возвращает true
```

<a id="sym-1662725"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::all_closed_rows_are_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 145 · function

```
bool boost::hawick_circuits_detail::hawick_circuits_from::all_closed_rows_are_empty() const
```

AST с фрагментами · строки 145–151

```
147 Фрагмент с неоднозначным синтаксисом — BOOST_FOREACH (typename ClosedMatrix::reference row, closed_)
148 Если (!row.empty())
149   Возвращает false
150 Возвращает true
```

<a id="sym-1662726"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::hawick_circuits_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 154 · function

```
boost::hawick_circuits_detail::hawick_circuits_from::hawick_circuits_from(Graph const & graph,Visitor & visitor,VertexIndexMap const & vim,Stack & stack,ClosedMatrix & closed,VerticesSize n_vertices,unsigned int max_length)
```

AST · строки 154–173

```
157 Инициализирует — : graph_(graph) , visitor_(visitor) , vim_(vim) , stack_(stack) , closed_(closed) , blocked_(n_vertices, vim_) , max_length_(max_length)
165 Вызывает BOOST_ASSERT(blocked_map_starts_all_unblocked())
170 Вызывает BOOST_ASSERT(stack_.empty())
171 Вызывает BOOST_ASSERT(closed_.size() == n_vertices)
172 Вызывает BOOST_ASSERT(all_closed_rows_are_empty())
```

<a id="sym-1662727"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 177 · function

```
VertexIndex boost::hawick_circuits_detail::hawick_circuits_from::index_of(Vertex v) const
```

Возвращает результат get с аргументами vim_, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает get(vim_, v)
```

<a id="sym-1662728"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::is_closed_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 180 · function

```
bool boost::hawick_circuits_detail::hawick_circuits_from::is_closed_to(Vertex u,Vertex v) const
```

AST · строки 180–185

```
182 Операция — typedef typename ClosedMatrix::const_reference VertexList;
183 Объявляет — VertexList closed_to_u = closed_[index_of(u)];
184 Возвращает contains(closed_to_u, v)
```

<a id="sym-1662729"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::close_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 188 · function

```
void boost::hawick_circuits_detail::hawick_circuits_from::close_to(Vertex u,Vertex v)
```

AST · строки 188–192

```
190 Вызывает BOOST_ASSERT(!is_closed_to(u, v))
191 Вызывает closed_[index_of(u)].push_back(v)
```

<a id="sym-1662730"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::is_blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 195 · function

```
bool boost::hawick_circuits_detail::hawick_circuits_from::is_blocked(Vertex v) const
```

AST · строки 195–198

```
197 Возвращает get(blocked_, v) == blocked_true_color()
```

<a id="sym-1662731"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 201 · function

```
void boost::hawick_circuits_detail::hawick_circuits_from::block(Vertex v)
```

AST · строки 201–201

```
201 Вызывает put(blocked_, v, blocked_true_color())
```

<a id="sym-1662732"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 204 · function

```
void boost::hawick_circuits_detail::hawick_circuits_from::unblock(Vertex u)
```

AST · строки 204–219

```
206 Операция — typedef typename ClosedMatrix::reference VertexList;
208 Вызывает put(blocked_, u, blocked_false_color())
209 Объявляет — VertexList closed_to_u = closed_[index_of(u)];
211 Цикл с условием — while (!closed_to_u.empty())
213   Объявляет — Vertex const w = closed_to_u.back();
214   Вызывает closed_to_u.pop_back()
215   Если (is_blocked(w))
216     Вызывает unblock(w)
218 Вызывает BOOST_ASSERT(closed_to_u.empty())
```

<a id="sym-1662733"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::circuit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 222 · function

```
bool boost::hawick_circuits_detail::hawick_circuits_from::circuit(Vertex start,Vertex v)
```

AST · строки 222–289

```
224 Объявляет — bool found_circuit = false;
225 Вызывает stack_.push_back(v)
226 Вызывает block(v)
229 Объявляет — bool const truncate_search = (max_length_ > 0 && stack_.size() >= max_length_);
233 Объявляет — VertexIndex const index_of_start = index_of(start);
234 Объявляет — AdjacentVertices const adj_vertices = GetAdjacentVertices()(v, graph_);
236 Объявляет — AdjacencyIterator const w_end = boost::end(adj_vertices);
238 Цикл — for (AdjacencyIterator w_it = boost::begin(adj_vertices); w_it != w_end; ++w_it)
241   Объявляет — Vertex const w = *w_it;
245   Если (index_of(w) < index_of_start)
246     Переходит к следующей итерации — continue;
249   Иначе
249     Если (w == start)
253       Вызывает visitor_.cycle(const_cast< Stack const& >(stack_), graph_)
254       Записывает в found_circuit значение true
259     Иначе
259       Если (truncate_search)
260         Переходит к следующей итерации — continue;
264       Иначе
264         Если (!is_blocked(w) && circuit(start, w))
265           Записывает в found_circuit значение true
268 Объявляет — bool const finish_circuit = (found_circuit || truncate_search);
269 Если (finish_circuit)
270   Вызывает unblock(v)
271 Иначе
272   Цикл — for (AdjacencyIterator w_it = boost::begin(adj_vertices); w_it != w_end; ++w_it)
275     Объявляет — Vertex const w = *w_it;
278     Если (index_of(w) < index_of_start)
279       Переходит к следующей итерации — continue;
282     Если (!is_closed_to(w, v))
283       Вызывает close_to(w, v)
286 Вызывает BOOST_ASSERT(v == stack_.back())
287 Вызывает stack_.pop_back()
288 Возвращает finish_circuit
```

<a id="sym-1662734"></a>

## boost::hawick_circuits_detail::hawick_circuits_from::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 292 · function

```
void boost::hawick_circuits_detail::hawick_circuits_from::operator ()(Vertex start)
```

Передаёт управление circuit с аргументами start, start. Сам вызов записан как отдельная инструкция.

AST · строки 292–292

```
292 Вызывает circuit(start, start)
```

<a id="sym-1662735"></a>

## boost::hawick_circuits_detail::call_hawick_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 306 · function

```
void boost::hawick_circuits_detail::call_hawick_circuits(Graph const & graph,Visitor visitor,VertexIndexMap const & vertex_index_map,unsigned int max_length)
```

AST · строки 306–346

```
310 Операция — typedef graph_traits< Graph > Traits;
311 Операция — typedef typename Traits::vertex_descriptor Vertex;
312 Операция — typedef typename Traits::vertices_size_type VerticesSize;
313 Операция — typedef typename Traits::vertex_iterator VertexIterator;
315 Операция — typedef std::vector< Vertex > Stack;
316 Операция — typedef std::vector< std::vector< Vertex > > ClosedMatrix;
318 Операция — typedef hawick_circuits_from< Graph, Visitor, VertexIndexMap, Stack, ClosedMatrix, GetAdjacentVertices > SubAlgorithm;
322 Объявляет — VerticesSize const n_vertices = num_vertices(graph);
323 Объявляет — Stack stack;
324 Вызывает stack.reserve(n_vertices)
325 Объявляет — ClosedMatrix closed(n_vertices);
327 Объявляет — VertexIterator start, last;
328 Цикл — for (boost::tie(start, last) = vertices(graph); start != last; ++start)
337   Объявляет — SubAlgorithm sub_algo( graph, visitor, vertex_index_map, stack, closed, n_vertices, max_length);
340   Вызывает sub_algo(*start)
341   Вызывает stack.clear()
342   Объявляет — typename ClosedMatrix::iterator row, last_row = closed.end();
343   Цикл — for (row = closed.begin(); row != last_row; ++row)
344     Вызывает row->clear()
```

<a id="sym-1662736"></a>

## boost::hawick_circuits_detail::call_hawick_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 349 · function

```
void boost::hawick_circuits_detail::call_hawick_circuits(Graph const & graph,BOOST_FWD_REF (Visitor)visitor,unsigned int max_length)
```

AST · строки 349–356

```
353 Вызывает call_hawick_circuits< GetAdjacentVertices >(graph, boost::forward< Visitor >(visitor), get(vertex_index, graph), max_length)
```

<a id="sym-1662737"></a>

## boost::hawick_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 361 · function

```
void boost::hawick_circuits(BOOST_FWD_REF (Graph)graph,BOOST_FWD_REF (Visitor)visitor,BOOST_FWD_REF (VertexIndexMap)vertex_index_map,unsigned int max_length=0)
```

Границы Ctags · строки 361–369

```
365 Вызывает hawick_circuits_detail::call_hawick_circuits< hawick_circuits_detail::get_all_adjacent_vertices >( boost::forward< Graph >(graph), boost::forward< Visitor >(visitor), boost::forward< VertexIndexMap >(vertex_index_map), max_length)
```

<a id="sym-1662738"></a>

## boost::hawick_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 372 · function

```
void boost::hawick_circuits(BOOST_FWD_REF (Graph)graph,BOOST_FWD_REF (Visitor)visitor,unsigned int max_length=0)
```

Границы Ctags · строки 372–379

```
375 Вызывает hawick_circuits_detail::call_hawick_circuits< hawick_circuits_detail::get_all_adjacent_vertices >( boost::forward< Graph >(graph), boost::forward< Visitor >(visitor), max_length)
```

<a id="sym-1662739"></a>

## boost::hawick_unique_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 386 · function

```
void boost::hawick_unique_circuits(BOOST_FWD_REF (Graph)graph,BOOST_FWD_REF (Visitor)visitor,BOOST_FWD_REF (VertexIndexMap)vertex_index_map,unsigned int max_length=0)
```

Границы Ctags · строки 386–395

```
391 Вызывает hawick_circuits_detail::call_hawick_circuits< hawick_circuits_detail::get_unique_adjacent_vertices >( boost::forward< Graph >(graph), boost::forward< Visitor >(visitor), boost::forward< VertexIndexMap >(vertex_index_map), max_length)
```

<a id="sym-1662740"></a>

## boost::hawick_unique_circuits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/hawick_circuits.hpp, строка 398 · function

```
void boost::hawick_unique_circuits(BOOST_FWD_REF (Graph)graph,BOOST_FWD_REF (Visitor)visitor,unsigned int max_length=0)
```

Границы Ctags · строки 398–406

```
402 Вызывает hawick_circuits_detail::call_hawick_circuits< hawick_circuits_detail::get_unique_adjacent_vertices >( boost::forward< Graph >(graph), boost::forward< Visitor >(visitor), max_length)
```

<a id="sym-1662741"></a>

## boost::mcr_float::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 47 · function

```
Float boost::mcr_float::infinity()
```

AST · строки 47–50

```
49 Возвращает std::numeric_limits< value_type >::infinity()
```

<a id="sym-1662742"></a>

## boost::mcr_float::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 52 · function

```
Float boost::mcr_float::epsilon()
```

Возвращает результат Float с аргументами -0.005. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Float(-0.005)
```

<a id="sym-1662743"></a>

## boost::detail::float_wrapper::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 77 · function

```
value_type boost::detail::float_wrapper::infinity()
```

AST · строки 77–80

```
79 Возвращает FloatTraits::infinity() * ComparatorProps::multiplier
```

<a id="sym-1662744"></a>

## boost::detail::float_wrapper::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 82 · function

```
value_type boost::detail::float_wrapper::epsilon()
```

AST · строки 82–85

```
84 Возвращает FloatTraits::epsilon() * ComparatorProps::multiplier
```

<a id="sym-1662745"></a>

## boost::detail::mcr_howard::mcr_howard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 151 · function

```
boost::detail::mcr_howard::mcr_howard(const Graph & g,VertexIndexMap vim,EdgeWeight1 ewm,EdgeWeight2 ew2m)
```

AST · строки 151–171

```
153 Инициализирует — : m_g(g) , m_vim(vim) , m_ew1m(ewm) , m_ew2m(ew2m) , m_bound(mcr_bound()) , m_cr(m_bound) , m_V(num_vertices(m_g)) , m_dis(m_V, 0) , m_dm(m_dis.begin(), m_vim) , m_policyc(m_V) , m_policy(m_policyc.begin(), m_vim) , m_inelc(m_V) , m_inel(m_inelc.begin(), m_vim) , m_badvc(m_V, false) , m_badv(m_badvc.begin(), m_vim) , m_colcv(m_V) , m_col_bfs(m_V)
170 Пустое тело функции.
```

<a id="sym-1662746"></a>

## boost::detail::mcr_howard::ocr_howard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 178 · function

```
float_t boost::detail::mcr_howard::ocr_howard()
```

AST · строки 178–199

```
180 Вызывает construct_policy_graph()
181 Объявляет — int k = 0;
182 Объявляет — float_t mcr = 0;
183 Тело цикла — do
185   Записывает в mcr значение policy_mcr()
186   Операция — ++k
183 Условие продолжения — ( try_improve_policy(mcr) && k < 100)
190 Объявляет — const float_t eps_ = -0.00000001 * cmp_props_t::multiplier;
191 Если (m_cmp(mcr, m_bound + eps_))
193   Возвращает FloatTraits::infinity()
195 Иначе
197   Возвращает mcr
```

<a id="sym-1662747"></a>

## boost::detail::mcr_howard::~mcr_howard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 200 · function

```
boost::detail::mcr_howard::~mcr_howard()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1662748"></a>

## boost::detail::mcr_howard::store_critical_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 203 · function

```
void boost::detail::mcr_howard::store_critical_edge(edge_t,critical_cycle_t &)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1662749"></a>

## boost::detail::mcr_howard::store_critical_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 204 · function

```
void boost::detail::mcr_howard::store_critical_cycle(critical_cycle_t &)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1662750"></a>

## boost::detail::mcr_howard::mcr_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 210 · function

```
float_t boost::detail::mcr_howard::mcr_bound()
```

AST · строки 210–232

```
212 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vie;
213 Объявляет — typename graph_traits< Graph >::out_edge_iterator oei, oeie;
214 Объявляет — float_t cz = (std::numeric_limits< float_t >::max)();
216 Объявляет — float_t s = 0;
217 Объявляет — const float_t eps_ = std::numeric_limits< float_t >::epsilon();
218 Цикл — for (boost::tie(vi, vie) = vertices(m_g); vi != vie; ++vi)
220   Цикл — for (boost::tie(oei, oeie) = out_edges(*vi, m_g); oei != oeie; ++oei)
223     Обновляет s операцией += с std::abs(m_ew1m[*oei])
224     Объявляет — float_t a = std::abs(m_ew2m[*oei]);
225     Если (a > eps_ && a < cz)
227       Записывает в cz значение a
231 Возвращает cmp_props_t::multiplier * (s / cz)
```

<a id="sym-1662751"></a>

## boost::detail::mcr_howard::construct_policy_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 237 · function

```
void boost::detail::mcr_howard::construct_policy_graph()
```

AST · строки 237–267

```
239 Записывает в m_sink значение graph_traits< Graph >().null_vertex()
240 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vie;
241 Объявляет — typename graph_traits< Graph >::out_edge_iterator oei, oeie;
242 Цикл — for (boost::tie(vi, vie) = vertices(m_g); vi != vie; ++vi)
244   Объявляет — using namespace boost::placeholders;
246   Записывает в boost::tie(oei, oeie) значение out_edges(*vi, m_g)
247   Объявляет — typename graph_traits< Graph >::out_edge_iterator mei = boost::first_max_element(oei, oeie, boost::bind(m_cmp, boost::bind(&EdgeWeight1::operator[], m_ew1m, _1), boost::bind(&EdgeWeight1::operator[], m_ew1m, _2)));
252   Если (mei == oeie)
254     Если (m_sink == graph_traits< Graph >().null_vertex())
256       Записывает в m_sink значение *vi
258     Записывает в m_badv[*vi] значение true
259     Вызывает m_inel[m_sink].push_back(*vi)
261   Иначе
263     Вызывает m_inel[target(*mei, m_g)].push_back(*vi)
264     Записывает в m_policy[*vi] значение *mei
```

<a id="sym-1662752"></a>

## boost::detail::mcr_howard::mcr_bfv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 272 · function

```
void boost::detail::mcr_howard::mcr_bfv(vertex_t sv,float_t cr,color_map_t c)
```

AST · строки 272–301

```
274 Объявляет — boost::queue< vertex_t > Q;
275 Записывает в c[sv] значение my_black
276 Вызывает Q.push(sv)
277 Цикл с условием — while (!Q.empty())
279   Объявляет — vertex_t v = Q.top();
280   Вызывает Q.pop()
281   Цикл — for (typename pinel_t::const_iterator itr = m_inel[v].begin(); itr != m_inel[v].end(); ++itr) // For all in_edges of the policy graph
285     Если (*itr != sv)
287       Если (m_badv[*itr])
289         Записывает в m_dm[*itr] значение m_dm[v] + m_bound - cr
291       Иначе
293         Записывает в m_dm[*itr] значение m_dm[v] + m_ew1m[m_policy[*itr]] - m_ew2m[m_policy[*itr]] * cr
296       Записывает в c[*itr] значение my_black
297       Вызывает Q.push(*itr)
```

<a id="sym-1662753"></a>

## boost::detail::mcr_howard::find_cycle_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 308 · function

```
vertex_t boost::detail::mcr_howard::find_cycle_vertex(vertex_t sv)
```

AST · строки 308–326

```
310 Объявляет — vertex_t gv = sv;
311 Вызывает std::fill(m_colcv.begin(), m_colcv.end(), my_white)
312 Объявляет — color_map_t cm(m_colcv.begin(), m_vim);
313 Тело цикла — do
315   Записывает в cm[gv] значение my_black
316   Если (!m_badv[gv])
318     Записывает в gv значение target(m_policy[gv], m_g)
320   Иначе
322     Записывает в gv значение m_sink
313 Условие продолжения — (cm[gv] != my_black)
325 Возвращает gv
```

<a id="sym-1662754"></a>

## boost::detail::mcr_howard::cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 331 · function

```
float_t boost::detail::mcr_howard::cycle_ratio(vertex_t sv)
```

AST · строки 331–352

```
333 Если (sv == m_sink)
334   Возвращает m_bound
335 Объявляет — std::pair< float_t, float_t > sums_(float_t(0), float_t(0));
336 Объявляет — vertex_t v = sv;
337 Объявляет — critical_cycle_t cc;
338 Тело цикла — do
340   Вызывает store_critical_edge(m_policy[v], cc)
341   Обновляет sums_.first операцией += с m_ew1m[m_policy[v]]
342   Обновляет sums_.second операцией += с m_ew2m[m_policy[v]]
343   Записывает в v значение target(m_policy[v], m_g)
338 Условие продолжения — (v != sv)
345 Объявляет — float_t cr = sums_.first / sums_.second;
346 Если (m_cmp(m_cr, cr))
348   Записывает в m_cr значение cr
349   Вызывает store_critical_cycle(cc)
351 Возвращает cr
```

<a id="sym-1662755"></a>

## boost::detail::mcr_howard::policy_mcr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 357 · function

```
float_t boost::detail::mcr_howard::policy_mcr()
```

AST · строки 357–380

```
359 Объявляет — using namespace boost::placeholders;
361 Вызывает std::fill(m_col_bfs.begin(), m_col_bfs.end(), my_white)
362 Объявляет — color_map_t vcm_ = color_map_t(m_col_bfs.begin(), m_vim);
363 Объявляет — typename graph_traits< Graph >::vertex_iterator uv_itr, vie;
364 Записывает в boost::tie(uv_itr, vie) значение vertices(m_g)
365 Объявляет — float_t mcr = m_bound;
366 Цикл с условием — while ((uv_itr = std::find_if(uv_itr, vie, boost::bind(std::equal_to< my_color_type >(), my_white, boost::bind(&color_map_t::operator[], vcm_, _1)))) != vie) /// While there are undiscovered vertices
372   Объявляет — vertex_t gv = find_cycle_vertex(*uv_itr);
373   Объявляет — float_t cr = cycle_ratio(gv);
374   Вызывает mcr_bfv(gv, cr, vcm_)
375   Если (m_cmp(mcr, cr))
376     Записывает в mcr значение cr
377   Операция — ++uv_itr
379 Возвращает mcr
```

<a id="sym-1662756"></a>

## boost::detail::mcr_howard::improve_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 385 · function

```
void boost::detail::mcr_howard::improve_policy(vertex_t s,edge_t new_edge)
```

AST · строки 385–395

```
387 Объявляет — vertex_t t = target(m_policy[s], m_g);
388 Объявляет — typename property_traits< VertexIndexMap >::value_type ti = m_vim[t];
390 Вызывает m_inelc[ti].erase( std::find(m_inelc[ti].begin(), m_inelc[ti].end(), s))
392 Записывает в m_policy[s] значение new_edge
393 Записывает в t значение target(new_edge, m_g)
394 Вызывает m_inel[t].push_back(s)
```

<a id="sym-1662757"></a>

## boost::detail::mcr_howard::try_improve_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 400 · function

```
bool boost::detail::mcr_howard::try_improve_policy(float_t cr)
```

AST · строки 400–435

```
402 Объявляет — bool improved = false;
403 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vie;
404 Объявляет — typename graph_traits< Graph >::out_edge_iterator oei, oeie;
405 Объявляет — const float_t eps_ = FloatTraits::epsilon();
406 Цикл — for (boost::tie(vi, vie) = vertices(m_g); vi != vie; ++vi)
408   Если (!m_badv[*vi])
410     Цикл — for (boost::tie(oei, oeie) = out_edges(*vi, m_g); oei != oeie; ++oei)
413       Объявляет — vertex_t t = target(*oei, m_g);
415       Объявляет — float_t dis_ = m_ew1m[*oei] - m_ew2m[*oei] * cr + m_dm[t];
417       Если (m_cmp(m_dm[*vi] + eps_, dis_))
419         Вызывает improve_policy(*vi, *oei)
420         Записывает в m_dm[*vi] значение dis_
421         Записывает в improved значение true
425   Иначе
427     Объявляет — float_t dis_ = m_bound - cr + m_dm[m_sink];
428     Если (m_cmp(m_dm[*vi] + eps_, dis_))
430       Записывает в m_dm[*vi] значение dis_
434 Возвращает improved
```

<a id="sym-1662758"></a>

## boost::detail::mcr_howard1::mcr_howard1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 476 · function

```
boost::detail::mcr_howard1::mcr_howard1(const Graph & g,VertexIndexMap vim,EdgeWeight1 ewm,EdgeWeight2 ew2m)
```

AST · строки 476–480

```
478 Инициализирует — : inhr_t(g, vim, ewm, ew2m)
479 Пустое тело функции.
```

<a id="sym-1662759"></a>

## boost::detail::mcr_howard1::get_critical_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 482 · function

```
void boost::detail::mcr_howard1::get_critical_cycle(typename inhr_t::critical_cycle_t & cc)
```

Возвращает результат cc.swap с аргументами m_cc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает cc.swap(m_cc)
```

<a id="sym-1662760"></a>

## boost::detail::mcr_howard1::store_critical_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 488 · function

```
void boost::detail::mcr_howard1::store_critical_edge(typename inhr_t::edge_t ed,typename inhr_t::critical_cycle_t & cc)
```

Передаёт управление cc.push_back с аргументами ed. Сам вызов записан как отдельная инструкция.

AST · строки 488–492

```
491 Вызывает cc.push_back(ed)
```

<a id="sym-1662761"></a>

## boost::detail::mcr_howard1::store_critical_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 494 · function

```
void boost::detail::mcr_howard1::store_critical_cycle(typename inhr_t::critical_cycle_t & cc)
```

Передаёт управление m_cc.swap с аргументами cc. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает m_cc.swap(cc)
```

<a id="sym-1662762"></a>

## boost::detail::optimum_cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 514 · function

```
FT::value_type boost::detail::optimum_cycle_ratio(const TG & g,TVIM vim,TEW1 ewm,TEW2 ew2m,EV * pcc)
```

AST · строки 514–539

```
517 Операция — typedef typename graph_traits< TG >::directed_category DirCat;
518 Вызывает BOOST_STATIC_ASSERT( (is_convertible< DirCat*, directed_tag* >::value == true))
520 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< TG >))
521 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< TG >))
522 Операция — typedef typename graph_traits< TG >::vertex_descriptor Vertex;
523 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< TVIM, Vertex >))
524 Операция — typedef typename graph_traits< TG >::edge_descriptor Edge;
525 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< TEW1, Edge >))
526 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< TEW2, Edge >))
528 Если (pcc == 0)
530   Возвращает detail::mcr_howard< FT, TG, TVIM, TEW1, TEW2 >( g, vim, ewm, ew2m) .ocr_howard()
535 Объявляет — detail::mcr_howard1< FT, TG, TVIM, TEW1, TEW2 > obj(g, vim, ewm, ew2m);
536 Объявляет — double ocr = obj.ocr_howard();
537 Вызывает obj.get_critical_cycle(*pcc)
538 Возвращает ocr
```

<a id="sym-1662763"></a>

## boost::maximum_cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 547 · function

```
FloatTraits::value_type boost::maximum_cycle_ratio(const Graph & g,VertexIndexMap vim,EdgeWeight1Map ew1m,EdgeWeight2Map ew2m,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0,FloatTraits=FloatTraits ())
```

AST · строки 547–556

```
552 Операция — typedef detail::float_wrapper< FloatTraits, detail::max_comparator_props< FloatTraits > > Traits;
555 Возвращает detail::optimum_cycle_ratio< Traits >(g, vim, ew1m, ew2m, pcc)
```

<a id="sym-1662764"></a>

## boost::maximum_cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 560 · function

```
double boost::maximum_cycle_ratio(const Graph & g,VertexIndexMap vim,EdgeWeight1Map ew1m,EdgeWeight2Map ew2m,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0)
```

AST · строки 560–565

```
564 Возвращает maximum_cycle_ratio(g, vim, ew1m, ew2m, pcc, mcr_float<>())
```

<a id="sym-1662765"></a>

## boost::minimum_cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 571 · function

```
FloatTraits::value_type boost::minimum_cycle_ratio(const Graph & g,VertexIndexMap vim,EdgeWeight1Map ew1m,EdgeWeight2Map ew2m,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0,FloatTraits=FloatTraits ())
```

AST · строки 571–580

```
576 Операция — typedef detail::float_wrapper< FloatTraits, detail::min_comparator_props< FloatTraits > > Traits;
579 Возвращает detail::optimum_cycle_ratio< Traits >(g, vim, ew1m, ew2m, pcc)
```

<a id="sym-1662766"></a>

## boost::minimum_cycle_ratio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 584 · function

```
double boost::minimum_cycle_ratio(const Graph & g,VertexIndexMap vim,EdgeWeight1Map ew1m,EdgeWeight2Map ew2m,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0)
```

AST · строки 584–589

```
588 Возвращает minimum_cycle_ratio(g, vim, ew1m, ew2m, pcc, mcr_float<>())
```

<a id="sym-1662767"></a>

## boost::maximum_cycle_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 595 · function

```
FloatTraits::value_type boost::maximum_cycle_mean(const Graph & g,VertexIndexMap vim,EdgeWeightMap ewm,EdgeIndexMap eim,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0,FloatTraits ft=FloatTraits ())
```

AST · строки 595–605

```
600 Операция — typedef typename remove_const< typename property_traits< EdgeWeightMap >::value_type >::type Weight;
602 Объявляет — typename std::vector< Weight > ed_w2(boost::num_edges(g), 1);
603 Возвращает maximum_cycle_ratio( g, vim, ewm, make_iterator_property_map(ed_w2.begin(), eim), pcc, ft)
```

<a id="sym-1662768"></a>

## boost::maximum_cycle_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 609 · function

```
double boost::maximum_cycle_mean(const Graph & g,VertexIndexMap vim,EdgeWeightMap ewm,EdgeIndexMap eim,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0)
```

AST · строки 609–614

```
613 Возвращает maximum_cycle_mean(g, vim, ewm, eim, pcc, mcr_float<>())
```

<a id="sym-1662769"></a>

## boost::minimum_cycle_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 620 · function

```
FloatTraits::value_type boost::minimum_cycle_mean(const Graph & g,VertexIndexMap vim,EdgeWeightMap ewm,EdgeIndexMap eim,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0,FloatTraits ft=FloatTraits ())
```

AST · строки 620–630

```
625 Операция — typedef typename remove_const< typename property_traits< EdgeWeightMap >::value_type >::type Weight;
627 Объявляет — typename std::vector< Weight > ed_w2(boost::num_edges(g), 1);
628 Возвращает minimum_cycle_ratio( g, vim, ewm, make_iterator_property_map(ed_w2.begin(), eim), pcc, ft)
```

<a id="sym-1662770"></a>

## boost::minimum_cycle_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/howard_cycle_ratio.hpp, строка 634 · function

```
double boost::minimum_cycle_mean(const Graph & g,VertexIndexMap vim,EdgeWeightMap ewm,EdgeIndexMap eim,std::vector<typename graph_traits<Graph>::edge_descriptor> * pcc=0)
```

AST · строки 634–639

```
638 Возвращает minimum_cycle_mean(g, vim, ewm, eim, pcc, mcr_float<>())
```

<a id="sym-1662771"></a>

## boost::incremental_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 56 · function

```
void boost::incremental_components(EdgeListGraph & g,DisjointSets & ds)
```

AST · строки 56–61

```
58 Объявляет — typename graph_traits< EdgeListGraph >::edge_iterator e, end;
59 Цикл — for (boost::tie(e, end) = edges(g); e != end; ++e)
60   Вызывает ds.union_set(source(*e, g), target(*e, g))
```

<a id="sym-1662772"></a>

## boost::compress_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 64 · function

```
void boost::compress_components(ParentIterator first,ParentIterator last)
```

AST · строки 64–69

```
66 Цикл — for (ParentIterator current = first; current != last; ++current)
67   Вызывает detail::find_representative_with_full_compression( first, current - first)
```

<a id="sym-1662773"></a>

## boost::component_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 73 · function

```
std::iterator_traits<ParentIterator>::difference_type boost::component_count(ParentIterator first,ParentIterator last)
```

AST · строки 73–80

```
75 Объявляет — std::ptrdiff_t count = 0;
76 Цикл — for (ParentIterator current = first; current != last; ++current)
77   Если (*current == current - first)
78     Операция — ++count
79 Возвращает count
```

<a id="sym-1662774"></a>

## boost::normalize_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 86 · function

```
void boost::normalize_components(ParentIterator first,ParentIterator last)
```

AST · строки 86–90

```
88 Цикл — for (ParentIterator current = first; current != last; ++current)
89   Вызывает detail::normalize_node(first, current - first)
```

<a id="sym-1662775"></a>

## boost::initialize_incremental_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 93 · function

```
void boost::initialize_incremental_components(VertexListGraph & G,DisjointSets & ds)
```

AST · строки 93–98

```
95 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator v, vend;
96 Цикл — for (boost::tie(v, vend) = vertices(G); v != vend; ++v)
97   Вызывает ds.make_set(*v)
```

<a id="sym-1662776"></a>

## boost::same_component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 101 · function

```
bool boost::same_component(Vertex u,Vertex v,DisjointSet & ds)
```

AST · строки 101–104

```
103 Возвращает ds.find_set(u) == ds.find_set(v)
```

<a id="sym-1662777"></a>

## boost::component_index::component_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 126 · function

```
boost::component_index::component_index(ParentIterator parent_start,ParentIterator parent_end,const ElementIndexMap & index_map)
```

AST · строки 126–135

```
128 Инициализирует — : m_num_elements(std::distance(parent_start, parent_end)) , m_components(make_shared< IndexContainer >()) , m_index_list(make_shared< IndexContainer >(m_num_elements))
133 Вызывает build_index_lists(parent_start, index_map)
```

<a id="sym-1662778"></a>

## boost::component_index::component_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 138 · function

```
boost::component_index::component_index(ParentIterator parent_start,ParentIterator parent_end)
```

AST · строки 138–146

```
139 Инициализирует — : m_num_elements(std::distance(parent_start, parent_end)) , m_components(make_shared< IndexContainer >()) , m_index_list(make_shared< IndexContainer >(m_num_elements))
144 Вызывает build_index_lists(parent_start, boost::identity_property_map())
```

<a id="sym-1662779"></a>

## boost::component_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 149 · function

```
std::size_t boost::component_index::size() const
```

AST · строки 149–149

```
149 Возвращает (m_components->size())
```

<a id="sym-1662780"></a>

## boost::component_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 152 · function

```
iterator boost::component_index::begin() const
```

AST · строки 152–152

```
152 Возвращает (iterator(0))
```

<a id="sym-1662781"></a>

## boost::component_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 155 · function

```
iterator boost::component_index::end() const
```

AST · строки 155–155

```
155 Возвращает (iterator(this->size()))
```

<a id="sym-1662782"></a>

## boost::component_index::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 159 · function

```
std::pair<component_iterator,component_iterator> boost::component_index::operator [](IndexType component_index) const
```

AST · строки 159–168

```
163 Объявляет — IndexType first_index = (*m_components)[component_index];
165 Возвращает (std::make_pair( component_iterator(m_index_list->begin(), first_index), component_iterator(m_num_elements)))
```

<a id="sym-1662783"></a>

## boost::component_index::build_index_lists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/incremental_components.hpp, строка 172 · function

```
void boost::component_index::build_index_lists(ParentIterator parent_start,const ElementIndexMap & index_map)
```

AST · строки 172–224

```
176 Операция — typedef typename std::iterator_traits< ParentIterator >::value_type Element;
178 Объявляет — typename IndexContainer::iterator index_list = m_index_list->begin();
181 Цикл — for (IndexType element_index = 0; element_index < m_num_elements; ++element_index)
185   Объявляет — Element parent_element = parent_start[element_index];
186   Объявляет — IndexType parent_index = get(index_map, parent_element);
188   Если (element_index != parent_index)
190     Записывает в index_list[element_index] значение parent_index
192   Иначе
194     Вызывает m_components->push_back(element_index)
197     Записывает в index_list[element_index] значение m_num_elements
202 Цикл — for (IndexType element_index = 0; element_index < m_num_elements; ++element_index)
206   Объявляет — Element parent_element = parent_start[element_index];
207   Объявляет — IndexType parent_index = get(index_map, parent_element);
209   Если (element_index != parent_index)
213     Цикл с условием — while (index_list[parent_index] != m_num_elements)
215       Записывает в parent_index значение index_list[parent_index]
219     Записывает в index_list[element_index] значение index_list[parent_index]
220     Записывает в index_list[parent_index] значение element_index
```

<a id="sym-1662784"></a>

## boost::detail::make_K_5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_kuratowski_subgraph.hpp, строка 28 · function

```
Graph boost::detail::make_K_5()
```

AST · строки 28–36

```
30 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end, inner_vi;
31 Объявляет — Graph K_5(5);
32 Цикл — for (boost::tie(vi, vi_end) = vertices(K_5); vi != vi_end; ++vi)
33   Цикл — for (inner_vi = next(vi); inner_vi != vi_end; ++inner_vi)
34     Вызывает add_edge(*vi, *inner_vi, K_5)
35 Возвращает K_5
```

<a id="sym-1662785"></a>

## boost::detail::make_K_3_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_kuratowski_subgraph.hpp, строка 38 · function

```
Graph boost::detail::make_K_3_3()
```

AST · строки 38–49

```
40 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end, bipartition_start, inner_vi;
42 Объявляет — Graph K_3_3(6);
43 Записывает в bipartition_start значение next(next(next(vertices(K_3_3).first)))
44 Цикл — for (boost::tie(vi, vi_end) = vertices(K_3_3); vi != bipartition_start; ++vi)
46   Цикл — for (inner_vi = bipartition_start; inner_vi != vi_end; ++inner_vi)
47     Вызывает add_edge(*vi, *inner_vi, K_3_3)
48 Возвращает K_3_3
```

<a id="sym-1662786"></a>

## boost::detail::contract_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_kuratowski_subgraph.hpp, строка 52 · function

```
void boost::detail::contract_edge(AdjacencyList & neighbors,Vertex u,Vertex v)
```

AST · строки 52–83

```
55 Вызывает neighbors[v].erase( std::remove(neighbors[v].begin(), neighbors[v].end(), u), neighbors[v].end())
60 Операция — typedef typename AdjacencyList::value_type::iterator adjacency_iterator_t;
63 Объявляет — adjacency_iterator_t u_neighbor_end = neighbors[u].end();
64 Цикл — for (adjacency_iterator_t u_neighbor_itr = neighbors[u].begin(); u_neighbor_itr != u_neighbor_end; ++u_neighbor_itr)
67   Объявляет — Vertex u_neighbor(*u_neighbor_itr);
68   Вызывает std::replace(neighbors[u_neighbor].begin(), neighbors[u_neighbor].end(), u, v)
73 Вызывает neighbors[u].erase( std::remove(neighbors[u].begin(), neighbors[u].end(), v), neighbors[u].end())
78 Вызывает std::copy(neighbors[u].begin(), neighbors[u].end(), std::back_inserter(neighbors[v]))
82 Вызывает neighbors[u].clear()
```

<a id="sym-1662787"></a>

## boost::is_kuratowski_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_kuratowski_subgraph.hpp, строка 94 · function

```
bool boost::is_kuratowski_subgraph(const Graph & g,ForwardIterator begin,ForwardIterator end,VertexIndexMap vm)
```

AST · строки 94–284

```
98 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
99 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
100 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
101 Операция — typedef typename graph_traits< Graph >::edges_size_type e_size_t;
102 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
103 Операция — typedef typename std::vector< vertex_t > v_list_t;
104 Операция — typedef typename v_list_t::iterator v_list_iterator_t;
105 Операция — typedef iterator_property_map< typename std::vector< v_list_t >::iterator, VertexIndexMap > vertex_to_v_list_map_t;
109 Операция — typedef adjacency_list< vecS, vecS, undirectedS > small_graph_t;
111 Объявляет — detail::target_graph_t target_graph = detail::tg_k_3_3;
114 Объявляет — static small_graph_t K_5(detail::make_K_5< small_graph_t >());
116 Объявляет — static small_graph_t K_3_3(detail::make_K_3_3< small_graph_t >());
118 Объявляет — v_size_t n_vertices(num_vertices(g));
119 Объявляет — v_size_t max_num_edges(3 * n_vertices - 5);
121 Объявляет — std::vector< v_list_t > neighbors_vector(n_vertices);
122 Объявляет — vertex_to_v_list_map_t neighbors(neighbors_vector.begin(), vm);
124 Объявляет — e_size_t count = 0;
125 Цикл — for (ForwardIterator itr = begin; itr != end; ++itr)
128   Если (count++ > max_num_edges)
129     Возвращает false
131   Объявляет — edge_t e(*itr);
132   Объявляет — vertex_t u(source(e, g));
133   Объявляет — vertex_t v(target(e, g));
135   Вызывает neighbors[u].push_back(v)
136   Вызывает neighbors[v].push_back(u)
139 Цикл — for (v_size_t max_size = 2; max_size < 5; ++max_size)
142   Объявляет — vertex_iterator_t vi, vi_end;
143   Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
145     Объявляет — vertex_t v(*vi);
149     Если (max_size == 4 && neighbors[v].size() == 3)
151       Если (neighbors[neighbors[v][0]].size() + neighbors[neighbors[v][1]].size() + neighbors[neighbors[v][2]].size() < 11 // so, it has two degree-3 neighbors )
156         Переходит к следующей итерации — continue;
159     Цикл с условием — while (neighbors[v].size() > 0 && neighbors[v].size() < max_size)
167       Объявляет — bool neighbor_sets_intersect = false;
169       Объявляет — vertex_t min_u = graph_traits< Graph >::null_vertex();
170       Объявляет — vertex_t u;
171       Объявляет — v_list_iterator_t v_neighbor_end = neighbors[v].end();
172       Цикл — for (v_list_iterator_t v_neighbor_itr = neighbors[v].begin(); v_neighbor_itr != v_neighbor_end; ++v_neighbor_itr)
175         Записывает в neighbor_sets_intersect значение false
176         Записывает в u значение *v_neighbor_itr
177         Объявляет — v_list_iterator_t u_neighbor_end = neighbors[u].end();
178         Цикл — for (v_list_iterator_t u_neighbor_itr = neighbors[u].begin(); u_neighbor_itr != u_neighbor_end && !neighbor_sets_intersect; ++u_neighbor_itr)
184           Цикл — for (v_list_iterator_t inner_v_neighbor_itr = neighbors[v].begin(); inner_v_neighbor_itr != v_neighbor_end; ++inner_v_neighbor_itr)
189             Если (*u_neighbor_itr == *inner_v_neighbor_itr)
191               Записывает в neighbor_sets_intersect значение true
192               Выходит из ближайшего цикла или switch — break;
196         Если (!neighbor_sets_intersect && (min_u == graph_traits< Graph >::null_vertex() || neighbors[u].size() < neighbors[min_u].size()))
200           Записывает в min_u значение u
204       Если (min_u == graph_traits< Graph >::null_vertex())
208         Выходит из ближайшего цикла или switch — break;
209       Иначе
210         Записывает в u значение min_u
212       Вызывает detail::contract_edge(neighbors, u, v)
218   Если (max_size == 3)
221     Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
222       Если (neighbors[*vi].size() == 4)
224         Записывает в target_graph значение detail::tg_k_5
225         Выходит из ближайшего цикла или switch — break;
228     Если (target_graph == detail::tg_k_3_3)
229       Выходит из ближайшего цикла или switch — break;
236 Объявляет — v_list_t main_vertices;
237 Объявляет — vertex_iterator_t vi, vi_end;
239 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
241   Если (!neighbors[*vi].empty())
242     Вызывает main_vertices.push_back(*vi)
247 Объявляет — small_graph_t contracted_graph(main_vertices.size());
248 Объявляет — std::map< vertex_t, typename graph_traits< small_graph_t >::vertex_descriptor > contracted_vertex_map;
252 Объявляет — typename v_list_t::iterator itr, itr_end;
253 Записывает в itr_end значение main_vertices.end()
254 Объявляет — typename graph_traits< small_graph_t >::vertex_iterator si = vertices(contracted_graph).first;
257 Цикл — for (itr = main_vertices.begin(); itr != itr_end; ++itr, ++si)
259   Записывает в contracted_vertex_map[*itr] значение *si
262 Объявляет — typename v_list_t::iterator jtr, jtr_end;
263 Цикл — for (itr = main_vertices.begin(); itr != itr_end; ++itr)
265   Записывает в jtr_end значение neighbors[*itr].end()
266   Цикл — for (jtr = neighbors[*itr].begin(); jtr != jtr_end; ++jtr)
268     Если (get(vm, *itr) < get(vm, *jtr))
270       Вызывает add_edge(contracted_vertex_map[*itr], contracted_vertex_map[*jtr], contracted_graph)
276 Если (target_graph == detail::tg_k_5)
278   Возвращает boost::isomorphism(K_5, contracted_graph)
280 Иначе
282   Возвращает boost::isomorphism(K_3_3, contracted_graph)
```

<a id="sym-1662788"></a>

## boost::is_kuratowski_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_kuratowski_subgraph.hpp, строка 287 · function

```
bool boost::is_kuratowski_subgraph(const Graph & g,ForwardIterator begin,ForwardIterator end)
```

AST · строки 287–291

```
290 Возвращает is_kuratowski_subgraph(g, begin, end, get(vertex_index, g))
```

<a id="sym-1662789"></a>

## boost::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_straight_line_drawing.hpp, строка 33 · function

```
Geometry boost::make(typename graph_traits<Graph>::edge_descriptor e,Graph const & g,GridPositionMap const & drawing)
```

AST · строки 33–42

```
37 Объявляет — auto e_source(source(e, g));
38 Объявляет — auto e_target(target(e, g));
39 Операция — using Float = typename geometry::coordinate_type<Geometry>::type;
40 Возвращает {{numeric_cast<Float>(drawing[e_source].x), numeric_cast<Float>(drawing[e_source].y)}, {numeric_cast<Float>(drawing[e_target].x), numeric_cast<Float>(drawing[e_target].y)}}
```

<a id="sym-1662790"></a>

## boost::crosses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_straight_line_drawing.hpp, строка 46 · function

```
bool boost::crosses(typename graph_traits<Graph>::edge_descriptor e,typename graph_traits<Graph>::edge_descriptor f,Graph const & g,GridPositionMap const & drawing)
```

AST · строки 46–57

```
51 Объявляет — using geometry::crosses;
52 Объявляет — using geometry::model::linestring;
53 Объявляет — using geometry::model::d2::point_xy;
54 Операция — using linestring2d = geometry::model::linestring<geometry::model::d2::point_xy<double>>;
55 Возвращает crosses(make<linestring2d>(e, g, drawing), make<linestring2d>(f, g, drawing))
```

<a id="sym-1662791"></a>

## boost::is_straight_line_drawing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_straight_line_drawing.hpp, строка 60 · function

```
bool boost::is_straight_line_drawing(const Graph & g,GridPositionMap drawing,VertexIndexMap)
```

AST · строки 60–151

```
64 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
65 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
66 Операция — typedef typename graph_traits< Graph >::edge_iterator edge_iterator_t;
68 Операция — typedef std::size_t x_coord_t;
69 Операция — typedef std::size_t y_coord_t;
70 Операция — typedef boost::tuple< edge_t, x_coord_t, y_coord_t > edge_event_t;
71 Операция — typedef typename std::vector< edge_event_t > edge_event_queue_t;
73 Операция — typedef tuple< y_coord_t, y_coord_t, x_coord_t, x_coord_t > active_map_key_t;
75 Операция — typedef edge_t active_map_value_t;
76 Операция — typedef std::map< active_map_key_t, active_map_value_t > active_map_t;
77 Операция — typedef typename active_map_t::iterator active_map_iterator_t;
79 Объявляет — edge_event_queue_t edge_event_queue;
80 Объявляет — active_map_t active_edges;
82 Объявляет — edge_iterator_t ei, ei_end;
83 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
85   Объявляет — edge_t e(*ei);
86   Объявляет — vertex_t s(source(e, g));
87   Объявляет — vertex_t t(target(e, g));
88   Вызывает edge_event_queue.push_back( make_tuple(e, static_cast< std::size_t >(drawing[s].x), static_cast< std::size_t >(drawing[s].y)))
91   Вызывает edge_event_queue.push_back( make_tuple(e, static_cast< std::size_t >(drawing[t].x), static_cast< std::size_t >(drawing[t].y)))
98 Вызывает bucket_sort(edge_event_queue.begin(), edge_event_queue.end(), property_map_tuple_adaptor< edge_event_t, 2 >())
101 Вызывает bucket_sort(edge_event_queue.begin(), edge_event_queue.end(), property_map_tuple_adaptor< edge_event_t, 1 >())
104 Операция — typedef typename edge_event_queue_t::iterator event_queue_iterator_t;
105 Объявляет — event_queue_iterator_t itr_end = edge_event_queue.end();
106 Цикл — for (event_queue_iterator_t itr = edge_event_queue.begin(); itr != itr_end; ++itr)
109   Объявляет — edge_t e(get< 0 >(*itr));
110   Объявляет — vertex_t source_v(source(e, g));
111   Объявляет — vertex_t target_v(target(e, g));
112   Если (drawing[source_v].y > drawing[target_v].y)
113     Вызывает std::swap(source_v, target_v)
115   Объявляет — active_map_key_t key(get(drawing, source_v).y, get(drawing, target_v).y, get(drawing, source_v).x, get(drawing, target_v).x);
118   Объявляет — active_map_iterator_t a_itr = active_edges.find(key);
119   Если (a_itr == active_edges.end())
121     Записывает в active_edges[key] значение e
123   Иначе
125     Объявляет — active_map_iterator_t before, after;
126     Если (a_itr == active_edges.begin())
127       Записывает в before значение active_edges.end()
128     Иначе
129       Записывает в before значение prior(a_itr)
130     Записывает в after значение boost::next(a_itr)
132     Если (before != active_edges.end())
134       Объявляет — edge_t f = before->second;
135       Если (crosses(e, f, g, drawing))
136         Возвращает false
139     Если (after != active_edges.end())
141       Объявляет — edge_t f = after->second;
142       Если (crosses(e, f, g, drawing))
143         Возвращает false
146     Вызывает active_edges.erase(a_itr)
150 Возвращает true
```

<a id="sym-1662792"></a>

## boost::is_straight_line_drawing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/is_straight_line_drawing.hpp, строка 154 · function

```
bool boost::is_straight_line_drawing(const Graph & g,GridPositionMap drawing)
```

AST · строки 154–157

```
156 Возвращает is_straight_line_drawing(g, drawing, get(vertex_index, g))
```

<a id="sym-1662793"></a>

## boost::detail::isomorphism_algo::compare_multiplicity::compare_multiplicity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 84 · function

```
boost::detail::isomorphism_algo::compare_multiplicity::compare_multiplicity(Invariant1 invariant1,const InvariantCountMap & multiplicity)
```

AST · строки 84–87

```
85 Инициализирует — : invariant1(invariant1), multiplicity(&multiplicity)
86 Пустое тело функции.
```

<a id="sym-1662794"></a>

## boost::detail::isomorphism_algo::compare_multiplicity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 88 · function

```
bool boost::detail::isomorphism_algo::compare_multiplicity::operator ()(const vertex1_t & x,const vertex1_t & y) const
```

AST · строки 88–95

```
90 Объявляет — auto x_multiplicity_iter = multiplicity->find(invariant1(x));
91 Вызывает assert(x_multiplicity_iter != multiplicity->end())
92 Объявляет — auto y_multiplicity_iter = multiplicity->find(invariant1(y));
93 Вызывает assert(y_multiplicity_iter != multiplicity->end())
94 Возвращает *x_multiplicity_iter < *y_multiplicity_iter
```

<a id="sym-1662795"></a>

## boost::detail::isomorphism_algo::record_dfs_order::record_dfs_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 102 · function

```
boost::detail::isomorphism_algo::record_dfs_order::record_dfs_order(std::vector<vertex1_t> & v,std::vector<edge1_t> & e)
```

AST · строки 102–106

```
104 Инициализирует — : vertices(v), edges(e)
105 Пустое тело функции.
```

<a id="sym-1662796"></a>

## boost::detail::isomorphism_algo::record_dfs_order::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 108 · function

```
void boost::detail::isomorphism_algo::record_dfs_order::discover_vertex(vertex1_t v,const Graph1 &) const
```

Передаёт управление vertices.push_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает vertices.push_back(v)
```

<a id="sym-1662797"></a>

## boost::detail::isomorphism_algo::record_dfs_order::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 112 · function

```
void boost::detail::isomorphism_algo::record_dfs_order::examine_edge(edge1_t e,const Graph1 &) const
```

Передаёт управление edges.push_back с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает edges.push_back(e)
```

<a id="sym-1662798"></a>

## boost::detail::isomorphism_algo::edge_cmp::edge_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 122 · function

```
boost::detail::isomorphism_algo::edge_cmp::edge_cmp(const Graph1 & G1,DFSNumMap dfs_num)
```

AST · строки 122–125

```
123 Инициализирует — : G1(G1), dfs_num(dfs_num)
124 Пустое тело функции.
```

<a id="sym-1662799"></a>

## boost::detail::isomorphism_algo::edge_cmp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 126 · function

```
bool boost::detail::isomorphism_algo::edge_cmp::operator ()(const edge1_t & e1,const edge1_t & e2) const
```

AST · строки 126–136

```
128 Объявляет — using namespace std;
129 Объявляет — int u1 = dfs_num[source(e1, G1)], v1 = dfs_num[target(e1, G1)];
130 Объявляет — int u2 = dfs_num[source(e2, G1)], v2 = dfs_num[target(e2, G1)];
131 Объявляет — int m1 = (max)(u1, v1);
132 Объявляет — int m2 = (max)(u2, v2);
134 Возвращает std::make_pair(m1, std::make_pair(u1, v1)) < std::make_pair(m2, std::make_pair(u2, v2))
```

<a id="sym-1662800"></a>

## boost::detail::isomorphism_algo::isomorphism_algo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 142 · function

```
boost::detail::isomorphism_algo::isomorphism_algo(const Graph1 & G1,const Graph2 & G2,IsoMapping f,Invariant1 invariant1,Invariant2 invariant2,std::size_t,IndexMap1 index_map1,IndexMap2 index_map2)
```

AST с фрагментами · строки 142–162

```
146 Инициализирует — : G1(G1) , G2(G2) , f(f) , invariant1(invariant1) , invariant2(invariant2) , index_map1(index_map1) , index_map2(index_map2)
154 Вызывает in_S_vec.resize(num_vertices(G1))
155 Записывает в in_S значение make_safe_iterator_property_map( in_S_vec.begin(), in_S_vec.size(), index_map2 #ifdef BOOST_NO_STD_ITERATOR_TRAITS , in_S_vec.front() #endif /* BOOST_NO_STD_ITERATOR_TRAITS */ )
```

<a id="sym-1662801"></a>

## boost::detail::isomorphism_algo::multiplicities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 166 · function

```
InvariantCountMap boost::detail::isomorphism_algo::multiplicities(ForwardIterator first,const ForwardIterator last)
```

AST · строки 166–193

```
168 Операция — typedef typename InvariantCountMap::iterator invar_map_iter;
170 Вызывает assert(std::is_sorted(first, last))
171 Объявляет — InvariantCountMap invar_multiplicity;
173 Если (first == last)
174   Возвращает invar_multiplicity
176 Объявляет — invariant_t invar = *first;
177 Объявляет — invar_map_iter inserted = invar_multiplicity.emplace(invar, 1).first;
178 Операция — ++first
179 Цикл — for(; first != last; ++first)
181   Если (*first == invar)
183     Обновляет inserted->second операцией += с 1
185   Иначе
187     Записывает в invar значение *first
188     Записывает в inserted значение invar_multiplicity.emplace(invar, 1).first
192 Возвращает invar_multiplicity
```

<a id="sym-1662802"></a>

## boost::detail::isomorphism_algo::test_isomorphism

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 195 · function

```
bool boost::detail::isomorphism_algo::test_isomorphism()
```

AST с фрагментами · строки 195–259

```
198 Записывает в BGL_FORALL_VERTICES_T(v, G1, Graph1) f[v] значение graph_traits< Graph2 >::null_vertex()
202 Объявляет — std::vector< invariant_t > invar1_array;
203 Вызывает invar1_array.reserve(num_vertices(G1))
204 Вызывает BGL_FORALL_VERTICES_T(v, G1, Graph1)
205 Вызывает invar1_array.push_back(invariant1(v))
206 Вызывает sort(invar1_array)
208 Объявляет — std::vector< invariant_t > invar2_array;
209 Вызывает invar2_array.reserve(num_vertices(G2))
210 Вызывает BGL_FORALL_VERTICES_T(v, G2, Graph2)
211 Вызывает invar2_array.push_back(invariant2(v))
212 Вызывает sort(invar2_array)
213 Если (!equal(invar1_array, invar2_array))
214   Возвращает false
217 Объявляет — std::vector< vertex1_t > V_mult;
218 Вызывает BGL_FORALL_VERTICES_T(v, G1, Graph1) V_mult.push_back(v)
220 Вызывает sort(V_mult, compare_multiplicity(invariant1, multiplicities(invar1_array.begin(), invar1_array.end())))
222 Объявляет — std::vector< default_color_type > color_vec(num_vertices(G1));
223 Объявляет — safe_iterator_property_map< std::vector< default_color_type >::iterator, IndexMap1 #ifdef BOOST_NO_STD_ITERATOR_TRAITS , default_color_type, default_color_type& #endif /* BOOST_NO_STD_ITERATOR_TRAITS */ > color_map(color_vec.begin(), color_vec.size(), index_map1);
231 Объявляет — record_dfs_order dfs_visitor(dfs_vertices, ordered_edges);
232 Операция — typedef color_traits< default_color_type > Color;
233 Цикл — for (vertex_iter u = V_mult.begin(); u != V_mult.end(); ++u)
235   Если (color_map[*u] == Color::white())
237     Вызывает dfs_visitor.start_vertex(*u, G1)
238     Вызывает depth_first_visit(G1, *u, dfs_visitor, color_map)
242 Вызывает dfs_num_vec.resize(num_vertices(G1))
243 Записывает в dfs_num значение make_safe_iterator_property_map( dfs_num_vec.begin(), dfs_num_vec.size(), index_map1 #ifdef BOOST_NO_STD_ITERATOR_TRAITS , dfs_num_vec.front() #endif /* BOOST_NO_STD_ITERATOR_TRAITS */ )
250 Объявляет — size_type n = 0;
251 Цикл — for (vertex_iter v = dfs_vertices.begin(); v != dfs_vertices.end(); ++v)
253   Записывает в dfs_num[*v] значение n++
255 Вызывает sort(ordered_edges, edge_cmp(G1, dfs_num))
257 Объявляет — int dfs_num_k = -1;
258 Возвращает this->match(ordered_edges.begin(), dfs_num_k)
```

<a id="sym-1662803"></a>

## boost::detail::isomorphism_algo::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 280 · function

```
bool boost::detail::isomorphism_algo::match(edge_iter iter,int dfs_num_k)
```

AST с фрагментами · строки 280–447

```
282 Объявляет — std::vector< match_continuation > k;
283 Операция — typedef typename graph_traits< Graph2 >::vertex_iterator vertex_iterator;
285 Объявляет — std::pair< vertex_iterator, vertex_iterator > G2_verts( vertices(G2));
287 Операция — typedef typename graph_traits< Graph2 >::adjacency_iterator adjacency_iterator;
289 Объявляет — std::pair< adjacency_iterator, adjacency_iterator > fi_adj;
290 Объявляет — vertex1_t i, j;
292 Операция — recur: if (iter != ordered_edges.end()) { i = source(*iter, G1); j = target(*iter, G1); if (dfs_num[i] > dfs_num_k) { G2_verts = vertices(G2); while (G2_verts.first != G2_verts.second) { { vertex2_t u = *G2_verts.first; vertex1_t kp1 = dfs_vertices[dfs_num_k + 1]; if (invariant1(kp1) == invariant2(u) && in_S[u] == false) { { f[kp1] = u; in_S[u] = true; num_edges_on_k = 0; match_continuation new_k; new_k.position = match_continuation:: pos_G2_vertex_loop; new_k.G2_verts = G2_verts; new_k.iter = iter; new_k.dfs_num_k = dfs_num_k; k.push_back(new_k); ++dfs_num_k; goto recur; } } } G2_loop_k: ++G2_verts.first; } } else if (dfs_num[j] > dfs_num_k) { { vertex1_t vk = dfs_vertices[dfs_num_k]; num_edges_on_k -= count_if(adjacent_vertices(f[vk], G2), make_indirect_pmap(in_S)); for (int jj = 0; jj < dfs_num_k; ++jj) { vertex1_t j = dfs_vertices[jj]; num_edges_on_k -= count(adjacent_vertices(f[j], G2), f[vk]); } } if (num_edges_on_k != 0) goto return_point_false; fi_adj = adjacent_vertices(f[i], G2); while (fi_adj.first != fi_adj.second) { { vertex2_t v = *fi_adj.first; if (invariant2(v) == invariant1(j) && in_S[v] == false) { f[j] = v; in_S[v] = true; num_edges_on_k = 1; BOOST_USING_STD_MAX(); int next_k = max BOOST_PREVENT_MACRO_SUBSTITUTION( dfs_num_k, max BOOST_PREVENT_MACRO_SUBSTITUTION( dfs_num[i], dfs_num[j])); match_continuation new_k; new_k.position = match_continuation::pos_fi_adj_loop; new_k.fi_adj = fi_adj; new_k.iter = iter; new_k.dfs_num_k = dfs_num_k; ++iter; dfs_num_k = next_k; k.push_back(new_k); goto recur; } } fi_adj_loop_k: ++fi_adj.first; } } else { if (container_contains(adjacent_vertices(f[i], G2), f[j])) { ++num_edges_on_k; match_continuation new_k; new_k.position = match_continuation::pos_dfs_num; k.push_back(new_k); ++iter; goto recur; } } } else goto return_point_true;
394 Переходит к метке — goto return_point_false;
397 Операция — return_point_true: // At this point, there may still be null vertices in the // mapping for disconnected vertices map_disconnected_vertices();
401 Возвращает true
403 Операция — return_point_false: if (k.empty()) return false;
406 Объявляет — const match_continuation& this_k = k.back();
407 Выбор ветви — switch (this_k.position)
409   Ветка match_continuation::pos_G2_vertex_loop
411     Записывает в G2_verts значение this_k.G2_verts
412     Записывает в iter значение this_k.iter
413     Записывает в dfs_num_k значение this_k.dfs_num_k
414     Вызывает k.pop_back()
415     Записывает в in_S[*G2_verts.first] значение false
416     Записывает в i значение source(*iter, G1)
417     Записывает в j значение target(*iter, G1)
418     Переходит к метке — goto G2_loop_k;
420   Ветка match_continuation::pos_fi_adj_loop
422     Записывает в fi_adj значение this_k.fi_adj
423     Записывает в iter значение this_k.iter
424     Записывает в dfs_num_k значение this_k.dfs_num_k
425     Вызывает k.pop_back()
426     Записывает в in_S[*fi_adj.first] значение false
427     Записывает в i значение source(*iter, G1)
428     Записывает в j значение target(*iter, G1)
429     Переходит к метке — goto fi_adj_loop_k;
431   Ветка match_continuation::pos_dfs_num
433     Вызывает k.pop_back()
434     Переходит к метке — goto return_point_false;
436   Ветка default
438     Вызывает BOOST_ASSERT(!"Bad position")
439     Ветка препроцессора — #ifdef UNDER_CE
440       Вызывает exit(-1)
441       Ветка препроцессора — #else
442         Вызывает abort()
```

<a id="sym-1662804"></a>

## boost::detail::isomorphism_algo::map_disconnected_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 449 · function

```
void boost::detail::isomorphism_algo::map_disconnected_vertices()
```

AST · строки 449–483

```
451 Объявляет — std::vector< vertex1_t > unmatched_g1_vertices;
452 Вложенное определение — BGL_FORALL_VERTICES_T(v, G1, Graph1)
459 Если (!unmatched_g1_vertices.empty())
461   Операция — typedef unordered_multimap< invariant_t, vertex2_t > g2_invariant_vertex_multimap;
462   Операция — typedef typename g2_invariant_vertex_multimap::iterator multimap_iter;
463   Объявляет — g2_invariant_vertex_multimap unmatched_invariants;
464   Вложенное определение — BGL_FORALL_VERTICES_T(v, G2, Graph2)
472   Операция — typedef typename std::vector< vertex1_t >::iterator v1_iter;
473   Объявляет — const v1_iter end = unmatched_g1_vertices.end();
474   Цикл — for(v1_iter iter = unmatched_g1_vertices.begin(); iter != end; ++iter)
476     Объявляет — invariant_t unmatched_g1_vertex_invariant = invariant1(*iter);
477     Объявляет — multimap_iter matching_invariant = unmatched_invariants.find(unmatched_g1_vertex_invariant);
478     Вызывает BOOST_ASSERT(matching_invariant != unmatched_invariants.end())
479     Записывает в f[*iter] значение matching_invariant->second
480     Вызывает unmatched_invariants.erase(matching_invariant)
```

<a id="sym-1662805"></a>

## boost::detail::compute_in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 487 · function

```
void boost::detail::compute_in_degree(const Graph & g,InDegreeMap in_degree_map)
```

AST с фрагментами · строки 487–495

```
489 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
490 Вызывает put(in_degree_map, v, 0)
492 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
493 Вызывает BGL_FORALL_ADJ_T(u, v, g, Graph)
494 Вызывает put(in_degree_map, v, get(in_degree_map, v) + 1)
```

<a id="sym-1662806"></a>

## boost::degree_vertex_invariant::degree_vertex_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 508 · function

```
boost::degree_vertex_invariant::degree_vertex_invariant(const InDegreeMap & in_degree_map,const Graph & g)
```

AST · строки 508–521

```
509 Инициализирует — : m_in_degree_map(in_degree_map) , m_max_vertex_in_degree(0) , m_max_vertex_out_degree(0) , m_g(g)
514 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1662807"></a>

## boost::degree_vertex_invariant::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 523 · function

```
size_type boost::degree_vertex_invariant::operator ()(vertex_t v) const
```

AST · строки 523–527

```
525 Возвращает (m_max_vertex_in_degree + 1) * out_degree(v, m_g) + get(m_in_degree_map, v)
```

<a id="sym-1662808"></a>

## boost::degree_vertex_invariant::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 529 · function

```
size_type max boost::degree_vertex_invariant::BOOST_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 529–532

```
531 Возвращает (m_max_vertex_in_degree + 1) * (m_max_vertex_out_degree + 1)
```

<a id="sym-1662809"></a>

## boost::count_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 542 · function

```
size_t boost::count_vertices(const Graph & g)
```

AST · строки 542–551

```
544 Объявляет — size_t n = 0;
545 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
550 Возвращает n
```

<a id="sym-1662810"></a>

## boost::isomorphism

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 556 · function

```
bool boost::isomorphism(const Graph1 & G1,const Graph2 & G2,IsoMapping f,Invariant1 invariant1,Invariant2 invariant2,std::size_t,IndexMap1 index_map1,IndexMap2 index_map2)
```

AST · строки 556–606

```
562 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph1 >))
563 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph1 >))
564 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph2 >))
567 Операция — typedef typename graph_traits< Graph1 >::vertex_descriptor vertex1_t;
568 Операция — typedef typename graph_traits< Graph2 >::vertex_descriptor vertex2_t;
569 Операция — typedef typename graph_traits< Graph1 >::vertices_size_type size_type;
571 Операция — typedef typename Invariant1::result_type invariant1_t;
572 Операция — typedef typename Invariant2::result_type invariant2_t;
574 Вызывает BOOST_STATIC_ASSERT(is_same<invariant1_t, invariant2_t>::value)
577 Вызывает BOOST_CONCEPT_ASSERT( (AdaptableUnaryFunctionConcept< Invariant1, invariant1_t, vertex1_t >))
579 Вызывает BOOST_CONCEPT_ASSERT( (AdaptableUnaryFunctionConcept< Invariant2, invariant2_t, vertex2_t >))
583 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< IsoMapping, vertex1_t >))
585 Операция — typedef typename property_traits< IsoMapping >::value_type IsoMappingValue;
586 Вызывает BOOST_STATIC_ASSERT((is_convertible< IsoMappingValue, vertex2_t >::value))
588 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< IndexMap1, vertex1_t >))
589 Операция — typedef typename property_traits< IndexMap1 >::value_type IndexMap1Value;
590 Вызывает BOOST_STATIC_ASSERT((is_convertible< IndexMap1Value, size_type >::value))
592 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< IndexMap2, vertex2_t >))
593 Операция — typedef typename property_traits< IndexMap2 >::value_type IndexMap2Value;
594 Вызывает BOOST_STATIC_ASSERT((is_convertible< IndexMap2Value, size_type >::value))
596 Если (count_vertices(G1) != count_vertices(G2))
597   Возвращает false
598 Если (count_vertices(G1) == 0 && count_vertices(G2) == 0)
599   Возвращает true
601 Объявляет — detail::isomorphism_algo< Graph1, Graph2, IsoMapping, Invariant1, Invariant2, IndexMap1, IndexMap2 > algo(G1, G2, f, invariant1, invariant2, 0, index_map1, index_map2);
605 Возвращает algo.test_isomorphism()
```

<a id="sym-1662811"></a>

## boost::detail::isomorphism_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 614 · function

```
bool boost::detail::isomorphism_impl(const Graph1 & G1,const Graph2 & G2,IsoMapping f,IndexMap1 index_map1,IndexMap2 index_map2,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 614–652

```
618 Объявляет — std::vector< std::size_t > in_degree1_vec(num_vertices(G1));
619 Операция — typedef safe_iterator_property_map< std::vector< std::size_t >::iterator, IndexMap1 #ifdef BOOST_NO_STD_ITERATOR_TRAITS , std::size_t, std::size_t& #endif /* BOOST_NO_STD_ITERATOR_TRAITS */ > InDeg1;
627 Объявляет — InDeg1 in_degree1( in_degree1_vec.begin(), in_degree1_vec.size(), index_map1);
629 Вызывает compute_in_degree(G1, in_degree1)
631 Объявляет — std::vector< std::size_t > in_degree2_vec(num_vertices(G2));
632 Операция — typedef safe_iterator_property_map< std::vector< std::size_t >::iterator, IndexMap2 #ifdef BOOST_NO_STD_ITERATOR_TRAITS , std::size_t, std::size_t& #endif /* BOOST_NO_STD_ITERATOR_TRAITS */ > InDeg2;
640 Объявляет — InDeg2 in_degree2( in_degree2_vec.begin(), in_degree2_vec.size(), index_map2);
642 Вызывает compute_in_degree(G2, in_degree2)
644 Объявляет — degree_vertex_invariant< InDeg1, Graph1 > invariant1(in_degree1, G1);
645 Объявляет — degree_vertex_invariant< InDeg2, Graph2 > invariant2(in_degree2, G2);
647 Возвращает isomorphism(G1, G2, f, choose_param(get_param(params, vertex_invariant1_t()), invariant1), choose_param(get_param(params, vertex_invariant2_t()), invariant2), 0, index_map1, index_map2)
```

<a id="sym-1662812"></a>

## boost::detail::make_degree_invariant::make_degree_invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 658 · function

```
boost::detail::make_degree_invariant::make_degree_invariant(const G & g,const Index & index)
```

AST · строки 658–661

```
659 Инициализирует — : g(g), index(index)
660 Пустое тело функции.
```

<a id="sym-1662813"></a>

## boost::detail::make_degree_invariant::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 667 · function

```
result_type boost::detail::make_degree_invariant::operator ()() const
```

AST · строки 667–673

```
669 Объявляет — prop_map_type pm = make_shared_array_property_map( num_vertices(g), degree_size_type(), index);
671 Вызывает compute_in_degree(g, pm)
672 Возвращает result_type(pm, g)
```

<a id="sym-1662814"></a>

## boost::graph::detail::isomorphism_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 687 · function

```
bool boost::graph::detail::isomorphism_impl::operator ()(const Graph1 & g1,const Graph2 & g2,const ArgPack & arg_pack) const
```

AST · строки 687–731

```
690 Объявляет — using namespace boost::graph::keywords;
691 Операция — typedef typename boost::detail::override_const_property_result< ArgPack, tag::vertex_index1_map, boost::vertex_index_t, Graph1 >::type index1_map_type;
694 Операция — typedef typename boost::detail::override_const_property_result< ArgPack, tag::vertex_index2_map, boost::vertex_index_t, Graph2 >::type index2_map_type;
697 Объявляет — index1_map_type index1_map = boost::detail::override_const_property( arg_pack, _vertex_index1_map, g1, boost::vertex_index);
700 Объявляет — index2_map_type index2_map = boost::detail::override_const_property( arg_pack, _vertex_index2_map, g2, boost::vertex_index);
703 Операция — typedef typename graph_traits< Graph2 >::vertex_descriptor vertex2_t;
705 Объявляет — typename std::vector< vertex2_t >::size_type n = (typename std::vector< vertex2_t >::size_type) num_vertices(g1);
708 Объявляет — std::vector< vertex2_t > f(n);
709 Объявляет — typename boost::parameter::lazy_binding< ArgPack, tag::vertex_invariant1, boost::detail::make_degree_invariant< Graph1, index1_map_type > >::type invariant1 = arg_pack[_vertex_invariant1 || boost::detail::make_degree_invariant< Graph1, index1_map_type >(g1, index1_map)];
716 Объявляет — typename boost::parameter::lazy_binding< ArgPack, tag::vertex_invariant2, boost::detail::make_degree_invariant< Graph2, index2_map_type > >::type invariant2 = arg_pack[_vertex_invariant2 || boost::detail::make_degree_invariant< Graph2, index2_map_type >(g2, index2_map)];
723 Возвращает boost::isomorphism(g1, g2, choose_param( arg_pack[_isomorphism_map | boost::param_not_found()], make_shared_array_property_map( num_vertices(g1), vertex2_t(), index1_map)), invariant1, invariant2, 0, index1_map, index2_map)
```

<a id="sym-1662815"></a>

## boost::verify_isomorphism

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/isomorphism.hpp, строка 746 · function

```
BOOST_GRAPH_MAKE_OLD_STYLE_PARAMETER_FUNCTION (isomorphism,2)bool boost::verify_isomorphism(const Graph1 & g1,const Graph2 & g2,IsoMap iso_map)
```

AST · строки 746–772

```
749 Ветка препроцессора — #if 0
751   Если (num_vertices(g1) != num_vertices(g2) || num_edges(g1) != num_edges(g2))
752     Возвращает false
755 Вложенное определение — BGL_FORALL_EDGES_T(e1, g1, Graph1)
771 Возвращает true
```

<a id="sym-1662816"></a>

## boost::johnson_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/johnson_all_pairs_shortest.hpp, строка 40 · function

```
bool boost::johnson_all_pairs_shortest_paths(VertexAndEdgeListGraph & g1,DistanceMatrix & D,VertexID id1,Weight w1,const BinaryPredicate & compare,const BinaryFunction & combine,const Infinity & inf,DistanceZero zero)
```

AST · строки 40–142

```
44 Операция — typedef graph_traits< VertexAndEdgeListGraph > Traits1;
45 Операция — typedef typename property_traits< Weight >::value_type DT;
46 Вызывает BOOST_CONCEPT_ASSERT((BasicMatrixConcept< DistanceMatrix, typename Traits1::vertices_size_type, DT >))
49 Операция — typedef typename Traits1::directed_category DirCat;
50 Объявляет — bool is_undirected = is_same< DirCat, undirected_tag >::value;
52 Операция — typedef adjacency_list< vecS, vecS, directedS, property< vertex_distance_t, DT >, property< edge_weight_t, DT, property< edge_weight2_t, DT > > > Graph2;
56 Операция — typedef graph_traits< Graph2 > Traits2;
58 Объявляет — Graph2 g2(num_vertices(g1) + 1);
59 Объявляет — typename property_map< Graph2, edge_weight_t >::type w = get(edge_weight, g2);
61 Объявляет — typename property_map< Graph2, edge_weight2_t >::type w_hat = get(edge_weight2, g2);
63 Объявляет — typename property_map< Graph2, vertex_distance_t >::type d = get(vertex_distance, g2);
65 Операция — typedef typename property_map< Graph2, vertex_index_t >::type VertexID2;
66 Объявляет — VertexID2 id2 = get(vertex_index, g2);
70 Объявляет — std::vector< typename Traits1::vertex_descriptor > verts1( num_vertices(g1) + 1);
72 Объявляет — typename Traits2::vertex_descriptor s = *vertices(g2).first;
74 Объявляет — typename Traits1::vertex_iterator v, v_end;
75 Объявляет — int i = 1;
76 Цикл — for (boost::tie(v, v_end) = vertices(g1); v != v_end; ++v, ++i)
78   Объявляет — typename Traits2::edge_descriptor e;
79   Объявляет — bool z;
80   Записывает в boost::tie(e, z) значение add_edge(s, get(id1, *v) + 1, g2)
81   Вызывает put(w, e, zero)
82   Записывает в verts1[i] значение *v
84 Объявляет — typename Traits1::edge_iterator e, e_end;
85 Цикл — for (boost::tie(e, e_end) = edges(g1); e != e_end; ++e)
87   Объявляет — typename Traits2::edge_descriptor e2;
88   Объявляет — bool z;
89   Записывает в boost::tie(e2, z) значение add_edge( get(id1, source(*e, g1)) + 1, get(id1, target(*e, g1)) + 1, g2)
91   Вызывает put(w, e2, get(w1, *e))
92   Если (is_undirected)
94     Записывает в boost::tie(e2, z) значение add_edge(get(id1, target(*e, g1)) + 1, get(id1, source(*e, g1)) + 1, g2)
96     Вызывает put(w, e2, get(w1, *e))
100 Объявляет — typename Traits2::vertex_iterator v, v_end, u, u_end;
101 Объявляет — typename Traits2::edge_iterator e, e_end;
102 Объявляет — shared_array_property_map< DT, VertexID2 > h(num_vertices(g2), id2);
104 Цикл — for (boost::tie(v, v_end) = vertices(g2); v != v_end; ++v)
105   Вызывает put(d, *v, inf)
107 Вызывает put(d, s, zero)
110 Объявляет — dummy_property_map pred;
111 Объявляет — bellman_visitor<> bvis;
112 Если (bellman_ford_shortest_paths( g2, num_vertices(g2), w, pred, d, combine, compare, bvis))
115   Цикл — for (boost::tie(v, v_end) = vertices(g2); v != v_end; ++v)
116     Вызывает put(h, *v, get(d, *v))
118   Цикл — for (boost::tie(e, e_end) = edges(g2); e != e_end; ++e)
120     Объявляет — typename Traits2::vertex_descriptor a = source(*e, g2), b = target(*e, g2);
122     Вызывает put(w_hat, *e, combine((get(h, a) - get(h, b)), get(w, *e)))
124   Цикл — for (boost::tie(u, u_end) = vertices(g2); u != u_end; ++u)
126     Объявляет — dijkstra_visitor<> dvis;
127     Вызывает dijkstra_shortest_paths( g2, *u, pred, d, w_hat, id2, compare, combine, inf, zero, dvis)
129     Цикл — for (boost::tie(v, v_end) = vertices(g2); v != v_end; ++v)
131       Если (*u != s && *v != s)
133         Записывает в D[get(id2, *u) - 1][get(id2, *v) - 1] значение combine((get(h, *v) - get(h, *u)), get(d, *v))
138   Возвращает true
140 Иначе
141   Возвращает false
```

<a id="sym-1662817"></a>

## boost::johnson_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/johnson_all_pairs_shortest.hpp, строка 146 · function

```
bool boost::johnson_all_pairs_shortest_paths(VertexAndEdgeListGraph & g1,DistanceMatrix & D,VertexID id1,Weight w1,DistanceZero zero)
```

AST · строки 146–152

```
149 Операция — typedef typename property_traits< Weight >::value_type WT;
150 Возвращает johnson_all_pairs_shortest_paths(g1, D, id1, w1, std::less< WT >(), closed_plus< WT >(), (std::numeric_limits< WT >::max)(), zero)
```

<a id="sym-1662818"></a>

## boost::detail::johnson_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/johnson_all_pairs_shortest.hpp, строка 159 · function

```
bool boost::detail::johnson_dispatch(VertexAndEdgeListGraph & g,DistanceMatrix & D,const bgl_named_params<P,T,R> & params,Weight w,VertexID id)
```

AST с фрагментами · строки 159–173

```
162 Операция — typedef typename property_traits< Weight >::value_type WT;
164 Возвращает johnson_all_pairs_shortest_paths(g, D, id, w, choose_param( get_param(params, distance_compare_t()), std::less< WT >()), choose_param( get_param(params, distance_combine_t()), closed_plus< WT >()), choose_param(get_param(params, distance_inf_t()), std::numeric_limits< WT >::max BOOST_PREVENT_MACRO_SUBSTITUTION()), choose_param(get_param(params, distance_zero_t()), WT()))
```

<a id="sym-1662819"></a>

## boost::johnson_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/johnson_all_pairs_shortest.hpp, строка 179 · function

```
bool boost::johnson_all_pairs_shortest_paths(VertexAndEdgeListGraph & g,DistanceMatrix & D,const bgl_named_params<P,T,R> & params)
```

AST · строки 179–185

```
182 Возвращает detail::johnson_dispatch(g, D, params, choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_const_pmap(get_param(params, vertex_index), g, vertex_index))
```

<a id="sym-1662820"></a>

## boost::johnson_all_pairs_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/johnson_all_pairs_shortest.hpp, строка 188 · function

```
bool boost::johnson_all_pairs_shortest_paths(VertexAndEdgeListGraph & g,DistanceMatrix & D)
```

AST · строки 188–194

```
191 Объявляет — bgl_named_params< int, int > params(1);
192 Возвращает detail::johnson_dispatch( g, D, params, get(edge_weight, g), get(vertex_index, g))
```

<a id="sym-1662821"></a>

## boost::detail::graph::edge_or_side::edge_or_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 36 · function

```
boost::detail::graph::edge_or_side::edge_or_side(T value)
```

AST · строки 36–36

```
36 Инициализирует — : value(value)
36 Пустое тело функции.
```

<a id="sym-1662822"></a>

## boost::detail::graph::compute_edge_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 46 · function

```
T boost::detail::graph::compute_edge_length(const Graph &,DistanceMap,IndexMap,edge_or_side<true,T> length)
```

AST · строки 46–50

```
49 Возвращает length.value
```

<a id="sym-1662823"></a>

## boost::detail::graph::compute_edge_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 59 · function

```
T boost::detail::graph::compute_edge_length(const Graph & g,DistanceMap distance,IndexMap index,edge_or_side<false,T> length)
```

AST · строки 59–80

```
62 Объявляет — T result(0);
64 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
67 Цикл — for (vertex_iterator ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
71   Объявляет — vertex_iterator vi = ui;
72   Цикл — for (++vi; vi != end; ++vi)
74     Объявляет — T dij = distance[get(index, *ui)][get(index, *vi)];
75     Если (dij > result)
76       Записывает в result значение dij
79 Возвращает length.value / result
```

<a id="sym-1662824"></a>

## boost::detail::graph::linear_solver::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 95 · function

```
Vec boost::detail::graph::linear_solver::solve(double mat[1][1],Vec rhs)
```

AST · строки 95–98

```
97 Возвращает rhs / mat[0][0]
```

<a id="sym-1662825"></a>

## boost::detail::graph::linear_solver::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 105 · function

```
Vec boost::detail::graph::linear_solver::solve(double mat[2][2],Vec rhs)
```

AST · строки 105–114

```
107 Объявляет — double denom = mat[0][0] * mat[1][1] - mat[1][0] * mat[0][1];
108 Объявляет — double x_num = rhs[0] * mat[1][1] - rhs[1] * mat[0][1];
109 Объявляет — double y_num = mat[0][0] * rhs[1] - mat[1][0] * rhs[0];
110 Объявляет — Vec result;
111 Записывает в result[0] значение x_num / denom
112 Записывает в result[1] значение y_num / denom
113 Возвращает result
```

<a id="sym-1662826"></a>

## boost::detail::graph::linear_solver::solve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 120 · function

```
Vec boost::detail::graph::linear_solver::solve(double mat[3][3],Vec rhs)
```

AST · строки 120–145

```
122 Объявляет — double denom = mat[0][0] * (mat[1][1] * mat[2][2] - mat[2][1] * mat[1][2]) - mat[1][0] * (mat[0][1] * mat[2][2] - mat[2][1] * mat[0][2]) + mat[2][0] * (mat[0][1] * mat[1][2] - mat[1][1] * mat[0][2]);
128 Объявляет — double x_num = rhs[0] * (mat[1][1] * mat[2][2] - mat[2][1] * mat[1][2]) - rhs[1] * (mat[0][1] * mat[2][2] - mat[2][1] * mat[0][2]) + rhs[2] * (mat[0][1] * mat[1][2] - mat[1][1] * mat[0][2]);
132 Объявляет — double y_num = mat[0][0] * (rhs[1] * mat[2][2] - rhs[2] * mat[1][2]) - mat[1][0] * (rhs[0] * mat[2][2] - rhs[2] * mat[0][2]) + mat[2][0] * (rhs[0] * mat[1][2] - rhs[1] * mat[0][2]);
136 Объявляет — double z_num = mat[0][0] * (mat[1][1] * rhs[2] - mat[2][1] * rhs[1]) - mat[1][0] * (mat[0][1] * rhs[2] - mat[2][1] * rhs[0]) + mat[2][0] * (mat[0][1] * rhs[1] - mat[1][1] * rhs[0]);
140 Объявляет — Vec result;
141 Записывает в result[0] значение x_num / denom
142 Записывает в result[1] значение y_num / denom
143 Записывает в result[2] значение z_num / denom
144 Возвращает result
```

<a id="sym-1662827"></a>

## boost::detail::graph::kamada_kawai_spring_layout_impl::kamada_kawai_spring_layout_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 168 · function

```
boost::detail::graph::kamada_kawai_spring_layout_impl::kamada_kawai_spring_layout_impl(const Topology & topology,const Graph & g,PositionMap position,WeightMap weight,EdgeOrSideLength edge_or_side_length,Done done,weight_type spring_constant,VertexIndexMap index,DistanceMatrix distance,SpringStrengthMatrix spring_strength,PartialDerivativeMap partial_derivatives)
```

AST · строки 168–186

```
174 Инициализирует — : topology(topology) , g(g) , position(position) , weight(weight) , edge_or_side_length(edge_or_side_length) , done(done) , spring_constant(spring_constant) , index(index) , distance(distance) , spring_strength(spring_strength) , partial_derivatives(partial_derivatives)
185 Пустое тело функции.
```

<a id="sym-1662828"></a>

## boost::detail::graph::kamada_kawai_spring_layout_impl::compute_partial_derivative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 190 · function

```
deriv_type boost::detail::graph::kamada_kawai_spring_layout_impl::compute_partial_derivative(vertex_descriptor m,vertex_descriptor i)
```

AST · строки 190–210

```
193 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
194   Объявляет — using std::sqrt;
197 Объявляет — deriv_type result;
198 Если (i != m)
200   Объявляет — point_difference_type diff = topology.difference(position[m], position[i]);
202   Объявляет — weight_type dist = topology.norm(diff);
203   Записывает в result значение spring_strength[get(index, m)][get(index, i)] * (diff - distance[get(index, m)][get(index, i)] / dist * diff)
209 Возвращает result
```

<a id="sym-1662829"></a>

## boost::detail::graph::kamada_kawai_spring_layout_impl::compute_partial_derivatives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 213 · function

```
deriv_type boost::detail::graph::kamada_kawai_spring_layout_impl::compute_partial_derivatives(vertex_descriptor m)
```

AST · строки 213–229

```
215 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
216   Объявляет — using std::sqrt;
219 Объявляет — deriv_type result;
222 Вложенное определение — BGL_FORALL_VERTICES_T(i, g, Graph)
228 Возвращает result
```

<a id="sym-1662830"></a>

## boost::detail::graph::kamada_kawai_spring_layout_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 232 · function

```
bool boost::detail::graph::kamada_kawai_spring_layout_impl::run()
```

AST · строки 232–425

```
234 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
235   Объявляет — using std::sqrt;
239 Если (!johnson_all_pairs_shortest_paths( g, distance, index, weight, weight_type(0)))
241   Возвращает false
244 Объявляет — weight_type edge_length = detail::graph::compute_edge_length( g, distance, index, edge_or_side_length);
250 Объявляет — const weight_type K = spring_constant;
251 Объявляет — vertex_iterator ui, end;
252 Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
255   Объявляет — vertex_iterator vi = ui;
256   Цикл — for (++vi; vi != end; ++vi)
258     Объявляет — weight_type dij = distance[get(index, *ui)][get(index, *vi)];
260     Если (dij == (std::numeric_limits< weight_type >::max)())
261       Возвращает false
262     Записывает в distance[get(index, *ui)][get(index, *vi)] значение edge_length * dij
264     Записывает в distance[get(index, *vi)][get(index, *ui)] значение edge_length * dij
266     Записывает в spring_strength[get(index, *ui)][get(index, *vi)] значение K / (dij * dij)
268     Записывает в spring_strength[get(index, *vi)][get(index, *ui)] значение K / (dij * dij)
274 Объявляет — vertex_descriptor p = *vertices(g).first;
275 Объявляет — weight_type delta_p(0);
277 Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
280   Объявляет — deriv_type deriv = compute_partial_derivatives(*ui);
281   Вызывает put(partial_derivatives, *ui, deriv)
283   Объявляет — weight_type delta = topology.norm(deriv);
285   Если (delta > delta_p)
287     Записывает в p значение *ui
288     Записывает в delta_p значение delta
292 Цикл с условием — while (!done(delta_p, p, g, true))
298   Объявляет — std::vector< deriv_type > p_partials(num_vertices(g));
299   Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
302     Объявляет — vertex_descriptor i = *ui;
303     Записывает в p_partials[get(index, i)] значение compute_partial_derivative(i, p)
307   Тело цикла — do
310     Объявляет — double E = 0.;
311     Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
314       Объявляет — vertex_iterator vi = ui;
315       Цикл — for (++vi; vi != end; ++vi)
317         Объявляет — double dist = topology.distance( position[*ui], position[*vi]);
319         Объявляет — weight_type k_ij = spring_strength[get( index, *ui)][get(index, *vi)];
321         Объявляет — weight_type l_ij = distance[get(index, *ui)] [get(index, *vi)];
323         Обновляет E операцией += с .5 * k_ij * (dist - l_ij) * (dist - l_ij)
332     Объявляет — weight_type dE_d_d[Point::dimensions] [Point::dimensions];
334     Цикл — for (std::size_t i = 0; i < Point::dimensions; ++i)
335       Цикл — for (std::size_t j = 0; j < Point::dimensions; ++j)
336         Записывает в dE_d_d[i][j] значение 0.
337     Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
340       Объявляет — vertex_descriptor i = *ui;
341       Если (i != p)
343         Объявляет — point_difference_type diff = topology.difference( position[p], position[i]);
346         Объявляет — weight_type dist = topology.norm(diff);
347         Объявляет — weight_type dist_squared = dist * dist;
348         Объявляет — weight_type inv_dist_cubed = 1. / (dist_squared * dist);
350         Объявляет — weight_type k_mi = spring_strength[get( index, p)][get(index, i)];
352         Объявляет — weight_type l_mi = distance[get(index, p)][get(index, i)];
354         Цикл — for (std::size_t i = 0; i < Point::dimensions; ++i)
357           Цикл — for (std::size_t j = 0; j < Point::dimensions; ++j)
360             Если (i == j)
362               Обновляет dE_d_d[i][i] операцией += с k_mi * (1 + (l_mi * (diff[i] * diff[i] - dist_squared) * inv_dist_cubed))
369             Иначе
371               Обновляет dE_d_d[i][j] операцией += с k_mi * l_mi * diff[i] * diff[j] * inv_dist_cubed
383     Объявляет — deriv_type dE_d = get(partial_derivatives, p);
386     Объявляет — point_difference_type delta = -linear_solver< Point::dimensions >::solve( dE_d_d, dE_d);
391     Записывает в position[p] значение topology.adjust(position[p], delta)
394     Объявляет — deriv_type deriv = compute_partial_derivatives(p);
395     Вызывает put(partial_derivatives, p, deriv)
397     Записывает в delta_p значение topology.norm(deriv)
307   Условие продолжения — (!done(delta_p, p, g, false))
402   Объявляет — vertex_descriptor old_p = p;
403   Цикл — for (ui = vertices(g).first, end = vertices(g).second; ui != end; ++ui)
406     Объявляет — deriv_type old_deriv_p = p_partials[get(index, *ui)];
407     Объявляет — deriv_type old_p_partial = compute_partial_derivative(*ui, old_p);
409     Объявляет — deriv_type deriv = get(partial_derivatives, *ui);
411     Обновляет deriv операцией += с old_p_partial - old_deriv_p
413     Вызывает put(partial_derivatives, *ui, deriv)
414     Объявляет — weight_type delta = topology.norm(deriv);
416     Если (delta > delta_p)
418       Записывает в p значение *ui
419       Записывает в delta_p значение delta
424 Возвращает true
```

<a id="sym-1662831"></a>

## boost::edge_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 444 · function

```
detail::graph::edge_or_side<true,T> boost::edge_length(T x)
```

AST · строки 444–447

```
446 Возвращает detail::graph::edge_or_side< true, T >(x)
```

<a id="sym-1662832"></a>

## boost::side_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 451 · function

```
detail::graph::edge_or_side<false,T> boost::side_length(T x)
```

AST · строки 451–454

```
453 Возвращает detail::graph::edge_or_side< false, T >(x)
```

<a id="sym-1662833"></a>

## boost::layout_tolerance::layout_tolerance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 462 · function

```
boost::layout_tolerance::layout_tolerance(const T & tolerance=T (0.001))
```

AST · строки 462–467

```
463 Инициализирует — : tolerance(tolerance) , last_energy((std::numeric_limits< T >::max)()) , last_local_energy((std::numeric_limits< T >::max)())
466 Пустое тело функции.
```

<a id="sym-1662834"></a>

## boost::layout_tolerance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 470 · function

```
bool boost::layout_tolerance::operator ()(T delta_p,typename boost::graph_traits<Graph>::vertex_descriptor p,const Graph & g,bool global)
```

AST · строки 470–503

```
474 Если (global)
476   Если (last_energy == (std::numeric_limits< T >::max)())
478     Записывает в last_energy значение delta_p
479     Возвращает false
482   Объявляет — T diff = last_energy - delta_p;
483   Если (diff < T(0))
484     Записывает в diff значение -diff
485   Объявляет — bool done = (delta_p == T(0) || diff / last_energy < tolerance);
486   Записывает в last_energy значение delta_p
487   Возвращает done
489 Иначе
491   Если (last_local_energy == (std::numeric_limits< T >::max)())
493     Записывает в last_local_energy значение delta_p
494     Возвращает delta_p == T(0)
497   Объявляет — T diff = last_local_energy - delta_p;
498   Объявляет — bool done = (delta_p == T(0) || (diff / last_local_energy) < tolerance);
500   Записывает в last_local_energy значение delta_p
501   Возвращает done
```

<a id="sym-1662835"></a>

## boost::kamada_kawai_spring_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 588 · function

```
bool boost::kamada_kawai_spring_layout(const Graph & g,PositionMap position,WeightMap weight,const Topology & topology,detail::graph::edge_or_side<EdgeOrSideLength,T> edge_or_side_length,Done done,typename property_traits<WeightMap>::value_type spring_constant,VertexIndexMap index,DistanceMatrix distance,SpringStrengthMatrix spring_strength,PartialDerivativeMap partial_derivatives)
```

AST · строки 588–610

```
597 Вызывает BOOST_STATIC_ASSERT( (is_convertible< typename graph_traits< Graph >::directed_category*, undirected_tag* >::value))
601 Объявляет — detail::graph::kamada_kawai_spring_layout_impl< Topology, Graph, PositionMap, WeightMap, detail::graph::edge_or_side< EdgeOrSideLength, T >, Done, VertexIndexMap, DistanceMatrix, SpringStrengthMatrix, PartialDerivativeMap > alg(topology, g, position, weight, edge_or_side_length, done, spring_constant, index, distance, spring_strength, partial_derivatives);
609 Возвращает alg.run()
```

<a id="sym-1662836"></a>

## boost::kamada_kawai_spring_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 618 · function

```
bool boost::kamada_kawai_spring_layout(const Graph & g,PositionMap position,WeightMap weight,const Topology & topology,detail::graph::edge_or_side<EdgeOrSideLength,T> edge_or_side_length,Done done,typename property_traits<WeightMap>::value_type spring_constant,VertexIndexMap index)
```

AST с фрагментами · строки 618–640

```
625 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
627 Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g);
628 Операция — typedef std::vector< weight_type > weight_vec;
630 Объявляет — std::vector< weight_vec > distance(n, weight_vec(n));
631 Объявляет — std::vector< weight_vec > spring_strength(n, weight_vec(n));
632 Объявляет — std::vector< typename Topology::point_difference_type > partial_derivatives( n);
635 Возвращает kamada_kawai_spring_layout(g, position, weight, topology, edge_or_side_length, done, spring_constant, index, distance.begin(), spring_strength.begin(), make_iterator_property_map(partial_derivatives.begin(), index, typename Topology::point_difference_type()))
```

<a id="sym-1662837"></a>

## boost::kamada_kawai_spring_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 647 · function

```
bool boost::kamada_kawai_spring_layout(const Graph & g,PositionMap position,WeightMap weight,const Topology & topology,detail::graph::edge_or_side<EdgeOrSideLength,T> edge_or_side_length,Done done,typename property_traits<WeightMap>::value_type spring_constant)
```

AST · строки 647–655

```
653 Возвращает kamada_kawai_spring_layout(g, position, weight, topology, edge_or_side_length, done, spring_constant, get(vertex_index, g))
```

<a id="sym-1662838"></a>

## boost::kamada_kawai_spring_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 662 · function

```
bool boost::kamada_kawai_spring_layout(const Graph & g,PositionMap position,WeightMap weight,const Topology & topology,detail::graph::edge_or_side<EdgeOrSideLength,T> edge_or_side_length,Done done)
```

AST · строки 662–670

```
667 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
668 Возвращает kamada_kawai_spring_layout(g, position, weight, topology, edge_or_side_length, done, weight_type(1))
```

<a id="sym-1662839"></a>

## boost::kamada_kawai_spring_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kamada_kawai_spring_layout.hpp, строка 677 · function

```
bool boost::kamada_kawai_spring_layout(const Graph & g,PositionMap position,WeightMap weight,const Topology & topology,detail::graph::edge_or_side<EdgeOrSideLength,T> edge_or_side_length)
```

AST · строки 677–685

```
681 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
682 Возвращает kamada_kawai_spring_layout(g, position, weight, topology, edge_or_side_length, layout_tolerance< weight_type >(), weight_type(1.0), get(vertex_index, g))
```

<a id="sym-1662840"></a>

## boost::detail::bfs_king_visitor::bfs_king_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 36 · function

```
boost::detail::bfs_king_visitor::bfs_king_visitor(OutputIterator * iter,Buffer * b,Compare compare,PseudoDegreeMap deg,std::vector<int> loc,VecMap color,VertexIndexMap vertices)
```

AST · строки 36–47

```
39 Инициализирует — : permutation(iter) , Qptr(b) , degree(deg) , comp(compare) , Qlocation(loc) , colors(color) , vertex_map(vertices)
46 Пустое тело функции.
```

<a id="sym-1662841"></a>

## boost::detail::bfs_king_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 50 · function

```
void boost::detail::bfs_king_visitor::finish_vertex(Vertex,Graph & g)
```

AST · строки 50–95

```
52 Объявляет — using namespace boost::placeholders;
54 Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end;
55 Объявляет — Vertex v, w;
57 Операция — typedef typename std::deque< Vertex >::reverse_iterator reverse_iterator;
60 Объявляет — reverse_iterator rend = Qptr->rend() - index_begin;
61 Объявляет — reverse_iterator rbegin = Qptr->rbegin();
64 Вызывает std::make_heap(rbegin, rend, boost::bind< bool >(comp, _2, _1))
66 Объявляет — unsigned i = 0;
68 Цикл — for (i = index_begin; i != Qptr->size(); ++i)
70   Записывает в colors[get(vertex_map, (*Qptr)[i])] значение 1
71   Записывает в Qlocation[get(vertex_map, (*Qptr)[i])] значение i
74 Записывает в i значение 0
76 Цикл — for (; rbegin != rend; rend--)
78   Вызывает percolate_down< Vertex >(i)
79   Записывает в w значение (*Qptr)[index_begin + i]
80   Цикл — for (boost::tie(ei, ei_end) = out_edges(w, g); ei != ei_end; ++ei)
83     Записывает в v значение target(*ei, g)
84     Вызывает put(degree, v, get(degree, v) - 1)
86     Если (colors[get(vertex_map, v)] == 1)
88       Вызывает percolate_up< Vertex >(get(vertex_map, v), i)
92   Записывает в colors[get(vertex_map, w)] значение 0
93   Операция — i++
```

<a id="sym-1662842"></a>

## boost::detail::bfs_king_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 98 · function

```
void boost::detail::bfs_king_visitor::examine_vertex(Vertex u,const Graph &)
```

AST · строки 98–103

```
101 Записывает в *(*permutation)++ значение u
102 Записывает в index_begin значение Qptr->size()
```

<a id="sym-1662843"></a>

## boost::detail::bfs_king_visitor::percolate_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 107 · function

```
void boost::detail::bfs_king_visitor::percolate_down(int offset)
```

AST · строки 107–166

```
109 Объявляет — int heap_last = index_begin + offset;
110 Объявляет — int heap_first = Qptr->size() - 1;
114 Вызывает std::swap((*Qptr)[heap_last], (*Qptr)[heap_first])
117 Вызывает std::swap(Qlocation[heap_first], Qlocation[heap_last])
120 Объявляет — int drifter = heap_first;
121 Объявляет — int drifter_heap = Qptr->size() - drifter;
123 Объявляет — int right_child_heap = drifter_heap * 2 + 1;
124 Объявляет — int right_child = Qptr->size() - right_child_heap;
126 Объявляет — int left_child_heap = drifter_heap * 2;
127 Объявляет — int left_child = Qptr->size() - left_child_heap;
130 Объявляет — bool valid = (right_child < heap_last) ? false : true;
134 Объявляет — int smallest_child = (valid && get(degree, (*Qptr)[left_child]) > get(degree, (*Qptr)[right_child])) ? right_child : left_child;
140 Цикл с условием — while (valid && smallest_child < heap_last && comp((*Qptr)[drifter], (*Qptr)[smallest_child]))
145   Вызывает std::swap((*Qptr)[smallest_child], (*Qptr)[drifter])
146   Вызывает std::swap(Qlocation[drifter], Qlocation[smallest_child])
149   Записывает в drifter значение smallest_child
150   Записывает в drifter_heap значение Qptr->size() - drifter
152   Записывает в right_child_heap значение drifter_heap * 2 + 1
153   Записывает в right_child значение Qptr->size() - right_child_heap
155   Записывает в left_child_heap значение drifter_heap * 2
156   Записывает в left_child значение Qptr->size() - left_child_heap
158   Записывает в valid значение (right_child < heap_last) ? false : true
160   Записывает в smallest_child значение (valid && get(degree, (*Qptr)[left_child]) > get(degree, (*Qptr)[right_child])) ? right_child : left_child
```

<a id="sym-1662844"></a>

## boost::detail::bfs_king_visitor::percolate_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 170 · function

```
void boost::detail::bfs_king_visitor::percolate_up(int vertex,int offset)
```

AST · строки 170–200

```
173 Объявляет — int child_location = Qlocation[vertex];
174 Объявляет — int heap_child_location = Qptr->size() - child_location;
175 Объявляет — int heap_parent_location = (int)(heap_child_location / 2);
176 Объявляет — unsigned parent_location = Qptr->size() - heap_parent_location;
178 Объявляет — bool valid = (heap_parent_location != 0 && child_location > index_begin + offset && parent_location < Qptr->size());
182 Цикл с условием — while (valid && comp((*Qptr)[child_location], (*Qptr)[parent_location]))
187   Вызывает std::swap((*Qptr)[child_location], (*Qptr)[parent_location])
190   Вызывает std::swap( Qlocation[child_location], Qlocation[parent_location])
193   Записывает в child_location значение parent_location
194   Записывает в heap_child_location значение heap_parent_location
195   Записывает в heap_parent_location значение (int)(heap_child_location / 2)
196   Записывает в parent_location значение Qptr->size() - heap_parent_location
197   Записывает в valid значение (heap_parent_location != 0 && child_location > index_begin + offset)
```

<a id="sym-1662845"></a>

## boost::king_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 216 · function

```
OutputIterator boost::king_ordering(const Graph & g,std::deque<typename graph_traits<Graph>::vertex_descriptor> vertex_queue,OutputIterator permutation,ColorMap color,DegreeMap degree,VertexIndexMap index_map)
```

AST · строки 216–270

```
222 Операция — typedef typename property_traits< DegreeMap >::value_type ds_type;
223 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
224 Операция — typedef color_traits< ColorValue > Color;
225 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
226 Операция — typedef iterator_property_map< typename std::vector< ds_type >::iterator, VertexIndexMap, ds_type, ds_type& > PseudoDegreeMap;
229 Операция — typedef indirect_cmp< PseudoDegreeMap, std::less< ds_type > > Compare;
230 Операция — typedef typename boost::sparse::sparse_ordering_queue< Vertex > queue;
231 Операция — typedef typename detail::bfs_king_visitor< OutputIterator, queue, Compare, PseudoDegreeMap, std::vector< int >, VertexIndexMap > Visitor;
234 Операция — typedef typename graph_traits< Graph >::vertices_size_type vertices_size_type;
236 Объявляет — std::vector< ds_type > pseudo_degree_vec(num_vertices(g));
237 Объявляет — PseudoDegreeMap pseudo_degree(pseudo_degree_vec.begin(), index_map);
239 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
240 Объявляет — queue Q;
243 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
245   Вызывает put(pseudo_degree, *ui, get(degree, *ui))
246   Вызывает put(color, *ui, Color::white())
249 Объявляет — Compare comp(pseudo_degree);
250 Объявляет — std::vector< int > colors(num_vertices(g));
252 Цикл — for (vertices_size_type i = 0; i < num_vertices(g); i++)
253   Записывает в colors[i] значение 0
255 Объявляет — std::vector< int > loc(num_vertices(g));
258 Объявляет — Visitor vis(&permutation, &Q, comp, pseudo_degree, loc, colors, index_map);
260 Цикл с условием — while (!vertex_queue.empty())
262   Объявляет — Vertex s = vertex_queue.front();
263   Вызывает vertex_queue.pop_front()
266   Вызывает breadth_first_visit(g, s, Q, vis, color)
269 Возвращает permutation
```

<a id="sym-1662846"></a>

## boost::king_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 275 · function

```
OutputIterator boost::king_ordering(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,OutputIterator permutation,ColorMap color,DegreeMap degree,VertexIndexMap index_map)
```

AST · строки 275–286

```
281 Объявляет — std::deque< typename graph_traits< Graph >::vertex_descriptor > vertex_queue;
283 Вызывает vertex_queue.push_front(s)
284 Возвращает king_ordering( g, vertex_queue, permutation, color, degree, index_map)
```

<a id="sym-1662847"></a>

## boost::king_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 290 · function

```
OutputIterator boost::king_ordering(const Graph & G,OutputIterator permutation,ColorMap color,DegreeMap degree,VertexIndexMap index_map)
```

AST с фрагментами · строки 290–323

```
293 Если (has_no_vertices(G))
294   Возвращает permutation
296 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor Vertex;
297 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
298 Операция — typedef color_traits< ColorValue > Color;
300 Объявляет — std::deque< Vertex > vertex_queue;
303 Вызывает BGL_FORALL_VERTICES_T(v, G, Graph)
303 Вызывает put(color, v, Color::white())
306 Вложенное определение — BGL_FORALL_VERTICES_T(v, G, Graph)
317 Цикл — for (typename std::deque< Vertex >::iterator i = vertex_queue.begin(); i != vertex_queue.end(); ++i)
319   Записывает в *i значение find_starting_node(G, *i, color, degree)
321 Возвращает king_ordering( G, vertex_queue, permutation, color, degree, index_map)
```

<a id="sym-1662848"></a>

## boost::king_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 326 · function

```
OutputIterator boost::king_ordering(const Graph & G,OutputIterator permutation,VertexIndexMap index_map)
```

AST · строки 326–336

```
329 Если (has_no_vertices(G))
330   Возвращает permutation
332 Объявляет — std::vector< default_color_type > colors(num_vertices(G));
333 Возвращает king_ordering(G, permutation, make_iterator_property_map(&colors[0], index_map, colors[0]), make_out_degree_map(G), index_map)
```

<a id="sym-1662849"></a>

## boost::king_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/king_ordering.hpp, строка 339 · function

```
OutputIterator boost::king_ordering(const Graph & G,OutputIterator permutation)
```

AST · строки 339–342

```
341 Возвращает king_ordering(G, permutation, get(vertex_index, G))
```

<a id="sym-1662850"></a>

## boost::detail::kruskal_mst_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kruskal_min_spanning_tree.hpp, строка 48 · function

```
void boost::detail::kruskal_mst_impl(const Graph & G,OutputIterator spanning_tree_edges,Rank rank,Parent parent,Weight weight)
```

AST · строки 48–94

```
51 Если (num_vertices(G) == 0)
52   Завершает вызов без значения
53 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
54 Операция — typedef typename graph_traits< Graph >::edge_descriptor Edge;
55 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
56 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph >))
57 Вызывает BOOST_CONCEPT_ASSERT((OutputIteratorConcept< OutputIterator, Edge >))
58 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< Rank, Vertex >))
59 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< Parent, Vertex >))
60 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< Weight, Edge >))
61 Операция — typedef typename property_traits< Weight >::value_type W_value;
62 Операция — typedef typename property_traits< Rank >::value_type R_value;
63 Операция — typedef typename property_traits< Parent >::value_type P_value;
64 Вызывает BOOST_CONCEPT_ASSERT((ComparableConcept< W_value >))
65 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept< P_value, Vertex >))
66 Вызывает BOOST_CONCEPT_ASSERT((IntegerConcept< R_value >))
68 Объявляет — disjoint_sets< Rank, Parent > dset(rank, parent);
70 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, uiend;
71 Цикл — for (boost::tie(ui, uiend) = vertices(G); ui != uiend; ++ui)
72   Вызывает dset.make_set(*ui)
74 Операция — typedef indirect_cmp< Weight, std::greater< W_value > > weight_greater;
75 Объявляет — weight_greater wl(weight);
76 Объявляет — std::priority_queue< Edge, std::vector< Edge >, weight_greater > Q(wl);
78 Объявляет — typename graph_traits< Graph >::edge_iterator ei, eiend;
79 Цикл — for (boost::tie(ei, eiend) = edges(G); ei != eiend; ++ei)
80   Вызывает Q.push(*ei)
82 Цикл с условием — while (!Q.empty())
84   Объявляет — Edge e = Q.top();
85   Вызывает Q.pop()
86   Объявляет — Vertex u = dset.find_set(source(e, G));
87   Объявляет — Vertex v = dset.find_set(target(e, G));
88   Если (u != v)
90     Записывает в *spanning_tree_edges++ значение e
91     Вызывает dset.link(u, v)
```

<a id="sym-1662851"></a>

## boost::kruskal_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kruskal_min_spanning_tree.hpp, строка 101 · function

```
void boost::kruskal_minimum_spanning_tree(const Graph & g,OutputIterator spanning_tree_edges)
```

AST · строки 101–118

```
104 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
105 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
106 Если (num_vertices(g) == 0)
107   Завершает вызов без значения
108 Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g);
109 Объявляет — std::vector< size_type > rank_map(n);
110 Объявляет — std::vector< vertex_t > pred_map(n);
112 Вызывает detail::kruskal_mst_impl(g, spanning_tree_edges, make_iterator_property_map( rank_map.begin(), get(vertex_index, g), rank_map[0]), make_iterator_property_map( pred_map.begin(), get(vertex_index, g), pred_map[0]), get(edge_weight, g))
```

<a id="sym-1662852"></a>

## boost::kruskal_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/kruskal_min_spanning_tree.hpp, строка 121 · function

```
void boost::kruskal_minimum_spanning_tree(const Graph & g,OutputIterator spanning_tree_edges,const bgl_named_params<P,T,R> & params)
```

AST · строки 121–148

```
125 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
126 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
127 Если (num_vertices(g) == 0)
128   Завершает вызов без значения
129 Объявляет — typename graph_traits< Graph >::vertices_size_type n;
130 Записывает в n значение is_default_param(get_param(params, vertex_rank)) ? num_vertices(g) : 1
131 Объявляет — std::vector< size_type > rank_map(n);
132 Записывает в n значение is_default_param(get_param(params, vertex_predecessor)) ? num_vertices(g) : 1
135 Объявляет — std::vector< vertex_t > pred_map(n);
137 Вызывает detail::kruskal_mst_impl(g, spanning_tree_edges, choose_param(get_param(params, vertex_rank), make_iterator_property_map(rank_map.begin(), choose_pmap(get_param(params, vertex_index), g, vertex_index), rank_map[0])), choose_param(get_param(params, vertex_predecessor), make_iterator_property_map(pred_map.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), pred_map[0])), choose_const_pmap(get_param(params, edge_weight), g, edge_weight))
```

<a id="sym-1662853"></a>

## boost::graph_detail::insert_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 128 · function

```
std::pair<typename graph_traits<Graph>::vertex_descriptor,bool> boost::graph_detail::insert_labeled_vertex(Container & c,Graph & g,Label const & l,Prop const & p,random_access_container_tag)
```

AST · строки 128–143

```
131 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
136 Если (l >= c.size())
138   Вызывает c.resize((l + 1) * 2)
140 Объявляет — Vertex v = add_vertex(p, g);
141 Записывает в c[l] значение v
142 Возвращает std::make_pair(c[l], true)
```

<a id="sym-1662854"></a>

## boost::graph_detail::insert_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 149 · function

```
std::pair<typename graph_traits<Graph>::vertex_descriptor,bool> boost::graph_detail::insert_labeled_vertex(Container & c,Graph & g,Label const & l,Prop const & p,multiple_associative_container_tag const &)
```

AST · строки 149–158

```
154 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
155 Объявляет — Vertex v = add_vertex(p, g);
156 Вызывает c.insert(std::make_pair(l, v))
157 Возвращает std::make_pair(v, true)
```

<a id="sym-1662855"></a>

## boost::graph_detail::insert_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 164 · function

```
std::pair<typename graph_traits<Graph>::vertex_descriptor,bool> boost::graph_detail::insert_labeled_vertex(Container & c,Graph & g,Label const & l,Prop const & p,unique_associative_container_tag)
```

AST · строки 164–178

```
169 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
170 Операция — typedef typename Container::iterator Iterator;
171 Объявляет — std::pair< Iterator, bool > x = c.insert(std::make_pair(l, Vertex()));
172 Если (x.second)
174   Записывает в x.first->second значение add_vertex(g)
175   Вызывает put(boost::vertex_all, g, x.first->second, p)
177 Возвращает std::make_pair(x.first->second, x.second)
```

<a id="sym-1662856"></a>

## boost::graph_detail::insert_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 184 · function

```
std::pair<typename graph_traits<Graph>::vertex_descriptor,bool> boost::graph_detail::insert_labeled_vertex(Container & c,Graph & g,Label const & l,Prop const & p)
```

AST · строки 184–187

```
186 Возвращает insert_labeled_vertex(c, g, l, p, container_category(c))
```

<a id="sym-1662857"></a>

## boost::graph_detail::find_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 194 · function

```
graph_traits<Graph>::vertex_descriptor boost::graph_detail::find_labeled_vertex(Container const & c,Graph const &,Label const & l,random_access_container_tag)
```

AST · строки 194–199

```
198 Возвращает l < c.size() ? c[l] : graph_traits< Graph >::null_vertex()
```

<a id="sym-1662858"></a>

## boost::graph_detail::find_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 203 · function

```
graph_traits<Graph>::vertex_descriptor boost::graph_detail::find_labeled_vertex(Container const & c,Graph const &,Label const & l,associative_container_tag)
```

AST · строки 203–209

```
207 Объявляет — typename Container::const_iterator i = c.find(l);
208 Возвращает i != c.end() ? i->second : graph_traits< Graph >::null_vertex()
```

<a id="sym-1662859"></a>

## boost::graph_detail::find_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 213 · function

```
graph_traits<Graph>::vertex_descriptor boost::graph_detail::find_labeled_vertex(Container const & c,Graph const & g,Label const & l)
```

AST · строки 213–217

```
216 Возвращает find_labeled_vertex(c, g, l, container_category(c))
```

<a id="sym-1662860"></a>

## boost::graph_detail::put_vertex_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 225 · function

```
bool boost::graph_detail::put_vertex_label(Container & c,Graph const &,Label const & l,Vertex v,random_access_container_tag)
```

AST · строки 225–234

```
230 Если (c[l] == graph_traits< Graph >::null_vertex())
231   Возвращает false
232 Записывает в c[l] значение v
233 Возвращает true
```

<a id="sym-1662861"></a>

## boost::graph_detail::put_vertex_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 239 · function

```
bool boost::graph_detail::put_vertex_label(Container & c,Graph const &,Label const & l,Vertex v,unique_associative_container_tag)
```

AST · строки 239–243

```
242 Возвращает c.insert(std::make_pair(l, v)).second
```

<a id="sym-1662862"></a>

## boost::graph_detail::put_vertex_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 248 · function

```
bool boost::graph_detail::put_vertex_label(Container & c,Graph const &,Label const & l,Vertex v,multiple_associative_container_tag)
```

AST · строки 248–253

```
251 Вызывает c.insert(std::make_pair(l, v))
252 Возвращает true
```

<a id="sym-1662863"></a>

## boost::graph_detail::put_vertex_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 258 · function

```
bool boost::graph_detail::put_vertex_label(Container & c,Graph const & g,Label const & l,Vertex v)
```

AST · строки 258–262

```
261 Возвращает put_vertex_label(c, g, l, v, container_category(c))
```

<a id="sym-1662864"></a>

## boost::graph_detail::remove_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 269 · function

```
void boost::graph_detail::remove_labeled_vertex(Container & c,Graph & g,Label const & l,random_access_container_tag)
```

AST · строки 269–277

```
272 Если (l < c.size())
274   Вызывает boost::remove_vertex(c[l], g)
275   Вызывает c.erase(c.begin() + l)
```

<a id="sym-1662865"></a>

## boost::graph_detail::remove_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 281 · function

```
void boost::graph_detail::remove_labeled_vertex(Container & c,Graph & g,Label const & l,multiple_associative_container_tag)
```

AST · строки 281–290

```
284 Объявляет — typename Container::iterator c_it = c.find(l);
285 Если (c_it != c.end())
287   Вызывает boost::remove_vertex(c_it->second, g)
288   Вызывает c.erase(c_it)
```

<a id="sym-1662866"></a>

## boost::graph_detail::remove_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 294 · function

```
void boost::graph_detail::remove_labeled_vertex(Container & c,Graph & g,Label const & l,unique_associative_container_tag)
```

AST · строки 294–303

```
297 Объявляет — typename Container::iterator c_it = c.find(l);
298 Если (c_it != c.end())
300   Вызывает boost::remove_vertex(c_it->second, g)
301   Вызывает c.erase(c_it)
```

<a id="sym-1662867"></a>

## boost::graph_detail::remove_labeled_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 307 · function

```
void boost::graph_detail::remove_labeled_vertex(Container & c,Graph & g,Label const & l)
```

AST · строки 307–310

```
309 Вызывает remove_labeled_vertex(c, g, l, container_category(c))
```

<a id="sym-1662868"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 396 · function

```
boost::labeled_graph::labeled_graph(graph_property_type const & gp=graph_property_type ())
```

AST · строки 396–399

```
397 Инициализирует — : _graph(gp), _map()
398 Пустое тело функции.
```

<a id="sym-1662869"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 401 · function

```
boost::labeled_graph::labeled_graph(labeled_graph const & x)
```

AST · строки 401–401

```
401 Инициализирует — : _graph(x._graph), _map(x._map)
401 Пустое тело функции.
```

<a id="sym-1662870"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 406 · function

```
boost::labeled_graph::labeled_graph(vertices_size_type n,graph_property_type const & gp=graph_property_type ())
```

AST · строки 406–412

```
408 Инициализирует — : _graph(n, gp), _map()
410 Объявляет — std::pair< vertex_iterator, vertex_iterator > rng = vertices(_graph);
411 Вызывает _map.insert(_map.end(), rng.first, rng.second)
```

<a id="sym-1662871"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 419 · function

```
boost::labeled_graph::labeled_graph(vertices_size_type n,LabelIter l,graph_property_type const & gp=graph_property_type ())
```

AST · строки 419–425

```
421 Инициализирует — : _graph(gp)
423 Цикл с условием — while (n-- > 0)
424   Вызывает add_vertex(*l++)
```

<a id="sym-1662872"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 430 · function

```
boost::labeled_graph::labeled_graph(vertices_size_type n,LabelIter l,PropIter p,graph_property_type const & gp=graph_property_type ())
```

AST · строки 430–436

```
432 Инициализирует — : _graph(gp)
434 Цикл с условием — while (n-- > 0)
435   Вызывает add_vertex(*l++, *p++)
```

<a id="sym-1662873"></a>

## boost::labeled_graph::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 438 · function

```
labeled_graph & boost::labeled_graph::operator =(labeled_graph const & x)
```

Границы Ctags · строки 438–443

```
440 Записывает в _graph значение x._graph
441 Записывает в _map значение x._map
442 Возвращает *this
```

<a id="sym-1662874"></a>

## boost::labeled_graph::graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 447 · function

```
graph_type & boost::labeled_graph::graph()
```

Границы Ctags · строки 447–447

```
447 Возвращает _graph
```

<a id="sym-1662875"></a>

## boost::labeled_graph::graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 448 · function

```
graph_type const & boost::labeled_graph::graph() const
```

Границы Ctags · строки 448–448

```
448 Возвращает _graph
```

<a id="sym-1662876"></a>

## boost::labeled_graph::label_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 455 · function

```
bool boost::labeled_graph::label_vertex(vertex_descriptor v,Label const & l)
```

Возвращает результат graph_detail::put_vertex_label с аргументами _map, _graph, l, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает graph_detail::put_vertex_label(_map, _graph, l, v)
```

<a id="sym-1662877"></a>

## boost::labeled_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 468 · function

```
vertex_descriptor boost::labeled_graph::add_vertex(Label const & l)
```

AST · строки 468–473

```
470 Возвращает graph_detail::insert_labeled_vertex( _map, _graph, l, vertex_property_type()) .first
```

<a id="sym-1662878"></a>

## boost::labeled_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 475 · function

```
vertex_descriptor boost::labeled_graph::add_vertex(Label const & l,vertex_property_type const & p)
```

AST · строки 475–478

```
477 Возвращает graph_detail::insert_labeled_vertex(_map, _graph, l, p).first
```

<a id="sym-1662879"></a>

## boost::labeled_graph::insert_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 488 · function

```
std::pair<vertex_descriptor,bool> boost::labeled_graph::insert_vertex(Label const & l)
```

AST · строки 488–492

```
490 Возвращает graph_detail::insert_labeled_vertex( _map, _graph, l, vertex_property_type())
```

<a id="sym-1662880"></a>

## boost::labeled_graph::insert_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 494 · function

```
std::pair<vertex_descriptor,bool> boost::labeled_graph::insert_vertex(Label const & l,vertex_property_type const & p)
```

Возвращает результат graph_detail::insert_labeled_vertex с аргументами _map, _graph, l, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–498

```
497 Возвращает graph_detail::insert_labeled_vertex(_map, _graph, l, p)
```

<a id="sym-1662881"></a>

## boost::labeled_graph::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 502 · function

```
void boost::labeled_graph::remove_vertex(Label const & l)
```

Возвращает результат graph_detail::remove_labeled_vertex с аргументами _map, _graph, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает graph_detail::remove_labeled_vertex(_map, _graph, l)
```

<a id="sym-1662882"></a>

## boost::labeled_graph::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 508 · function

```
vertex_descriptor boost::labeled_graph::vertex(Label const & l) const
```

Возвращает результат graph_detail::find_labeled_vertex с аргументами _map, _graph, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает graph_detail::find_labeled_vertex(_map, _graph, l)
```

<a id="sym-1662883"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 517 · function

```
vertex_bundled & boost::labeled_graph::operator [](Label const & l)
```

Границы Ctags · строки 517–517

```
517 Возвращает _graph[vertex(l)]
```

<a id="sym-1662884"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 519 · function

```
vertex_bundled const & boost::labeled_graph::operator [](Label const & l) const
```

Границы Ctags · строки 519–522

```
521 Возвращает _graph[vertex(l)]
```

<a id="sym-1662885"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 525 · function

```
edge_bundled & boost::labeled_graph::operator [](edge_descriptor e)
```

Возвращает результат индексирования _graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _graph.

Границы Ctags · строки 525–525

```
525 Возвращает _graph[e]
```

<a id="sym-1662886"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 527 · function

```
edge_bundled const & boost::labeled_graph::operator [](edge_descriptor e) const
```

Возвращает результат индексирования _graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа _graph.

Границы Ctags · строки 527–530

```
529 Возвращает _graph[e]
```

<a id="sym-1662887"></a>

## boost::labeled_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 535 · function

```
vertex_descriptor boost::labeled_graph::null_vertex()
```

AST · строки 535–538

```
537 Возвращает graph_traits< graph_type >::null_vertex()
```

<a id="sym-1662888"></a>

## boost::labeled_graph::labeled_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 597 · function

```
boost::labeled_graph::labeled_graph(graph_type * g)
```

AST · строки 597–597

```
597 Инициализирует — : _graph(g)
597 Пустое тело функции.
```

<a id="sym-1662889"></a>

## boost::labeled_graph::graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 601 · function

```
graph_type & boost::labeled_graph::graph()
```

Границы Ctags · строки 601–601

```
601 Возвращает *_graph
```

<a id="sym-1662890"></a>

## boost::labeled_graph::graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 602 · function

```
graph_type const & boost::labeled_graph::graph() const
```

Границы Ctags · строки 602–602

```
602 Возвращает *_graph
```

<a id="sym-1662891"></a>

## boost::labeled_graph::label_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 609 · function

```
bool boost::labeled_graph::label_vertex(vertex_descriptor v,Label const & l)
```

Возвращает результат graph_detail::put_vertex_label с аргументами _map, *_graph, l, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает graph_detail::put_vertex_label(_map, *_graph, l, v)
```

<a id="sym-1662892"></a>

## boost::labeled_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 616 · function

```
vertex_descriptor boost::labeled_graph::add_vertex(Label const & l)
```

AST · строки 616–621

```
618 Возвращает graph_detail::insert_labeled_vertex( _map, *_graph, l, vertex_property_type()) .first
```

<a id="sym-1662893"></a>

## boost::labeled_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 623 · function

```
vertex_descriptor boost::labeled_graph::add_vertex(Label const & l,vertex_property_type const & p)
```

AST · строки 623–626

```
625 Возвращает graph_detail::insert_labeled_vertex(_map, *_graph, l, p).first
```

<a id="sym-1662894"></a>

## boost::labeled_graph::insert_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 628 · function

```
std::pair<vertex_descriptor,bool> boost::labeled_graph::insert_vertex(Label const & l)
```

AST · строки 628–632

```
630 Возвращает graph_detail::insert_labeled_vertex( _map, *_graph, l, vertex_property_type())
```

<a id="sym-1662895"></a>

## boost::labeled_graph::insert_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 636 · function

```
std::pair<vertex_descriptor,bool> boost::labeled_graph::insert_vertex(Label const & l,vertex_property_type const & p)
```

Возвращает результат graph_detail::insert_labeled_vertex с аргументами _map, *_graph, l, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–640

```
639 Возвращает graph_detail::insert_labeled_vertex(_map, *_graph, l, p)
```

<a id="sym-1662896"></a>

## boost::labeled_graph::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 643 · function

```
void boost::labeled_graph::remove_vertex(Label const & l)
```

AST · строки 643–646

```
645 Возвращает boost::remove_vertex(vertex(l), *_graph)
```

<a id="sym-1662897"></a>

## boost::labeled_graph::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 649 · function

```
vertex_descriptor boost::labeled_graph::vertex(Label const & l) const
```

Возвращает результат graph_detail::find_labeled_vertex с аргументами _map, *_graph, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает graph_detail::find_labeled_vertex(_map, *_graph, l)
```

<a id="sym-1662898"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 658 · function

```
vertex_bundled & boost::labeled_graph::operator [](Label const & l)
```

Границы Ctags · строки 658–658

```
658 Возвращает (*_graph)[vertex(l)]
```

<a id="sym-1662899"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 660 · function

```
vertex_bundled const & boost::labeled_graph::operator [](Label const & l) const
```

Границы Ctags · строки 660–663

```
662 Возвращает (*_graph)[vertex(l)]
```

<a id="sym-1662900"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 666 · function

```
edge_bundled & boost::labeled_graph::operator [](edge_descriptor e)
```

Границы Ctags · строки 666–666

```
666 Возвращает (*_graph)[e]
```

<a id="sym-1662901"></a>

## boost::labeled_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 668 · function

```
edge_bundled const & boost::labeled_graph::operator [](edge_descriptor e) const
```

Границы Ctags · строки 668–671

```
670 Возвращает (*_graph)[e]
```

<a id="sym-1662902"></a>

## boost::labeled_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 675 · function

```
vertex_descriptor boost::labeled_graph::null_vertex()
```

AST · строки 675–678

```
677 Возвращает graph_traits< graph_type >::null_vertex()
```

<a id="sym-1662903"></a>

## boost::label_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 691 · function

```
bool boost::label_vertex(typename LABELED_GRAPH::vertex_descriptor v,typename LABELED_GRAPH::label_type const l,LABELED_GRAPH & g)
```

Возвращает результат g.label_vertex с аргументами v, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–695

```
694 Возвращает g.label_vertex(v, l)
```

<a id="sym-1662904"></a>

## boost::vertex_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 698 · function

```
LABELED_GRAPH::vertex_descriptor boost::vertex_by_label(typename LABELED_GRAPH::label_type const l,LABELED_GRAPH & g)
```

Возвращает результат g.vertex с аргументами l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–702

```
701 Возвращает g.vertex(l)
```

<a id="sym-1662905"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 708 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::edge(typename LABELED_GRAPH::vertex_descriptor const & u,typename LABELED_GRAPH::vertex_descriptor const & v,LABELED_GRAPH const & g)
```

AST · строки 708–713

```
712 Возвращает edge(u, v, g.graph())
```

<a id="sym-1662906"></a>

## boost::edge_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 717 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::edge_by_label(typename LABELED_GRAPH::label_type const & u,typename LABELED_GRAPH::label_type const & v,LABELED_GRAPH const & g)
```

AST · строки 717–722

```
721 Возвращает edge(g.vertex(u), g.vertex(v), g)
```

<a id="sym-1662907"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 730 · function

```
std::pair<typename LABELED_GRAPH::out_edge_iterator,typename LABELED_GRAPH::out_edge_iterator> boost::out_edges(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 730–733

```
732 Возвращает out_edges(v, g.graph())
```

<a id="sym-1662908"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 736 · function

```
LABELED_GRAPH::degree_size_type boost::out_degree(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 736–740

```
739 Возвращает out_degree(v, g.graph())
```

<a id="sym-1662909"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 743 · function

```
LABELED_GRAPH::vertex_descriptor boost::source(typename LABELED_GRAPH::edge_descriptor e,LABELED_GRAPH const & g)
```

AST · строки 743–747

```
746 Возвращает source(e, g.graph())
```

<a id="sym-1662910"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 750 · function

```
LABELED_GRAPH::vertex_descriptor boost::target(typename LABELED_GRAPH::edge_descriptor e,LABELED_GRAPH const & g)
```

AST · строки 750–754

```
753 Возвращает target(e, g.graph())
```

<a id="sym-1662911"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 762 · function

```
std::pair<typename LABELED_GRAPH::in_edge_iterator,typename LABELED_GRAPH::in_edge_iterator> boost::in_edges(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 762–765

```
764 Возвращает in_edges(v, g.graph())
```

<a id="sym-1662912"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 768 · function

```
LABELED_GRAPH::degree_size_type boost::in_degree(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 768–772

```
771 Возвращает in_degree(v, g.graph())
```

<a id="sym-1662913"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 775 · function

```
LABELED_GRAPH::degree_size_type boost::degree(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 775–779

```
778 Возвращает degree(v, g.graph())
```

<a id="sym-1662914"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 787 · function

```
std::pair<typename LABELED_GRAPH::adjacency_iterator,typename LABELED_GRAPH::adjacency_iterator> boost::adjacent_vertices(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH const & g)
```

AST · строки 787–791

```
790 Возвращает adjacent_vertices(v, g.graph())
```

<a id="sym-1662915"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 799 · function

```
std::pair<typename LABELED_GRAPH::vertex_iterator,typename LABELED_GRAPH::vertex_iterator> boost::vertices(LABELED_GRAPH const & g)
```

AST · строки 799–802

```
801 Возвращает vertices(g.graph())
```

<a id="sym-1662916"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 805 · function

```
LABELED_GRAPH::vertices_size_type boost::num_vertices(LABELED_GRAPH const & g)
```

AST · строки 805–809

```
808 Возвращает num_vertices(g.graph())
```

<a id="sym-1662917"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 817 · function

```
std::pair<typename LABELED_GRAPH::edge_iterator,typename LABELED_GRAPH::edge_iterator> boost::edges(LABELED_GRAPH const & g)
```

AST · строки 817–820

```
819 Возвращает edges(g.graph())
```

<a id="sym-1662918"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 823 · function

```
LABELED_GRAPH::edges_size_type boost::num_edges(LABELED_GRAPH const & g)
```

AST · строки 823–826

```
825 Возвращает num_edges(g.graph())
```

<a id="sym-1662919"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 870 · function

```
property_map<LABELED_GRAPH,Prop>::type boost::get(Prop p,LABELED_GRAPH & g)
```

AST · строки 870–874

```
873 Возвращает get(p, g.graph())
```

<a id="sym-1662920"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 877 · function

```
property_map<LABELED_GRAPH,Prop>::const_type boost::get(Prop p,LABELED_GRAPH const & g)
```

AST · строки 877–881

```
880 Возвращает get(p, g.graph())
```

<a id="sym-1662921"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 886 · function

```
property_traits<typename property_map<typename LABELED_GRAPH::graph_type,Prop>::const_type>::value_type boost::get(Prop p,LABELED_GRAPH const & g,const Key & k)
```

AST · строки 886–889

```
888 Возвращает get(p, g.graph(), k)
```

<a id="sym-1662922"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 892 · function

```
void boost::put(Prop p,LABELED_GRAPH & g,Key const & k,Value const & v)
```

AST · строки 892–895

```
894 Вызывает put(p, g.graph(), k, v)
```

<a id="sym-1662923"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 901 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::add_edge(typename LABELED_GRAPH::vertex_descriptor const & u,typename LABELED_GRAPH::vertex_descriptor const & v,LABELED_GRAPH & g)
```

AST · строки 901–906

```
905 Возвращает add_edge(u, v, g.graph())
```

<a id="sym-1662924"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 909 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::add_edge(typename LABELED_GRAPH::vertex_descriptor const & u,typename LABELED_GRAPH::vertex_descriptor const & v,typename LABELED_GRAPH::edge_property_type const & p,LABELED_GRAPH & g)
```

AST · строки 909–915

```
914 Возвращает add_edge(u, v, p, g.graph())
```

<a id="sym-1662925"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 918 · function

```
void boost::clear_vertex(typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH & g)
```

AST · строки 918–922

```
921 Возвращает clear_vertex(v, g.graph())
```

<a id="sym-1662926"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 925 · function

```
void boost::remove_edge(typename LABELED_GRAPH::edge_descriptor e,LABELED_GRAPH & g)
```

AST · строки 925–929

```
928 Возвращает remove_edge(e, g.graph())
```

<a id="sym-1662927"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 932 · function

```
void boost::remove_edge(typename LABELED_GRAPH::vertex_descriptor u,typename LABELED_GRAPH::vertex_descriptor v,LABELED_GRAPH & g)
```

AST · строки 932–936

```
935 Возвращает remove_edge(u, v, g.graph())
```

<a id="sym-1662928"></a>

## boost::add_edge_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 941 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::add_edge_by_label(typename LABELED_GRAPH::label_type const & u,typename LABELED_GRAPH::label_type const & v,LABELED_GRAPH & g)
```

AST · строки 941–945

```
944 Возвращает add_edge(g.vertex(u), g.vertex(v), g)
```

<a id="sym-1662929"></a>

## boost::add_edge_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 949 · function

```
std::pair<typename LABELED_GRAPH::edge_descriptor,bool> boost::add_edge_by_label(typename LABELED_GRAPH::label_type const & u,typename LABELED_GRAPH::label_type const & v,typename LABELED_GRAPH::edge_property_type const & p,LABELED_GRAPH & g)
```

AST · строки 949–954

```
953 Возвращает add_edge(g.vertex(u), g.vertex(v), p, g)
```

<a id="sym-1662930"></a>

## boost::clear_vertex_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 957 · function

```
void boost::clear_vertex_by_label(typename LABELED_GRAPH::label_type const & l,LABELED_GRAPH & g)
```

AST · строки 957–961

```
960 Вызывает clear_vertex(g.vertex(l), g.graph())
```

<a id="sym-1662931"></a>

## boost::remove_edge_by_label

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 964 · function

```
void boost::remove_edge_by_label(typename LABELED_GRAPH::label_type const & u,typename LABELED_GRAPH::label_type const & v,LABELED_GRAPH & g)
```

AST · строки 964–968

```
967 Вызывает remove_edge(g.vertex(u), g.vertex(v), g.graph())
```

<a id="sym-1662932"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 979 · function

```
LABELED_GRAPH::vertex_descriptor boost::add_vertex(typename LABELED_GRAPH::label_type const & l,LABELED_GRAPH & g)
```

Возвращает результат g.add_vertex с аргументами l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–983

```
982 Возвращает g.add_vertex(l)
```

<a id="sym-1662933"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 987 · function

```
LABELED_GRAPH::vertex_descriptor boost::add_vertex(typename LABELED_GRAPH::label_type const & l,typename LABELED_GRAPH::vertex_property_type const & p,LABELED_GRAPH & g)
```

Возвращает результат g.add_vertex с аргументами l, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–992

```
991 Возвращает g.add_vertex(l, p)
```

<a id="sym-1662934"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/labeled_graph.hpp, строка 995 · function

```
void boost::remove_vertex(typename LABELED_GRAPH::label_type const & l,LABELED_GRAPH & g)
```

Передаёт управление g.remove_vertex с аргументами l. Сам вызов записан как отдельная инструкция.

AST · строки 995–999

```
998 Вызывает g.remove_vertex(l)
```

<a id="sym-1662935"></a>

## boost::graph_traits::adjacency_iterator::adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 53 · function

```
boost::graph_traits::adjacency_iterator::adjacency_iterator(leda::node node=0,const leda::GRAPH<vtype,etype> * g=0)
```

AST · строки 53–57

```
55 Инициализирует — : base(node), g(g)
56 Пустое тело функции.
```

<a id="sym-1662936"></a>

## boost::graph_traits::adjacency_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 60 · function

```
leda::node boost::graph_traits::adjacency_iterator::dereference() const
```

Возвращает результат leda::target с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает leda::target(base)
```

<a id="sym-1662937"></a>

## boost::graph_traits::adjacency_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 62 · function

```
bool boost::graph_traits::adjacency_iterator::equal(const adjacency_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 62–65

```
64 Возвращает base == other.base
```

<a id="sym-1662938"></a>

## boost::graph_traits::adjacency_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 67 · function

```
void boost::graph_traits::adjacency_iterator::increment()
```

AST · строки 67–67

```
67 Записывает в base значение g->adj_succ(base)
```

<a id="sym-1662939"></a>

## boost::graph_traits::adjacency_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 68 · function

```
void boost::graph_traits::adjacency_iterator::decrement()
```

AST · строки 68–68

```
68 Записывает в base значение g->adj_pred(base)
```

<a id="sym-1662940"></a>

## boost::graph_traits::out_edge_iterator::out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 81 · function

```
boost::graph_traits::out_edge_iterator::out_edge_iterator(leda::node node=0,const leda::GRAPH<vtype,etype> * g=0)
```

AST · строки 81–85

```
83 Инициализирует — : base(node), g(g)
84 Пустое тело функции.
```

<a id="sym-1662941"></a>

## boost::graph_traits::out_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 88 · function

```
const leda::edge & boost::graph_traits::out_edge_iterator::dereference() const
```

Границы Ctags · строки 88–88

```
88 Возвращает base
```

<a id="sym-1662942"></a>

## boost::graph_traits::out_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 90 · function

```
bool boost::graph_traits::out_edge_iterator::equal(const out_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 90–93

```
92 Возвращает base == other.base
```

<a id="sym-1662943"></a>

## boost::graph_traits::out_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 95 · function

```
void boost::graph_traits::out_edge_iterator::increment()
```

AST · строки 95–95

```
95 Записывает в base значение g->adj_succ(base)
```

<a id="sym-1662944"></a>

## boost::graph_traits::out_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 96 · function

```
void boost::graph_traits::out_edge_iterator::decrement()
```

AST · строки 96–96

```
96 Записывает в base значение g->adj_pred(base)
```

<a id="sym-1662945"></a>

## boost::graph_traits::in_edge_iterator::in_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 109 · function

```
boost::graph_traits::in_edge_iterator::in_edge_iterator(leda::node node=0,const leda::GRAPH<vtype,etype> * g=0)
```

AST · строки 109–113

```
111 Инициализирует — : base(node), g(g)
112 Пустое тело функции.
```

<a id="sym-1662946"></a>

## boost::graph_traits::in_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 116 · function

```
const leda::edge & boost::graph_traits::in_edge_iterator::dereference() const
```

Границы Ctags · строки 116–116

```
116 Возвращает base
```

<a id="sym-1662947"></a>

## boost::graph_traits::in_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 118 · function

```
bool boost::graph_traits::in_edge_iterator::equal(const in_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 118–121

```
120 Возвращает base == other.base
```

<a id="sym-1662948"></a>

## boost::graph_traits::in_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 123 · function

```
void boost::graph_traits::in_edge_iterator::increment()
```

AST · строки 123–123

```
123 Записывает в base значение g->in_succ(base)
```

<a id="sym-1662949"></a>

## boost::graph_traits::in_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 124 · function

```
void boost::graph_traits::in_edge_iterator::decrement()
```

AST · строки 124–124

```
124 Записывает в base значение g->in_pred(base)
```

<a id="sym-1662950"></a>

## boost::graph_traits::vertex_iterator::vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 137 · function

```
boost::graph_traits::vertex_iterator::vertex_iterator(leda::node node=0,const leda::GRAPH<vtype,etype> * g=0)
```

AST · строки 137–141

```
139 Инициализирует — : base(node), g(g)
140 Пустое тело функции.
```

<a id="sym-1662951"></a>

## boost::graph_traits::vertex_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 144 · function

```
const leda::node & boost::graph_traits::vertex_iterator::dereference() const
```

Границы Ctags · строки 144–144

```
144 Возвращает base
```

<a id="sym-1662952"></a>

## boost::graph_traits::vertex_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 146 · function

```
bool boost::graph_traits::vertex_iterator::equal(const vertex_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 146–149

```
148 Возвращает base == other.base
```

<a id="sym-1662953"></a>

## boost::graph_traits::vertex_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 151 · function

```
void boost::graph_traits::vertex_iterator::increment()
```

AST · строки 151–151

```
151 Записывает в base значение g->succ_node(base)
```

<a id="sym-1662954"></a>

## boost::graph_traits::vertex_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 152 · function

```
void boost::graph_traits::vertex_iterator::decrement()
```

AST · строки 152–152

```
152 Записывает в base значение g->pred_node(base)
```

<a id="sym-1662955"></a>

## boost::graph_traits::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 165 · function

```
boost::graph_traits::edge_iterator::edge_iterator(leda::edge edge=0,const leda::GRAPH<vtype,etype> * g=0)
```

AST · строки 165–169

```
167 Инициализирует — : base(edge), g(g)
168 Пустое тело функции.
```

<a id="sym-1662956"></a>

## boost::graph_traits::edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 172 · function

```
const leda::edge & boost::graph_traits::edge_iterator::dereference() const
```

Границы Ctags · строки 172–172

```
172 Возвращает base
```

<a id="sym-1662957"></a>

## boost::graph_traits::edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 174 · function

```
bool boost::graph_traits::edge_iterator::equal(const edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 174–177

```
176 Возвращает base == other.base
```

<a id="sym-1662958"></a>

## boost::graph_traits::edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 179 · function

```
void boost::graph_traits::edge_iterator::increment()
```

AST · строки 179–179

```
179 Записывает в base значение g->succ_edge(base)
```

<a id="sym-1662959"></a>

## boost::graph_traits::edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 180 · function

```
void boost::graph_traits::edge_iterator::decrement()
```

AST · строки 180–180

```
180 Записывает в base значение g->pred_edge(base)
```

<a id="sym-1662960"></a>

## boost::graph_traits::adjacency_iterator::adjacency_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 206 · function

```
boost::graph_traits::adjacency_iterator::adjacency_iterator(leda::edge edge=0,const leda::graph * g=0)
```

AST · строки 206–209

```
207 Инициализирует — : base(edge), g(g)
208 Пустое тело функции.
```

<a id="sym-1662961"></a>

## boost::graph_traits::adjacency_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 212 · function

```
leda::node boost::graph_traits::adjacency_iterator::dereference() const
```

Возвращает результат leda::target с аргументами base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает leda::target(base)
```

<a id="sym-1662962"></a>

## boost::graph_traits::adjacency_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 214 · function

```
bool boost::graph_traits::adjacency_iterator::equal(const adjacency_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 214–217

```
216 Возвращает base == other.base
```

<a id="sym-1662963"></a>

## boost::graph_traits::adjacency_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 219 · function

```
void boost::graph_traits::adjacency_iterator::increment()
```

AST · строки 219–219

```
219 Записывает в base значение g->adj_succ(base)
```

<a id="sym-1662964"></a>

## boost::graph_traits::adjacency_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 220 · function

```
void boost::graph_traits::adjacency_iterator::decrement()
```

AST · строки 220–220

```
220 Записывает в base значение g->adj_pred(base)
```

<a id="sym-1662965"></a>

## boost::graph_traits::out_edge_iterator::out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 233 · function

```
boost::graph_traits::out_edge_iterator::out_edge_iterator(leda::edge edge=0,const leda::graph * g=0)
```

AST · строки 233–236

```
234 Инициализирует — : base(edge), g(g)
235 Пустое тело функции.
```

<a id="sym-1662966"></a>

## boost::graph_traits::out_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 239 · function

```
const leda::edge & boost::graph_traits::out_edge_iterator::dereference() const
```

Границы Ctags · строки 239–239

```
239 Возвращает base
```

<a id="sym-1662967"></a>

## boost::graph_traits::out_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 241 · function

```
bool boost::graph_traits::out_edge_iterator::equal(const out_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 241–244

```
243 Возвращает base == other.base
```

<a id="sym-1662968"></a>

## boost::graph_traits::out_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 246 · function

```
void boost::graph_traits::out_edge_iterator::increment()
```

AST · строки 246–246

```
246 Записывает в base значение g->adj_succ(base)
```

<a id="sym-1662969"></a>

## boost::graph_traits::out_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 247 · function

```
void boost::graph_traits::out_edge_iterator::decrement()
```

AST · строки 247–247

```
247 Записывает в base значение g->adj_pred(base)
```

<a id="sym-1662970"></a>

## boost::graph_traits::in_edge_iterator::in_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 260 · function

```
boost::graph_traits::in_edge_iterator::in_edge_iterator(leda::edge edge=0,const leda::graph * g=0)
```

AST · строки 260–263

```
261 Инициализирует — : base(edge), g(g)
262 Пустое тело функции.
```

<a id="sym-1662971"></a>

## boost::graph_traits::in_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 266 · function

```
const leda::edge & boost::graph_traits::in_edge_iterator::dereference() const
```

Границы Ctags · строки 266–266

```
266 Возвращает base
```

<a id="sym-1662972"></a>

## boost::graph_traits::in_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 268 · function

```
bool boost::graph_traits::in_edge_iterator::equal(const in_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 268–271

```
270 Возвращает base == other.base
```

<a id="sym-1662973"></a>

## boost::graph_traits::in_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 273 · function

```
void boost::graph_traits::in_edge_iterator::increment()
```

AST · строки 273–273

```
273 Записывает в base значение g->in_succ(base)
```

<a id="sym-1662974"></a>

## boost::graph_traits::in_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 274 · function

```
void boost::graph_traits::in_edge_iterator::decrement()
```

AST · строки 274–274

```
274 Записывает в base значение g->in_pred(base)
```

<a id="sym-1662975"></a>

## boost::graph_traits::vertex_iterator::vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 287 · function

```
boost::graph_traits::vertex_iterator::vertex_iterator(leda::node node=0,const leda::graph * g=0)
```

AST · строки 287–290

```
288 Инициализирует — : base(node), g(g)
289 Пустое тело функции.
```

<a id="sym-1662976"></a>

## boost::graph_traits::vertex_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 293 · function

```
const leda::node & boost::graph_traits::vertex_iterator::dereference() const
```

Границы Ctags · строки 293–293

```
293 Возвращает base
```

<a id="sym-1662977"></a>

## boost::graph_traits::vertex_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 295 · function

```
bool boost::graph_traits::vertex_iterator::equal(const vertex_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 295–298

```
297 Возвращает base == other.base
```

<a id="sym-1662978"></a>

## boost::graph_traits::vertex_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 300 · function

```
void boost::graph_traits::vertex_iterator::increment()
```

AST · строки 300–300

```
300 Записывает в base значение g->succ_node(base)
```

<a id="sym-1662979"></a>

## boost::graph_traits::vertex_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 301 · function

```
void boost::graph_traits::vertex_iterator::decrement()
```

AST · строки 301–301

```
301 Записывает в base значение g->pred_node(base)
```

<a id="sym-1662980"></a>

## boost::graph_traits::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 314 · function

```
boost::graph_traits::edge_iterator::edge_iterator(leda::edge edge=0,const leda::graph * g=0)
```

AST · строки 314–317

```
315 Инициализирует — : base(edge), g(g)
316 Пустое тело функции.
```

<a id="sym-1662981"></a>

## boost::graph_traits::edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 320 · function

```
const leda::edge & boost::graph_traits::edge_iterator::dereference() const
```

Границы Ctags · строки 320–320

```
320 Возвращает base
```

<a id="sym-1662982"></a>

## boost::graph_traits::edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 322 · function

```
bool boost::graph_traits::edge_iterator::equal(const edge_iterator & other) const
```

Результат определяет оператор == для левого операнда base и правого операнда other.base.

AST · строки 322–325

```
324 Возвращает base == other.base
```

<a id="sym-1662983"></a>

## boost::graph_traits::edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 327 · function

```
void boost::graph_traits::edge_iterator::increment()
```

AST · строки 327–327

```
327 Записывает в base значение g->succ_edge(base)
```

<a id="sym-1662984"></a>

## boost::graph_traits::edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 328 · function

```
void boost::graph_traits::edge_iterator::decrement()
```

AST · строки 328–328

```
328 Записывает в base значение g->pred_edge(base)
```

<a id="sym-1662985"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 353 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor boost::source(typename graph_traits<leda::GRAPH<vtype,etype>>::edge_descriptor e,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат source с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–358

```
357 Возвращает source(e)
```

<a id="sym-1662986"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 361 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor boost::target(typename graph_traits<leda::GRAPH<vtype,etype>>::edge_descriptor e,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат target с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–366

```
365 Возвращает target(e)
```

<a id="sym-1662987"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 372 · function

```
boost::vertices(const leda::GRAPH<vtype,etype> & g)
```

AST · строки 372–378

```
374 Операция — typedef typename graph_traits< leda::GRAPH< vtype, etype > >::vertex_iterator Iter;
377 Возвращает std::make_pair(Iter(g.first_node(), &g), Iter(0, &g))
```

<a id="sym-1662988"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 384 · function

```
boost::edges(const leda::GRAPH<vtype,etype> & g)
```

AST · строки 384–389

```
386 Операция — typedef typename graph_traits< leda::GRAPH< vtype, etype > >::edge_iterator Iter;
388 Возвращает std::make_pair(Iter(g.first_edge(), &g), Iter(0, &g))
```

<a id="sym-1662989"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 395 · function

```
boost::out_edges(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 395–403

```
399 Операция — typedef typename graph_traits< leda::GRAPH< vtype, etype > >::out_edge_iterator Iter;
402 Возвращает std::make_pair(Iter(g.first_adj_edge(u, 0), &g), Iter(0, &g))
```

<a id="sym-1662990"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 409 · function

```
boost::in_edges(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 409–417

```
413 Операция — typedef typename graph_traits< leda::GRAPH< vtype, etype > >::in_edge_iterator Iter;
416 Возвращает std::make_pair(Iter(g.first_adj_edge(u, 1), &g), Iter(0, &g))
```

<a id="sym-1662991"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 423 · function

```
boost::adjacent_vertices(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 423–431

```
427 Операция — typedef typename graph_traits< leda::GRAPH< vtype, etype > >::adjacency_iterator Iter;
430 Возвращает std::make_pair(Iter(g.first_adj_edge(u, 0), &g), Iter(0, &g))
```

<a id="sym-1662992"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 435 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::vertices_size_type boost::num_vertices(const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.number_of_nodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает g.number_of_nodes()
```

<a id="sym-1662993"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 441 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::edges_size_type boost::num_edges(const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.number_of_edges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–445

```
444 Возвращает g.number_of_edges()
```

<a id="sym-1662994"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 449 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::degree_size_type boost::out_degree(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.outdeg с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–454

```
453 Возвращает g.outdeg(u)
```

<a id="sym-1662995"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 458 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::degree_size_type boost::in_degree(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.indeg с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–463

```
462 Возвращает g.indeg(u)
```

<a id="sym-1662996"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 466 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::degree_size_type boost::degree(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 466–471

```
470 Возвращает g.outdeg(u) + g.indeg(u)
```

<a id="sym-1662997"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 475 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor boost::add_vertex(leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.new_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает g.new_node()
```

<a id="sym-1662998"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 482 · function

```
graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor boost::add_vertex(const vtype & vp,leda::GRAPH<vtype,etype> & g)
```

Возвращает результат g.new_node с аргументами vp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает g.new_node(vp)
```

<a id="sym-1662999"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 488 · function

```
void boost::clear_vertex(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,leda::GRAPH<vtype,etype> & g)
```

AST · строки 488–501

```
492 Объявляет — typename graph_traits< leda::GRAPH< vtype, etype > >::out_edge_iterator ei, ei_end;
494 Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ei++)
495   Вызывает remove_edge(*ei)
497 Объявляет — typename graph_traits< leda::GRAPH< vtype, etype > >::in_edge_iterator iei, iei_end;
499 Цикл — for (boost::tie(iei, iei_end) = in_edges(u, g); iei != iei_end; iei++)
500   Вызывает remove_edge(*iei)
```

<a id="sym-1663000"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 504 · function

```
void boost::remove_vertex(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,leda::GRAPH<vtype,etype> & g)
```

Передаёт управление g.del_node с аргументами u. Сам вызов записан как отдельная инструкция.

AST · строки 504–509

```
508 Вызывает g.del_node(u)
```

