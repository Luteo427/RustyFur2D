# Записи 1661001–1662000

[По модулям](README.md) · [Предыдущий том](symbols-1661.md) · [Следующий том](symbols-1663.md)

<a id="sym-1661001"></a>

## boost::max_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 758 · function

```
DIRECTED_GRAPH::edge_index_type boost::max_edge_index(DIRECTED_GRAPH const & g)
```

Возвращает результат g.max_edge_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает g.max_edge_index()
```

<a id="sym-1661002"></a>

## boost::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 764 · function

```
void boost::renumber_edge_indices(DIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_edge_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает g.renumber_edge_indices()
```

<a id="sym-1661003"></a>

## boost::remove_edge_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 770 · function

```
void boost::remove_edge_and_renumber_indices(typename DIRECTED_GRAPH::edge_iterator i,DIRECTED_GRAPH & g)
```

Передаёт управление g.remove_edge_and_renumber_indices с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 770–774

```
773 Вызывает g.remove_edge_and_renumber_indices(i)
```

<a id="sym-1661004"></a>

## boost::renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 778 · function

```
void boost::renumber_indices(DIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает g.renumber_indices()
```

<a id="sym-1661005"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 69 · prototype

```
boost::BOOST_INSTALL_PROPERTY(edge,target_processor_id)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1661006"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 73 · prototype

```
boost::BOOST_INSTALL_PROPERTY(edge,locally_owned)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1661007"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 77 · prototype

```
boost::BOOST_INSTALL_PROPERTY(vertex,in_edges)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1661008"></a>

## boost::detail::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 108 · function

```
void boost::detail::serialize(Archiver & ar,edge_base<Directed,Vertex> & e,const unsigned int)
```

AST · строки 108–113

```
111 Операция — ar & unsafe_serialize(e.m_source) & unsafe_serialize(e.m_target)
```

<a id="sym-1661009"></a>

## boost::detail::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 117 · function

```
void boost::detail::serialize(Archiver & ar,edge_desc_impl<Directed,Vertex> & e,const unsigned int)
```

AST · строки 117–122

```
120 Операция — ar & boost::serialization::base_object<edge_base<Directed, Vertex> >(e) & unsafe_serialize(e.m_eproperty)
```

<a id="sym-1661010"></a>

## boost::detail::parallel::global_descriptor::global_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 138 · function

```
boost::detail::parallel::global_descriptor::global_descriptor()
```

AST · строки 138–138

```
138 Инициализирует — : owner(), local()
138 Пустое тело функции.
```

<a id="sym-1661011"></a>

## boost::detail::parallel::global_descriptor::global_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 140 · function

```
boost::detail::parallel::global_descriptor::global_descriptor(processor_id_type owner,LocalDescriptor local)
```

AST · строки 140–141

```
141 Инициализирует — : owner(owner), local(local)
141 Пустое тело функции.
```

<a id="sym-1661012"></a>

## boost::detail::parallel::global_descriptor::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 157 · function

```
boost::detail::parallel::global_descriptor::generator::generator()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1661013"></a>

## boost::detail::parallel::global_descriptor::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 158 · function

```
boost::detail::parallel::global_descriptor::generator::generator(processor_id_type owner)
```

AST · строки 158–158

```
158 Инициализирует — : owner(owner)
158 Пустое тело функции.
```

<a id="sym-1661014"></a>

## boost::detail::parallel::global_descriptor::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 160 · function

```
result_type boost::detail::parallel::global_descriptor::generator::operator ()(argument_type v) const
```

Возвращает результат result_type с аргументами owner, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–161

```
161 Возвращает result_type(owner, v)
```

<a id="sym-1661015"></a>

## boost::detail::parallel::global_descriptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 168 · function

```
void boost::detail::parallel::global_descriptor::serialize(Archiver & ar,const unsigned int)
```

AST · строки 168–171

```
170 Операция — ar & owner & unsafe_serialize(local)
```

<a id="sym-1661016"></a>

## boost::detail::parallel::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 176 · function

```
processor_id_type boost::detail::parallel::owner(const global_descriptor<LocalDescriptor> & v)
```

AST · строки 176–177

```
177 Возвращает v.owner
```

<a id="sym-1661017"></a>

## boost::detail::parallel::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 181 · function

```
LocalDescriptor boost::detail::parallel::local(const global_descriptor<LocalDescriptor> & v)
```

AST · строки 181–182

```
182 Возвращает v.local
```

<a id="sym-1661018"></a>

## boost::detail::parallel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 187 · function

```
bool boost::detail::parallel::operator ==(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

AST · строки 187–191

```
190 Возвращает u.owner == v.owner && u.local == v.local
```

<a id="sym-1661019"></a>

## boost::detail::parallel::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 196 · function

```
bool boost::detail::parallel::operator !=(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

AST · строки 196–198

```
198 Возвращает !(u == v)
```

<a id="sym-1661020"></a>

## boost::detail::parallel::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 202 · function

```
bool boost::detail::parallel::operator <(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

AST · строки 202–206

```
205 Возвращает (u.owner) < v.owner || (u.owner == v.owner && (u.local) < v.local)
```

<a id="sym-1661021"></a>

## boost::detail::parallel::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 210 · function

```
bool boost::detail::parallel::operator <=(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

AST · строки 210–214

```
213 Возвращает u.owner <= v.owner || (u.owner == v.owner && u.local <= v.local)
```

<a id="sym-1661022"></a>

## boost::detail::parallel::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 218 · function

```
bool boost::detail::parallel::operator >(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

Результат определяет оператор < для левого операнда v и правого операнда u.

AST · строки 218–222

```
221 Возвращает v < u
```

<a id="sym-1661023"></a>

## boost::detail::parallel::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 226 · function

```
bool boost::detail::parallel::operator >=(const global_descriptor<LocalDescriptor> & u,const global_descriptor<LocalDescriptor> & v)
```

Результат определяет оператор <= для левого операнда v и правого операнда u.

AST · строки 226–230

```
229 Возвращает v <= u
```

<a id="sym-1661024"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 249 · function

```
std::pair<processor_id_type,LocalDescriptor> boost::detail::parallel::get(global_descriptor_property_map<LocalDescriptor>,global_descriptor<LocalDescriptor> x)
```

AST · строки 249–253

```
252 Возвращает std::pair<processor_id_type, LocalDescriptor>(x.owner, x.local)
```

<a id="sym-1661025"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 270 · function

```
processor_id_type boost::detail::parallel::get(owner_property_map<LocalDescriptor>,global_descriptor<LocalDescriptor> x)
```

AST · строки 270–274

```
273 Возвращает x.owner
```

<a id="sym-1661026"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 291 · function

```
LocalDescriptor boost::detail::parallel::get(local_descriptor_property_map<LocalDescriptor>,global_descriptor<LocalDescriptor> x)
```

AST · строки 291–295

```
294 Возвращает x.local
```

<a id="sym-1661027"></a>

## boost::detail::parallel::stored_in_edge::stored_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 305 · function

```
boost::detail::parallel::stored_in_edge::stored_in_edge(processor_id_type sp,Edge e)
```

AST · строки 305–306

```
306 Инициализирует — : source_processor(sp), e(e)
306 Пустое тело функции.
```

<a id="sym-1661028"></a>

## boost::detail::parallel::edge_descriptor::edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 321 · function

```
boost::detail::parallel::edge_descriptor::edge_descriptor(processor_id_type sp=processor_id_type (),processor_id_type tp=processor_id_type (),bool owns=false,Edge ld=Edge ())
```

AST · строки 321–325

```
324 Инициализирует — : source_processor(sp), target_processor(tp), source_owns_edge(owns), local(ld)
325 Пустое тело функции.
```

<a id="sym-1661029"></a>

## boost::detail::parallel::edge_descriptor::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 327 · function

```
processor_id_type boost::detail::parallel::edge_descriptor::owner() const
```

Выбирает возвращаемое выражение по условию source_owns_edge. При истинном условии вычисляется source_processor, при ложном — target_processor.

AST · строки 327–330

```
329 Возвращает source_owns_edge? source_processor : target_processor
```

<a id="sym-1661030"></a>

## boost::detail::parallel::edge_descriptor::out_generator::out_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 359 · function

```
boost::detail::parallel::edge_descriptor::out_generator::out_generator()
```

AST · строки 359–359

```
359 Инициализирует — : g(0)
359 Пустое тело функции.
```

<a id="sym-1661031"></a>

## boost::detail::parallel::edge_descriptor::out_generator::out_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 360 · function

```
boost::detail::parallel::edge_descriptor::out_generator::out_generator(const Graph & g)
```

AST · строки 360–360

```
360 Инициализирует — : g(&g)
360 Пустое тело функции.
```

<a id="sym-1661032"></a>

## boost::detail::parallel::edge_descriptor::out_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 362 · function

```
result_type boost::detail::parallel::edge_descriptor::out_generator::operator ()(argument_type e) const
```

AST · строки 362–363

```
363 Возвращает map(e, directed_selector())
```

<a id="sym-1661033"></a>

## boost::detail::parallel::edge_descriptor::out_generator::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 366 · function

```
result_type boost::detail::parallel::edge_descriptor::out_generator::map(argument_type e,directedS) const
```

AST · строки 366–371

```
368 Возвращает result_type(g->processor(), get(edge_target_processor_id, g->base(), e), true, e)
```

<a id="sym-1661034"></a>

## boost::detail::parallel::edge_descriptor::out_generator::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 373 · function

```
result_type boost::detail::parallel::edge_descriptor::out_generator::map(argument_type e,bidirectionalS) const
```

AST · строки 373–378

```
375 Возвращает result_type(g->processor(), get(edge_target_processor_id, g->base(), e), true, e)
```

<a id="sym-1661035"></a>

## boost::detail::parallel::edge_descriptor::out_generator::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 380 · function

```
result_type boost::detail::parallel::edge_descriptor::out_generator::map(argument_type e,undirectedS) const
```

AST · строки 380–386

```
382 Возвращает result_type(g->processor(), get(edge_target_processor_id, g->base(), e), get(edge_locally_owned, g->base(), e), e)
```

<a id="sym-1661036"></a>

## boost::detail::parallel::edge_descriptor::in_generator::in_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 407 · function

```
boost::detail::parallel::edge_descriptor::in_generator::in_generator()
```

AST · строки 407–407

```
407 Инициализирует — : g(0)
407 Пустое тело функции.
```

<a id="sym-1661037"></a>

## boost::detail::parallel::edge_descriptor::in_generator::in_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 408 · function

```
boost::detail::parallel::edge_descriptor::in_generator::in_generator(const Graph & g)
```

AST · строки 408–408

```
408 Инициализирует — : g(&g)
408 Пустое тело функции.
```

<a id="sym-1661038"></a>

## boost::detail::parallel::edge_descriptor::in_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 410 · function

```
result_type boost::detail::parallel::edge_descriptor::in_generator::operator ()(argument_type e) const
```

AST · строки 410–411

```
411 Возвращает map(e, DirectedS())
```

<a id="sym-1661039"></a>

## boost::detail::parallel::edge_descriptor::in_generator::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 418 · function

```
result_type boost::detail::parallel::edge_descriptor::in_generator::map(argument_type e,bidirectionalS) const
```

AST · строки 418–424

```
420 Возвращает result_type(e.source_processor, g->processor(), true, e.e)
```

<a id="sym-1661040"></a>

## boost::detail::parallel::edge_descriptor::in_generator::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 435 · function

```
result_type boost::detail::parallel::edge_descriptor::in_generator::map(argument_type e,undirectedS) const
```

AST · строки 435–448

```
437 Объявляет — typename Graph::local_edge_descriptor local_edge(e);
442 Объявляет — using std::swap;
443 Вызывает swap(local_edge.m_source, local_edge.m_target)
444 Возвращает result_type(get(edge_target_processor_id, g->base(), e), g->processor(), !get(edge_locally_owned, g->base(), e), local_edge)
```

<a id="sym-1661041"></a>

## boost::detail::parallel::edge_descriptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 457 · function

```
void boost::detail::parallel::edge_descriptor::serialize(Archiver & ar,const unsigned int)
```

AST · строки 457–464

```
459 Операция — ar & source_processor & target_processor & source_owns_edge & local
```

<a id="sym-1661042"></a>

## boost::detail::parallel::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 470 · function

```
processor_id_type boost::detail::parallel::owner(const edge_descriptor<Edge> & e)
```

Выбирает возвращаемое выражение по условию e.source_owns_edge. При истинном условии вычисляется e.source_processor, при ложном — e.target_processor.

AST · строки 470–471

```
471 Возвращает e.source_owns_edge? e.source_processor : e.target_processor
```

<a id="sym-1661043"></a>

## boost::detail::parallel::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 476 · function

```
Edge boost::detail::parallel::local(const edge_descriptor<Edge> & e)
```

AST · строки 476–477

```
477 Возвращает e.local
```

<a id="sym-1661044"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 494 · function

```
std::pair<processor_id_type,Edge> boost::detail::parallel::get(edge_global_property_map<Edge>,const edge_descriptor<Edge> & e)
```

AST · строки 494–500

```
496 Операция — typedef std::pair<processor_id_type, Edge> result_type;
497 Возвращает result_type(e.source_owns_edge? e.source_processor /* target owns edge*/: e.target_processor, e.local)
```

<a id="sym-1661045"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 517 · function

```
processor_id_type boost::detail::parallel::get(edge_owner_property_map<Edge>,const edge_descriptor<Edge> & e)
```

Выбирает возвращаемое выражение по условию e.source_owns_edge. При истинном условии вычисляется e.source_processor, при ложном — e.target_processor.

AST · строки 517–520

```
519 Возвращает e.source_owns_edge? e.source_processor : e.target_processor
```

<a id="sym-1661046"></a>

## boost::detail::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 537 · function

```
Edge boost::detail::parallel::get(edge_local_property_map<Edge>,const edge_descriptor<Edge> & e)
```

AST · строки 537–541

```
540 Возвращает e.local
```

<a id="sym-1661047"></a>

## boost::detail::parallel::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 550 · function

```
bool boost::detail::parallel::operator ==(const edge_descriptor<Edge> & e1,const edge_descriptor<Edge> & e2)
```

AST · строки 550–556

```
553 Возвращает (e1.source_processor == e2.source_processor && e1.target_processor == e2.target_processor && e1.local == e2.local)
```

<a id="sym-1661048"></a>

## boost::detail::parallel::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 561 · function

```
bool boost::detail::parallel::operator !=(const edge_descriptor<Edge> & e1,const edge_descriptor<Edge> & e2)
```

AST · строки 561–563

```
563 Возвращает !(e1 == e2)
```

<a id="sym-1661049"></a>

## boost::detail::parallel::maybe_initialize_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 657 · function

```
void boost::detail::parallel::maybe_initialize_vertex_indices(IteratorPair p,VertexIndexMap to_index,read_write_property_map_tag)
```

AST · строки 657–664

```
660 Операция — typedef typename property_traits<VertexIndexMap>::value_type index_t;
661 Объявляет — index_t next_index = 0;
662 Цикл с условием — while (p.first != p.second)
663   Вызывает put(to_index, *p.first++, next_index++)
```

<a id="sym-1661050"></a>

## boost::detail::parallel::maybe_initialize_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 668 · function

```
void boost::detail::parallel::maybe_initialize_vertex_indices(IteratorPair p,VertexIndexMap to_index,readable_property_map_tag)
```

AST · строки 668–672

```
670 Пустое тело функции.
```

<a id="sym-1661051"></a>

## boost::detail::parallel::maybe_initialize_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 676 · function

```
void boost::detail::parallel::maybe_initialize_vertex_indices(IteratorPair p,VertexIndexMap to_index)
```

AST · строки 676–680

```
678 Операция — typedef typename property_traits<VertexIndexMap>::category category;
679 Вызывает maybe_initialize_vertex_indices(p, to_index, category())
```

<a id="sym-1661052"></a>

## boost::detail::parallel::maybe_initialize_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 684 · function

```
void boost::detail::parallel::maybe_initialize_vertex_indices(IteratorPair p,::boost::detail::error_property_not_found)
```

AST · строки 684–686

```
686 Пустое тело функции.
```

<a id="sym-1661053"></a>

## boost::detail::parallel::msg_add_edge_data::msg_add_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 699 · function

```
boost::detail::parallel::msg_add_edge_data::msg_add_edge_data()
```

AST · строки 699–699

```
699 Пустое тело функции.
```

<a id="sym-1661054"></a>

## boost::detail::parallel::msg_add_edge_data::msg_add_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 701 · function

```
boost::detail::parallel::msg_add_edge_data::msg_add_edge_data(Vertex source,Vertex target)
```

AST · строки 701–702

```
702 Инициализирует — : source(source.local), target(target)
702 Пустое тело функции.
```

<a id="sym-1661055"></a>

## boost::detail::parallel::msg_add_edge_data::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 712 · function

```
void boost::detail::parallel::msg_add_edge_data::serialize(Archiver & ar,const unsigned int)
```

AST · строки 712–715

```
714 Операция — ar & unsafe_serialize(source) & target
```

<a id="sym-1661056"></a>

## boost::detail::parallel::msg_add_edge_with_property_data::msg_add_edge_with_property_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 732 · function

```
boost::detail::parallel::msg_add_edge_with_property_data::msg_add_edge_with_property_data()
```

AST · строки 732–732

```
732 Пустое тело функции.
```

<a id="sym-1661057"></a>

## boost::detail::parallel::msg_add_edge_with_property_data::msg_add_edge_with_property_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 734 · function

```
boost::detail::parallel::msg_add_edge_with_property_data::msg_add_edge_with_property_data(Vertex source,Vertex target,const EdgeProperty & property)
```

AST · строки 734–738

```
737 Инициализирует — : inherited_data(source, target), inherited_property(property)
738 Пустое тело функции.
```

<a id="sym-1661058"></a>

## boost::detail::parallel::msg_add_edge_with_property_data::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 741 · function

```
void boost::detail::parallel::msg_add_edge_with_property_data::serialize(Archiver & ar,const unsigned int)
```

AST · строки 741–745

```
743 Операция — ar & boost::serialization::base_object<inherited_data>(*this) & boost::serialization::base_object<inherited_property>(*this)
```

<a id="sym-1661059"></a>

## boost::detail::parallel::remove_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 955 · function

```
void boost::detail::parallel::remove_in_edge(typename Graph::edge_descriptor,Graph &,directedS)
```

AST · строки 955–956

```
956 Пустое тело функции.
```

<a id="sym-1661060"></a>

## boost::detail::parallel::remove_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 962 · function

```
void boost::detail::parallel::remove_in_edge(typename Graph::edge_descriptor e,Graph & g,bidirectionalS)
```

AST · строки 962–975

```
964 Операция — typedef typename Graph::in_edge_list_type in_edge_list_type;
965 Объявляет — in_edge_list_type& in_edges = get(vertex_in_edges, g.base())[target(e, g).local];
967 Объявляет — typename in_edge_list_type::iterator i = in_edges.begin();
968 Цикл с условием — while (i != in_edges.end() && !(i->source_processor == source(e, g).owner) && i->e == e.local)
971   Операция — ++i
973 Вызывает BOOST_ASSERT(i != in_edges.end())
974 Вызывает in_edges.erase(i)
```

<a id="sym-1661061"></a>

## boost::detail::parallel::remove_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 980 · function

```
void boost::detail::parallel::remove_in_edge(typename Graph::edge_descriptor e,Graph & g,undirectedS)
```

AST · строки 980–1009

```
982 Операция — typedef typename Graph::inherited base_type;
983 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
987 Объявляет — base_type& bg = g.base();
988 Объявляет — vertex_descriptor u = source(e, g);
989 Объявляет — vertex_descriptor v = target(e, g);
990 Если (v.owner != process_id(g.process_group()))
991   Объявляет — using std::swap;
992   Вызывает swap(u, v)
995 Объявляет — typename graph_traits<base_type>::out_edge_iterator ei, ei_end;
996 Цикл — for (boost::tie(ei, ei_end) = out_edges(v.local, bg); ei != ei_end; ++ei)
998   Если (target(*ei, g.base()) == u.local // TBD: deal with parallel edges properly && *ei == e && get(edge_target_processor_id, bg, *ei) == u.owner)
1001     Вызывает remove_edge(ei, bg)
1002     Завершает вызов без значения
1006 Если (v.owner == process_id(g.process_group()))
```

<a id="sym-1661062"></a>

## boost::detail::parallel::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1019 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::detail::parallel::add_local_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST · строки 1019–1026

```
1024 Объявляет — adj_list_helper<Config, Base>& g = g_;
1025 Возвращает add_edge(u, v, p, g)
```

<a id="sym-1661063"></a>

## boost::detail::parallel::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1030 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::detail::parallel::add_local_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,boost::adj_list_impl<Graph,Config,Base> & g)
```

Возвращает результат add_edge с аргументами u, v, p, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1036

```
1035 Возвращает add_edge(u, v, p, g)
```

<a id="sym-1661064"></a>

## boost::detail::parallel::msg_nonlocal_edge_data::msg_nonlocal_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1047 · function

```
boost::detail::parallel::msg_nonlocal_edge_data::msg_nonlocal_edge_data()
```

AST · строки 1047–1047

```
1047 Пустое тело функции.
```

<a id="sym-1661065"></a>

## boost::detail::parallel::msg_nonlocal_edge_data::msg_nonlocal_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1048 · function

```
boost::detail::parallel::msg_nonlocal_edge_data::msg_nonlocal_edge_data(local_edge_descriptor e,const edge_property_type & p)
```

AST · строки 1048–1050

```
1050 Инициализирует — : inherited(p), e(e)
1050 Пустое тело функции.
```

<a id="sym-1661066"></a>

## boost::detail::parallel::msg_nonlocal_edge_data::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1055 · function

```
void boost::detail::parallel::msg_nonlocal_edge_data::serialize(Archiver & ar,const unsigned int)
```

AST · строки 1055–1058

```
1057 Операция — ar & boost::serialization::base_object<inherited>(*this) & e
```

<a id="sym-1661067"></a>

## boost::detail::parallel::msg_remove_edge_data::msg_remove_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1065 · function

```
boost::detail::parallel::msg_remove_edge_data::msg_remove_edge_data()
```

AST · строки 1065–1065

```
1065 Пустое тело функции.
```

<a id="sym-1661068"></a>

## boost::detail::parallel::msg_remove_edge_data::msg_remove_edge_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1066 · function

```
boost::detail::parallel::msg_remove_edge_data::msg_remove_edge_data(edge_descriptor e)
```

AST · строки 1066–1066

```
1066 Инициализирует — : e(e)
1066 Пустое тело функции.
```

<a id="sym-1661069"></a>

## boost::detail::parallel::msg_remove_edge_data::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1071 · function

```
void boost::detail::parallel::msg_remove_edge_data::serialize(Archiver & ar,const unsigned int)
```

AST · строки 1071–1074

```
1073 Объявляет — ar & e;
```

<a id="sym-1661070"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1489 · prototype

```
boost::adjacency_list::adjacency_list(const adjacency_list & other)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659636)

Комментарий исходника

```
FIXME: the original adjacency_list contained this comment:
Default copy constructor and copy assignment operators OK??? TBD
but the adj_list_impl contained these declarations:
```

<a id="sym-1661071"></a>

## boost::adjacency_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1490 · prototype

```
adjacency_list & boost::adjacency_list::operator =(const adjacency_list & other)
```

[Разбор связанной реализации](symbols-1660.md#sym-1659637)

<a id="sym-1661072"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1493 · function

```
boost::adjacency_list::adjacency_list(const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 1493–1499

```
1494 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, 0)), m_local_graph(GraphProperty()), process_group_(pg, boost::parallel::attach_distributed_object())
1498 Вызывает setup_triggers()
```

<a id="sym-1661073"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1501 · function

```
boost::adjacency_list::adjacency_list(const ProcessGroup & pg,const base_distribution_type & distribution)
```

AST · строки 1501–1508

```
1503 Инициализирует — : named_graph_mixin(pg, distribution), m_local_graph(GraphProperty()), process_group_(pg, boost::parallel::attach_distributed_object())
1507 Вызывает setup_triggers()
```

<a id="sym-1661074"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1510 · function

```
boost::adjacency_list::adjacency_list(const GraphProperty & g,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 1510–1517

```
1512 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, 0)), m_local_graph(g), process_group_(pg, boost::parallel::attach_distributed_object())
1516 Вызывает setup_triggers()
```

<a id="sym-1661075"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1519 · function

```
boost::adjacency_list::adjacency_list(vertices_size_type n,const GraphProperty & p,const ProcessGroup & pg,const base_distribution_type & distribution)
```

AST · строки 1519–1531

```
1523 Инициализирует — : named_graph_mixin(pg, distribution), m_local_graph(distribution.block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1527 Вызывает setup_triggers()
1529 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661076"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1533 · function

```
boost::adjacency_list::adjacency_list(vertices_size_type n,const ProcessGroup & pg,const base_distribution_type & distribution)
```

AST · строки 1533–1544

```
1536 Инициализирует — : named_graph_mixin(pg, distribution), m_local_graph(distribution.block_size(process_id(pg), n), GraphProperty()), process_group_(pg, boost::parallel::attach_distributed_object())
1540 Вызывает setup_triggers()
1542 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661077"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1546 · function

```
boost::adjacency_list::adjacency_list(vertices_size_type n,const GraphProperty & p,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 1546–1557

```
1549 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, n)), m_local_graph(this->distribution().block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1553 Вызывает setup_triggers()
1555 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661078"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1559 · function

```
boost::adjacency_list::adjacency_list(vertices_size_type n,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 1559–1570

```
1561 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, n)), m_local_graph(this->distribution().block_size(process_id(pg), n), GraphProperty()), process_group_(pg, boost::parallel::attach_distributed_object())
1566 Вызывает setup_triggers()
1568 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661079"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1579 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,vertices_size_type n,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & p=GraphProperty ())
```

AST · строки 1579–1594

```
1583 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, n)), m_local_graph(this->distribution().block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1587 Вызывает setup_triggers()
1589 Операция — typedef typename config_type::VertexListS vertex_list_selector;
1590 Вызывает initialize(first, last, n, this->distribution(), vertex_list_selector())
1591 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661080"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1597 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & p=GraphProperty ())
```

AST · строки 1597–1614

```
1602 Инициализирует — : named_graph_mixin(pg, default_distribution_type(pg, n)), m_local_graph(this->distribution().block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1606 Вызывает setup_triggers()
1608 Операция — typedef typename config_type::VertexListS vertex_list_selector;
1609 Вызывает initialize(first, last, ep_iter, n, this->distribution(), vertex_list_selector())
1611 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661081"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1617 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,vertices_size_type n,const ProcessGroup & pg,const base_distribution_type & distribution,const GraphProperty & p=GraphProperty ())
```

AST · строки 1617–1633

```
1622 Инициализирует — : named_graph_mixin(pg, distribution), m_local_graph(distribution.block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1626 Вызывает setup_triggers()
1628 Операция — typedef typename config_type::VertexListS vertex_list_selector;
1629 Вызывает initialize(first, last, n, this->distribution(), vertex_list_selector())
1630 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661082"></a>

## boost::adjacency_list::adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1636 · function

```
boost::adjacency_list::adjacency_list(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n,const ProcessGroup & pg,const base_distribution_type & distribution,const GraphProperty & p=GraphProperty ())
```

AST · строки 1636–1654

```
1642 Инициализирует — : named_graph_mixin(pg, distribution), m_local_graph(this->distribution().block_size(process_id(pg), n), p), process_group_(pg, boost::parallel::attach_distributed_object())
1646 Вызывает setup_triggers()
1648 Операция — typedef typename config_type::VertexListS vertex_list_selector;
1649 Вызывает initialize(first, last, ep_iter, n, distribution, vertex_list_selector())
1651 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661083"></a>

## boost::adjacency_list::~adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1656 · function

```
boost::adjacency_list::~adjacency_list()
```

Передаёт управление synchronize с аргументами process_group_. Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает synchronize(process_group_)
```

<a id="sym-1661084"></a>

## boost::adjacency_list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1661 · function

```
void boost::adjacency_list::clear()
```

AST · строки 1661–1666

```
1663 Вызывает base().clear()
1664 Вызывает local_edges_.clear()
1665 Вызывает named_graph_mixin::clearing_graph()
```

<a id="sym-1661085"></a>

## boost::adjacency_list::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1668 · function

```
void boost::adjacency_list::swap(adjacency_list & other)
```

AST · строки 1668–1674

```
1670 Объявляет — using std::swap;
1672 Вызывает base().swap(other)
1673 Вызывает swap(process_group_, other.process_group_)
```

<a id="sym-1661086"></a>

## boost::adjacency_list::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1676 · function

```
vertex_descriptor boost::adjacency_list::null_vertex()
```

AST · строки 1676–1680

```
1678 Возвращает vertex_descriptor(processor_id_type(0), inherited::null_vertex())
```

<a id="sym-1661087"></a>

## boost::adjacency_list::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1682 · function

```
inherited & boost::adjacency_list::base()
```

Границы Ctags · строки 1682–1682

```
1682 Возвращает m_local_graph
```

<a id="sym-1661088"></a>

## boost::adjacency_list::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1683 · function

```
const inherited & boost::adjacency_list::base() const
```

Границы Ctags · строки 1683–1683

```
1683 Возвращает m_local_graph
```

<a id="sym-1661089"></a>

## boost::adjacency_list::processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1685 · function

```
processor_id_type boost::adjacency_list::processor() const
```

Возвращает результат process_id с аргументами process_group_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1685–1685

```
1685 Возвращает process_id(process_group_)
```

<a id="sym-1661090"></a>

## boost::adjacency_list::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1686 · function

```
process_group_type boost::adjacency_list::process_group() const
```

Возвращает результат process_group_.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1686–1686

```
1686 Возвращает process_group_.base()
```

<a id="sym-1661091"></a>

## boost::adjacency_list::local_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1688 · function

```
local_edge_list_type & boost::adjacency_list::local_edges()
```

Границы Ctags · строки 1688–1688

```
1688 Возвращает local_edges_
```

<a id="sym-1661092"></a>

## boost::adjacency_list::local_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1689 · function

```
const local_edge_list_type & boost::adjacency_list::local_edges() const
```

Границы Ctags · строки 1689–1689

```
1689 Возвращает local_edges_
```

<a id="sym-1661093"></a>

## boost::adjacency_list::redistribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1694 · prototype

```
void boost::adjacency_list::redistribute(VertexProcessorMap vertex_to_processor)
```

Комментарий исходника

```
Redistribute the vertices of the graph by placing each vertex
v on the processor get(vertex_to_processor, v).
```

<a id="sym-1661094"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1697 · function

```
vertex_bundled & boost::adjacency_list::operator [](vertex_descriptor v)
```

Границы Ctags · строки 1697–1701

```
1699 Вызывает BOOST_ASSERT(v.owner == processor())
1700 Возвращает base()[v.local]
```

<a id="sym-1661095"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1703 · function

```
const vertex_bundled & boost::adjacency_list::operator [](vertex_descriptor v) const
```

Границы Ctags · строки 1703–1707

```
1705 Вызывает BOOST_ASSERT(v.owner == processor())
1706 Возвращает base()[v.local]
```

<a id="sym-1661096"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1709 · function

```
edge_bundled & boost::adjacency_list::operator [](edge_descriptor e)
```

Границы Ctags · строки 1709–1713

```
1711 Вызывает BOOST_ASSERT(e.owner() == processor())
1712 Возвращает base()[e.local]
```

<a id="sym-1661097"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1715 · function

```
const edge_bundled & boost::adjacency_list::operator [](edge_descriptor e) const
```

Границы Ctags · строки 1715–1719

```
1717 Вызывает BOOST_ASSERT(e.owner() == processor())
1718 Возвращает base()[e.local]
```

<a id="sym-1661098"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1721 · function

```
graph_bundled & boost::adjacency_list::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1721–1722

```
1722 Возвращает get_property(*this)
```

<a id="sym-1661099"></a>

## boost::adjacency_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1724 · function

```
graph_bundled const & boost::adjacency_list::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1724–1725

```
1725 Возвращает get_property(*this)
```

<a id="sym-1661100"></a>

## boost::adjacency_list::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1728 · prototype

```
void boost::adjacency_list::save(std::string const & filename) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661101"></a>

## boost::adjacency_list::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1731 · prototype

```
void boost::adjacency_list::load(std::string const & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661102"></a>

## boost::adjacency_list::request_in_neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1743 · function

```
void boost::adjacency_list::request_in_neighbors(vertex_descriptor,VertexProcessorMap,directedS)
```

AST · строки 1743–1745

```
1745 Пустое тело функции.
```

<a id="sym-1661103"></a>

## boost::adjacency_list::request_in_neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1750 · function

```
void boost::adjacency_list::request_in_neighbors(vertex_descriptor,VertexProcessorMap,undirectedS)
```

AST · строки 1750–1752

```
1752 Пустое тело функции.
```

<a id="sym-1661104"></a>

## boost::adjacency_list::request_in_neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1757 · prototype

```
void boost::adjacency_list::request_in_neighbors(vertex_descriptor v,VertexProcessorMap vertex_to_processor,bidirectionalS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661105"></a>

## boost::adjacency_list::clear_in_edges_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1762 · function

```
void boost::adjacency_list::clear_in_edges_local(vertex_descriptor v,directedS)
```

AST · строки 1762–1762

```
1762 Пустое тело функции.
```

<a id="sym-1661106"></a>

## boost::adjacency_list::clear_in_edges_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1763 · function

```
void boost::adjacency_list::clear_in_edges_local(vertex_descriptor v,undirectedS)
```

AST · строки 1763–1763

```
1763 Пустое тело функции.
```

<a id="sym-1661107"></a>

## boost::adjacency_list::clear_in_edges_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1765 · function

```
void boost::adjacency_list::clear_in_edges_local(vertex_descriptor v,bidirectionalS)
```

AST · строки 1765–1766

```
1766 Вызывает get(vertex_in_edges, base())[v.local].clear()
```

<a id="sym-1661108"></a>

## boost::adjacency_list::remove_migrated_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1771 · function

```
void boost::adjacency_list::remove_migrated_in_edges(vertex_descriptor,VertexProcessorMap,directedS)
```

AST · строки 1771–1773

```
1773 Пустое тело функции.
```

<a id="sym-1661109"></a>

## boost::adjacency_list::remove_migrated_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1778 · function

```
void boost::adjacency_list::remove_migrated_in_edges(vertex_descriptor,VertexProcessorMap,undirectedS)
```

AST · строки 1778–1780

```
1780 Пустое тело функции.
```

<a id="sym-1661110"></a>

## boost::adjacency_list::remove_migrated_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1785 · prototype

```
void boost::adjacency_list::remove_migrated_in_edges(vertex_descriptor v,VertexProcessorMap vertex_to_processor,bidirectionalS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661111"></a>

## boost::adjacency_list::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1795 · prototype

```
void boost::adjacency_list::initialize(EdgeIterator first,EdgeIterator last,vertices_size_type,const base_distribution_type & distribution,vecS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-1662.md#sym-1661079) · [строка 1609](symbols-1662.md#sym-1661080) · [строка 1629](symbols-1662.md#sym-1661081) · [строка 1649](symbols-1662.md#sym-1661082)

<a id="sym-1661112"></a>

## boost::adjacency_list::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1805 · prototype

```
void boost::adjacency_list::initialize(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type,const base_distribution_type & distribution,vecS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-1662.md#sym-1661079) · [строка 1609](symbols-1662.md#sym-1661080) · [строка 1629](symbols-1662.md#sym-1661081) · [строка 1649](symbols-1662.md#sym-1661082)

<a id="sym-1661113"></a>

## boost::adjacency_list::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1815 · prototype

```
void boost::adjacency_list::initialize(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n,const base_distribution_type & distribution,VertexListS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-1662.md#sym-1661079) · [строка 1609](symbols-1662.md#sym-1661080) · [строка 1629](symbols-1662.md#sym-1661081) · [строка 1649](symbols-1662.md#sym-1661082)

<a id="sym-1661114"></a>

## boost::adjacency_list::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1828 · prototype

```
void boost::adjacency_list::initialize(EdgeIterator first,EdgeIterator last,vertices_size_type n,const base_distribution_type & distribution,VertexListS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-1662.md#sym-1661079) · [строка 1609](symbols-1662.md#sym-1661080) · [строка 1629](symbols-1662.md#sym-1661081) · [строка 1649](symbols-1662.md#sym-1661082)

<a id="sym-1661115"></a>

## boost::adjacency_list::build_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1839 · function

```
base_vertex_property_type boost::adjacency_list::build_vertex_property(const vertex_property_type & p)
```

AST · строки 1839–1840

```
1840 Возвращает build_vertex_property(p, directed_selector())
```

<a id="sym-1661116"></a>

## boost::adjacency_list::build_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1843 · function

```
base_vertex_property_type boost::adjacency_list::build_vertex_property(const vertex_property_type & p,directedS)
```

Возвращает результат base_vertex_property_type с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1843–1846

```
1845 Возвращает base_vertex_property_type(p)
```

<a id="sym-1661117"></a>

## boost::adjacency_list::build_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1849 · function

```
base_vertex_property_type boost::adjacency_list::build_vertex_property(const vertex_property_type & p,bidirectionalS)
```

AST · строки 1849–1852

```
1851 Возвращает base_vertex_property_type(in_edge_list_type(), p)
```

<a id="sym-1661118"></a>

## boost::adjacency_list::build_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1855 · function

```
base_vertex_property_type boost::adjacency_list::build_vertex_property(const vertex_property_type & p,undirectedS)
```

Возвращает результат base_vertex_property_type с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1855–1858

```
1857 Возвращает base_vertex_property_type(p)
```

<a id="sym-1661119"></a>

## boost::adjacency_list::build_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1865 · function

```
base_edge_property_type boost::adjacency_list::build_edge_property(const edge_property_type & p)
```

AST · строки 1865–1866

```
1866 Возвращает build_edge_property(p, directed_selector())
```

<a id="sym-1661120"></a>

## boost::adjacency_list::build_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1869 · function

```
base_edge_property_type boost::adjacency_list::build_edge_property(const edge_property_type & p,directedS)
```

Возвращает результат base_edge_property_type с аргументами 0, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1869–1872

```
1871 Возвращает base_edge_property_type(0, p)
```

<a id="sym-1661121"></a>

## boost::adjacency_list::build_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1875 · function

```
base_edge_property_type boost::adjacency_list::build_edge_property(const edge_property_type & p,bidirectionalS)
```

Возвращает результат base_edge_property_type с аргументами 0, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1875–1878

```
1877 Возвращает base_edge_property_type(0, p)
```

<a id="sym-1661122"></a>

## boost::adjacency_list::build_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1881 · function

```
base_edge_property_type boost::adjacency_list::build_edge_property(const edge_property_type & p,undirectedS)
```

AST · строки 1881–1886

```
1883 Операция — typedef typename base_edge_property_type::next_type edge_property_with_id;
1885 Возвращает base_edge_property_type(true, edge_property_with_id(0, p))
```

<a id="sym-1661123"></a>

## boost::adjacency_list::split_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1891 · function

```
edge_property_type boost::adjacency_list::split_edge_property(const base_edge_property_type & p)
```

AST · строки 1891–1892

```
1892 Возвращает split_edge_property(p, directed_selector())
```

<a id="sym-1661124"></a>

## boost::adjacency_list::split_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1895 · function

```
edge_property_type boost::adjacency_list::split_edge_property(const base_edge_property_type & p,directedS)
```

AST · строки 1895–1898

```
1897 Возвращает p.m_base
```

<a id="sym-1661125"></a>

## boost::adjacency_list::split_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1901 · function

```
edge_property_type boost::adjacency_list::split_edge_property(const base_edge_property_type & p,bidirectionalS)
```

AST · строки 1901–1904

```
1903 Возвращает p.m_base
```

<a id="sym-1661126"></a>

## boost::adjacency_list::split_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 1907 · function

```
edge_property_type boost::adjacency_list::split_edge_property(const base_edge_property_type & p,undirectedS)
```

AST · строки 1907–1910

```
1909 Возвращает p.m_base.m_base
```

<a id="sym-1661127"></a>

## boost::adjacency_list::send_remove_edge_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2010 · function

```
void boost::adjacency_list::send_remove_edge_request(edge_descriptor e)
```

AST · строки 2010–2016

```
2012 Объявляет — process_id_type dest = e.target_processor;
2013 Если (e.target_processor == process_id(process_group_))
2014   Записывает в dest значение e.source_processor
2015 Вызывает send(process_group_, dest, msg_remove_edge, msg_remove_edge_data(e))
```

<a id="sym-1661128"></a>

## boost::adjacency_list::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2019 · prototype

```
void boost::adjacency_list::setup_triggers()
```

Комментарий исходника

```
Process incoming messages.
```

<a id="sym-1661129"></a>

## boost::adjacency_list::handle_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2022 · prototype

```
void boost::adjacency_list::handle_add_vertex_with_property(int source,int tag,const vertex_property_type &,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661130"></a>

## boost::adjacency_list::handle_add_vertex_with_property_and_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2027 · prototype

```
local_vertex_descriptor boost::adjacency_list::handle_add_vertex_with_property_and_reply(int source,int tag,const vertex_property_type &,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661131"></a>

## boost::adjacency_list::handle_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2032 · prototype

```
void boost::adjacency_list::handle_add_edge(int source,int tag,const msg_add_edge_data & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661132"></a>

## boost::adjacency_list::handle_add_edge_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2036 · prototype

```
boost::parallel::detail::untracked_pair<edge_descriptor,bool> boost::adjacency_list::handle_add_edge_with_reply(int source,int tag,const msg_add_edge_data & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661133"></a>

## boost::adjacency_list::handle_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2041 · prototype

```
void boost::adjacency_list::handle_add_edge_with_property(int source,int tag,const msg_add_edge_with_property_data &,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661134"></a>

## boost::adjacency_list::handle_add_edge_with_property_and_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2046 · prototype

```
boost::parallel::detail::untracked_pair<edge_descriptor,bool> boost::adjacency_list::handle_add_edge_with_property_and_reply(int source,int tag,const msg_add_edge_with_property_data &,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661135"></a>

## boost::adjacency_list::handle_nonlocal_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2051 · prototype

```
void boost::adjacency_list::handle_nonlocal_edge(int source,int tag,const msg_nonlocal_edge_data & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661136"></a>

## boost::adjacency_list::handle_remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2056 · prototype

```
void boost::adjacency_list::handle_remove_edge(int source,int tag,const msg_remove_edge_data & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661137"></a>

## boost::adjacency_list::add_remote_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2079 · function

```
void boost::adjacency_list::add_remote_edge(const msg_nonlocal_edge_data &,processor_id_type,directedS)
```

AST · строки 2079–2081

```
2081 Пустое тело функции.
```

<a id="sym-1661138"></a>

## boost::adjacency_list::add_remote_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2088 · function

```
void boost::adjacency_list::add_remote_edge(const msg_nonlocal_edge_data & data,processor_id_type other_proc,bidirectionalS)
```

AST · строки 2088–2096

```
2091 Операция — typedef detail::parallel::stored_in_edge<local_edge_descriptor> stored_edge;
2093 Объявляет — stored_edge edge(other_proc, data.e);
2094 Объявляет — local_vertex_descriptor v = target(data.e, base());
2095 Вызывает boost::graph_detail::push(get(vertex_in_edges, base())[v], edge)
```

<a id="sym-1661139"></a>

## boost::adjacency_list::add_remote_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2102 · function

```
void boost::adjacency_list::add_remote_edge(const msg_nonlocal_edge_data & data,processor_id_type other_proc,undirectedS)
```

AST · строки 2102–2116

```
2105 Объявляет — std::pair<local_edge_descriptor, bool> edge = detail::parallel::add_local_edge(target(data.e, base()), source(data.e, base()), build_edge_property(data.get_property()), base());
2109 Вызывает BOOST_ASSERT(edge.second)
2110 Вызывает put(edge_target_processor_id, base(), edge.first, other_proc)
2112 Если (edge.second && on_add_edge)
2113   Вызывает on_add_edge(edge_descriptor(processor(), other_proc, false, edge.first), *this)
```

<a id="sym-1661140"></a>

## boost::adjacency_list::remove_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2119 · function

```
void boost::adjacency_list::remove_local_edge(const msg_remove_edge_data &,processor_id_type,directedS)
```

AST · строки 2119–2121

```
2121 Пустое тело функции.
```

<a id="sym-1661141"></a>

## boost::adjacency_list::remove_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2124 · function

```
void boost::adjacency_list::remove_local_edge(const msg_remove_edge_data & data,processor_id_type other_proc,bidirectionalS)
```

AST · строки 2124–2162

```
2131 Объявляет — vertex_descriptor src = source(data.e, *this);
2132 Объявляет — vertex_descriptor tgt = target(data.e, *this);
2134 Если (src.owner == process_id(process_group_))
2135   Объявляет — base_out_edge_iterator ei, ei_end;
2136   Цикл — for (boost::tie(ei, ei_end) = out_edges(src.local, base()); ei != ei_end; ++ei)
2141     Если (tgt.local == target(*ei, base()) && get(edge_target_processor_id, base(), *ei) == other_proc)
2143       Выходит из ближайшего цикла или switch — break;
2146   Если (ei != ei_end)
2146     Вызывает boost::remove_edge(ei, base())
2148   Вызывает remove_local_edge_from_list(src, tgt, undirectedS())
2149 Иначе
2150   Вызывает BOOST_ASSERT(tgt.owner == process_id(process_group_))
2151   Объявляет — in_edge_list_type& in_edges = get(vertex_in_edges, base())[tgt.local];
2153   Объявляет — typename in_edge_list_type::iterator ei;
2154   Цикл — for (ei = in_edges.begin(); ei != in_edges.end(); ++ei)
2155     Если (src.local == source(ei->e, base()) && src.owner == ei->source_processor)
2157       Выходит из ближайшего цикла или switch — break;
2160   Если (ei != in_edges.end())
2160     Вызывает in_edges.erase(ei)
```

<a id="sym-1661142"></a>

## boost::adjacency_list::remove_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2165 · function

```
void boost::adjacency_list::remove_local_edge(const msg_remove_edge_data & data,processor_id_type other_proc,undirectedS)
```

AST · строки 2165–2192

```
2168 Объявляет — vertex_descriptor local_vertex = source(data.e, *this);
2169 Объявляет — vertex_descriptor remote_vertex = target(data.e, *this);
2170 Если (remote_vertex.owner == process_id(process_group_))
2171   Объявляет — using std::swap;
2172   Вызывает swap(local_vertex, remote_vertex)
2177 Объявляет — base_out_edge_iterator ei, ei_end;
2178 Цикл — for (boost::tie(ei, ei_end) = out_edges(local_vertex.local, base()); ei != ei_end; ++ei)
2183   Если (remote_vertex.local == target(*ei, base()) && get(edge_target_processor_id, base(), *ei) == other_proc)
2185     Выходит из ближайшего цикла или switch — break;
2188 Если (ei != ei_end)
2188   Вызывает boost::remove_edge(ei, base())
2191 Вызывает remove_local_edge_from_list(local_vertex, remote_vertex, undirectedS())
```

<a id="sym-1661143"></a>

## boost::adjacency_list::remove_local_edge_from_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2196 · function

```
void boost::adjacency_list::remove_local_edge_from_list(vertex_descriptor,vertex_descriptor,directedS)
```

AST · строки 2196–2199

```
2198 Пустое тело функции.
```

<a id="sym-1661144"></a>

## boost::adjacency_list::remove_local_edge_from_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2202 · function

```
void boost::adjacency_list::remove_local_edge_from_list(vertex_descriptor,vertex_descriptor,bidirectionalS)
```

AST · строки 2202–2205

```
2204 Пустое тело функции.
```

<a id="sym-1661145"></a>

## boost::adjacency_list::remove_local_edge_from_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2208 · function

```
void boost::adjacency_list::remove_local_edge_from_list(vertex_descriptor src,vertex_descriptor tgt,undirectedS)
```

AST · строки 2208–2227

```
2215 Объявляет — typename local_edge_list_type::iterator ei;
2216 Цикл — for (ei = local_edges_.begin(); ei != local_edges_.end(); ++ei)
2217   Если ((source(*ei, *this) == src && target(*ei, *this) == tgt) || (source(*ei, *this) == tgt && target(*ei, *this) == src))
2221     Выходит из ближайшего цикла или switch — break;
2224 Если (ei != local_edges_.end())
2224   Вызывает local_edges_.erase(ei)
```

<a id="sym-1661146"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::lazy_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2249 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::lazy_add_vertex_with_property(adjacency_list & self,const vertex_property_type & property)
```

AST · строки 2249–2251

```
2251 Инициализирует — : self(self), property(property), committed(false)
2251 Пустое тело функции.
```

<a id="sym-1661147"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::lazy_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2256 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::lazy_add_vertex_with_property(const lazy_add_vertex_with_property & other)
```

AST · строки 2256–2261

```
2257 Инициализирует — : self(other.self), property(other.property), committed(other.committed)
2260 Записывает в other.committed значение true
```

<a id="sym-1661148"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::~lazy_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2265 · prototype

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::~lazy_add_vertex_with_property()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661152)

Комментарий исходника

```
If the vertex has not yet been added, add the vertex but don't
wait for a reply.
```

<a id="sym-1661149"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::operator vertex_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2268 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::operator vertex_descriptor() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2268–2268

```
2268 Возвращает commit()
```

<a id="sym-1661150"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2272 · prototype

```
vertex_descriptor boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::commit() const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661153)

Комментарий исходника

```
Add the vertex. This operation will block if the vertex is
being added remotely.
```

<a id="sym-1661151"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2281 · prototype

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::operator =(lazy_add_vertex_with_property &)
```

Комментарий исходника

```
No copy-assignment semantics
```

<a id="sym-1661152"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::~lazy_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2286 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::~lazy_add_vertex_with_property()
```

AST · строки 2286–2311

```
2291 Если (committed || boost::core::uncaught_exceptions() > 0)
2292   Завершает вызов без значения
2294 Записывает в committed значение true
2296 Объявляет — process_id_type owner = static_cast<graph_type&>(self).owner_by_property(property);
2298 Если (owner == self.processor())
2300   Объявляет — vertex_descriptor v(owner, add_vertex(self.build_vertex_property(property), self.base()));
2303   Если (self.on_add_vertex)
2304     Вызывает self.on_add_vertex(v, self)
2306 Иначе
2309   Вызывает send(self.process_group_, owner, msg_add_vertex_with_property, property)
```

<a id="sym-1661153"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2316 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property::commit() const
```

AST · строки 2316–2341

```
2318 Вызывает BOOST_ASSERT(!this->committed)
2319 Записывает в this->committed значение true
2321 Объявляет — process_id_type owner = static_cast<graph_type&>(self).owner_by_property(property);
2323 Объявляет — local_vertex_descriptor local_v;
2324 Если (owner == self.processor())
2326   Записывает в local_v значение add_vertex(self.build_vertex_property(property), self.base())
2328 Иначе
2330   Вызывает send_oob_with_reply(self.process_group_, owner, msg_add_vertex_with_property_and_reply, property, local_v)
2335 Объявляет — vertex_descriptor v(owner, local_v);
2336 Если (self.on_add_vertex)
2337   Вызывает self.on_add_vertex(v, self)
2340 Возвращает v
```

<a id="sym-1661154"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2354 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::lazy_add_edge(adjacency_list & self,vertex_descriptor source,vertex_descriptor target)
```

AST · строки 2354–2356

```
2356 Инициализирует — : self(self), source(source), target(target), committed(false)
2356 Пустое тело функции.
```

<a id="sym-1661155"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2360 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::lazy_add_edge(const lazy_add_edge & other)
```

AST · строки 2360–2365

```
2361 Инициализирует — : self(other.self), source(other.source), target(other.target), committed(other.committed)
2364 Записывает в other.committed значение true
```

<a id="sym-1661156"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::~lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2369 · prototype

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::~lazy_add_edge()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661163)

Комментарий исходника

```
If the edge has not yet been added, add the edge but don't
wait for a reply.
```

<a id="sym-1661157"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::operator std::pair<edge_descriptor,bool>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2372 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::operator std::pair<edge_descriptor,bool>() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2372–2372

```
2372 Возвращает commit()
```

<a id="sym-1661158"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2376 · prototype

```
std::pair<edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::commit() const
```

Комментарий исходника

```
Add the edge. This operation will block if a remote edge is
being added.
```

<a id="sym-1661159"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2380 · prototype

```
std::pair<edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,directedS) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2410](symbols-1662.md#sym-1661163) · [строка 2426](symbols-1662.md#sym-1661164)

<a id="sym-1661160"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2383 · prototype

```
std::pair<edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,bidirectionalS) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2410](symbols-1662.md#sym-1661163) · [строка 2426](symbols-1662.md#sym-1661164)

<a id="sym-1661161"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2386 · prototype

```
std::pair<edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,undirectedS) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2410](symbols-1662.md#sym-1661163) · [строка 2426](symbols-1662.md#sym-1661164)

<a id="sym-1661162"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2395 · prototype

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::operator =(lazy_add_edge &)
```

Комментарий исходника

```
No copy-assignment semantics
```

<a id="sym-1661163"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::~lazy_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2399 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::~lazy_add_edge()
```

Границы Ctags · строки 2399–2416

```
2404 Если (committed || boost::core::uncaught_exceptions() > 0)
2405   Завершает вызов без значения
2407 Записывает в committed значение true
2409 Если (source.owner == self.processor())
2410   Вызывает this->add_local_edge(edge_property_type(), DirectedS())
2411 Иначе
2414   Вызывает send(self.process_group_, source.owner, msg_add_edge, msg_add_edge_data(source, target))
```

<a id="sym-1661164"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2420 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::commit() const
```

Границы Ctags · строки 2420–2435

```
2422 Вызывает BOOST_ASSERT(!committed)
2423 Записывает в committed значение true
2425 Если (source.owner == self.processor())
2426   Возвращает this->add_local_edge(edge_property_type(), DirectedS())
2427 Иначе
2429   Объявляет — boost::parallel::detail::untracked_pair<edge_descriptor, bool> result;
2430   Вызывает send_oob_with_reply(self.process_group_, source.owner, msg_add_edge_with_reply, msg_add_edge_data(source, target), result)
2433   Возвращает result
```

<a id="sym-1661165"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2441 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,directedS) const
```

AST · строки 2441–2462

```
2444 Объявляет — std::pair<local_edge_descriptor, bool> inserted = detail::parallel::add_local_edge(source.local, target.local, self.build_edge_property(property), self.base());
2449 Если (inserted.second)
2451   Вызывает put(edge_target_processor_id, self.base(), inserted.first, target.owner)
2455 Объявляет — edge_descriptor e(source.owner, target.owner, true, inserted.first);
2458 Если (inserted.second && self.on_add_edge)
2459   Вызывает self.on_add_edge(e, self)
2461 Возвращает std::pair<edge_descriptor, bool>(e, inserted.second)
```

<a id="sym-1661166"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2467 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,bidirectionalS) const
```

AST · строки 2467–2496

```
2470 Объявляет — std::pair<edge_descriptor, bool> result = this->add_local_edge(property, directedS());
2473 Если (result.second)
2474   Если (target.owner == self.processor())
2476     Операция — typedef detail::parallel::stored_in_edge<local_edge_descriptor> stored_edge;
2479     Объявляет — stored_edge e(self.processor(), result.first.local);
2480     Вызывает boost::graph_detail::push(get(vertex_in_edges, self.base())[target.local], e)
2483   Иначе
2486     Если (self.process_group_.trigger_context() == boost::parallel::trc_out_of_band)
2487       Вызывает send_oob(self.process_group_, target.owner, msg_nonlocal_edge, msg_nonlocal_edge_data(result.first.local, property))
2489     Иначе
2490       Вызывает send(self.process_group_, target.owner, msg_nonlocal_edge, msg_nonlocal_edge_data(result.first.local, property))
2495 Возвращает result
```

<a id="sym-1661167"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2501 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge::add_local_edge(const edge_property_type & property,undirectedS) const
```

AST · строки 2501–2539

```
2504 Объявляет — std::pair<edge_descriptor, bool> result = this->add_local_edge(property, directedS());
2507 Если (result.second)
2508   Если (target.owner == self.processor())
2514     Объявляет — local_edge_descriptor return_edge = detail::parallel::add_local_edge(target.local, source.local, self.build_edge_property(property), self.base()).first;
2519     Вызывает put(edge_target_processor_id, self.base(), return_edge, source.owner)
2522   Иначе
2525     Если (self.process_group_.trigger_context() == boost::parallel::trc_out_of_band)
2526       Вызывает send_oob(self.process_group_, target.owner, msg_nonlocal_edge, msg_nonlocal_edge_data(result.first.local, property))
2528     Иначе
2529       Вызывает send(self.process_group_, target.owner, msg_nonlocal_edge, msg_nonlocal_edge_data(result.first.local, property))
2535   Вызывает graph_detail::push(self.local_edges(), result.first)
2538 Возвращает result
```

<a id="sym-1661168"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2553 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::lazy_add_edge_with_property(adjacency_list & self,vertex_descriptor source,vertex_descriptor target,const edge_property_type & property)
```

AST · строки 2553–2557

```
2557 Инициализирует — : lazy_add_edge(self, source, target), property(property)
2557 Пустое тело функции.
```

<a id="sym-1661169"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2561 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::lazy_add_edge_with_property(const lazy_add_edge & other)
```

AST · строки 2561–2562

```
2562 Инициализирует — : lazy_add_edge(other), property(other.property)
2562 Пустое тело функции.
```

<a id="sym-1661170"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::~lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2566 · prototype

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::~lazy_add_edge_with_property()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661174)

Комментарий исходника

```
If the edge has not yet been added, add the edge but don't
wait for a reply.
```

<a id="sym-1661171"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::operator std::pair<edge_descriptor,bool>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2569 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::operator std::pair<edge_descriptor,bool>() const
```

Возвращает результат commit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2569–2569

```
2569 Возвращает commit()
```

<a id="sym-1661172"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2573 · prototype

```
std::pair<edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::commit() const
```

Комментарий исходника

```
Add the edge. This operation will block if a remote edge is
being added.
```

<a id="sym-1661173"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2577 · prototype

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::operator =(lazy_add_edge_with_property &)
```

Комментарий исходника

```
No copy-assignment semantics
```

<a id="sym-1661174"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::~lazy_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2584 · function

```
boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::~lazy_add_edge_with_property()
```

AST · строки 2584–2604

```
2589 Если (this->committed || boost::core::uncaught_exceptions() > 0)
2590   Завершает вызов без значения
2592 Записывает в this->committed значение true
2594 Если (this->source.owner == this->self.processor())
2596   Вызывает this->add_local_edge(property, DirectedS())
2597 Иначе
2600   Вызывает send(this->self.process_group_, this->source.owner, msg_add_edge_with_property, msg_add_edge_with_property_data(this->source, this->target, property))
```

<a id="sym-1661175"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2609 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property::commit() const
```

AST · строки 2609–2628

```
2611 Вызывает BOOST_ASSERT(!this->committed)
2612 Записывает в this->committed значение true
2614 Если (this->source.owner == this->self.processor())
2616   Возвращает this->add_local_edge(property, DirectedS())
2617 Иначе
2619   Объявляет — boost::parallel::detail::untracked_pair<edge_descriptor, bool> result;
2620   Вызывает send_oob_with_reply(this->self.process_group_, this->source.owner, msg_add_edge_with_property_and_reply, msg_add_edge_with_property_data(this->source, this->target, property), result)
2626   Возвращает result
```

<a id="sym-1661176"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2643 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_iterator> boost::vertices(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2643–2654

```
2645 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::vertex_descriptor Vertex;
2648 Операция — typedef typename Vertex::generator generator;
2650 Возвращает std::make_pair(make_transform_iterator(vertices(g.base()).first, generator(g.processor())), make_transform_iterator(vertices(g.base()).second, generator(g.processor())))
```

<a id="sym-1661177"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2666 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertices_size_type boost::num_vertices(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2666–2669

```
2668 Возвращает num_vertices(g.base())
```

<a id="sym-1661178"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2679 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor boost::source(const detail::parallel::edge_descriptor<Edge> & e,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2679–2685

```
2682 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::vertex_descriptor Vertex;
2684 Возвращает Vertex(e.source_processor, source(e.local, g.base()))
```

<a id="sym-1661179"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2692 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor boost::target(const detail::parallel::edge_descriptor<Edge> & e,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2692–2698

```
2695 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::vertex_descriptor Vertex;
2697 Возвращает Vertex(e.target_processor, target(e.local, g.base()))
```

<a id="sym-1661180"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2708 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::out_edge_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE::out_edge_iterator> boost::out_edges(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2708–2721

```
2711 Вызывает BOOST_ASSERT(v.owner == g.processor())
2713 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE impl;
2714 Операция — typedef typename impl::out_edge_generator generator;
2716 Возвращает std::make_pair( make_transform_iterator(out_edges(v.local, g.base()).first, generator(g)), make_transform_iterator(out_edges(v.local, g.base()).second, generator(g)))
```

<a id="sym-1661181"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2730 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::degree_size_type boost::out_degree(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2730–2736

```
2733 Вызывает BOOST_ASSERT(v.owner == g.processor())
2735 Возвращает out_degree(v.local, g.base())
```

<a id="sym-1661182"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2751 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::in_edge_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::in_edge_iterator> boost::in_edges(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST с фрагментами · строки 2751–2769

```
2755 Вызывает BOOST_ASSERT(v.owner == g.processor())
2757 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(bidirectionalS) impl;
2758 Операция — typedef typename impl::inherited base_graph_type;
2759 Операция — typedef typename impl::in_edge_generator generator;
2762 Объявляет — typename property_map<base_graph_type, vertex_in_edges_t>::const_type in_edges = get(vertex_in_edges, g.base());
2765 Возвращает std::make_pair(make_transform_iterator(in_edges[v.local].begin(), generator(g)), make_transform_iterator(in_edges[v.local].end(), generator(g)))
```

<a id="sym-1661183"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2779 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::in_edge_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::in_edge_iterator> boost::in_edges(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)& g)
```

AST с фрагментами · строки 2779–2793

```
2783 Вызывает BOOST_ASSERT(v.owner == g.processor())
2785 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(undirectedS) impl;
2786 Операция — typedef typename impl::in_edge_generator generator;
2788 Возвращает std::make_pair( make_transform_iterator(out_edges(v.local, g.base()).first, generator(g)), make_transform_iterator(out_edges(v.local, g.base()).second, generator(g)))
```

<a id="sym-1661184"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2801 · function

```
meta:typename boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(bidirectionalS)
```

Границы Ctags · строки 2801–2809

```
2806 Вызывает BOOST_ASSERT(v.owner == g.processor())
2808 Возвращает get(vertex_in_edges, g.base())[v.local].size()
```

<a id="sym-1661185"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2815 · function

```
meta:typename boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(undirectedS)
```

Границы Ctags · строки 2815–2823

```
2820 Вызывает BOOST_ASSERT(v.owner == g.processor())
2822 Возвращает out_degree(v.local, g.base())
```

<a id="sym-1661186"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2831 · function

```
meta:typename boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(undirectedS)
```

Границы Ctags · строки 2831–2839

```
2837 Вызывает BOOST_ASSERT(v.owner == g.processor())
2838 Возвращает out_degree(v.local, g.base())
```

<a id="sym-1661187"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2845 · function

```
meta:typename boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(bidirectionalS)
```

Границы Ctags · строки 2845–2853

```
2851 Вызывает BOOST_ASSERT(v.owner == g.processor())
2852 Возвращает out_degree(v, g) + in_degree(v, g)
```

<a id="sym-1661188"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2857 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::edges_size_type boost::num_edges(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2857–2860

```
2859 Возвращает num_edges(g.base())
```

<a id="sym-1661189"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2863 · function

```
meta:typename boost::PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(undirectedS)
```

Границы Ctags · строки 2863–2867

```
2866 Возвращает g.local_edges().size()
```

<a id="sym-1661190"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2873 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE::edge_iterator> boost::edges(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2873–2882

```
2875 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE impl;
2876 Операция — typedef typename impl::out_edge_generator generator;
2878 Возвращает std::make_pair(make_transform_iterator(edges(g.base()).first, generator(g)), make_transform_iterator(edges(g.base()).second, generator(g)))
```

<a id="sym-1661191"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2888 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::edge_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::edge_iterator> boost::edges(const PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)& g)
```

AST · строки 2888–2891

```
2890 Возвращает std::make_pair(g.local_edges().begin(), g.local_edges().end())
```

<a id="sym-1661192"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2896 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor boost::vertex(typename PBGL_DISTRIB_ADJLIST_TYPE::vertices_size_type n,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2896–2903

```
2899 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor vertex_descriptor;
2902 Возвращает vertex_descriptor(g.distribution()(n), g.distribution().local(n))
```

<a id="sym-1661193"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2913 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)::edge_descriptor,bool> boost::edge(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)::vertex_descriptor u,typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)& g)
```

AST с фрагментами · строки 2913–2929

```
2917 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(directedS) ::edge_descriptor edge_descriptor;
2921 Вызывает BOOST_ASSERT(u.owner == process_id(g.process_group()))
2923 Объявляет — typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(directedS) ::out_edge_iterator ei, ei_end;
2925 Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
2926   Если (target(*ei, g) == v)
2926     Возвращает std::make_pair(*ei, true)
2928 Возвращает std::make_pair(edge_descriptor(), false)
```

<a id="sym-1661194"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2936 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::edge(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2936–2961

```
2940 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::edge_descriptor edge_descriptor;
2945 Если (u.owner == process_id(g.process_group()))
2946   Объявляет — typename PBGL_DISTRIB_ADJLIST_TYPE::out_edge_iterator ei, ei_end;
2947   Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
2948     Если (target(*ei, g) == v)
2948       Возвращает std::make_pair(*ei, true)
2950   Возвращает std::make_pair(edge_descriptor(), false)
2951 Иначе
2951   Если (v.owner == process_id(g.process_group()))
2952     Объявляет — typename PBGL_DISTRIB_ADJLIST_TYPE::in_edge_iterator ei, ei_end;
2953     Цикл — for (boost::tie(ei, ei_end) = in_edges(v, g); ei != ei_end; ++ei)
2954       Если (source(*ei, g) == u)
2954         Возвращает std::make_pair(*ei, true)
2956     Возвращает std::make_pair(edge_descriptor(), false)
2957   Иначе
2958     Вызывает BOOST_ASSERT(false)
2959     Вызывает abort()
```

<a id="sym-1661195"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2976 · function

```
std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::adjacency_iterator,typename PBGL_DISTRIB_ADJLIST_TYPE::adjacency_iterator> boost::adjacent_vertices(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2976–2982

```
2979 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE::adjacency_iterator iter;
2980 Возвращает std::make_pair(iter(out_edges(v, g).first, &g), iter(out_edges(v, g).second, &g))
```

<a id="sym-1661196"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 2993 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge boost::add_edge(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 2993–3000

```
2997 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge lazy_add_edge;
2999 Возвращает lazy_add_edge(g, u, v)
```

<a id="sym-1661197"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3005 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_edge_with_property boost::add_edge(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,typename PBGL_DISTRIB_ADJLIST_TYPE::edge_property_type const & p,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3005–3013

```
3010 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::lazy_add_edge_with_property lazy_add_edge_with_property;
3012 Возвращает lazy_add_edge_with_property(g, u, v, p)
```

<a id="sym-1661198"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3022 · function

```
void boost::remove_edge(typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor e,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3022–3040

```
3025 Вызывает BOOST_ASSERT(source(e, g).owner == g.processor() || target(e, g).owner == g.processor())
3028 Если (target(e, g).owner == g.processor())
3029   Вызывает detail::parallel::remove_in_edge(e, g, DirectedS())
3030 Если (source(e, g).owner == g.processor())
3031   Вызывает remove_edge(e.local, g.base())
3033 Вызывает g.remove_local_edge_from_list(source(e, g), target(e, g), DirectedS())
3035 Если (source(e, g).owner != g.processor() || (target(e, g).owner != g.processor() && !(is_same<DirectedS, directedS>::value)))
3038   Вызывает g.send_remove_edge_request(e)
```

<a id="sym-1661199"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3044 · function

```
void boost::remove_edge(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3044–3052

```
3048 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::edge_descriptor edge_descriptor;
3050 Объявляет — std::pair<edge_descriptor, bool> the_edge = edge(u, v, g);
3051 Если (the_edge.second)
3051   Вызывает remove_edge(the_edge.first, g)
```

<a id="sym-1661200"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3056 · function

```
void boost::remove_edge(typename PBGL_DISTRIB_ADJLIST_TYPE::out_edge_iterator ei,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

Передаёт управление remove_edge с аргументами *ei, g. Сам вызов записан как отдельная инструкция.

AST · строки 3056–3060

```
3059 Вызывает remove_edge(*ei, g)
```

<a id="sym-1661201"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3064 · function

```
void boost::remove_edge(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)::out_edge_iterator ei,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)& g)
```

AST · строки 3064–3070

```
3068 Вызывает BOOST_ASSERT(source(*ei, g).owner == g.processor())
3069 Вызывает remove_edge(ei->local, g.base())
```

<a id="sym-1661202"></a>

## boost::parallel::detail::remove_out_edge_predicate::remove_out_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3093 · function

```
boost::parallel::detail::remove_out_edge_predicate::remove_out_edge_predicate(Graph & g,Predicate & predicate)
```

AST · строки 3093–3094

```
3094 Инициализирует — : g(g), predicate(predicate)
3094 Пустое тело функции.
```

<a id="sym-1661203"></a>

## boost::parallel::detail::remove_out_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3096 · function

```
bool boost::parallel::detail::remove_out_edge_predicate::operator ()(const argument_type & le)
```

AST · строки 3096–3115

```
3098 Операция — typedef typename edge_descriptor::template out_generator<Graph> generator;
3101 Объявляет — edge_descriptor e = generator(g)(le);
3103 Если (predicate(e))
3104   Если (source(e, g).owner != target(e, g).owner && !(is_same<directed_selector, directedS>::value))
3106     Вызывает g.send_remove_edge_request(e)
3107   Иначе
3108     Вызывает ::boost::detail::parallel::remove_in_edge(e, g, directed_selector())
3111   Вызывает g.remove_local_edge_from_list(source(e, g), target(e, g), directed_selector())
3113   Возвращает true
3114 Иначе
3114   Возвращает false
```

<a id="sym-1661204"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3125 · function

```
void boost::remove_out_edge_if(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3125–3136

```
3130 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE Graph;
3131 Операция — typedef parallel::detail::remove_out_edge_predicate<Graph, Predicate> Pred;
3134 Вызывает BOOST_ASSERT(u.owner == g.processor())
3135 Вызывает remove_out_edge_if(u.local, Pred(g, predicate), g.base())
```

<a id="sym-1661205"></a>

## boost::parallel::detail::remove_in_edge_predicate::remove_in_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3157 · function

```
boost::parallel::detail::remove_in_edge_predicate::remove_in_edge_predicate(Graph & g,const Predicate & predicate)
```

AST · строки 3157–3158

```
3158 Инициализирует — : g(g), predicate(predicate)
3158 Пустое тело функции.
```

<a id="sym-1661206"></a>

## boost::parallel::detail::remove_in_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3161 · function

```
bool boost::parallel::detail::remove_in_edge_predicate::operator ()(const StoredEdge & le)
```

AST · строки 3161–3175

```
3163 Операция — typedef typename edge_descriptor::template in_generator<Graph> generator;
3166 Объявляет — edge_descriptor e = generator(g)(le);
3168 Если (predicate(e))
3169   Если (source(e, g).owner != target(e, g).owner)
3170     Вызывает g.send_remove_edge_request(e)
3171   Иначе
3172     Вызывает remove_edge(source(e, g).local, target(e, g).local, g.base())
3173   Возвращает true
3174 Иначе
3174   Возвращает false
```

<a id="sym-1661207"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3185 · function

```
void boost::remove_in_edge_if(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::vertex_descriptor u,Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST с фрагментами · строки 3185–3198

```
3191 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(bidirectionalS) Graph;
3192 Операция — typedef parallel::detail::remove_in_edge_predicate<Graph, Predicate> Pred;
3195 Вызывает BOOST_ASSERT(u.owner == g.processor())
3196 Вызывает graph_detail::erase_if(get(vertex_in_edges, g.base())[u.local], Pred(g, predicate))
```

<a id="sym-1661208"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3202 · function

```
void boost::remove_in_edge_if(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::vertex_descriptor u,Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)& g)
```

Передаёт управление remove_out_edge_if с аргументами u, predicate, g. Сам вызов записан как отдельная инструкция.

AST · строки 3202–3209

```
3208 Вызывает remove_out_edge_if(u, predicate, g)
```

<a id="sym-1661209"></a>

## boost::parallel::detail::remove_directed_edge_predicate::remove_directed_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3229 · function

```
boost::parallel::detail::remove_directed_edge_predicate::remove_directed_edge_predicate(Graph & g,const Predicate & predicate)
```

AST · строки 3229–3230

```
3230 Инициализирует — : g(g), predicate(predicate)
3230 Пустое тело функции.
```

<a id="sym-1661210"></a>

## boost::parallel::detail::remove_directed_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3232 · function

```
bool boost::parallel::detail::remove_directed_edge_predicate::operator ()(const argument_type & le)
```

AST · строки 3232–3239

```
3234 Операция — typedef typename edge_descriptor::template out_generator<Graph> generator;
3237 Объявляет — edge_descriptor e = generator(g)(le);
3238 Возвращает predicate(e)
```

<a id="sym-1661211"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3249 · function

```
void boost::remove_edge_if(Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)& g)
```

AST с фрагментами · строки 3249–3256

```
3252 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(directedS) Graph;
3253 Операция — typedef parallel::detail::remove_directed_edge_predicate<Graph, Predicate> Pred;
3255 Вызывает remove_edge_if(Pred(g, predicate), g.base())
```

<a id="sym-1661212"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3260 · function

```
void boost::remove_edge_if(Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST с фрагментами · строки 3260–3267

```
3263 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(bidirectionalS) Graph;
3264 Операция — typedef parallel::detail::remove_out_edge_predicate<Graph, Predicate> Pred;
3266 Вызывает remove_edge_if(Pred(g, predicate), g.base())
```

<a id="sym-1661213"></a>

## boost::parallel::detail::remove_undirected_edge_predicate::remove_undirected_edge_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3283 · function

```
boost::parallel::detail::remove_undirected_edge_predicate::remove_undirected_edge_predicate(Graph & g,Predicate & predicate)
```

AST · строки 3283–3284

```
3284 Инициализирует — : g(g), predicate(predicate)
3284 Пустое тело функции.
```

<a id="sym-1661214"></a>

## boost::parallel::detail::remove_undirected_edge_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3286 · function

```
bool boost::parallel::detail::remove_undirected_edge_predicate::operator ()(const argument_type & e)
```

AST · строки 3286–3297

```
3288 Если (predicate(e))
3289   Если (source(e, g).owner != target(e, g).owner)
3290     Вызывает g.send_remove_edge_request(e)
3291   Если (target(e, g).owner == g.processor())
3292     Вызывает ::boost::detail::parallel::remove_in_edge(e, g, undirectedS())
3293   Если (source(e, g).owner == g.processor())
3294     Вызывает remove_edge(e.local, g.base())
3295   Возвращает true
3296 Иначе
3296   Возвращает false
```

<a id="sym-1661215"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3307 · function

```
void boost::remove_edge_if(Predicate predicate,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)& g)
```

AST с фрагментами · строки 3307–3314

```
3310 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE_CONFIG(undirectedS) Graph;
3311 Операция — typedef parallel::detail::remove_undirected_edge_predicate<Graph, Predicate> Pred;
3313 Вызывает graph_detail::erase_if(g.local_edges(), Pred(g, predicate))
```

<a id="sym-1661216"></a>

## boost::parallel::detail::always_true::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3326 · function

```
bool boost::parallel::detail::always_true::operator ()(const T &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3326–3326

```
3326 Возвращает true
```

<a id="sym-1661217"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3332 · function

```
void boost::clear_vertex(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST · строки 3332–3339

```
3337 Вызывает clear_out_edges(u, g)
3338 Вызывает clear_in_edges(u, g)
```

<a id="sym-1661218"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3343 · function

```
void boost::clear_vertex(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (undirectedS)& g)
```

AST · строки 3343–3349

```
3348 Вызывает remove_out_edge_if(u, parallel::detail::always_true(), g)
```

<a id="sym-1661219"></a>

## boost::clear_out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3358 · function

```
void boost::clear_out_edges(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (directedS)& g)
```

AST · строки 3358–3364

```
3362 Вызывает BOOST_ASSERT(u.owner == g.processor())
3363 Вызывает clear_out_edges(u.local, g.base())
```

<a id="sym-1661220"></a>

## boost::clear_out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3368 · function

```
void boost::clear_out_edges(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST · строки 3368–3374

```
3373 Вызывает remove_out_edge_if(u, parallel::detail::always_true(), g)
```

<a id="sym-1661221"></a>

## boost::clear_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3383 · function

```
void boost::clear_in_edges(typename PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE_CONFIG (bidirectionalS)& g)
```

AST · строки 3383–3389

```
3388 Вызывает remove_in_edge_if(u, parallel::detail::always_true(), g)
```

<a id="sym-1661222"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3398 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor boost::add_vertex(PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3398–3403

```
3400 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE graph_type;
3401 Объявляет — typename graph_type::vertex_property_type p;
3402 Возвращает add_vertex(p, g)
```

<a id="sym-1661223"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3407 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::lazy_add_vertex_with_property boost::add_vertex(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_property_type const & p,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3407–3413

```
3410 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE ::lazy_add_vertex_with_property lazy_add_vertex;
3412 Возвращает lazy_add_vertex(g, p)
```

<a id="sym-1661224"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3422 · function

```
void boost::remove_vertex(typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor u,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3422–3432

```
3425 Операция — typedef typename PBGL_DISTRIB_ADJLIST_TYPE::graph_type graph_type;
3426 Операция — typedef typename graph_type::named_graph_mixin named_graph_mixin;
3427 Вызывает BOOST_ASSERT(u.owner == g.processor())
3428 Вызывает static_cast<named_graph_mixin&>(static_cast<graph_type&>(g)) .removing_vertex(u, boost::graph_detail::iterator_stability(g.base().m_vertices))
3430 Вызывает g.distribution().clear()
3431 Вызывает remove_vertex(u.local, g.base())
```

<a id="sym-1661225"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3452 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,Property>::type boost::get(Property p,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3452–3468

```
3454 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE Graph;
3455 Операция — typedef typename property_map<Graph, Property>::type result_type;
3456 Операция — typedef typename property_traits<result_type>::value_type value_type;
3457 Операция — typedef typename property_reduce<Property>::template apply<value_type> reduce;
3460 Операция — typedef typename property_traits<result_type>::key_type descriptor;
3461 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
3462 Операция — typedef typename mpl::if_<is_same<descriptor, vertex_descriptor>, vertex_global_t, edge_global_t>::type global_map_t;
3466 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(p, g.base()), reduce())
```

<a id="sym-1661226"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3472 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,Property>::const_type boost::get(Property p,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3472–3488

```
3474 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE Graph;
3475 Операция — typedef typename property_map<Graph, Property>::const_type result_type;
3476 Операция — typedef typename property_traits<result_type>::value_type value_type;
3477 Операция — typedef typename property_reduce<Property>::template apply<value_type> reduce;
3480 Операция — typedef typename property_traits<result_type>::key_type descriptor;
3481 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
3482 Операция — typedef typename mpl::if_<is_same<descriptor, vertex_descriptor>, vertex_global_t, edge_global_t>::type global_map_t;
3486 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(p, g.base()), reduce())
```

<a id="sym-1661227"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3492 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_local_index_t>::type boost::get(vertex_local_index_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3492–3495

```
3494 Возвращает get(vertex_local_index, g.base())
```

<a id="sym-1661228"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3500 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_local_index_t>::const_type boost::get(vertex_local_index_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3500–3503

```
3502 Возвращает get(vertex_local_index, g.base())
```

<a id="sym-1661229"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3507 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_global_t>::const_type boost::get(vertex_global_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3507–3513

```
3509 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_global_t>::const_type result_type;
3512 Возвращает result_type()
```

<a id="sym-1661230"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3517 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_global_t>::const_type boost::get(vertex_global_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3517–3523

```
3519 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_global_t>::const_type result_type;
3522 Возвращает result_type()
```

<a id="sym-1661231"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3529 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_owner_t>::type boost::get(vertex_owner_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3529–3535

```
3531 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_owner_t>::type result_type;
3534 Возвращает result_type()
```

<a id="sym-1661232"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3541 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_owner_t>::const_type boost::get(vertex_owner_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3541–3547

```
3543 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_owner_t>::const_type result_type;
3546 Возвращает result_type()
```

<a id="sym-1661233"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3552 · function

```
processor_id_type boost::get(vertex_owner_t,PBGL_DISTRIB_ADJLIST_TYPE &,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v)
```

AST · строки 3552–3556

```
3555 Возвращает v.owner
```

<a id="sym-1661234"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3561 · function

```
processor_id_type boost::get(vertex_owner_t,const PBGL_DISTRIB_ADJLIST_TYPE &,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v)
```

AST · строки 3561–3565

```
3564 Возвращает v.owner
```

<a id="sym-1661235"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3571 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_local_t>::type boost::get(vertex_local_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3571–3577

```
3573 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_local_t>::type result_type;
3576 Возвращает result_type()
```

<a id="sym-1661236"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3583 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_local_t>::const_type boost::get(vertex_local_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3583–3589

```
3585 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, vertex_local_t>::const_type result_type;
3588 Возвращает result_type()
```

<a id="sym-1661237"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3594 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::local_vertex_descriptor boost::get(vertex_local_t,PBGL_DISTRIB_ADJLIST_TYPE &,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v)
```

AST · строки 3594–3598

```
3597 Возвращает v.local
```

<a id="sym-1661238"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3603 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::local_vertex_descriptor boost::get(vertex_local_t,const PBGL_DISTRIB_ADJLIST_TYPE &,typename PBGL_DISTRIB_ADJLIST_TYPE::vertex_descriptor v)
```

AST · строки 3603–3607

```
3606 Возвращает v.local
```

<a id="sym-1661239"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3612 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_global_t>::const_type boost::get(edge_global_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3612–3618

```
3614 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_global_t>::const_type result_type;
3617 Возвращает result_type()
```

<a id="sym-1661240"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3622 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_global_t>::const_type boost::get(edge_global_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3622–3628

```
3624 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_global_t>::const_type result_type;
3627 Возвращает result_type()
```

<a id="sym-1661241"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3632 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_owner_t>::type boost::get(edge_owner_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3632–3638

```
3634 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_owner_t>::type result_type;
3637 Возвращает result_type()
```

<a id="sym-1661242"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3642 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_owner_t>::const_type boost::get(edge_owner_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3642–3648

```
3644 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_owner_t>::const_type result_type;
3647 Возвращает result_type()
```

<a id="sym-1661243"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3652 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_local_t>::type boost::get(edge_local_t,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3652–3658

```
3654 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_local_t>::type result_type;
3657 Возвращает result_type()
```

<a id="sym-1661244"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3662 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,edge_local_t>::const_type boost::get(edge_local_t,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3662–3668

```
3664 Операция — typedef typename property_map< PBGL_DISTRIB_ADJLIST_TYPE, edge_local_t>::const_type result_type;
3667 Возвращает result_type()
```

<a id="sym-1661245"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3676 · function

```
property_traits<typename property_map<PBGL_DISTRIB_ADJLIST_TYPE,Property>::const_type>::value_type boost::get(Property p,const PBGL_DISTRIB_ADJLIST_TYPE & g,const Key & key)
```

AST · строки 3676–3682

```
3678 Если (owner(key) == process_id(g.process_group()))
3679   Возвращает get(p, g.base(), local(key))
3680 Иначе
3681   Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661246"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3687 · function

```
void boost::put(Property p,PBGL_DISTRIB_ADJLIST_TYPE & g,const Key & key,const Value & v)
```

AST · строки 3687–3693

```
3689 Если (owner(key) == process_id(g.process_group()))
3690   Вызывает put(p, g.base(), local(key), v)
3691 Иначе
3692   Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661247"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3697 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_index_t>::type boost::get(vertex_index_t vi,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3697–3704

```
3699 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE graph_type;
3700 Операция — typedef typename property_map<graph_type, vertex_index_t>::type result_type;
3702 Возвращает result_type(g.process_group(), get(vertex_global, g), get(vi, g.base()))
```

<a id="sym-1661248"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3708 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,vertex_index_t>::const_type boost::get(vertex_index_t vi,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3708–3715

```
3710 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE graph_type;
3711 Операция — typedef typename property_map<graph_type, vertex_index_t>::const_type result_type;
3713 Возвращает result_type(g.process_group(), get(vertex_global, g), get(vi, g.base()))
```

<a id="sym-1661249"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3734 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,T Bundle::* >::type boost::get(T Bundle::* p,PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST с фрагментами · строки 3734–3750

```
3736 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE Graph;
3737 Операция — typedef typename property_map<Graph, T Bundle::*>::type result_type;
3738 Операция — typedef typename property_traits<result_type>::value_type value_type;
3739 Операция — typedef typename property_reduce<T Bundle::*>::template apply<value_type> reduce;
3742 Операция — typedef typename property_traits<result_type>::key_type descriptor;
3743 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
3744 Операция — typedef typename mpl::if_<is_same<descriptor, vertex_descriptor>, vertex_global_t, edge_global_t>::type global_map_t;
3748 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(p, g.base()), reduce())
```

<a id="sym-1661250"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3754 · function

```
property_map<PBGL_DISTRIB_ADJLIST_TYPE,T Bundle::* >::const_type boost::get(T Bundle::* p,const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST с фрагментами · строки 3754–3770

```
3756 Операция — typedef PBGL_DISTRIB_ADJLIST_TYPE Graph;
3757 Операция — typedef typename property_map<Graph, T Bundle::*>::const_type result_type;
3758 Операция — typedef typename property_traits<result_type>::value_type value_type;
3759 Операция — typedef typename property_reduce<T Bundle::*>::template apply<value_type> reduce;
3762 Операция — typedef typename property_traits<result_type>::key_type descriptor;
3763 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
3764 Операция — typedef typename mpl::if_<is_same<descriptor, vertex_descriptor>, vertex_global_t, edge_global_t>::type global_map_t;
3768 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(p, g.base()), reduce())
```

<a id="sym-1661251"></a>

## boost::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3776 · function

```
void boost::synchronize(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

AST · строки 3776–3779

```
3778 Вызывает synchronize(g.process_group())
```

<a id="sym-1661252"></a>

## boost::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3783 · function

```
ProcessGroup boost::process_group(const PBGL_DISTRIB_ADJLIST_TYPE & g)
```

Возвращает результат g.process_group без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3783–3784

```
3784 Возвращает g.process_group()
```

<a id="sym-1661253"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3963 · function

```
std::size_t boost::hash::operator ()(argument_type const & x) const
```

AST · строки 3963–3968

```
3965 Объявляет — std::size_t hash = hash_value(x.owner);
3966 Вызывает hash_combine(hash, x.local)
3967 Возвращает hash
```

<a id="sym-1661254"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjacency_list.hpp, строка 3977 · function

```
std::size_t boost::hash::operator ()(argument_type const & x) const
```

AST · строки 3977–3982

```
3979 Объявляет — std::size_t hash = hash_value(x.owner());
3980 Вызывает hash_combine(hash, x.local)
3981 Возвращает hash
```

<a id="sym-1661255"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 25 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::setup_triggers()
```

AST · строки 25–45

```
27 Объявляет — using boost::graph::parallel::simple_trigger;
29 Вызывает simple_trigger(process_group_, msg_add_vertex_with_property, this, &adjacency_list::handle_add_vertex_with_property)
31 Вызывает simple_trigger(process_group_, msg_add_vertex_with_property_and_reply, this, &adjacency_list::handle_add_vertex_with_property_and_reply)
33 Вызывает simple_trigger(process_group_, msg_add_edge, this, &adjacency_list::handle_add_edge)
35 Вызывает simple_trigger(process_group_, msg_add_edge_with_reply, this, &adjacency_list::handle_add_edge_with_reply)
37 Вызывает simple_trigger(process_group_, msg_add_edge_with_property, this, &adjacency_list::handle_add_edge_with_property)
39 Вызывает simple_trigger(process_group_, msg_add_edge_with_property_and_reply, this, &adjacency_list::handle_add_edge_with_property_and_reply)
41 Вызывает simple_trigger(process_group_, msg_nonlocal_edge, this, &adjacency_list::handle_nonlocal_edge)
43 Вызывает simple_trigger(process_group_, msg_remove_edge, this, &adjacency_list::handle_remove_edge)
```

<a id="sym-1661256"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_vertex_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 50 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_vertex_with_property(int source,int tag,const vertex_property_type & data,trigger_receive_context)
```

AST · строки 50–59

```
54 Объявляет — vertex_descriptor v(this->processor(), add_vertex(this->build_vertex_property(data), this->base()));
57 Если (on_add_vertex)
58   Вызывает on_add_vertex(v, *this)
```

<a id="sym-1661257"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_vertex_with_property_and_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 64 · function

```
PBGL_DISTRIB_ADJLIST_TYPE::local_vertex_descriptor boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_vertex_with_property_and_reply(int source,int tag,const vertex_property_type & data,trigger_receive_context)
```

AST · строки 64–77

```
69 Объявляет — local_vertex_descriptor local_v = add_vertex(this->build_vertex_property(data), this->base());
72 Объявляет — vertex_descriptor v(processor(), local_v);
73 Если (on_add_vertex)
74   Вызывает on_add_vertex(v, *this)
76 Возвращает local_v
```

<a id="sym-1661258"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 82 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge(int source,int tag,const msg_add_edge_data & data,trigger_receive_context)
```

AST · строки 82–87

```
85 Вызывает add_edge(vertex_descriptor(processor(), data.source), data.target, *this)
```

<a id="sym-1661259"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 92 · function

```
boost::parallel::detail::untracked_pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_reply(int source,int tag,const msg_add_edge_data & data,trigger_receive_context)
```

AST · строки 92–98

```
95 Объявляет — std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor, bool> p = add_edge(vertex_descriptor(processor(), data.source),data.target, *this);
97 Возвращает p
```

<a id="sym-1661260"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 103 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_property(int source,int tag,const msg_add_edge_with_property_data & data,trigger_receive_context)
```

AST · строки 103–109

```
107 Вызывает add_edge(vertex_descriptor(processor(), data.source), data.target, data.get_property(), *this)
```

<a id="sym-1661261"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_property_and_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 114 · function

```
boost::parallel::detail::untracked_pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor,bool> boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_add_edge_with_property_and_reply(int source,int tag,const msg_add_edge_with_property_data & data,trigger_receive_context)
```

AST · строки 114–123

```
119 Объявляет — std::pair<typename PBGL_DISTRIB_ADJLIST_TYPE::edge_descriptor, bool> p = add_edge(vertex_descriptor(processor(), data.source), data.target, data.get_property(), *this);
122 Возвращает p
```

<a id="sym-1661262"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_nonlocal_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 128 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_nonlocal_edge(int source,int tag,const msg_nonlocal_edge_data & data,trigger_receive_context)
```

AST · строки 128–133

```
132 Вызывает add_remote_edge(data, source, directed_selector())
```

<a id="sym-1661263"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/handlers.hpp, строка 138 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::handle_remove_edge(int source,int tag,const msg_remove_edge_data & data,trigger_receive_context)
```

AST · строки 138–143

```
142 Вызывает remove_local_edge(data, source, directed_selector())
```

<a id="sym-1661264"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/initialize.hpp, строка 23 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize(EdgeIterator first,EdgeIterator last,vertices_size_type,const base_distribution_type & distribution,vecS)
```

AST · строки 23–39

```
27 Объявляет — process_id_type id = process_id(process_group_);
28 Цикл с условием — while (first != last)
29   Если ((process_id_type)distribution(first->first) == id)
30     Объявляет — vertex_descriptor source(id, distribution.local(first->first));
31     Объявляет — vertex_descriptor target(distribution(first->second), distribution.local(first->second));
33     Вызывает add_edge(source, target, *this)
35   Операция — ++first
38 Вызывает synchronize(process_group_)
```

<a id="sym-1661265"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/initialize.hpp, строка 45 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type,const base_distribution_type & distribution,vecS)
```

AST · строки 45–63

```
50 Объявляет — process_id_type id = process_id(process_group_);
51 Цикл с условием — while (first != last)
52   Если (static_cast<process_id_type>(distribution(first->first)) == id)
53     Объявляет — vertex_descriptor source(id, distribution.local(first->first));
54     Объявляет — vertex_descriptor target(distribution(first->second), distribution.local(first->second));
56     Вызывает add_edge(source, target, *ep_iter, *this)
58   Операция — ++first
59   Операция — ++ep_iter
62 Вызывает synchronize(process_group_)
```

<a id="sym-1661266"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/initialize.hpp, строка 70 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize(EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter,vertices_size_type n,const base_distribution_type & distribution,VertexListS)
```

AST с фрагментами · строки 70–194

```
75 Объявляет — using boost::parallel::inplace_all_to_all;
77 Операция — typedef vertices_size_type vertex_number_t;
78 Операция — typedef typename std::iterator_traits<EdgePropertyIterator>::value_type edge_property_init_t;
81 Операция — typedef std::pair<vertex_descriptor, vertex_number_t> st_pair;
83 Операция — typedef std::pair<st_pair, edge_property_init_t> delayed_edge_t;
85 Объявляет — process_group_type pg = process_group();
86 Объявляет — process_id_type id = process_id(pg);
89 Объявляет — std::vector<local_vertex_descriptor> index_to_vertex;
90 Вызывает index_to_vertex.reserve(num_vertices(*this))
91 Вызывает BGL_FORALL_VERTICES_T(v, base(), inherited)
92 Вызывает index_to_vertex.push_back(v)
95 Объявляет — std::vector<delayed_edge_t> delayed_edges;
97 Объявляет — std::vector<std::vector<vertex_number_t> > descriptor_requests;
98 Вызывает descriptor_requests.resize(num_processes(pg))
102 Цикл с условием — while (first != last)
103   Если (distribution(first->first) == id)
104     Если (distribution(first->second) != id)
104       Выходит из ближайшего цикла или switch — break;
105     Объявляет — vertex_descriptor source (id, index_to_vertex[distribution.local(first->first)]);
107     Объявляет — vertex_descriptor target (distribution(first->second), index_to_vertex[distribution.local(first->second)]);
110     Вызывает add_edge(source, target, *ep_iter, *this)
112   Операция — ++first
113   Операция — ++ep_iter
118 Цикл с условием — while (first != last)
119   Если (distribution(first->first) == id)
120     Объявляет — vertex_descriptor source (id, index_to_vertex[distribution.local(first->first)]);
122     Объявляет — process_id_type dest = distribution(first->second);
123     Если (dest != id)
124       Вызывает descriptor_requests[dest] .push_back(distribution.local(first->second))
127       Если (descriptor_requests[dest].size() > distribution.block_size(dest, n))
129         Вызывает std::sort(descriptor_requests[dest].begin(), descriptor_requests[dest].end())
131         Вызывает descriptor_requests[dest].erase( std::unique(descriptor_requests[dest].begin(), descriptor_requests[dest].end()), descriptor_requests[dest].end())
139     Вызывает delayed_edges.push_back (delayed_edge_t(st_pair(source, first->second), *ep_iter))
142   Операция — ++first
143   Операция — ++ep_iter
147 Цикл — for (process_id_type dest = 0; dest < num_processes(pg); ++dest)
148   Вызывает std::sort(descriptor_requests[dest].begin(), descriptor_requests[dest].end())
150   Вызывает descriptor_requests[dest].erase( std::unique(descriptor_requests[dest].begin(), descriptor_requests[dest].end()), descriptor_requests[dest].end())
157 Объявляет — std::vector<std::vector<vertex_number_t> > in_descriptor_requests;
158 Вызывает in_descriptor_requests.resize(num_processes(pg))
159 Вызывает inplace_all_to_all(pg, descriptor_requests, in_descriptor_requests)
162 Объявляет — std::vector<std::vector<local_vertex_descriptor> > descriptor_responses;
164 Вызывает descriptor_responses.resize(num_processes(pg))
165 Цикл — for (process_id_type dest = 0; dest < num_processes(pg); ++dest)
166   Цикл — for (std::size_t i = 0; i < in_descriptor_requests[dest].size(); ++i)
167     Объявляет — local_vertex_descriptor v = index_to_vertex[in_descriptor_requests[dest][i]];
169     Вызывает descriptor_responses[dest].push_back(v)
171   Вызывает in_descriptor_requests[dest].clear()
173 Вызывает in_descriptor_requests.clear()
174 Вызывает inplace_all_to_all(pg, descriptor_responses)
177 Цикл — for(typename std::vector<delayed_edge_t>::iterator i = delayed_edges.begin(); i != delayed_edges.end(); ++i)
179   Объявляет — process_id_type dest = distribution(i->first.second);
180   Объявляет — local_vertex_descriptor tgt_local;
181   Если (dest == id)
182     Записывает в tgt_local значение index_to_vertex[distribution.local(i->first.second)]
183   Иначе
184     Объявляет — std::vector<vertex_number_t>& requests = descriptor_requests[dest];
185     Объявляет — typename std::vector<vertex_number_t>::iterator pos = std::lower_bound(requests.begin(), requests.end(), distribution.local(i->first.second));
188     Записывает в tgt_local значение descriptor_responses[dest][pos - requests.begin()]
190   Вызывает add_edge(i->first.first, vertex_descriptor(dest, tgt_local), i->second, *this)
193 Вызывает synchronize(process_group_)
```

<a id="sym-1661267"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/initialize.hpp, строка 200 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::initialize(EdgeIterator first,EdgeIterator last,vertices_size_type n,const base_distribution_type & distribution,VertexListS)
```

AST с фрагментами · строки 200–315

```
204 Объявляет — using boost::parallel::inplace_all_to_all;
206 Операция — typedef vertices_size_type vertex_number_t;
208 Операция — typedef std::pair<vertex_descriptor, vertex_number_t> delayed_edge_t;
210 Объявляет — process_group_type pg = process_group();
211 Объявляет — process_id_type id = process_id(pg);
214 Объявляет — std::vector<local_vertex_descriptor> index_to_vertex;
215 Вызывает index_to_vertex.reserve(num_vertices(*this))
216 Вызывает BGL_FORALL_VERTICES_T(v, base(), inherited)
217 Вызывает index_to_vertex.push_back(v)
220 Объявляет — std::vector<delayed_edge_t> delayed_edges;
222 Объявляет — std::vector<std::vector<vertex_number_t> > descriptor_requests;
223 Вызывает descriptor_requests.resize(num_processes(pg))
227 Цикл с условием — while (first != last)
228   Если (distribution(first->first) == id)
229     Если (distribution(first->second) != id)
229       Выходит из ближайшего цикла или switch — break;
230     Объявляет — vertex_descriptor source (id, index_to_vertex[distribution.local(first->first)]);
232     Объявляет — vertex_descriptor target (distribution(first->second), index_to_vertex[distribution.local(first->second)]);
235     Вызывает add_edge(source, target, *this)
237   Операция — ++first
242 Цикл с условием — while (first != last)
243   Если (distribution(first->first) == id)
244     Объявляет — vertex_descriptor source (id, index_to_vertex[distribution.local(first->first)]);
246     Объявляет — process_id_type dest = distribution(first->second);
247     Если (dest != id)
248       Вызывает descriptor_requests[dest] .push_back(distribution.local(first->second))
251       Если (descriptor_requests[dest].size() > distribution.block_size(dest, n))
253         Вызывает std::sort(descriptor_requests[dest].begin(), descriptor_requests[dest].end())
255         Вызывает descriptor_requests[dest].erase( std::unique(descriptor_requests[dest].begin(), descriptor_requests[dest].end()), descriptor_requests[dest].end())
263     Вызывает delayed_edges.push_back(delayed_edge_t(source, first->second))
265   Операция — ++first
269 Цикл — for (process_id_type dest = 0; dest < num_processes(pg); ++dest)
270   Вызывает std::sort(descriptor_requests[dest].begin(), descriptor_requests[dest].end())
272   Вызывает descriptor_requests[dest].erase( std::unique(descriptor_requests[dest].begin(), descriptor_requests[dest].end()), descriptor_requests[dest].end())
279 Объявляет — std::vector<std::vector<vertex_number_t> > in_descriptor_requests;
280 Вызывает in_descriptor_requests.resize(num_processes(pg))
281 Вызывает inplace_all_to_all(pg, descriptor_requests, in_descriptor_requests)
284 Объявляет — std::vector<std::vector<local_vertex_descriptor> > descriptor_responses;
286 Вызывает descriptor_responses.resize(num_processes(pg))
287 Цикл — for (process_id_type dest = 0; dest < num_processes(pg); ++dest)
288   Цикл — for (std::size_t i = 0; i < in_descriptor_requests[dest].size(); ++i)
289     Объявляет — local_vertex_descriptor v = index_to_vertex[in_descriptor_requests[dest][i]];
291     Вызывает descriptor_responses[dest].push_back(v)
293   Вызывает in_descriptor_requests[dest].clear()
295 Вызывает in_descriptor_requests.clear()
296 Вызывает inplace_all_to_all(pg, descriptor_responses)
299 Цикл — for(typename std::vector<delayed_edge_t>::iterator i = delayed_edges.begin(); i != delayed_edges.end(); ++i)
301   Объявляет — process_id_type dest = distribution(i->second);
302   Объявляет — local_vertex_descriptor tgt_local;
303   Если (dest == id)
304     Записывает в tgt_local значение index_to_vertex[distribution.local(i->second)]
305   Иначе
306     Объявляет — std::vector<vertex_number_t>& requests = descriptor_requests[dest];
307     Объявляет — typename std::vector<vertex_number_t>::iterator pos = std::lower_bound(requests.begin(), requests.end(), distribution.local(i->second));
310     Записывает в tgt_local значение descriptor_responses[dest][pos - requests.begin()]
312   Вызывает add_edge(i->first, vertex_descriptor(dest, tgt_local), *this)
314 Вызывает synchronize(process_group_)
```

<a id="sym-1661268"></a>

## boost::detail::parallel::redistributed_descriptor::redistributed_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 33 · function

```
boost::detail::parallel::redistributed_descriptor::redistributed_descriptor()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1661269"></a>

## boost::detail::parallel::redistributed_descriptor::redistributed_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 35 · function

```
boost::detail::parallel::redistributed_descriptor::redistributed_descriptor(const Descriptor & v,const DescriptorProperty & p)
```

AST · строки 35–36

```
36 Инициализирует — : inherited(p), descriptor(v)
36 Пустое тело функции.
```

<a id="sym-1661270"></a>

## boost::detail::parallel::redistributed_descriptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 44 · function

```
void boost::detail::parallel::redistributed_descriptor::serialize(Archiver & ar,unsigned int)
```

AST · строки 44–48

```
46 Операция — ar & boost::serialization::base_object<inherited>(*this) & unsafe_serialize(descriptor)
```

<a id="sym-1661271"></a>

## boost::detail::parallel::target_migrated_t::target_migrated_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 58 · function

```
boost::detail::parallel::target_migrated_t::target_migrated_t(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 58–59

```
59 Инициализирует — : vertex_to_processor(vertex_to_processor), g(g)
59 Пустое тело функции.
```

<a id="sym-1661272"></a>

## boost::detail::parallel::target_migrated_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 61 · function

```
bool boost::detail::parallel::target_migrated_t::operator ()(Edge e) const
```

AST · строки 61–66

```
63 Операция — typedef global_descriptor<Vertex> DVertex;
64 Объявляет — processor_id_type owner = get(edge_target_processor_id, g, e);
65 Возвращает get(vertex_to_processor, DVertex(owner, target(e, g))) != owner
```

<a id="sym-1661273"></a>

## boost::detail::parallel::target_migrated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 75 · function

```
target_migrated_t<VertexProcessorMap,Graph> boost::detail::parallel::target_migrated(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 75–76

```
76 Возвращает target_migrated_t<VertexProcessorMap, Graph>(vertex_to_processor, g)
```

<a id="sym-1661274"></a>

## boost::detail::parallel::source_migrated_t::source_migrated_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 85 · function

```
boost::detail::parallel::source_migrated_t::source_migrated_t(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 85–86

```
86 Инициализирует — : vertex_to_processor(vertex_to_processor), g(g)
86 Пустое тело функции.
```

<a id="sym-1661275"></a>

## boost::detail::parallel::source_migrated_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 88 · function

```
bool boost::detail::parallel::source_migrated_t::operator ()(stored_in_edge<Edge> e) const
```

AST · строки 88–92

```
90 Возвращает get(vertex_to_processor, DVertex(e.source_processor, source(e.e, g))) != e.source_processor
```

<a id="sym-1661276"></a>

## boost::detail::parallel::source_migrated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 101 · function

```
source_migrated_t<VertexProcessorMap,Graph> boost::detail::parallel::source_migrated(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 101–102

```
102 Возвращает source_migrated_t<VertexProcessorMap, Graph>(vertex_to_processor, g)
```

<a id="sym-1661277"></a>

## boost::detail::parallel::source_or_target_migrated_t::source_or_target_migrated_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 110 · function

```
boost::detail::parallel::source_or_target_migrated_t::source_or_target_migrated_t(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 110–112

```
112 Инициализирует — : vertex_to_processor(vertex_to_processor), g(g)
112 Пустое тело функции.
```

<a id="sym-1661278"></a>

## boost::detail::parallel::source_or_target_migrated_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 114 · function

```
bool boost::detail::parallel::source_or_target_migrated_t::operator ()(Edge e) const
```

AST · строки 114–118

```
116 Возвращает get(vertex_to_processor, source(e, g)) != source(e, g).owner || get(vertex_to_processor, target(e, g)) != target(e, g).owner
```

<a id="sym-1661279"></a>

## boost::detail::parallel::source_or_target_migrated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 127 · function

```
source_or_target_migrated_t<VertexProcessorMap,Graph> boost::detail::parallel::source_or_target_migrated(VertexProcessorMap vertex_to_processor,const Graph & g)
```

AST · строки 127–132

```
130 Операция — typedef source_or_target_migrated_t<VertexProcessorMap, Graph> result_type;
131 Возвращает result_type(vertex_to_processor, g)
```

<a id="sym-1661280"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::request_in_neighbors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 140 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::request_in_neighbors(vertex_descriptor v,VertexProcessorMap vertex_to_processor,bidirectionalS)
```

AST с фрагментами · строки 140–146

```
144 Вызывает BGL_FORALL_INEDGES_T(v, e, *this, graph_type)
145 Вызывает request(vertex_to_processor, source(e, *this))
```

<a id="sym-1661281"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::remove_migrated_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 152 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::remove_migrated_in_edges(vertex_descriptor v,VertexProcessorMap vertex_to_processor,bidirectionalS)
```

AST · строки 152–158

```
156 Вызывает graph_detail::erase_if(get(vertex_in_edges, base())[v.local], source_migrated(vertex_to_processor, base()))
```

<a id="sym-1661282"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::redistribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/redistribute.hpp, строка 164 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::redistribute(VertexProcessorMap vertex_to_processor)
```

AST с фрагментами · строки 164–390

```
166 Объявляет — using boost::parallel::inplace_all_to_all;
171 Объявляет — const bool has_stable_descriptors = is_same<typename config_type::vertex_list_selector, listS>::value || is_same<typename config_type::vertex_list_selector, setS>::value || is_same<typename config_type::vertex_list_selector, multisetS>::value;
176 Операция — typedef detail::parallel::redistributed_descriptor<vertex_descriptor, vertex_property_type> redistributed_vertex;
179 Операция — typedef detail::parallel::redistributed_descriptor<edge_descriptor, edge_property_type> redistributed_edge;
183 Объявляет — vertex_iterator vi, vi_end;
184 Объявляет — edge_iterator ei, ei_end;
186 Объявляет — process_group_type pg = process_group();
191 Вызывает synchronize(process_group_)
194 Вызывает vertex_to_processor.set_max_ghost_cells(0)
196 Объявляет — process_id_type p = num_processes(pg);
200 Объявляет — std::vector<std::vector<redistributed_vertex> > redistributed_vertices(p);
201 Объявляет — std::vector<std::vector<redistributed_edge> > redistributed_edges(p);
205 Цикл — for (boost::tie(vi, vi_end) = vertices(*this); vi != vi_end; ++vi)
206   Если (!has_stable_descriptors || get(vertex_to_processor, *vi) != vi->owner)
208     Вызывает redistributed_vertices[get(vertex_to_processor, *vi)] .push_back(redistributed_vertex(*vi, get(vertex_all_t(), base(), vi->local)))
216   Если (has_stable_descriptors)
217     Вызывает BGL_FORALL_OUTEDGES_T(*vi, e, *this, graph_type)
218     Вызывает request(vertex_to_processor, target(e, *this))
219     Вызывает request_in_neighbors(*vi, vertex_to_processor, directed_selector())
223 Вызывает inplace_all_to_all(pg, redistributed_vertices)
227 Если (has_stable_descriptors)
228   Вызывает synchronize(vertex_to_processor)
232 Цикл — for (boost::tie(ei, ei_end) = edges(*this); ei != ei_end; ++ei)
233   Объявляет — vertex_descriptor src = source(*ei, *this);
234   Объявляет — vertex_descriptor tgt = target(*ei, *this);
235   Если (!has_stable_descriptors || get(vertex_to_processor, src) != src.owner || get(vertex_to_processor, tgt) != tgt.owner)
238     Вызывает redistributed_edges[get(vertex_to_processor, source(*ei, *this))] .push_back(redistributed_edge(*ei, split_edge_property(get(edge_all_t(), base(), ei->local))))
242 Вызывает inplace_all_to_all(pg, redistributed_edges)
249 Объявляет — std::map<vertex_descriptor, vertex_descriptor> old_to_new_vertex_map;
251 Если (has_stable_descriptors)
257   Вызывает BGL_FORALL_VERTICES_T(v, *this, graph_type)
258   Если (get(vertex_to_processor, v) != v.owner)
259     Вызывает clear_out_edges(v.local, base())
260     Вызывает clear_in_edges_local(v, directed_selector())
261   Иначе
262     Вызывает remove_out_edge_if(v.local, target_migrated(vertex_to_processor, base()), base())
265     Вызывает remove_migrated_in_edges(v, vertex_to_processor, directed_selector())
271   Вызывает graph_detail::erase_if(local_edges_, source_or_target_migrated(vertex_to_processor, *this))
275   Цикл — for (boost::tie(vi, vi_end) = vertices(*this); vi != vi_end; /* in loop */)
276     Если (get(vertex_to_processor, *vi) != vi->owner)
277       Вызывает remove_vertex((*vi++).local, base())
278     Иначе
280       Записывает в old_to_new_vertex_map[*vi] значение *vi
281       Операция — ++vi
284 Иначе
286   Вызывает clear()
293 Операция — typedef std::pair<vertex_descriptor, vertex_descriptor> mapping_pair;
294 Объявляет — std::vector<std::vector<mapping_pair> > mappings(p);
296 Цикл — for (process_id_type src = 0; src < p; ++src)
297   Цикл — for (typename std::vector<redistributed_vertex>::iterator vi = redistributed_vertices[src].begin(); vi != redistributed_vertices[src].end(); ++vi)
300     Объявляет — vertex_descriptor new_vertex = add_vertex(vi->get_property(), *this);
302     Записывает в old_to_new_vertex_map[vi->descriptor] значение new_vertex
303     Вызывает mappings[vi->descriptor.owner].push_back(mapping_pair(vi->descriptor, new_vertex))
307   Вызывает redistributed_vertices[src].clear()
310 Вызывает inplace_all_to_all(pg, mappings)
313 Цикл — for (process_id_type src = 0; src < p; ++src)
314   Вызывает old_to_new_vertex_map.insert(mappings[src].begin(), mappings[src].end())
325 Объявляет — std::vector<std::vector<vertex_descriptor> > vertex_map_requests(p);
326 Объявляет — std::vector<std::vector<vertex_descriptor> > vertex_map_responses(p);
331 Цикл — for (process_id_type src = 0; src < p; ++src)
332   Цикл — for (typename std::vector<redistributed_edge>::iterator ei = redistributed_edges[src].begin(); ei != redistributed_edges[src].end(); ++ei)
335     Объявляет — vertex_descriptor need_vertex = target(ei->descriptor, *this);
336     Если (old_to_new_vertex_map.find(need_vertex) == old_to_new_vertex_map.end())
339       Записывает в old_to_new_vertex_map[need_vertex] значение need_vertex
340       Вызывает vertex_map_requests[need_vertex.owner].push_back(need_vertex)
343 Вызывает inplace_all_to_all(pg, vertex_map_requests, vertex_map_responses)
350 Цикл — for (process_id_type src = 0; src < p; ++src)
351   Цикл — for (typename std::vector<vertex_descriptor>::iterator vi = vertex_map_responses[src].begin(); vi != vertex_map_responses[src].end(); ++vi)
354     Записывает в *vi значение old_to_new_vertex_map[*vi]
355 Вызывает inplace_all_to_all(pg, vertex_map_responses)
359 Цикл — for (process_id_type src = 0; src < p; ++src)
360   Операция — typedef typename std::vector<vertex_descriptor>::size_type size_type;
361   Цикл — for (size_type i = 0; i < vertex_map_requests[src].size(); ++i)
362     Записывает в old_to_new_vertex_map[vertex_map_requests[src][i]] значение vertex_map_responses[src][i]
369 Цикл — for (process_id_type src = 0; src < p; ++src)
370   Цикл — for (typename std::vector<redistributed_edge>::iterator ei = redistributed_edges[src].begin(); ei != redistributed_edges[src].end(); ++ei)
373     Вызывает add_edge(old_to_new_vertex_map[source(ei->descriptor, *this)], old_to_new_vertex_map[target(ei->descriptor, *this)], ei->get_property(), *this)
379   Вызывает redistributed_edges[src].clear()
384 Вызывает synchronize(process_group_)
386 Вызывает this->distribution().clear()
388 Вызывает detail::parallel::maybe_initialize_vertex_indices(vertices(base()), get(vertex_index, base()))
```

<a id="sym-1661283"></a>

## boost::detail::parallel::serializable_local_descriptor::serializable_local_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 29 · function

```
boost::detail::parallel::serializable_local_descriptor::serializable_local_descriptor()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1661284"></a>

## boost::detail::parallel::serializable_local_descriptor::serializable_local_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 32 · function

```
boost::detail::parallel::serializable_local_descriptor::serializable_local_descriptor(Local local)
```

AST · строки 32–34

```
33 Инициализирует — : local(local)
34 Пустое тело функции.
```

<a id="sym-1661285"></a>

## boost::detail::parallel::serializable_local_descriptor::operator Local const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 36 · function

```
boost::detail::parallel::serializable_local_descriptor::operator Local const&() const
```

Границы Ctags · строки 36–39

```
38 Возвращает local
```

<a id="sym-1661286"></a>

## boost::detail::parallel::serializable_local_descriptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 41 · function

```
bool boost::detail::parallel::serializable_local_descriptor::operator ==(serializable_local_descriptor const & other) const
```

Результат определяет оператор == для левого операнда local и правого операнда other.local.

AST · строки 41–44

```
43 Возвращает local == other.local
```

<a id="sym-1661287"></a>

## boost::detail::parallel::serializable_local_descriptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 46 · function

```
bool boost::detail::parallel::serializable_local_descriptor::operator <(serializable_local_descriptor const & other) const
```

Результат определяет оператор < для левого операнда local и правого операнда other.local.

AST · строки 46–49

```
48 Возвращает local < other.local
```

<a id="sym-1661288"></a>

## boost::detail::parallel::serializable_local_descriptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 52 · function

```
void boost::detail::parallel::serializable_local_descriptor::serialize(Archive & ar,const unsigned int)
```

AST · строки 52–55

```
54 Объявляет — ar & unsafe_serialize(local);
```

<a id="sym-1661289"></a>

## boost::detail::parallel::pending_edge::pending_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 63 · function

```
boost::detail::parallel::pending_edge::pending_edge(Vertex source,Vertex target,Properties properties,void * property_ptr)
```

AST · строки 63–71

```
67 Инициализирует — : source(source) , target(target) , properties(properties) , property_ptr(property_ptr)
71 Пустое тело функции.
```

<a id="sym-1661290"></a>

## boost::detail::parallel::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 79 · function

```
bool boost::detail::parallel::is_digit(char c)
```

AST · строки 79–82

```
81 Возвращает std::isdigit(c) != 0
```

<a id="sym-1661291"></a>

## boost::detail::parallel::available_process_files

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 85 · function

```
std::vector<int> boost::detail::parallel::available_process_files(std::string const & filename)
```

AST · строки 85–106

```
87 Если (!filesystem::exists(filename))
88   Возвращает std::vector<int>()
90 Объявляет — std::vector<int> result;
92 Цикл — for (filesystem::directory_iterator i(filename), end; i != end; ++i)
94   Если (!filesystem::is_regular(*i))
95     Вызывает boost::throw_exception(std::runtime_error("directory contains non-regular entries"))
97   Объявляет — std::string process_name = i->path().filename().string();
98   Цикл — for (std::string::size_type i = 0; i < process_name.size(); ++i)
99     Если (!is_digit(process_name[i]))
100       Вызывает boost::throw_exception(std::runtime_error("directory contains files with invalid names"))
102   Вызывает result.push_back(boost::lexical_cast<int>(process_name))
105 Возвращает result
```

<a id="sym-1661292"></a>

## boost::detail::parallel::maybe_load_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 109 · function

```
void boost::detail::parallel::maybe_load_properties(Archive & ar,char const * name,property<Tag,T,Base> & properties)
```

AST · строки 109–114

```
112 Операция — ar >> serialization::make_nvp(name, get_property_value(properties, Tag()))
113 Вызывает maybe_load_properties(ar, name, static_cast<Base&>(properties))
```

<a id="sym-1661293"></a>

## boost::detail::parallel::maybe_load_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 117 · function

```
void boost::detail::parallel::maybe_load_properties(Archive &,char const *,no_property &)
```

AST · строки 117–119

```
119 Пустое тело функции.
```

<a id="sym-1661294"></a>

## boost::detail::parallel::maybe_load_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 122 · function

```
void boost::detail::parallel::maybe_load_properties(Archive & ar,char const * name,Bundle & bundle)
```

AST · строки 122–128

```
125 Операция — ar >> serialization::make_nvp(name, bundle)
126 Объявляет — no_property prop;
127 Вызывает maybe_load_properties(ar, name, prop)
```

<a id="sym-1661295"></a>

## boost::detail::parallel::graph_loader::graph_loader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 155 · function

```
boost::detail::parallel::graph_loader::graph_loader(Graph & g,Archive & ar)
```

AST · строки 155–168

```
156 Инициализирует — : m_g(g) , m_ar(ar) , m_pg(g.process_group()) , m_requested_vertices(num_processes(m_pg)) , m_remote_vertices(num_processes(m_pg)) , m_property_ptrs(num_processes(m_pg))
163 Вызывает g.clear()
164 Вызывает load_prefix()
165 Вызывает load_vertices()
166 Вызывает load_edges()
167 Операция — ar >> make_nvp("distribution", m_g.distribution())
```

<a id="sym-1661296"></a>

## boost::detail::parallel::graph_loader::pending_in_edge::pending_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 173 · function

```
boost::detail::parallel::graph_loader::pending_in_edge::pending_in_edge(vertex_descriptor u,vertex_descriptor v,void * property_ptr)
```

AST · строки 173–179

```
176 Инициализирует — : u(u) , v(v) , property_ptr(property_ptr)
179 Пустое тело функции.
```

<a id="sym-1661297"></a>

## boost::detail::parallel::graph_loader::is_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 186 · function

```
bool boost::detail::parallel::graph_loader::is_root() const
```

AST · строки 186–189

```
188 Возвращает process_id(m_pg) == 0
```

<a id="sym-1661298"></a>

## boost::detail::parallel::graph_loader::make_nvp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 192 · function

```
serialization::nvp<T> const boost::detail::parallel::graph_loader::make_nvp(char const * name,T & value) const
```

AST · строки 192–195

```
194 Возвращает serialization::nvp<T>(name, value)
```

<a id="sym-1661299"></a>

## boost::detail::parallel::graph_loader::load_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 197 · prototype

```
void boost::detail::parallel::graph_loader::load_prefix()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661326)

<a id="sym-1661300"></a>

## boost::detail::parallel::graph_loader::load_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 198 · prototype

```
void boost::detail::parallel::graph_loader::load_vertices()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661327)

<a id="sym-1661301"></a>

## boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 201 · prototype

```
void boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex(Anything)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661328)

<a id="sym-1661302"></a>

## boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 202 · prototype

```
void boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex(vecS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661329)

<a id="sym-1661303"></a>

## boost::detail::parallel::graph_loader::load_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 204 · prototype

```
void boost::detail::parallel::graph_loader::load_edges()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661330)

<a id="sym-1661304"></a>

## boost::detail::parallel::graph_loader::load_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 205 · prototype

```
void boost::detail::parallel::graph_loader::load_in_edges(bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661331)

<a id="sym-1661305"></a>

## boost::detail::parallel::graph_loader::load_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 206 · prototype

```
void boost::detail::parallel::graph_loader::load_in_edges(directedS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661332)

<a id="sym-1661306"></a>

## boost::detail::parallel::graph_loader::add_pending_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 207 · prototype

```
void boost::detail::parallel::graph_loader::add_pending_in_edge(vertex_descriptor u,vertex_descriptor v,void * property_ptr,vecS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661333)

<a id="sym-1661307"></a>

## boost::detail::parallel::graph_loader::add_pending_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 210 · prototype

```
void boost::detail::parallel::graph_loader::add_pending_in_edge(vertex_descriptor u,vertex_descriptor v,void * property_ptr,Anything)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661334)

<a id="sym-1661308"></a>

## boost::detail::parallel::graph_loader::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 213 · prototype

```
void boost::detail::parallel::graph_loader::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & property,void * property_ptr,Anything)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661335)

<a id="sym-1661309"></a>

## boost::detail::parallel::graph_loader::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 216 · prototype

```
void boost::detail::parallel::graph_loader::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & property,void * property_ptr,vecS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661338)

<a id="sym-1661310"></a>

## boost::detail::parallel::graph_loader::add_remote_vertex_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 219 · prototype

```
void boost::detail::parallel::graph_loader::add_remote_vertex_request(vertex_descriptor u,vertex_descriptor v,directedS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661336)

<a id="sym-1661311"></a>

## boost::detail::parallel::graph_loader::add_remote_vertex_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 221 · prototype

```
void boost::detail::parallel::graph_loader::add_remote_vertex_request(vertex_descriptor u,vertex_descriptor v,bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661337)

<a id="sym-1661312"></a>

## boost::detail::parallel::graph_loader::add_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 223 · prototype

```
void boost::detail::parallel::graph_loader::add_in_edge(edge_descriptor const &,void *,directedS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661339)

<a id="sym-1661313"></a>

## boost::detail::parallel::graph_loader::add_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 225 · prototype

```
void boost::detail::parallel::graph_loader::add_in_edge(edge_descriptor const & edge,void * old_property_ptr,bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661340)

<a id="sym-1661314"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 228 · prototype

```
void boost::detail::parallel::graph_loader::resolve_remote_vertices(directedS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661342)

<a id="sym-1661315"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 229 · prototype

```
void boost::detail::parallel::graph_loader::resolve_remote_vertices(bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661343)

<a id="sym-1661316"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 230 · prototype

```
vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661348)

<a id="sym-1661317"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 231 · prototype

```
vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u,vecS) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661349)

<a id="sym-1661318"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 233 · prototype

```
vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u,Anything) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661350)

<a id="sym-1661319"></a>

## boost::detail::parallel::graph_loader::resolve_property_ptrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 235 · prototype

```
void boost::detail::parallel::graph_loader::resolve_property_ptrs()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661341)

<a id="sym-1661320"></a>

## boost::detail::parallel::graph_loader::commit_pending_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 237 · prototype

```
void boost::detail::parallel::graph_loader::commit_pending_edges(vecS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661344)

<a id="sym-1661321"></a>

## boost::detail::parallel::graph_loader::commit_pending_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 239 · prototype

```
void boost::detail::parallel::graph_loader::commit_pending_edges(Anything)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661345)

<a id="sym-1661322"></a>

## boost::detail::parallel::graph_loader::commit_pending_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 240 · prototype

```
void boost::detail::parallel::graph_loader::commit_pending_in_edges(directedS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661346)

<a id="sym-1661323"></a>

## boost::detail::parallel::graph_loader::commit_pending_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 241 · prototype

```
void boost::detail::parallel::graph_loader::commit_pending_in_edges(bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661347)

<a id="sym-1661324"></a>

## boost::detail::parallel::graph_loader::maybe_load_property_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 243 · function

```
void * boost::detail::parallel::graph_loader::maybe_load_property_ptr(directedS)
```

AST · строки 243–243

```
243 Возвращает 0
```

<a id="sym-1661325"></a>

## boost::detail::parallel::graph_loader::maybe_load_property_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 244 · prototype

```
void * boost::detail::parallel::graph_loader::maybe_load_property_ptr(bidirectionalS)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661351)

<a id="sym-1661326"></a>

## boost::detail::parallel::graph_loader::load_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 279 · function

```
void boost::detail::parallel::graph_loader::load_prefix()
```

AST · строки 279–319

```
281 Объявляет — typename process_group_type::process_size_type num_processes_;
282 Операция — m_ar >> make_nvp("num_processes", num_processes_)
284 Если (num_processes_ != num_processes(m_pg))
285   Вызывает boost::throw_exception(std::runtime_error("number of processes mismatch"))
287 Объявляет — process_id_type old_id;
288 Операция — m_ar >> make_nvp("id", old_id)
290 Объявляет — std::vector<typename Graph::distribution_type::size_type> mapping;
291 Операция — m_ar >> make_nvp("mapping", mapping)
294 Объявляет — std::vector<process_id_type> old_ids;
295 Вызывает all_gather(m_pg, &old_id, &old_id+1, old_ids)
297 Вызывает m_id_mapping.resize(num_processes(m_pg), -1)
299 Цикл — for (process_id_type i = 0; i < num_processes(m_pg); ++i)
301   Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
302     Если (is_root())
303       Операция — std::cout << i << " used to be " << old_ids[i] << "\n"
305   Вызывает BOOST_ASSERT(m_id_mapping[old_ids[i]] == -1)
306   Записывает в m_id_mapping[old_ids[i]] значение i
309 Объявляет — std::vector<typename Graph::distribution_type::size_type> new_mapping( mapping.size());
312 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
314   Записывает в new_mapping[mapping[old_ids[i]]] значение i
317 Вызывает m_g.distribution().assign_mapping( new_mapping.begin(), new_mapping.end())
```

<a id="sym-1661327"></a>

## boost::detail::parallel::graph_loader::load_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 322 · function

```
void boost::detail::parallel::graph_loader::load_vertices()
```

AST · строки 322–336

```
324 Объявляет — int V;
325 Операция — m_ar >> BOOST_SERIALIZATION_NVP(V)
327 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
328   Если (is_root())
329     Операция — std::cout << "Loading vertices\n"
332 Цикл — for (int i = 0; i < V; ++i)
334   Вызывает maybe_load_and_store_local_vertex(vertex_list_selector())
```

<a id="sym-1661328"></a>

## boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 340 · function

```
void boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex(Anything)
```

AST · строки 340–360

```
343 Объявляет — local_vertex_descriptor local;
344 Операция — m_ar >> make_nvp("local", unsafe_serialize(local))
347 Объявляет — vertex_property_type property;
348 Вызывает detail::parallel::maybe_load_properties(m_ar, "vertex_property", property)
352 Объявляет — vertex_descriptor v(process_id(m_pg), add_vertex(property, m_g.base()));
354 Если (m_g.on_add_vertex)
355   Вызывает m_g.on_add_vertex(v, m_g)
359 Записывает в m_local_vertices[local] значение v.local
```

<a id="sym-1661329"></a>

## boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 363 · function

```
void boost::detail::parallel::graph_loader::maybe_load_and_store_local_vertex(vecS)
```

AST · строки 363–377

```
366 Объявляет — vertex_property_type property;
367 Вызывает detail::parallel::maybe_load_properties(m_ar, "vertex_property", property)
371 Объявляет — vertex_descriptor v(process_id(m_pg), add_vertex(m_g.build_vertex_property(property), m_g.base()));
375 Если (m_g.on_add_vertex)
376   Вызывает m_g.on_add_vertex(v, m_g)
```

<a id="sym-1661330"></a>

## boost::detail::parallel::graph_loader::load_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 380 · function

```
void boost::detail::parallel::graph_loader::load_edges()
```

AST · строки 380–415

```
382 Объявляет — int E;
383 Операция — m_ar >> BOOST_SERIALIZATION_NVP(E)
385 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
386   Если (is_root())
387     Операция — std::cout << "Loading edges\n"
390 Цикл — for (int i = 0; i < E; ++i)
392   Объявляет — local_vertex_descriptor local_src;
393   Объявляет — process_id_type target_owner;
394   Объявляет — local_vertex_descriptor local_tgt;
396   Операция — m_ar >> make_nvp("source", unsafe_serialize(local_src))
397   Операция — m_ar >> make_nvp("target_owner", target_owner)
398   Операция — m_ar >> make_nvp("target", unsafe_serialize(local_tgt))
400   Объявляет — process_id_type new_src_owner = process_id(m_pg);
401   Объявляет — process_id_type new_tgt_owner = m_id_mapping[target_owner];
403   Объявляет — vertex_descriptor source(new_src_owner, local_src);
404   Объявляет — vertex_descriptor target(new_tgt_owner, local_tgt);
406   Объявляет — edge_property_type properties;
407   Вызывает detail::parallel::maybe_load_properties(m_ar, "edge_property", properties)
409   Объявляет — void* property_ptr = maybe_load_property_ptr(directed_selector());
410   Вызывает add_edge(source, target, properties, property_ptr, vertex_list_selector())
413 Вызывает load_in_edges(directed_selector())
414 Вызывает commit_pending_edges(vertex_list_selector())
```

<a id="sym-1661331"></a>

## boost::detail::parallel::graph_loader::load_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 418 · function

```
void boost::detail::parallel::graph_loader::load_in_edges(bidirectionalS)
```

AST · строки 418–447

```
420 Объявляет — std::size_t I;
421 Операция — m_ar >> BOOST_SERIALIZATION_NVP(I)
423 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
424   Если (is_root())
425     Операция — std::cout << "Loading in-edges\n"
428 Цикл — for (int i = 0; i < I; ++i)
430   Объявляет — process_id_type src_owner;
431   Объявляет — local_vertex_descriptor local_src;
432   Объявляет — local_vertex_descriptor local_target;
433   Объявляет — void* property_ptr;
435   Операция — m_ar >> make_nvp("src_owner", src_owner)
436   Операция — m_ar >> make_nvp("source", unsafe_serialize(local_src))
437   Операция — m_ar >> make_nvp("target", unsafe_serialize(local_target))
438   Операция — m_ar >> make_nvp("property_ptr", unsafe_serialize(property_ptr))
440   Записывает в src_owner значение m_id_mapping[src_owner]
442   Объявляет — vertex_descriptor u(src_owner, local_src);
443   Объявляет — vertex_descriptor v(process_id(m_pg), local_target);
445   Вызывает add_pending_in_edge(u, v, property_ptr, vertex_list_selector())
```

<a id="sym-1661332"></a>

## boost::detail::parallel::graph_loader::load_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 450 · function

```
void boost::detail::parallel::graph_loader::load_in_edges(directedS)
```

AST · строки 450–451

```
451 Пустое тело функции.
```

<a id="sym-1661333"></a>

## boost::detail::parallel::graph_loader::add_pending_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 454 · function

```
void boost::detail::parallel::graph_loader::add_pending_in_edge(vertex_descriptor u,vertex_descriptor v,void * property_ptr,vecS)
```

AST · строки 454–458

```
457 Вызывает m_pending_in_edges.push_back(pending_in_edge(u,v,property_ptr))
```

<a id="sym-1661334"></a>

## boost::detail::parallel::graph_loader::add_pending_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 462 · function

```
void boost::detail::parallel::graph_loader::add_pending_in_edge(vertex_descriptor u,vertex_descriptor v,void * property_ptr,Anything)
```

AST · строки 462–469

```
467 Вызывает m_pending_in_edges.push_back(pending_in_edge(u,v,property_ptr))
468 Вызывает add_remote_vertex_request(v, u, bidirectionalS())
```

<a id="sym-1661335"></a>

## boost::detail::parallel::graph_loader::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 473 · function

```
void boost::detail::parallel::graph_loader::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & property,void * property_ptr,Anything)
```

AST · строки 473–479

```
477 Вызывает m_pending_edges.push_back(pending_edge_type(u, v, property, property_ptr))
478 Вызывает add_remote_vertex_request(u, v, directed_selector())
```

<a id="sym-1661336"></a>

## boost::detail::parallel::graph_loader::add_remote_vertex_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 482 · function

```
void boost::detail::parallel::graph_loader::add_remote_vertex_request(vertex_descriptor u,vertex_descriptor v,directedS)
```

AST · строки 482–487

```
486 Вызывает m_requested_vertices[owner(v)].push_back(local(v))
```

<a id="sym-1661337"></a>

## boost::detail::parallel::graph_loader::add_remote_vertex_request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 490 · function

```
void boost::detail::parallel::graph_loader::add_remote_vertex_request(vertex_descriptor u,vertex_descriptor v,bidirectionalS)
```

AST · строки 490–502

```
497 Если (owner(v) != m_g.processor())
499   Вызывает m_remote_vertices[owner(v)].push_back(local(u))
500   Вызывает m_requested_vertices[owner(v)].push_back(local(v))
```

<a id="sym-1661338"></a>

## boost::detail::parallel::graph_loader::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 505 · function

```
void boost::detail::parallel::graph_loader::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & property,void * property_ptr,vecS)
```

AST · строки 505–522

```
509 Объявляет — std::pair<local_edge_descriptor, bool> inserted = detail::parallel::add_local_edge( local(u), local(v) , m_g.build_edge_property(property), m_g.base());
513 Вызывает BOOST_ASSERT(inserted.second)
514 Вызывает put(edge_target_processor_id, m_g.base(), inserted.first, owner(v))
516 Объявляет — edge_descriptor e(owner(u), owner(v), true, inserted.first);
518 Если (inserted.second && m_g.on_add_edge)
519   Вызывает m_g.on_add_edge(e, m_g)
521 Вызывает add_in_edge(e, property_ptr, directed_selector())
```

<a id="sym-1661339"></a>

## boost::detail::parallel::graph_loader::add_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 525 · function

```
void boost::detail::parallel::graph_loader::add_in_edge(edge_descriptor const &,void *,directedS)
```

AST · строки 525–527

```
527 Пустое тело функции.
```

<a id="sym-1661340"></a>

## boost::detail::parallel::graph_loader::add_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 530 · function

```
void boost::detail::parallel::graph_loader::add_in_edge(edge_descriptor const & edge,void * old_property_ptr,bidirectionalS)
```

AST · строки 530–554

```
533 Если (owner(target(edge, m_g)) == m_g.processor())
535   Объявляет — detail::parallel::stored_in_edge<local_edge_descriptor> e(m_g.processor(), local(edge));
537   Вызывает boost::graph_detail::push(get( vertex_in_edges, m_g.base())[local(target(edge, m_g))], e)
540 Иначе
550   Объявляет — void* property_ptr = local(edge).get_property();
551   Вызывает m_property_ptrs[owner(target(edge, m_g))].push_back( unsafe_pair<void*,void*>(old_property_ptr, property_ptr))
```

<a id="sym-1661341"></a>

## boost::detail::parallel::graph_loader::resolve_property_ptrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 557 · function

```
void boost::detail::parallel::graph_loader::resolve_property_ptrs()
```

AST · строки 557–571

```
559 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
560   Если (is_root())
561     Операция — std::cout << "Resolving property pointers\n"
564 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
566   Вызывает std::sort( m_property_ptrs[i].begin(), m_property_ptrs[i].end())
570 Вызывает boost::parallel::inplace_all_to_all(m_pg, m_property_ptrs)
```

<a id="sym-1661342"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 574 · function

```
void boost::detail::parallel::graph_loader::resolve_remote_vertices(directedS)
```

AST · строки 574–593

```
576 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
578   Вызывает std::sort(m_requested_vertices[i].begin(), m_requested_vertices[i].end())
581 Вызывает boost::parallel::inplace_all_to_all( m_pg, m_requested_vertices, m_remote_vertices)
584 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
586   Вложенное определение — BOOST_FOREACH(serializable_vertex_descriptor& u, m_remote_vertices[i])
592 Вызывает boost::parallel::inplace_all_to_all(m_pg, m_remote_vertices)
```

<a id="sym-1661343"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 596 · function

```
void boost::detail::parallel::graph_loader::resolve_remote_vertices(bidirectionalS)
```

AST · строки 596–618

```
598 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
599   Если (is_root())
600     Операция — std::cout << "Resolving remote vertices\n"
603 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
605   Вызывает std::sort(m_requested_vertices[i].begin(), m_requested_vertices[i].end())
606   Вызывает std::sort(m_remote_vertices[i].begin(), m_remote_vertices[i].end())
608   Вложенное определение — BOOST_FOREACH(serializable_vertex_descriptor& u, m_remote_vertices[i])
614 Вызывает boost::parallel::inplace_all_to_all(m_pg, m_remote_vertices)
616 Цикл — for (int i = 0; i < num_processes(m_pg); ++i)
617   Вызывает BOOST_ASSERT(m_remote_vertices[i].size() == m_requested_vertices[i].size())
```

<a id="sym-1661344"></a>

## boost::detail::parallel::graph_loader::commit_pending_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 621 · function

```
void boost::detail::parallel::graph_loader::commit_pending_edges(vecS)
```

AST · строки 621–624

```
623 Вызывает commit_pending_in_edges(directed_selector())
```

<a id="sym-1661345"></a>

## boost::detail::parallel::graph_loader::commit_pending_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 628 · function

```
void boost::detail::parallel::graph_loader::commit_pending_edges(Anything)
```

AST · строки 628–640

```
630 Вызывает resolve_remote_vertices(directed_selector())
632 Вложенное определение — BOOST_FOREACH(pending_edge_type const& e, m_pending_edges)
639 Вызывает commit_pending_in_edges(directed_selector())
```

<a id="sym-1661346"></a>

## boost::detail::parallel::graph_loader::commit_pending_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 643 · function

```
void boost::detail::parallel::graph_loader::commit_pending_in_edges(directedS)
```

AST · строки 643–644

```
644 Пустое тело функции.
```

<a id="sym-1661347"></a>

## boost::detail::parallel::graph_loader::commit_pending_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 647 · function

```
void boost::detail::parallel::graph_loader::commit_pending_in_edges(bidirectionalS)
```

AST · строки 647–675

```
649 Вызывает resolve_property_ptrs()
651 Вложенное определение — BOOST_FOREACH(pending_in_edge const& e, m_pending_in_edges)
```

<a id="sym-1661348"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 679 · function

```
graph_loader<Graph,Archive,VertexListS>::vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u) const
```

AST · строки 679–704

```
682 Если (owner(u) == process_id(m_pg))
684   Возвращает vertex_descriptor( process_id(m_pg), m_local_vertices.find(local(u))->second)
688 Объявляет — typename std::vector<serializable_vertex_descriptor>::const_iterator i = std::lower_bound( m_requested_vertices[owner(u)].begin() , m_requested_vertices[owner(u)].end() , serializable_vertex_descriptor(local(u)) );
695 Если (i == m_requested_vertices[owner(u)].end() || *i != local(u))
698   Вызывает BOOST_ASSERT(false)
701 Объявляет — local_vertex_descriptor local = m_remote_vertices[owner(u)][m_requested_vertices[owner(u)].end() - i];
703 Возвращает vertex_descriptor(owner(u), local)
```

<a id="sym-1661349"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 708 · function

```
graph_loader<Graph,Archive,VertexListS>::vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u,vecS) const
```

AST · строки 708–712

```
711 Возвращает u
```

<a id="sym-1661350"></a>

## boost::detail::parallel::graph_loader::resolve_remote_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 717 · function

```
graph_loader<Graph,Archive,VertexListS>::vertex_descriptor boost::detail::parallel::graph_loader::resolve_remote_vertex(vertex_descriptor u,Anything) const
```

Возвращает результат resolve_remote_vertex с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–721

```
720 Возвращает resolve_remote_vertex(u)
```

<a id="sym-1661351"></a>

## boost::detail::parallel::graph_loader::maybe_load_property_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 725 · function

```
void * boost::detail::parallel::graph_loader::maybe_load_property_ptr(bidirectionalS)
```

AST · строки 725–730

```
727 Объявляет — void* ptr;
728 Операция — m_ar >> make_nvp("property_ptr", unsafe_serialize(ptr))
729 Возвращает ptr
```

<a id="sym-1661352"></a>

## boost::detail::parallel::maybe_save_local_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 733 · function

```
void boost::detail::parallel::maybe_save_local_descriptor(Archive & ar,D const &,vecS)
```

AST · строки 733–734

```
734 Пустое тело функции.
```

<a id="sym-1661353"></a>

## boost::detail::parallel::maybe_save_local_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 737 · function

```
void boost::detail::parallel::maybe_save_local_descriptor(Archive & ar,D const & d,NotVecS)
```

AST · строки 737–741

```
739 Операция — ar << serialization::make_nvp( "local", unsafe_serialize(const_cast<D&>(d)))
```

<a id="sym-1661354"></a>

## boost::detail::parallel::maybe_save_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 744 · function

```
void boost::detail::parallel::maybe_save_properties(Archive &,char const *,no_property const &)
```

AST · строки 744–746

```
746 Пустое тело функции.
```

<a id="sym-1661355"></a>

## boost::detail::parallel::maybe_save_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 749 · function

```
void boost::detail::parallel::maybe_save_properties(Archive & ar,char const * name,property<Tag,T,Base> const & properties)
```

AST · строки 749–754

```
752 Объявляет — ar & serialization::make_nvp(name, get_property_value(properties, Tag()));
753 Вызывает maybe_save_properties(ar, name, static_cast<Base const&>(properties))
```

<a id="sym-1661356"></a>

## boost::detail::parallel::save_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 757 · function

```
void boost::detail::parallel::save_in_edges(Archive & ar,Graph const & g,directedS)
```

AST · строки 757–758

```
758 Пустое тело функции.
```

<a id="sym-1661357"></a>

## boost::detail::parallel::save_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 764 · function

```
void boost::detail::parallel::save_in_edges(Archive & ar,Graph const & g,bidirectionalS)
```

AST · строки 764–810

```
766 Операция — typedef typename Graph::process_group_type process_group_type;
768 Операция — typedef typename process_group_type::process_id_type process_id_type;
770 Операция — typedef typename graph_traits< Graph>::vertex_descriptor vertex_descriptor;
772 Операция — typedef typename vertex_descriptor::local_descriptor_type local_vertex_descriptor;
774 Операция — typedef typename graph_traits< Graph>::edge_descriptor edge_descriptor;
777 Объявляет — process_id_type id = g.processor();
779 Объявляет — std::vector<edge_descriptor> saved_in_edges;
781 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
793 Объявляет — std::size_t I = saved_in_edges.size();
794 Операция — ar << BOOST_SERIALIZATION_NVP(I)
796 Вложенное определение — BOOST_FOREACH(edge_descriptor const& e, saved_in_edges)
```

<a id="sym-1661358"></a>

## boost::detail::parallel::maybe_save_property_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 813 · function

```
void boost::detail::parallel::maybe_save_property_ptr(Archive &,Edge const &,directedS)
```

AST · строки 813–814

```
814 Пустое тело функции.
```

<a id="sym-1661359"></a>

## boost::detail::parallel::maybe_save_property_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 817 · function

```
void boost::detail::parallel::maybe_save_property_ptr(Archive & ar,Edge const & e,bidirectionalS)
```

AST · строки 817–821

```
819 Объявляет — void* ptr = local(e).get_property();
820 Операция — ar << serialization::make_nvp("property_ptr", unsafe_serialize(ptr))
```

<a id="sym-1661360"></a>

## boost::detail::parallel::save_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 824 · function

```
void boost::detail::parallel::save_edges(Archive & ar,Graph const & g,DirectedS)
```

AST · строки 824–872

```
826 Операция — typedef typename Graph::process_group_type process_group_type;
828 Операция — typedef typename process_group_type::process_id_type process_id_type;
830 Операция — typedef typename graph_traits< Graph>::vertex_descriptor vertex_descriptor;
833 Операция — typedef typename Graph::edge_property_type edge_property_type;
835 Объявляет — int E = num_edges(g);
836 Операция — ar << BOOST_SERIALIZATION_NVP(E)
845 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph)
871 Вызывает save_in_edges(ar, g, DirectedS())
```

<a id="sym-1661361"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 878 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::load(std::string const & filename)
```

AST · строки 878–934

```
880 Объявляет — process_group_type pg = process_group();
881 Объявляет — process_id_type id = process_id(pg);
883 Вызывает synchronize(pg)
885 Объявляет — std::vector<int> disk_files = detail::parallel::available_process_files(filename);
886 Вызывает std::sort(disk_files.begin(), disk_files.end())
889 Объявляет — std::vector<int> consumed_files;
890 Объявляет — int picked_file = -1;
892 Если (id > 0)
893   Вызывает receive_oob(pg, id-1, 0, consumed_files)
895 Вызывает std::sort(consumed_files.begin(), consumed_files.end())
896 Объявляет — std::vector<int> available_files;
897 Вызывает std::set_difference( disk_files.begin(), disk_files.end() , consumed_files.begin(), consumed_files.end() , std::back_inserter(available_files) )
903 Если (available_files.empty())
904   Вызывает boost::throw_exception(std::runtime_error("no file available"))
908 Записывает в picked_file значение available_files.back()
910 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
911   Операция — std::cout << id << " picked " << picked_file << "\n"
914 Вызывает consumed_files.push_back(picked_file)
916 Если (id < num_processes(pg) - 1)
917   Вызывает send_oob(pg, id+1, 0, consumed_files)
919 Объявляет — std::string local_filename = filename + "/" + lexical_cast<std::string>(picked_file);
922 Объявляет — std::ifstream in(local_filename.c_str(), std::ios_base::binary);
923 Объявляет — IStreamConstructibleArchive ar(in);
925 Объявляет — detail::parallel::graph_loader< graph_type, IStreamConstructibleArchive, InVertexListS > loader(*this, ar);
929 Ветка препроцессора — # ifdef PBGL_SERIALIZE_DEBUG
930   Операция — std::cout << "Process " << id << " done loading.\n"
933 Вызывает synchronize(pg)
```

<a id="sym-1661362"></a>

## boost::PBGL_DISTRIB_ADJLIST_TYPE::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/adjlist/serialization.hpp, строка 938 · function

```
void boost::PBGL_DISTRIB_ADJLIST_TYPE::save(std::string const & filename) const
```

AST с фрагментами · строки 938–983

```
940 Операция — typedef typename config_type::VertexListS vertex_list_selector;
942 Объявляет — process_group_type pg = process_group();
943 Объявляет — process_id_type id = process_id(pg);
945 Если (filesystem::exists(filename) && !filesystem::is_directory(filename))
946   Вызывает boost::throw_exception(std::runtime_error("entry exists, but is not a directory"))
948 Вызывает filesystem::remove_all(filename)
949 Вызывает filesystem::create_directory(filename)
951 Вызывает synchronize(pg)
953 Объявляет — std::string local_filename = filename + "/" + lexical_cast<std::string>(id);
956 Объявляет — std::ofstream out(local_filename.c_str(), std::ios_base::binary);
957 Объявляет — OStreamConstructibleArchive ar(out);
959 Объявляет — using serialization::make_nvp;
961 Объявляет — typename process_group_type::process_size_type num_processes_ = num_processes(pg);
962 Операция — ar << make_nvp("num_processes", num_processes_)
963 Операция — ar << BOOST_SERIALIZATION_NVP(id)
964 Операция — ar << make_nvp("mapping", this->distribution().mapping())
966 Объявляет — int V = num_vertices(*this);
967 Операция — ar << BOOST_SERIALIZATION_NVP(V)
969 Вызывает BGL_FORALL_VERTICES_T(v, *this, graph_type)
971 Объявляет — local_vertex_descriptor local_descriptor(local(v));
972 Вызывает detail::parallel::maybe_save_local_descriptor( ar, local_descriptor, vertex_list_selector())
974 Вызывает detail::parallel::maybe_save_properties( ar, "vertex_property" , static_cast<vertex_property_type const&>(get(vertex_all_t(), *this, v)) )
980 Вызывает detail::parallel::save_edges(ar, *this, directed_selector())
982 Операция — ar << make_nvp("distribution", this->distribution())
```

<a id="sym-1661363"></a>

## append_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 47 · prototype

```
append_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661364"></a>

## append_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 50 · function

```
T append_reducer::operator ()(const K &) const
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает T()
```

<a id="sym-1661365"></a>

## append_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 53 · function

```
T append_reducer::operator ()(const K &,const T & x,const T & y) const
```

AST · строки 53–61

```
55 Объявляет — T z(x.begin(), x.end());
56 Цикл — for (typename T::const_iterator iter = y.begin(); iter != y.end(); ++iter)
57   Если (std::find(z.begin(), z.end(), *iter) == z.end())
58     Вызывает z.push_back(*iter)
60 Возвращает z
```

<a id="sym-1661366"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 71 · function

```
void boost::serialization::serialize(Archive & ar,boost::tuple<T1,T2,T3,T4> & t,const unsigned int)
```

AST · строки 71–79

```
75 Объявляет — ar & boost::tuples::get<0>(t);
76 Объявляет — ar & boost::tuples::get<1>(t);
77 Объявляет — ar & boost::tuples::get<2>(t);
78 Объявляет — ar & boost::tuples::get<3>(t);
```

<a id="sym-1661367"></a>

## boost::get_owner_of_first_tuple_element::get_owner_of_first_tuple_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 89 · function

```
boost::get_owner_of_first_tuple_element::get_owner_of_first_tuple_element(OwnerMap owner)
```

AST · строки 89–89

```
89 Инициализирует — : owner(owner)
89 Пустое тело функции.
```

<a id="sym-1661368"></a>

## boost::get_owner_of_first_tuple_element::get_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 91 · function

```
owner_type boost::get_owner_of_first_tuple_element::get_owner(Tuple t)
```

AST · строки 91–91

```
91 Возвращает get(owner, boost::tuples::get<0>(t))
```

<a id="sym-1661369"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 99 · function

```
get_owner_of_first_tuple_element<OwnerMap,Tuple>::owner_type boost::get(get_owner_of_first_tuple_element<OwnerMap,Tuple> o,Tuple t)
```

Возвращает результат o.get_owner с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–100

```
100 Возвращает o.get_owner(t)
```

<a id="sym-1661370"></a>

## boost::get_owner_of_first_pair_element::get_owner_of_first_pair_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 108 · function

```
boost::get_owner_of_first_pair_element::get_owner_of_first_pair_element(OwnerMap owner)
```

AST · строки 108–108

```
108 Инициализирует — : owner(owner)
108 Пустое тело функции.
```

<a id="sym-1661371"></a>

## boost::get_owner_of_first_pair_element::get_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 111 · function

```
owner_type boost::get_owner_of_first_pair_element::get_owner(std::pair<Vertex,T> p)
```

Возвращает результат get с аргументами owner, p.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает get(owner, p.first)
```

<a id="sym-1661372"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 119 · function

```
get_owner_of_first_pair_element<OwnerMap>::owner_type boost::get(get_owner_of_first_pair_element<OwnerMap> o,std::pair<Vertex,T> p)
```

Возвращает результат o.get_owner с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–120

```
120 Возвращает o.get_owner(p)
```

<a id="sym-1661373"></a>

## boost::graph::parallel::detail::betweenness_centrality_msg_value::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 134 · function

```
type boost::graph::parallel::detail::betweenness_centrality_msg_value::create(distance_type dist,incoming_value_type source)
```

Возвращает результат std::make_pair с аргументами dist, source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–135

```
135 Возвращает std::make_pair(dist, source)
```

<a id="sym-1661374"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::betweenness_centrality_delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 179 · prototype

```
boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::betweenness_centrality_delta_stepping_impl(const Graph & g,DistanceMap distance,IncomingMap incoming,EdgeWeightMap weight,PathCountMap path_count,IsSettledMap is_settled,VertexIndexMap vertex_index,Dist delta)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661380)

Комментарий исходника

```
Must supply delta, ctor that guesses delta removed
```

<a id="sym-1661375"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 190 · prototype

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::run(Vertex s)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661381)

<a id="sym-1661376"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 194 · prototype

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::relax(Vertex u,Vertex v,Dist x)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661382)

Комментарий исходника

```
Relax the edge (u, v), creating a new best path of distance x.
```

<a id="sym-1661377"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 198 · function

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::synchronize()
```

AST · строки 198–202

```
200 Объявляет — using boost::parallel::synchronize;
201 Вызывает synchronize(pg)
```

<a id="sym-1661378"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 205 · function

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::setup_triggers()
```

AST · строки 205–210

```
207 Объявляет — using boost::parallel::simple_trigger;
208 Вызывает simple_trigger(pg, msg_relax, this, &betweenness_centrality_delta_stepping_impl::handle_msg_relax)
```

<a id="sym-1661379"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::handle_msg_relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 212 · function

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::handle_msg_relax(int,int,const std::pair<Vertex,typename MessageValue::type> & data,boost::parallel::trigger_receive_context)
```

Передаёт управление relax с аргументами data.second.second, data.first, data.second.first. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
215 Вызывает relax(data.second.second, data.first, data.second.first)
```

<a id="sym-1661380"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::betweenness_centrality_delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 264 · function

```
boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::betweenness_centrality_delta_stepping_impl(const Graph & g,DistanceMap distance,IncomingMap incoming,EdgeWeightMap weight,PathCountMap path_count,IsSettledMap is_settled,VertexIndexMap vertex_index,Dist delta)
```

AST · строки 264–288

```
274 Инициализирует — : g(g), incoming(incoming), distance(distance), weight(weight), path_count(path_count), #ifdef COMPUTE_PATH_COUNTS_INLINE is_settled(is_settled), vertex_index(vertex_index), #endif delta(delta), pg(boost::graph::parallel::process_group_adl(g), boost::parallel::attach_distributed_object()), owner(get(vertex_owner, g)), local(get(vertex_local, g))
288 Вызывает setup_triggers()
```

<a id="sym-1661381"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 303 · function

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::run(Vertex s)
```

AST с фрагментами · строки 303–513

```
305 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
307 Объявляет — typename process_group_type::process_id_type id = process_id(pg);
309 Объявляет — Dist inf = (std::numeric_limits<Dist>::max)();
312 Вызывает position_in_bucket.clear()
313 Вызывает position_in_bucket.resize(num_vertices(g), dummy_list.end())
316 Вызывает vertex_was_deleted.clear()
317 Вызывает vertex_was_deleted.resize(num_vertices(g), false)
320 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
321 Вызывает put(distance, v, inf)
324 Если (get(owner, s) == id)
326   Вызывает relax(s, s, 0)
327 Иначе
329   Вызывает cache(distance, s, 0)
331 Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
334   Вызывает synchronize()
338   Операция — typedef typename graph_traits<Graph>::edges_size_type edges_size_type;
340   Объявляет — std::vector<edges_size_type> incoming_edge_countS(num_vertices(g));
341   Объявляет — iterator_property_map<typename std::vector<edges_size_type>::iterator, VertexIndexMap> incoming_edge_count(incoming_edge_countS.begin(), vertex_index);
345 Объявляет — BucketIndex max_bucket = (std::numeric_limits<BucketIndex>::max)();
346 Объявляет — BucketIndex current_bucket = 0;
347 Тело цикла — do
348   Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
350     Объявляет — std::vector<IncomingType> outgoingS(num_vertices(g));
351     Объявляет — IncomingMap outgoing(outgoingS.begin(), vertex_index);
353     Вызывает outgoing.set_reduce(append_reducer<IncomingType>())
354     Ветка препроцессора — #else
356       Вызывает synchronize()
360   Цикл с условием — while (current_bucket < buckets.size() && (!buckets[current_bucket] || buckets[current_bucket]->empty()))
362     Операция — ++current_bucket
363   Если (current_bucket >= buckets.size())
364     Записывает в current_bucket значение max_bucket
368   Объявляет — using boost::parallel::all_reduce;
369   Объявляет — using boost::parallel::minimum;
370   Записывает в current_bucket значение all_reduce(pg, current_bucket, minimum<BucketIndex>())
372   Если (current_bucket == max_bucket)
374     Выходит из ближайшего цикла или switch — break;
380   Объявляет — std::vector<Vertex> deleted_vertices;
383   Объявляет — bool nonempty_bucket;
384   Тело цикла — do
387     Если (current_bucket < buckets.size() && buckets[current_bucket])
388       Объявляет — Bucket& bucket = *buckets[current_bucket];
390       Цикл с условием — while (!bucket.empty())
391         Объявляет — Vertex u = bucket.front();
394         Вызывает bucket.pop_front()
398         Если (!vertex_was_deleted[get(local, u)])
399           Записывает в vertex_was_deleted[get(local, u)] значение true
400           Вызывает deleted_vertices.push_back(u)
404         Объявляет — Dist u_dist = get(distance, u);
405         Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
406         Если (get(weight, e) <= delta)
407           Вызывает relax(u, target(e, g), u_dist + get(weight, e))
412     Вызывает synchronize()
415     Записывает в nonempty_bucket значение (current_bucket < buckets.size() && buckets[current_bucket] && !buckets[current_bucket]->empty())
384   Условие продолжения — (all_reduce(pg, nonempty_bucket, std::logical_or<bool>()))
422   Цикл — for (typename std::vector<Vertex>::iterator iter = deleted_vertices.begin(); iter != deleted_vertices.end(); ++iter)
425     Объявляет — Vertex u = *iter;
426     Объявляет — Dist u_dist = get(distance, u);
427     Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
428     Если (get(weight, e) > delta)
429       Вызывает relax(u, target(e, g), u_dist + get(weight, e))
431     Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
433       Объявляет — IncomingType in = get(incoming, u);
434       Цикл — for (typename IncomingType::iterator pred = in.begin(); pred != in.end(); ++pred)
435         Если (get(owner, *pred) == id)
436           Объявляет — IncomingType x = get(outgoing, *pred);
437           Если (std::find(x.begin(), x.end(), u) == x.end())
438             Вызывает x.push_back(u)
439           Вызывает put(outgoing, *pred, x)
440         Иначе
441           Объявляет — IncomingType in;
442           Вызывает in.push_back(u)
443           Вызывает put(outgoing, *pred, in)
447       Вызывает put(incoming_edge_count, u, in.size())
451   Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
452     Вызывает synchronize()
455     Операция — typedef typename property_traits<PathCountMap>::value_type PathCountType;
456     Операция — typedef std::pair<Vertex, PathCountType> queue_value_type;
457     Операция — typedef typename property_map<Graph, vertex_owner_t>::const_type OwnerMap;
458     Операция — typedef typename get_owner_of_first_pair_element<OwnerMap> IndirectOwnerMap;
460     Операция — typedef boost::queue<queue_value_type> local_queue_type;
461     Операция — typedef boost::graph::distributed::distributed_queue<process_group_type, IndirectOwnerMap, local_queue_type> dist_queue_type;
465     Объявляет — IndirectOwnerMap indirect_owner(owner);
466     Объявляет — dist_queue_type Q(pg, indirect_owner);
469     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
477     Цикл с условием — while (!Q.empty())
478       Объявляет — queue_value_type t = Q.top();
478       Вызывает Q.pop()
479       Объявляет — Vertex v = t.first;
480       Объявляет — PathCountType p = t.second;
482       Вызывает put(path_count, v, get(path_count, v) + p)
483       Вызывает put(incoming_edge_count, v, get(incoming_edge_count, v) - 1)
485       Если (get(incoming_edge_count, v) == 0)
486         Объявляет — IncomingType out = get(outgoing, v);
487         Цикл — for (typename IncomingType::iterator iter = out.begin(); iter != out.end(); ++iter)
488           Вызывает Q.push(std::make_pair(*iter, get(path_count, v)))
493     Цикл — for (typename std::vector<Vertex>::iterator iter = deleted_vertices.begin(); iter != deleted_vertices.end(); ++iter)
495       Вызывает put(is_settled, *iter, true)
502   Операция — ++current_bucket
347 Условие продолжения — (true)
506 Цикл — for (typename std::vector<Bucket*>::iterator iter = buckets.begin(); iter != buckets.end(); ++iter)
508   Если (*iter)
509     Операция — delete *iter
510     Записывает в *iter значение 0
```

<a id="sym-1661382"></a>

## boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 528 · function

```
void boost::graph::parallel::detail::betweenness_centrality_delta_stepping_impl::relax(Vertex u,Vertex v,Dist x)
```

AST · строки 528–586

```
531 Если (x <= get(distance, v))
534   Если (get(owner, v) == process_id(pg))
535     Если (x < get(distance, v))
537       Объявляет — BucketIndex new_index = static_cast<BucketIndex>(x / delta);
540       Если (new_index >= buckets.size())
540         Вызывает buckets.resize(new_index + 1, 0)
543       Если (!buckets[new_index])
543         Записывает в buckets[new_index] значение new Bucket
545       Если (get(distance, v) != (std::numeric_limits<Dist>::max)() && !vertex_was_deleted[get(local, v)])
549         Объявляет — BucketIndex old_index = static_cast<BucketIndex>(get(distance, v) / delta);
551         Вызывает buckets[new_index]->splice(buckets[new_index]->end(), *buckets[old_index], position_in_bucket[get(local, v)])
554       Иначе
557         Вызывает buckets[new_index]->push_back(v)
561       Записывает в position_in_bucket[get(local, v)] значение buckets[new_index]->end()
562       Операция — --position_in_bucket[get(local, v)]
565       Если (u != v)
565         Вызывает put(incoming, v, IncomingType(1, u))
566       Вызывает put(distance, v, x)
568     Иначе
568       Если (x == get(distance, v) && u != v)
571         Объявляет — IncomingType in = get(incoming, v);
572         Если (std::find(in.begin(), in.end(), u) == in.end())
573           Вызывает in.push_back(u)
574           Вызывает put(incoming, v, in)
577   Иначе
579     Вызывает send(pg, get(owner, v), msg_relax, std::make_pair(v, MessageValue::create(x, u)))
583     Вызывает cache(distance, v, x)
```

<a id="sym-1661383"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 596 · function

```
boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths()
```

AST · строки 596–597

```
597 Инициализирует — : weight(1), delta(0)
597 Пустое тело функции.
```

<a id="sym-1661384"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 598 · function

```
boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths(weight_type delta)
```

AST · строки 598–599

```
599 Инициализирует — : weight(1), delta(delta)
599 Пустое тело функции.
```

<a id="sym-1661385"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 600 · function

```
boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths(WeightMap w)
```

AST · строки 600–601

```
601 Инициализирует — : weight(w), delta(0)
601 Пустое тело функции.
```

<a id="sym-1661386"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 602 · function

```
boost::graph::parallel::detail::brandes_shortest_paths::brandes_shortest_paths(WeightMap w,weight_type delta)
```

AST · строки 602–603

```
603 Инициализирует — : weight(w), delta(delta)
603 Пустое тело функции.
```

<a id="sym-1661387"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 613 · function

```
void boost::graph::parallel::detail::brandes_shortest_paths::operator ()(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,IncomingMap incoming,DistanceMap distance,PathCountMap path_count,IsSettledMap is_settled,VertexIndexMap vertex_index)
```

AST с фрагментами · строки 613–649

```
626 Вызывает set_property_map_role(vertex_distance, distance)
631 Если (delta == 0)
632   Вызывает set_delta(g)
636 Объявляет — betweenness_centrality_delta_stepping_impl< Graph, DistanceMap, IncomingMap, WeightMap, PathCountMap #ifdef COMPUTE_PATH_COUNTS_INLINE , IsSettledMap, VertexIndexMap #endif > impl(g, distance, incoming, weight, path_count, #ifdef COMPUTE_PATH_COUNTS_INLINE is_settled, vertex_index, #endif delta);
648 Вызывает impl.run(s)
```

<a id="sym-1661388"></a>

## boost::graph::parallel::detail::brandes_shortest_paths::set_delta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 655 · function

```
void boost::graph::parallel::detail::brandes_shortest_paths::set_delta(const Graph & g)
```

AST с фрагментами · строки 655–681

```
657 Объявляет — using boost::parallel::all_reduce;
658 Объявляет — using boost::parallel::maximum;
659 Объявляет — using std::max;
661 Операция — typedef typename graph_traits<Graph>::degree_size_type Degree;
662 Операция — typedef weight_type Dist;
665 Объявляет — Dist max_edge_weight = 0;
666 Объявляет — Degree max_degree = 0;
667 Вложенное определение — BGL_FORALL_VERTICES_T(u, g, Graph) {
673 Записывает в max_edge_weight значение all_reduce(process_group(g), max_edge_weight, maximum<Dist>())
674 Записывает в max_degree значение all_reduce(process_group(g), max_degree, maximum<Degree>())
678 Записывает в delta значение max_edge_weight / max_degree
679 Если (delta == 0)
680   Записывает в delta значение 1
```

<a id="sym-1661389"></a>

## boost::graph::parallel::detail::do_brandes_sssp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 696 · function

```
void boost::graph::parallel::detail::do_brandes_sssp(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,IsSettledMap is_settled,VertexIndexMap vertex_index,ShortestPaths shortest_paths,typename graph_traits<Graph>::vertex_descriptor s)
```

AST с фрагментами · строки 696–948

```
710 Объявляет — using boost::detail::graph::update_centrality;
711 Объявляет — using boost::graph::parallel::process_group;
713 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
714 Операция — typedef typename graph_traits<Graph>::edges_size_type edges_size_type;
716 Операция — typedef typename property_traits<IncomingMap>::value_type incoming_type;
717 Операция — typedef typename property_traits<DistanceMap>::value_type distance_type;
718 Операция — typedef typename property_traits<DependencyMap>::value_type dependency_type;
719 Операция — typedef typename property_traits<PathCountMap>::value_type path_count_type;
721 Операция — typedef typename incoming_type::iterator incoming_iterator;
723 Операция — typedef typename property_map<Graph, vertex_owner_t>::const_type OwnerMap;
724 Объявляет — OwnerMap owner = get(vertex_owner, g);
726 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
728 Объявляет — process_group_type pg = process_group(g);
729 Объявляет — typename process_group_type::process_id_type id = process_id(pg);
733 Вызывает distance.clear()
734 Вызывает incoming.clear()
735 Вызывает path_count.clear()
736 Вызывает dependency.clear()
737 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
742 Если (get(owner, s) == id)
743   Вызывает put(incoming, s, incoming_type())
744   Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
745     Вызывает put(path_count, s, 1)
746     Вызывает put(is_settled, s, true)
752 Вызывает shortest_paths(g, s, incoming, distance, path_count #ifdef COMPUTE_PATH_COUNTS_INLINE , is_settled, vertex_index #endif )
758 Ветка препроцессора — #ifndef COMPUTE_PATH_COUNTS_INLINE
766   Объявляет — std::vector<edges_size_type> incoming_edge_countS(num_vertices(g));
767   Объявляет — iterator_property_map<typename std::vector<edges_size_type>::iterator, VertexIndexMap> incoming_edge_count(incoming_edge_countS.begin(), vertex_index);
770   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
774   Если (get(owner, s) == id)
775     Вызывает put(incoming_edge_count, s, 1)
776     Вызывает put(incoming, s, incoming_type())
779   Объявляет — std::vector<incoming_type> outgoingS(num_vertices(g));
780   Объявляет — iterator_property_map<typename std::vector<incoming_type>::iterator, VertexIndexMap> outgoing(outgoingS.begin(), vertex_index);
783   Вызывает outgoing.set_reduce(append_reducer<incoming_type>())
793   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
809   Вызывает synchronize(pg)
813   Операция — typedef std::pair<vertex_descriptor, path_count_type> queue_value_type;
814   Операция — typedef get_owner_of_first_pair_element<OwnerMap> IndirectOwnerMap;
816   Операция — typedef boost::queue<queue_value_type> local_queue_type;
817   Операция — typedef boost::graph::distributed::distributed_queue<process_group_type, IndirectOwnerMap, local_queue_type> dist_queue_type;
821   Объявляет — IndirectOwnerMap indirect_owner(owner);
822   Объявляет — dist_queue_type Q(pg, indirect_owner);
824   Если (get(owner, s) == id)
825     Вызывает Q.push(std::make_pair(s, 1))
827   Цикл с условием — while (!Q.empty())
828     Объявляет — queue_value_type t = Q.top();
828     Вызывает Q.pop()
829     Объявляет — vertex_descriptor v = t.first;
830     Объявляет — path_count_type p = t.second;
832     Вызывает put(path_count, v, get(path_count, v) + p)
833     Вызывает put(incoming_edge_count, v, get(incoming_edge_count, v) - 1)
835     Если (get(incoming_edge_count, v) == 0)
836       Объявляет — incoming_type out = get(outgoing, v);
837       Цикл — for (typename incoming_type::iterator iter = out.begin(); iter != out.end(); ++iter)
838         Вызывает Q.push(std::make_pair(*iter, get(path_count, v)))
853 Операция — typedef boost::tuple<vertex_descriptor, vertex_descriptor, dependency_type, path_count_type> queue_value_type;
855 Операция — typedef get_owner_of_first_tuple_element<OwnerMap, queue_value_type> IndirectOwnerMap;
857 Операция — typedef boost::queue<queue_value_type> local_queue_type;
858 Операция — typedef boost::graph::distributed::distributed_queue<process_group_type, IndirectOwnerMap, local_queue_type> dist_queue_type;
862 Объявляет — IndirectOwnerMap indirect_owner(owner);
863 Объявляет — dist_queue_type Q(pg, indirect_owner);
868 Объявляет — std::vector<dependency_type> dependency_countS(num_vertices(g), 0);
869 Объявляет — iterator_property_map<typename std::vector<dependency_type>::iterator, VertexIndexMap> dependency_count(dependency_countS.begin(), vertex_index);
872 Вызывает dependency_count.set_reduce(boost::graph::distributed::additive_reducer<dependency_type>())
874 Вызывает path_count.set_max_ghost_cells(0)
876 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
895 Вызывает synchronize(pg)
898 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
904 Вызывает dependency.set_max_ghost_cells(0)
905 Цикл с условием — while(!Q.empty())
907   Объявляет — queue_value_type x = Q.top();
907   Вызывает Q.pop()
908   Объявляет — vertex_descriptor w = boost::tuples::get<0>(x);
909   Объявляет — vertex_descriptor source = boost::tuples::get<1>(x);
910   Объявляет — dependency_type dep = boost::tuples::get<2>(x);
911   Объявляет — path_count_type pc = boost::tuples::get<3>(x);
913   Вызывает cache(dependency, source, dep)
914   Вызывает cache(path_count, source, pc)
916   Если (get(dependency_count, w) != 0)
917     Вызывает put(dependency_count, w, get(dependency_count, w) - 1)
919   Если (get(dependency_count, w) == 0)
922     Объявляет — incoming_type el = get(incoming, w);
923     Цикл — for (incoming_iterator vw = el.begin(); vw != el.end(); ++vw)
924       Объявляет — vertex_descriptor v = *vw;
926       Вызывает BOOST_ASSERT(get(path_count, w) != 0)
928       Объявляет — dependency_type factor = dependency_type(get(path_count, v)) / dependency_type(get(path_count, w));
930       Обновляет factor операцией *= с (dependency_type(1) + get(dependency, w))
932       Если (get(owner, v) == id)
933         Вызывает put(dependency, v, get(dependency, v) + factor)
934       Иначе
935         Вызывает put(dependency, v, factor)
937       Вызывает update_centrality(edge_centrality_map, v, factor)
940     Если (w != s)
941       Вызывает update_centrality(centrality, w, get(dependency, w))
944     Цикл — for (incoming_iterator vw = el.begin(); vw != el.end(); ++vw)
945       Вызывает Q.push(boost::make_tuple(*vw, w, get(dependency, w), get(path_count, w)))
```

<a id="sym-1661390"></a>

## boost::graph::parallel::detail::brandes_betweenness_centrality_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 955 · function

```
void boost::graph::parallel::detail::brandes_betweenness_centrality_impl(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,ShortestPaths shortest_paths,Buffer sources)
```

AST с фрагментами · строки 955–1036

```
966 Объявляет — using boost::detail::graph::init_centrality_map;
967 Объявляет — using boost::detail::graph::divide_centrality_by_two;
968 Объявляет — using boost::graph::parallel::process_group;
970 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
972 Операция — typedef typename property_traits<DistanceMap>::value_type distance_type;
973 Операция — typedef typename property_traits<DependencyMap>::value_type dependency_type;
976 Вызывает init_centrality_map(vertices(g), centrality)
977 Вызывает init_centrality_map(edges(g), edge_centrality_map)
980 Вызывает dependency.set_reduce(boost::graph::distributed::additive_reducer<dependency_type>())
981 Вызывает distance.set_reduce(boost::graph::distributed::choose_min_reducer<distance_type>())
985 Вызывает incoming.set_consistency_model(0)
986 Вызывает path_count.set_consistency_model(0)
988 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
990 Объявляет — process_group_type pg = process_group(g);
992 Ветка препроцессора — #ifdef COMPUTE_PATH_COUNTS_INLINE
994   Объявляет — std::vector<bool> is_settledS(num_vertices(g));
995   Операция — typedef iterator_property_map<std::vector<bool>::iterator, VertexIndexMap> IsSettledMap;
998   Объявляет — IsSettledMap is_settled(is_settledS.begin(), vertex_index);
1001 Если (!sources.empty())
1003   Цикл с условием — while (!sources.empty())
1004     Вызывает do_brandes_sssp(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, #ifdef COMPUTE_PATH_COUNTS_INLINE is_settled, #endif vertex_index, shortest_paths, sources.top())
1010     Вызывает sources.pop()
1012 Иначе
1013   Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
1014   Объявляет — vertices_size_type n = num_vertices(g);
1015   Записывает в n значение boost::parallel::all_reduce(pg, n, std::plus<vertices_size_type>())
1017   Цикл — for (vertices_size_type i = 0; i < n; ++i)
1018     Объявляет — vertex_descriptor v = vertex(i, g);
1020     Вызывает do_brandes_sssp(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, #ifdef COMPUTE_PATH_COUNTS_INLINE is_settled, #endif vertex_index, shortest_paths, v)
1029 Операция — typedef typename graph_traits<Graph>::directed_category directed_category;
1030 Объявляет — const bool is_undirected = is_convertible<directed_category*, undirected_tag*>::value;
1032 Если (is_undirected)
1033   Вызывает divide_centrality_by_two(vertices(g), centrality)
1034   Вызывает divide_centrality_by_two(edges(g), edge_centrality_map)
```

<a id="sym-1661391"></a>

## boost::graph::parallel::detail::do_sequential_brandes_sssp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1043 · function

```
void boost::graph::parallel::detail::do_sequential_brandes_sssp(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,ShortestPaths shortest_paths,Stack & ordered_vertices,typename graph_traits<Graph>::vertex_descriptor v)
```

AST · строки 1043–1099

```
1055 Объявляет — using boost::detail::graph::update_centrality;
1057 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1060 Вложенное определение — BGL_FORALL_VERTICES_T(w, g, Graph) {
1066 Вызывает put(path_count, v, 1)
1067 Вызывает incoming[v].clear()
1072 Вызывает shortest_paths(g, v, ordered_vertices, incoming, distance, path_count, vertex_index)
1075 Цикл с условием — while (!ordered_vertices.empty())
1076   Объявляет — vertex_descriptor w = ordered_vertices.top();
1077   Вызывает ordered_vertices.pop()
1079   Операция — typedef typename property_traits<IncomingMap>::value_type incoming_type;
1081   Операция — typedef typename incoming_type::iterator incoming_iterator;
1082   Операция — typedef typename property_traits<DependencyMap>::value_type dependency_type;
1085   Цикл — for (incoming_iterator vw = incoming[w].begin(); vw != incoming[w].end(); ++vw)
1087     Объявляет — vertex_descriptor v = source(*vw, g);
1088     Объявляет — dependency_type factor = dependency_type(get(path_count, v)) / dependency_type(get(path_count, w));
1090     Обновляет factor операцией *= с (dependency_type(1) + get(dependency, w))
1091     Вызывает put(dependency, v, get(dependency, v) + factor)
1092     Вызывает update_centrality(edge_centrality_map, *vw, factor)
1095   Если (w != v)
1096     Вызывает update_centrality(centrality, w, get(dependency, w))
```

<a id="sym-1661392"></a>

## boost::graph::parallel::detail::non_distributed_brandes_betweenness_centrality_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1111 · function

```
void boost::graph::parallel::detail::non_distributed_brandes_betweenness_centrality_impl(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,ShortestPaths shortest_paths,Buffer sources)
```

AST · строки 1111–1220

```
1123 Объявляет — using boost::detail::graph::init_centrality_map;
1124 Объявляет — using boost::detail::graph::divide_centrality_by_two;
1125 Объявляет — using boost::graph::parallel::process_group;
1127 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1129 Операция — typedef ProcessGroup process_group_type;
1131 Объявляет — typename process_group_type::process_id_type id = process_id(pg);
1132 Объявляет — typename process_group_type::process_size_type p = num_processes(pg);
1135 Вызывает init_centrality_map(vertices(g), centrality)
1136 Вызывает init_centrality_map(edges(g), edge_centrality_map)
1138 Объявляет — std::stack<vertex_descriptor> ordered_vertices;
1140 Если (!sources.empty())
1141   Объявляет — std::vector<vertex_descriptor> local_sources;
1143   Цикл — for (int i = 0; i < id; ++i)
1143     Если (!sources.empty())
1143       Вызывает sources.pop()
1144   Цикл с условием — while (!sources.empty())
1145     Вызывает local_sources.push_back(sources.top())
1147     Цикл — for (int i = 0; i < p; ++i)
1147       Если (!sources.empty())
1147         Вызывает sources.pop()
1151   Цикл — for(size_t i = 0; i < local_sources.size(); ++i)
1152     Вызывает do_sequential_brandes_sssp(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, ordered_vertices, local_sources[i])
1156 Иначе
1157   Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
1158   Объявляет — vertices_size_type n = num_vertices(g);
1160   Цикл — for (vertices_size_type i = id; i < n; i += p)
1161     Объявляет — vertex_descriptor v = vertex(i, g);
1163     Вызывает do_sequential_brandes_sssp(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, ordered_vertices, v)
1169 Операция — typedef typename graph_traits<Graph>::directed_category directed_category;
1170 Объявляет — const bool is_undirected = is_convertible<directed_category*, undirected_tag*>::value;
1172 Если (is_undirected)
1173   Вызывает divide_centrality_by_two(vertices(g), centrality)
1174   Вызывает divide_centrality_by_two(edges(g), edge_centrality_map)
1179 Операция — typedef typename property_traits<CentralityMap>::value_type centrality_type;
1180 Операция — typedef typename property_traits<EdgeCentralityMap>::value_type edge_centrality_type;
1182 Объявляет — std::vector<centrality_type> centrality_v(num_vertices(g));
1183 Объявляет — std::vector<edge_centrality_type> edge_centrality_v;
1184 Вызывает edge_centrality_v.reserve(num_edges(g))
1186 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
1191 Если (!is_same<EdgeCentralityMap, dummy_property_map>::value)
1192   Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph) {
1199 Объявляет — using boost::parallel::all_reduce;
1201 Вызывает all_reduce(pg, &centrality_v[0], &centrality_v[centrality_v.size()], &centrality_v[0], std::plus<centrality_type>())
1204 Если (edge_centrality_v.size())
1205   Вызывает all_reduce(pg, &edge_centrality_v[0], &edge_centrality_v[edge_centrality_v.size()], &edge_centrality_v[0], std::plus<edge_centrality_type>())
1208 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
1213 Если (!is_same<EdgeCentralityMap, dummy_property_map>::value)
1214   Объявляет — int i = 0;
1215   Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph) {
```

<a id="sym-1661393"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1228 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,Buffer sources,typename property_traits<DistanceMap>::value_type delta BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1228–1253

```
1240 Операция — typedef typename property_traits<DistanceMap>::value_type distance_type;
1241 Операция — typedef static_property_map<distance_type> WeightMap;
1243 Объявляет — graph::parallel::detail::brandes_shortest_paths<WeightMap> shortest_paths(delta);
1246 Вызывает graph::parallel::detail::brandes_betweenness_centrality_impl(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, sources)
```

<a id="sym-1661394"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1260 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,Buffer sources,typename property_traits<WeightMap>::value_type delta,WeightMap weight_map BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1260–1282

```
1273 Объявляет — graph::parallel::detail::brandes_shortest_paths<WeightMap> shortest_paths(weight_map, delta);
1275 Вызывает graph::parallel::detail::brandes_betweenness_centrality_impl(g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, sources)
```

<a id="sym-1661395"></a>

## boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1288 · function

```
void boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,WeightMap weight_map,VertexIndexMap vertex_index,Buffer sources,typename property_traits<WeightMap>::value_type delta)
```

AST · строки 1288–1320

```
1296 Операция — typedef typename graph_traits<Graph>::degree_size_type degree_size_type;
1297 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1298 Операция — typedef typename mpl::if_c<(is_same<CentralityMap, dummy_property_map>::value), EdgeCentralityMap, CentralityMap>::type a_centrality_map;
1302 Операция — typedef typename property_traits<a_centrality_map>::value_type centrality_type;
1305 Объявляет — typename graph_traits<Graph>::vertices_size_type V = num_vertices(g);
1307 Объявляет — std::vector<std::vector<vertex_descriptor> > incoming(V);
1308 Объявляет — std::vector<centrality_type> distance(V);
1309 Объявляет — std::vector<centrality_type> dependency(V);
1310 Объявляет — std::vector<degree_size_type> path_count(V);
1312 Вызывает brandes_betweenness_centrality( g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index, unwrap_ref(sources), delta, weight_map)
```

<a id="sym-1661396"></a>

## boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1327 · function

```
void boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources,typename graph_traits<Graph>::edges_size_type delta)
```

AST · строки 1327–1352

```
1334 Операция — typedef typename graph_traits<Graph>::degree_size_type degree_size_type;
1335 Операция — typedef typename graph_traits<Graph>::edges_size_type edges_size_type;
1336 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1338 Объявляет — typename graph_traits<Graph>::vertices_size_type V = num_vertices(g);
1340 Объявляет — std::vector<std::vector<vertex_descriptor> > incoming(V);
1341 Объявляет — std::vector<edges_size_type> distance(V);
1342 Объявляет — std::vector<edges_size_type> dependency(V);
1343 Объявляет — std::vector<degree_size_type> path_count(V);
1345 Вызывает brandes_betweenness_centrality( g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index, unwrap_ref(sources), delta)
```

<a id="sym-1661397"></a>

## boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1360 · function

```
void boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch1::run(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources,typename property_traits<WeightMap>::value_type delta,WeightMap weight_map)
```

Передаёт управление boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2 с аргументами  g, centrality, edge_centrality_map, weight_map, vertex_index, sources, delta. Сам вызов записан как отдельная инструкция.

AST · строки 1360–1366

```
1364 Вызывает boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2( g, centrality, edge_centrality_map, weight_map, vertex_index, sources, delta)
```

<a id="sym-1661398"></a>

## boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1375 · function

```
void boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch1::run(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources,typename graph_traits<Graph>::edges_size_type delta,boost::param_not_found)
```

Передаёт управление boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2 с аргументами  g, centrality, edge_centrality_map, vertex_index, sources, delta. Сам вызов записан как отдельная инструкция.

AST · строки 1375–1382

```
1380 Вызывает boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2( g, centrality, edge_centrality_map, vertex_index, sources, delta)
```

<a id="sym-1661399"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1389 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,const bgl_named_params<Param,Tag,Rest> & params BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1389–1410

```
1393 Операция — typedef bgl_named_params<Param,Tag,Rest> named_params;
1395 Операция — typedef queue<typename graph_traits<Graph>::vertex_descriptor> queue_t;
1396 Объявляет — queue_t q;
1398 Операция — typedef typename get_param_type<edge_weight_t, named_params>::type ew_param;
1399 Операция — typedef typename detail::choose_impl_result<mpl::true_, Graph, ew_param, edge_weight_t>::type ew;
1400 Вызывает graph::parallel::detail::brandes_betweenness_centrality_dispatch1<ew>::run( g, choose_param(get_param(params, vertex_centrality), dummy_property_map()), choose_param(get_param(params, edge_centrality), dummy_property_map()), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), choose_param(get_param(params, buffer_param_t()), boost::ref(q)), choose_param(get_param(params, lookahead_t()), 0), choose_const_pmap(get_param(params, edge_weight), g, edge_weight))
```

<a id="sym-1661400"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1414 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1414–1422

```
1417 Операция — typedef queue<typename graph_traits<Graph>::vertex_descriptor> queue_t;
1418 Объявляет — queue_t q;
1420 Вызывает boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2( g, centrality, dummy_property_map(), get(vertex_index, g), boost::ref(q), 0)
```

<a id="sym-1661401"></a>

## boost::brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1426 · function

```
void boost::brandes_betweenness_centrality(const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1426–1435

```
1430 Операция — typedef queue<int> queue_t;
1431 Объявляет — queue_t q;
1433 Вызывает boost::graph::parallel::detail::brandes_betweenness_centrality_dispatch2( g, centrality, edge_centrality_map, get(vertex_index, g), boost::ref(q), 0)
```

<a id="sym-1661402"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1442 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,Buffer sources)
```

AST · строки 1442–1462

```
1453 Объявляет — detail::graph::brandes_unweighted_shortest_paths shortest_paths;
1455 Вызывает graph::parallel::detail::non_distributed_brandes_betweenness_centrality_impl(pg, g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, sources)
```

<a id="sym-1661403"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1469 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,IncomingMap incoming,DistanceMap distance,DependencyMap dependency,PathCountMap path_count,VertexIndexMap vertex_index,WeightMap weight_map,Buffer sources)
```

AST · строки 1469–1490

```
1481 Объявляет — detail::graph::brandes_dijkstra_shortest_paths<WeightMap> shortest_paths(weight_map);
1483 Вызывает graph::parallel::detail::non_distributed_brandes_betweenness_centrality_impl(pg, g, centrality, edge_centrality_map, incoming, distance, dependency, path_count, vertex_index, shortest_paths, sources)
```

<a id="sym-1661404"></a>

## boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1497 · function

```
void boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,WeightMap weight_map,VertexIndexMap vertex_index,Buffer sources)
```

AST · строки 1497–1528

```
1505 Операция — typedef typename graph_traits<Graph>::degree_size_type degree_size_type;
1506 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
1507 Операция — typedef typename mpl::if_c<(is_same<CentralityMap, dummy_property_map>::value), EdgeCentralityMap, CentralityMap>::type a_centrality_map;
1511 Операция — typedef typename property_traits<a_centrality_map>::value_type centrality_type;
1514 Объявляет — typename graph_traits<Graph>::vertices_size_type V = num_vertices(g);
1516 Объявляет — std::vector<std::vector<edge_descriptor> > incoming(V);
1517 Объявляет — std::vector<centrality_type> distance(V);
1518 Объявляет — std::vector<centrality_type> dependency(V);
1519 Объявляет — std::vector<degree_size_type> path_count(V);
1521 Вызывает non_distributed_brandes_betweenness_centrality( pg, g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index, weight_map, unwrap_ref(sources))
```

<a id="sym-1661405"></a>

## boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1534 · function

```
void boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources)
```

AST · строки 1534–1564

```
1541 Операция — typedef typename graph_traits<Graph>::degree_size_type degree_size_type;
1542 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
1543 Операция — typedef typename mpl::if_c<(is_same<CentralityMap, dummy_property_map>::value), EdgeCentralityMap, CentralityMap>::type a_centrality_map;
1547 Операция — typedef typename property_traits<a_centrality_map>::value_type centrality_type;
1550 Объявляет — typename graph_traits<Graph>::vertices_size_type V = num_vertices(g);
1552 Объявляет — std::vector<std::vector<edge_descriptor> > incoming(V);
1553 Объявляет — std::vector<centrality_type> distance(V);
1554 Объявляет — std::vector<centrality_type> dependency(V);
1555 Объявляет — std::vector<degree_size_type> path_count(V);
1557 Вызывает non_distributed_brandes_betweenness_centrality( pg, g, centrality, edge_centrality_map, make_iterator_property_map(incoming.begin(), vertex_index), make_iterator_property_map(distance.begin(), vertex_index), make_iterator_property_map(dependency.begin(), vertex_index), make_iterator_property_map(path_count.begin(), vertex_index), vertex_index, unwrap_ref(sources))
```

<a id="sym-1661406"></a>

## boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1572 · function

```
void boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch1::run(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources,WeightMap weight_map)
```

Передаёт управление non_distributed_brandes_betweenness_centrality_dispatch2 с аргументами pg, g, centrality, edge_centrality_map, weight_map, vertex_index, sources. Сам вызов записан как отдельная инструкция.

AST · строки 1572–1578

```
1576 Вызывает non_distributed_brandes_betweenness_centrality_dispatch2(pg, g, centrality, edge_centrality_map, weight_map, vertex_index, sources)
```

<a id="sym-1661407"></a>

## boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch1::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1587 · function

```
void boost::detail::graph::non_distributed_brandes_betweenness_centrality_dispatch1::run(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,VertexIndexMap vertex_index,Buffer sources,param_not_found)
```

Передаёт управление non_distributed_brandes_betweenness_centrality_dispatch2 с аргументами pg, g, centrality, edge_centrality_map, vertex_index, sources. Сам вызов записан как отдельная инструкция.

AST · строки 1587–1593

```
1591 Вызывает non_distributed_brandes_betweenness_centrality_dispatch2(pg, g, centrality, edge_centrality_map, vertex_index, sources)
```

<a id="sym-1661408"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1600 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 1600–1619

```
1603 Операция — typedef bgl_named_params<Param,Tag,Rest> named_params;
1605 Операция — typedef queue<int> queue_t;
1606 Объявляет — queue_t q;
1608 Операция — typedef typename get_param_type<edge_weight_t, named_params>::type ew_param;
1609 Операция — typedef typename detail::choose_impl_result<mpl::true_, Graph, ew_param, edge_weight_t>::type ew;
1610 Вызывает detail::graph::non_distributed_brandes_betweenness_centrality_dispatch1<ew>::run( pg, g, choose_param(get_param(params, vertex_centrality), dummy_property_map()), choose_param(get_param(params, edge_centrality), dummy_property_map()), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), choose_param(get_param(params, buffer_param_t()), boost::ref(q)), choose_const_pmap(get_param(params, edge_weight), g, edge_weight))
```

<a id="sym-1661409"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1623 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,CentralityMap centrality)
```

AST · строки 1623–1631

```
1626 Операция — typedef queue<int> queue_t;
1627 Объявляет — queue_t q;
1629 Вызывает detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2( pg, g, centrality, dummy_property_map(), get(vertex_index, g), boost::ref(q))
```

<a id="sym-1661410"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1636 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,Buffer sources)
```

AST · строки 1636–1641

```
1639 Вызывает detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2( pg, g, centrality, dummy_property_map(), get(vertex_index, g), sources)
```

<a id="sym-1661411"></a>

## boost::non_distributed_brandes_betweenness_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1646 · function

```
void boost::non_distributed_brandes_betweenness_centrality(const ProcessGroup & pg,const Graph & g,CentralityMap centrality,EdgeCentralityMap edge_centrality_map,Buffer sources)
```

AST · строки 1646–1653

```
1651 Вызывает detail::graph::non_distributed_brandes_betweenness_centrality_dispatch2( pg, g, centrality, edge_centrality_map, get(vertex_index, g), sources)
```

<a id="sym-1661412"></a>

## boost::central_point_dominance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/betweenness_centrality.hpp, строка 1659 · function

```
property_traits<CentralityMap>::value_type boost::central_point_dominance(const Graph & g,CentralityMap centrality BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 1659–1696

```
1662 Объявляет — using std::max;
1664 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
1665 Операция — typedef typename property_traits<CentralityMap>::value_type centrality_type;
1666 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
1668 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
1670 Объявляет — process_group_type pg = boost::graph::parallel::process_group(g);
1672 Объявляет — vertices_size_type n = num_vertices(g);
1674 Объявляет — using boost::parallel::all_reduce;
1675 Записывает в n значение all_reduce(pg, n, std::plus<vertices_size_type>())
1678 Объявляет — centrality_type max_centrality(0);
1679 Объявляет — vertex_iterator v, v_end;
1680 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
1681   Записывает в max_centrality значение (max)(max_centrality, get(centrality, *v))
1685 Записывает в max_centrality значение all_reduce(pg, max_centrality, boost::parallel::maximum<centrality_type>())
1688 Объявляет — centrality_type sum(0);
1689 Цикл — for (boost::tie(v, v_end) = vertices(g); v != v_end; ++v)
1690   Обновляет sum операцией += с (max_centrality - get(centrality, *v))
1693 Записывает в sum значение all_reduce(pg, sum, std::plus<centrality_type>())
1695 Возвращает sum/(n-1)
```

<a id="sym-1661413"></a>

## boost::graph::distributed::boman_et_al_graph_coloring_stats_t::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 65 · function

```
void boost::graph::distributed::boman_et_al_graph_coloring_stats_t::print(OutputStream & out)
```

AST · строки 65–75

```
67 Операция — out << "Problem = \"Coloring\"\n" << "Algorithm = \"Boman et al\"\n" << "Function = boman_et_al_graph_coloring\n" << "(P) Block size = " << block_size << "\n" << "Wall clock time = " << accounting::print_time(execution_time) << "\nConflicts = " << conflicts << "\n" << "Supersteps = " << supersteps << "\n" << "(R) Colors = " << num_colors << "\n"
```

<a id="sym-1661414"></a>

## boost::graph::distributed::detail::graph_coloring_reduce::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 85 · prototype

```
boost::graph::distributed::detail::graph_coloring_reduce::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661415"></a>

## boost::graph::distributed::detail::graph_coloring_reduce::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 88 · function

```
T boost::graph::distributed::detail::graph_coloring_reduce::operator ()(const Key &) const
```

AST · строки 88–88

```
88 Возвращает (std::numeric_limits<T>::max)()
```

<a id="sym-1661416"></a>

## boost::graph::distributed::detail::graph_coloring_reduce::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 90 · function

```
T boost::graph::distributed::detail::graph_coloring_reduce::operator ()(const Key &,T,T y) const
```

AST · строки 90–90

```
90 Возвращает y
```

<a id="sym-1661417"></a>

## boost::graph::distributed::first_fit_color::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 98 · function

```
Color boost::graph::distributed::first_fit_color::operator ()(const std::vector<T> & marked,T marked_true)
```

AST · строки 98–104

```
100 Объявляет — Color k = 0;
101 Цикл с условием — while (k < (Color)marked.size() && marked[k] == marked_true)
102   Операция — ++k
103 Возвращает k
```

<a id="sym-1661418"></a>

## boost::graph::distributed::boman_et_al_graph_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 110 · function

```
property_traits<ColorMap>::value_type boost::graph::distributed::boman_et_al_graph_coloring(const DistributedGraph & g,ColorMap color,typename graph_traits<DistributedGraph>::vertices_size_type s,ChooseColor choose_color,VertexOrdering ordering,VertexIndexMap vertex_index)
```

AST с фрагментами · строки 110–326

```
117 Объявляет — using namespace boost::graph::parallel;
118 Объявляет — using boost::parallel::all_reduce;
120 Объявляет — typename property_map<DistributedGraph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
123 Операция — typedef typename process_group_type<DistributedGraph>::type process_group_type;
125 Операция — typedef typename process_group_type::process_id_type process_id_type;
126 Операция — typedef typename graph_traits<DistributedGraph>::vertex_descriptor Vertex;
127 Операция — typedef typename graph_traits<DistributedGraph>::vertices_size_type vertices_size_type;
129 Операция — typedef typename property_traits<ColorMap>::value_type color_type;
130 Операция — typedef unsigned long long iterations_type;
131 Операция — typedef typename std::vector<Vertex>::iterator vertex_set_iterator;
132 Операция — typedef std::pair<Vertex, color_type> message_type;
134 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
135   Записывает в boman_et_al_graph_coloring_stats.block_size значение s
136   Записывает в boman_et_al_graph_coloring_stats.execution_time значение accounting::get_time()
137   Записывает в boman_et_al_graph_coloring_stats.conflicts значение 0
138   Записывает в boman_et_al_graph_coloring_stats.supersteps значение 0
142 Объявляет — color_type no_color = (std::numeric_limits<color_type>::max)();
143 Вызывает BGL_FORALL_VERTICES_T(v, g, DistributedGraph)
144 Вызывает put(color, v, no_color)
145 Вызывает color.set_reduce(detail::graph_coloring_reduce<color_type>())
148 Операция — typedef typename process_group_type::communication_category communication_category;
150 Объявляет — static const bool asynchronous = is_convertible<communication_category, boost::parallel::immediate_process_group_tag>::value;
152 Объявляет — process_group_type pg = process_group(g);
155 Объявляет — std::vector<Vertex> vertices_to_color(vertices(g).first, vertices(g).second);
157 Объявляет — iterations_type iter_num = 1, outer_iter_num = 1;
158 Объявляет — std::vector<iterations_type> marked;
159 Объявляет — std::vector<iterations_type> marked_conflicting(num_vertices(g), 0);
160 Объявляет — std::vector<bool> sent_to_processors;
162 Объявляет — std::size_t rounds = vertices_to_color.size() / s + (vertices_to_color.size() % s == 0? 0 : 1);
164 Записывает в rounds значение all_reduce(pg, rounds, boost::parallel::maximum<std::size_t>())
166 Ветка препроцессора — #ifdef PBGL_GRAPH_COLORING_DEBUG
167   Операция — std::cerr << "Number of rounds = " << rounds << std::endl
170 Цикл с условием — while (rounds > 0)
171   Если (!vertices_to_color.empty())
173     Объявляет — std::vector<Vertex> conflicting_vertices;
175     Объявляет — vertex_set_iterator first = vertices_to_color.begin();
176     Цикл с условием — while (first != vertices_to_color.end())
178       Объявляет — vertex_set_iterator start = first;
179       Цикл — for (vertices_size_type counter = s; first != vertices_to_color.end() && counter > 0; ++first, --counter)
183         Вызывает sent_to_processors.assign(num_processes(pg), false)
184         Записывает в sent_to_processors[process_id(pg)] значение true
187         Вызывает BGL_FORALL_OUTEDGES_T(*first, e, g, DistributedGraph)
188         Объявляет — color_type k = get(color, target(e, g));
189         Если (k != no_color)
190           Если (k >= (color_type)marked.size())
190             Вызывает marked.resize(k + 1, 0)
191           Записывает в marked[k] значение iter_num
196         Вызывает put(color, *first, choose_color(marked, iter_num))
198         Ветка препроцессора — #ifdef PBGL_GRAPH_COLORING_DEBUG
199           Операция — std::cerr << "Chose color " << get(color, *first) << " for vertex " << *first << std::endl
204         Вызывает BGL_FORALL_OUTEDGES_T(*first, e, g, DistributedGraph)
205         Если (!sent_to_processors[get(owner, target(e, g))])
206           Вызывает send(pg, get(owner, target(e, g)), 17, message_type(source(e, g), get(color, source(e, g))))
208           Записывает в sent_to_processors[get(owner, target(e, g))] значение true
212         Операция — ++iter_num
216       Если (!asynchronous)
217         Операция — --rounds
218         Вызывает synchronize(pg)
222       Цикл с условием — while (optional<std::pair<process_id_type, int> > stp = probe(pg))
223         Вызывает BOOST_ASSERT(stp->second == 17)
224         Объявляет — message_type msg;
225         Вызывает receive(pg, stp->first, stp->second, msg)
226         Вызывает cache(color, msg.first, msg.second)
227         Ветка препроцессора — #ifdef PBGL_GRAPH_COLORING_DEBUG
228           Операция — std::cerr << "Cached color " << msg.second << " for vertex " << msg.first << std::endl
235       Цикл — for (vertex_set_iterator vi = start; vi != first; ++vi)
236         Объявляет — Vertex v = *vi;
237         Вложенное определение — BGL_FORALL_OUTEDGES_T(v, e, g, DistributedGraph) {
255       Ветка препроцессора — #ifdef PBGL_ACCOUNTING
256         Обновляет boman_et_al_graph_coloring_stats.conflicts операцией += с conflicting_vertices.size()
261     Если (asynchronous)
261       Вызывает synchronize(pg)
262     Иначе
263       Цикл с условием — while (rounds > 0)
264         Вызывает synchronize(pg)
265         Операция — --rounds
268     Вызывает conflicting_vertices.swap(vertices_to_color)
269     Операция — ++outer_iter_num
270   Иначе
271     Если (asynchronous)
271       Вызывает synchronize(pg)
272     Иначе
273       Цикл с условием — while (rounds > 0)
274         Вызывает synchronize(pg)
275         Операция — --rounds
281   Цикл с условием — while (optional<std::pair<process_id_type, int> > stp = probe(pg))
282     Вызывает BOOST_ASSERT(stp->second == 17)
283     Объявляет — message_type msg;
284     Вызывает receive(pg, stp->first, stp->second, msg)
285     Вызывает cache(color, msg.first, msg.second)
288   Записывает в rounds значение vertices_to_color.size() / s + (vertices_to_color.size() % s == 0? 0 : 1)
290   Записывает в rounds значение all_reduce(pg, rounds, boost::parallel::maximum<std::size_t>())
292   Ветка препроцессора — #ifdef PBGL_ACCOUNTING
293     Операция — ++boman_et_al_graph_coloring_stats.supersteps
298 Объявляет — color_type num_colors = 0;
299 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
311 Записывает в num_colors значение all_reduce(pg, num_colors, boost::parallel::maximum<color_type>())
315 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
316   Записывает в boman_et_al_graph_coloring_stats.execution_time значение accounting::get_time() - boman_et_al_graph_coloring_stats.execution_time
319   Записывает в boman_et_al_graph_coloring_stats.conflicts значение all_reduce(pg, boman_et_al_graph_coloring_stats.conflicts, std::plus<color_type>())
322   Записывает в boman_et_al_graph_coloring_stats.num_colors значение num_colors
325 Возвращает num_colors
```

<a id="sym-1661419"></a>

## boost::graph::distributed::boman_et_al_graph_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 332 · function

```
property_traits<ColorMap>::value_type boost::graph::distributed::boman_et_al_graph_coloring(const DistributedGraph & g,ColorMap color,typename graph_traits<DistributedGraph>::vertices_size_type s,ChooseColor choose_color,VertexOrdering ordering)
```

AST · строки 332–339

```
337 Возвращает boman_et_al_graph_coloring(g, color, s, choose_color, ordering, get(vertex_index, g))
```

<a id="sym-1661420"></a>

## boost::graph::distributed::boman_et_al_graph_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 343 · function

```
property_traits<ColorMap>::value_type boost::graph::distributed::boman_et_al_graph_coloring(const DistributedGraph & g,ColorMap color,typename graph_traits<DistributedGraph>::vertices_size_type s,ChooseColor choose_color)
```

AST · строки 343–353

```
349 Операция — typedef typename graph_traits<DistributedGraph>::vertex_descriptor vertex_descriptor;
351 Возвращает boman_et_al_graph_coloring(g, color, s, choose_color, std::less<vertex_descriptor>())
```

<a id="sym-1661421"></a>

## boost::graph::distributed::boman_et_al_graph_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/boman_et_al_graph_coloring.hpp, строка 357 · function

```
property_traits<ColorMap>::value_type boost::graph::distributed::boman_et_al_graph_coloring(const DistributedGraph & g,ColorMap color,typename graph_traits<DistributedGraph>::vertices_size_type s=100)
```

AST · строки 357–364

```
362 Операция — typedef typename property_traits<ColorMap>::value_type Color;
363 Возвращает boman_et_al_graph_coloring(g, color, s, first_fit_color<Color>())
```

<a id="sym-1661422"></a>

## boost::detail::darken_and_push::darken_and_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 44 · function

```
boost::detail::darken_and_push::darken_and_push(const ColorMap & color)
```

AST · строки 44–44

```
44 Инициализирует — : color(color)
44 Пустое тело функции.
```

<a id="sym-1661423"></a>

## boost::detail::darken_and_push::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 46 · function

```
bool boost::detail::darken_and_push::operator ()(const argument_type & value) const
```

AST · строки 46–56

```
48 Операция — typedef color_traits<typename property_traits<ColorMap>::value_type> Color;
50 Если (get(color, value) == Color::white())
51   Вызывает put(color, value, Color::gray())
52   Возвращает true
53 Иначе
54   Возвращает false
```

<a id="sym-1661424"></a>

## boost::detail::has_not_been_seen::has_not_been_seen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 66 · function

```
boost::detail::has_not_been_seen::has_not_been_seen()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1661425"></a>

## boost::detail::has_not_been_seen::has_not_been_seen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 68 · function

```
boost::detail::has_not_been_seen::has_not_been_seen(std::size_t n,IndexMap index_map)
```

AST · строки 68–69

```
69 Инициализирует — : seen(n), index_map(index_map)
69 Пустое тело функции.
```

<a id="sym-1661426"></a>

## boost::detail::has_not_been_seen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 72 · function

```
result_type boost::detail::has_not_been_seen::operator ()(Key key)
```

AST · строки 72–77

```
74 Объявляет — bool result = seen[get(index_map, key)];
75 Записывает в seen[get(index_map, key)] значение true
76 Возвращает !result
```

<a id="sym-1661427"></a>

## boost::detail::has_not_been_seen::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 79 · function

```
void boost::detail::has_not_been_seen::swap(has_not_been_seen & other)
```

AST · строки 79–84

```
81 Объявляет — using std::swap;
82 Вызывает swap(seen, other.seen)
83 Вызывает swap(index_map, other.index_map)
```

<a id="sym-1661428"></a>

## boost::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 93 · function

```
void boost::detail::swap(has_not_been_seen<IndexMap> & x,has_not_been_seen<IndexMap> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает x.swap(y)
```

<a id="sym-1661429"></a>

## boost::detail::parallel_bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 101 · function

```
void boost::detail::parallel_bfs_helper(DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,BufferRef Q,VertexIndexMap)
```

AST · строки 101–112

```
109 Вызывает set_property_map_role(vertex_color, color)
110 Вызывает color.set_consistency_model(0)
111 Вызывает breadth_first_search(g, s, Q.ref, vis, color)
```

<a id="sym-1661430"></a>

## boost::detail::parallel_bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 116 · function

```
void boost::detail::parallel_bfs_helper(DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,boost::param_not_found,VertexIndexMap vertex_index)
```

AST · строки 116–144

```
124 Объявляет — using boost::graph::parallel::process_group;
126 Операция — typedef graph_traits<DistributedGraph> Traits;
127 Операция — typedef typename Traits::vertex_descriptor Vertex;
128 Операция — typedef typename boost::graph::parallel::process_group_type<DistributedGraph>::type process_group_type;
131 Вызывает set_property_map_role(vertex_color, color)
132 Вызывает color.set_consistency_model(0)
135 Операция — typedef typename property_map<DistributedGraph, vertex_owner_t> ::const_type vertex_owner_map;
137 Операция — typedef boost::graph::distributed::distributed_queue< process_group_type, vertex_owner_map, queue<Vertex>, detail::darken_and_push<ColorMap> > queue_t;
140 Объявляет — queue_t Q(process_group(g), get(vertex_owner, g), detail::darken_and_push<ColorMap>(color));
143 Вызывает breadth_first_search(g, s, Q, vis, color)
```

<a id="sym-1661431"></a>

## boost::detail::bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/breadth_first_search.hpp, строка 148 · function

```
void boost::detail::bfs_helper(DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,const bgl_named_params<P,T,R> & params,boost::mpl::true_)
```

AST · строки 148–159

```
156 Вызывает parallel_bfs_helper (g, s, color, vis, get_param(params, buffer_param_t()), choose_const_pmap(get_param(params, vertex_index), g, vertex_index))
```

<a id="sym-1661432"></a>

## boost::compressed_sparse_row_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 97 · prototype

```
vertex_descriptor boost::compressed_sparse_row_graph::null_vertex()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1661.md#sym-1660021) · [вариант 2](symbols-1661.md#sym-1660063)

<a id="sym-1661433"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 154 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 154–155

```
155 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(pg, 0))
155 Пустое тело функции.
```

<a id="sym-1661434"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 157 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const GraphProperty & prop,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 157–159

```
159 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(pg, 0))
159 Пустое тело функции.
```

<a id="sym-1661435"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 161 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 161–165

```
163 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(pg, 0)), m_base(numverts)
165 Пустое тело функции.
```

<a id="sym-1661436"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 167 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts,const GraphProperty & prop,const ProcessGroup & pg=ProcessGroup ())
```

AST · строки 167–172

```
170 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(pg, 0)), m_base(numverts)
172 Пустое тело функции.
```

<a id="sym-1661437"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 175 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist)
```

AST · строки 175–178

```
178 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(numverts)
178 Пустое тело функции.
```

<a id="sym-1661438"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 181 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts,const GraphProperty & prop,const ProcessGroup & pg,const Distribution & dist)
```

AST · строки 181–185

```
185 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(numverts)
185 Пустое тело функции.
```

<a id="sym-1661439"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 188 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661440"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 195 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661441"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 203 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661442"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 212 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661443"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 221 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,edges_size_type numedges=0,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661444"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 229 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661445"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 237 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,edges_size_type numedges=0,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661446"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 247 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661447"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 256 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661448"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 264 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661449"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 273 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661450"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 283 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661451"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 293 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661452"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 301 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661453"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 310 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,std::vector<edge_bundled> & edge_props,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661454"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 319 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,std::vector<edge_bundled> & edge_props,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661455"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 329 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661456"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 335 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg=ProcessGroup (),const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661457"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 342 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661458"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 350 · prototype

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop=GraphProperty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1661459"></a>

## boost::compressed_sparse_row_graph::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 357 · function

```
base_type & boost::compressed_sparse_row_graph::base()
```

Границы Ctags · строки 357–357

```
357 Возвращает m_base
```

<a id="sym-1661460"></a>

## boost::compressed_sparse_row_graph::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 358 · function

```
const base_type & boost::compressed_sparse_row_graph::base() const
```

Границы Ctags · строки 358–358

```
358 Возвращает m_base
```

<a id="sym-1661461"></a>

## boost::compressed_sparse_row_graph::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 360 · function

```
process_group_type boost::compressed_sparse_row_graph::process_group() const
```

Возвращает результат m_process_group.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает m_process_group.base()
```

<a id="sym-1661462"></a>

## boost::compressed_sparse_row_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 362 · function

```
distribution_type & boost::compressed_sparse_row_graph::distribution()
```

Границы Ctags · строки 362–362

```
362 Возвращает m_distribution
```

<a id="sym-1661463"></a>

## boost::compressed_sparse_row_graph::distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 363 · function

```
const distribution_type & boost::compressed_sparse_row_graph::distribution() const
```

Границы Ctags · строки 363–363

```
363 Возвращает m_distribution
```

<a id="sym-1661464"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 366 · function

```
vertex_bundled & boost::compressed_sparse_row_graph::operator [](vertex_descriptor v)
```

Возвращает результат get с аргументами vertex_bundle, *this, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–369

```
368 Возвращает get(vertex_bundle, *this, v)
```

<a id="sym-1661465"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 371 · function

```
const vertex_bundled & boost::compressed_sparse_row_graph::operator [](vertex_descriptor v) const
```

Возвращает результат get с аргументами vertex_bundle, *this, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 371–374

```
373 Возвращает get(vertex_bundle, *this, v)
```

<a id="sym-1661466"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 376 · function

```
edge_bundled & boost::compressed_sparse_row_graph::operator [](edge_descriptor e)
```

Возвращает результат get с аргументами edge_bundle, *this, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 376–379

```
378 Возвращает get(edge_bundle, *this, e)
```

<a id="sym-1661467"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 381 · function

```
const edge_bundled & boost::compressed_sparse_row_graph::operator [](edge_descriptor e) const
```

Возвращает результат get с аргументами edge_bundle, *this, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–384

```
383 Возвращает get(edge_bundle, *this, e)
```

<a id="sym-1661468"></a>

## boost::compressed_sparse_row_graph::make_vertex_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 388 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::make_vertex_descriptor(process_id_type p,vertex_descriptor v) const
```

AST · строки 388–393

```
390 Объявляет — vertex_descriptor vertex_local_index_bits = sizeof(vertex_descriptor) * CHAR_BIT - processor_bits;
392 Возвращает v | ((vertex_descriptor)p << vertex_local_index_bits)
```

<a id="sym-1661469"></a>

## boost::compressed_sparse_row_graph::local_to_global_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 396 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::local_to_global_vertex(vertex_descriptor v) const
```

AST · строки 396–399

```
398 Возвращает make_vertex_descriptor(process_id(m_process_group), v)
```

<a id="sym-1661470"></a>

## boost::compressed_sparse_row_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 402 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::add_vertex()
```

AST · строки 402–408

```
404 Объявляет — typename graph_traits<base_type>::vertex_descriptor v = boost::add_vertex(m_base);
407 Возвращает make_vertex_descriptor(process_id(m_process_group), v)
```

<a id="sym-1661471"></a>

## boost::compressed_sparse_row_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 410 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::add_vertex(const vertex_bundled & p)
```

AST · строки 410–416

```
412 Объявляет — typename graph_traits<base_type>::vertex_descriptor v = boost::add_vertex(m_base, p);
415 Возвращает make_vertex_descriptor(process_id(m_process_group), v)
```

<a id="sym-1661472"></a>

## boost::compressed_sparse_row_graph::add_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 418 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::add_vertices(vertices_size_type count)
```

AST · строки 418–424

```
420 Объявляет — typename graph_traits<base_type>::vertex_descriptor v = boost::add_vertices(count, m_base);
423 Возвращает make_vertex_descriptor(process_id(m_process_group), v)
```

<a id="sym-1661473"></a>

## boost::compressed_sparse_row_graph::add_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 428 · function

```
void boost::compressed_sparse_row_graph::add_edges(InputIterator first,InputIterator last)
```

AST · строки 428–429

```
429 Вызывает boost::add_edges_global(first, last, get(vertex_local, *this), m_base)
```

<a id="sym-1661474"></a>

## boost::compressed_sparse_row_graph::add_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 433 · function

```
void boost::compressed_sparse_row_graph::add_edges(InputIterator first,InputIterator last,EdgePropertyIterator ep_iter,EdgePropertyIterator ep_iter_end)
```

AST · строки 433–437

```
436 Вызывает boost::add_edges_global(first, last, ep_iter, ep_iter_end, get(vertex_local, *this), m_base)
```

<a id="sym-1661475"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 441 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted(InputIterator first,InputIterator last)
```

AST · строки 441–443

```
442 Вызывает boost::add_edges_sorted_global(first, last, get(vertex_local, *this), m_base)
```

<a id="sym-1661476"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 447 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted(InputIterator first_sorted,InputIterator last_sorted,EdgePropertyIterator ep_iter_sorted)
```

AST · строки 447–450

```
449 Вызывает boost::add_edges_sorted_global(first_sorted, last_sorted, ep_iter_sorted, get(vertex_local, *this), m_base)
```

<a id="sym-1661477"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 491 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::null_vertex()
```

AST · строки 491–494

```
493 Возвращает graph_traits<base_type>::null_vertex()
```

<a id="sym-1661478"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 500 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::source(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor e,const BOOST_DISTRIB_CSR_GRAPH_TYPE &)
```

AST · строки 500–502

```
502 Возвращает e.src
```

<a id="sym-1661479"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 506 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::target(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor e,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 506–508

```
508 Возвращает target(e, g.base())
```

<a id="sym-1661480"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 513 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator> boost::out_edges(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor u,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 513–525

```
516 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type edges_size_type;
518 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor ed;
519 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator it;
520 Объявляет — edges_size_type u_local = get(vertex_local, g, u);
521 Объявляет — edges_size_type u_row_start = g.base().m_forward.m_rowstart[u_local];
522 Объявляет — edges_size_type next_row_start = g.base().m_forward.m_rowstart[u_local + 1];
523 Возвращает std::make_pair(it(ed(u, u_row_start)), it(ed(u, (std::max)(u_row_start, next_row_start))))
```

<a id="sym-1661481"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 529 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::degree_size_type boost::out_degree(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor u,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 529–533

```
532 Возвращает out_degree(get(vertex_local, g, u), g.base())
```

<a id="sym-1661482"></a>

## boost::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 538 · function

```
void boost::synchronize(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 538–541

```
540 Вызывает synchronize(g.process_group())
```

<a id="sym-1661483"></a>

## boost::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 545 · function

```
ProcessGroup boost::process_group(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

Возвращает результат g.process_group без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–546

```
546 Возвращает g.process_group()
```

<a id="sym-1661484"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 554 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::adjacency_iterator,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::adjacency_iterator> boost::adjacent_vertices(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor u,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 554–558

```
557 Возвращает adjacent_vertices(get(vertex_local, g, u), g.base())
```

<a id="sym-1661485"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 576 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::vertex_iterator()
```

AST · строки 576–576

```
576 Пустое тело функции.
```

<a id="sym-1661486"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 578 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::vertex_iterator(Vertex v,const self_type * graph)
```

AST · строки 578–579

```
579 Инициализирует — : inherited(counting_iterator<Vertex>(v)), graph(graph)
579 Пустое тело функции.
```

<a id="sym-1661487"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 581 · function

```
Vertex boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator::dereference() const
```

AST · строки 581–584

```
583 Возвращает graph->local_to_global_vertex(*(this->base_reference()))
```

<a id="sym-1661488"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 594 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::degree_size_type boost::num_vertices(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 594–597

```
596 Возвращает num_vertices(g.base())
```

<a id="sym-1661489"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 602 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator> boost::vertices(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 602–608

```
604 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_iterator vertex_iterator;
606 Возвращает std::make_pair(vertex_iterator(0, &g), vertex_iterator(num_vertices(g), &g))
```

<a id="sym-1661490"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 624 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::edge_iterator()
```

AST · строки 624–624

```
624 Инициализирует — : graph(0), current_edge(), end_of_this_vertex(0)
624 Пустое тело функции.
```

<a id="sym-1661491"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 626 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::edge_iterator(const compressed_sparse_row_graph & graph,edge_descriptor current_edge,EdgeIndex end_of_this_vertex)
```

AST · строки 626–634

```
629 Инициализирует — : graph(&graph), local_src(current_edge.src), current_edge(current_edge), end_of_this_vertex(end_of_this_vertex)
633 Записывает в current_edge.src значение graph.local_to_global_vertex(current_edge.src)
```

<a id="sym-1661492"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 637 · function

```
reference boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator *() const
```

AST · строки 637–637

```
637 Возвращает current_edge
```

<a id="sym-1661493"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 638 · function

```
pointer boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ->() const
```

Применяет унарный оператор & к current_edge и возвращает результат.

AST · строки 638–638

```
638 Возвращает &current_edge
```

<a id="sym-1661494"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 640 · function

```
bool boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ==(const edge_iterator & o) const
```

Результат определяет оператор == для левого операнда current_edge и правого операнда o.current_edge.

AST · строки 640–642

```
641 Возвращает current_edge == o.current_edge
```

<a id="sym-1661495"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 643 · function

```
bool boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator !=(const edge_iterator & o) const
```

Результат определяет оператор != для левого операнда current_edge и правого операнда o.current_edge.

AST · строки 643–645

```
644 Возвращает current_edge != o.current_edge
```

<a id="sym-1661496"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 647 · function

```
edge_iterator & boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ++()
```

Границы Ctags · строки 647–656

```
649 Операция — ++current_edge.idx
650 Цикл с условием — while (current_edge.idx == end_of_this_vertex && local_src < num_vertices(*graph)-1)
651   Операция — ++local_src
652   Записывает в current_edge.src значение graph->local_to_global_vertex(local_src)
653   Записывает в end_of_this_vertex значение graph->base().m_forward.m_rowstart[local_src + 1]
655 Возвращает *this
```

<a id="sym-1661497"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 658 · function

```
edge_iterator boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator::operator ++(int)
```

AST · строки 658–662

```
659 Объявляет — edge_iterator temp = *this;
660 Операция — ++*this
661 Возвращает temp
```

<a id="sym-1661498"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 673 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type boost::num_edges(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 673–676

```
675 Возвращает g.base().m_forward.m_column.size()
```

<a id="sym-1661499"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 681 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator> boost::edges(const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 681–696

```
683 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor Vertex;
684 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_iterator ei;
685 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor edgedesc;
686 Если (g.base().m_forward.m_rowstart.size() == 1 || g.base().m_forward.m_column.empty())
688   Возвращает std::make_pair(ei(), ei())
689 Иначе
691   Объявляет — Vertex src = 0;
692   Цикл с условием — while (g.base().m_forward.m_rowstart[src + 1] == 0)
692     Операция — ++src
693   Возвращает std::make_pair(ei(g, edgedesc(src, 0), g.base().m_forward.m_rowstart[src + 1]), ei(g, edgedesc(num_vertices(g), g.base().m_forward.m_column.size()), 0))
```

<a id="sym-1661500"></a>

## boost::local_vertex::local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 705 · function

```
boost::local_vertex::local_vertex(OwnerMap owner,ProcessId id)
```

AST · строки 705–706

```
706 Инициализирует — : owner(owner), id(id)
706 Пустое тело функции.
```

<a id="sym-1661501"></a>

## boost::local_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 709 · function

```
bool boost::local_vertex::operator ()(Vertex x)
```

AST · строки 709–710

```
710 Возвращает get(owner, x) == id
```

<a id="sym-1661502"></a>

## boost::local_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 713 · function

```
bool boost::local_vertex::operator ()(Vertex x) const
```

AST · строки 713–714

```
714 Возвращает get(owner, x) == id
```

<a id="sym-1661503"></a>

## boost::local_edge::local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 725 · function

```
boost::local_edge::local_edge(OwnerMap owner,ProcessId id)
```

AST · строки 725–726

```
726 Инициализирует — : owner(owner), id(id)
726 Пустое тело функции.
```

<a id="sym-1661504"></a>

## boost::local_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 729 · function

```
bool boost::local_edge::operator ()(std::pair<Vertex,Vertex> & x)
```

AST · строки 729–730

```
730 Возвращает get(owner, x.first) == id
```

<a id="sym-1661505"></a>

## boost::local_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 733 · function

```
bool boost::local_edge::operator ()(const std::pair<Vertex,Vertex> & x) const
```

AST · строки 733–734

```
734 Возвращает get(owner, x.first) == id
```

<a id="sym-1661506"></a>

## boost::index_to_vertex_iterator::index_to_vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 753 · function

```
boost::index_to_vertex_iterator::index_to_vertex_iterator(IndexIterator index,const Graph & g)
```

AST · строки 753–755

```
755 Инициализирует — : index(index), g(g), current(to_edge(*index))
755 Пустое тело функции.
```

<a id="sym-1661507"></a>

## boost::index_to_vertex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 757 · function

```
reference boost::index_to_vertex_iterator::operator *()
```

AST · строки 757–757

```
757 Записывает в current значение to_edge(*index)
757 Возвращает current
```

<a id="sym-1661508"></a>

## boost::index_to_vertex_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 758 · function

```
pointer boost::index_to_vertex_iterator::operator ->()
```

AST · строки 758–758

```
758 Записывает в current значение to_edge(*index)
758 Возвращает &current
```

<a id="sym-1661509"></a>

## boost::index_to_vertex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 760 · function

```
index_to_vertex_iterator & boost::index_to_vertex_iterator::operator ++()
```

Границы Ctags · строки 760–764

```
762 Операция — ++index
763 Возвращает *this
```

<a id="sym-1661510"></a>

## boost::index_to_vertex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 766 · function

```
index_to_vertex_iterator boost::index_to_vertex_iterator::operator ++(int)
```

AST · строки 766–771

```
768 Объявляет — index_to_vertex_iterator temp(*this);
769 Операция — ++(*this)
770 Возвращает temp
```

<a id="sym-1661511"></a>

## boost::index_to_vertex_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 773 · function

```
bool boost::index_to_vertex_iterator::operator ==(const index_to_vertex_iterator & other) const
```

Результат определяет оператор == для левого операнда index и правого операнда other.index.

AST · строки 773–774

```
774 Возвращает index == other.index
```

<a id="sym-1661512"></a>

## boost::index_to_vertex_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 776 · function

```
bool boost::index_to_vertex_iterator::operator !=(const index_to_vertex_iterator & other) const
```

AST · строки 776–777

```
777 Возвращает !(*this == other)
```

<a id="sym-1661513"></a>

## boost::index_to_vertex_iterator::to_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 780 · function

```
value_type boost::index_to_vertex_iterator::to_edge(const typename std::iterator_traits<IndexIterator>::value_type & x)
```

AST · строки 780–781

```
781 Возвращает std::make_pair(vertex(x.first, g), vertex(x.second, g))
```

<a id="sym-1661514"></a>

## boost::index_to_vertex_func::index_to_vertex_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 796 · function

```
boost::index_to_vertex_func::index_to_vertex_func(const Distribution & dist,const Graph & g)
```

AST · строки 796–797

```
797 Инициализирует — : dist(dist), g(g)
797 Пустое тело функции.
```

<a id="sym-1661515"></a>

## boost::index_to_vertex_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 800 · function

```
result_type boost::index_to_vertex_func::operator ()(const base_iterator_type & p) const
```

AST · строки 800–803

```
802 Возвращает std::make_pair(vertex(p.first, g), vertex(p.second, g))
```

<a id="sym-1661516"></a>

## boost::make_index_to_vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 815 · function

```
boost::transform_iterator<index_to_vertex_func<Distribution,Graph>,IndexIterator> boost::make_index_to_vertex_iterator(IndexIterator it,const Distribution & dist,const Graph & g)
```

AST · строки 815–819

```
817 Возвращает boost::make_transform_iterator( it, index_to_vertex_func<Distribution, Graph>(dist, g))
```

<a id="sym-1661517"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 827 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 827–842

```
832 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
842 Пустое тело функции.
```

<a id="sym-1661518"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 847 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 847–863

```
853 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
863 Пустое тело функции.
```

<a id="sym-1661519"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 868 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 868–885

```
874 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), ep_iter, m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
885 Пустое тело функции.
```

<a id="sym-1661520"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 891 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 891–909

```
898 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), ep_iter, m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
909 Пустое тело функции.
```

<a id="sym-1661521"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 914 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,edges_size_type numedges,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 914–930

```
920 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_sorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), m_distribution.block_size(process_id(m_process_group), numverts), prop)
930 Пустое тело функции.
```

<a id="sym-1661522"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 935 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 935–951

```
941 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_sorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), m_distribution.block_size(process_id(m_process_group), numverts), prop)
951 Пустое тело функции.
```

<a id="sym-1661523"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 956 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,edges_size_type numedges,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 956–974

```
963 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_sorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), ep_iter, get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), m_distribution.block_size(process_id(m_process_group), numverts), prop)
974 Пустое тело функции.
```

<a id="sym-1661524"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 980 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 980–998

```
987 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_sorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), ep_iter, get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), m_distribution.block_size(process_id(m_process_group), numverts), prop)
998 Пустое тело функции.
```

<a id="sym-1661525"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1003 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1003–1019

```
1009 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_multi_pass_global, make_index_to_vertex_iterator(edge_begin, parallel::block(m_process_group, numverts), *this), make_index_to_vertex_iterator(edge_end, parallel::block(m_process_group, numverts), *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1019 Пустое тело функции.
```

<a id="sym-1661526"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1024 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1024–1041

```
1031 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_multi_pass_global, make_index_to_vertex_iterator(edge_begin, parallel::block(m_process_group, numverts), *this), make_index_to_vertex_iterator(edge_end, parallel::block(m_process_group, numverts), *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1041 Пустое тело функции.
```

<a id="sym-1661527"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1047 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1047–1065

```
1054 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_multi_pass_global, make_index_to_vertex_iterator(edge_begin, parallel::block(m_process_group, numverts), *this), make_index_to_vertex_iterator(edge_end, parallel::block(m_process_group, numverts), *this), ep_iter, m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1065 Пустое тело функции.
```

<a id="sym-1661528"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1071 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1071–1090

```
1079 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_multi_pass_global, make_index_to_vertex_iterator(edge_begin, parallel::block(m_process_group, numverts), *this), make_index_to_vertex_iterator(edge_end, parallel::block(m_process_group, numverts), *this), ep_iter, m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1090 Пустое тело функции.
```

<a id="sym-1661529"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1095 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1095–1117

```
1101 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(m_distribution.block_size(process_id(m_process_group), numverts))
1106 Цикл — for (edges_size_type i = 0; i < sources.size(); ++i)
1107   Записывает в sources[i] значение m_distribution.local(sources[i])
1108   Записывает в targets[i] значение make_vertex_descriptor(m_distribution(targets[i]), m_distribution.local(targets[i]))
1112 Вызывает m_base.assign_sources_and_targets_global( sources, targets, m_distribution.block_size(process_id(m_process_group), numverts), identity_property_map())
```

<a id="sym-1661530"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1122 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1122–1145

```
1129 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(m_distribution.block_size(process_id(m_process_group), numverts))
1134 Цикл — for (edges_size_type i = 0; i < sources.size(); ++i)
1135   Записывает в sources[i] значение m_distribution.local(sources[i])
1136   Записывает в targets[i] значение make_vertex_descriptor(m_distribution(targets[i]), m_distribution.local(targets[i]))
1140 Вызывает m_base.assign_sources_and_targets_global( sources, targets, m_distribution.block_size(process_id(m_process_group), numverts), identity_property_map())
```

<a id="sym-1661531"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1150 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,std::vector<edge_bundled> & edge_props,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1150–1174

```
1157 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(m_distribution.block_size(process_id(m_process_group), numverts))
1162 Цикл — for (edges_size_type i = 0; i < sources.size(); ++i)
1163   Записывает в sources[i] значение m_distribution.local(sources[i])
1164   Записывает в targets[i] значение make_vertex_descriptor(m_distribution(targets[i]), m_distribution.local(targets[i]))
1168 Вызывает m_base.assign_sources_and_targets_global( sources, targets, edge_props, m_distribution.block_size(process_id(m_process_group), numverts), identity_property_map())
```

<a id="sym-1661532"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1179 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(distributed_construct_inplace_from_sources_and_targets_t,std::vector<Source> & sources,std::vector<vertex_descriptor> & targets,std::vector<edge_bundled> & edge_props,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1179–1204

```
1187 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(m_distribution.block_size(process_id(m_process_group), numverts))
1192 Цикл — for (edges_size_type i = 0; i < sources.size(); ++i)
1193   Записывает в sources[i] значение m_distribution.local(sources[i])
1194   Записывает в targets[i] значение make_vertex_descriptor(m_distribution(targets[i]), m_distribution.local(targets[i]))
1198 Вызывает m_base.assign_sources_and_targets_global( sources, targets, edge_props, m_distribution.block_size(process_id(m_process_group), numverts), identity_property_map())
```

<a id="sym-1661533"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1212 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1212–1228

```
1216 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1227 Пустое тело функции.
```

<a id="sym-1661534"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1233 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const GraphProperty & prop)
```

AST · строки 1233–1251

```
1238 Инициализирует — : m_process_group(pg), m_distribution(parallel::block(m_process_group, numverts)), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), ep_iter, m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1250 Пустое тело функции.
```

<a id="sym-1661535"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1256 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1256–1272

```
1261 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1271 Пустое тело функции.
```

<a id="sym-1661536"></a>

## boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1278 · function

```
boost::BOOST_DISTRIB_CSR_GRAPH_TYPE::compressed_sparse_row_graph(InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const ProcessGroup & pg,const Distribution & dist,const GraphProperty & prop)
```

AST · строки 1278–1295

```
1284 Инициализирует — : m_process_group(pg), m_distribution(dist), m_base(edges_are_unsorted_global, index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_begin, *this), index_to_vertex_iterator<InputIterator, BOOST_DISTRIB_CSR_GRAPH_TYPE>(edge_end, *this), m_distribution.block_size(process_id(m_process_group), numverts), get(vertex_local, *this), local_vertex<csr_vertex_owner_map<process_id_type, vertex_descriptor>, process_id_type> (get(vertex_owner, *this), process_id(pg)), prop)
1294 Пустое тело функции.
```

<a id="sym-1661537"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1313 · function

```
std::pair<ProcessID,Key> boost::get(csr_vertex_global_map<ProcessID,Key>,typename csr_vertex_global_map<ProcessID,Key>::key_type k)
```

AST · строки 1313–1321

```
1316 Объявляет — const int local_index_bits = sizeof(Key) * CHAR_BIT - processor_bits;
1317 Объявляет — const Key local_index_mask = Key(-1) >> processor_bits;
1319 Возвращает std::pair<ProcessID, Key>(k >> local_index_bits, k & local_index_mask)
```

<a id="sym-1661538"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1336 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_global_t>::type boost::get(vertex_global_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1336–1341

```
1338 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_global_t> ::type result_type;
1340 Возвращает result_type()
```

<a id="sym-1661539"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1347 · function

```
std::pair<typename ProcessGroup::process_id_type,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor> boost::get(vertex_global_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1347–1353

```
1350 Возвращает get(vertex_global, const_cast<const BOOST_DISTRIB_CSR_GRAPH_TYPE&>(g), k)
```

<a id="sym-1661540"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1358 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_global_t>::const_type boost::get(vertex_global_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1358–1363

```
1360 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_global_t> ::const_type result_type;
1362 Возвращает result_type()
```

<a id="sym-1661541"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1369 · function

```
std::pair<typename ProcessGroup::process_id_type,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor> boost::get(vertex_global_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1369–1382

```
1372 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor vertex_descriptor;
1374 Операция — typedef std::pair<typename ProcessGroup::process_id_type, vertex_descriptor> result_type;
1376 Объявляет — const int local_index_bits = sizeof(vertex_descriptor) * CHAR_BIT - processor_bits;
1378 Объявляет — const vertex_descriptor local_index_mask = vertex_descriptor(-1) >> processor_bits;
1381 Возвращает result_type(k >> local_index_bits, k & local_index_mask)
```

<a id="sym-1661542"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1388 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::vertex(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertices_size_type i,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1388–1393

```
1391 Возвращает g.make_vertex_descriptor(g.distribution()(i), g.distribution().local(i))
```

<a id="sym-1661543"></a>

## boost::edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1400 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator> boost::edge_range(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor i,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor j,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1400–1416

```
1404 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor Vertex;
1405 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type EdgeIndex;
1406 Операция — typedef typename std::vector<Vertex>::const_iterator adj_iter;
1407 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator out_edge_iter;
1408 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor edge_desc;
1409 Объявляет — std::pair<adj_iter, adj_iter> raw_adjacencies = adjacent_vertices(i, g);
1410 Объявляет — std::pair<adj_iter, adj_iter> adjacencies = std::equal_range(raw_adjacencies.first, raw_adjacencies.second, j);
1412 Объявляет — EdgeIndex idx_begin = adjacencies.first - g.base().m_forward.m_column.begin();
1413 Объявляет — EdgeIndex idx_end = adjacencies.second - g.base().m_forward.m_column.begin();
1414 Возвращает std::make_pair(out_edge_iter(edge_desc(i, idx_begin)), out_edge_iter(edge_desc(i, idx_end)))
```

<a id="sym-1661544"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1420 · function

```
std::pair<typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor,bool> boost::edge(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor i,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor j,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1420–1431

```
1424 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::out_edge_iterator out_edge_iter;
1425 Объявляет — std::pair<out_edge_iter, out_edge_iter> range = edge_range(i, j, g);
1426 Если (range.first == range.second)
1427   Возвращает std::make_pair(typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor(), false)
1429 Иначе
1430   Возвращает std::make_pair(*range.first, true)
```

<a id="sym-1661545"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1511 · function

```
ProcessID boost::get(csr_vertex_owner_map<ProcessID,Key> pm,typename csr_vertex_owner_map<ProcessID,Key>::key_type k)
```

AST · строки 1511–1516

```
1514 Объявляет — const int local_index_bits = sizeof(Key) * CHAR_BIT - processor_bits;
1515 Возвращает k >> local_index_bits
```

<a id="sym-1661546"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1531 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_owner_t>::type boost::get(vertex_owner_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1531–1536

```
1533 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_owner_t> ::type result_type;
1535 Возвращает result_type()
```

<a id="sym-1661547"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1540 · function

```
ProcessGroup::process_id_type boost::get(vertex_owner_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1540–1546

```
1543 Возвращает get(vertex_owner, const_cast<const BOOST_DISTRIB_CSR_GRAPH_TYPE&>(g), k)
```

<a id="sym-1661548"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1551 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_owner_t>::const_type boost::get(vertex_owner_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1551–1556

```
1553 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_owner_t> ::const_type result_type;
1555 Возвращает result_type()
```

<a id="sym-1661549"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1560 · function

```
ProcessGroup::process_id_type boost::get(vertex_owner_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1560–1568

```
1563 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor vertex_descriptor;
1565 Объявляет — const int local_index_bits = sizeof(vertex_descriptor) * CHAR_BIT - processor_bits;
1567 Возвращает k >> local_index_bits
```

<a id="sym-1661550"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1586 · function

```
Key boost::get(csr_vertex_local_map<Key> pm,typename csr_vertex_local_map<Key>::key_type k)
```

AST · строки 1586–1591

```
1589 Объявляет — const Key local_index_mask = Key(-1) >> processor_bits;
1590 Возвращает k & local_index_mask
```

<a id="sym-1661551"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1605 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_local_t>::type boost::get(vertex_local_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1605–1610

```
1607 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_local_t> ::type result_type;
1609 Возвращает result_type()
```

<a id="sym-1661552"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1614 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::get(vertex_local_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1614–1620

```
1617 Возвращает get(vertex_local, const_cast<const BOOST_DISTRIB_CSR_GRAPH_TYPE&>(g), k)
```

<a id="sym-1661553"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1625 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_local_t>::const_type boost::get(vertex_local_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1625–1630

```
1627 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_local_t> ::const_type result_type;
1629 Возвращает result_type()
```

<a id="sym-1661554"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1634 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor boost::get(vertex_local_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

AST · строки 1634–1642

```
1637 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor vertex_descriptor;
1639 Объявляет — const vertex_descriptor local_index_mask = vertex_descriptor(-1) >> processor_bits;
1641 Возвращает k & local_index_mask
```

<a id="sym-1661555"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1669 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_index_t>::type boost::get(vertex_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1669–1676

```
1671 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_index_t> ::type result_type;
1674 Возвращает result_type(g.process_group(), get(vertex_global, g), get(vertex_local, g))
```

<a id="sym-1661556"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1680 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertices_size_type boost::get(vertex_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

Возвращает результат get с аргументами vertex_local, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1684

```
1683 Возвращает get(vertex_local, g, k)
```

<a id="sym-1661557"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1689 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_index_t>::const_type boost::get(vertex_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1689–1695

```
1691 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, vertex_index_t> ::const_type result_type;
1693 Возвращает result_type(g.process_group(), get(vertex_global, g), get(vertex_local, g))
```

<a id="sym-1661558"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1699 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertices_size_type boost::get(vertex_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

Возвращает результат get с аргументами vertex_local, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1699–1703

```
1702 Возвращает get(vertex_local, g, k)
```

<a id="sym-1661559"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1714 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_local_index_t>::type boost::get(vertex_local_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

Возвращает результат get с аргументами vertex_local, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1714–1717

```
1716 Возвращает get(vertex_local, g)
```

<a id="sym-1661560"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1721 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertices_size_type boost::get(vertex_local_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

Возвращает результат get с аргументами vertex_local, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1725

```
1724 Возвращает get(vertex_local, g, k)
```

<a id="sym-1661561"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1730 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,vertex_local_index_t>::const_type boost::get(vertex_local_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

Возвращает результат get с аргументами vertex_local, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1730–1733

```
1732 Возвращает get(vertex_local, g)
```

<a id="sym-1661562"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1737 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::vertices_size_type boost::get(vertex_local_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor k)
```

Возвращает результат get с аргументами vertex_local, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1741

```
1740 Возвращает get(vertex_local, g, k)
```

<a id="sym-1661563"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1759 · function

```
std::pair<ProcessID,detail::csr_edge_descriptor<Vertex,EdgeIndex>> boost::get(csr_edge_global_map<ProcessID,Vertex,EdgeIndex> pm,typename csr_edge_global_map<ProcessID,Vertex,EdgeIndex>::key_type k)
```

AST · строки 1759–1767

```
1762 Объявляет — const int local_index_bits = sizeof(Vertex) * CHAR_BIT - processor_bits;
1763 Объявляет — const Vertex local_index_mask = Vertex(-1) >> processor_bits;
1764 Возвращает std::pair<ProcessID, detail::csr_edge_descriptor<Vertex, EdgeIndex> > ((k.src >> local_index_bits), detail::csr_edge_descriptor<Vertex, EdgeIndex>(k.src & local_index_mask, k.idx))
```

<a id="sym-1661564"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1783 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,edge_global_t>::type boost::get(edge_global_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1783–1788

```
1785 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, edge_global_t> ::type result_type;
1787 Возвращает result_type()
```

<a id="sym-1661565"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1794 · function

```
std::pair<typename ProcessGroup::process_id_type,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::base_type::edge_descriptor> boost::get(edge_global_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor k)
```

AST · строки 1794–1800

```
1797 Возвращает get(edge_global, const_cast<const BOOST_DISTRIB_CSR_GRAPH_TYPE&>(g), k)
```

<a id="sym-1661566"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1805 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,edge_global_t>::const_type boost::get(edge_global_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1805–1810

```
1807 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, edge_global_t> ::const_type result_type;
1809 Возвращает result_type()
```

<a id="sym-1661567"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1816 · function

```
std::pair<typename ProcessGroup::process_id_type,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::base_type::edge_descriptor> boost::get(edge_global_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor k)
```

AST с фрагментами · строки 1816–1834

```
1819 Операция — typedef typename BOOST_DISTRIB_CSR_GRAPH_TYPE::vertex_descriptor vertex_descriptor;
1822 Объявляет — const int local_index_bits = sizeof(vertex_descriptor) * CHAR_BIT - processor_bits;
1824 Объявляет — const typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type local_index_mask = typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type(-1) >> processor_bits;
1827 Операция — typedef std::pair<typename ProcessGroup::process_id_type, typename BOOST_DISTRIB_CSR_GRAPH_TYPE::base_type::edge_descriptor> result_type;
1831 Возвращает result_type(k.src >> local_index_bits, typename BOOST_DISTRIB_CSR_GRAPH_TYPE::base_type::edge_descriptor (k.src & local_index_mask, k.idx))
```

<a id="sym-1661568"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1856 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,edge_index_t>::type boost::get(edge_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1856–1862

```
1858 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, edge_index_t> ::type result_type;
1860 Возвращает result_type(g.process_group(), get(edge_global, g), get(edge_index, g.base()))
```

<a id="sym-1661569"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1866 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type boost::get(edge_index_t,BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor k)
```

AST · строки 1866–1870

```
1869 Возвращает k.idx
```

<a id="sym-1661570"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1875 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,edge_index_t>::const_type boost::get(edge_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1875–1881

```
1877 Операция — typedef typename property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE, edge_index_t> ::const_type result_type;
1879 Возвращает result_type(g.process_group(), get(edge_global, g), get(edge_index, g.base()))
```

<a id="sym-1661571"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1885 · function

```
BOOST_DISTRIB_CSR_GRAPH_TYPE::edges_size_type boost::get(edge_index_t,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g,typename BOOST_DISTRIB_CSR_GRAPH_TYPE::edge_descriptor k)
```

AST · строки 1885–1889

```
1888 Возвращает k.idx
```

<a id="sym-1661572"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1927 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,Tag>::type boost::get(Tag tag,BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1927–1942

```
1929 Операция — typedef BOOST_DISTRIB_CSR_GRAPH_TYPE Graph;
1930 Операция — typedef typename property_map<Graph, Tag>::type result_type;
1931 Операция — typedef typename property_traits<result_type>::value_type value_type;
1932 Операция — typedef typename property_reduce<Tag>::template apply<value_type> reduce;
1935 Операция — typedef typename mpl::if_<is_same<typename detail::property_kind_from_graph<Graph, Tag>::type, vertex_property_tag>, vertex_global_t, edge_global_t>::type global_map_t;
1940 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(tag, g.base()), reduce())
```

<a id="sym-1661573"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/compressed_sparse_row_graph.hpp, строка 1946 · function

```
property_map<BOOST_DISTRIB_CSR_GRAPH_TYPE,Tag>::const_type boost::get(Tag tag,const BOOST_DISTRIB_CSR_GRAPH_TYPE & g)
```

AST · строки 1946–1962

```
1948 Операция — typedef BOOST_DISTRIB_CSR_GRAPH_TYPE Graph;
1949 Операция — typedef typename property_map<Graph, Tag>::const_type result_type;
1950 Операция — typedef typename property_traits<result_type>::value_type value_type;
1951 Операция — typedef typename property_reduce<Tag>::template apply<value_type> reduce;
1954 Операция — typedef typename property_traits<result_type>::key_type descriptor;
1955 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1956 Операция — typedef typename mpl::if_<is_same<descriptor, vertex_descriptor>, vertex_global_t, edge_global_t>::type global_map_t;
1960 Возвращает result_type(g.process_group(), get(global_map_t(), g), get(tag, g.base()), reduce())
```

<a id="sym-1661574"></a>

## boost::concepts::DistributedVertexListGraphConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/concepts.hpp, строка 45 · function

```
void boost::concepts::DistributedVertexListGraphConcept::constraints()
```

AST · строки 45–62

```
46 Вызывает BOOST_CONCEPT_ASSERT(( GraphConcept<G> ))
47 Вызывает BOOST_CONCEPT_ASSERT(( MultiPassInputIteratorConcept<vertex_iterator> ))
48 Вызывает BOOST_CONCEPT_ASSERT(( ConvertibleConcept<traversal_category, distributed_vertex_list_graph_tag> ))
51 Ветка препроцессора — #ifdef BOOST_VECTOR_AS_GRAPH_GRAPH_ADL_HACK
57   Объявляет — using boost::vertices;
59 Записывает в p значение vertices(g)
60 Записывает в v значение *p.first
61 Вызывает const_constraints(g)
```

<a id="sym-1661575"></a>

## boost::concepts::DistributedVertexListGraphConcept::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/concepts.hpp, строка 63 · function

```
void boost::concepts::DistributedVertexListGraphConcept::const_constraints(const G & cg)
```

AST · строки 63–76

```
64 Ветка препроцессора — #ifdef BOOST_VECTOR_AS_GRAPH_GRAPH_ADL_HACK
70   Объявляет — using boost::vertices;
73 Записывает в p значение vertices(cg)
74 Записывает в v значение *p.first
75 Записывает в V значение num_vertices(cg)
```

<a id="sym-1661576"></a>

## boost::concepts::DistributedEdgeListGraphConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/concepts.hpp, строка 91 · function

```
void boost::concepts::DistributedEdgeListGraphConcept::constraints()
```

AST · строки 91–105

```
92 Вызывает BOOST_CONCEPT_ASSERT(( GraphConcept<G> ))
93 Вызывает BOOST_CONCEPT_ASSERT(( MultiPassInputIteratorConcept<edge_iterator> ))
94 Вызывает BOOST_CONCEPT_ASSERT(( DefaultConstructibleConcept<edge_descriptor> ))
95 Вызывает BOOST_CONCEPT_ASSERT(( EqualityComparableConcept<edge_descriptor> ))
96 Вызывает BOOST_CONCEPT_ASSERT(( AssignableConcept<edge_descriptor> ))
97 Вызывает BOOST_CONCEPT_ASSERT(( ConvertibleConcept<traversal_category, distributed_edge_list_graph_tag> ))
100 Записывает в p значение edges(g)
101 Записывает в e значение *p.first
102 Записывает в u значение source(e, g)
103 Записывает в v значение target(e, g)
104 Вызывает const_constraints(g)
```

<a id="sym-1661577"></a>

## boost::concepts::DistributedEdgeListGraphConcept::const_constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/concepts.hpp, строка 106 · function

```
void boost::concepts::DistributedEdgeListGraphConcept::const_constraints(const G & cg)
```

AST · строки 106–112

```
107 Записывает в p значение edges(cg)
108 Записывает в E значение num_edges(cg)
109 Записывает в e значение *p.first
110 Записывает в u значение source(e, cg)
111 Записывает в v значение target(e, cg)
```

<a id="sym-1661578"></a>

## boost::graph::distributed::cc_detail::metaVertex::metaVertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 58 · function

```
boost::graph::distributed::cc_detail::metaVertex::metaVertex()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1661579"></a>

## boost::graph::distributed::cc_detail::metaVertex::metaVertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 59 · function

```
boost::graph::distributed::cc_detail::metaVertex::metaVertex(const Vertex & v)
```

AST · строки 59–59

```
59 Инициализирует — : name(v)
59 Пустое тело функции.
```

<a id="sym-1661580"></a>

## boost::graph::distributed::cc_detail::metaVertex::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 62 · function

```
void boost::graph::distributed::cc_detail::metaVertex::serialize(Archiver & ar,const unsigned int)
```

AST · строки 62–65

```
64 Объявляет — ar & name;
```

<a id="sym-1661581"></a>

## boost::graph::distributed::cc_detail::build_local_metagraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 75 · function

```
void boost::graph::distributed::cc_detail::build_local_metagraph(const Graph & g,ParentMap p,RootIterator r,RootIterator r_end,AdjacencyMap & adj)
```

AST с фрагментами · строки 75–194

```
80 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
82 Операция — typedef typename process_group_type::process_id_type process_id_type;
84 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
86 Вызывает BOOST_STATIC_ASSERT((is_same<typename AdjacencyMap::mapped_type, std::vector<vertex_descriptor> >::value))
89 Объявляет — using boost::graph::parallel::process_group;
91 Объявляет — process_group_type pg = process_group(g);
92 Объявляет — process_id_type id = process_id(pg);
94 Если (id != 0)
97   Цикл — for ( ; r != r_end; ++r )
98     Объявляет — std::vector<vertex_descriptor> adjs(1, *r);
99     Вызывает adjs.reserve(adjs.size() + adj[*r].size())
100     Цикл — for (typename std::vector<vertex_descriptor>::iterator iter = adj[*r].begin(); iter != adj[*r].end(); ++iter)
102       Вызывает adjs.push_back(get(p, *iter))
104     Вызывает send(pg, 0, root_adj_msg, adjs)
108 Вызывает synchronize(pg)
110 Если (id == 0)
111   Операция — typedef metaVertex<vertex_descriptor> VertexProperties;
113   Операция — typedef boost::adjacency_list<vecS, vecS, undirectedS, VertexProperties> metaGraph;
115   Операция — typedef typename graph_traits<metaGraph>::vertex_descriptor meta_vertex_descriptor;
118   Объявляет — std::map<vertex_descriptor, meta_vertex_descriptor> vertex_map;
119   Объявляет — std::vector<std::pair<vertex_descriptor, vertex_descriptor> > edges;
122   Цикл с условием — while (optional<std::pair<process_id_type, int> > m = probe(pg))
123     Вызывает BOOST_ASSERT(m->second == root_adj_msg)
125     Объявляет — std::vector<vertex_descriptor> adjs;
126     Вызывает receive(pg, m->first, m->second, adjs)
128     Записывает в vertex_map[adjs[0]] значение graph_traits<metaGraph>::null_vertex()
129     Цикл — for (typename std::vector<vertex_descriptor>::iterator iter = ++adjs.begin(); iter != adjs.end(); ++iter)
131       Вызывает edges.push_back(std::make_pair(adjs[0], *iter))
135   Цикл — for ( ; r != r_end; ++r )
136     Записывает в vertex_map[*r] значение graph_traits<metaGraph>::null_vertex()
137     Вызывает edges.reserve(edges.size() + adj[*r].size())
138     Цикл — for (typename std::vector<vertex_descriptor>::iterator iter = adj[*r].begin(); iter != adj[*r].end(); ++iter)
140       Вызывает edges.push_back(std::make_pair(*r, get(p, *iter)))
144   Объявляет — metaGraph mg;
147   Цикл — for (typename std::map<vertex_descriptor, meta_vertex_descriptor>::iterator iter = vertex_map.begin(); iter != vertex_map.end(); ++iter)
149     Записывает в vertex_map[iter->first] значение add_vertex(metaVertex<vertex_descriptor>(iter->first), mg)
153   Объявляет — typename property_map<metaGraph, vertex_descriptor VertexProperties::*>::type metaVertexMap = get(&VertexProperties::name, mg);
156   Объявляет — typename std::vector<std::pair<vertex_descriptor, vertex_descriptor> > ::iterator edge_iter = edges.begin();
158   Цикл — for ( ; edge_iter != edges.end(); ++edge_iter)
159     Вызывает add_edge(vertex_map[edge_iter->first], vertex_map[edge_iter->second], mg)
161   Вызывает edges.clear()
164   Операция — typedef typename property_map<metaGraph, vertex_index_t>::type meta_index_map_type;
166   Объявляет — meta_index_map_type meta_index = get(vertex_index, mg);
168   Объявляет — std::vector<std::size_t> mg_component_vec(num_vertices(mg));
169   Операция — typedef iterator_property_map<std::vector<std::size_t>::iterator, meta_index_map_type> meta_components_map_type;
172   Объявляет — meta_components_map_type mg_component(mg_component_vec.begin(), meta_index);
174   Объявляет — std::size_t num_comp = connected_components(mg, mg_component);
177   Объявляет — std::vector<meta_vertex_descriptor> roots(num_comp, graph_traits<metaGraph>::null_vertex());
179   Вложенное определение — BGL_FORALL_VERTICES_T(v, mg, metaGraph) {
187   Вложенное определение — BGL_FORALL_VERTICES_T(v, mg, metaGraph) {
193 Вызывает synchronize(p)
```

<a id="sym-1661582"></a>

## boost::graph::distributed::cc_detail::cull_adjacency_list::cull_adjacency_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 204 · function

```
boost::graph::distributed::cc_detail::cull_adjacency_list::cull_adjacency_list(const Vertex v,const ParentMap p)
```

AST · строки 204–204

```
204 Инициализирует — : v(v), p(p)
204 Пустое тело функции.
```

<a id="sym-1661583"></a>

## boost::graph::distributed::cc_detail::cull_adjacency_list::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 205 · function

```
bool boost::graph::distributed::cc_detail::cull_adjacency_list::operator () (const Vertex x)
```

AST · строки 205–205

```
205 Возвращает (get(p, x) == v || x == v)
```

<a id="sym-1661584"></a>

## boost::graph::distributed::cc_detail::hashed_vertex_compare::hashed_vertex_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 218 · function

```
boost::graph::distributed::cc_detail::hashed_vertex_compare::hashed_vertex_compare(const OwnerMap & o,const LocalMap & l)
```

AST · строки 218–219

```
219 Инициализирует — : owner(o), local(l)
219 Пустое тело функции.
```

<a id="sym-1661585"></a>

## boost::graph::distributed::cc_detail::hashed_vertex_compare::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 222 · function

```
bool boost::graph::distributed::cc_detail::hashed_vertex_compare::operator () (const Vertex x,const Vertex y)
```

AST · строки 222–229

```
224 Если (get(local, x) < get(local, y))
225   Возвращает true
226 Иначе
226   Если (get(local, x) == get(local, y))
227     Возвращает (get(owner, x) < get(owner, y))
228 Возвращает false
```

<a id="sym-1661586"></a>

## boost::graph::distributed::cc_detail::request_parent_map_entries

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 239 · function

```
void boost::graph::distributed::cc_detail::request_parent_map_entries(const Graph & g,ParentMap p,std::vector<VertexList> & parent_requests)
```

AST · строки 239–289

```
242 Операция — typedef typename boost::graph::parallel::process_group_type<Graph> ::type process_group_type;
244 Операция — typedef typename process_group_type::process_id_type process_id_type;
246 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
249 Объявляет — process_group_type pg = process_group(g);
257 Цикл — for (process_id_type i = 0; i < num_processes(pg); ++i)
258   Если (!parent_requests[i].empty())
259     Объявляет — std::vector<vertex_descriptor> reqs(parent_requests[i].begin(), parent_requests[i].end());
261     Вызывает send(pg, i, req_parents_msg, reqs)
265 Вызывает synchronize(pg)
268 Цикл с условием — while (optional<std::pair<process_id_type, int> > m = probe(pg))
269   Объявляет — std::vector<vertex_descriptor> requests;
270   Вызывает receive(pg, m->first, m->second, requests)
271   Цикл — for (std::size_t i = 0; i < requests.size(); ++i)
272     Записывает в requests[i] значение get(p, requests[i])
273   Вызывает send(pg, m->first, parents_msg, requests)
276 Вызывает synchronize(pg)
279 Объявляет — std::vector<vertex_descriptor> responses;
280 Цикл — for (process_id_type i = 0; i < num_processes(pg); ++i)
281   Если (!parent_requests[i].empty())
282     Вызывает receive(pg, i, parents_msg, responses)
283     Объявляет — std::size_t parent_idx = 0;
284     Цикл — for (typename VertexList::iterator v = parent_requests[i].begin(); v != parent_requests[i].end(); ++v, ++parent_idx)
286       Вызывает put(p, *v, responses[parent_idx])
```

<a id="sym-1661587"></a>

## boost::graph::distributed::cc_detail::parallel_connected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 294 · function

```
void boost::graph::distributed::cc_detail::parallel_connected_components(DistributedGraph & g,ParentMap p)
```

AST · строки 294–658

```
296 Объявляет — using boost::connected_components;
298 Операция — typedef typename graph_traits<DistributedGraph>::adjacency_iterator adjacency_iterator;
300 Операция — typedef typename graph_traits<DistributedGraph>::vertex_descriptor vertex_descriptor;
303 Операция — typedef typename boost::graph::parallel::process_group_type<DistributedGraph> ::type process_group_type;
305 Операция — typedef typename process_group_type::process_id_type process_id_type;
307 Объявляет — using boost::graph::parallel::process_group;
309 Объявляет — process_group_type pg = process_group(g);
310 Объявляет — process_id_type id = process_id(pg);
313 Объявляет — adjacency_iterator av1, av2;
314 Объявляет — std::vector<vertex_descriptor> old_roots;
315 Объявляет — typename std::vector<vertex_descriptor>::iterator liter;
316 Объявляет — typename std::vector<vertex_descriptor>::iterator aliter;
317 Объявляет — typename std::map<vertex_descriptor, std::vector<vertex_descriptor> > adj;
320 Операция — typedef typename property_map<DistributedGraph, vertex_owner_t>::const_type OwnerMap;
322 Объявляет — OwnerMap owner = get(vertex_owner, g);
323 Операция — typedef typename property_map<DistributedGraph, vertex_local_t>::const_type LocalMap;
325 Объявляет — LocalMap local = get(vertex_local, g);
328 Вызывает p.set_max_ghost_cells(0)
333 Объявляет — local_subgraph<const DistributedGraph> ls(g);
334 Операция — typedef typename property_map<local_subgraph<const DistributedGraph>, vertex_index_t>::type local_index_map_type;
336 Объявляет — local_index_map_type local_index = get(vertex_index, ls);
339 Объявляет — std::vector<std::size_t> ls_components_vec(num_vertices(ls));
340 Операция — typedef iterator_property_map<std::vector<std::size_t>::iterator, local_index_map_type> ls_components_map_type;
343 Объявляет — ls_components_map_type ls_component(ls_components_vec.begin(), local_index);
345 Объявляет — std::size_t num_comp = connected_components(ls, ls_component);
347 Объявляет — std::vector<vertex_descriptor> roots(num_comp, graph_traits<DistributedGraph>::null_vertex());
350 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
358 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
362 Если (num_processes(pg) == 1)
362   Завершает вызов без значения
365 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
374 Цикл — for ( liter = roots.begin(); liter != roots.end(); ++liter )
375   Объявляет — std::vector<vertex_descriptor>& my_adj = adj[*liter];
376   Цикл — for ( aliter = my_adj.begin(); aliter != my_adj.end(); ++aliter )
377     Вызывает request(p, *aliter)
379 Вызывает synchronize(p)
383 Цикл — for ( liter = roots.begin(); liter != roots.end(); ++liter )
385   Объявляет — std::vector<vertex_descriptor>& my_adj = adj[*liter];
386   Цикл — for ( aliter = my_adj.begin(); aliter != my_adj.end(); ++aliter )
387     Записывает в *aliter значение get(p, *aliter)
389   Вызывает my_adj.erase (std::remove_if(my_adj.begin(), my_adj.end(), cull_adjacency_list<vertex_descriptor, ParentMap>(*liter, p) ), my_adj.end())
396   Вызывает std::sort(my_adj.begin(), my_adj.end(), std::less<vertex_descriptor>())
397   Вызывает my_adj.erase(std::unique(my_adj.begin(), my_adj.end()), my_adj.end())
401 Вызывает p.clear()
402 Цикл — for ( liter = roots.begin(); liter != roots.end(); ++liter )
403   Объявляет — std::vector<vertex_descriptor>& my_adj = adj[*liter];
404   Цикл — for ( aliter = my_adj.begin(); aliter != my_adj.end(); ++aliter )
405     Вызывает request(p, *aliter)
407 Ветка препроцессора — #ifdef PBGL_EXPLICIT_SYNCH
408   Вызывает synchronize(p)
413 Цикл — for ( liter = roots.begin(); liter != roots.end(); /*in loop*/)
415   Если ( adj[*liter].empty() )
416     Записывает в liter значение roots.erase(liter)
417   Иначе
418     Операция — ++liter
421 Ветка препроцессора — #ifdef PBGL_CONSTRUCT_METAGRAPH
426   Объявляет — using boost::parallel::all_reduce;
427   Объявляет — std::size_t num_roots = all_reduce(pg, roots.size(), std::plus<std::size_t>());
428   Если (num_roots < MAX_VERTICES_IN_METAGRAPH)
429     Вызывает build_local_metagraph(g, p, roots.begin(), roots.end(), adj)
433     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
437     Вызывает synchronize(p)
439     Завершает вызов без значения
447 Объявляет — std::vector<vertex_descriptor> completed_roots;
448 Объявляет — hashed_vertex_compare<OwnerMap, LocalMap> v_compare(owner, local);
449 Объявляет — bool any_hooked;
450 Объявляет — vertex_descriptor new_root;
452 Объявляет — std::size_t steps = 0;
454 Тело цикла — do
455   Операция — ++steps
458   Вызывает synchronize(p)
463   Объявляет — bool hooked = false;
464   Вызывает completed_roots.clear()
465   Цикл — for ( liter = roots.begin(); liter != roots.end(); )
467     Записывает в new_root значение graph_traits<DistributedGraph>::null_vertex()
468     Объявляет — std::vector<vertex_descriptor>& my_adj = adj[*liter];
469     Цикл — for ( aliter = my_adj.begin(); aliter != my_adj.end(); ++aliter ) // try to hook to better adjacent vertex
471       Если ( v_compare( get(p, *aliter), *liter ) )
472         Записывает в new_root значение get(p, *aliter)
474     Если ( new_root != graph_traits<DistributedGraph>::null_vertex() )
476       Записывает в hooked значение true
477       Вызывает put(p, *liter, new_root)
478       Вызывает old_roots.push_back(*liter)
479       Вызывает completed_roots.push_back(*liter)
480       Записывает в liter значение roots.erase(liter)
482     Иначе
483       Операция — ++liter
492   Объявляет — bool all_done;
493   Объявляет — std::size_t parent_root_count;
495   Объявляет — std::size_t double_steps = 0;
497   Тело цикла — do
498     Операция — ++double_steps
499     Ветка препроцессора — #ifndef PBGL_EXPLICIT_SYNCH
501       Цикл — for ( liter = old_roots.begin(); liter != old_roots.end(); ++liter )
502         Вызывает request(p, get(p, *liter))
504       Вызывает synchronize(p)
505       Ветка препроцессора — #else
507         Операция — typedef std::set<vertex_descriptor> VertexSet;
508         Объявляет — std::vector<VertexSet> parent_requests(num_processes(pg));
509         Цикл — for ( liter = old_roots.begin(); liter != old_roots.end(); ++liter )
511           Объявляет — vertex_descriptor p1 = *liter;
512           Если (get(owner, p1) != id)
512             Вызывает parent_requests[get(owner, p1)].insert(p1)
513           Объявляет — vertex_descriptor p2 = get(p, p1);
514           Если (get(owner, p2) != id)
514             Вызывает parent_requests[get(owner, p2)].insert(p2)
517         Вызывает request_parent_map_entries(g, p, parent_requests)
520     Цикл — for ( liter = old_roots.begin(); liter != old_roots.end(); ++liter )
521       Вызывает put(p, *liter, get(p, get(p, *liter)))
524     Записывает в parent_root_count значение 0
525     Цикл — for ( liter = old_roots.begin(); liter != old_roots.end(); ++liter )
526       Если ( get(p, *liter) == get(p, get(p, *liter)) )
527         Операция — parent_root_count++
529     Объявляет — bool done = parent_root_count == old_roots.size();
531     Вызывает all_reduce(pg, &done, &done+1, &all_done, std::logical_and<bool>())
497   Условие продолжения — ( !all_done )
534   Ветка препроцессора — #ifdef PARALLEL_BGL_DEBUG
535     Если (id == 0)
535       Операция — std::cerr << double_steps << " doubling steps.\n"
541   Объявляет — typename std::vector<vertex_descriptor> outgoing_edges;
542   Цикл — for ( liter = completed_roots.begin(); liter != completed_roots.end(); ++liter )
545     Объявляет — vertex_descriptor new_parent = get(p, *liter);
547     Если ( get(owner, new_parent) == id )
549       Объявляет — std::vector<vertex_descriptor>& my_adj = adj[new_parent];
550       Вызывает my_adj.reserve(my_adj.size() + adj[*liter].size())
551       Вызывает my_adj.insert( my_adj.end(), adj[*liter].begin(), adj[*liter].end() )
553       Ветка препроцессора — #ifdef PBGL_IN_PLACE_MERGE
554         Ветка препроцессора — #ifdef PBGL_SORT_ASSERT
555           Вызывает BOOST_ASSERT(::boost::detail::is_sorted(my_adj.begin(), my_adj.end() - adj[*liter].size(), std::less<vertex_descriptor>()))
558           Вызывает BOOST_ASSERT(::boost::detail::is_sorted(my_adj.end() - adj[*liter].size(), my_adj.end(), std::less<vertex_descriptor>()))
562         Вызывает std::inplace_merge(my_adj.begin(), my_adj.end() - adj[*liter].size(), my_adj.end(), std::less<vertex_descriptor>())
570     Иначе
570       Если ( adj[*liter].begin() != adj[*liter].end() )
572         Вызывает outgoing_edges.clear()
573         Вызывает outgoing_edges.reserve(adj[*liter].size() + 1)
575         Вызывает outgoing_edges.push_back(new_parent)
576         Вызывает outgoing_edges.insert(outgoing_edges.end(), adj[*liter].begin(), adj[*liter].end() )
578         Вызывает send(pg, get(owner, new_parent), edges_msg, outgoing_edges)
579         Вызывает adj[*liter].clear()
582   Вызывает synchronize(pg)
586   Цикл с условием — while (optional<std::pair<process_id_type, int> > m = probe(pg))
589     Объявляет — std::vector<vertex_descriptor> incoming_edges;
590     Вызывает receive(pg, m->first, edges_msg, incoming_edges)
591     Объявляет — typename std::vector<vertex_descriptor>::iterator aviter = incoming_edges.begin();
593     Операция — ++aviter
595     Объявляет — std::vector<vertex_descriptor>& my_adj = adj[incoming_edges[0]];
597     Вызывает my_adj.reserve(my_adj.size() + incoming_edges.size() - 1)
598     Вызывает my_adj.insert( my_adj.end(), aviter, incoming_edges.end() )
600     Ветка препроцессора — #ifdef PBGL_IN_PLACE_MERGE
601       Объявляет — std::size_t num_incoming_edges = incoming_edges.size();
602       Ветка препроцессора — #ifdef PBGL_SORT_ASSERT
603         Вызывает BOOST_ASSERT(::boost::detail::is_sorted(my_adj.begin(), my_adj.end() - (num_incoming_edges-1), std::less<vertex_descriptor>()))
606         Вызывает BOOST_ASSERT(::boost::detail::is_sorted(my_adj.end() - (num_incoming_edges-1), my_adj.end(), std::less<vertex_descriptor>()))
610       Вызывает std::inplace_merge(my_adj.begin(), my_adj.end() - (num_incoming_edges - 1), my_adj.end(), std::less<vertex_descriptor>())
621   Цикл — for ( liter = roots.begin(); liter != roots.end(); ++liter )
627     Объявляет — std::vector<vertex_descriptor>& my_adj = adj[*liter];
628     Вызывает my_adj.erase (std::remove_if(my_adj.begin(), my_adj.end(), cull_adjacency_list<vertex_descriptor, ParentMap>(*liter, p) ), my_adj.end())
633     Ветка препроцессора — #ifndef PBGL_IN_PLACE_MERGE
634       Вызывает std::sort(my_adj.begin(), my_adj.end(), std::less<vertex_descriptor>() )
637     Вызывает my_adj.erase(std::unique(my_adj.begin(), my_adj.end()), my_adj.end())
641   Вызывает all_reduce(pg, &hooked, &hooked+1, &any_hooked, std::logical_or<bool>())
454 Условие продолжения — ( any_hooked )
644 Ветка препроцессора — #ifdef PARALLEL_BGL_DEBUG
645   Если (id == 0)
645     Операция — std::cerr << steps << " iterations.\n"
653 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, DistributedGraph) {
657 Вызывает synchronize(p)
```

<a id="sym-1661588"></a>

## boost::graph::distributed::number_components_from_parents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 664 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::number_components_from_parents(const Graph & g,ParentMap p,ComponentMap c)
```

AST · строки 664–715

```
666 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
668 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
670 Операция — typedef typename property_traits<ComponentMap>::value_type ComponentMapType;
673 Объявляет — process_group_type pg = process_group(g);
676 Объявляет — std::vector<vertex_descriptor> my_roots, all_roots;
678 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
684 Вызывает all_gather(pg, my_roots.begin(), my_roots.end(), all_roots)
687 Объявляет — std::map<vertex_descriptor, ComponentMapType> comp_numbers;
688 Объявляет — ComponentMapType c_num = 0;
691 Цикл — for (std::size_t i = 0; i < all_roots.size(); i++ )
692   Если ( comp_numbers.count(all_roots[i]) == 0 )
693     Записывает в comp_numbers[all_roots[i]] значение c_num++
696 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
701 Если (process_id(pg) == 0)
702   Операция — typedef typename process_group_type::process_size_type process_size_type;
704   Цикл — for (process_size_type dest = 1, n = num_processes(pg); dest != n; ++dest)
706     Вызывает send(pg, dest, 0, c_num)
708 Вызывает synchronize(pg)
710 Если (process_id(pg) != 0)
710   Вызывает receive(pg, 0, 0, c_num)
712 Вызывает synchronize(c)
714 Возвращает c_num
```

<a id="sym-1661589"></a>

## boost::graph::distributed::number_components_from_parents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 719 · function

```
int boost::graph::distributed::number_components_from_parents(const Graph & g,ParentMap p,dummy_property_map)
```

AST с фрагментами · строки 719–729

```
722 Объявляет — using boost::parallel::all_reduce;
725 Объявляет — int num_roots = 0;
726 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
727 Если (get(p, v) == v)
727   Операция — ++num_roots
728 Возвращает all_reduce(g.process_group(), num_roots, std::plus<int>())
```

<a id="sym-1661590"></a>

## boost::graph::distributed::connected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 733 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::connected_components(const Graph & g,ComponentMap c,ParentMap p BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 733–739

```
737 Вызывает cc_detail::parallel_connected_components(g, p)
738 Возвращает number_components_from_parents(g, p, c)
```

<a id="sym-1661591"></a>

## boost::graph::distributed::connected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components.hpp, строка 744 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::connected_components(const Graph & g,ComponentMap c BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 744–755

```
748 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
750 Объявляет — std::vector<vertex_descriptor> x(num_vertices(g));
752 Возвращает connected_components (g, c, make_iterator_property_map(x.begin(), get(vertex_index, g)))
```

<a id="sym-1661592"></a>

## boost::graph::distributed::cc_ps_detail::component_value_allocator::component_value_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 72 · function

```
boost::graph::distributed::cc_ps_detail::component_value_allocator::component_value_allocator(int num,int size)
```

AST · строки 72–75

```
72 Инициализирует — : last(0), num(num), size(size)
74 Пустое тело функции.
```

<a id="sym-1661593"></a>

## boost::graph::distributed::cc_ps_detail::component_value_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 77 · function

```
component_value_type boost::graph::distributed::cc_ps_detail::component_value_allocator::allocate(void)
```

AST · строки 77–82

```
79 Объявляет — component_value_type ret = num + (last * size);
80 Операция — last++
81 Возвращает ret
```

<a id="sym-1661594"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::collision_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 107 · function

```
boost::graph::distributed::cc_ps_detail::collision_map::collision_map()
```

AST · строки 107–109

```
107 Инициализирует — : num_unique(0)
108 Пустое тело функции.
```

<a id="sym-1661595"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 114 · function

```
void boost::graph::distributed::cc_ps_detail::collision_map::add(const component_value_type & a)
```

AST · строки 114–118

```
116 Вызывает BOOST_ASSERT(collisions.count(a) == 0)
117 Записывает в collisions[a] значение a
```

<a id="sym-1661596"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 122 · function

```
void boost::graph::distributed::cc_ps_detail::collision_map::add(const component_value_type & a,const component_value_type & b)
```

AST · строки 122–146

```
124 Объявляет — component_value_type high, low, tmp;
125 Если (a > b)
126   Записывает в high значение a
127   Записывает в low значение b
128 Иначе
129   Записывает в high значение b
130   Записывает в low значение a
133 Если (collisions.count(high) != 0 && collisions[high] != low)
134   Записывает в tmp значение collisions[high]
135   Если (tmp > low)
136     Записывает в collisions[tmp] значение low
137     Записывает в collisions[high] значение low
138   Иначе
139     Записывает в collisions[low] значение tmp
140     Записывает в collisions[high] значение tmp
142 Иначе
143   Записывает в collisions[high] значение low
```

<a id="sym-1661597"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 150 · function

```
component_value_type boost::graph::distributed::cc_ps_detail::collision_map::update(component_value_type a)
```

AST · строки 150–155

```
152 Вызывает BOOST_ASSERT(num_unique > 0)
153 Вызывает BOOST_ASSERT(collisions.count(a) != 0)
154 Возвращает collisions[a]
```

<a id="sym-1661598"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::uniqify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 159 · function

```
void boost::graph::distributed::cc_ps_detail::collision_map::uniqify(void)
```

AST · строки 159–171

```
161 Объявляет — typename std::map<component_value_type, component_value_type>::iterator i, end;
163 Записывает в end значение collisions.end()
164 Цикл — for (i = collisions.begin() ; i != end ; ++i)
165   Если (i->first == i->second)
166     Операция — num_unique++
167   Иначе
168     Записывает в i->second значение collisions[i->second]
```

<a id="sym-1661599"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 177 · function

```
int boost::graph::distributed::cc_ps_detail::collision_map::unique(void)
```

AST · строки 177–181

```
179 Вызывает BOOST_ASSERT(num_unique > 0)
180 Возвращает num_unique
```

<a id="sym-1661600"></a>

## boost::graph::distributed::cc_ps_detail::collision_map::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 184 · function

```
std::vector<component_value_type> boost::graph::distributed::cc_ps_detail::collision_map::serialize(void)
```

AST · строки 184–196

```
186 Объявляет — std::vector<component_value_type> ret;
187 Объявляет — typename std::map<component_value_type, component_value_type>::iterator i, end;
189 Записывает в end значение collisions.end()
190 Цикл — for (i = collisions.begin() ; i != end ; ++i)
191   Вызывает ret.push_back(i->first)
192   Вызывает ret.push_back(i->second)
195 Возвращает ret
```

<a id="sym-1661601"></a>

## boost::graph::distributed::cc_ps_detail::update_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 213 · prototype

```
boost::graph::distributed::cc_ps_detail::update_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661602"></a>

## boost::graph::distributed::cc_ps_detail::update_reducer::update_reducer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 218 · function

```
boost::graph::distributed::cc_ps_detail::update_reducer::update_reducer(work_queue * q,cc_ps_detail::collision_map<component_value_type> * collisions,processor_id_type pg_id)
```

AST · строки 218–223

```
220 Инициализирует — : q(q), collisions(collisions), pg_id(pg_id)
222 Пустое тело функции.
```

<a id="sym-1661603"></a>

## boost::graph::distributed::cc_ps_detail::update_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 228 · function

```
component_value_type boost::graph::distributed::cc_ps_detail::update_reducer::operator ()(const K &) const
```

Возвращает результат component_value_type с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает component_value_type(0)
```

<a id="sym-1661604"></a>

## boost::graph::distributed::cc_ps_detail::update_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 242 · function

```
component_value_type boost::graph::distributed::cc_ps_detail::update_reducer::operator ()(const vertex_descriptor & v,const component_value_type & current,const component_value_type & update) const
```

AST · строки 242–257

```
246 Объявляет — const component_value_type max = (std::numeric_limits<component_value_type>::max)();
247 Объявляет — component_value_type ret = current;
249 Если (max == current)
250   Вызывает q->push(v)
251   Записывает в ret значение update
252 Иначе
252   Если (current != update)
253     Вызывает collisions->add(current, update)
256 Возвращает ret
```

<a id="sym-1661605"></a>

## boost::graph::distributed::cc_ps_detail::update_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 266 · function

```
component_value_type boost::graph::distributed::cc_ps_detail::update_reducer::operator ()(const K & v,const component_value_type & current,const component_value_type & update) const
```

AST · строки 266–271

```
270 Возвращает (*this)(vertex_descriptor(pg_id, v), current, update)
```

<a id="sym-1661606"></a>

## boost::graph::distributed::connected_components_ps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/connected_components_parallel_search.hpp, строка 284 · function

```
property_traits<ComponentMap>::value_type boost::graph::distributed::connected_components_ps(const Graph & g,ComponentMap c)
```

AST с фрагментами · строки 284–400

```
286 Объявляет — using boost::graph::parallel::process_group;
288 Операция — typedef typename property_traits<ComponentMap>::value_type component_value_type;
289 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
290 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
291 Операция — typedef typename boost::graph::parallel::process_group_type<Graph> ::type process_group_type;
293 Операция — typedef typename process_group_type::process_id_type process_id_type;
294 Операция — typedef std::queue<vertex_descriptor> work_queue;
296 Объявляет — static const component_value_type max_component = (std::numeric_limits<component_value_type>::max)();
298 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
302 Объявляет — process_group_type pg = process_group(g);
303 Объявляет — process_id_type id = process_id(pg);
306 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
306 Вызывает put(c, v, max_component)
308 Объявляет — vertex_iterator current, end;
309 Записывает в boost::tie(current, end) значение vertices(g)
311 Объявляет — cc_ps_detail::component_value_allocator<component_value_type> cva(process_id(pg), num_processes(pg));
312 Объявляет — cc_ps_detail::collision_map<component_value_type> collisions;
313 Объявляет — work_queue q;
314 Вызывает c.set_reduce(cc_ps_detail::update_reducer<ComponentMap, work_queue>(&q, &collisions, id))
317 Цикл с условием — while (true)
318   Объявляет — bool useful_found = false;
319   Объявляет — component_value_type val = cva.allocate();
320   Вызывает put(c, *current, val)
321   Вызывает collisions.add(val)
322   Вызывает q.push(*current)
323   Если (0 != out_degree(*current, g))
323     Записывает в useful_found значение true
324   Операция — ++current
325   Если (useful_found)
325     Выходит из ближайшего цикла или switch — break;
329 Объявляет — bool global_done = false;
330 Цикл с условием — while (!global_done)
333   Цикл с условием — while (!q.empty())
334     Объявляет — vertex_descriptor v = q.front();
335     Вызывает q.pop()
341     Вложенное определение — BGL_FORALL_ADJ_T(v, peer, g, Graph) {
362   Вызывает synchronize(pg)
363   Записывает в global_done значение all_reduce(pg, (q.empty() && (current == end)), boost::parallel::minimum<bool>())
371   Если (q.empty())
372     Объявляет — bool useful_found = false;
373     Цикл — for ( ; current != end && !useful_found ; ++current)
374       Если (max_component == get(c, *current))
375         Объявляет — component_value_type val = cva.allocate();
376         Вызывает put(c, *current, val)
377         Вызывает collisions.add(val)
378         Вызывает q.push(*current)
379         Если (0 != out_degree(*current, g))
379           Записывает в useful_found значение true
386 Объявляет — std::vector<component_value_type> global;
387 Объявляет — std::vector<component_value_type> mine = collisions.serialize();
388 Вызывает all_gather(pg, mine.begin(), mine.end(), global)
389 Цикл — for (size_t i = 0 ; i < global.size() ; i += 2)
390   Вызывает collisions.add(global[i], global[i + 1])
392 Вызывает collisions.uniqify()
395 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
399 Возвращает collisions.unique()
```

<a id="sym-1661607"></a>

## boost::graph::distributed::crauser_et_al_shortest_paths_stats_t::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 71 · function

```
void boost::graph::distributed::crauser_et_al_shortest_paths_stats_t::print(OutputStream & out)
```

AST · строки 71–84

```
73 Объявляет — double avg_deletions = std::accumulate(deleted_vertices.begin(), deleted_vertices.end(), 0.0);
76 Обновляет avg_deletions операцией /= с deleted_vertices.size()
78 Операция — out << "Problem = \"Single-Source Shortest Paths\"\n" << "Algorithm = \"Crauser et al\"\n" << "Function = crauser_et_al_shortest_paths\n" << "Wall clock time = " << accounting::print_time(execution_time) << "\nSupersteps = " << deleted_vertices.size() << "\n" << "Avg. deletions per superstep = " << avg_deletions << "\n"
```

<a id="sym-1661608"></a>

## boost::graph::distributed::detail::min_in_distance_compare::min_in_distance_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 103 · function

```
boost::graph::distributed::detail::min_in_distance_compare::min_in_distance_compare(DistanceMap d,MinInWeightMap m,Combine combine,Compare compare)
```

AST · строки 103–108

```
105 Инициализирует — : distance_map(d), min_in_weight(m), combine(combine), compare(compare)
107 Пустое тело функции.
```

<a id="sym-1661609"></a>

## boost::graph::distributed::detail::min_in_distance_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 110 · function

```
bool boost::graph::distributed::detail::min_in_distance_compare::operator ()(const Vertex & x,const Vertex & y) const
```

AST · строки 110–114

```
112 Возвращает compare(combine(get(distance_map, x), -get(min_in_weight, x)), combine(get(distance_map, y), -get(min_in_weight, y)))
```

<a id="sym-1661610"></a>

## boost::graph::distributed::detail::min_out_distance_compare::min_out_distance_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 130 · function

```
boost::graph::distributed::detail::min_out_distance_compare::min_out_distance_compare(DistanceMap d,MinOutWeightMap m,Combine combine,Compare compare)
```

AST · строки 130–135

```
132 Инициализирует — : distance_map(d), min_out_weight(m), combine(combine), compare(compare)
134 Пустое тело функции.
```

<a id="sym-1661611"></a>

## boost::graph::distributed::detail::min_out_distance_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 137 · function

```
bool boost::graph::distributed::detail::min_out_distance_compare::operator ()(const Vertex & x,const Vertex & y) const
```

AST · строки 137–141

```
139 Возвращает compare(combine(get(distance_map, x), get(min_out_weight, x)), combine(get(distance_map, y), get(min_out_weight, y)))
```

<a id="sym-1661612"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::crauser_et_al_dijkstra_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 232 · function

```
boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::crauser_et_al_dijkstra_queue(const Graph & g,const Combine & combine,const Compare & compare,const VertexIndexMap & id,const DistanceMap & distance_map,const PredecessorMap & predecessor_map,const MinOutWeightMap & min_out_weight,const MinInWeightMap & min_in_weight)
```

AST · строки 232–262

```
240 Инициализирует — : inherited(boost::graph::parallel::process_group(g), get(vertex_owner, g)), dist_queue(num_vertices(g), dist_queue_compare_type(distance_map, compare), id), out_queue(num_vertices(g), out_queue_compare_type(distance_map, min_out_weight, combine, compare), id), in_queue(num_vertices(g), in_queue_compare_type(distance_map, min_in_weight, combine, compare), id), g(g), distance_map(distance_map), predecessor_map(predecessor_map), min_out_weight(min_out_weight), min_in_weight(min_in_weight), min_distance(0), min_out_distance(0) #ifdef PBGL_ACCOUNTING , local_deletions(0)
262 Пустое тело функции.
```

<a id="sym-1661613"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 264 · function

```
void boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::push(const value_type & x)
```

AST · строки 264–270

```
266 Объявляет — msg_value_type msg_value = msg_value_creator::create(get(distance_map, x), predecessor_value(get(predecessor_map, x)));
269 Вызывает inherited::update(x, msg_value)
```

<a id="sym-1661614"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 272 · function

```
void boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::update(const value_type & x)
```

Передаёт управление push с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает push(x)
```

<a id="sym-1661615"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 274 · function

```
void boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::pop()
```

AST · строки 274–288

```
277 Вызывает dist_queue.remove(top_vertex)
280 Вызывает out_queue.remove(top_vertex)
283 Вызывает in_queue.remove(top_vertex)
285 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
286   Операция — ++local_deletions
```

<a id="sym-1661616"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 290 · function

```
vertex_descriptor & boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::top()
```

Границы Ctags · строки 290–290

```
290 Возвращает top_vertex
```

<a id="sym-1661617"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 291 · function

```
const vertex_descriptor & boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::top() const
```

Границы Ctags · строки 291–291

```
291 Возвращает top_vertex
```

<a id="sym-1661618"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 293 · function

```
bool boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::empty()
```

AST · строки 293–304

```
295 Вызывает inherited::collect()
298 Цикл с условием — while (!has_suitable_vertex())
299   Если (do_synchronize())
299     Возвращает true
303 Возвращает false
```

<a id="sym-1661619"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 306 · function

```
bool boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::do_synchronize()
```

AST · строки 306–343

```
308 Объявляет — using boost::parallel::all_reduce;
309 Объявляет — using boost::parallel::minimum;
311 Вызывает inherited::synchronize()
315 Объявляет — distance_type local_distances[2];
316 Записывает в local_distances[0] значение dist_queue.empty()? (std::numeric_limits<distance_type>::max)() : get(distance_map, dist_queue.top())
320 Записывает в local_distances[1] значение out_queue.empty()? (std::numeric_limits<distance_type>::max)() : (get(distance_map, out_queue.top()) + get(min_out_weight, out_queue.top()))
325 Объявляет — distance_type distances[2];
326 Вызывает all_reduce(this->process_group, local_distances, local_distances + 2, distances, minimum<distance_type>())
328 Записывает в min_distance значение distances[0]
329 Записывает в min_out_distance значение distances[1]
331 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
332   Объявляет — std::size_t deletions = 0;
333   Вызывает all_reduce(this->process_group, &local_deletions, &local_deletions + 1, &deletions, std::plus<std::size_t>())
335   Если (process_id(this->process_group) == 0)
336     Вызывает crauser_et_al_shortest_paths_stats.deleted_vertices.push_back(deletions)
338   Записывает в local_deletions значение 0
339   Вызывает BOOST_ASSERT(deletions > 0)
342 Возвращает min_distance == (std::numeric_limits<distance_type>::max)()
```

<a id="sym-1661620"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::predecessor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 346 · function

```
vertex_descriptor boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::predecessor_value(vertex_descriptor v) const
```

AST · строки 346–347

```
347 Возвращает v
```

<a id="sym-1661621"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::predecessor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 350 · function

```
vertex_descriptor boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::predecessor_value(property_traits<dummy_property_map>::reference) const
```

AST · строки 350–351

```
351 Возвращает graph_traits<Graph>::null_vertex()
```

<a id="sym-1661622"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::has_suitable_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 353 · function

```
bool boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::has_suitable_vertex() const
```

AST · строки 353–367

```
355 Если (!dist_queue.empty())
356   Записывает в top_vertex значение dist_queue.top()
357   Если (get(distance_map, dist_queue.top()) <= min_out_distance)
358     Возвращает true
361 Если (!in_queue.empty())
362   Записывает в top_vertex значение in_queue.top()
363   Возвращает (get(distance_map, top_vertex) - get(min_in_weight, top_vertex)) <= min_distance
366 Возвращает false
```

<a id="sym-1661623"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::receive_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 371 · function

```
void boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::receive_update(process_id_type source,vertex_descriptor vertex,distance_type distance)
```

AST · строки 371–395

```
376 Если (distance < get(distance_map, vertex) || (distance == get(distance_map, vertex) && source == process_id(this->process_group)))
380   Вызывает put(distance_map, vertex, distance)
382   Объявляет — bool is_in_queue = dist_queue.contains(vertex);
384   Если (!is_in_queue)
385     Вызывает dist_queue.push(vertex)
386     Вызывает out_queue.push(vertex)
387     Вызывает in_queue.push(vertex)
389   Иначе
390     Вызывает dist_queue.update(vertex)
391     Вызывает out_queue.update(vertex)
392     Вызывает in_queue.update(vertex)
```

<a id="sym-1661624"></a>

## boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::receive_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 398 · function

```
void boost::graph::distributed::detail::crauser_et_al_dijkstra_queue::receive_update(process_id_type source,vertex_descriptor vertex,std::pair<distance_type,vertex_descriptor> p)
```

AST · строки 398–405

```
401 Если (p.first <= get(distance_map, vertex))
402   Вызывает put(predecessor_map, vertex, p.second)
403   Вызывает receive_update(source, vertex, p.first)
```

<a id="sym-1661625"></a>

## boost::graph::distributed::detail::initialize_min_in_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 433 · function

```
void boost::graph::distributed::detail::initialize_min_in_weights(const Graph & g,MinInWeightMap min_in_weight,WeightMap weight,Inf inf,Compare compare,directed_tag,incidence_graph_tag)
```

AST · строки 433–453

```
438 Вызывает set_property_map_role(vertex_distance, min_in_weight)
439 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
446 Объявляет — using boost::graph::parallel::process_group;
447 Вызывает synchronize(process_group(g))
450 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
```

<a id="sym-1661626"></a>

## boost::graph::distributed::detail::initialize_min_in_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 458 · function

```
void boost::graph::distributed::detail::initialize_min_in_weights(const Graph & g,MinInWeightMap min_in_weight,WeightMap weight,Inf inf,Compare compare,directed_tag,bidirectional_graph_tag)
```

AST · строки 458–493

```
462 Ветка препроцессора — #if 0
463   Объявляет — typename property_map<Graph, vertex_local_t>::const_type local = get(vertex_local, g);
469   Вызывает set_property_map_role(vertex_distance, min_in_weight)
470   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
489   Ветка препроцессора — #else
490     Вызывает initialize_min_in_weights(g, min_in_weight, weight, inf, compare, directed_tag(), incidence_graph_tag())
```

<a id="sym-1661627"></a>

## boost::graph::distributed::detail::initialize_min_in_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 498 · function

```
void boost::graph::distributed::detail::initialize_min_in_weights(const Graph &,MinInWeightMap,WeightMap,Inf,Compare,undirected_tag,bidirectional_graph_tag)
```

AST · строки 498–502

```
500 Пустое тело функции.
```

<a id="sym-1661628"></a>

## boost::graph::distributed::detail::initialize_min_out_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 513 · function

```
void boost::graph::distributed::detail::initialize_min_out_weights(const Graph & g,MinOutWeightMap min_out_weight,WeightMap weight,Compare compare)
```

AST · строки 513–529

```
516 Операция — typedef typename property_traits<WeightMap>::value_type weight_type;
518 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
```

<a id="sym-1661629"></a>

## boost::graph::distributed::crauser_et_al_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 540 · function

```
void boost::graph::distributed::crauser_et_al_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST · строки 540–615

```
549 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
550   Вызывает crauser_et_al_shortest_paths_stats.deleted_vertices.clear()
551   Записывает в crauser_et_al_shortest_paths_stats.execution_time значение accounting::get_time()
557 Операция — typedef typename property_traits<WeightMap>::value_type weight_type;
558 Операция — typedef iterator_property_map<weight_type*, IndexMap> MinOutWeightMap;
559 Объявляет — std::vector<weight_type> min_out_weights_vec(num_vertices(g), inf);
560 Объявляет — MinOutWeightMap min_out_weight(&min_out_weights_vec.front(), index_map);
561 Вызывает detail::initialize_min_out_weights(g, min_out_weight, weight, compare)
566 Операция — typedef typename graph_traits<DistributedGraph>::directed_category directed_category;
568 Объявляет — const bool is_undirected = is_same<directed_category, undirected_tag>::value;
570 Операция — typedef MinOutWeightMap MinInWeightMap;
571 Объявляет — std::vector<weight_type> min_in_weights_vec(is_undirected? 1 : num_vertices(g), inf);
573 Объявляет — MinInWeightMap min_in_weight(&min_in_weights_vec.front(), index_map);
574 Операция — typedef typename graph_traits<DistributedGraph>::traversal_category category;
576 Вызывает detail::initialize_min_in_weights(g, min_in_weight, weight, inf, compare, directed_category(), category())
580 Объявляет — typename graph_traits<DistributedGraph>::vertex_iterator ui, ui_end;
581 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
582   Вызывает put(distance, *ui, inf)
583   Вызывает put(predecessor, *ui, *ui)
585 Вызывает put(distance, s, zero)
588 Операция — typedef detail::crauser_et_al_dijkstra_queue <DistributedGraph, Combine, Compare, IndexMap, DistanceMap, PredecessorMap, MinOutWeightMap, MinInWeightMap> Queue;
593 Объявляет — Queue Q(g, combine, compare, index_map, distance, predecessor, min_out_weight, is_undirected? min_out_weight : min_in_weight);
597 Объявляет — ::boost::detail::dijkstra_bfs_visitor< DijkstraVisitor, Queue, WeightMap, boost::parallel::caching_property_map<PredecessorMap>, boost::parallel::caching_property_map<DistanceMap>, Combine, Compare > bfs_vis(vis, Q, weight, boost::parallel::make_caching_property_map(predecessor), boost::parallel::make_caching_property_map(distance), combine, compare, zero);
606 Вызывает set_property_map_role(vertex_color, color_map)
607 Вызывает set_property_map_role(vertex_distance, distance)
609 Вызывает breadth_first_search(g, s, Q, bfs_vis, color_map)
611 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
612   Записывает в crauser_et_al_shortest_paths_stats.execution_time значение accounting::get_time() - crauser_et_al_shortest_paths_stats.execution_time
```

<a id="sym-1661630"></a>

## boost::graph::distributed::crauser_et_al_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 620 · function

```
void boost::graph::distributed::crauser_et_al_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight)
```

AST · строки 620–638

```
625 Операция — typedef typename property_traits<DistanceMap>::value_type distance_type;
627 Объявляет — std::vector<default_color_type> colors(num_vertices(g), white_color);
629 Вызывает crauser_et_al_shortest_paths(g, s, predecessor, distance, weight, get(vertex_index, g), make_iterator_property_map(&colors[0], get(vertex_index, g)), std::less<distance_type>(), closed_plus<distance_type>(), (std::numeric_limits<distance_type>::max)(), distance_type(), dijkstra_visitor<>())
```

<a id="sym-1661631"></a>

## boost::graph::distributed::crauser_et_al_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/crauser_et_al_shortest_paths.hpp, строка 643 · function

```
void boost::graph::distributed::crauser_et_al_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance)
```

AST · строки 643–650

```
648 Вызывает crauser_et_al_shortest_paths(g, s, predecessor, distance, get(edge_weight, g))
```

<a id="sym-1661632"></a>

## boost::graph::distributed::detail::smaller_weighted_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 60 · function

```
std::pair<Edge,Weight> boost::graph::distributed::detail::smaller_weighted_edge::operator ()(const std::pair<Edge,Weight> & x,const std::pair<Edge,Weight> & y) const
```

AST · строки 60–62

```
62 Возвращает x.second < y.second? x : y
```

<a id="sym-1661633"></a>

## boost::graph::distributed::detail::do_has_same_supervertex::do_has_same_supervertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 77 · function

```
boost::graph::distributed::detail::do_has_same_supervertex::do_has_same_supervertex(DisjointSets & dset,const Graph & g)
```

AST · строки 77–78

```
78 Инициализирует — : dset(dset), g(g)
78 Пустое тело функции.
```

<a id="sym-1661634"></a>

## boost::graph::distributed::detail::do_has_same_supervertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 80 · function

```
bool boost::graph::distributed::detail::do_has_same_supervertex::operator ()(edge_descriptor e)
```

AST · строки 80–81

```
81 Возвращает dset.find_set(source(e, g)) == dset.find_set(target(e, g))
```

<a id="sym-1661635"></a>

## boost::graph::distributed::detail::has_same_supervertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 93 · function

```
do_has_same_supervertex<DisjointSets,Graph> boost::graph::distributed::detail::has_same_supervertex(DisjointSets & dset,const Graph & g)
```

AST · строки 93–94

```
94 Возвращает do_has_same_supervertex<DisjointSets, Graph>(dset, g)
```

<a id="sym-1661636"></a>

## boost::graph::distributed::detail::boruvka_merge_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 148 · function

```
OutputIterator boost::graph::distributed::detail::boruvka_merge_step(ProcessGroup pg,const Graph & g,WeightMap weight_map,OutputIterator out,disjoint_sets<RankMap,ParentMap> & dset,SupervertexMap supervertex_map,std::vector<Vertex> & supervertices,EdgeList & edge_list)
```

AST · строки 148–238

```
155 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
157 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
159 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
160 Операция — typedef typename EdgeList::iterator edge_iterator;
161 Операция — typedef typename property_traits<WeightMap>::value_type weight_type;
163 Операция — typedef boost::parallel::detail::untracked_pair<edge_descriptor, weight_type> w_edge;
165 Операция — typedef typename property_traits<SupervertexMap>::value_type supervertex_index;
168 Объявляет — smaller_weighted_edge min_edge;
169 Объявляет — weight_type inf = (std::numeric_limits<weight_type>::max)();
172 Цикл — for (std::size_t i = 0; i < supervertices.size(); ++i)
173   Вызывает put(supervertex_map, supervertices[i], i)
176 Объявляет — std::vector<w_edge> candidate_edges(supervertices.size(), w_edge(edge_descriptor(), inf));
178 Цикл — for (edge_iterator ei = edge_list.begin(); ei != edge_list.end(); ++ei)
179   Объявляет — weight_type w = get(weight_map, *ei);
180   Объявляет — supervertex_index u = get(supervertex_map, dset.find_set(source(*ei, g)));
182   Объявляет — supervertex_index v = get(supervertex_map, dset.find_set(target(*ei, g)));
185   Если (u != v)
186     Записывает в candidate_edges[u] значение min_edge(candidate_edges[u], w_edge(*ei, w))
187     Записывает в candidate_edges[v] значение min_edge(candidate_edges[v], w_edge(*ei, w))
192 Вызывает all_reduce(pg, &candidate_edges[0], &candidate_edges[0] + candidate_edges.size(), &candidate_edges[0], min_edge)
199 Цикл — for (vertices_size_type i = 0; i < candidate_edges.size(); ++i)
200   Если (candidate_edges[i].second != inf)
201     Объявляет — edge_descriptor e = candidate_edges[i].first;
202     Объявляет — vertex_descriptor u = dset.find_set(source(e, g));
203     Объявляет — vertex_descriptor v = dset.find_set(target(e, g));
204     Если (u != v)
206       Вызывает cache(weight_map, e, candidate_edges[i].second)
207       Записывает в *out++ значение e
210       Вызывает dset.link(u, v)
214       Объявляет — vertex_descriptor victim = u;
215       Если (dset.find_set(u) == u)
215         Записывает в victim значение v
216       Записывает в supervertices[get(supervertex_map, victim)] значение graph_traits<Graph>::null_vertex()
223 Вызывает edge_list.erase(std::remove_if(edge_list.begin(), edge_list.end(), has_same_supervertex(dset, g)), edge_list.end())
232 Вызывает supervertices.erase(std::remove(supervertices.begin(), supervertices.end(), graph_traits<Graph>::null_vertex()), supervertices.end())
237 Возвращает out
```

<a id="sym-1661637"></a>

## boost::graph::distributed::detail::supervertex_edge_descriptor::operator Edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 258 · function

```
boost::graph::distributed::detail::supervertex_edge_descriptor::operator Edge() const
```

Границы Ctags · строки 258–258

```
258 Возвращает e
```

<a id="sym-1661638"></a>

## boost::graph::distributed::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 260 · function

```
bool boost::graph::distributed::detail::operator ==(const self_type & x,const self_type & y)
```

Результат определяет оператор == для левого операнда x.e и правого операнда y.e.

AST · строки 260–261

```
261 Возвращает x.e == y.e
```

<a id="sym-1661639"></a>

## boost::graph::distributed::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 263 · function

```
bool boost::graph::distributed::detail::operator !=(const self_type & x,const self_type & y)
```

Результат определяет оператор != для левого операнда x.e и правого операнда y.e.

AST · строки 263–264

```
264 Возвращает x.e != y.e
```

<a id="sym-1661640"></a>

## boost::graph::distributed::detail::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 269 · function

```
supervertex_edge_descriptor<Graph>::Vertex boost::graph::distributed::detail::source(supervertex_edge_descriptor<Graph> se,const Graph &)
```

AST · строки 269–270

```
270 Возвращает se.source
```

<a id="sym-1661641"></a>

## boost::graph::distributed::detail::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 274 · function

```
supervertex_edge_descriptor<Graph>::Vertex boost::graph::distributed::detail::target(supervertex_edge_descriptor<Graph> se,const Graph &)
```

AST · строки 274–275

```
275 Возвращает se.target
```

<a id="sym-1661642"></a>

## boost::graph::distributed::detail::build_supervertex_edge_descriptor::build_supervertex_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 291 · function

```
boost::graph::distributed::detail::build_supervertex_edge_descriptor::build_supervertex_edge_descriptor()
```

AST · строки 291–291

```
291 Инициализирует — : g(0), dsets(0)
291 Пустое тело функции.
```

<a id="sym-1661643"></a>

## boost::graph::distributed::detail::build_supervertex_edge_descriptor::build_supervertex_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 293 · function

```
boost::graph::distributed::detail::build_supervertex_edge_descriptor::build_supervertex_edge_descriptor(const Graph & g,DisjointSets & dsets)
```

AST · строки 293–294

```
294 Инициализирует — : g(&g), dsets(&dsets)
294 Пустое тело функции.
```

<a id="sym-1661644"></a>

## boost::graph::distributed::detail::build_supervertex_edge_descriptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 296 · function

```
result_type boost::graph::distributed::detail::build_supervertex_edge_descriptor::operator ()(argument_type e) const
```

AST · строки 296–303

```
298 Объявляет — result_type result;
299 Записывает в result.source значение dsets->find_set(source(e, *g))
300 Записывает в result.target значение dsets->find_set(target(e, *g))
301 Записывает в result.e значение e
302 Возвращает result
```

<a id="sym-1661645"></a>

## boost::graph::distributed::detail::make_supervertex_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 312 · function

```
build_supervertex_edge_descriptor<Graph,DisjointSets> boost::graph::distributed::detail::make_supervertex_edge_descriptor(const Graph & g,DisjointSets & dsets)
```

AST · строки 312–313

```
313 Возвращает build_supervertex_edge_descriptor<Graph, DisjointSets>(g, dsets)
```

<a id="sym-1661646"></a>

## boost::graph::distributed::detail::identity_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 321 · function

```
result_type boost::graph::distributed::detail::identity_function::operator ()(argument_type x) const
```

AST · строки 321–321

```
321 Возвращает x
```

<a id="sym-1661647"></a>

## boost::graph::distributed::detail::is_not_msf_edge::is_not_msf_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 331 · function

```
boost::graph::distributed::detail::is_not_msf_edge::is_not_msf_edge(const Graph & g,DisjointSets dset,EdgeMapper edge_mapper)
```

AST · строки 331–332

```
332 Инициализирует — : g(g), dset(dset), edge_mapper(edge_mapper)
332 Пустое тело функции.
```

<a id="sym-1661648"></a>

## boost::graph::distributed::detail::is_not_msf_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 334 · function

```
bool boost::graph::distributed::detail::is_not_msf_edge::operator ()(Edge e)
```

AST · строки 334–343

```
336 Объявляет — Vertex u = dset.find_set(source(edge_mapper(e), g));
337 Объявляет — Vertex v = dset.find_set(target(edge_mapper(e), g));
338 Если (u == v)
338   Возвращает true
339 Иначе
340   Вызывает dset.link(u, v)
341   Возвращает false
```

<a id="sym-1661649"></a>

## boost::graph::distributed::detail::sorted_mutating_kruskal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 354 · function

```
void boost::graph::distributed::detail::sorted_mutating_kruskal(const Graph & g,ForwardIterator first_vertex,ForwardIterator last_vertex,EdgeList & edge_list,EdgeMapper edge_mapper,RankMap rank_map,ParentMap parent_map)
```

AST · строки 354–372

```
360 Операция — typedef disjoint_sets<RankMap, ParentMap> DisjointSets;
363 Объявляет — DisjointSets dset(rank_map, parent_map);
364 Цикл — for (ForwardIterator v = first_vertex; v != last_vertex; ++v)
365   Вызывает dset.make_set(*v)
367 Объявляет — is_not_msf_edge<Graph, DisjointSets, EdgeMapper> remove_non_msf_edges(g, dset, edge_mapper);
369 Вызывает edge_list.erase(std::remove_if(edge_list.begin(), edge_list.end(), remove_non_msf_edges), edge_list.end())
```

<a id="sym-1661650"></a>

## boost::graph::distributed::detail::merge_local_minimum_spanning_trees_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 436 · function

```
ProcessGroup boost::graph::distributed::detail::merge_local_minimum_spanning_trees_step(ProcessGroup pg,const Graph & g,ForwardIterator first_vertex,ForwardIterator last_vertex,EdgeList & edge_list,WeightMap weight,GlobalIndexMap global_index,EdgeMapper edge_mapper,bool already_local_msf)
```

AST · строки 436–531

```
446 Операция — typedef typename ProcessGroup::process_id_type process_id_type;
447 Операция — typedef typename EdgeList::value_type edge_descriptor;
448 Операция — typedef typename property_traits<WeightMap>::value_type weight_type;
449 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
452 Объявляет — process_id_type const tree_factor = 3;
453 Объявляет — process_id_type num_procs = num_processes(pg);
454 Объявляет — process_id_type id = process_id(pg);
455 Объявляет — process_id_type procs_left = (num_procs + tree_factor - 1) / tree_factor;
456 Объявляет — std::size_t n = std::size_t(last_vertex - first_vertex);
458 Если (!already_local_msf)
462   Объявляет — std::vector<std::size_t> ranks(n);
463   Объявляет — std::vector<vertex_descriptor> parents(n);
464   Вызывает detail::sorted_mutating_kruskal (g, first_vertex, last_vertex, edge_list, edge_mapper, make_iterator_property_map(ranks.begin(), global_index), make_iterator_property_map(parents.begin(), global_index))
471 Операция — typedef std::pair<edge_descriptor, weight_type> w_edge;
474 Объявляет — indirect_cmp<WeightMap, std::less<weight_type> > cmp_edge_weight(weight);
476 Если (id < procs_left)
479   Вызывает synchronize(pg)
480   Цикл — for (process_id_type from_id = procs_left + id; from_id < num_procs; from_id += procs_left)
482     Объявляет — std::size_t num_incoming_edges;
483     Вызывает receive(pg, from_id, 0, num_incoming_edges)
484     Если (num_incoming_edges > 0)
485       Объявляет — std::vector<w_edge> incoming_edges(num_incoming_edges);
486       Вызывает receive(pg, from_id, 1, &incoming_edges[0], num_incoming_edges)
488       Вызывает edge_list.reserve(edge_list.size() + num_incoming_edges)
489       Цикл — for (std::size_t i = 0; i < num_incoming_edges; ++i)
490         Вызывает cache(weight, incoming_edges[i].first, incoming_edges[i].second)
491         Вызывает edge_list.push_back(incoming_edges[i].first)
493       Вызывает std::inplace_merge(edge_list.begin(), edge_list.end() - num_incoming_edges, edge_list.end(), cmp_edge_weight)
502   Объявляет — std::vector<std::size_t> ranks(n);
503   Объявляет — std::vector<vertex_descriptor> parents(n);
504   Вызывает detail::sorted_mutating_kruskal (g, first_vertex, last_vertex, edge_list, edge_mapper, make_iterator_property_map(ranks.begin(), global_index), make_iterator_property_map(parents.begin(), global_index))
509 Иначе
513   Вызывает send(pg, id % procs_left, 0, edge_list.size())
514   Если (edge_list.size() > 0)
515     Объявляет — std::vector<w_edge> outgoing_edges;
516     Вызывает outgoing_edges.reserve(edge_list.size())
517     Цикл — for (std::size_t i = 0; i < edge_list.size(); ++i)
518       Вызывает outgoing_edges.push_back(std::make_pair(edge_list[i], get(weight, edge_list[i])))
521     Вызывает send(pg, id % procs_left, 1, &outgoing_edges[0], outgoing_edges.size())
524   Вызывает synchronize(pg)
528 Возвращает process_subgroup(pg, make_counting_iterator(process_id_type(0)), make_counting_iterator(procs_left))
```

<a id="sym-1661651"></a>

## boost::graph::distributed::dense_boruvka_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 541 · function

```
OutputIterator boost::graph::distributed::dense_boruvka_minimum_spanning_tree(const Graph & g,WeightMap weight_map,OutputIterator out,VertexIndexMap index_map,RankMap rank_map,ParentMap parent_map,SupervertexMap supervertex_map)
```

AST · строки 541–598

```
547 Объявляет — using boost::graph::parallel::process_group;
549 Операция — typedef typename graph_traits<Graph>::traversal_category traversal_category;
551 Вызывает BOOST_STATIC_ASSERT((is_convertible<traversal_category*, vertex_list_graph_tag*>::value))
554 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
555 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
556 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
557 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
560 Вызывает weight_map.set_max_ghost_cells(0)
563 Объявляет — disjoint_sets<RankMap, ParentMap> dset(rank_map, parent_map);
564 Объявляет — vertex_iterator vi, vi_end;
565 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
566   Вызывает dset.make_set(*vi)
568 Объявляет — std::vector<vertex_descriptor> supervertices;
569 Вызывает supervertices.assign(vertices(g).first, vertices(g).second)
577 Объявляет — std::vector<edge_descriptor> edge_list;
578 Вызывает kruskal_minimum_spanning_tree (make_vertex_and_edge_range(g, vertices(g).first, vertices(g).second, edges(g).first, edges(g).second), std::back_inserter(edge_list), boost::weight_map(weight_map). vertex_index_map(index_map))
588 Объявляет — vertices_size_type old_num_supervertices;
589 Тело цикла — do
590   Записывает в old_num_supervertices значение supervertices.size()
591   Записывает в out значение detail::boruvka_merge_step(process_group(g), g, weight_map, out, dset, supervertex_map, supervertices, edge_list)
589 Условие продолжения — (supervertices.size() < old_num_supervertices)
597 Возвращает out
```

<a id="sym-1661652"></a>

## boost::graph::distributed::dense_boruvka_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 603 · function

```
OutputIterator boost::graph::distributed::dense_boruvka_minimum_spanning_tree(const Graph & g,WeightMap weight_map,OutputIterator out,VertexIndex i_map)
```

AST · строки 603–617

```
606 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
608 Объявляет — std::vector<std::size_t> ranks(num_vertices(g));
609 Объявляет — std::vector<vertex_descriptor> parents(num_vertices(g));
610 Объявляет — std::vector<std::size_t> supervertices(num_vertices(g));
612 Возвращает dense_boruvka_minimum_spanning_tree (g, weight_map, out, i_map, make_iterator_property_map(ranks.begin(), i_map), make_iterator_property_map(parents.begin(), i_map), make_iterator_property_map(supervertices.begin(), i_map))
```

<a id="sym-1661653"></a>

## boost::graph::distributed::dense_boruvka_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 621 · function

```
OutputIterator boost::graph::distributed::dense_boruvka_minimum_spanning_tree(const Graph & g,WeightMap weight_map,OutputIterator out)
```

AST · строки 621–626

```
624 Возвращает dense_boruvka_minimum_spanning_tree(g, weight_map, out, get(vertex_index, g))
```

<a id="sym-1661654"></a>

## boost::graph::distributed::merge_local_minimum_spanning_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 634 · function

```
OutputIterator boost::graph::distributed::merge_local_minimum_spanning_trees(const Graph & g,WeightMap weight,OutputIterator out,GlobalIndexMap global_index)
```

AST · строки 634–680

```
638 Объявляет — using boost::graph::parallel::process_group_type;
639 Объявляет — using boost::graph::parallel::process_group;
641 Операция — typedef typename graph_traits<Graph>::traversal_category traversal_category;
643 Вызывает BOOST_STATIC_ASSERT((is_convertible<traversal_category*, vertex_list_graph_tag*>::value))
646 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
649 Вызывает weight.set_max_ghost_cells(0)
652 Объявляет — std::vector<edge_descriptor> edge_list;
653 Вызывает kruskal_minimum_spanning_tree (make_vertex_and_edge_range(g, vertices(g).first, vertices(g).second, edges(g).first, edges(g).second), std::back_inserter(edge_list), boost::weight_map(weight).vertex_index_map(global_index))
664 Объявляет — typename process_group_type<Graph>::type pg = process_group(g);
665 Цикл с условием — while (pg && num_processes(pg) > 1)
666   Записывает в pg значение detail::merge_local_minimum_spanning_trees_step (pg, g, vertices(g).first, vertices(g).second, edge_list, weight, global_index, detail::identity_function<edge_descriptor>(), true)
674 Если (pg && process_id(pg) == 0)
675   Записывает в out значение std::copy(edge_list.begin(), edge_list.end(), out)
678 Вызывает synchronize(process_group(g))
679 Возвращает out
```

<a id="sym-1661655"></a>

## boost::graph::distributed::merge_local_minimum_spanning_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 684 · function

```
OutputIterator boost::graph::distributed::merge_local_minimum_spanning_trees(const Graph & g,WeightMap weight,OutputIterator out)
```

AST · строки 684–689

```
687 Возвращает merge_local_minimum_spanning_trees(g, weight, out, get(vertex_index, g))
```

<a id="sym-1661656"></a>

## boost::graph::distributed::boruvka_then_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 698 · function

```
OutputIterator boost::graph::distributed::boruvka_then_merge(const Graph & g,WeightMap weight,OutputIterator out,GlobalIndexMap index,RankMap rank_map,ParentMap parent_map,SupervertexMap supervertex_map)
```

AST · строки 698–783

```
702 Объявляет — using std::log;
703 Объявляет — using boost::graph::parallel::process_group_type;
704 Объявляет — using boost::graph::parallel::process_group;
706 Операция — typedef typename graph_traits<Graph>::traversal_category traversal_category;
708 Вызывает BOOST_STATIC_ASSERT((is_convertible<traversal_category*, vertex_list_graph_tag*>::value))
711 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
712 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
713 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
714 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
717 Вызывает weight.set_max_ghost_cells(0)
720 Объявляет — std::vector<edge_descriptor> edge_list;
721 Вызывает kruskal_minimum_spanning_tree (make_vertex_and_edge_range(g, vertices(g).first, vertices(g).second, edges(g).first, edges(g).second), std::back_inserter(edge_list), boost::weight_map(weight). vertex_index_map(index))
729 Объявляет — disjoint_sets<RankMap, ParentMap> dset(rank_map, parent_map);
730 Объявляет — vertex_iterator vi, vi_end;
731 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
732   Вызывает dset.make_set(*vi)
735 Объявляет — std::vector<vertex_descriptor> supervertices;
736 Вызывает supervertices.assign(vertices(g).first, vertices(g).second)
740 Объявляет — const std::size_t tree_factor = 3;
741 Объявляет — double log_d_p = log((double)num_processes(process_group(g))) / log((double)tree_factor);
743 Объявляет — vertices_size_type target_supervertices = vertices_size_type(num_vertices(g) / (log_d_p * log_d_p));
745 Объявляет — vertices_size_type old_num_supervertices;
746 Цикл с условием — while (supervertices.size() > target_supervertices)
747   Записывает в old_num_supervertices значение supervertices.size()
748   Записывает в out значение detail::boruvka_merge_step(process_group(g), g, weight, out, dset, supervertex_map, supervertices, edge_list)
752   Если (supervertices.size() == old_num_supervertices)
753     Возвращает out
757 Цикл — for (std::size_t i = 0; i < supervertices.size(); ++i)
758   Вызывает put(supervertex_map, supervertices[i], i)
762 Объявляет — typename process_group_type<Graph>::type pg = process_group(g);
763 Объявляет — bool have_msf = false;
764 Цикл с условием — while (pg && num_processes(pg) > 1)
765   Записывает в pg значение detail::merge_local_minimum_spanning_trees_step (pg, g, supervertices.begin(), supervertices.end(), edge_list, weight, supervertex_map, detail::make_supervertex_edge_descriptor(g, dset), have_msf)
770   Записывает в have_msf значение true
778 Если (pg && process_id(pg) == 0)
779   Записывает в out значение std::copy(edge_list.begin(), edge_list.end(), out)
781 Вызывает synchronize(process_group(g))
782 Возвращает out
```

<a id="sym-1661657"></a>

## boost::graph::distributed::boruvka_then_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 788 · function

```
OutputIterator boost::graph::distributed::boruvka_then_merge(const Graph & g,WeightMap weight,OutputIterator out,GlobalIndexMap index)
```

AST · строки 788–802

```
791 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
792 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
793 Объявляет — std::vector<vertices_size_type> ranks(num_vertices(g));
794 Объявляет — std::vector<vertex_descriptor> parents(num_vertices(g));
795 Объявляет — std::vector<vertices_size_type> supervertex_indices(num_vertices(g));
797 Возвращает boruvka_then_merge (g, weight, out, index, make_iterator_property_map(ranks.begin(), index), make_iterator_property_map(parents.begin(), index), make_iterator_property_map(supervertex_indices.begin(), index))
```

<a id="sym-1661658"></a>

## boost::graph::distributed::boruvka_then_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 806 · function

```
OutputIterator boost::graph::distributed::boruvka_then_merge(const Graph & g,WeightMap weight,OutputIterator out)
```

AST · строки 806–807

```
807 Возвращает boruvka_then_merge(g, weight, out, get(vertex_index, g))
```

<a id="sym-1661659"></a>

## boost::graph::distributed::boruvka_mixed_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 816 · function

```
OutputIterator boost::graph::distributed::boruvka_mixed_merge(const Graph & g,WeightMap weight,OutputIterator out,GlobalIndexMap index,RankMap rank_map,ParentMap parent_map,SupervertexMap supervertex_map)
```

AST · строки 816–902

```
820 Объявляет — using boost::graph::parallel::process_group_type;
821 Объявляет — using boost::graph::parallel::process_group;
823 Операция — typedef typename graph_traits<Graph>::traversal_category traversal_category;
825 Вызывает BOOST_STATIC_ASSERT((is_convertible<traversal_category*, vertex_list_graph_tag*>::value))
828 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
829 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
830 Операция — typedef typename graph_traits<Graph>::vertex_iterator vertex_iterator;
831 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
834 Вызывает weight.set_max_ghost_cells(0)
837 Объявляет — disjoint_sets<RankMap, ParentMap> dset(rank_map, parent_map);
838 Объявляет — vertex_iterator vi, vi_end;
839 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
840   Вызывает dset.make_set(*vi)
843 Объявляет — std::vector<vertex_descriptor> supervertices;
844 Вызывает supervertices.assign(vertices(g).first, vertices(g).second)
847 Объявляет — std::vector<edge_descriptor> edge_list;
848 Вызывает kruskal_minimum_spanning_tree (make_vertex_and_edge_range(g, vertices(g).first, vertices(g).second, edges(g).first, edges(g).second), std::back_inserter(edge_list), boost::weight_map(weight). vertex_index_map(index))
855 Если (num_processes(process_group(g)) == 1)
856   Возвращает std::copy(edge_list.begin(), edge_list.end(), out)
865 Объявляет — typename process_group_type<Graph>::type pg = process_group(g);
866 Объявляет — vertices_size_type old_num_supervertices;
867 Цикл с условием — while (pg && num_processes(pg) > 1)
869   Записывает в old_num_supervertices значение supervertices.size()
870   Записывает в out значение detail::boruvka_merge_step(pg, g, weight, out, dset, supervertex_map, supervertices, edge_list)
873   Если (old_num_supervertices == supervertices.size())
874     Вызывает edge_list.clear()
875     Выходит из ближайшего цикла или switch — break;
879   Цикл — for (std::size_t i = 0; i < supervertices.size(); ++i)
880     Вызывает put(supervertex_map, supervertices[i], i)
884   Записывает в pg значение detail::merge_local_minimum_spanning_trees_step (pg, g, supervertices.begin(), supervertices.end(), edge_list, weight, supervertex_map, detail::make_supervertex_edge_descriptor(g, dset), true)
897 Если (pg && process_id(pg) == 0)
898   Записывает в out значение std::copy(edge_list.begin(), edge_list.end(), out)
900 Вызывает synchronize(process_group(g))
901 Возвращает out
```

<a id="sym-1661660"></a>

## boost::graph::distributed::boruvka_mixed_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 907 · function

```
OutputIterator boost::graph::distributed::boruvka_mixed_merge(const Graph & g,WeightMap weight,OutputIterator out,GlobalIndexMap index)
```

AST · строки 907–921

```
910 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
911 Операция — typedef typename graph_traits<Graph>::vertices_size_type vertices_size_type;
912 Объявляет — std::vector<vertices_size_type> ranks(num_vertices(g));
913 Объявляет — std::vector<vertex_descriptor> parents(num_vertices(g));
914 Объявляет — std::vector<vertices_size_type> supervertex_indices(num_vertices(g));
916 Возвращает boruvka_mixed_merge (g, weight, out, index, make_iterator_property_map(ranks.begin(), index), make_iterator_property_map(parents.begin(), index), make_iterator_property_map(supervertex_indices.begin(), index))
```

<a id="sym-1661661"></a>

## boost::graph::distributed::boruvka_mixed_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dehne_gotz_min_spanning_tree.hpp, строка 925 · function

```
OutputIterator boost::graph::distributed::boruvka_mixed_merge(const Graph & g,WeightMap weight,OutputIterator out)
```

AST · строки 925–926

```
926 Возвращает boruvka_mixed_merge(g, weight, out, get(vertex_index, g))
```

<a id="sym-1661662"></a>

## boost::graph::distributed::delta_stepping_impl::delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 95 · prototype

```
boost::graph::distributed::delta_stepping_impl::delta_stepping_impl(const Graph & g,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight,Dist delta)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661671)

<a id="sym-1661663"></a>

## boost::graph::distributed::delta_stepping_impl::delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 101 · prototype

```
boost::graph::distributed::delta_stepping_impl::delta_stepping_impl(const Graph & g,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661672)

<a id="sym-1661664"></a>

## boost::graph::distributed::delta_stepping_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 106 · prototype

```
void boost::graph::distributed::delta_stepping_impl::run(Vertex s)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661673)

<a id="sym-1661665"></a>

## boost::graph::distributed::delta_stepping_impl::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 110 · prototype

```
void boost::graph::distributed::delta_stepping_impl::relax(Vertex u,Vertex v,Dist x)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661674)

Комментарий исходника

```
Relax the edge (u, v), creating a new best path of distance x.
```

<a id="sym-1661666"></a>

## boost::graph::distributed::delta_stepping_impl::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 114 · prototype

```
void boost::graph::distributed::delta_stepping_impl::synchronize()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661675)

Комментарий исходника

```
Synchronize all of the processes, by receiving all messages that
have not yet been received.
```

<a id="sym-1661667"></a>

## boost::graph::distributed::delta_stepping_impl::handle_relax_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 119 · function

```
void boost::graph::distributed::delta_stepping_impl::handle_relax_message(Vertex v,Dist x)
```

Передаёт управление relax с аргументами v, v, x. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает relax(v, v, x)
```

<a id="sym-1661668"></a>

## boost::graph::distributed::delta_stepping_impl::handle_relax_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 124 · function

```
void boost::graph::distributed::delta_stepping_impl::handle_relax_message(Vertex v,const std::pair<Dist,Vertex> & p)
```

Передаёт управление relax с аргументами p.second, v, p.first. Сам вызов записан как отдельная инструкция.

AST · строки 124–125

```
125 Вызывает relax(p.second, v, p.first)
```

<a id="sym-1661669"></a>

## boost::graph::distributed::delta_stepping_impl::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 128 · prototype

```
void boost::graph::distributed::delta_stepping_impl::setup_triggers()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661676)

Комментарий исходника

```
Setup triggers for msg_relax messages
```

<a id="sym-1661670"></a>

## boost::graph::distributed::delta_stepping_impl::handle_msg_relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 130 · function

```
void boost::graph::distributed::delta_stepping_impl::handle_msg_relax(int,int,const std::pair<Vertex,typename MessageValue::type> & data,trigger_receive_context)
```

Передаёт управление handle_relax_message с аргументами data.first, data.second. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
133 Вызывает handle_relax_message(data.first, data.second)
```

<a id="sym-1661671"></a>

## boost::graph::distributed::delta_stepping_impl::delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 168 · function

```
boost::graph::distributed::delta_stepping_impl::delta_stepping_impl(const Graph & g,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight,Dist delta)
```

AST · строки 168–183

```
173 Инициализирует — : g(g), predecessor(predecessor), distance(distance), weight(weight), delta(delta), pg(boost::graph::parallel::process_group_adl(g), attach_distributed_object()), owner(get(vertex_owner, g)), local(get(vertex_local, g))
182 Вызывает setup_triggers()
```

<a id="sym-1661672"></a>

## boost::graph::distributed::delta_stepping_impl::delta_stepping_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 188 · function

```
boost::graph::distributed::delta_stepping_impl::delta_stepping_impl(const Graph & g,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight)
```

AST с фрагментами · строки 188–223

```
192 Инициализирует — : g(g), predecessor(predecessor), distance(distance), weight(weight), pg(boost::graph::parallel::process_group_adl(g), attach_distributed_object()), owner(get(vertex_owner, g)), local(get(vertex_local, g))
200 Объявляет — using boost::parallel::all_reduce;
201 Объявляет — using boost::parallel::maximum;
202 Объявляет — using std::max;
205 Объявляет — Dist max_edge_weight = 0;
206 Объявляет — Degree max_degree = 0;
207 Вложенное определение — BGL_FORALL_VERTICES_T(u, g, Graph) {
213 Записывает в max_edge_weight значение all_reduce(pg, max_edge_weight, maximum<Dist>())
214 Записывает в max_degree значение all_reduce(pg, max_degree, maximum<Degree>())
218 Записывает в delta значение max_edge_weight / max_degree
219 Если (delta == 0)
220   Записывает в delta значение 1
222 Вызывает setup_triggers()
```

<a id="sym-1661673"></a>

## boost::graph::distributed::delta_stepping_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 229 · function

```
void boost::graph::distributed::delta_stepping_impl::run(Vertex s)
```

AST с фрагментами · строки 229–360

```
231 Объявляет — Dist inf = (std::numeric_limits<Dist>::max)();
234 Вызывает position_in_bucket.clear()
235 Вызывает position_in_bucket.resize(num_vertices(g), dummy_list.end())
238 Вызывает vertex_was_deleted.clear()
239 Вызывает vertex_was_deleted.resize(num_vertices(g), false)
242 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
243 Вызывает put(distance, v, inf)
246 Если (get(owner, s) == process_id(pg))
248   Вызывает relax(s, s, 0)
249 Иначе
251   Вызывает cache(distance, s, 0)
253 Объявляет — BucketIndex max_bucket = (std::numeric_limits<BucketIndex>::max)();
254 Объявляет — BucketIndex current_bucket = 0;
255 Тело цикла — do
257   Вызывает synchronize()
260   Цикл с условием — while (current_bucket < buckets.size() && (!buckets[current_bucket] || buckets[current_bucket]->empty()))
262     Операция — ++current_bucket
263   Если (current_bucket >= buckets.size())
264     Записывает в current_bucket значение max_bucket
266   Ветка препроцессора — #ifdef PBGL_DELTA_STEPPING_DEBUG
267     Операция — std::cerr << "#" << process_id(pg) << ": lowest bucket is #" << current_bucket << std::endl
272   Объявляет — using boost::parallel::all_reduce;
273   Объявляет — using boost::parallel::minimum;
274   Записывает в current_bucket значение all_reduce(pg, current_bucket, minimum<BucketIndex>())
276   Если (current_bucket == max_bucket)
278     Выходит из ближайшего цикла или switch — break;
280   Ветка препроцессора — #ifdef PBGL_DELTA_STEPPING_DEBUG
281     Если (process_id(pg) == 0)
282       Операция — std::cerr << "Processing bucket #" << current_bucket << std::endl
289   Объявляет — std::vector<Vertex> deleted_vertices;
292   Объявляет — bool nonempty_bucket;
293   Тело цикла — do
296     Если (current_bucket < buckets.size() && buckets[current_bucket])
297       Объявляет — Bucket& bucket = *buckets[current_bucket];
299       Цикл с условием — while (!bucket.empty())
300         Объявляет — Vertex u = bucket.front();
302         Ветка препроцессора — #ifdef PBGL_DELTA_STEPPING_DEBUG
303           Операция — std::cerr << "#" << process_id(pg) << ": processing vertex " << get(vertex_global, g, u).second << "@" << get(vertex_global, g, u).first << std::endl
310         Вызывает bucket.pop_front()
314         Если (!vertex_was_deleted[get(local, u)])
315           Записывает в vertex_was_deleted[get(local, u)] значение true
316           Вызывает deleted_vertices.push_back(u)
320         Объявляет — Dist u_dist = get(distance, u);
321         Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
322         Если (get(weight, e) <= delta)
323           Вызывает relax(u, target(e, g), u_dist + get(weight, e))
328     Вызывает synchronize()
331     Записывает в nonempty_bucket значение (current_bucket < buckets.size() && buckets[current_bucket] && !buckets[current_bucket]->empty())
293   Условие продолжения — (all_reduce(pg, nonempty_bucket, std::logical_or<bool>()))
338   Цикл — for (typename std::vector<Vertex>::iterator iter = deleted_vertices.begin(); iter != deleted_vertices.end(); ++iter)
341     Объявляет — Vertex u = *iter;
342     Объявляет — Dist u_dist = get(distance, u);
343     Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
344     Если (get(weight, e) > delta)
345       Вызывает relax(u, target(e, g), u_dist + get(weight, e))
349   Операция — ++current_bucket
255 Условие продолжения — (true)
353 Цикл — for (typename std::vector<Bucket*>::iterator iter = buckets.begin(); iter != buckets.end(); ++iter)
355   Если (*iter)
356     Операция — delete *iter
357     Записывает в *iter значение 0
```

<a id="sym-1661674"></a>

## boost::graph::distributed::delta_stepping_impl::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 366 · function

```
void boost::graph::distributed::delta_stepping_impl::relax(Vertex u,Vertex v,Dist x)
```

AST · строки 366–429

```
368 Ветка препроцессора — #ifdef PBGL_DELTA_STEPPING_DEBUG
369   Операция — std::cerr << "#" << process_id(pg) << ": relax(" << get(vertex_global, g, u).second << "@" << get(vertex_global, g, u).first << ", " << get(vertex_global, g, v).second << "@" << get(vertex_global, g, v).first << ", " << x << ")" << std::endl
377 Если (x < get(distance, v))
379   Если (get(owner, v) == process_id(pg))
381     Объявляет — BucketIndex new_index = static_cast<BucketIndex>(x / delta);
384     Если (new_index >= buckets.size())
384       Вызывает buckets.resize(new_index + 1, 0)
387     Если (!buckets[new_index])
387       Записывает в buckets[new_index] значение new Bucket
389     Если (get(distance, v) != (std::numeric_limits<Dist>::max)() && !vertex_was_deleted[get(local, v)])
393       Объявляет — BucketIndex old_index = static_cast<BucketIndex>(get(distance, v) / delta);
395       Вызывает buckets[new_index]->splice(buckets[new_index]->end(), *buckets[old_index], position_in_bucket[get(local, v)])
398     Иначе
401       Вызывает buckets[new_index]->push_back(v)
405     Записывает в position_in_bucket[get(local, v)] значение buckets[new_index]->end()
406     Операция — --position_in_bucket[get(local, v)]
409     Вызывает put(predecessor, v, u)
410     Вызывает put(distance, v, x)
411   Иначе
412     Ветка препроцессора — #ifdef PBGL_DELTA_STEPPING_DEBUG
413       Операция — std::cerr << "#" << process_id(pg) << ": sending relax(" << get(vertex_global, g, u).second << "@" << get(vertex_global, g, u).first << ", " << get(vertex_global, g, v).second << "@" << get(vertex_global, g, v).first << ", " << x << ") to " << get(owner, v) << std::endl
422     Вызывает send(pg, get(owner, v), msg_relax, std::make_pair(v, MessageValue::create(x, u)))
426     Вызывает cache(distance, v, x)
```

<a id="sym-1661675"></a>

## boost::graph::distributed::delta_stepping_impl::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 435 · function

```
void boost::graph::distributed::delta_stepping_impl::synchronize()
```

AST · строки 435–453

```
437 Объявляет — using boost::parallel::synchronize;
440 Вызывает synchronize(pg)
```

<a id="sym-1661676"></a>

## boost::graph::distributed::delta_stepping_impl::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 459 · function

```
void boost::graph::distributed::delta_stepping_impl::setup_triggers()
```

AST · строки 459–465

```
461 Объявляет — using boost::graph::parallel::simple_trigger;
463 Вызывает simple_trigger(pg, msg_relax, this, &delta_stepping_impl::handle_msg_relax)
```

<a id="sym-1661677"></a>

## boost::graph::distributed::delta_stepping_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 470 · function

```
void boost::graph::distributed::delta_stepping_shortest_paths(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight,typename property_traits<EdgeWeightMap>::value_type delta)
```

AST · строки 470–488

```
478 Вызывает set_property_map_role(vertex_distance, distance)
482 Объявляет — delta_stepping_impl<Graph, PredecessorMap, DistanceMap, EdgeWeightMap> impl(g, predecessor, distance, weight, delta);
487 Вызывает impl.run(s)
```

<a id="sym-1661678"></a>

## boost::graph::distributed::delta_stepping_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/delta_stepping_shortest_paths.hpp, строка 493 · function

```
void boost::graph::distributed::delta_stepping_shortest_paths(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,EdgeWeightMap weight)
```

AST · строки 493–510

```
500 Вызывает set_property_map_role(vertex_distance, distance)
504 Объявляет — delta_stepping_impl<Graph, PredecessorMap, DistanceMap, EdgeWeightMap> impl(g, predecessor, distance, weight);
509 Вызывает impl.run(s)
```

<a id="sym-1661679"></a>

## boost::graph::distributed::detail::parallel_dfs::parallel_dfs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 58 · function

```
boost::graph::distributed::detail::parallel_dfs::parallel_dfs(const DistributedGraph & g,ColorMap color,ParentMap parent,ExploreMap explore,VertexIndexMap index_map,DFSVisitor vis)
```

AST · строки 58–64

```
61 Инициализирует — : g(g), color(color), parent(parent), explore(explore), index_map(index_map), vis(vis), pg(process_group(g)), owner(get(vertex_owner, g)), next_out_edge(num_vertices(g))
64 Пустое тело функции.
```

<a id="sym-1661680"></a>

## boost::graph::distributed::detail::parallel_dfs::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 66 · function

```
void boost::graph::distributed::detail::parallel_dfs::run(vertex_descriptor s)
```

AST · строки 66–171

```
68 Объявляет — vertex_iterator vi, vi_end;
69 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
70   Вызывает put(color, *vi, Color::white())
71   Вызывает put(parent, *vi, *vi)
72   Вызывает put(explore, *vi, *vi)
73   Записывает в next_out_edge[get(index_map, *vi)] значение out_edges(*vi, g).first
74   Вызывает vis.initialize_vertex(*vi, g)
77 Вызывает vis.start_vertex(s, g)
79 Если (get(owner, s) == process_id(pg))
80   Вызывает send_oob(pg, get(owner, s), discover_msg, vertex_pair(s, s))
83 Объявляет — bool done = false;
84 Цикл с условием — while (!done)
85   Объявляет — std::pair<process_id_type, int> msg = *pg.poll(true);
87   Выбор ветви — switch (msg.second)
88     Ветка discover_msg
90       Объявляет — vertex_pair p;
91       Вызывает receive_oob(pg, msg.first, msg.second, p)
93       Если (p.first != p.second)
95         Если (get(color, p.second) != Color::black())
96           Вызывает local_put(color, p.second, Color::gray())
98         Если (recover(p))
98           Выходит из ближайшего цикла или switch — break;
101       Если (get(color, p.first) == Color::white())
102         Вызывает put(color, p.first, Color::gray())
103         Вызывает put(parent, p.first, p.second)
105         Вызывает vis.discover_vertex(p.first, g)
107         Если (shift_center_of_activity(p.first))
107           Выходит из ближайшего цикла или switch — break;
109         Объявляет — out_edge_iterator ei, ei_end;
110         Цикл — for (boost::tie(ei,ei_end) = out_edges(p.first, g); ei != ei_end; ++ei)
115           Если (get(parent, p.first) != target(*ei, g) && get(explore, p.first) != target(*ei, g))
117             Объявляет — vertex_pair visit(target(*ei, g), p.first);
119             Вызывает send_oob(pg, get(owner, target(*ei, g)), visited_msg, visit)
124       Выходит из ближайшего цикла или switch — break;
126     Ветка visited_msg
128       Объявляет — vertex_pair p;
129       Вызывает receive_oob(pg, msg.first, msg.second, p)
132       Если (get(color, p.second) != Color::black())
133         Вызывает local_put(color, p.second, Color::gray())
135       Вызывает recover(p)
137       Выходит из ближайшего цикла или switch — break;
139     Ветка return_msg
141       Объявляет — vertex_pair p;
142       Вызывает receive_oob(pg, msg.first, msg.second, p)
145       Вызывает local_put(color, p.second, Color::black())
147       Вызывает shift_center_of_activity(p.first)
149       Выходит из ближайшего цикла или switch — break;
151     Ветка done_msg
153       Вызывает receive_oob(pg, msg.first, msg.second, done)
156       Записывает в done значение true
157       Объявляет — process_id_type id = process_id(pg);
158       Объявляет — process_id_type left = 2*id + 1;
159       Объявляет — process_id_type right = left + 1;
160       Если (left < num_processes(pg))
161         Вызывает send_oob(pg, left, done_msg, done)
162       Если (right < num_processes(pg))
163         Вызывает send_oob(pg, right, done_msg, done)
165       Выходит из ближайшего цикла или switch — break;
167     Ветка default
168       Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661681"></a>

## boost::graph::distributed::detail::parallel_dfs::recover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 174 · function

```
bool boost::graph::distributed::detail::parallel_dfs::recover(const vertex_pair & p)
```

AST · строки 174–181

```
176 Если (get(explore, p.first) == p.second)
177   Возвращает shift_center_of_activity(p.first)
179 Иначе
180   Возвращает false
```

<a id="sym-1661682"></a>

## boost::graph::distributed::detail::parallel_dfs::shift_center_of_activity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 183 · function

```
bool boost::graph::distributed::detail::parallel_dfs::shift_center_of_activity(vertex_descriptor i)
```

AST · строки 183–218

```
185 Цикл — for (out_edge_iterator ei = next_out_edge[get(index_map, i)], ei_end = out_edges(i, g).second; ei != ei_end; ++ei)
188   Вызывает vis.examine_edge(*ei, g)
190   Объявляет — vertex_descriptor k = target(*ei, g);
191   Объявляет — color_type target_color = get(color, k);
192   Если (target_color == Color::black())
192     Вызывает vis.forward_or_cross_edge(*ei, g)
193   Иначе
193     Если (target_color == Color::gray())
193       Вызывает vis.back_edge(*ei, g)
194     Иначе
195       Вызывает put(explore, i, k)
196       Вызывает vis.tree_edge(*ei, g)
197       Объявляет — vertex_pair p(k, i);
198       Вызывает send_oob(pg, get(owner, k), discover_msg, p)
199       Записывает в next_out_edge[get(index_map, i)] значение ++ei
200       Возвращает false
204 Записывает в next_out_edge[get(index_map, i)] значение out_edges(i, g).second
205 Вызывает put(explore, i, i)
206 Вызывает put(color, i, Color::black())
207 Вызывает vis.finish_vertex(i, g)
209 Если (get(parent, i) == i)
210   Вызывает send_oob(pg, 0, done_msg, true)
211   Возвращает true
213 Иначе
214   Объявляет — vertex_pair ret(get(parent, i), i);
215   Вызывает send_oob(pg, get(owner, ret.first), return_msg, ret)
217 Возвращает false
```

<a id="sym-1661683"></a>

## boost::graph::distributed::tsin_depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 235 · function

```
void boost::graph::distributed::tsin_depth_first_visit(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,DFSVisitor vis,ColorMap color,ParentMap parent,ExploreMap explore,VertexIndexMap index_map)
```

AST · строки 235–254

```
241 Операция — typedef typename graph_traits<DistributedGraph>::directed_category directed_category;
243 Вызывает BOOST_STATIC_ASSERT( (is_convertible<directed_category, undirected_tag>::value))
246 Вызывает set_property_map_role(vertex_color, color)
247 Объявляет — graph::distributed::detail::parallel_dfs <DistributedGraph, ColorMap, ParentMap, ExploreMap, VertexIndexMap, DFSVisitor> do_dfs(g, color, parent, explore, index_map, vis);
250 Вызывает do_dfs.run(s)
252 Объявляет — using boost::graph::parallel::process_group;
253 Вызывает synchronize(process_group(g))
```

<a id="sym-1661684"></a>

## boost::graph::distributed::tsin_depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 259 · function

```
void boost::graph::distributed::tsin_depth_first_visit(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,DFSVisitor vis,VertexIndexMap index_map)
```

AST · строки 259–278

```
265 Операция — typedef typename graph_traits<DistributedGraph>::vertex_descriptor vertex_descriptor;
268 Объявляет — std::vector<default_color_type> colors(num_vertices(g));
269 Объявляет — std::vector<vertex_descriptor> parent(num_vertices(g));
270 Объявляет — std::vector<vertex_descriptor> explore(num_vertices(g));
271 Вызывает tsin_depth_first_visit (g, s, vis, make_iterator_property_map(colors.begin(), index_map), make_iterator_property_map(parent.begin(), index_map), make_iterator_property_map(explore.begin(), index_map), index_map)
```

<a id="sym-1661685"></a>

## boost::graph::distributed::tsin_depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 283 · function

```
void boost::graph::distributed::tsin_depth_first_visit(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,DFSVisitor vis)
```

AST · строки 283–289

```
288 Вызывает tsin_depth_first_visit(g, s, vis, get(vertex_index, g))
```

<a id="sym-1661686"></a>

## boost::depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/depth_first_search.hpp, строка 298 · function

```
void boost::depth_first_visit(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,DFSVisitor vis)
```

AST · строки 298–304

```
303 Вызывает graph::tsin_depth_first_visit(g, s, vis, get(vertex_index, g))
```

<a id="sym-1661687"></a>

## boost::graph::distributed::detail::dijkstra_msg_value::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/dijkstra_shortest_paths.hpp, строка 34 · function

```
type boost::graph::distributed::detail::dijkstra_msg_value::create(distance_type dist,predecessor_type pred)
```

Возвращает результат std::make_pair с аргументами dist, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–35

```
35 Возвращает std::make_pair(dist, pred)
```

<a id="sym-1661688"></a>

## boost::graph::distributed::detail::dijkstra_msg_value::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/dijkstra_shortest_paths.hpp, строка 45 · function

```
type boost::graph::distributed::detail::dijkstra_msg_value::create(type dist,vertex_descriptor)
```

AST · строки 45–45

```
45 Возвращает dist
```

<a id="sym-1661689"></a>

## boost::filtered_queue::filtered_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 40 · function

```
boost::filtered_queue::filtered_queue(const buffer_type & buffer=buffer_type (),const predicate_type & pred=predicate_type ())
```

AST · строки 40–42

```
42 Инициализирует — : buffer(buffer), pred(pred)
42 Пустое тело функции.
```

<a id="sym-1661690"></a>

## boost::filtered_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 49 · function

```
void boost::filtered_queue::push(const value_type & x)
```

AST · строки 49–49

```
49 Если (pred(x))
49   Вызывает buffer.push(x)
```

<a id="sym-1661691"></a>

## boost::filtered_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 55 · function

```
void boost::filtered_queue::pop()
```

Передаёт управление buffer.pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает buffer.pop()
```

<a id="sym-1661692"></a>

## boost::filtered_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 61 · function

```
value_type & boost::filtered_queue::top()
```

Возвращает результат buffer.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает buffer.top()
```

<a id="sym-1661693"></a>

## boost::filtered_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 66 · function

```
const value_type & boost::filtered_queue::top() const
```

Возвращает результат buffer.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает buffer.top()
```

<a id="sym-1661694"></a>

## boost::filtered_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 69 · function

```
size_type boost::filtered_queue::size() const
```

Возвращает результат buffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает buffer.size()
```

<a id="sym-1661695"></a>

## boost::filtered_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 72 · function

```
bool boost::filtered_queue::empty() const
```

Возвращает результат buffer.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает buffer.empty()
```

<a id="sym-1661696"></a>

## boost::filtered_queue::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 75 · function

```
buffer_type & boost::filtered_queue::base()
```

Границы Ctags · строки 75–75

```
75 Возвращает buffer
```

<a id="sym-1661697"></a>

## boost::filtered_queue::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 76 · function

```
const buffer_type & boost::filtered_queue::base() const
```

Границы Ctags · строки 76–76

```
76 Возвращает buffer
```

<a id="sym-1661698"></a>

## boost::filtered_queue::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 79 · function

```
void boost::filtered_queue::swap(filtered_queue & other)
```

AST · строки 79–84

```
81 Объявляет — using std::swap;
82 Вызывает swap(buffer, other.buffer)
83 Вызывает swap(pred, other.pred)
```

<a id="sym-1661699"></a>

## boost::make_filtered_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 94 · function

```
filtered_queue<Buffer,Predicate> boost::make_filtered_queue(const Buffer & buffer,const Predicate & pred)
```

AST · строки 94–95

```
95 Возвращает filtered_queue<Buffer, Predicate>(buffer, pred)
```

<a id="sym-1661700"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/filtered_queue.hpp, строка 100 · function

```
void boost::swap(filtered_queue<Buffer,Predicate> & x,filtered_queue<Buffer,Predicate> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 100–104

```
103 Вызывает x.swap(y)
```

<a id="sym-1661701"></a>

## boost::graph::distributed::mpi_process_group::impl::incoming_messages::incoming_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 58 · prototype

```
boost::graph::distributed::mpi_process_group::impl::incoming_messages::incoming_messages()
```

Реализация для этой записи пока не установлена.

<a id="sym-1661702"></a>

## boost::graph::distributed::mpi_process_group::impl::incoming_messages::~incoming_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 59 · function

```
boost::graph::distributed::mpi_process_group::impl::incoming_messages::~incoming_messages()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1661703"></a>

## boost::graph::distributed::mpi_process_group::impl::free_sent_batches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 148 · prototype

```
void boost::graph::distributed::mpi_process_group::impl::free_sent_batches()
```

Реализация для этой записи пока не установлена.

<a id="sym-1661704"></a>

## boost::graph::distributed::mpi_process_group::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 153 · prototype

```
boost::graph::distributed::mpi_process_group::impl::impl(std::size_t num_headers,std::size_t buffers_size,communicator_type parent_comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661705"></a>

## boost::graph::distributed::mpi_process_group::impl::~impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 155 · prototype

```
boost::graph::distributed::mpi_process_group::impl::~impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1661706"></a>

## boost::graph::distributed::mpi_process_group::impl::set_batch_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 158 · prototype

```
void boost::graph::distributed::mpi_process_group::impl::set_batch_size(std::size_t header_num,std::size_t buffer_sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661707"></a>

## boost::graph::distributed::mpi_process_group::trigger_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 161 · function

```
trigger_receive_context boost::graph::distributed::mpi_process_group::trigger_context() const
```

AST · строки 161–164

```
163 Возвращает impl_->trigger_context
```

<a id="sym-1661708"></a>

## boost::graph::distributed::mpi_process_group::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 168 · function

```
void boost::graph::distributed::mpi_process_group::send_impl(int dest,int tag,const T & value,mpl::true_) const
```

AST · строки 168–194

```
171 Вызывает BOOST_ASSERT(tag < msg_reserved_first || tag > msg_reserved_last)
173 Объявляет — impl::outgoing_messages& outgoing = impl_->outgoing[dest];
176 Объявляет — impl::message_header header;
177 Записывает в header.source значение process_id(*this)
178 Записывает в header.tag значение tag
179 Записывает в header.offset значение outgoing.buffer.size()
181 Объявляет — boost::mpi::packed_oarchive oa(impl_->comm, outgoing.buffer);
182 Операция — oa << value
184 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
185   Операция — std::cerr << "SEND: " << process_id(*this) << " -> " << dest << ", tag = " << tag << ", bytes = " << packed_size << std::endl
190 Записывает в header.bytes значение outgoing.buffer.size() - header.offset
191 Вызывает outgoing.headers.push_back(header)
193 Вызывает maybe_send_batch(dest)
```

<a id="sym-1661709"></a>

## boost::graph::distributed::mpi_process_group::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 199 · function

```
void boost::graph::distributed::mpi_process_group::send_impl(int dest,int tag,const T & value,mpl::false_) const
```

AST · строки 199–225

```
202 Вызывает BOOST_ASSERT(tag < msg_reserved_first || tag > msg_reserved_last)
204 Объявляет — impl::outgoing_messages& outgoing = impl_->outgoing[dest];
207 Объявляет — impl::message_header header;
208 Записывает в header.source значение process_id(*this)
209 Записывает в header.tag значение tag
210 Записывает в header.offset значение outgoing.buffer.size()
213 Объявляет — boost::mpi::packed_oarchive out(impl_->comm, outgoing.buffer);
214 Операция — out << value
217 Записывает в header.bytes значение outgoing.buffer.size() - header.offset
218 Вызывает outgoing.headers.push_back(header)
219 Вызывает maybe_send_batch(dest)
221 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
222   Операция — std::cerr << "SEND: " << process_id(*this) << " -> " << dest << ", tag = " << tag << ", bytes = " << header.bytes << std::endl
```

<a id="sym-1661710"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 229 · function

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T & value)
```

AST · строки 229–234

```
232 Вызывает pg.send_impl(dest, pg.encode_tag(pg.my_block_number(), tag), value, boost::mpi::is_mpi_datatype<T>())
```

<a id="sym-1661711"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 238 · function

```
enable_if<boost::mpi::is_mpi_datatype<T>,void>::type boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T values[],std::size_t n)
```

AST · строки 238–244

```
241 Вызывает pg.send_impl(dest, pg.encode_tag(pg.my_block_number(), tag), boost::serialization::make_array(values,n), boost::mpl::true_())
```

<a id="sym-1661712"></a>

## boost::graph::distributed::mpi_process_group::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 249 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>,void>::type boost::graph::distributed::mpi_process_group::array_send_impl(int dest,int tag,const T values[],std::size_t n) const
```

AST · строки 249–277

```
251 Вызывает BOOST_ASSERT(tag < msg_reserved_first || tag > msg_reserved_last)
253 Объявляет — impl::outgoing_messages& outgoing = impl_->outgoing[dest];
256 Объявляет — impl::message_header header;
257 Записывает в header.source значение process_id(*this)
258 Записывает в header.tag значение tag
259 Записывает в header.offset значение outgoing.buffer.size()
262 Объявляет — boost::mpi::packed_oarchive out(impl_->comm, outgoing.buffer);
263 Операция — out << n
265 Цикл — for (std::size_t i = 0; i < n; ++i)
266   Операция — out << values[i]
269 Записывает в header.bytes значение outgoing.buffer.size() - header.offset
270 Вызывает outgoing.headers.push_back(header)
271 Вызывает maybe_send_batch(dest)
273 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
274   Операция — std::cerr << "SEND: " << process_id(*this) << " -> " << dest << ", tag = " << tag << ", bytes = " << header.bytes << std::endl
```

<a id="sym-1661713"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 281 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>,void>::type boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T values[],std::size_t n)
```

AST · строки 281–286

```
284 Вызывает pg.array_send_impl(dest, pg.encode_tag(pg.my_block_number(), tag), values, n)
```

<a id="sym-1661714"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 290 · function

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,InputIterator first,InputIterator last)
```

AST · строки 290–297

```
293 Операция — typedef typename std::iterator_traits<InputIterator>::value_type value_type;
294 Объявляет — std::vector<value_type> values(first, last);
295 Если (values.empty())
295   Вызывает send(pg, dest, tag, static_cast<value_type*>(0), 0)
296 Иначе
296   Вызывает send(pg, dest, tag, &values[0], values.size())
```

<a id="sym-1661715"></a>

## boost::graph::distributed::mpi_process_group::receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 301 · function

```
bool boost::graph::distributed::mpi_process_group::receive_impl(int source,int tag,T & value,mpl::true_) const
```

AST · строки 301–351

```
304 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
305   Операция — std::cerr << "RECV: " << process_id(*this) << " <- " << source << ", tag = " << tag << std::endl
309 Объявляет — impl::incoming_messages& incoming = impl_->incoming[source];
312 Объявляет — std::vector<impl::message_header>::iterator header = incoming.next_header[my_block_number()];
314 Цикл с условием — while (header != incoming.headers.end() && header->tag != tag)
314   Операция — ++header
317 Если (header == incoming.headers.end())
317   Возвращает false
320 Если (header->bytes > 0)
321   Объявляет — boost::mpi::packed_iarchive ia(impl_->comm, incoming.buffer, archive::no_header, header->offset);
323   Операция — ia >> value
327 Записывает в header->tag значение -1
330 Цикл с условием — while (incoming.next_header[my_block_number()] != incoming.headers.end() && incoming.next_header[my_block_number()]->tag == -1)
332   Операция — ++incoming.next_header[my_block_number()]
334 Если (incoming.next_header[my_block_number()] == incoming.headers.end())
335   Объявляет — bool finished = true;
336   Цикл — for (std::size_t i = 0; i < incoming.next_header.size() && finished; ++i)
337     Если (incoming.next_header[i] != incoming.headers.end())
337       Записывает в finished значение false
340   Если (finished)
341     Объявляет — std::vector<impl::message_header> no_headers;
342     Вызывает incoming.headers.swap(no_headers)
343     Объявляет — buffer_type empty_buffer;
344     Вызывает incoming.buffer.swap(empty_buffer)
345     Цикл — for (std::size_t i = 0; i < incoming.next_header.size(); ++i)
346       Записывает в incoming.next_header[i] значение incoming.headers.end()
350 Возвращает true
```

<a id="sym-1661716"></a>

## boost::graph::distributed::mpi_process_group::receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 355 · function

```
bool boost::graph::distributed::mpi_process_group::receive_impl(int source,int tag,T & value,mpl::false_) const
```

AST · строки 355–398

```
358 Объявляет — impl::incoming_messages& incoming = impl_->incoming[source];
361 Объявляет — std::vector<impl::message_header>::iterator header = incoming.next_header[my_block_number()];
363 Цикл с условием — while (header != incoming.headers.end() && header->tag != tag)
363   Операция — ++header
366 Если (header == incoming.headers.end())
366   Возвращает false
369 Объявляет — boost::mpi::packed_iarchive in(impl_->comm, incoming.buffer, archive::no_header, header->offset);
371 Операция — in >> value
374 Записывает в header->tag значение -1
377 Цикл с условием — while (incoming.next_header[my_block_number()] != incoming.headers.end() && incoming.next_header[my_block_number()]->tag == -1)
379   Операция — ++incoming.next_header[my_block_number()]
381 Если (incoming.next_header[my_block_number()] == incoming.headers.end())
382   Объявляет — bool finished = true;
383   Цикл — for (std::size_t i = 0; i < incoming.next_header.size() && finished; ++i)
384     Если (incoming.next_header[i] != incoming.headers.end())
384       Записывает в finished значение false
387   Если (finished)
388     Объявляет — std::vector<impl::message_header> no_headers;
389     Вызывает incoming.headers.swap(no_headers)
390     Объявляет — buffer_type empty_buffer;
391     Вызывает incoming.buffer.swap(empty_buffer)
392     Цикл — for (std::size_t i = 0; i < incoming.next_header.size(); ++i)
393       Записывает в incoming.next_header[i] значение incoming.headers.end()
397 Возвращает true
```

<a id="sym-1661717"></a>

## boost::graph::distributed::mpi_process_group::array_receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 403 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>,bool>::type boost::graph::distributed::mpi_process_group::array_receive_impl(int source,int tag,T * values,std::size_t & n) const
```

AST · строки 403–453

```
405 Объявляет — impl::incoming_messages& incoming = impl_->incoming[source];
408 Объявляет — std::vector<impl::message_header>::iterator header = incoming.next_header[my_block_number()];
410 Цикл с условием — while (header != incoming.headers.end() && header->tag != tag)
410   Операция — ++header
413 Если (header == incoming.headers.end())
413   Возвращает false
416 Объявляет — boost::mpi::packed_iarchive in(impl_->comm, incoming.buffer, archive::no_header, header->offset);
418 Объявляет — std::size_t num_sent;
419 Операция — in >> num_sent
420 Если (num_sent > n)
421   Операция — std::cerr << "ERROR: Have " << num_sent << " items but only space for " << n << " items\n"
424 Цикл — for (std::size_t i = 0; i < num_sent; ++i)
425   Операция — in >> values[i]
426 Записывает в n значение num_sent
429 Записывает в header->tag значение -1
432 Цикл с условием — while (incoming.next_header[my_block_number()] != incoming.headers.end() && incoming.next_header[my_block_number()]->tag == -1)
434   Операция — ++incoming.next_header[my_block_number()]
436 Если (incoming.next_header[my_block_number()] == incoming.headers.end())
437   Объявляет — bool finished = true;
438   Цикл — for (std::size_t i = 0; i < incoming.next_header.size() && finished; ++i)
439     Если (incoming.next_header[i] != incoming.headers.end())
439       Записывает в finished значение false
442   Если (finished)
443     Объявляет — std::vector<impl::message_header> no_headers;
444     Вызывает incoming.headers.swap(no_headers)
445     Объявляет — buffer_type empty_buffer;
446     Вызывает incoming.buffer.swap(empty_buffer)
447     Цикл — for (std::size_t i = 0; i < incoming.next_header.size(); ++i)
448       Записывает в incoming.next_header[i] значение incoming.headers.end()
452 Возвращает true
```

<a id="sym-1661718"></a>

## boost::graph::distributed::mpi_process_group::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 457 · function

```
void boost::graph::distributed::mpi_process_group::trigger(int tag,const Handler & handler)
```

AST · строки 457–462

```
459 Вызывает BOOST_ASSERT(block_num)
460 Вызывает install_trigger(tag,my_block_number(),shared_ptr<trigger_base>( new trigger_launcher<Type, Handler>(*this, tag, handler)))
```

<a id="sym-1661719"></a>

## boost::graph::distributed::mpi_process_group::trigger_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 465 · function

```
void boost::graph::distributed::mpi_process_group::trigger_with_reply(int tag,const Handler & handler)
```

AST · строки 465–470

```
467 Вызывает BOOST_ASSERT(block_num)
468 Вызывает install_trigger(tag,my_block_number(),shared_ptr<trigger_base>( new reply_trigger_launcher<Type, Handler>(*this, tag, handler)))
```

<a id="sym-1661720"></a>

## boost::graph::distributed::mpi_process_group::global_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 473 · function

```
void boost::graph::distributed::mpi_process_group::global_trigger(int tag,const Handler & handler,std::size_t sz)
```

AST · строки 473–483

```
476 Если (sz==0)
477   Вызывает install_trigger(tag,0,shared_ptr<trigger_base>( new global_trigger_launcher<Type, Handler>(*this, tag, handler)))
479 Иначе
480   Вызывает install_trigger(tag,0,shared_ptr<trigger_base>( new global_irecv_trigger_launcher<Type, Handler>(*this, tag, handler,sz)))
```

<a id="sym-1661721"></a>

## boost::graph::distributed::detail::do_oob_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 488 · function

```
void boost::graph::distributed::detail::do_oob_receive(mpi_process_group const & self,int source,int tag,Type & data,mpl::true_)
```

AST · строки 488–496

```
491 Объявляет — using boost::mpi::get_mpi_datatype;
494 Вызывает MPI_Recv(&data, 1, get_mpi_datatype<Type>(data), source, tag, self.impl_->comm, MPI_STATUS_IGNORE)
```

<a id="sym-1661722"></a>

## boost::graph::distributed::detail::do_oob_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 499 · function

```
void boost::graph::distributed::detail::do_oob_receive(mpi_process_group const & self,int source,int tag,Type & data,mpl::false_)
```

AST · строки 499–523

```
504 Объявляет — boost::mpi::status status;
505 Записывает в status значение self.impl_->comm.probe(source, tag)
507 Ветка препроцессора — #if BOOST_VERSION >= 103600
508   Объявляет — int size = status.count<boost::mpi::packed>().get();
509   Ветка препроцессора — #else
510     Объявляет — int size;
511     Объявляет — MPI_Status& mpi_status = status;
512     Вызывает MPI_Get_count(&mpi_status, MPI_PACKED, &size)
516 Объявляет — boost::mpi::packed_iarchive in(self.impl_->comm);
517 Вызывает in.resize(size)
518 Вызывает MPI_Recv(in.address(), size, MPI_PACKED, source, tag, self.impl_->comm, MPI_STATUS_IGNORE)
522 Операция — in >> data
```

<a id="sym-1661723"></a>

## boost::graph::distributed::detail::do_oob_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 526 · function

```
void boost::graph::distributed::detail::do_oob_receive(mpi_process_group const & self,int source,int tag,Type & data)
```

AST · строки 526–530

```
528 Вызывает do_oob_receive(self, source, tag, data, boost::mpi::is_mpi_datatype<Type>())
```

<a id="sym-1661724"></a>

## boost::graph::distributed::mpi_process_group::trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 539 · function

```
void boost::graph::distributed::mpi_process_group::trigger_launcher::receive(mpi_process_group const &,int source,int tag,trigger_receive_context context,int block) const
```

AST · строки 539–562

```
542 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
543   Операция — std::cerr << (out_of_band? "OOB trigger" : "Trigger") << " receive from source " << source << " and tag " << tag << " in block " << (block == -1 ? self.my_block_number() : block) << std::endl
548 Объявляет — Type data;
550 Если (context == trc_out_of_band)
552   Объявляет — int realtag = self.encode_tag( block == -1 ? self.my_block_number() : block, tag);
554   Вызывает detail::do_oob_receive(self,source,realtag,data)
556 Иначе
558   Вызывает boost::graph::distributed::receive(self, source, tag, data)
561 Вызывает handler(source, tag, data, context)
```

<a id="sym-1661725"></a>

## boost::graph::distributed::mpi_process_group::reply_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 567 · function

```
void boost::graph::distributed::mpi_process_group::reply_trigger_launcher::receive(mpi_process_group const &,int source,int tag,trigger_receive_context context,int block) const
```

AST · строки 567–588

```
570 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
571   Операция — std::cerr << (out_of_band? "OOB reply trigger" : "Reply trigger") << " receive from source " << source << " and tag " << tag << " in block " << (block == -1 ? self.my_block_number() : block) << std::endl
575 Вызывает BOOST_ASSERT(context == trc_out_of_band)
577 Объявляет — boost::parallel::detail::untracked_pair<int, Type> data;
580 Объявляет — int realtag = self.encode_tag(block == -1 ? self.my_block_number() : block, tag);
582 Вызывает detail::do_oob_receive(self, source, realtag, data)
586 Вызывает send_oob(self, source, data.first, handler(source, tag, data.second, context), -2)
```

<a id="sym-1661726"></a>

## boost::graph::distributed::mpi_process_group::global_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 593 · function

```
void boost::graph::distributed::mpi_process_group::global_trigger_launcher::receive(mpi_process_group const & self,int source,int tag,trigger_receive_context context,int block) const
```

AST · строки 593–616

```
596 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
597   Операция — std::cerr << (out_of_band? "OOB trigger" : "Trigger") << " receive from source " << source << " and tag " << tag << " in block " << (block == -1 ? self.my_block_number() : block) << std::endl
602 Объявляет — Type data;
604 Если (context == trc_out_of_band)
606   Объявляет — int realtag = self.encode_tag( block == -1 ? self.my_block_number() : block, tag);
608   Вызывает detail::do_oob_receive(self,source,realtag,data)
610 Иначе
612   Вызывает boost::graph::distributed::receive(self, source, tag, data)
615 Вызывает handler(self, source, tag, data, context)
```

<a id="sym-1661727"></a>

## boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 622 · function

```
void boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::receive(mpi_process_group const & self,int source,int tag,trigger_receive_context context,int block) const
```

AST · строки 622–645

```
625 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
626   Операция — std::cerr << (out_of_band? "OOB trigger" : "Trigger") << " receive from source " << source << " and tag " << tag << " in block " << (block == -1 ? self.my_block_number() : block) << std::endl
631 Объявляет — Type data;
633 Если (context == trc_out_of_band)
634   Завершает вызов без значения
636 Вызывает BOOST_ASSERT (context == trc_irecv_out_of_band)
639 Объявляет — boost::mpi::packed_iarchive ia(self.impl_->comm,self.impl_->buffers[tag]);
640 Операция — ia >> data
642 Вызывает prepare_receive(self,tag,true)
644 Вызывает handler(self, source, tag, data, context)
```

<a id="sym-1661728"></a>

## boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::prepare_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 651 · function

```
void boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::prepare_receive(mpi_process_group const & self,int tag,bool force) const
```

AST · строки 651–670

```
653 Ветка препроцессора — #ifdef PBGL_PROCESS_GROUP_DEBUG
654   Операция — std::cerr << ("Posting Irecv for trigger") << " receive with tag " << tag << std::endl
657 Если (self.impl_->buffers.find(tag) == self.impl_->buffers.end())
658   Вызывает self.impl_->buffers[tag].resize(buffer_size)
659   Записывает в force значение true
661 Вызывает BOOST_ASSERT(static_cast<int>(self.impl_->buffers[tag].size()) >= buffer_size)
664 Если (force)
665   Вызывает self.impl_->requests.push_back(MPI_Request())
666   Объявляет — MPI_Request* request = &self.impl_->requests.back();
667   Вызывает MPI_Irecv(&self.impl_->buffers[tag].front(),buffer_size, MPI_PACKED,MPI_ANY_SOURCE,tag,self.impl_->comm,request)
```

<a id="sym-1661729"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 675 · function

```
mpi_process_group::process_id_type boost::graph::distributed::receive(const mpi_process_group & pg,int tag,T & value)
```

AST · строки 675–683

```
677 Цикл — for (std::size_t source = 0; source < pg.impl_->incoming.size(); ++source)
678   Если (pg.receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), value, boost::mpi::is_mpi_datatype<T>()))
680     Возвращает source
682 Вызывает BOOST_ASSERT (false)
```

<a id="sym-1661730"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 689 · function

```
enable_if<boost::mpi::is_mpi_datatype<T>,std::pair<mpi_process_group::process_id_type,std::size_t>>::type boost::graph::distributed::receive(const mpi_process_group & pg,int tag,T values[],std::size_t n)
```

AST · строки 689–700

```
691 Цикл — for (std::size_t source = 0; source < pg.impl_->incoming.size(); ++source)
692   Объявляет — bool result = pg.receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), boost::serialization::make_array(values,n), boost::mpl::true_());
696   Если (result)
697     Возвращает std::make_pair(source, n)
699 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661731"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 706 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>,std::pair<mpi_process_group::process_id_type,std::size_t>>::type boost::graph::distributed::receive(const mpi_process_group & pg,int tag,T values[],std::size_t n)
```

AST · строки 706–714

```
708 Цикл — for (std::size_t source = 0; source < pg.impl_->incoming.size(); ++source)
709   Если (pg.array_receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), values, n))
711     Возвращает std::make_pair(source, n)
713 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661732"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 718 · function

```
mpi_process_group::process_id_type boost::graph::distributed::receive(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value)
```

AST · строки 718–732

```
721 Если (pg.receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), value, boost::mpi::is_mpi_datatype<T>()))
723   Возвращает source
724 Иначе
725   Вызывает fprintf(stderr, "Process %d failed to receive a message from process %d with tag %d in block %d.\n", process_id(pg), source, tag, pg.my_block_number())
729   Вызывает BOOST_ASSERT(false)
730   Вызывает abort()
```

<a id="sym-1661733"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 738 · function

```
enable_if<boost::mpi::is_mpi_datatype<T>,std::pair<mpi_process_group::process_id_type,std::size_t>>::type boost::graph::distributed::receive(const mpi_process_group & pg,int source,int tag,T values[],std::size_t n)
```

AST · строки 738–753

```
741 Если (pg.receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), boost::serialization::make_array(values,n), boost::mpl::true_()))
744   Возвращает std::make_pair(source,n)
745 Иначе
746   Вызывает fprintf(stderr, "Process %d failed to receive a message from process %d with tag %d in block %d.\n", process_id(pg), source, tag, pg.my_block_number())
750   Вызывает BOOST_ASSERT(false)
751   Вызывает abort()
```

<a id="sym-1661734"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 759 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>,std::pair<mpi_process_group::process_id_type,std::size_t>>::type boost::graph::distributed::receive(const mpi_process_group & pg,int source,int tag,T values[],std::size_t n)
```

AST · строки 759–766

```
762 Вызывает pg.array_receive_impl(source, pg.encode_tag(pg.my_block_number(), tag), values, n)
765 Возвращает std::make_pair(source, n)
```

<a id="sym-1661735"></a>

## boost::graph::distributed::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 770 · function

```
T * boost::graph::distributed::all_reduce(const mpi_process_group & pg,T * first,T * last,T * out,BinaryOperation bin_op)
```

AST · строки 770–790

```
773 Вызывает synchronize(pg)
775 Объявляет — bool inplace = first == out;
777 Если (inplace)
777   Записывает в out значение new T [last-first]
779 Вызывает boost::mpi::all_reduce(boost::mpi::communicator(communicator(pg), boost::mpi::comm_attach), first, last-first, out, bin_op)
783 Если (inplace)
784   Вызывает std::copy(out, out + (last-first), first)
785   Операция — delete [] out
786   Возвращает last
789 Возвращает out
```

<a id="sym-1661736"></a>

## boost::graph::distributed::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 794 · function

```
void boost::graph::distributed::broadcast(const mpi_process_group & pg,T & val,mpi_process_group::process_id_type root)
```

AST · строки 794–800

```
798 Объявляет — boost::mpi::communicator comm(communicator(pg),boost::mpi::comm_attach);
799 Вызывает boost::mpi::broadcast(comm,val,root)
```

<a id="sym-1661737"></a>

## boost::graph::distributed::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 805 · function

```
T * boost::graph::distributed::scan(const mpi_process_group & pg,T * first,T * last,T * out,BinaryOperation bin_op)
```

AST · строки 805–823

```
808 Вызывает synchronize(pg)
810 Объявляет — bool inplace = first == out;
812 Если (inplace)
812   Записывает в out значение new T [last-first]
814 Вызывает boost::mpi::scan(communicator(pg), first, last-first, out, bin_op)
816 Если (inplace)
817   Вызывает std::copy(out, out + (last-first), first)
818   Операция — delete [] out
819   Возвращает last
822 Возвращает out
```

<a id="sym-1661738"></a>

## boost::graph::distributed::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 828 · function

```
void boost::graph::distributed::all_gather(const mpi_process_group & pg,InputIterator first,InputIterator last,std::vector<T> & out)
```

AST · строки 828–875

```
831 Вызывает synchronize(pg)
834 Объявляет — std::vector<T> local_values(first, last);
837 Объявляет — int size = local_values.size();
838 Объявляет — std::vector<int> sizes(num_processes(pg));
839 Объявляет — int result = MPI_Allgather(&size, 1, MPI_INT, &sizes[0], 1, MPI_INT, communicator(pg));
842 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
843 Операция — (void)result
852 Цикл — for( std::size_t i = 0, n = sizes.size(); i < n; ++i )
854   Обновляет sizes[ i ] операцией *= с sizeof( T )
858 Объявляет — std::vector<int> displacements;
859 Вызывает displacements.reserve(sizes.size() + 1)
860 Вызывает displacements.push_back(0)
861 Вызывает std::partial_sum(sizes.begin(), sizes.end(), std::back_inserter(displacements))
865 Вызывает out.resize(displacements.back() / sizeof(T))
866 Если (!out.empty())
867   Записывает в result значение MPI_Allgatherv(local_values.empty()? (void*)&local_values /* local results */: (void*)&local_values[0], local_values.size() * sizeof(T), MPI_BYTE, &out[0], &sizes[0], &displacements[0], MPI_BYTE, communicator(pg))
874 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
```

<a id="sym-1661739"></a>

## boost::graph::distributed::process_subgroup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 879 · function

```
mpi_process_group boost::graph::distributed::process_subgroup(const mpi_process_group & pg,InputIterator first,InputIterator last)
```

AST · строки 879–917

```
888 Объявляет — std::vector<int> ranks(first, last);
890 Объявляет — MPI_Group current_group;
891 Объявляет — int result = MPI_Comm_group(communicator(pg), &current_group);
892 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
893 Операция — (void)result
895 Объявляет — MPI_Group new_group;
896 Записывает в result значение MPI_Group_incl(current_group, ranks.size(), &ranks[0], &new_group)
897 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
899 Объявляет — MPI_Comm new_comm;
900 Записывает в result значение MPI_Comm_create(communicator(pg), new_group, &new_comm)
901 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
903 Записывает в result значение MPI_Group_free(&new_group)
904 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
905 Записывает в result значение MPI_Group_free(&current_group)
906 Вызывает BOOST_ASSERT(result == MPI_SUCCESS)
908 Если (new_comm != MPI_COMM_NULL)
909   Объявляет — mpi_process_group result_pg(boost::mpi::communicator(new_comm,boost::mpi::comm_attach));
910   Записывает в result значение MPI_Comm_free(&new_comm)
911   Вызывает BOOST_ASSERT(result == 0)
912   Возвращает result_pg
913 Иначе
914   Возвращает mpi_process_group(mpi_process_group::create_empty())
```

<a id="sym-1661740"></a>

## boost::graph::distributed::mpi_process_group::get_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 921 · function

```
Receiver * boost::graph::distributed::mpi_process_group::get_receiver()
```

AST · строки 921–925

```
923 Возвращает impl_->blocks[my_block_number()]->on_receive .template target<Receiver>()
```

<a id="sym-1661741"></a>

## boost::graph::distributed::receive_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 929 · function

```
enable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::receive_oob(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value,int block)
```

AST · строки 929–950

```
932 Объявляет — using boost::mpi::get_mpi_datatype;
936 Объявляет — std::pair<boost::mpi::communicator, int> actual = pg.actual_communicator_and_tag(tag, block);
940 Объявляет — MPI_Request request;
941 Вызывает MPI_Irecv(&value, 1, get_mpi_datatype<T>(value), source, actual.second, actual.first, &request)
944 Объявляет — int done = 0;
945 Тело цикла — do
946   Вызывает MPI_Test(&request, &done, MPI_STATUS_IGNORE)
947   Если (!done)
948     Вызывает pg.poll(/*wait=*/false, block)
945 Условие продолжения — (!done)
```

<a id="sym-1661742"></a>

## boost::graph::distributed::receive_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 954 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::receive_oob(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value,int block)
```

AST · строки 954–989

```
959 Объявляет — std::pair<boost::mpi::communicator, int> actual = pg.actual_communicator_and_tag(tag, block);
962 Объявляет — boost::optional<boost::mpi::status> status;
963 Тело цикла — do
964   Записывает в status значение actual.first.iprobe(source, actual.second)
965   Если (!status)
966     Вызывает pg.poll()
963 Условие продолжения — (!status)
972 Объявляет — boost::mpi::packed_iarchive in(actual.first);
974 Ветка препроцессора — #if BOOST_VERSION >= 103600
975   Вызывает in.resize(status->count<boost::mpi::packed>().get())
976   Ветка препроцессора — #else
977     Объявляет — int size;
978     Объявляет — MPI_Status mpi_status = *status;
979     Вызывает MPI_Get_count(&mpi_status, MPI_PACKED, &size)
980     Вызывает in.resize(size)
984 Вызывает MPI_Recv(in.address(), in.size(), MPI_PACKED, status->source(), status->tag(), actual.first, MPI_STATUS_IGNORE)
988 Операция — in >> value
```

<a id="sym-1661743"></a>

## boost::graph::distributed::send_oob_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 994 · function

```
enable_if<boost::mpi::is_mpi_datatype<ReplyT>>::type boost::graph::distributed::send_oob_with_reply(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const SendT & send_value,ReplyT & reply_value,int block)
```

AST · строки 994–1003

```
999 Объявляет — detail::tag_allocator::token reply_tag = pg.impl_->allocated_tags.get_tag();
1000 Вызывает send_oob(pg, dest, tag, boost::parallel::detail::make_untracked_pair( (int)reply_tag, send_value), block)
1002 Вызывает receive_oob(pg, dest, reply_tag, reply_value)
```

<a id="sym-1661744"></a>

## boost::graph::distributed::send_oob_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/mpi_process_group.ipp, строка 1007 · function

```
disable_if<boost::mpi::is_mpi_datatype<ReplyT>>::type boost::graph::distributed::send_oob_with_reply(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const SendT & send_value,ReplyT & reply_value,int block)
```

AST · строки 1007–1017

```
1012 Объявляет — detail::tag_allocator::token reply_tag = pg.impl_->allocated_tags.get_tag();
1013 Вызывает send_oob(pg, dest, tag, boost::parallel::detail::make_untracked_pair((int)reply_tag, send_value), block)
1016 Вызывает receive_oob(pg, dest, reply_tag, reply_value)
```

<a id="sym-1661745"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 25 · function

```
boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const Buffer & buffer,bool polling)
```

AST · строки 25–37

```
27 Инициализирует — : process_group(process_group, attach_distributed_object()), owner(owner), buffer(buffer), polling(polling)
32 Если (!polling)
33   Вызывает outgoing_buffers.reset( new outgoing_buffers_t(num_processes(process_group)))
36 Вызывает setup_triggers()
```

<a id="sym-1661746"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 41 · function

```
boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const Buffer & buffer,const UnaryPredicate & pred,bool polling)
```

AST · строки 41–55

```
44 Инициализирует — : process_group(process_group, attach_distributed_object()), owner(owner), buffer(buffer), pred(pred), polling(polling)
50 Если (!polling)
51   Вызывает outgoing_buffers.reset( new outgoing_buffers_t(num_processes(process_group)))
54 Вызывает setup_triggers()
```

<a id="sym-1661747"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 59 · function

```
boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::distributed_queue(const ProcessGroup & process_group,const OwnerMap & owner,const UnaryPredicate & pred,bool polling)
```

AST · строки 59–71

```
61 Инициализирует — : process_group(process_group, attach_distributed_object()), owner(owner), pred(pred), polling(polling)
66 Если (!polling)
67   Вызывает outgoing_buffers.reset( new outgoing_buffers_t(num_processes(process_group)))
70 Вызывает setup_triggers()
```

<a id="sym-1661748"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 75 · function

```
void boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::push(const value_type & x)
```

AST · строки 75–84

```
77 Объявляет — typename ProcessGroup::process_id_type dest = get(owner, x);
78 Если (outgoing_buffers)
79   Вызывает outgoing_buffers->at(dest).push_back(x)
80 Иначе
80   Если (dest == process_id(process_group))
81     Вызывает buffer.push(x)
82   Иначе
83     Вызывает send(process_group, get(owner, x), msg_push, x)
```

<a id="sym-1661749"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 88 · function

```
bool boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::empty() const
```

AST · строки 88–97

```
94 Цикл с условием — while (buffer.empty() && !do_synchronize())
94   Операция — ;
96 Возвращает buffer.empty()
```

<a id="sym-1661750"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 101 · function

```
BOOST_DISTRIBUTED_QUEUE_TYPE::size_type boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::size() const
```

AST · строки 101–105

```
103 Вызывает empty()
104 Возвращает buffer.size()
```

<a id="sym-1661751"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 108 · function

```
void boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::setup_triggers()
```

AST · строки 108–116

```
110 Объявляет — using boost::graph::parallel::simple_trigger;
112 Вызывает simple_trigger(process_group, msg_push, this, &distributed_queue::handle_push)
114 Вызывает simple_trigger(process_group, msg_multipush, this, &distributed_queue::handle_multipush)
```

<a id="sym-1661752"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::handle_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 121 · function

```
void boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::handle_push(int,int,const value_type & value,trigger_receive_context)
```

AST · строки 121–125

```
124 Если (pred(value))
124   Вызывает buffer.push(value)
```

<a id="sym-1661753"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::handle_multipush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 130 · function

```
void boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::handle_multipush(int,int,const std::vector<value_type> & values,trigger_receive_context)
```

AST · строки 130–136

```
134 Цикл — for (std::size_t i = 0; i < values.size(); ++i)
135   Если (pred(values[i]))
135     Вызывает buffer.push(values[i])
```

<a id="sym-1661754"></a>

## boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/queue.ipp, строка 140 · function

```
bool boost::graph::distributed::BOOST_DISTRIBUTED_QUEUE_TYPE::do_synchronize() const
```

AST · строки 140–175

```
142 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
143   Операция — ++num_synchronizations
146 Объявляет — using boost::parallel::all_reduce;
147 Объявляет — using std::swap;
149 Операция — typedef typename ProcessGroup::process_id_type process_id_type;
151 Если (outgoing_buffers)
153   Объявляет — process_id_type id = process_id(process_group);
154   Объявляет — process_id_type np = num_processes(process_group);
155   Цикл — for (process_id_type dest = 0; dest < np; ++dest)
156     Объявляет — outgoing_buffer_t& outgoing = outgoing_buffers->at(dest);
157     Объявляет — std::size_t size = outgoing.size();
158     Если (size != 0)
159       Если (dest != id)
160         Вызывает send(process_group, dest, msg_multipush, outgoing)
161       Иначе
162         Цикл — for (std::size_t i = 0; i < size; ++i)
163           Вызывает buffer.push(outgoing[i])
165       Вызывает outgoing.clear()
169 Вызывает synchronize(process_group)
171 Объявляет — unsigned local_size = buffer.size();
172 Объявляет — unsigned global_size = all_reduce(process_group, local_size, std::plus<unsigned>());
174 Возвращает global_size == 0
```

<a id="sym-1661755"></a>

## boost::graph::detail::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 26 · function

```
void boost::graph::detail::do_synchronize(ProcessGroup & pg)
```

AST · строки 26–30

```
28 Объявляет — using boost::parallel::synchronize;
29 Вызывает synchronize(pg)
```

<a id="sym-1661756"></a>

## boost::graph::detail::remote_set_semantics::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 38 · prototype

```
boost::graph::detail::remote_set_semantics::BOOST_STATIC_CONSTANT(bool,queued=(is_convertible<typename ProcessGroup::communication_category,boost::parallel::bsp_process_group_tag>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661757"></a>

## boost::graph::detail::remote_update_set::handle_messages::handle_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 94 · function

```
boost::graph::detail::remote_update_set::handle_messages::handle_messages(remote_update_set * self,const ProcessGroup & pg)
```

AST · строки 94–95

```
95 Инициализирует — : self(self), update_sizes(num_processes(pg), 0)
95 Пустое тело функции.
```

<a id="sym-1661758"></a>

## boost::graph::detail::remote_update_set::handle_messages::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 97 · function

```
void boost::graph::detail::remote_update_set::handle_messages::operator ()(process_id_type source,int tag)
```

AST · строки 97–129

```
99 Выбор ветви — switch(tag)
100   Ветка msg_num_updates
103     Объявляет — updates_size_type num_updates;
104     Вызывает receive(self->process_group, source, tag, num_updates)
106     Записывает в update_sizes[source] значение num_updates
108     Выходит из ближайшего цикла или switch — break;
110   Ветка msg_updates
112     Объявляет — updates_size_type num_updates = update_sizes[source];
113     Вызывает BOOST_ASSERT(num_updates)
116     Объявляет — std::vector<updates_pair_type> updates(num_updates);
117     Вызывает receive(self->process_group, source, msg_updates, &updates[0], num_updates)
121     Объявляет — Derived* derived = static_cast<Derived*>(self);
122     Цикл — for (updates_size_type u = 0; u < num_updates; ++u)
123       Вызывает derived->receive_update(source, updates[u].first, updates[u].second)
125     Записывает в update_sizes[source] значение 0
127     Выходит из ближайшего цикла или switch — break;
128 Операция — ;
```

<a id="sym-1661759"></a>

## boost::graph::detail::remote_update_set::remote_update_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 138 · function

```
boost::graph::detail::remote_update_set::remote_update_set(const ProcessGroup & pg,const OwnerMap & owner)
```

AST · строки 138–141

```
139 Инициализирует — : process_group(pg, handle_messages(this, pg)), updates(num_processes(pg)), owner(owner)
140 Пустое тело функции.
```

<a id="sym-1661760"></a>

## boost::graph::detail::remote_update_set::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 144 · function

```
void boost::graph::detail::remote_update_set::update(const Key & key,const Value & value)
```

AST · строки 144–153

```
146 Если (get(owner, key) == process_id(process_group))
147   Объявляет — Derived* derived = static_cast<Derived*>(this);
148   Вызывает derived->receive_update(get(owner, key), key, value)
150 Иначе
151   Вызывает updates[get(owner, key)].push_back(std::make_pair(key, value))
```

<a id="sym-1661761"></a>

## boost::graph::detail::remote_update_set::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 155 · function

```
void boost::graph::detail::remote_update_set::collect()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1661762"></a>

## boost::graph::detail::remote_update_set::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 157 · function

```
void boost::graph::detail::remote_update_set::synchronize()
```

AST · строки 157–171

```
160 Объявляет — process_id_type num_processes = updates.size();
161 Цикл — for (process_id_type p = 0; p < num_processes; ++p)
162   Если (!updates[p].empty())
163     Вызывает send(process_group, p, msg_num_updates, updates[p].size())
164     Вызывает send(process_group, p, msg_updates, &updates[p].front(), updates[p].size())
166     Вызывает updates[p].clear()
170 Вызывает do_synchronize(process_group)
```

<a id="sym-1661763"></a>

## boost::graph::detail::remote_update_set::handle_messages::handle_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 203 · function

```
boost::graph::detail::remote_update_set::handle_messages::handle_messages(remote_update_set * self,const ProcessGroup & pg)
```

AST · строки 203–205

```
204 Инициализирует — : self(self)
205 Вызывает update_sizes.resize(num_processes(pg), 0)
```

<a id="sym-1661764"></a>

## boost::graph::detail::remote_update_set::handle_messages::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 207 · function

```
void boost::graph::detail::remote_update_set::handle_messages::operator ()(process_id_type source,int tag)
```

AST · строки 207–217

```
210 Вызывает BOOST_ASSERT(tag == msg_update)
211 Объявляет — update_pair_type update;
212 Вызывает receive(self->process_group, source, tag, update)
215 Объявляет — Derived* derived = static_cast<Derived*>(self);
216 Вызывает derived->receive_update(source, update.first, update.second)
```

<a id="sym-1661765"></a>

## boost::graph::detail::remote_update_set::remote_update_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 226 · function

```
boost::graph::detail::remote_update_set::remote_update_set(const ProcessGroup & pg,const OwnerMap & owner)
```

AST · строки 226–227

```
227 Инициализирует — : process_group(pg, handle_messages(this, pg)), owner(owner)
227 Пустое тело функции.
```

<a id="sym-1661766"></a>

## boost::graph::detail::remote_update_set::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 229 · function

```
void boost::graph::detail::remote_update_set::update(const Key & key,const Value & value)
```

AST · строки 229–238

```
231 Если (get(owner, key) == process_id(process_group))
232   Объявляет — Derived* derived = static_cast<Derived*>(this);
233   Вызывает derived->receive_update(get(owner, key), key, value)
235 Иначе
236   Вызывает send(process_group, get(owner, key), msg_update, update_pair_type(key, value))
```

<a id="sym-1661767"></a>

## boost::graph::detail::remote_update_set::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 240 · function

```
void boost::graph::detail::remote_update_set::collect()
```

AST · строки 240–246

```
242 Операция — typedef std::pair<process_id_type, int> probe_type;
243 Объявляет — handle_messages handler(this, process_group);
244 Цикл с условием — while (optional<probe_type> stp = probe(process_group))
245   Если (stp->second == msg_update)
245     Вызывает handler(stp->first, stp->second)
```

<a id="sym-1661768"></a>

## boost::graph::detail::remote_update_set::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/remote_update_set.hpp, строка 248 · function

```
void boost::graph::detail::remote_update_set::synchronize()
```

Передаёт управление do_synchronize с аргументами process_group. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает do_synchronize(process_group)
```

<a id="sym-1661769"></a>

## boost::graph::distributed::detail::tag_allocator::tag_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 38 · function

```
boost::graph::distributed::detail::tag_allocator::tag_allocator(int top_tag)
```

AST · строки 38–38

```
38 Инициализирует — : bottom(top_tag)
38 Пустое тело функции.
```

<a id="sym-1661770"></a>

## boost::graph::distributed::detail::tag_allocator::get_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 44 · prototype

```
token boost::graph::distributed::detail::tag_allocator::get_tag()
```

Комментарий исходника

```
Retrieve a new tag. The token itself holds onto the tag, which
will be released when the token is destroyed.
```

<a id="sym-1661771"></a>

## boost::graph::distributed::detail::tag_allocator::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 57 · prototype

```
boost::graph::distributed::detail::tag_allocator::token::token(const token & other)
```

Комментарий исходника

```
Transfer ownership of the tag from @p other.
```

<a id="sym-1661772"></a>

## boost::graph::distributed::detail::tag_allocator::token::~token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 60 · prototype

```
boost::graph::distributed::detail::tag_allocator::token::~token()
```

Комментарий исходника

```
De-allocate the tag, if this token still owns it.
```

<a id="sym-1661773"></a>

## boost::graph::distributed::detail::tag_allocator::token::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 63 · function

```
boost::graph::distributed::detail::tag_allocator::token::operator int() const
```

Границы Ctags · строки 63–63

```
63 Возвращает tag_
```

<a id="sym-1661774"></a>

## boost::graph::distributed::detail::tag_allocator::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 67 · function

```
boost::graph::distributed::detail::tag_allocator::token::token(tag_allocator * allocator,int tag)
```

AST · строки 67–68

```
68 Инициализирует — : allocator(allocator), tag_(tag)
68 Пустое тело функции.
```

<a id="sym-1661775"></a>

## boost::graph::distributed::detail::tag_allocator::token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/detail/tag_allocator.hpp, строка 71 · prototype

```
token & boost::graph::distributed::detail::tag_allocator::token::operator =(const token &)
```

Комментарий исходника

```
Undefined: tokens are not copy-assignable
```

<a id="sym-1661776"></a>

## boost::graph::detail::parallel_dijkstra_impl2::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 37 · function

```
void boost::graph::detail::parallel_dijkstra_impl2::run(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,typename property_traits<DistanceMap>::value_type lookahead,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

Передаёт управление eager_dijkstra_shortest_paths с аргументами g, s, predecessor, distance, lookahead, weight, index_map, color_map, compare, combine, inf, zero, vis. Сам вызов записан как отдельная инструкция.

AST · строки 37–48

```
45 Вызывает eager_dijkstra_shortest_paths(g, s, predecessor, distance, lookahead, weight, index_map, color_map, compare, combine, inf, zero, vis)
```

<a id="sym-1661777"></a>

## boost::graph::detail::parallel_dijkstra_impl2::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 60 · function

```
void boost::graph::detail::parallel_dijkstra_impl2::run(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,::boost::param_not_found,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

Передаёт управление crauser_et_al_shortest_paths с аргументами g, s, predecessor, distance, weight, index_map, color_map, compare, combine, inf, zero, vis. Сам вызов записан как отдельная инструкция.

AST · строки 60–71

```
68 Вызывает crauser_et_al_shortest_paths(g, s, predecessor, distance, weight, index_map, color_map, compare, combine, inf, zero, vis)
```

<a id="sym-1661778"></a>

## boost::graph::detail::parallel_dijkstra_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 83 · function

```
void boost::graph::detail::parallel_dijkstra_impl::run(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,Lookahead lookahead,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST · строки 83–94

```
91 Вызывает graph::detail::parallel_dijkstra_impl2<Lookahead> ::run(g, s, predecessor, distance, lookahead, weight, index_map, color_map, compare, combine, inf, zero, vis)
```

<a id="sym-1661779"></a>

## boost::graph::detail::parallel_dijkstra_impl::run_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 107 · function

```
void boost::graph::detail::parallel_dijkstra_impl::run_impl(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,Lookahead lookahead,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST с фрагментами · строки 107–121

```
114 Вызывает BGL_FORALL_VERTICES_T(u, g, DistributedGraph)
115 Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, DistributedGraph)
116 Вызывает local_put(color_map, target(e, g), white_color)
118 Вызывает graph::detail::parallel_dijkstra_impl2<Lookahead> ::run(g, s, predecessor, distance, lookahead, weight, index_map, color_map, compare, combine, inf, zero, vis)
```

<a id="sym-1661780"></a>

## boost::graph::detail::parallel_dijkstra_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 130 · function

```
void boost::graph::detail::parallel_dijkstra_impl::run(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,Lookahead lookahead,WeightMap weight,IndexMap index_map,::boost::param_not_found,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST · строки 130–147

```
138 Операция — typedef typename graph_traits<DistributedGraph>::vertices_size_type vertices_size_type;
141 Объявляет — vertices_size_type n = num_vertices(g);
142 Объявляет — std::vector<default_color_type> colors(n, white_color);
144 Вызывает run_impl(g, s, predecessor, distance, lookahead, weight, index_map, make_iterator_property_map(colors.begin(), index_map), compare, combine, inf, zero, vis)
```

<a id="sym-1661781"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/dijkstra_shortest_paths.hpp, строка 171 · function

```
void boost::dijkstra_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis,const bgl_named_params<T,Tag,Base> & params BOOST_GRAPH_ENABLE_IF_MODELS_PARM (DistributedGraph,distributed_graph_tag))
```

AST · строки 171–201

```
181 Операция — typedef typename graph_traits<DistributedGraph>::vertices_size_type vertices_size_type;
185 Объявляет — bool use_default_color_map = is_default_param(get_param(params, vertex_color));
187 Объявляет — vertices_size_type n = use_default_color_map? num_vertices(g) : 1;
188 Объявляет — std::vector<default_color_type> color(n, white_color);
189 Операция — typedef iterator_property_map<std::vector<default_color_type>::iterator, IndexMap> DefColorMap;
191 Объявляет — DefColorMap color_map(color.begin(), index_map);
193 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params<T, Tag, Base> >::type color_map_type;
195 Вызывает graph::detail::parallel_dijkstra_impl<color_map_type> ::run(g, s, predecessor, distance, get_param(params, lookahead_t()), weight, index_map, get_param(params, vertex_color), compare, combine, inf, zero, vis)
```

<a id="sym-1661782"></a>

## boost::graph::property_on_inedges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 23 · function

```
void boost::graph::property_on_inedges(Property p,const Graph & g)
```

AST с фрагментами · строки 23–29

```
25 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
26 Вызывает BGL_FORALL_INEDGES_T(u, e, g, Graph)
27 Вызывает request(p, e)
28 Вызывает synchronize(p)
```

<a id="sym-1661783"></a>

## boost::graph::property_on_outedges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 33 · function

```
void boost::graph::property_on_outedges(Property p,const Graph & g)
```

AST с фрагментами · строки 33–39

```
35 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
36 Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
37 Вызывает request(p, e)
38 Вызывает synchronize(p)
```

<a id="sym-1661784"></a>

## boost::graph::property_on_successors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 42 · function

```
void boost::graph::property_on_successors(Property p,const Graph & g)
```

AST с фрагментами · строки 42–48

```
44 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
45 Вызывает BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
46 Вызывает request(p, target(e, g))
47 Вызывает synchronize(p)
```

<a id="sym-1661785"></a>

## boost::graph::property_on_predecessors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 51 · function

```
void boost::graph::property_on_predecessors(Property p,const Graph & g)
```

AST с фрагментами · строки 51–57

```
53 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
54 Вызывает BGL_FORALL_INEDGES_T(u, e, g, Graph)
55 Вызывает request(p, source(e, g))
56 Вызывает synchronize(p)
```

<a id="sym-1661786"></a>

## boost::graph::property_on_adjacents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 61 · function

```
void boost::graph::property_on_adjacents(Property p,const Graph & g)
```

AST с фрагментами · строки 61–70

```
63 Вложенное определение — BGL_FORALL_VERTICES_T(u, g, Graph) {
69 Вызывает synchronize(p)
```

<a id="sym-1661787"></a>

## boost::graph::copy_vertex_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 73 · function

```
void boost::graph::copy_vertex_property(PropertyIn p_in,PropertyOut p_out,Graph & g)
```

AST с фрагментами · строки 73–77

```
75 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
76 Вызывает put(p_out, u, get(p_in, g))
```

<a id="sym-1661788"></a>

## boost::graph::copy_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 80 · function

```
void boost::graph::copy_edge_property(PropertyIn p_in,PropertyOut p_out,Graph & g)
```

AST с фрагментами · строки 80–84

```
82 Вызывает BGL_FORALL_EDGES_T(e, g, Graph)
83 Вызывает put(p_out, e, get(p_in, g))
```

<a id="sym-1661789"></a>

## boost::graph::distributed::global_index::global_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 99 · function

```
boost::graph::distributed::global_index::global_index(Graph const & g)
```

AST · строки 99–101

```
100 Инициализирует — : global_index_map(process_group(g), num_vertices(g), get(vertex_index, g), get(vertex_global, g))
101 Пустое тело функции.
```

<a id="sym-1661790"></a>

## boost::graph::distributed::global_index::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 103 · function

```
int boost::graph::distributed::global_index::operator () (typename graph_traits<Graph>::vertex_descriptor v)
```

Возвращает результат get с аргументами global_index_map, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–104

```
104 Возвращает get(global_index_map, v)
```

<a id="sym-1661791"></a>

## boost::graph::distributed::additive_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 113 · prototype

```
boost::graph::distributed::additive_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661792"></a>

## boost::graph::distributed::additive_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 116 · function

```
T boost::graph::distributed::additive_reducer::operator ()(const K &) const
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает T(0)
```

<a id="sym-1661793"></a>

## boost::graph::distributed::additive_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 119 · function

```
T boost::graph::distributed::additive_reducer::operator ()(const K &,const T & local,const T & remote) const
```

AST · строки 119–119

```
119 Возвращает local + remote
```

<a id="sym-1661794"></a>

## boost::graph::distributed::choose_min_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 124 · prototype

```
boost::graph::distributed::choose_min_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661795"></a>

## boost::graph::distributed::choose_min_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 127 · function

```
T boost::graph::distributed::choose_min_reducer::operator ()(const K &) const
```

AST · строки 127–127

```
127 Возвращает (std::numeric_limits<T>::max)()
```

<a id="sym-1661796"></a>

## boost::graph::distributed::choose_min_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 130 · function

```
T boost::graph::distributed::choose_min_reducer::operator ()(const K &,const T & x,const T & y) const
```

AST · строки 130–131

```
131 Возвращает x < y ? x : y
```

<a id="sym-1661797"></a>

## boost::graph::distributed::property_map_reader::property_map_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 138 · function

```
boost::graph::distributed::property_map_reader::property_map_reader(PropertyMap pm)
```

AST · строки 138–138

```
138 Инициализирует — : pm(pm)
138 Пустое тело функции.
```

<a id="sym-1661798"></a>

## boost::graph::distributed::property_map_reader::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/distributed_graph_utility.hpp, строка 142 · function

```
PropertyMap::value_type boost::graph::distributed::property_map_reader::operator () (const T & v)
```

Возвращает результат get с аргументами pm, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает get(pm, v)
```

<a id="sym-1661799"></a>

## boost::graph::distributed::eager_dijkstra_shortest_paths_stats_t::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 60 · function

```
void boost::graph::distributed::eager_dijkstra_shortest_paths_stats_t::print(OutputStream & out)
```

AST · строки 60–74

```
62 Объявляет — double avg_deletions = std::accumulate(deleted_vertices.begin(), deleted_vertices.end(), 0.0);
65 Обновляет avg_deletions операцией /= с deleted_vertices.size()
67 Операция — out << "Problem = \"Single-Source Shortest Paths\"\n" << "Algorithm = \"Eager Dijkstra\"\n" << "Function = eager_dijkstra_shortest_paths\n" << "(P) Lookahead = " << lookahead << "\n" << "Wall clock time = " << accounting::print_time(execution_time) << "\nSupersteps = " << deleted_vertices.size() << "\n" << "Avg. deletions per superstep = " << avg_deletions << "\n"
```

<a id="sym-1661800"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::parallel_dijkstra_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 90 · function

```
boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::parallel_dijkstra_bfs_visitor(UniformCostVisitor vis,Queue & Q,WeightMap w,PredecessorMap p,DistanceMap d,BinaryFunction combine,BinaryPredicate compare,distance_type zero)
```

AST · строки 90–95

```
94 Инициализирует — : m_vis(vis), m_Q(Q), m_weight(w), m_predecessor(p), m_distance(d), m_combine(combine), m_compare(compare), m_zero(zero)
95 Пустое тело функции.
```

<a id="sym-1661801"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 98 · function

```
void boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::initialize_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.initialize_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 98–99

```
99 Вызывает m_vis.initialize_vertex(u, g)
```

<a id="sym-1661802"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 101 · function

```
void boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::discover_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.discover_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает m_vis.discover_vertex(u, g)
```

<a id="sym-1661803"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 103 · function

```
void boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::examine_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.examine_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает m_vis.examine_vertex(u, g)
```

<a id="sym-1661804"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 109 · function

```
void boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::examine_edge(Edge e,Graph & g)
```

AST · строки 109–136

```
110 Если (m_compare(get(m_weight, e), m_zero))
111   Вызывает boost::throw_exception(negative_edge())
113 Вызывает m_vis.examine_edge(e, g)
115 Объявляет — boost::parallel::caching_property_map<PredecessorMap> c_pred(m_predecessor);
116 Объявляет — boost::parallel::caching_property_map<DistanceMap> c_dist(m_distance);
118 Объявляет — distance_type old_distance = get(c_dist, target(e, g));
120 Объявляет — bool m_decreased = relax(e, g, m_weight, c_pred, c_dist, m_combine, m_compare);
131 Если (m_decreased && old_distance != get(c_dist, target(e, g)))
132   Вызывает m_Q.update(target(e, g))
133   Вызывает m_vis.edge_relaxed(e, g)
134 Иначе
135   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1661805"></a>

## boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 138 · function

```
void boost::graph::distributed::detail::parallel_dijkstra_bfs_visitor::finish_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.finish_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает m_vis.finish_vertex(u, g)
```

<a id="sym-1661806"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::lookahead_dijkstra_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 198 · function

```
boost::graph::distributed::detail::lookahead_dijkstra_queue::lookahead_dijkstra_queue(const Graph & g,const Combine & combine,const Compare & compare,const VertexIndexMap & id,const DistanceMap & distance_map,const PredecessorMap & predecessor_map,distance_type lookahead)
```

AST · строки 198–214

```
205 Инициализирует — : inherited(boost::graph::parallel::process_group(g), get(vertex_owner, g)), queue(num_vertices(g), queue_compare_type(distance_map, compare), id), distance_map(distance_map), predecessor_map(predecessor_map), min_distance(0), lookahead(lookahead) #ifdef PBGL_ACCOUNTING , local_deletions(0)
214 Пустое тело функции.
```

<a id="sym-1661807"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 216 · function

```
void boost::graph::distributed::detail::lookahead_dijkstra_queue::push(const value_type & x)
```

AST · строки 216–222

```
218 Объявляет — msg_value_type msg_value = msg_value_creator::create(get(distance_map, x), predecessor_value(get(predecessor_map, x)));
221 Вызывает inherited::update(x, msg_value)
```

<a id="sym-1661808"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 224 · function

```
void boost::graph::distributed::detail::lookahead_dijkstra_queue::update(const value_type & x)
```

Передаёт управление push с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает push(x)
```

<a id="sym-1661809"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 226 · function

```
void boost::graph::distributed::detail::lookahead_dijkstra_queue::pop()
```

AST · строки 226–232

```
228 Вызывает queue.pop()
229 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
230   Операция — ++local_deletions
```

<a id="sym-1661810"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 234 · function

```
value_type & boost::graph::distributed::detail::lookahead_dijkstra_queue::top()
```

Возвращает результат queue.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–234

```
234 Возвращает queue.top()
```

<a id="sym-1661811"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 235 · function

```
const value_type & boost::graph::distributed::detail::lookahead_dijkstra_queue::top() const
```

Возвращает результат queue.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–235

```
235 Возвращает queue.top()
```

<a id="sym-1661812"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 237 · function

```
bool boost::graph::distributed::detail::lookahead_dijkstra_queue::empty()
```

AST · строки 237–249

```
239 Вызывает inherited::collect()
242 Цикл с условием — while (!has_suitable_vertex())
243   Если (do_synchronize())
243     Возвращает true
248 Возвращает false
```

<a id="sym-1661813"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::predecessor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 252 · function

```
vertex_descriptor boost::graph::distributed::detail::lookahead_dijkstra_queue::predecessor_value(vertex_descriptor v) const
```

AST · строки 252–253

```
253 Возвращает v
```

<a id="sym-1661814"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::predecessor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 256 · function

```
vertex_descriptor boost::graph::distributed::detail::lookahead_dijkstra_queue::predecessor_value(property_traits<dummy_property_map>::reference) const
```

AST · строки 256–257

```
257 Возвращает graph_traits<Graph>::null_vertex()
```

<a id="sym-1661815"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::has_suitable_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 259 · function

```
bool boost::graph::distributed::detail::lookahead_dijkstra_queue::has_suitable_vertex() const
```

AST · строки 259–263

```
261 Возвращает (!queue.empty() && get(distance_map, queue.top()) <= min_distance + lookahead)
```

<a id="sym-1661816"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 265 · function

```
bool boost::graph::distributed::detail::lookahead_dijkstra_queue::do_synchronize()
```

AST · строки 265–293

```
267 Объявляет — using boost::parallel::all_reduce;
268 Объявляет — using boost::parallel::minimum;
270 Вызывает inherited::synchronize()
274 Объявляет — distance_type local_distance = queue.empty()? (std::numeric_limits<distance_type>::max)() : get(distance_map, queue.top());
278 Вызывает all_reduce(this->process_group, &local_distance, &local_distance + 1, &min_distance, minimum<distance_type>())
281 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
282   Объявляет — std::size_t deletions = 0;
283   Вызывает all_reduce(this->process_group, &local_deletions, &local_deletions + 1, &deletions, std::plus<std::size_t>())
285   Если (process_id(this->process_group) == 0)
286     Вызывает eager_dijkstra_shortest_paths_stats.deleted_vertices .push_back(deletions)
288   Записывает в local_deletions значение 0
289   Вызывает BOOST_ASSERT(deletions > 0)
292 Возвращает min_distance == (std::numeric_limits<distance_type>::max)()
```

<a id="sym-1661817"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::receive_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 297 · function

```
void boost::graph::distributed::detail::lookahead_dijkstra_queue::receive_update(process_id_type source,vertex_descriptor vertex,distance_type distance)
```

AST · строки 297–314

```
302 Если (distance <= get(distance_map, vertex))
305   Вызывает put(distance_map, vertex, distance)
307   Объявляет — bool is_in_queue = queue.contains(vertex);
309   Если (!is_in_queue)
310     Вызывает queue.push(vertex)
311   Иначе
312     Вызывает queue.update(vertex)
```

<a id="sym-1661818"></a>

## boost::graph::distributed::detail::lookahead_dijkstra_queue::receive_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 317 · function

```
void boost::graph::distributed::detail::lookahead_dijkstra_queue::receive_update(process_id_type source,vertex_descriptor vertex,std::pair<distance_type,vertex_descriptor> p)
```

AST · строки 317–324

```
320 Если (p.first <= get(distance_map, vertex))
321   Вызывает put(predecessor_map, vertex, p.second)
322   Вызывает receive_update(source, vertex, p.first)
```

<a id="sym-1661819"></a>

## boost::graph::distributed::eager_dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 344 · function

```
void boost::graph::distributed::eager_dijkstra_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,typename property_traits<DistanceMap>::value_type lookahead,WeightMap weight,IndexMap index_map,ColorMap color_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST · строки 344–391

```
353 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
354   Вызывает eager_dijkstra_shortest_paths_stats.deleted_vertices.clear()
355   Записывает в eager_dijkstra_shortest_paths_stats.lookahead значение lookahead
356   Записывает в eager_dijkstra_shortest_paths_stats.execution_time значение accounting::get_time()
360 Объявляет — typename graph_traits<DistributedGraph>::vertex_iterator ui, ui_end;
361 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
362   Вызывает put(distance, *ui, inf)
363   Вызывает put(predecessor, *ui, *ui)
365 Вызывает put(distance, s, zero)
368 Операция — typedef detail::lookahead_dijkstra_queue <DistributedGraph, Combine, Compare, IndexMap, DistanceMap, PredecessorMap> Queue;
372 Объявляет — Queue Q(g, combine, compare, index_map, distance, predecessor, lookahead);
376 Объявляет — detail::parallel_dijkstra_bfs_visitor <DijkstraVisitor, Queue, WeightMap, PredecessorMap, DistanceMap, Combine, Compare> bfs_vis(vis, Q, weight, predecessor, distance, combine, compare, zero);
381 Вызывает set_property_map_role(vertex_color, color_map)
382 Вызывает set_property_map_role(vertex_distance, distance)
384 Вызывает breadth_first_search(g, s, Q, bfs_vis, color_map)
386 Ветка препроцессора — #ifdef PBGL_ACCOUNTING
387   Записывает в eager_dijkstra_shortest_paths_stats.execution_time значение accounting::get_time() - eager_dijkstra_shortest_paths_stats.execution_time
```

<a id="sym-1661820"></a>

## boost::graph::distributed::eager_dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 396 · function

```
void boost::graph::distributed::eager_dijkstra_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,typename property_traits<DistanceMap>::value_type lookahead,WeightMap weight)
```

AST · строки 396–417

```
403 Операция — typedef typename property_traits<DistanceMap>::value_type distance_type;
405 Объявляет — std::vector<default_color_type> colors(num_vertices(g), white_color);
407 Вызывает eager_dijkstra_shortest_paths(g, s, predecessor, distance, lookahead, weight, get(vertex_index, g), make_iterator_property_map(&colors[0], get(vertex_index, g)), std::less<distance_type>(), closed_plus<distance_type>(), distance_type(), (std::numeric_limits<distance_type>::max)(), dijkstra_visitor<>())
```

<a id="sym-1661821"></a>

## boost::graph::distributed::eager_dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/eager_dijkstra_shortest_paths.hpp, строка 422 · function

```
void boost::graph::distributed::eager_dijkstra_shortest_paths(const DistributedGraph & g,typename graph_traits<DistributedGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,typename property_traits<DistanceMap>::value_type lookahead)
```

AST · строки 422–430

```
428 Вызывает eager_dijkstra_shortest_paths(g, s, predecessor, distance, lookahead, get(edge_weight, g))
```

<a id="sym-1661822"></a>

## boost::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/filtered_graph.hpp, строка 38 · function

```
graph::parallel::process_group_type<Graph>::type boost::process_group(filtered_graph<Graph,EdgePredicate,VertexPredicate> const & g)
```

Возвращает результат process_group с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает process_group(g.m_g)
```

<a id="sym-1661823"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/filtered_graph.hpp, строка 45 · function

```
graph_traits<Graph>::vertex_descriptor boost::vertex(typename graph_traits<Graph>::vertices_size_type i,filtered_graph<Graph,EdgePredicate,VertexPredicate> const & g)
```

Возвращает результат vertex с аргументами i, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
47 Возвращает vertex(i, g.m_g)
```

<a id="sym-1661824"></a>

## boost::graph::distributed::simple_tiling::simple_tiling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 23 · function

```
boost::graph::distributed::simple_tiling::simple_tiling(int columns,int rows,bool flip=true)
```

AST · строки 23–26

```
24 Инициализирует — : columns(columns), rows(rows), flip(flip)
25 Пустое тело функции.
```

<a id="sym-1661825"></a>

## boost::graph::distributed::simple_tiling::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 30 · function

```
int boost::graph::distributed::simple_tiling::operator ()(int x,int y) const
```

AST · строки 30–33

```
32 Возвращает flip? (rows - y - 1) * columns + x : y * columns + x
```

<a id="sym-1661826"></a>

## boost::graph::distributed::simple_tiling::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 37 · function

```
std::pair<int,int> boost::graph::distributed::simple_tiling::operator ()(int id)
```

AST · строки 37–42

```
39 Объявляет — int my_col = id % columns;
40 Объявляет — int my_row = flip? rows - (id / columns) - 1 : id / columns;
41 Возвращает std::make_pair(my_col, my_row)
```

<a id="sym-1661827"></a>

## boost::graph::distributed::no_force_pairs::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 54 · function

```
void boost::graph::distributed::no_force_pairs::operator ()(const Graph &,const ApplyForce &)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1661828"></a>

## boost::graph::distributed::distributed_force_pairs_proxy::distributed_force_pairs_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 65 · function

```
boost::graph::distributed::distributed_force_pairs_proxy::distributed_force_pairs_proxy(const PositionMap & position,const DisplacementMap & displacement,const LocalForces & local_forces,const NonLocalForces & nonlocal_forces=NonLocalForces ())
```

AST · строки 65–72

```
69 Инициализирует — : position(position), displacement(displacement), local_forces(local_forces), nonlocal_forces(nonlocal_forces)
71 Пустое тело функции.
```

<a id="sym-1661829"></a>

## boost::graph::distributed::distributed_force_pairs_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 75 · function

```
void boost::graph::distributed::distributed_force_pairs_proxy::operator ()(const Graph & g,ApplyForce apply_force)
```

AST · строки 75–91

```
78 Вызывает displacement.flush()
81 Вызывает synchronize(position)
84 Вызывает displacement.reset()
87 Вызывает local_forces(g, apply_force)
90 Вызывает nonlocal_forces(g, apply_force)
```

<a id="sym-1661830"></a>

## boost::graph::distributed::make_distributed_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 103 · function

```
distributed_force_pairs_proxy<PositionMap,DisplacementMap,LocalForces> boost::graph::distributed::make_distributed_force_pairs(const PositionMap & position,const DisplacementMap & displacement,const LocalForces & local_forces)
```

AST · строки 103–111

```
107 Операция — typedef distributed_force_pairs_proxy<PositionMap, DisplacementMap, LocalForces> result_type;
110 Возвращает result_type(position, displacement, local_forces)
```

<a id="sym-1661831"></a>

## boost::graph::distributed::make_distributed_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 118 · function

```
distributed_force_pairs_proxy<PositionMap,DisplacementMap,LocalForces,NonLocalForces> boost::graph::distributed::make_distributed_force_pairs(const PositionMap & position,const DisplacementMap & displacement,const LocalForces & local_forces,const NonLocalForces & nonlocal_forces)
```

AST · строки 118–128

```
123 Операция — typedef distributed_force_pairs_proxy<PositionMap, DisplacementMap, LocalForces, NonLocalForces> result_type;
127 Возвращает result_type(position, displacement, local_forces, nonlocal_forces)
```

<a id="sym-1661832"></a>

## boost::graph::distributed::neighboring_tiles_force_pairs::neighboring_tiles_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 141 · function

```
boost::graph::distributed::neighboring_tiles_force_pairs::neighboring_tiles_force_pairs(PositionMap position,Point origin,Point extent,simple_tiling tiling)
```

AST · строки 141–145

```
143 Инициализирует — : position(position), origin(origin), extent(extent), tiling(tiling)
144 Пустое тело функции.
```

<a id="sym-1661833"></a>

## boost::graph::distributed::neighboring_tiles_force_pairs::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 148 · function

```
void boost::graph::distributed::neighboring_tiles_force_pairs::operator ()(const Graph & g,ApplyForce apply_force)
```

AST · строки 148–243

```
151 Если (tiling.columns == 1 && tiling.rows == 1)
152   Завершает вызов без значения
154 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
155 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
156   Объявляет — using std::sqrt;
160 Объявляет — Dim two_k = Dim(2) * sqrt(extent[0] * extent[1] / num_vertices(g));
162 Объявляет — std::vector<vertex_descriptor> my_vertices[4];
163 Объявляет — std::vector<vertex_descriptor> neighbor_vertices[4];
166 Объявляет — Dim cutoffs[4];
167 Записывает в cutoffs[left] значение origin[0] + two_k
168 Записывает в cutoffs[top] значение origin[1] + two_k
169 Записывает в cutoffs[right] значение origin[0] + extent[0] - two_k
170 Записывает в cutoffs[bottom] значение origin[1] + extent[1] - two_k
173 Объявляет — typename PositionMap::process_group_type pg = position.process_group();
174 Объявляет — std::pair<int, int> my_tile = tiling(process_id(pg));
175 Объявляет — int neighbors[4] = { -1, -1, -1, -1 } ;
176 Если (my_tile.first > 0)
177   Записывает в neighbors[left] значение tiling(my_tile.first - 1, my_tile.second)
178 Если (my_tile.second > 0)
179   Записывает в neighbors[top] значение tiling(my_tile.first, my_tile.second - 1)
180 Если (my_tile.first < tiling.columns - 1)
181   Записывает в neighbors[right] значение tiling(my_tile.first + 1, my_tile.second)
182 Если (my_tile.second < tiling.rows - 1)
183   Записывает в neighbors[bottom] значение tiling(my_tile.first, my_tile.second + 1)
186 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
194 Объявляет — bucket_position pos;
195 Цикл — for (pos = left; pos < end_position; pos = bucket_position(pos + 1))
196   Если (neighbors[pos] != -1)
197     Вызывает send(pg, neighbors[pos], 0, my_vertices[pos].size())
198     Если (!my_vertices[pos].empty())
199       Вызывает send(pg, neighbors[pos], 1, &my_vertices[pos].front(), my_vertices[pos].size())
205 Вызывает synchronize(pg)
208 Цикл — for (pos = left; pos < end_position; pos = bucket_position(pos + 1))
209   Если (neighbors[pos] != -1)
210     Объявляет — std::size_t incoming_vertices;
211     Вызывает receive(pg, neighbors[pos], 0, incoming_vertices)
213     Если (incoming_vertices)
214       Вызывает neighbor_vertices[pos].resize(incoming_vertices)
215       Вызывает receive(pg, neighbors[pos], 1, &neighbor_vertices[pos].front(), incoming_vertices)
222 Цикл — for (pos = left; pos < end_position; pos = bucket_position(pos + 1))
223   Цикл — for (typename std::vector<vertex_descriptor>::iterator i = neighbor_vertices[pos].begin(); i != neighbor_vertices[pos].end(); ++i)
227     Вызывает request(position, *i)
228 Вызывает synchronize(position)
232 Цикл — for (pos = left; pos < end_position; pos = bucket_position(pos + 1))
233   Цикл — for (typename std::vector<vertex_descriptor>::iterator i = my_vertices[pos].begin(); i != my_vertices[pos].end(); ++i)
237     Цикл — for (typename std::vector<vertex_descriptor>::iterator j = neighbor_vertices[pos].begin(); j != neighbor_vertices[pos].end(); ++j)
241       Вызывает apply_force(*i, *j)
```

<a id="sym-1661834"></a>

## boost::graph::distributed::make_neighboring_tiles_force_pairs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 254 · function

```
neighboring_tiles_force_pairs<PositionMap> boost::graph::distributed::make_neighboring_tiles_force_pairs(PositionMap position,typename property_traits<PositionMap>::value_type origin,typename property_traits<PositionMap>::value_type extent,simple_tiling tiling)
```

AST · строки 254–262

```
260 Возвращает neighboring_tiles_force_pairs<PositionMap>(position, origin, extent, tiling)
```

<a id="sym-1661835"></a>

## boost::graph::distributed::distributed_cooling_proxy::distributed_cooling_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 270 · function

```
boost::graph::distributed::distributed_cooling_proxy::distributed_cooling_proxy(const DisplacementMap & displacement,const Cooling & cooling)
```

AST · строки 270–274

```
272 Инициализирует — : displacement(displacement), cooling(cooling)
273 Пустое тело функции.
```

<a id="sym-1661836"></a>

## boost::graph::distributed::distributed_cooling_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 276 · function

```
result_type boost::graph::distributed::distributed_cooling_proxy::operator ()()
```

AST · строки 276–283

```
279 Вызывает synchronize(displacement.data->process_group)
282 Возвращает cooling()
```

<a id="sym-1661837"></a>

## boost::graph::distributed::make_distributed_cooling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 292 · function

```
distributed_cooling_proxy<DisplacementMap,Cooling> boost::graph::distributed::make_distributed_cooling(const DisplacementMap & displacement,const Cooling & cooling)
```

AST · строки 292–297

```
295 Операция — typedef distributed_cooling_proxy<DisplacementMap, Cooling> result_type;
296 Возвращает result_type(displacement, cooling)
```

<a id="sym-1661838"></a>

## boost::graph::distributed::point_accumulating_reducer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 301 · prototype

```
boost::graph::distributed::point_accumulating_reducer::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1661839"></a>

## boost::graph::distributed::point_accumulating_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 304 · function

```
Point boost::graph::distributed::point_accumulating_reducer::operator ()(const K &) const
```

Возвращает результат Point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает Point()
```

<a id="sym-1661840"></a>

## boost::graph::distributed::point_accumulating_reducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 307 · function

```
Point boost::graph::distributed::point_accumulating_reducer::operator ()(const K &,const Point & p1,const Point & p2) const
```

Возвращает результат Point с аргументами p1[0] + p2[0], p1[1] + p2[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–308

```
308 Возвращает Point(p1[0] + p2[0], p1[1] + p2[1])
```

<a id="sym-1661841"></a>

## boost::graph::distributed::fruchterman_reingold_force_directed_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 315 · function

```
void boost::graph::distributed::fruchterman_reingold_force_directed_layout(const Graph & g,PositionMap position,typename property_traits<PositionMap>::value_type const & origin,typename property_traits<PositionMap>::value_type const & extent,AttractiveForce attractive_force,RepulsiveForce repulsive_force,ForcePairs force_pairs,Cooling cool,DisplacementMap displacement)
```

AST с фрагментами · строки 315–343

```
326 Операция — typedef typename property_traits<PositionMap>::value_type Point;
329 Вызывает displacement.set_reduce(point_accumulating_reducer<Point>())
332 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
333 Вызывает BGL_FORALL_ADJ_T(u, v, g, Graph)
334 Вызывает request(position, v)
337 Вызывает boost::fruchterman_reingold_force_directed_layout (g, position, origin, extent, attractive_force, repulsive_force, make_distributed_force_pairs(position, displacement, force_pairs), make_distributed_cooling(displacement, cool), displacement)
```

<a id="sym-1661842"></a>

## boost::graph::distributed::fruchterman_reingold_force_directed_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/fruchterman_reingold.hpp, строка 349 · function

```
void boost::graph::distributed::fruchterman_reingold_force_directed_layout(const Graph & g,PositionMap position,typename property_traits<PositionMap>::value_type const & origin,typename property_traits<PositionMap>::value_type const & extent,AttractiveForce attractive_force,RepulsiveForce repulsive_force,ForcePairs force_pairs,Cooling cool,DisplacementMap displacement,simple_tiling tiling)
```

AST с фрагментами · строки 349–380

```
361 Операция — typedef typename property_traits<PositionMap>::value_type Point;
364 Вызывает displacement.set_reduce(point_accumulating_reducer<Point>())
367 Вызывает BGL_FORALL_VERTICES_T(u, g, Graph)
368 Вызывает BGL_FORALL_ADJ_T(u, v, g, Graph)
369 Вызывает request(position, v)
372 Вызывает boost::fruchterman_reingold_force_directed_layout (g, position, origin, extent, attractive_force, repulsive_force, make_distributed_force_pairs (position, displacement, force_pairs, make_neighboring_tiles_force_pairs(position, origin, extent, tiling)), make_distributed_cooling(displacement, cool), displacement)
```

<a id="sym-1661843"></a>

## boost::graph_id_writer::graph_id_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 36 · function

```
boost::graph_id_writer::graph_id_writer(const Graph & g)
```

AST · строки 36–36

```
36 Инициализирует — : g(g)
36 Пустое тело функции.
```

<a id="sym-1661844"></a>

## boost::graph_id_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 38 · function

```
void boost::graph_id_writer::operator ()(std::ostream & out)
```

AST · строки 38–41

```
40 Операция — out << "    label=\"p" << process_id(g.process_group()) << "\";\n"
```

<a id="sym-1661845"></a>

## boost::paint_by_number_writer::paint_by_number_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 50 · function

```
boost::paint_by_number_writer::paint_by_number_writer(NumberMap number)
```

AST · строки 50–50

```
50 Инициализирует — : number(number)
50 Пустое тело функции.
```

<a id="sym-1661846"></a>

## boost::paint_by_number_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 53 · function

```
void boost::paint_by_number_writer::operator ()(std::ostream & out,Descriptor k)
```

AST · строки 53–88

```
55 Объявляет — static const char* color_names[] = { "blue", "brown", "cyan", "darkgreen", "darkorchid", "darksalmon", "darkviolet", "deeppink", "gold3", "green", "magenta", "navy", "red", "yellow", "palegreen", "gray65", "gray21", "bisque2", "greenyellow", "indianred4", "lightblue2", "mediumspringgreen", "orangered", "orange" };
81 Объявляет — const int colors = sizeof(color_names) / sizeof(color_names[0]);
82 Если (get(number, k) < colors)
83   Операция — out << " [ style=\"filled\", fillcolor=\"" << color_names[get(number, k)] << "\" ]"
85 Иначе
86   Операция — out << " [ label=\"(" << get(number, k) << ")\" ]"
```

<a id="sym-1661847"></a>

## boost::paint_by_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 96 · function

```
paint_by_number_writer<NumberMap> boost::paint_by_number(NumberMap number)
```

AST · строки 96–97

```
97 Возвращает paint_by_number_writer<NumberMap>(number)
```

<a id="sym-1661848"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 102 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw,GraphPropertiesWriter gpw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 102–183

```
109 Операция — typedef typename graph_traits<Graph>::directed_category directed_category;
110 Операция — typedef typename boost::graph::parallel::process_group_type<Graph>::type process_group_type;
112 Операция — typedef typename property_map<Graph, vertex_index_t>::const_type VertexIndexMap;
114 Операция — typedef typename property_map<Graph, vertex_global_t>::const_type VertexGlobalMap;
117 Объявляет — static const bool is_undirected = (is_base_and_derived<undirected_tag, directed_category>::value || is_same<undirected_tag, directed_category>::value);
120 Объявляет — static const char* graph_kind = is_undirected? "graph" : "digraph";
121 Объявляет — static const char* edge_kind = is_undirected? "--" : "->";
123 Объявляет — using boost::graph::parallel::process_group;
124 Объявляет — process_group_type pg = process_group(g);
126 Объявляет — parallel::global_index_map<VertexIndexMap, VertexGlobalMap> global_index(pg, num_vertices(g), get(vertex_index, g), get(vertex_global, g));
130 Объявляет — std::ostringstream local_graph_out;
132 Операция — local_graph_out << "  subgraph cluster_" << process_id(pg) << " {\n"
133 Вызывает gpw(local_graph_out)
135 Объявляет — typename graph_traits<Graph>::vertex_iterator vi, vi_end;
136 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
138   Объявляет — int global_idx = get(global_index, *vi);
139   Операция — local_graph_out << "    n" << global_idx
140   Вызывает vpw(local_graph_out, *vi)
141   Операция — local_graph_out << ";\n"
143 Операция — local_graph_out << "  }\n\n"
146 Объявляет — typename graph_traits<Graph>::edge_iterator ei, ei_end;
147 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
148   Объявляет — int source_idx = get(global_index, source(*ei, g));
149   Объявляет — int target_idx = get(global_index, target(*ei, g));
150   Операция — local_graph_out << "  n" << source_idx << " " << edge_kind << " n" << target_idx
152   Вызывает epw(local_graph_out, *ei)
153   Операция — local_graph_out << ";\n"
156 Если (process_id(pg) == 0)
157   Операция — out << graph_kind << " g {\n"
158   Операция — out << local_graph_out.str()
160   Вызывает synchronize(pg)
161   Цикл — for (int i = 1; i < num_processes(pg); ++i)
162     Объявляет — int len;
163     Вызывает receive(pg, i, 0, len)
164     Объявляет — char* data = new char [len+1];
165     Записывает в data[len] значение 0
166     Вызывает receive(pg, i, 1, data, len)
167     Операция — out << std::endl << data
168     Операция — delete [] data
170   Операция — out << "}\n"
171 Иначе
172   Объявляет — std::string result_str = local_graph_out.str();
173   Объявляет — const char* data = result_str.c_str();
175   Объявляет — int len = result_str.length();
176   Вызывает send(pg, 0, 0, len)
177   Вызывает send(pg, 0, 1, data, len)
178   Вызывает synchronize(pg)
180 Вызывает synchronize(pg)
181 Вызывает synchronize(pg)
182 Вызывает synchronize(pg)
```

<a id="sym-1661849"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 188 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 188–195

```
194 Вызывает write_graphviz(out, g, vpw, epw, graph_id_writer<Graph>(g))
```

<a id="sym-1661850"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 199 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,VertexPropertiesWriter vpw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 199–205

```
204 Вызывает write_graphviz(out, g, vpw, default_writer())
```

<a id="sym-1661851"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 209 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 209–213

```
212 Вызывает write_graphviz(out, g, default_writer())
```

<a id="sym-1661852"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 218 · function

```
void boost::write_graphviz(const std::string & filename,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw,GraphPropertiesWriter gpw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 218–231

```
225 Если (process_id(g.process_group()) == 0)
226   Объявляет — std::ofstream out(filename.c_str());
227   Вызывает write_graphviz(out, g, vpw, epw, gpw)
228 Иначе
229   Вызывает write_graphviz(std::cout, g, vpw, epw, gpw)
```

<a id="sym-1661853"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 236 · function

```
void boost::write_graphviz(const std::string & filename,const Graph & g,VertexPropertiesWriter vpw,EdgePropertiesWriter epw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 236–248

```
242 Если (process_id(g.process_group()) == 0)
243   Объявляет — std::ofstream out(filename.c_str());
244   Вызывает write_graphviz(out, g, vpw, epw)
245 Иначе
246   Вызывает write_graphviz(std::cout, g, vpw, epw)
```

<a id="sym-1661854"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 252 · function

```
void boost::write_graphviz(const std::string & filename,const Graph & g,VertexPropertiesWriter vpw BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 252–263

```
257 Если (process_id(g.process_group()) == 0)
258   Объявляет — std::ofstream out(filename.c_str());
259   Вызывает write_graphviz(out, g, vpw)
260 Иначе
261   Вызывает write_graphviz(std::cout, g, vpw)
```

<a id="sym-1661855"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 267 · function

```
void boost::write_graphviz(const std::string & filename,const Graph & g BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 267–276

```
270 Если (process_id(g.process_group()) == 0)
271   Объявляет — std::ofstream out(filename.c_str());
272   Вызывает write_graphviz(out, g)
273 Иначе
274   Вызывает write_graphviz(std::cout, g)
```

<a id="sym-1661856"></a>

## boost::write_graphviz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/graphviz.hpp, строка 280 · function

```
void boost::write_graphviz(std::ostream & out,const Graph & g,const dynamic_properties & dp,const std::string & node_id="node_id"BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,distributed_graph_tag))
```

AST · строки 280–289

```
285 Вызывает write_graphviz (out, g, /*vertex_writer=*/dynamic_vertex_properties_writer(dp, node_id), /*edge_writer=*/dynamic_properties_writer(dp))
```

<a id="sym-1661857"></a>

## boost::graph::distributed::hohberg_detail::path_header::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 86 · function

```
void boost::graph::distributed::hohberg_detail::path_header::serialize(Archiver & ar,const unsigned int)
```

AST · строки 86–89

```
88 Операция — ar & edge & path_length
```

<a id="sym-1661858"></a>

## boost::graph::distributed::hohberg_detail::tree_header::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 108 · function

```
void boost::graph::distributed::hohberg_detail::tree_header::serialize(Archiver & ar,const unsigned int)
```

AST · строки 108–111

```
110 Операция — ar & edge & gamma & bicomp_length
```

<a id="sym-1661859"></a>

## boost::graph::distributed::hohberg_detail::name_header::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 125 · function

```
void boost::graph::distributed::hohberg_detail::name_header::serialize(Archiver & ar,const unsigned int)
```

AST · строки 125–128

```
127 Операция — ar & edge & name
```

<a id="sym-1661860"></a>

## boost::graph::distributed::hohberg_detail::branch_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 138 · function

```
T boost::graph::distributed::hohberg_detail::branch_point(const std::vector<T> & p1,const std::vector<T> & p2)
```

AST · строки 138–153

```
140 Вызывает BOOST_ASSERT(!p1.empty())
141 Вызывает BOOST_ASSERT(!p2.empty())
142 Вызывает BOOST_ASSERT(p1.front() == p2.front())
144 Операция — typedef typename std::vector<T>::const_iterator iterator;
146 Объявляет — iterator mismatch_pos;
147 Если (p1.size() <= p2.size())
148   Записывает в mismatch_pos значение std::mismatch(p1.begin(), p1.end(), p2.begin()).first
149 Иначе
150   Записывает в mismatch_pos значение std::mismatch(p2.begin(), p2.end(), p1.begin()).first
151 Операция — --mismatch_pos
152 Возвращает *mismatch_pos
```

<a id="sym-1661861"></a>

## boost::graph::distributed::hohberg_detail::infimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 159 · function

```
T boost::graph::distributed::hohberg_detail::infimum(const std::vector<T> & parent_path,T a,T b)
```

AST · строки 159–214

```
161 Объявляет — using std::swap;
163 Операция — typedef typename std::vector<T>::const_iterator iterator;
164 Объявляет — iterator first = parent_path.begin(), last = parent_path.end();
166 Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 2
167   Операция — std::cerr << "infimum("
168   Цикл — for (iterator i = first; i != last; ++i)
169     Если (i != first)
169       Операция — std::cerr << ' '
170     Операция — std::cerr << local(*i) << '@' << owner(*i)
172   Операция — std::cerr << ", " << local(a) << '@' << owner(a) << ", " << local(b) << '@' << owner(b) << ") = "
176 Если (a == b)
177   Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 2
178     Операция — std::cerr << local(a) << '@' << owner(a) << std::endl
180   Возвращает a
184 Операция — --last
185 Цикл с условием — while (*last != a)
187   Если (*last == b)
187     Вызывает swap(a,b)
187     Выходит из ближайшего цикла или switch — break;
189   Если (last == first)
190     Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 2
191       Операция — std::cerr << local(*first) << '@' << owner(*first) << std::endl
193     Возвращает *first
195   Иначе
195     Операция — --last
199 Цикл с условием — while (*last != b)
200   Если (last == first)
201     Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 2
202       Операция — std::cerr << local(*first) << '@' << owner(*first) << std::endl
204     Возвращает *first
206   Иначе
206     Операция — --last
209 Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 2
210   Операция — std::cerr << local(*last) << '@' << owner(*last) << std::endl
213 Возвращает *last
```

<a id="sym-1661862"></a>

## boost::graph::distributed::hohberg_message::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 225 · function

```
void boost::graph::distributed::hohberg_message::assign(const std::vector<Vertex> & path)
```

AST · строки 225–229

```
227 Записывает в gamma значение graph_traits<Graph>::null_vertex()
228 Записывает в path_or_bicomp значение path
```

<a id="sym-1661863"></a>

## boost::graph::distributed::hohberg_message::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 232 · function

```
void boost::graph::distributed::hohberg_message::assign(Vertex gamma,const std::vector<Vertex> & in_same_bicomponent)
```

AST · строки 232–236

```
234 Записывает в this->gamma значение gamma
235 Записывает в path_or_bicomp значение in_same_bicomponent
```

<a id="sym-1661864"></a>

## boost::graph::distributed::hohberg_message::is_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 238 · function

```
bool boost::graph::distributed::hohberg_message::is_path() const
```

AST · строки 238–238

```
238 Возвращает gamma == graph_traits<Graph>::null_vertex()
```

<a id="sym-1661865"></a>

## boost::graph::distributed::hohberg_message::is_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 239 · function

```
bool boost::graph::distributed::hohberg_message::is_tree() const
```

AST · строки 239–239

```
239 Возвращает gamma != graph_traits<Graph>::null_vertex()
```

<a id="sym-1661866"></a>

## boost::graph::distributed::hohberg_vertex_processor::hohberg_vertex_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 265 · function

```
boost::graph::distributed::hohberg_vertex_processor::hohberg_vertex_processor()
```

AST · строки 265–270

```
266 Инициализирует — : phase(1), parent(graph_traits<Graph>::null_vertex()), eta(graph_traits<Graph>::null_vertex())
269 Пустое тело функции.
```

<a id="sym-1661867"></a>

## boost::graph::distributed::hohberg_vertex_processor::initialize_leader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 275 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::initialize_leader(Vertex alpha,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661879)

Комментарий исходника

```
Called to initialize a leader in the algorithm, which involves
sending out the initial path messages and being ready to receive
them.
```

<a id="sym-1661868"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 280 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,path_t & path,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661880)

<a id="sym-1661869"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 285 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,Vertex gamma,path_t & in_same_bicomponent,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661881)

<a id="sym-1661870"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 289 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,edges_size_type name,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661882)

Комментарий исходника

```
Handle a name message.
```

<a id="sym-1661871"></a>

## boost::graph::distributed::hohberg_vertex_processor::get_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 292 · function

```
unsigned char boost::graph::distributed::hohberg_vertex_processor::get_phase() const
```

AST · строки 292–292

```
292 Возвращает phase
```

<a id="sym-1661872"></a>

## boost::graph::distributed::hohberg_vertex_processor::start_naming_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 300 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::start_naming_phase(Vertex alpha,const Graph & g,edges_size_type offset)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661885)

<a id="sym-1661873"></a>

## boost::graph::distributed::hohberg_vertex_processor::num_starting_bicomponents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 305 · prototype

```
edges_size_type boost::graph::distributed::hohberg_vertex_processor::num_starting_bicomponents(Vertex alpha,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661883)

Комментарий исходника

```
Determine the number of bicomponents that we will be naming
ourselves.
```

<a id="sym-1661874"></a>

## boost::graph::distributed::hohberg_vertex_processor::fill_edge_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 310 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::fill_edge_map(Vertex alpha,const Graph & g,ComponentMap & component)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661884)

Комментарий исходника

```
Fill in the edge component map with biconnected component
numbers.
```

<a id="sym-1661875"></a>

## boost::graph::distributed::hohberg_vertex_processor::echo_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 315 · prototype

```
void boost::graph::distributed::hohberg_vertex_processor::echo_phase(Vertex alpha,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661886)

Комментарий исходника

```
Start the echo phase (phase 3) where we propagate information up
the tree.
```

<a id="sym-1661876"></a>

## boost::graph::distributed::hohberg_vertex_processor::get_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 318 · prototype

```
std::size_t boost::graph::distributed::hohberg_vertex_processor::get_edge_index(Edge e,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661887)

Комментарий исходника

```
Retrieve the index of edge in the out-edges list of target(e, g).
```

<a id="sym-1661877"></a>

## boost::graph::distributed::hohberg_vertex_processor::get_incident_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 322 · prototype

```
std::size_t boost::graph::distributed::hohberg_vertex_processor::get_incident_edge_index(Vertex u,Vertex v,const Graph & g)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661888)

Комментарий исходника

```
Retrieve the index of the edge incidence on v in the out-edges
list of vertex u.
```

<a id="sym-1661878"></a>

## boost::graph::distributed::hohberg_vertex_processor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 387 · function

```
void boost::graph::distributed::hohberg_vertex_processor::serialize(Archiver &,const unsigned int)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661879"></a>

## boost::graph::distributed::hohberg_vertex_processor::initialize_leader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 395 · function

```
void boost::graph::distributed::hohberg_vertex_processor::initialize_leader(Vertex alpha,const Graph & g)
```

AST · строки 395–416

```
398 Объявляет — using namespace hohberg_detail;
400 Объявляет — ProcessGroup pg = process_group(g);
402 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
405 Объявляет — path_header<Edge> header;
406 Записывает в header.path_length значение 1
407 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
413 Записывает в num_edges_not_transmitted значение degree(alpha, g)
414 Вызывает edge_data.resize(num_edges_not_transmitted)
415 Записывает в phase значение 2
```

<a id="sym-1661880"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 420 · function

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,path_t & path,const Graph & g)
```

AST · строки 420–529

```
423 Объявляет — using namespace hohberg_detail;
425 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
428 Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
435   Операция — std::cerr << "), phase = " << (int)phase << std::endl
439 Если (edge_data.empty())
440   Вызывает edge_data.resize(degree(target(e, g), g))
441 Объявляет — per_edge_data& edata = edge_data[get_edge_index(e, g)];
444 Вызывает edata.msg.assign(path)
448 Объявляет — Vertex alpha = target(e, g);
450 Выбор ветви — switch (phase)
451   Ветка 1
453     Записывает в num_edges_not_transmitted значение degree(alpha, g) - 1
454     Записывает в edata.is_tree_edge значение true
455     Записывает в parent значение path.back()
456     Записывает в eta значение parent
457     Вызывает edata.M.clear()
457     Вызывает edata.M.push_back(parent)
461     Вызывает path.push_back(alpha)
462     Объявляет — path_header<Edge> header;
463     Записывает в header.path_length значение path.size()
464     Объявляет — ProcessGroup pg = process_group(g);
465     Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, oe, g, Graph) {
474     Вызывает path.pop_back()
477     Вызывает path_from_root.swap(path)
481     Записывает в phase значение 2
484     Если (num_edges_not_transmitted == 0)
485       Вызывает echo_phase(alpha, g)
486     Завершает вызов без значения
489   Ветка 2
491     Операция — --num_edges_not_transmitted
492     Записывает в edata.is_tree_edge значение false
495     Объявляет — path_iterator pos = std::find(path.begin(), path.end(), alpha);
496     Если (pos != path.end())
499       Вызывает edata.M.clear()
500       Операция — ++pos
502       Если (pos != path.end())
504         Вызывает edata.M.push_back(*pos)
505         Операция — ++pos
509       Если (pos != path.end())
509         Вызывает edata.M.push_back(path.back())
510     Иначе
513       Вызывает edata.M.clear()
514       Вызывает edata.M.push_back(path.back())
515       Если (parent != path.back())
515         Вызывает edata.M.push_back(parent)
518       Записывает в eta значение infimum(path_from_root, eta, branch_point(path_from_root, path))
520     Если (num_edges_not_transmitted == 0)
521       Вызывает echo_phase(alpha, g)
522     Выходит из ближайшего цикла или switch — break;
525   Ветка default
527     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661881"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 533 · function

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,Vertex gamma,path_t & in_same_bicomponent,const Graph & g)
```

AST · строки 533–585

```
537 Объявляет — using namespace hohberg_detail;
539 Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
540   Операция — std::cerr << local(source(e, g)) << '@' << owner(source(e, g)) << " -> " << local(target(e, g)) << '@' << owner(target(e, g)) << ": tree(" << local(gamma) << '@' << owner(gamma) << ", "
543   Цикл — for (std::size_t i = 0; i < in_same_bicomponent.size(); ++i)
544     Если (i > 0)
544       Операция — std::cerr << ' '
545     Операция — std::cerr << local(in_same_bicomponent[i]) << '@' << owner(in_same_bicomponent[i])
548   Операция — std::cerr << ", " << local(source(e, g)) << '@' << owner(source(e, g)) << "), phase = " << (int)phase << std::endl
553 Объявляет — per_edge_data& edata = edge_data[get_edge_index(e, g)];
556 Вызывает edata.msg.assign(gamma, in_same_bicomponent)
560 Объявляет — Vertex alpha = target(e, g);
561 Объявляет — Vertex beta = source(e, g);
563 Выбор ветви — switch (phase)
564   Ветка 2
565     Операция — --num_edges_not_transmitted
566     Записывает в edata.is_tree_edge значение true
568     Если (gamma == alpha)
570       Вызывает edata.M.swap(in_same_bicomponent)
571     Иначе
573       Вызывает edata.M.clear()
574       Вызывает edata.M.push_back(parent)
575       Если (beta != parent)
575         Вызывает edata.M.push_back(beta)
576       Записывает в eta значение infimum(path_from_root, eta, gamma)
578     Если (num_edges_not_transmitted == 0)
579       Вызывает echo_phase(alpha, g)
580     Выходит из ближайшего цикла или switch — break;
582   Ветка default
583     Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661882"></a>

## boost::graph::distributed::hohberg_vertex_processor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 589 · function

```
void boost::graph::distributed::hohberg_vertex_processor::operator ()(Edge e,edges_size_type name,const Graph & g)
```

AST · строки 589–630

```
592 Объявляет — using namespace hohberg_detail;
594 Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
595   Операция — std::cerr << local(source(e, g)) << '@' << owner(source(e, g)) << " -> " << local(target(e, g)) << '@' << owner(target(e, g)) << ": name(" << name << "), phase = " << (int)phase << std::endl
600 Вызывает BOOST_ASSERT(phase == 4)
602 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
607 Объявляет — ProcessGroup pg = process_group(g);
609 Объявляет — Vertex alpha = target(e, g);
611 Объявляет — std::size_t idx = 0;
612 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
629 Записывает в phase значение 5
```

<a id="sym-1661883"></a>

## boost::graph::distributed::hohberg_vertex_processor::num_starting_bicomponents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 635 · function

```
hohberg_vertex_processor<Graph>::edges_size_type boost::graph::distributed::hohberg_vertex_processor::num_starting_bicomponents(Vertex alpha,const Graph & g)
```

AST · строки 635–657

```
637 Объявляет — edges_size_type not_mapped = (std::numeric_limits<edges_size_type>::max)();
639 Объявляет — edges_size_type result = 0;
640 Объявляет — std::size_t idx = 0;
641 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
651 Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
652   Операция — std::cerr << local(alpha) << '@' << owner(alpha) << " has " << result << " bicomponents originating at it." << std::endl
656 Возвращает result
```

<a id="sym-1661884"></a>

## boost::graph::distributed::hohberg_vertex_processor::fill_edge_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 663 · function

```
void boost::graph::distributed::hohberg_vertex_processor::fill_edge_map(Vertex alpha,const Graph & g,ComponentMap & component)
```

AST · строки 663–679

```
665 Объявляет — std::size_t idx = 0;
666 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
```

<a id="sym-1661885"></a>

## boost::graph::distributed::hohberg_vertex_processor::start_naming_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 684 · function

```
void boost::graph::distributed::hohberg_vertex_processor::start_naming_phase(Vertex alpha,const Graph & g,edges_size_type offset)
```

AST · строки 684–734

```
686 Объявляет — using namespace hohberg_detail;
688 Вызывает BOOST_ASSERT(phase == 4)
690 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
695 Объявляет — ProcessGroup pg = process_group(g);
697 Объявляет — bool has_more_children_to_name = false;
700 Объявляет — edges_size_type not_mapped = (std::numeric_limits<edges_size_type>::max)();
701 Цикл — for (std::size_t i = 0; i < local_to_global_partitions.size(); ++i)
702   Если (local_to_global_partitions[i] != not_mapped)
703     Обновляет local_to_global_partitions[i] операцией += с offset
706 Объявляет — std::size_t idx = 0;
707 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
731 Если (!has_more_children_to_name)
733   Записывает в phase значение 5
```

<a id="sym-1661886"></a>

## boost::graph::distributed::hohberg_vertex_processor::echo_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 738 · function

```
void boost::graph::distributed::hohberg_vertex_processor::echo_phase(Vertex alpha,const Graph & g)
```

AST · строки 738–863

```
740 Объявляет — using namespace hohberg_detail;
742 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
746 Записывает в phase значение 3
748 Если (parent != graph_traits<Graph>::null_vertex())
749   Объявляет — Edge edge_to_parent;
751   Ветка препроцессора — #if defined(PBGL_HOHBERG_DEBUG) && PBGL_HOHBERG_DEBUG > 1
752     Операция — std::cerr << local(alpha) << '@' << owner(alpha) << " echo: parent = " << local(parent) << '@' << owner(parent) << ", eta = " << local(eta) << '@' << owner(eta) << ", Gamma = "
757   Объявляет — std::vector<Vertex> bicomp;
758   Объявляет — std::size_t e_index = 0;
759   Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
801   Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
802     Операция — std::cerr << std::endl
806   Объявляет — tree_header<Vertex, Edge> header;
807   Записывает в header.edge значение edge_to_parent
808   Записывает в header.gamma значение eta
809   Записывает в header.bicomp_length значение bicomp.size()
810   Объявляет — ProcessGroup pg = process_group(g);
811   Вызывает send(pg, get(owner, parent), msg_tree_header, header)
812   Вызывает send(pg, get(owner, parent), msg_tree_vertices, &bicomp[0], header.bicomp_length)
820 Объявляет — std::vector<degree_size_type> parent_vec(edge_data.size());
821 Объявляет — degree_size_type idx = 0;
822 Цикл — for (idx = 0; idx < edge_data.size(); ++idx)
823   Записывает в parent_vec[idx] значение idx
827 Записывает в idx значение 0
828 Вложенное определение — BGL_FORALL_OUTEDGES_T(alpha, e, g, Graph) {
844 Объявляет — edges_size_type not_mapped = (std::numeric_limits<edges_size_type>::max)();
847 Цикл — for (idx = 0; idx < parent_vec.size(); ++idx)
848   Если (parent_vec[idx] == idx)
849     Записывает в edge_data[idx].partition значение local_to_global_partitions.size()
850     Вызывает local_to_global_partitions.push_back(not_mapped)
855 Цикл — for (idx = 0; idx < parent_vec.size(); ++idx)
856   Объявляет — degree_size_type rep = parent_vec[idx];
857   Цикл с условием — while (rep != parent_vec[rep])
857     Записывает в rep значение parent_vec[rep]
858   Записывает в edge_data[idx].partition значение edge_data[rep].partition
862 Записывает в phase значение 4
```

<a id="sym-1661887"></a>

## boost::graph::distributed::hohberg_vertex_processor::get_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 867 · function

```
std::size_t boost::graph::distributed::hohberg_vertex_processor::get_edge_index(Edge e,const Graph & g)
```

AST · строки 867–875

```
869 Объявляет — std::size_t result = 0;
870 Вложенное определение — BGL_FORALL_OUTEDGES_T(target(e, g), oe, g, Graph) {
874 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661888"></a>

## boost::graph::distributed::hohberg_vertex_processor::get_incident_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 879 · function

```
std::size_t boost::graph::distributed::hohberg_vertex_processor::get_incident_edge_index(Vertex u,Vertex v,const Graph & g)
```

AST · строки 879–888

```
882 Объявляет — std::size_t result = 0;
883 Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, Graph) {
887 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1661889"></a>

## boost::graph::distributed::hohberg_biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 893 · function

```
graph_traits<Graph>::edges_size_type boost::graph::distributed::hohberg_biconnected_components(const Graph & g,ComponentMap component,InputIterator first,InputIterator last,VertexProcessorMap vertex_processor)
```

AST с фрагментами · строки 893–1079

```
899 Объявляет — using namespace boost::graph::parallel;
900 Объявляет — using namespace hohberg_detail;
901 Объявляет — using boost::parallel::all_reduce;
903 Объявляет — typename property_map<Graph, vertex_owner_t>::const_type owner = get(vertex_owner, g);
907 Вызывает BOOST_STATIC_ASSERT( (is_convertible<typename graph_traits<Graph>::directed_category, undirected_tag>::value))
912 Вызывает BOOST_CONCEPT_ASSERT(( IncidenceGraphConcept<Graph> ))
914 Операция — typedef typename graph_traits<Graph>::edges_size_type edges_size_type;
915 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
916 Операция — typedef typename graph_traits<Graph>::edge_descriptor edge_descriptor;
919 Операция — typedef typename process_group_type<Graph>::type process_group_type;
920 Объявляет — process_group_type pg = process_group(g);
923 Объявляет — std::vector<edge_descriptor> tree_edges;
926 Цикл с условием — while (first != last)
927   Объявляет — vertex_descriptor leader = *first;
928   Если (process_id(pg) == get(owner, leader))
929     Вызывает vertex_processor[leader].initialize_leader(leader, g)
930   Операция — ++first
932 Вызывает synchronize(pg)
935 Объявляет — edges_size_type num_bicomponents = 0;
941 Объявляет — std::size_t path_length = 1;
943 Операция — typedef std::vector<vertex_descriptor> path_t;
945 Объявляет — unsigned char minimum_phase = 5;
946 Тело цикла — do
947   Цикл с условием — while (optional<std::pair<int, int> > msg = probe(pg))
948     Выбор ветви — switch (msg->second)
949       Ветка msg_path_header
952         Объявляет — path_header<edge_descriptor> header;
953         Вызывает receive(pg, msg->first, msg->second, header)
954         Вызывает BOOST_ASSERT(path_length == header.path_length)
957         Объявляет — path_t path(path_length);
958         Вызывает receive(pg, msg->first, msg_path_vertices, &path[0], path_length)
960         Объявляет — edge_descriptor e = header.edge;
961         Вызывает vertex_processor[target(e, g)](e, path, g)
963         Выходит из ближайшего цикла или switch — break;
965       Ветка msg_path_vertices
968         Вызывает BOOST_ASSERT(false)
969         Выходит из ближайшего цикла или switch — break;
971       Ветка msg_tree_header
974         Объявляет — tree_header<vertex_descriptor, edge_descriptor> header;
975         Вызывает receive(pg, msg->first, msg->second, header)
978         Объявляет — path_t in_same_bicomponent(header.bicomp_length);
979         Вызывает receive(pg, msg->first, msg_tree_vertices, &in_same_bicomponent[0], header.bicomp_length)
982         Объявляет — edge_descriptor e = header.edge;
983         Вызывает vertex_processor[target(e, g)](e, header.gamma, in_same_bicomponent, g)
986         Выходит из ближайшего цикла или switch — break;
988       Ветка msg_tree_vertices
991         Вызывает BOOST_ASSERT(false)
992         Выходит из ближайшего цикла или switch — break;
994       Ветка msg_name
996         Объявляет — name_header<edge_descriptor> header;
997         Вызывает receive(pg, msg->first, msg->second, header)
998         Объявляет — edge_descriptor e = header.edge;
999         Вызывает vertex_processor[target(e, g)](e, header.name, g)
1001         Выходит из ближайшего цикла или switch — break;
1003       Ветка default
1004         Вызывает BOOST_ASSERT(false)
1007   Операция — ++path_length
1010   Записывает в minimum_phase значение 5
1011   Объявляет — unsigned char maximum_phase = 1;
1012   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
1017   Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
1018     Если (process_id(pg) == 0)
1019       Операция — std::cerr << "<---------End of stage------------->" << std::endl
1022   Записывает в minimum_phase значение all_reduce(pg, minimum_phase, boost::mpi::minimum<char>())
1024   Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
1025     Если (process_id(pg) == 0)
1026       Операция — std::cerr << "Minimum phase = " << (int)minimum_phase << std::endl
1029   Если (minimum_phase == 4 && all_reduce(pg, maximum_phase, boost::mpi::maximum<char>()) == 4)
1032     Ветка препроцессора — #ifdef PBGL_HOHBERG_DEBUG
1033       Если (process_id(pg) == 0)
1034         Операция — std::cerr << "<---------Naming phase------------->" << std::endl
1038     Объявляет — std::vector<edges_size_type> local_offsets;
1039     Вызывает local_offsets.reserve(num_vertices(g))
1040     Объявляет — edges_size_type num_local_bicomponents = 0;
1041     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
1047     Вызывает synchronize(pg)
1053     Объявляет — std::vector<edges_size_type> all_bicomponents(num_processes(pg));
1054     Вызывает all_gather(pg, &num_local_bicomponents, &num_local_bicomponents + 1, all_bicomponents)
1056     Записывает в num_bicomponents значение 0
1057     Объявляет — edges_size_type my_global_offset = 0;
1058     Цикл — for (std::size_t i = 0; i < all_bicomponents.size(); ++i)
1059       Если (i == (std::size_t)process_id(pg))
1060         Записывает в my_global_offset значение num_bicomponents
1061       Обновляет num_bicomponents операцией += с all_bicomponents[i]
1064     Объявляет — std::size_t index = 0;
1065     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) {
1071   Вызывает synchronize(pg)
946 Условие продолжения — (minimum_phase < 5)
1075 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
1076 Вызывает vertex_processor[v].fill_edge_map(v, g, component)
1078 Возвращает num_bicomponents
```

<a id="sym-1661890"></a>

## boost::graph::distributed::hohberg_biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 1083 · function

```
graph_traits<Graph>::edges_size_type boost::graph::distributed::hohberg_biconnected_components(const Graph & g,ComponentMap component,InputIterator first,InputIterator last)
```

AST · строки 1083–1094

```
1088 Объявляет — std::vector<hohberg_vertex_processor<Graph> > vertex_processors(num_vertices(g));
1090 Возвращает hohberg_biconnected_components (g, component, first, last, make_iterator_property_map(vertex_processors.begin(), get(vertex_index, g)))
```

<a id="sym-1661891"></a>

## boost::graph::distributed::hohberg_biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 1098 · function

```
graph_traits<Graph>::edges_size_type boost::graph::distributed::hohberg_biconnected_components(const Graph & g,ComponentMap component,ParentMap parent)
```

AST с фрагментами · строки 1098–1113

```
1103 Вызывает connected_components(g, dummy_property_map(), parent)
1106 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1107 Объявляет — std::vector<vertex_descriptor> leaders;
1108 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
1109 Если (get(parent, v) == v)
1109   Вызывает leaders.push_back(v)
1111 Возвращает hohberg_biconnected_components(g, component, leaders.begin(), leaders.end())
```

<a id="sym-1661892"></a>

## boost::graph::distributed::hohberg_biconnected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/hohberg_biconnected_components.hpp, строка 1117 · function

```
graph_traits<Graph>::edges_size_type boost::graph::distributed::hohberg_biconnected_components(const Graph & g,ComponentMap component)
```

AST · строки 1117–1124

```
1119 Операция — typedef typename graph_traits<Graph>::vertex_descriptor vertex_descriptor;
1120 Объявляет — std::vector<vertex_descriptor> parents(num_vertices(g));
1121 Возвращает hohberg_biconnected_components (g, component, make_iterator_property_map(parents.begin(), get(vertex_index, g)))
```

<a id="sym-1661893"></a>

## boost::is_local_edge::is_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 47 · function

```
boost::is_local_edge::is_local_edge()
```

AST · строки 47–47

```
47 Инициализирует — : g(0)
47 Пустое тело функции.
```

<a id="sym-1661894"></a>

## boost::is_local_edge::is_local_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 48 · function

```
boost::is_local_edge::is_local_edge(DistributedGraph & g)
```

AST · строки 48–48

```
48 Инициализирует — : g(&g), owner(get(vertex_owner, g))
48 Пустое тело функции.
```

<a id="sym-1661895"></a>

## boost::is_local_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 52 · function

```
result_type boost::is_local_edge::operator ()(const argument_type & e) const
```

AST · строки 52–53

```
53 Возвращает get(owner, source(e, *g)) == get(owner, target(e, *g))
```

<a id="sym-1661896"></a>

## boost::is_local_vertex::is_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 68 · function

```
boost::is_local_vertex::is_local_vertex()
```

AST · строки 68–68

```
68 Инициализирует — : g(0)
68 Пустое тело функции.
```

<a id="sym-1661897"></a>

## boost::is_local_vertex::is_local_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 69 · function

```
boost::is_local_vertex::is_local_vertex(DistributedGraph & g)
```

AST · строки 69–69

```
69 Инициализирует — : g(&g), owner(get(vertex_owner, g))
69 Пустое тело функции.
```

<a id="sym-1661898"></a>

## boost::is_local_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 73 · function

```
result_type boost::is_local_vertex::operator ()(const argument_type & v) const
```

AST · строки 73–76

```
75 Возвращает get(owner, v) == process_id(process_group(*g))
```

<a id="sym-1661899"></a>

## boost::local_subgraph::local_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 114 · function

```
boost::local_subgraph::local_subgraph(DistributedGraph & g)
```

AST · строки 114–120

```
115 Инициализирует — : inherited(g, is_local_edge<DistributedGraph>(g), is_local_vertex<DistributedGraph>(g)), g(g)
119 Пустое тело функции.
```

<a id="sym-1661900"></a>

## boost::local_subgraph::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 126 · function

```
process_group_type & boost::local_subgraph::process_group()
```

Границы Ctags · строки 126–130

```
128 Объявляет — using boost::graph::parallel::process_group;
129 Возвращает process_group(g)
```

<a id="sym-1661901"></a>

## boost::local_subgraph::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 131 · function

```
const process_group_type & boost::local_subgraph::process_group() const
```

Границы Ctags · строки 131–135

```
133 Объявляет — using boost::graph::parallel::process_group;
134 Возвращает boost::graph::parallel::process_group(g)
```

<a id="sym-1661902"></a>

## boost::local_subgraph::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 137 · function

```
DistributedGraph & boost::local_subgraph::base()
```

Границы Ctags · строки 137–137

```
137 Возвращает g
```

<a id="sym-1661903"></a>

## boost::local_subgraph::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 138 · function

```
const DistributedGraph & boost::local_subgraph::base() const
```

Границы Ctags · строки 138–138

```
138 Возвращает g
```

<a id="sym-1661904"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 159 · function

```
property_map<local_subgraph<DistributedGraph>,PropertyTag>::type boost::get(PropertyTag p,local_subgraph<DistributedGraph> & g)
```

AST · строки 159–160

```
160 Возвращает get(p, g.base())
```

<a id="sym-1661905"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 165 · function

```
property_map<local_subgraph<DistributedGraph>,PropertyTag>::const_type boost::get(PropertyTag p,const local_subgraph<DistributedGraph> & g)
```

AST · строки 165–166

```
166 Возвращает get(p, g.base())
```

<a id="sym-1661906"></a>

## boost::make_local_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/local_subgraph.hpp, строка 170 · function

```
local_subgraph<DistributedGraph> boost::make_local_subgraph(DistributedGraph & g)
```

AST · строки 170–171

```
171 Возвращает local_subgraph<DistributedGraph>(g)
```

<a id="sym-1661907"></a>

## boost::graph::distributed::mpi_process_group::message_header::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 98 · function

```
void boost::graph::distributed::mpi_process_group::message_header::serialize(Archive & ar,int)
```

AST · строки 98–101

```
100 Операция — ar & source & tag & offset & bytes
```

<a id="sym-1661908"></a>

## boost::graph::distributed::mpi_process_group::outgoing_messages::outgoing_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 112 · function

```
boost::graph::distributed::mpi_process_group::outgoing_messages::outgoing_messages()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1661909"></a>

## boost::graph::distributed::mpi_process_group::outgoing_messages::~outgoing_messages

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 113 · function

```
boost::graph::distributed::mpi_process_group::outgoing_messages::~outgoing_messages()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1661910"></a>

## boost::graph::distributed::mpi_process_group::outgoing_messages::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 119 · function

```
void boost::graph::distributed::mpi_process_group::outgoing_messages::serialize(Archive & ar,int)
```

AST · строки 119–122

```
121 Операция — ar & headers & buffer
```

<a id="sym-1661911"></a>

## boost::graph::distributed::mpi_process_group::outgoing_messages::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 124 · function

```
void boost::graph::distributed::mpi_process_group::outgoing_messages::swap(outgoing_messages & x)
```

AST · строки 124–128

```
126 Вызывает headers.swap(x.headers)
127 Вызывает buffer.swap(x.buffer)
```

<a id="sym-1661912"></a>

## boost::graph::distributed::mpi_process_group::trigger_base::trigger_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 139 · function

```
boost::graph::distributed::mpi_process_group::trigger_base::trigger_base(int tag)
```

AST · строки 139–139

```
139 Инициализирует — : tag_(tag)
139 Пустое тело функции.
```

<a id="sym-1661913"></a>

## boost::graph::distributed::mpi_process_group::trigger_base::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 142 · function

```
int boost::graph::distributed::mpi_process_group::trigger_base::tag() const
```

AST · строки 142–142

```
142 Возвращает tag_
```

<a id="sym-1661914"></a>

## boost::graph::distributed::mpi_process_group::trigger_base::~trigger_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 144 · function

```
boost::graph::distributed::mpi_process_group::trigger_base::~trigger_base()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1661915"></a>

## boost::graph::distributed::mpi_process_group::trigger_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 155 · prototype

```
void boost::graph::distributed::mpi_process_group::trigger_base::receive(mpi_process_group const & pg,int source,int tag,trigger_receive_context context,int block=-1) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1661916"></a>

## boost::graph::distributed::mpi_process_group::trigger_launcher::trigger_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 172 · function

```
boost::graph::distributed::mpi_process_group::trigger_launcher::trigger_launcher(mpi_process_group & self,int tag,const Handler & handler)
```

AST · строки 172–175

```
174 Инициализирует — : trigger_base(tag), self(self), handler(handler)
175 Пустое тело функции.
```

<a id="sym-1661917"></a>

## boost::graph::distributed::mpi_process_group::trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 178 · prototype

```
void boost::graph::distributed::mpi_process_group::trigger_launcher::receive(mpi_process_group const & pg,int source,int tag,trigger_receive_context context,int block=-1) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661724)

<a id="sym-1661918"></a>

## boost::graph::distributed::mpi_process_group::reply_trigger_launcher::reply_trigger_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 195 · function

```
boost::graph::distributed::mpi_process_group::reply_trigger_launcher::reply_trigger_launcher(mpi_process_group & self,int tag,const Handler & handler)
```

AST · строки 195–198

```
197 Инициализирует — : trigger_base(tag), self(self), handler(handler)
198 Пустое тело функции.
```

<a id="sym-1661919"></a>

## boost::graph::distributed::mpi_process_group::reply_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 201 · prototype

```
void boost::graph::distributed::mpi_process_group::reply_trigger_launcher::receive(mpi_process_group const & pg,int source,int tag,trigger_receive_context context,int block=-1) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661725)

<a id="sym-1661920"></a>

## boost::graph::distributed::mpi_process_group::global_trigger_launcher::global_trigger_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 213 · function

```
boost::graph::distributed::mpi_process_group::global_trigger_launcher::global_trigger_launcher(mpi_process_group & self,int tag,const Handler & handler)
```

AST · строки 213–217

```
215 Инициализирует — : trigger_base(tag), handler(handler)
216 Пустое тело функции.
```

<a id="sym-1661921"></a>

## boost::graph::distributed::mpi_process_group::global_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 220 · prototype

```
void boost::graph::distributed::mpi_process_group::global_trigger_launcher::receive(mpi_process_group const & pg,int source,int tag,trigger_receive_context context,int block=-1) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661726)

<a id="sym-1661922"></a>

## boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::global_irecv_trigger_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 233 · function

```
boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::global_irecv_trigger_launcher(mpi_process_group & self,int tag,const Handler & handler,int sz)
```

AST · строки 233–238

```
235 Инициализирует — : trigger_base(tag), handler(handler), buffer_size(sz)
237 Вызывает prepare_receive(self,tag)
```

<a id="sym-1661923"></a>

## boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 241 · prototype

```
void boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::receive(mpi_process_group const & pg,int source,int tag,trigger_receive_context context,int block=-1) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661727)

<a id="sym-1661924"></a>

## boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::prepare_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 245 · prototype

```
void boost::graph::distributed::mpi_process_group::global_irecv_trigger_launcher::prepare_receive(mpi_process_group const & pg,int tag,bool force=false) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661728)

<a id="sym-1661925"></a>

## boost::graph::distributed::mpi_process_group::mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 258 · prototype

```
boost::graph::distributed::mpi_process_group::mpi_process_group(communicator_type parent_comm=communicator_type ())
```

Комментарий исходника

```
Construct a new BSP process group from an MPI communicator. The
MPI communicator will be duplicated to create a new communicator
for this process group to use.
```

<a id="sym-1661926"></a>

## boost::graph::distributed::mpi_process_group::mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 271 · prototype

```
boost::graph::distributed::mpi_process_group::mpi_process_group(std::size_t num_headers,std::size_t buffer_size,communicator_type parent_comm=communicator_type ())
```

Комментарий исходника

```
Construct a new BSP process group from an MPI communicator. The
MPI communicator will be duplicated to create a new communicator
for this process group to use. This constructor allows to tune the
size of message batches.
   
  @param num_headers The maximum number of headers in a message batch

  @param buffer_size The maximum size of the message buffer in a batch.
```

<a id="sym-1661927"></a>

## boost::graph::distributed::mpi_process_group::mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 292 · prototype

```
boost::graph::distributed::mpi_process_group::mpi_process_group(const mpi_process_group & other,const receiver_type & handler,bool out_of_band_receive=false)
```

Комментарий исходника

```
Construct a copy of the BSP process group for a new distributed
data structure. This data structure will synchronize with all
other members of the process group's equivalence class (including
@p other), but will have its own set of tags. 

  @param other The process group that this new process group will
  be based on, using a different set of tags within the same
  communication and synchronization space.

  @param handler A message handler that will be passed (source,
  tag) pairs for each message received by this data
  structure. The handler is expected to receive the messages
  immediately. The handler can be changed after-the-fact by
  calling @c replace_handler.

  @param out_of_band_receive An anachronism. TODO: remove this.
```

<a id="sym-1661928"></a>

## boost::graph::distributed::mpi_process_group::mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 302 · prototype

```
boost::graph::distributed::mpi_process_group::mpi_process_group(const mpi_process_group & other,attach_distributed_object,bool out_of_band_receive=false)
```

Комментарий исходника

```
Construct a copy of the BSP process group for a new distributed
data structure. This data structure will synchronize with all
other members of the process group's equivalence class (including
@p other), but will have its own set of tags.
```

<a id="sym-1661929"></a>

## boost::graph::distributed::mpi_process_group::mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 310 · function

```
boost::graph::distributed::mpi_process_group::mpi_process_group(create_empty)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1661930"></a>

## boost::graph::distributed::mpi_process_group::~mpi_process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 315 · prototype

```
boost::graph::distributed::mpi_process_group::~mpi_process_group()
```

Комментарий исходника

```
Destroys this copy of the process group.
```

<a id="sym-1661931"></a>

## boost::graph::distributed::mpi_process_group::replace_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 323 · prototype

```
void boost::graph::distributed::mpi_process_group::replace_handler(const receiver_type & handler,bool out_of_band_receive=false)
```

Комментарий исходника

```
Replace the current message handler with a new message handler.

@param handle The new message handler.
@param out_of_band_receive An anachronism: remove this
```

<a id="sym-1661932"></a>

## boost::graph::distributed::mpi_process_group::make_distributed_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 331 · prototype

```
void boost::graph::distributed::mpi_process_group::make_distributed_object()
```

Комментарий исходника

```
Turns this process group into the process group for a new
distributed data structure or object, allocating its own tag
block.
```

<a id="sym-1661933"></a>

## boost::graph::distributed::mpi_process_group::replace_on_synchronize_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 337 · prototype

```
void boost::graph::distributed::mpi_process_group::replace_on_synchronize_handler(const on_synchronize_event_type & handler=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661934"></a>

## boost::graph::distributed::mpi_process_group::my_block_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 344 · function

```
int boost::graph::distributed::mpi_process_group::my_block_number() const
```

AST · строки 344–344

```
344 Возвращает block_num? *block_num : 0
```

<a id="sym-1661935"></a>

## boost::graph::distributed::mpi_process_group::encode_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 350 · function

```
int boost::graph::distributed::mpi_process_group::encode_tag(int block_num,int tag) const
```

AST · строки 350–351

```
351 Возвращает block_num * max_tags + tag
```

<a id="sym-1661936"></a>

## boost::graph::distributed::mpi_process_group::decode_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 356 · function

```
std::pair<int,int> boost::graph::distributed::mpi_process_group::decode_tag(int encoded_tag) const
```

Возвращает результат std::make_pair с аргументами encoded_tag / max_tags, encoded_tag % max_tags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–357

```
357 Возвращает std::make_pair(encoded_tag / max_tags, encoded_tag % max_tags)
```

<a id="sym-1661937"></a>

## boost::graph::distributed::mpi_process_group::allocate_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 368 · prototype

```
int boost::graph::distributed::mpi_process_group::allocate_block(bool out_of_band_receive=false)
```

Комментарий исходника

```
Allocate a block of tags for this instance. The block should not
have been allocated already, e.g., my_block_number() ==
0. Returns the newly-allocated block number.
```

<a id="sym-1661938"></a>

## boost::graph::distributed::mpi_process_group::maybe_emit_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 373 · prototype

```
bool boost::graph::distributed::mpi_process_group::maybe_emit_receive(int process,int encoded_tag) const
```

Комментарий исходника

```
Potentially emit a receive event out of band. Returns true if an event 
 was actually sent, false otherwise.
```

<a id="sym-1661939"></a>

## boost::graph::distributed::mpi_process_group::emit_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 378 · prototype

```
bool boost::graph::distributed::mpi_process_group::emit_receive(int process,int encoded_tag) const
```

Комментарий исходника

```
Emit a receive event. Returns true if an event was actually
sent, false otherwise.
```

<a id="sym-1661940"></a>

## boost::graph::distributed::mpi_process_group::emit_on_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 381 · prototype

```
void boost::graph::distributed::mpi_process_group::emit_on_synchronize() const
```

Комментарий исходника

```
Emit an on-synchronize event to all block handlers.
```

<a id="sym-1661941"></a>

## boost::graph::distributed::mpi_process_group::get_receiver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 385 · prototype

```
Receiver * boost::graph::distributed::mpi_process_group::get_receiver()
```

[Разбор связанной реализации](symbols-1662.md#sym-1661740)

Комментарий исходника

```
Retrieve a reference to the stored receiver in this block.
```

<a id="sym-1661942"></a>

## boost::graph::distributed::mpi_process_group::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 389 · prototype

```
void boost::graph::distributed::mpi_process_group::send_impl(int dest,int tag,const T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661708)

<a id="sym-1661943"></a>

## boost::graph::distributed::mpi_process_group::send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 394 · prototype

```
void boost::graph::distributed::mpi_process_group::send_impl(int dest,int tag,const T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661709)

<a id="sym-1661944"></a>

## boost::graph::distributed::mpi_process_group::array_send_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 399 · prototype

```
disable_if<boost::mpi::is_mpi_datatype<T>,void>::type boost::graph::distributed::mpi_process_group::array_send_impl(int dest,int tag,const T values[],std::size_t n) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661712)

<a id="sym-1661945"></a>

## boost::graph::distributed::mpi_process_group::receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 403 · prototype

```
bool boost::graph::distributed::mpi_process_group::receive_impl(int source,int tag,T & value,mpl::true_) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661715)

<a id="sym-1661946"></a>

## boost::graph::distributed::mpi_process_group::receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 408 · prototype

```
bool boost::graph::distributed::mpi_process_group::receive_impl(int source,int tag,T & value,mpl::false_) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661716)

<a id="sym-1661947"></a>

## boost::graph::distributed::mpi_process_group::array_receive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 414 · prototype

```
disable_if<boost::mpi::is_mpi_datatype<T>,bool>::type boost::graph::distributed::mpi_process_group::array_receive_impl(int source,int tag,T * values,std::size_t & n) const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661717)

<a id="sym-1661948"></a>

## boost::graph::distributed::mpi_process_group::probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 416 · prototype

```
optional<std::pair<mpi_process_group::process_id_type,int>> boost::graph::distributed::mpi_process_group::probe() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661949"></a>

## boost::graph::distributed::mpi_process_group::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 418 · prototype

```
void boost::graph::distributed::mpi_process_group::synchronize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661950"></a>

## boost::graph::distributed::mpi_process_group::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 420 · function

```
boost::graph::distributed::mpi_process_group::operator bool()
```

Возвращает результат bool с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 420–420

```
420 Возвращает bool(impl_)
```

<a id="sym-1661951"></a>

## boost::graph::distributed::mpi_process_group::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 422 · prototype

```
mpi_process_group boost::graph::distributed::mpi_process_group::base() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661952"></a>

## boost::graph::distributed::mpi_process_group::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 435 · prototype

```
void boost::graph::distributed::mpi_process_group::trigger(int tag,const Handler & handler)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661718)

Комментарий исходника

```
Create a new trigger for a specific message tag. Triggers handle
out-of-band messaging, and the handler itself will be called
whenever a message is available. The handler itself accepts four
arguments: the source of the message, the message tag (which will
be the same as @p tag), the message data (of type @c Type), and a
boolean flag that states whether the message was received
out-of-band. The last will be @c true for out-of-band receives,
or @c false for receives at the end of a synchronization step.
```

<a id="sym-1661953"></a>

## boost::graph::distributed::mpi_process_group::trigger_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 451 · prototype

```
void boost::graph::distributed::mpi_process_group::trigger_with_reply(int tag,const Handler & handler)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661719)

Комментарий исходника

```
Create a new trigger for a specific message tag, along with a way
to send a reply with data back to the sender. Triggers handle
out-of-band messaging, and the handler itself will be called
whenever a message is available. The handler itself accepts four
arguments: the source of the message, the message tag (which will
be the same as @p tag), the message data (of type @c Type), and a
boolean flag that states whether the message was received
out-of-band. The last will be @c true for out-of-band receives,
or @c false for receives at the end of a synchronization
step. The handler also returns a value, which will be routed back
to the sender.
```

<a id="sym-1661954"></a>

## boost::graph::distributed::mpi_process_group::global_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 454 · prototype

```
void boost::graph::distributed::mpi_process_group::global_trigger(int tag,const Handler & handler,std::size_t buffer_size=0)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661720)

<a id="sym-1661955"></a>

## boost::graph::distributed::mpi_process_group::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 473 · prototype

```
optional<std::pair<int,int>> boost::graph::distributed::mpi_process_group::poll(bool wait=false,int block=-1,bool synchronizing=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661956"></a>

## boost::graph::distributed::mpi_process_group::trigger_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 484 · prototype

```
trigger_receive_context boost::graph::distributed::mpi_process_group::trigger_context() const
```

[Разбор связанной реализации](symbols-1662.md#sym-1661707)

Комментарий исходника

```
Determines the context of the trigger currently executing. If
multiple triggers are executing (recursively), then the context
for the most deeply nested trigger will be returned. If no
triggers are executing, returns @c trc_none. This might be used,
for example, to determine whether a reply to a message should
itself be sent out-of-band or whether it can go via the normal,
slower communication route.
```

<a id="sym-1661957"></a>

## boost::graph::distributed::mpi_process_group::receive_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 487 · prototype

```
void boost::graph::distributed::mpi_process_group::receive_batch(process_id_type source,outgoing_messages & batch) const
```

Комментарий исходника

```
INTERNAL ONLY
```

<a id="sym-1661958"></a>

## boost::graph::distributed::mpi_process_group::actual_communicator_and_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 494 · prototype

```
std::pair<boost::mpi::communicator,int> boost::graph::distributed::mpi_process_group::actual_communicator_and_tag(int tag,int block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661959"></a>

## boost::graph::distributed::mpi_process_group::set_message_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 498 · prototype

```
void boost::graph::distributed::mpi_process_group::set_message_buffer_size(std::size_t s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661960"></a>

## boost::graph::distributed::mpi_process_group::message_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 502 · prototype

```
std::size_t boost::graph::distributed::mpi_process_group::message_buffer_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1661961"></a>

## boost::graph::distributed::mpi_process_group::install_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 507 · prototype

```
void boost::graph::distributed::mpi_process_group::install_trigger(int tag,int block,shared_ptr<trigger_base> const & launcher)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 460](symbols-1662.md#sym-1661718) · [строка 468](symbols-1662.md#sym-1661719) · [строка 477](symbols-1662.md#sym-1661720)

<a id="sym-1661962"></a>

## boost::graph::distributed::mpi_process_group::poll_requests

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 510 · prototype

```
void boost::graph::distributed::mpi_process_group::poll_requests(int block=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661963"></a>

## boost::graph::distributed::mpi_process_group::maybe_send_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 514 · prototype

```
void boost::graph::distributed::mpi_process_group::maybe_send_batch(process_id_type dest) const
```

Комментарий исходника

```
send a batch if the buffer is full now or would get full
```

<a id="sym-1661964"></a>

## boost::graph::distributed::mpi_process_group::send_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 517 · prototype

```
void boost::graph::distributed::mpi_process_group::send_batch(process_id_type dest,outgoing_messages & batch) const
```

Комментарий исходника

```
actually send a batch
```

<a id="sym-1661965"></a>

## boost::graph::distributed::mpi_process_group::send_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 518 · prototype

```
void boost::graph::distributed::mpi_process_group::send_batch(process_id_type dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661966"></a>

## boost::graph::distributed::mpi_process_group::pack_headers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 520 · prototype

```
void boost::graph::distributed::mpi_process_group::pack_headers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661967"></a>

## boost::graph::distributed::mpi_process_group::process_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 527 · prototype

```
void boost::graph::distributed::mpi_process_group::process_batch(process_id_type source) const
```

Комментарий исходника

```
Process a batch of incoming messages immediately.

@param source         the source of these messages
```

<a id="sym-1661968"></a>

## boost::graph::distributed::mpi_process_group::receive_batch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 528 · prototype

```
void boost::graph::distributed::mpi_process_group::receive_batch(boost::mpi::status & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1661969"></a>

## boost::graph::distributed::mpi_process_group::block_type::block_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 556 · function

```
boost::graph::distributed::mpi_process_group::block_type::block_type()
```

AST · строки 556–556

```
556 Пустое тело функции.
```

<a id="sym-1661970"></a>

## boost::graph::distributed::process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 618 · function

```
mpi_process_group::process_id_type boost::graph::distributed::process_id(const mpi_process_group & pg)
```

AST · строки 618–619

```
619 Возвращает pg.rank
```

<a id="sym-1661971"></a>

## boost::graph::distributed::num_processes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 622 · function

```
mpi_process_group::process_size_type boost::graph::distributed::num_processes(const mpi_process_group & pg)
```

AST · строки 622–623

```
623 Возвращает pg.size
```

<a id="sym-1661972"></a>

## boost::graph::distributed::communicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 625 · prototype

```
mpi_process_group::communicator_type boost::graph::distributed::communicator(const mpi_process_group & pg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661973"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 629 · prototype

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T & value)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661710)

<a id="sym-1661974"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 634 · prototype

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661714)

<a id="sym-1661975"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 639 · function

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,T * first,T * last)
```

Передаёт управление send с аргументами pg, dest, tag, first, last - first. Сам вызов записан как отдельная инструкция.

AST · строки 639–641

```
641 Вызывает send(pg, dest, tag, first, last - first)
```

<a id="sym-1661976"></a>

## boost::graph::distributed::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 645 · function

```
void boost::graph::distributed::send(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T * first,const T * last)
```

Передаёт управление send с аргументами pg, dest, tag, first, last - first. Сам вызов записан как отдельная инструкция.

AST · строки 645–647

```
647 Вызывает send(pg, dest, tag, first, last - first)
```

<a id="sym-1661977"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 651 · prototype

```
mpi_process_group::process_id_type boost::graph::distributed::receive(const mpi_process_group & pg,int tag,T & value)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661729)

<a id="sym-1661978"></a>

## boost::graph::distributed::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 655 · prototype

```
mpi_process_group::process_id_type boost::graph::distributed::receive(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661732)

<a id="sym-1661979"></a>

## boost::graph::distributed::probe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 659 · prototype

```
optional<std::pair<mpi_process_group::process_id_type,int>> boost::graph::distributed::probe(const mpi_process_group & pg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661980"></a>

## boost::graph::distributed::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 661 · prototype

```
void boost::graph::distributed::synchronize(const mpi_process_group & pg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 218](symbols-1662.md#sym-1661418) · [строка 708](symbols-1662.md#sym-1661588) · [строка 362](symbols-1662.md#sym-1661606) · [строка 678](symbols-1662.md#sym-1661654)

<a id="sym-1661981"></a>

## boost::graph::distributed::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 665 · prototype

```
T * boost::graph::distributed::all_reduce(const mpi_process_group & pg,T * first,T * last,T * out,BinaryOperation bin_op)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661735)

<a id="sym-1661982"></a>

## boost::graph::distributed::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 670 · prototype

```
T * boost::graph::distributed::scan(const mpi_process_group & pg,T * first,T * last,T * out,BinaryOperation bin_op)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661737)

<a id="sym-1661983"></a>

## boost::graph::distributed::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 675 · prototype

```
void boost::graph::distributed::all_gather(const mpi_process_group & pg,InputIterator first,InputIterator last,std::vector<T> & out)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661738)

<a id="sym-1661984"></a>

## boost::graph::distributed::process_subgroup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 680 · prototype

```
mpi_process_group boost::graph::distributed::process_subgroup(const mpi_process_group & pg,InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661739)

<a id="sym-1661985"></a>

## boost::graph::distributed::broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 685 · prototype

```
void boost::graph::distributed::broadcast(const mpi_process_group & pg,T & val,mpi_process_group::process_id_type root)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661736)

<a id="sym-1661986"></a>

## boost::graph::distributed::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 691 · function

```
void boost::graph::distributed::swap(mpi_process_group::outgoing_messages & x,mpi_process_group::outgoing_messages & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 691–695

```
694 Вызывает x.swap(y)
```

<a id="sym-1661987"></a>

## boost::graph::distributed::send_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 704 · function

```
enable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::send_oob(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T & value,int block=-1)
```

AST · строки 704–730

```
707 Объявляет — using boost::mpi::get_mpi_datatype;
711 Объявляет — std::pair<boost::mpi::communicator, int> actual = pg.actual_communicator_and_tag(tag, block);
714 Ветка препроцессора — #ifdef SEND_OOB_BSEND
715   Если (mpi_process_group::message_buffer_size())
716     Вызывает MPI_Bsend(const_cast<T*>(&value), 1, get_mpi_datatype<T>(value), dest, actual.second, actual.first)
718     Завершает вызов без значения
721 Объявляет — MPI_Request request;
722 Вызывает MPI_Isend(const_cast<T*>(&value), 1, get_mpi_datatype<T>(value), dest, actual.second, actual.first, &request)
725 Объявляет — int done=0;
726 Тело цикла — do
727   Вызывает pg.poll()
728   Вызывает MPI_Test(&request,&done,MPI_STATUS_IGNORE)
726 Условие продолжения — (!done)
```

<a id="sym-1661988"></a>

## boost::graph::distributed::send_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 734 · function

```
disable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::send_oob(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const T & value,int block=-1)
```

AST · строки 734–766

```
737 Объявляет — using boost::mpi::packed_oarchive;
741 Объявляет — std::pair<boost::mpi::communicator, int> actual = pg.actual_communicator_and_tag(tag, block);
745 Объявляет — packed_oarchive out(actual.first);
746 Операция — out << value
747 Объявляет — std::size_t size = out.size();
750 Ветка препроцессора — #ifdef SEND_OOB_BSEND
751   Если (mpi_process_group::message_buffer_size())
752     Вызывает MPI_Bsend(const_cast<void*>(out.address()), size, MPI_PACKED, dest, actual.second, actual.first)
754     Завершает вызов без значения
757 Объявляет — MPI_Request request;
758 Вызывает MPI_Isend(const_cast<void*>(out.address()), size, MPI_PACKED, dest, actual.second, actual.first, &request)
761 Объявляет — int done=0;
762 Тело цикла — do
763   Вызывает pg.poll()
764   Вызывает MPI_Test(&request,&done,MPI_STATUS_IGNORE)
762 Условие продолжения — (!done)
```

<a id="sym-1661989"></a>

## boost::graph::distributed::receive_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 770 · prototype

```
enable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::receive_oob(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value,int block=-1)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661741)

<a id="sym-1661990"></a>

## boost::graph::distributed::receive_oob

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 775 · prototype

```
disable_if<boost::mpi::is_mpi_datatype<T>>::type boost::graph::distributed::receive_oob(const mpi_process_group & pg,mpi_process_group::process_id_type source,int tag,T & value,int block=-1)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661742)

<a id="sym-1661991"></a>

## boost::graph::distributed::send_oob_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 780 · prototype

```
enable_if<boost::mpi::is_mpi_datatype<ReplyT>>::type boost::graph::distributed::send_oob_with_reply(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const SendT & send_value,ReplyT & reply_value,int block=-1)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661743)

<a id="sym-1661992"></a>

## boost::graph::distributed::send_oob_with_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/mpi_process_group.hpp, строка 787 · prototype

```
disable_if<boost::mpi::is_mpi_datatype<ReplyT>>::type boost::graph::distributed::send_oob_with_reply(const mpi_process_group & pg,mpi_process_group::process_id_type dest,int tag,const SendT & send_value,ReplyT & reply_value,int block=-1)
```

[Разбор связанной реализации](symbols-1662.md#sym-1661744)

<a id="sym-1661993"></a>

## boost::graph::distributed::hashed_distribution::hashed_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 39 · function

```
boost::graph::distributed::hashed_distribution::hashed_distribution(const ProcessGroup & pg,std::size_t=0)
```

AST · строки 39–40

```
40 Инициализирует — : n(num_processes(pg))
40 Пустое тело функции.
```

<a id="sym-1661994"></a>

## boost::graph::distributed::hashed_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 42 · function

```
int boost::graph::distributed::hashed_distribution::operator ()(const T & value) const
```

AST · строки 42–45

```
44 Возвращает hasher(value) % n
```

<a id="sym-1661995"></a>

## boost::graph::distributed::named_graph::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 246 · prototype

```
boost::graph::distributed::named_graph::named_graph(const process_group_type & pg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661996"></a>

## boost::graph::distributed::named_graph::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 248 · prototype

```
boost::graph::distributed::named_graph::named_graph(const process_group_type & pg,const base_distribution_type & distribution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1661997"></a>

## boost::graph::distributed::named_graph::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 251 · prototype

```
void boost::graph::distributed::named_graph::setup_triggers()
```

Комментарий исходника

```
Set up triggers, but only for the BSP process group
```

<a id="sym-1661998"></a>

## boost::graph::distributed::named_graph::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 254 · function

```
Graph & boost::graph::distributed::named_graph::derived()
```

Границы Ctags · строки 254–254

```
254 Возвращает static_cast<Graph&>(*this)
```

<a id="sym-1661999"></a>

## boost::graph::distributed::named_graph::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 255 · function

```
const Graph & boost::graph::distributed::named_graph::derived() const
```

Границы Ctags · строки 255–255

```
255 Возвращает static_cast<const Graph&>(*this)
```

<a id="sym-1662000"></a>

## boost::graph::distributed::named_graph::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/distributed/named_graph.hpp, строка 258 · function

```
process_group_type & boost::graph::distributed::named_graph::process_group()
```

Границы Ctags · строки 258–258

```
258 Возвращает process_group_
```

