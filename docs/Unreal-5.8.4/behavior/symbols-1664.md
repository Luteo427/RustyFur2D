# Записи 1663001–1664000

[По модулям](README.md) · [Предыдущий том](symbols-1663.md) · [Следующий том](symbols-1665.md)

<a id="sym-1663001"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 515 · function

```
std::pair<typename graph_traits<leda::GRAPH<vtype,etype>>::edge_descriptor,bool> boost::add_edge(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor v,leda::GRAPH<vtype,etype> & g)
```

AST · строки 515–521

```
520 Возвращает std::make_pair(g.new_edge(u, v), true)
```

<a id="sym-1663002"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 527 · function

```
std::pair<typename graph_traits<leda::GRAPH<vtype,etype>>::edge_descriptor,bool> boost::add_edge(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor v,const etype & et,leda::GRAPH<vtype,etype> & g)
```

AST · строки 527–533

```
532 Возвращает std::make_pair(g.new_edge(u, v, et), true)
```

<a id="sym-1663003"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 536 · function

```
void boost::remove_edge(typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor u,typename graph_traits<leda::GRAPH<vtype,etype>>::vertex_descriptor v,leda::GRAPH<vtype,etype> & g)
```

AST · строки 536–546

```
541 Объявляет — typename graph_traits< leda::GRAPH< vtype, etype > >::out_edge_iterator i, iend;
543 Цикл — for (boost::tie(i, iend) = out_edges(u, g); i != iend; ++i)
544   Если (target(*i, g) == v)
545     Вызывает g.del_edge(*i)
```

<a id="sym-1663004"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 549 · function

```
void boost::remove_edge(typename graph_traits<leda::GRAPH<vtype,etype>>::edge_descriptor e,leda::GRAPH<vtype,etype> & g)
```

Передаёт управление g.del_edge с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 549–554

```
553 Вызывает g.del_edge(e)
```

<a id="sym-1663005"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 559 · function

```
graph_traits<leda::graph>::vertex_descriptor boost::source(graph_traits<leda::graph>::edge_descriptor e,const leda::graph & g)
```

Возвращает результат source с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–563

```
562 Возвращает source(e)
```

<a id="sym-1663006"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 565 · function

```
graph_traits<leda::graph>::vertex_descriptor boost::target(graph_traits<leda::graph>::edge_descriptor e,const leda::graph & g)
```

Возвращает результат target с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–569

```
568 Возвращает target(e)
```

<a id="sym-1663007"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 573 · function

```
std::pair<graph_traits<leda::graph>::vertex_iterator,graph_traits<leda::graph>::vertex_iterator> boost::vertices(const leda::graph & g)
```

AST · строки 573–577

```
575 Операция — typedef graph_traits< leda::graph >::vertex_iterator Iter;
576 Возвращает std::make_pair(Iter(g.first_node(), &g), Iter(0, &g))
```

<a id="sym-1663008"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 581 · function

```
std::pair<graph_traits<leda::graph>::edge_iterator,graph_traits<leda::graph>::edge_iterator> boost::edges(const leda::graph & g)
```

AST · строки 581–585

```
583 Операция — typedef graph_traits< leda::graph >::edge_iterator Iter;
584 Возвращает std::make_pair(Iter(g.first_edge(), &g), Iter(0, &g))
```

<a id="sym-1663009"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 589 · function

```
std::pair<graph_traits<leda::graph>::out_edge_iterator,graph_traits<leda::graph>::out_edge_iterator> boost::out_edges(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

AST · строки 589–594

```
592 Операция — typedef graph_traits< leda::graph >::out_edge_iterator Iter;
593 Возвращает std::make_pair(Iter(g.first_adj_edge(u), &g), Iter(0, &g))
```

<a id="sym-1663010"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 598 · function

```
std::pair<graph_traits<leda::graph>::in_edge_iterator,graph_traits<leda::graph>::in_edge_iterator> boost::in_edges(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

AST · строки 598–602

```
600 Операция — typedef graph_traits< leda::graph >::in_edge_iterator Iter;
601 Возвращает std::make_pair(Iter(g.first_in_edge(u), &g), Iter(0, &g))
```

<a id="sym-1663011"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 606 · function

```
std::pair<graph_traits<leda::graph>::adjacency_iterator,graph_traits<leda::graph>::adjacency_iterator> boost::adjacent_vertices(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

AST · строки 606–611

```
609 Операция — typedef graph_traits< leda::graph >::adjacency_iterator Iter;
610 Возвращает std::make_pair(Iter(g.first_adj_edge(u), &g), Iter(0, &g))
```

<a id="sym-1663012"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 613 · function

```
graph_traits<leda::graph>::vertices_size_type boost::num_vertices(const leda::graph & g)
```

Возвращает результат g.number_of_nodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–617

```
616 Возвращает g.number_of_nodes()
```

<a id="sym-1663013"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 619 · function

```
graph_traits<leda::graph>::edges_size_type boost::num_edges(const leda::graph & g)
```

Возвращает результат g.number_of_edges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает g.number_of_edges()
```

<a id="sym-1663014"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 624 · function

```
graph_traits<leda::graph>::degree_size_type boost::out_degree(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

Возвращает результат g.outdeg с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–628

```
627 Возвращает g.outdeg(u)
```

<a id="sym-1663015"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 630 · function

```
graph_traits<leda::graph>::degree_size_type boost::in_degree(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

Возвращает результат g.indeg с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–634

```
633 Возвращает g.indeg(u)
```

<a id="sym-1663016"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 636 · function

```
graph_traits<leda::graph>::degree_size_type boost::degree(graph_traits<leda::graph>::vertex_descriptor u,const leda::graph & g)
```

AST · строки 636–640

```
639 Возвращает g.outdeg(u) + g.indeg(u)
```

<a id="sym-1663017"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 642 · function

```
graph_traits<leda::graph>::vertex_descriptor boost::add_vertex(leda::graph & g)
```

Возвращает результат g.new_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–645

```
644 Возвращает g.new_node()
```

<a id="sym-1663018"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 647 · function

```
void boost::remove_edge(graph_traits<leda::graph>::vertex_descriptor u,graph_traits<leda::graph>::vertex_descriptor v,leda::graph & g)
```

AST · строки 647–654

```
650 Объявляет — graph_traits< leda::graph >::out_edge_iterator i, iend;
651 Цикл — for (boost::tie(i, iend) = out_edges(u, g); i != iend; ++i)
652   Если (target(*i, g) == v)
653     Вызывает g.del_edge(*i)
```

<a id="sym-1663019"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 656 · function

```
void boost::remove_edge(graph_traits<leda::graph>::edge_descriptor e,leda::graph & g)
```

Передаёт управление g.del_edge с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает g.del_edge(e)
```

<a id="sym-1663020"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 661 · function

```
void boost::clear_vertex(graph_traits<leda::graph>::vertex_descriptor u,leda::graph & g)
```

AST · строки 661–671

```
664 Объявляет — graph_traits< leda::graph >::out_edge_iterator ei, ei_end;
665 Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ei++)
666   Вызывает remove_edge(*ei, g)
668 Объявляет — graph_traits< leda::graph >::in_edge_iterator iei, iei_end;
669 Цикл — for (boost::tie(iei, iei_end) = in_edges(u, g); iei != iei_end; iei++)
670   Вызывает remove_edge(*iei, g)
```

<a id="sym-1663021"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 673 · function

```
void boost::remove_vertex(graph_traits<leda::graph>::vertex_descriptor u,leda::graph & g)
```

Передаёт управление g.del_node с аргументами u. Сам вызов записан как отдельная инструкция.

AST · строки 673–677

```
676 Вызывает g.del_node(u)
```

<a id="sym-1663022"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 679 · function

```
std::pair<graph_traits<leda::graph>::edge_descriptor,bool> boost::add_edge(graph_traits<leda::graph>::vertex_descriptor u,graph_traits<leda::graph>::vertex_descriptor v,leda::graph & g)
```

AST · строки 679–684

```
683 Возвращает std::make_pair(g.new_edge(u, v), true)
```

<a id="sym-1663023"></a>

## boost::leda_graph_id_map::leda_graph_id_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 696 · function

```
boost::leda_graph_id_map::leda_graph_id_map()
```

AST · строки 696–696

```
696 Пустое тело функции.
```

<a id="sym-1663024"></a>

## boost::leda_graph_id_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 697 · function

```
long boost::leda_graph_id_map::operator [](T x) const
```

Возвращает результат x->id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–697

```
697 Возвращает x->id()
```

<a id="sym-1663025"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 700 · function

```
leda_graph_id_map boost::get(vertex_index_t,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат leda_graph_id_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–704

```
703 Возвращает leda_graph_id_map()
```

<a id="sym-1663026"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 706 · function

```
leda_graph_id_map boost::get(edge_index_t,const leda::GRAPH<vtype,etype> & g)
```

Возвращает результат leda_graph_id_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает leda_graph_id_map()
```

<a id="sym-1663027"></a>

## boost::leda_graph_data_map::leda_graph_data_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 741 · function

```
boost::leda_graph_data_map::leda_graph_data_map(GraphPtr g)
```

AST · строки 741–741

```
741 Инициализирует — : m_g(g)
741 Пустое тело функции.
```

<a id="sym-1663028"></a>

## boost::leda_graph_data_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 742 · function

```
DataRef boost::leda_graph_data_map::operator [](NodeOrEdge x) const
```

AST · строки 742–745

```
744 Возвращает (*m_g)[x]
```

<a id="sym-1663029"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 765 · function

```
property_map<leda::GRAPH<vtype,etype>,vertex_all_t>::type boost::get(vertex_all_t,leda::GRAPH<vtype,etype> & g)
```

AST · строки 765–771

```
767 Операция — typedef typename property_map< leda::GRAPH< vtype, etype >, vertex_all_t >::type pmap_type;
770 Возвращает pmap_type(&g)
```

<a id="sym-1663030"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 775 · function

```
property_map<leda::GRAPH<vtype,etype>,vertex_all_t>::const_type boost::get(vertex_all_t,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 775–780

```
777 Операция — typedef typename property_map< leda::GRAPH< vtype, etype >, vertex_all_t >::const_type pmap_type;
779 Возвращает pmap_type(&g)
```

<a id="sym-1663031"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 796 · function

```
property_map<leda::GRAPH<vtype,etype>,edge_all_t>::type boost::get(edge_all_t,leda::GRAPH<vtype,etype> & g)
```

AST · строки 796–802

```
798 Операция — typedef typename property_map< leda::GRAPH< vtype, etype >, edge_all_t >::type pmap_type;
801 Возвращает pmap_type(&g)
```

<a id="sym-1663032"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 806 · function

```
property_map<leda::GRAPH<vtype,etype>,edge_all_t>::const_type boost::get(edge_all_t,const leda::GRAPH<vtype,etype> & g)
```

AST · строки 806–811

```
808 Операция — typedef typename property_map< leda::GRAPH< vtype, etype >, edge_all_t >::const_type pmap_type;
810 Возвращает pmap_type(&g)
```

<a id="sym-1663033"></a>

## boost::leda_node_property_map::leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 824 · function

```
boost::leda_node_property_map::leda_node_property_map(NodeMapPtr a)
```

AST · строки 824–824

```
824 Инициализирует — : m_array(a)
824 Пустое тело функции.
```

<a id="sym-1663034"></a>

## boost::leda_node_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 825 · function

```
ERef boost::leda_node_property_map::operator [](leda::node n) const
```

AST · строки 825–825

```
825 Возвращает (*m_array)[n]
```

<a id="sym-1663035"></a>

## boost::make_leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 832 · function

```
leda_node_property_map<E,const E &,const leda::node_array<E> * > boost::make_leda_node_property_map(const leda::node_array<E> & a)
```

AST · строки 832–837

```
834 Операция — typedef leda_node_property_map< E, const E&, const leda::node_array< E >* > pmap_type;
836 Возвращает pmap_type(&a)
```

<a id="sym-1663036"></a>

## boost::make_leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 840 · function

```
leda_node_property_map<E,E &,leda::node_array<E> * > boost::make_leda_node_property_map(leda::node_array<E> & a)
```

AST · строки 840–844

```
842 Операция — typedef leda_node_property_map< E, E&, leda::node_array< E >* > pmap_type;
843 Возвращает pmap_type(&a)
```

<a id="sym-1663037"></a>

## boost::make_leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 848 · function

```
leda_node_property_map<E,const E &,const leda::node_map<E> * > boost::make_leda_node_property_map(const leda::node_map<E> & a)
```

AST · строки 848–853

```
850 Операция — typedef leda_node_property_map< E, const E&, const leda::node_map< E >* > pmap_type;
852 Возвращает pmap_type(&a)
```

<a id="sym-1663038"></a>

## boost::make_leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 856 · function

```
leda_node_property_map<E,E &,leda::node_map<E> * > boost::make_leda_node_property_map(leda::node_map<E> & a)
```

AST · строки 856–860

```
858 Операция — typedef leda_node_property_map< E, E&, leda::node_map< E >* > pmap_type;
859 Возвращает pmap_type(&a)
```

<a id="sym-1663039"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 875 · function

```
boost::property_traits<typename boost::property_map<leda::GRAPH<vtype,etype>,PropertyTag>::const_type>::value_type boost::get(PropertyTag p,const leda::GRAPH<vtype,etype> & g,const Key & key)
```

AST · строки 875–878

```
877 Возвращает get(get(p, g), key)
```

<a id="sym-1663040"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 881 · function

```
void boost::put(PropertyTag p,leda::GRAPH<vtype,etype> & g,const Key & key,const Value & value)
```

AST · строки 881–889

```
884 Операция — typedef typename property_map< leda::GRAPH< vtype, etype >, PropertyTag >::type Map;
887 Объявляет — Map pmap = get(p, g);
888 Вызывает put(pmap, key, value)
```

<a id="sym-1663041"></a>

## boost::leda_edge_property_map::leda_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 902 · function

```
boost::leda_edge_property_map::leda_edge_property_map(EdgeMapPtr a)
```

AST · строки 902–902

```
902 Инициализирует — : m_array(a)
902 Пустое тело функции.
```

<a id="sym-1663042"></a>

## boost::leda_edge_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 903 · function

```
ERef boost::leda_edge_property_map::operator [](leda::edge n) const
```

AST · строки 903–903

```
903 Возвращает (*m_array)[n]
```

<a id="sym-1663043"></a>

## boost::make_leda_node_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 910 · function

```
leda_edge_property_map<E,const E &,const leda::edge_array<E> * > boost::make_leda_node_property_map(const leda::node_array<E> & a)
```

AST · строки 910–915

```
912 Операция — typedef leda_edge_property_map< E, const E&, const leda::node_array< E >* > pmap_type;
914 Возвращает pmap_type(&a)
```

<a id="sym-1663044"></a>

## boost::make_leda_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 918 · function

```
leda_edge_property_map<E,E &,leda::edge_array<E> * > boost::make_leda_edge_property_map(leda::edge_array<E> & a)
```

AST · строки 918–922

```
920 Операция — typedef leda_edge_property_map< E, E&, leda::edge_array< E >* > pmap_type;
921 Возвращает pmap_type(&a)
```

<a id="sym-1663045"></a>

## boost::make_leda_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 926 · function

```
leda_edge_property_map<E,const E &,const leda::edge_map<E> * > boost::make_leda_edge_property_map(const leda::edge_map<E> & a)
```

AST · строки 926–931

```
928 Операция — typedef leda_edge_property_map< E, const E&, const leda::edge_map< E >* > pmap_type;
930 Возвращает pmap_type(&a)
```

<a id="sym-1663046"></a>

## boost::make_leda_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/leda_graph.hpp, строка 934 · function

```
leda_edge_property_map<E,E &,leda::edge_map<E> * > boost::make_leda_edge_property_map(leda::edge_map<E> & a)
```

AST · строки 934–938

```
936 Операция — typedef leda_edge_property_map< E, E&, leda::edge_map< E >* > pmap_type;
937 Возвращает pmap_type(&a)
```

<a id="sym-1663047"></a>

## boost::lookup_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/lookup_edge.hpp, строка 26 · function

```
std::pair<typename boost::graph_traits<Graph>::edge_descriptor,bool> boost::lookup_edge(typename boost::graph_traits<Graph>::vertex_descriptor src,typename boost::graph_traits<Graph>::vertex_descriptor tgt,const Graph & g,typename boost::enable_if<is_adjacency_matrix<Graph>,int>::type=0)
```

Возвращает результат edge с аргументами src, tgt, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–32

```
31 Возвращает edge(src, tgt, g)
```

<a id="sym-1663048"></a>

## boost::lookup_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/lookup_edge.hpp, строка 36 · function

```
std::pair<typename boost::graph_traits<Graph>::edge_descriptor,bool> boost::lookup_edge(typename boost::graph_traits<Graph>::vertex_descriptor src,typename boost::graph_traits<Graph>::vertex_descriptor tgt,const Graph & g,typename boost::disable_if<is_adjacency_matrix<Graph>,int>::type=0)
```

AST · строки 36–51

```
41 Операция — typedef typename boost::graph_traits< Graph >::out_edge_iterator it;
42 Операция — typedef typename boost::graph_traits< Graph >::edge_descriptor edesc;
43 Объявляет — std::pair< it, it > oe = out_edges(src, g);
44 Цикл — for (; oe.first != oe.second; ++oe.first)
46   Объявляет — edesc e = *oe.first;
47   Если (target(e, g) == tgt)
48     Возвращает std::make_pair(e, true)
50 Возвращает std::make_pair(edesc(), false)
```

<a id="sym-1663049"></a>

## boost::loop_erased_random_walk_stuck::~loop_erased_random_walk_stuck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 26 · function

```
boost::loop_erased_random_walk_stuck::~loop_erased_random_walk_stuck()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1663050"></a>

## boost::loop_erased_random_walk_stuck::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 27 · function

```
const char * boost::loop_erased_random_walk_stuck::what() const
```

AST · строки 27–30

```
29 Возвращает "Loop-erased random walk found a vertex with no out-edges"
```

<a id="sym-1663051"></a>

## boost::loop_erased_random_walk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 46 · function

```
void boost::loop_erased_random_walk(const Graph & g,typename boost::graph_traits<Graph>::vertex_descriptor s,NextEdge next_edge,ColorMap color,std::vector<typename boost::graph_traits<Graph>::vertex_descriptor> & path)
```

AST · строки 46–97

```
52 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_descriptor;
54 Операция — typedef typename boost::graph_traits< Graph >::edge_descriptor edge_descriptor;
56 Операция — typedef typename boost::property_traits< ColorMap >::value_type color_t;
57 Операция — typedef boost::color_traits< color_t > color_gen;
59 Вызывает BOOST_ASSERT(get(color, s) == color_gen::white())
60 Вызывает path.clear()
61 Вызывает path.push_back(s)
62 Вызывает put(color, s, color_gen::gray())
63 Цикл с условием — while (true)
65   Объявляет — edge_descriptor e = next_edge(s, g);
66   Объявляет — vertex_descriptor t = target(e, g);
67   Объявляет — color_t t_color = get(color, t);
68   Если (t_color == color_gen::white())
70     Вызывает path.push_back(t)
71     Вызывает put(color, t, color_gen::gray())
72     Записывает в s значение t
74   Иначе
74     Если (t_color == color_gen::gray())
78       Объявляет — typename std::vector< vertex_descriptor >::iterator it = std::find(path.begin(), path.end(), t);
80       Вызывает BOOST_ASSERT(it != path.end())
81       Операция — ++it
82       Цикл — for (typename std::vector< vertex_descriptor >::iterator j = it; j != path.end(); ++j)
85         Вызывает put(color, *j, color_gen::white())
87       Вызывает path.erase(it, path.end())
88       Записывает в s значение t
90     Иначе
93       Вызывает path.push_back(t)
94       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1663052"></a>

## boost::unweighted_random_out_edge_gen::unweighted_random_out_edge_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 106 · function

```
boost::unweighted_random_out_edge_gen::unweighted_random_out_edge_gen(Gen & gen)
```

AST · строки 106–106

```
106 Инициализирует — : gen(gen)
106 Пустое тело функции.
```

<a id="sym-1663053"></a>

## boost::unweighted_random_out_edge_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 108 · function

```
gt::edge_descriptor boost::unweighted_random_out_edge_gen::operator ()(typename gt::vertex_descriptor src,const Graph & g) const
```

AST · строки 108–114

```
111 Если (out_degree(src, g) == 0)
112   Выбрасывает исключение — throw loop_erased_random_walk_stuck();
113 Возвращает boost::random_out_edge(g, src, gen)
```

<a id="sym-1663054"></a>

## boost::weighted_random_out_edge_gen::weighted_random_out_edge_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 126 · function

```
boost::weighted_random_out_edge_gen::weighted_random_out_edge_gen(const WeightMap & weight,Gen & gen)
```

AST · строки 126–129

```
127 Инициализирует — : weight(weight), gen(gen)
128 Пустое тело функции.
```

<a id="sym-1663055"></a>

## boost::weighted_random_out_edge_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/loop_erased_random_walk.hpp, строка 131 · function

```
gt::edge_descriptor boost::weighted_random_out_edge_gen::operator ()(typename gt::vertex_descriptor src,const Graph & g) const
```

AST · строки 131–137

```
134 Если (out_degree(src, g) == 0)
135   Выбрасывает исключение — throw loop_erased_random_walk_stuck();
136 Возвращает boost::weighted_random_out_edge(g, src, weight, gen)
```

<a id="sym-1663056"></a>

## boost::make_biconnected_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_biconnected_planar.hpp, строка 26 · function

```
void boost::make_biconnected_planar(Graph & g,PlanarEmbedding embedding,EdgeIndexMap em,AddEdgeVisitor & vis)
```

AST · строки 26–78

```
29 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
30 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
31 Операция — typedef typename graph_traits< Graph >::edges_size_type edge_size_t;
32 Операция — typedef typename property_traits< PlanarEmbedding >::value_type embedding_value_t;
34 Операция — typedef typename embedding_value_t::const_iterator embedding_iterator_t;
35 Операция — typedef iterator_property_map< std::vector< std::size_t >::iterator, EdgeIndexMap > component_map_t;
39 Объявляет — edge_size_t n_edges(num_edges(g));
40 Объявляет — std::vector< vertex_t > articulation_points;
41 Объявляет — std::vector< edge_size_t > component_vector(n_edges);
42 Объявляет — component_map_t component_map(component_vector.begin(), em);
44 Вызывает biconnected_components( g, component_map, std::back_inserter(articulation_points))
47 Объявляет — typename std::vector< vertex_t >::iterator ap, ap_end;
48 Записывает в ap_end значение articulation_points.end()
49 Цикл — for (ap = articulation_points.begin(); ap != ap_end; ++ap)
51   Объявляет — vertex_t v(*ap);
52   Объявляет — embedding_iterator_t pi = embedding[v].begin();
53   Объявляет — embedding_iterator_t pi_end = embedding[v].end();
54   Объявляет — edge_size_t previous_component(n_edges + 1);
55   Объявляет — vertex_t previous_vertex = graph_traits< Graph >::null_vertex();
57   Цикл — for (; pi != pi_end; ++pi)
59     Объявляет — edge_t e(*pi);
60     Объявляет — vertex_t e_source(source(e, g));
61     Объявляет — vertex_t e_target(target(e, g));
64     Если (e_source == e_target || previous_vertex == e_target)
65       Переходит к следующей итерации — continue;
67     Объявляет — vertex_t current_vertex = e_source == v ? e_target : e_source;
68     Объявляет — edge_size_t current_component = component_map[e];
69     Если (previous_vertex != graph_traits< Graph >::null_vertex() && current_component != previous_component)
72       Вызывает vis.visit_vertex_pair(current_vertex, previous_vertex, g)
74     Записывает в previous_vertex значение current_vertex
75     Записывает в previous_component значение current_component
```

<a id="sym-1663057"></a>

## boost::make_biconnected_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_biconnected_planar.hpp, строка 81 · function

```
void boost::make_biconnected_planar(Graph & g,PlanarEmbedding embedding,EdgeIndexMap em)
```

AST · строки 81–86

```
84 Объявляет — default_add_edge_visitor vis;
85 Вызывает make_biconnected_planar(g, embedding, em, vis)
```

<a id="sym-1663058"></a>

## boost::make_biconnected_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_biconnected_planar.hpp, строка 89 · function

```
void boost::make_biconnected_planar(Graph & g,PlanarEmbedding embedding)
```

AST · строки 89–92

```
91 Вызывает make_biconnected_planar(g, embedding, get(edge_index, g))
```

<a id="sym-1663059"></a>

## boost::make_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_connected.hpp, строка 25 · function

```
void boost::make_connected(Graph & g,VertexIndexMap vm,AddEdgeVisitor & vis)
```

AST · строки 25–63

```
27 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
28 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
29 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
30 Операция — typedef iterator_property_map< typename std::vector< v_size_t >::iterator, VertexIndexMap > vertex_to_v_size_map_t;
34 Объявляет — std::vector< v_size_t > component_vector(num_vertices(g));
35 Объявляет — vertex_to_v_size_map_t component(component_vector.begin(), vm);
36 Объявляет — std::vector< vertex_t > vertices_by_component(num_vertices(g));
38 Объявляет — v_size_t num_components = connected_components(g, component);
40 Если (num_components < 2)
41   Завершает вызов без значения
43 Объявляет — vertex_iterator_t vi, vi_end;
44 Записывает в boost::tie(vi, vi_end) значение vertices(g)
45 Вызывает std::copy(vi, vi_end, vertices_by_component.begin())
47 Вызывает bucket_sort(vertices_by_component.begin(), vertices_by_component.end(), component, num_components)
50 Операция — typedef typename std::vector< vertex_t >::iterator vec_of_vertices_itr_t;
52 Объявляет — vec_of_vertices_itr_t ci_end = vertices_by_component.end();
53 Объявляет — vec_of_vertices_itr_t ci_prev = vertices_by_component.begin();
54 Если (ci_prev == ci_end)
55   Завершает вызов без значения
57 Цикл — for (vec_of_vertices_itr_t ci = boost::next(ci_prev); ci != ci_end; ci_prev = ci, ++ci)
60   Если (component[*ci_prev] != component[*ci])
61     Вызывает vis.visit_vertex_pair(*ci_prev, *ci, g)
```

<a id="sym-1663060"></a>

## boost::make_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_connected.hpp, строка 66 · function

```
void boost::make_connected(Graph & g,VertexIndexMap vm)
```

AST · строки 66–70

```
68 Объявляет — default_add_edge_visitor vis;
69 Вызывает make_connected(g, vm, vis)
```

<a id="sym-1663061"></a>

## boost::make_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_connected.hpp, строка 72 · function

```
void boost::make_connected(Graph & g)
```

AST · строки 72–75

```
74 Вызывает make_connected(g, get(vertex_index, g))
```

<a id="sym-1663062"></a>

## boost::triangulation_visitor::triangulation_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 48 · function

```
boost::triangulation_visitor::triangulation_visitor(Graph & arg_g,VertexIndexMap arg_vm,AddEdgeVisitor arg_add_edge_visitor)
```

AST · строки 48–62

```
50 Инициализирует — : g(arg_g) , vm(arg_vm) , add_edge_visitor(arg_add_edge_visitor) , timestamp(0) , marked_vector(num_vertices(g), timestamp) , degree_vector(num_vertices(g), 0) , marked(marked_vector.begin(), vm) , degree(degree_vector.begin(), vm)
59 Объявляет — vertex_iterator_t vi, vi_end;
60 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
61   Вызывает put(degree, *vi, out_degree(*vi, g))
```

<a id="sym-1663063"></a>

## boost::triangulation_visitor::next_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 64 · function

```
void boost::triangulation_visitor::next_vertex(Vertex v)
```

AST · строки 64–73

```
68 Если (!vertices_on_face.empty() && (vertices_on_face.back() == v || vertices_on_face.front() == v))
70   Завершает вызов без значения
72 Вызывает vertices_on_face.push_back(v)
```

<a id="sym-1663064"></a>

## boost::triangulation_visitor::end_face

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 75 · function

```
void boost::triangulation_visitor::end_face()
```

AST · строки 75–155

```
77 Операция — ++timestamp
79 Если (vertices_on_face.size() <= 3)
82   Вызывает vertices_on_face.clear()
83   Завершает вызов без значения
87 Объявляет — degree_size_t min_degree = num_vertices(g);
88 Объявляет — typename vertex_vector_t::iterator min_degree_vertex_itr;
89 Объявляет — face_iterator fi_end = vertices_on_face.end();
90 Цикл — for (face_iterator fi = vertices_on_face.begin(); fi != fi_end; ++fi)
92   Объявляет — degree_size_t deg = get(degree, *fi);
93   Если (deg < min_degree)
95     Записывает в min_degree_vertex_itr значение fi
96     Записывает в min_degree значение deg
104 Объявляет — vertex_vector_t temp_vector;
105 Вызывает std::copy(min_degree_vertex_itr, vertices_on_face.end(), std::back_inserter(temp_vector))
107 Вызывает std::copy(vertices_on_face.begin(), min_degree_vertex_itr, std::back_inserter(temp_vector))
109 Вызывает vertices_on_face.swap(temp_vector)
112 Объявляет — adjacency_iterator_t ai, ai_end;
113 Цикл — for (boost::tie(ai, ai_end) = adjacent_vertices(vertices_on_face.front(), g); ai != ai_end; ++ai)
117   Вызывает put(marked, *ai, timestamp)
120 Объявляет — typename vertex_vector_t::iterator marked_neighbor = vertices_on_face.end();
125 Записывает в fi_end значение prior(vertices_on_face.end())
126 Цикл — for (face_iterator fi = boost::next(boost::next(vertices_on_face.begin())); fi != fi_end; ++fi)
130   Если (get(marked, *fi) == timestamp)
132     Записывает в marked_neighbor значение fi
133     Выходит из ближайшего цикла или switch — break;
137 Если (marked_neighbor == vertices_on_face.end())
139   Вызывает add_edge_range(vertices_on_face[0], boost::next(boost::next(vertices_on_face.begin())), prior(vertices_on_face.end()))
143 Иначе
145   Вызывает add_edge_range(vertices_on_face[1], boost::next(marked_neighbor), vertices_on_face.end())
148   Вызывает add_edge_range(*boost::next(marked_neighbor), boost::next(boost::next(vertices_on_face.begin())), marked_neighbor)
154 Вызывает vertices_on_face.clear()
```

<a id="sym-1663065"></a>

## boost::triangulation_visitor::add_edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 158 · function

```
void boost::triangulation_visitor::add_edge_range(vertex_t anchor,face_iterator fi,face_iterator fi_end)
```

AST · строки 158–167

```
160 Цикл — for (; fi != fi_end; ++fi)
162   Объявляет — vertex_t v(*fi);
163   Вызывает add_edge_visitor.visit_vertex_pair(anchor, v, g)
164   Вызывает put(degree, anchor, get(degree, anchor) + 1)
165   Вызывает put(degree, v, get(degree, v) + 1)
```

<a id="sym-1663066"></a>

## boost::make_maximal_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 182 · function

```
void boost::make_maximal_planar(Graph & g,PlanarEmbedding embedding,VertexIndexMap vm,EdgeIndexMap em,AddEdgeVisitor & vis)
```

AST · строки 182–188

```
185 Объявляет — triangulation_visitor< Graph, VertexIndexMap, AddEdgeVisitor > visitor( g, vm, vis);
187 Вызывает planar_face_traversal(g, embedding, visitor, em)
```

<a id="sym-1663067"></a>

## boost::make_maximal_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 192 · function

```
void boost::make_maximal_planar(Graph & g,PlanarEmbedding embedding,VertexIndexMap vm,EdgeIndexMap em)
```

AST · строки 192–197

```
195 Объявляет — default_add_edge_visitor vis;
196 Вызывает make_maximal_planar(g, embedding, vm, em, vis)
```

<a id="sym-1663068"></a>

## boost::make_maximal_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 200 · function

```
void boost::make_maximal_planar(Graph & g,PlanarEmbedding embedding,VertexIndexMap vm)
```

AST · строки 200–203

```
202 Вызывает make_maximal_planar(g, embedding, vm, get(edge_index, g))
```

<a id="sym-1663069"></a>

## boost::make_maximal_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/make_maximal_planar.hpp, строка 206 · function

```
void boost::make_maximal_planar(Graph & g,PlanarEmbedding embedding)
```

AST · строки 206–209

```
208 Вызывает make_maximal_planar(g, embedding, get(vertex_index, g))
```

<a id="sym-1663070"></a>

## boost::matrix_adj_iterator::matrix_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 101 · function

```
boost::matrix_adj_iterator::matrix_adj_iterator()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1663071"></a>

## boost::matrix_adj_iterator::matrix_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 102 · function

```
boost::matrix_adj_iterator::matrix_adj_iterator(Iter i)
```

AST · строки 102–102

```
102 Инициализирует — : _iter(i)
102 Пустое тело функции.
```

<a id="sym-1663072"></a>

## boost::matrix_adj_iterator::matrix_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 103 · function

```
boost::matrix_adj_iterator::matrix_adj_iterator(const self & x)
```

AST · строки 103–103

```
103 Инициализирует — : _iter(x._iter)
103 Пустое тело функции.
```

<a id="sym-1663073"></a>

## boost::matrix_adj_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 104 · function

```
self & boost::matrix_adj_iterator::operator =(const self & x)
```

Границы Ctags · строки 104–108

```
106 Записывает в _iter значение x._iter
107 Возвращает *this
```

<a id="sym-1663074"></a>

## boost::matrix_adj_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 109 · function

```
Vertex boost::matrix_adj_iterator::operator *()
```

Возвращает результат _iter.column без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает _iter.column()
```

<a id="sym-1663075"></a>

## boost::matrix_adj_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 110 · function

```
self & boost::matrix_adj_iterator::operator ++()
```

Границы Ctags · строки 110–114

```
112 Операция — ++_iter
113 Возвращает *this
```

<a id="sym-1663076"></a>

## boost::matrix_adj_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 115 · function

```
self boost::matrix_adj_iterator::operator ++(int)
```

AST · строки 115–120

```
117 Объявляет — self t = *this;
118 Операция — ++_iter
119 Возвращает t
```

<a id="sym-1663077"></a>

## boost::matrix_adj_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 121 · function

```
bool boost::matrix_adj_iterator::operator ==(const self & x) const
```

Результат определяет оператор == для левого операнда _iter и правого операнда x._iter.

AST · строки 121–121

```
121 Возвращает _iter == x._iter
```

<a id="sym-1663078"></a>

## boost::matrix_adj_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 122 · function

```
bool boost::matrix_adj_iterator::operator !=(const self & x) const
```

Результат определяет оператор != для левого операнда _iter и правого операнда x._iter.

AST · строки 122–122

```
122 Возвращает _iter != x._iter
```

<a id="sym-1663079"></a>

## boost::matrix_incidence_iterator::matrix_incidence_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 138 · function

```
boost::matrix_incidence_iterator::matrix_incidence_iterator()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1663080"></a>

## boost::matrix_incidence_iterator::matrix_incidence_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 139 · function

```
boost::matrix_incidence_iterator::matrix_incidence_iterator(Iter i)
```

AST · строки 139–139

```
139 Инициализирует — : _iter(i)
139 Пустое тело функции.
```

<a id="sym-1663081"></a>

## boost::matrix_incidence_iterator::matrix_incidence_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 140 · function

```
boost::matrix_incidence_iterator::matrix_incidence_iterator(const self & x)
```

AST · строки 140–140

```
140 Инициализирует — : _iter(x._iter)
140 Пустое тело функции.
```

<a id="sym-1663082"></a>

## boost::matrix_incidence_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 141 · function

```
self & boost::matrix_incidence_iterator::operator =(const self & x)
```

Границы Ctags · строки 141–145

```
143 Записывает в _iter значение x._iter
144 Возвращает *this
```

<a id="sym-1663083"></a>

## boost::matrix_incidence_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 146 · function

```
Iter boost::matrix_incidence_iterator::operator *()
```

AST · строки 146–146

```
146 Возвращает _iter
```

<a id="sym-1663084"></a>

## boost::matrix_incidence_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 147 · function

```
self & boost::matrix_incidence_iterator::operator ++()
```

Границы Ctags · строки 147–151

```
149 Операция — ++_iter
150 Возвращает *this
```

<a id="sym-1663085"></a>

## boost::matrix_incidence_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 152 · function

```
self boost::matrix_incidence_iterator::operator ++(int)
```

AST · строки 152–157

```
154 Объявляет — self t = *this;
155 Операция — ++_iter
156 Возвращает t
```

<a id="sym-1663086"></a>

## boost::matrix_incidence_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 158 · function

```
bool boost::matrix_incidence_iterator::operator ==(const self & x) const
```

Результат определяет оператор == для левого операнда _iter и правого операнда x._iter.

AST · строки 158–158

```
158 Возвращает _iter == x._iter
```

<a id="sym-1663087"></a>

## boost::matrix_incidence_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/matrix_as_graph.hpp, строка 159 · function

```
bool boost::matrix_incidence_iterator::operator !=(const self & x) const
```

Результат определяет оператор != для левого операнда _iter и правого операнда x._iter.

AST · строки 159–159

```
159 Возвращает _iter != x._iter
```

<a id="sym-1663088"></a>

## boost::matching_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 42 · function

```
graph_traits<Graph>::vertices_size_type boost::matching_size(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 42–61

```
45 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
46 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
48 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
50 Объявляет — v_size_t size_of_matching = 0;
51 Объявляет — vertex_iterator_t vi, vi_end;
53 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
55   Объявляет — vertex_descriptor_t v = *vi;
56   Если (get(mate, v) != graph_traits< Graph >::null_vertex() && get(vm, v) < get(vm, get(mate, v)))
58     Операция — ++size_of_matching
60 Возвращает size_of_matching
```

<a id="sym-1663089"></a>

## boost::matching_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 64 · function

```
graph_traits<Graph>::vertices_size_type boost::matching_size(const Graph & g,MateMap mate)
```

AST · строки 64–68

```
67 Возвращает matching_size(g, mate, get(vertex_index, g))
```

<a id="sym-1663090"></a>

## boost::is_a_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 71 · function

```
bool boost::is_a_matching(const Graph & g,MateMap mate,VertexIndexMap)
```

AST · строки 71–86

```
73 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor_t;
75 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
77 Объявляет — vertex_iterator_t vi, vi_end;
78 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
80   Объявляет — vertex_descriptor_t v = *vi;
81   Если (get(mate, v) != graph_traits< Graph >::null_vertex() && v != get(mate, get(mate, v)))
83     Возвращает false
85 Возвращает true
```

<a id="sym-1663091"></a>

## boost::is_a_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 89 · function

```
bool boost::is_a_matching(const Graph & g,MateMap mate)
```

AST · строки 89–92

```
91 Возвращает is_a_matching(g, mate, get(vertex_index, g))
```

<a id="sym-1663092"></a>

## boost::no_augmenting_path_finder::no_augmenting_path_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 104 · function

```
boost::no_augmenting_path_finder::no_augmenting_path_finder(const Graph &,MateMap,VertexIndexMap)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1663093"></a>

## boost::no_augmenting_path_finder::augment_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 106 · function

```
bool boost::no_augmenting_path_finder::augment_matching()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1663094"></a>

## boost::no_augmenting_path_finder::get_current_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 108 · function

```
void boost::no_augmenting_path_finder::get_current_matching(PropertyMap)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1663095"></a>

## boost::edmonds_augmenting_path_finder::edmonds_augmenting_path_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 147 · function

```
boost::edmonds_augmenting_path_finder::edmonds_augmenting_path_finder(const Graph & arg_g,MateMap arg_mate,VertexIndexMap arg_vm)
```

AST · строки 147–181

```
149 Инициализирует — : g(arg_g) , vm(arg_vm) , n_vertices(num_vertices(arg_g)) , mate_vector(n_vertices) , ancestor_of_v_vector(n_vertices) , ancestor_of_w_vector(n_vertices) , vertex_state_vector(n_vertices) , origin_vector(n_vertices) , pred_vector(n_vertices) , bridge_vector(n_vertices) , ds_parent_vector(n_vertices) , ds_rank_vector(n_vertices) , mate(mate_vector.begin(), vm) , ancestor_of_v(ancestor_of_v_vector.begin(), vm) , ancestor_of_w(ancestor_of_w_vector.begin(), vm) , vertex_state(vertex_state_vector.begin(), vm) , origin(origin_vector.begin(), vm) , pred(pred_vector.begin(), vm) , bridge(bridge_vector.begin(), vm) , ds_parent_map(ds_parent_vector.begin(), vm) , ds_rank_map(ds_rank_vector.begin(), vm) , ds(ds_rank_map, ds_parent_map)
178 Объявляет — vertex_iterator_t vi, vi_end;
179 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
180   Записывает в mate[*vi] значение get(arg_mate, *vi)
```

<a id="sym-1663096"></a>

## boost::edmonds_augmenting_path_finder::augment_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 183 · function

```
bool boost::edmonds_augmenting_path_finder::augment_matching()
```

AST · строки 183–353

```
190 Объявляет — e_size_t timestamp = 0;
191 Вызывает even_edges.clear()
193 Объявляет — vertex_iterator_t vi, vi_end;
194 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
196   Объявляет — vertex_descriptor_t u = *vi;
198   Записывает в origin[u] значение u
199   Записывает в pred[u] значение u
200   Записывает в ancestor_of_v[u] значение 0
201   Записывает в ancestor_of_w[u] значение 0
202   Вызывает ds.make_set(u)
204   Если (mate[u] == graph_traits< Graph >::null_vertex())
206     Записывает в vertex_state[u] значение graph::detail::V_EVEN
207     Объявляет — out_edge_iterator_t ei, ei_end;
208     Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
211       Если (target(*ei, g) != u)
213         Вызывает even_edges.push_back(*ei)
217   Иначе
218     Записывает в vertex_state[u] значение graph::detail::V_UNREACHED
223 Объявляет — vertex_descriptor_t v, w, w_free_ancestor, v_free_ancestor;
224 Записывает в w_free_ancestor значение graph_traits< Graph >::null_vertex()
225 Записывает в v_free_ancestor значение graph_traits< Graph >::null_vertex()
226 Объявляет — bool found_alternating_path = false;
228 Цикл с условием — while (!even_edges.empty() && !found_alternating_path)
233   Объявляет — edge_descriptor_t current_edge = even_edges.back();
234   Вызывает even_edges.pop_back()
236   Записывает в v значение source(current_edge, g)
237   Записывает в w значение target(current_edge, g)
239   Объявляет — vertex_descriptor_t v_prime = origin[ds.find_set(v)];
240   Объявляет — vertex_descriptor_t w_prime = origin[ds.find_set(w)];
245   Если (vertex_state[v_prime] != graph::detail::V_EVEN)
247     Вызывает std::swap(v_prime, w_prime)
248     Вызывает std::swap(v, w)
251   Если (vertex_state[w_prime] == graph::detail::V_UNREACHED)
253     Записывает в vertex_state[w_prime] значение graph::detail::V_ODD
254     Объявляет — vertex_descriptor_t w_prime_mate = mate[w_prime];
255     Записывает в vertex_state[w_prime_mate] значение graph::detail::V_EVEN
256     Объявляет — out_edge_iterator_t ei, ei_end;
257     Цикл — for (boost::tie(ei, ei_end) = out_edges(w_prime_mate, g); ei != ei_end; ++ei)
260       Если (target(*ei, g) != w_prime_mate)
262         Вызывает even_edges.push_back(*ei)
265     Записывает в pred[w_prime] значение v
270   Иначе
270     Если (vertex_state[w_prime] == graph::detail::V_EVEN && w_prime != v_prime)
273       Объявляет — vertex_descriptor_t w_up = w_prime;
274       Объявляет — vertex_descriptor_t v_up = v_prime;
275       Объявляет — vertex_descriptor_t nearest_common_ancestor = graph_traits< Graph >::null_vertex();
277       Записывает в w_free_ancestor значение graph_traits< Graph >::null_vertex()
278       Записывает в v_free_ancestor значение graph_traits< Graph >::null_vertex()
288       Операция — ++timestamp
290       Цикл с условием — while (nearest_common_ancestor == graph_traits< Graph >::null_vertex() && (v_free_ancestor == graph_traits< Graph >::null_vertex() || w_free_ancestor == graph_traits< Graph >::null_vertex()))
296         Записывает в ancestor_of_w[w_up] значение timestamp
297         Записывает в ancestor_of_v[v_up] значение timestamp
299         Если (w_free_ancestor == graph_traits< Graph >::null_vertex())
300           Записывает в w_up значение parent(w_up)
301         Если (v_free_ancestor == graph_traits< Graph >::null_vertex())
302           Записывает в v_up значение parent(v_up)
304         Если (mate[v_up] == graph_traits< Graph >::null_vertex())
305           Записывает в v_free_ancestor значение v_up
306         Если (mate[w_up] == graph_traits< Graph >::null_vertex())
307           Записывает в w_free_ancestor значение w_up
309         Если (ancestor_of_w[v_up] == timestamp)
310           Записывает в nearest_common_ancestor значение v_up
311         Иначе
311           Если (ancestor_of_v[w_up] == timestamp)
312             Записывает в nearest_common_ancestor значение w_up
313           Иначе
313             Если (v_free_ancestor == w_free_ancestor && v_free_ancestor != graph_traits< Graph >::null_vertex())
316               Записывает в nearest_common_ancestor значение v_up
319       Если (nearest_common_ancestor == graph_traits< Graph >::null_vertex())
321         Записывает в found_alternating_path значение true
322       Иначе
325         Вызывает link_and_set_bridges( w_prime, nearest_common_ancestor, std::make_pair(w, v))
327         Вызывает link_and_set_bridges( v_prime, nearest_common_ancestor, std::make_pair(v, w))
333 Если (!found_alternating_path)
334   Возвращает false
337 Вызывает reversed_retrieve_augmenting_path(v, v_free_ancestor)
338 Вызывает retrieve_augmenting_path(w, w_free_ancestor)
341 Объявляет — vertex_descriptor_t a, b;
342 Цикл с условием — while (!aug_path.empty())
344   Записывает в a значение aug_path.front()
345   Вызывает aug_path.pop_front()
346   Записывает в b значение aug_path.front()
347   Вызывает aug_path.pop_front()
348   Записывает в mate[a] значение b
349   Записывает в mate[b] значение a
352 Возвращает true
```

<a id="sym-1663097"></a>

## boost::edmonds_augmenting_path_finder::get_current_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 355 · function

```
void boost::edmonds_augmenting_path_finder::get_current_matching(PropertyMap pm)
```

AST · строки 355–360

```
357 Объявляет — vertex_iterator_t vi, vi_end;
358 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
359   Вызывает put(pm, *vi, mate[*vi])
```

<a id="sym-1663098"></a>

## boost::edmonds_augmenting_path_finder::get_vertex_state_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 362 · function

```
void boost::edmonds_augmenting_path_finder::get_vertex_state_map(PropertyMap pm)
```

AST · строки 362–367

```
364 Объявляет — vertex_iterator_t vi, vi_end;
365 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
366   Вызывает put(pm, *vi, vertex_state[origin[ds.find_set(*vi)]])
```

<a id="sym-1663099"></a>

## boost::edmonds_augmenting_path_finder::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 370 · function

```
vertex_descriptor_t boost::edmonds_augmenting_path_finder::parent(vertex_descriptor_t x)
```

AST · строки 370–379

```
372 Если (vertex_state[x] == graph::detail::V_EVEN && mate[x] != graph_traits< Graph >::null_vertex())
374   Возвращает mate[x]
375 Иначе
375   Если (vertex_state[x] == graph::detail::V_ODD)
376     Возвращает origin[ds.find_set(pred[x])]
377   Иначе
378     Возвращает x
```

<a id="sym-1663100"></a>

## boost::edmonds_augmenting_path_finder::link_and_set_bridges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 381 · function

```
void boost::edmonds_augmenting_path_finder::link_and_set_bridges(vertex_descriptor_t x,vertex_descriptor_t stop_vertex,vertex_pair_t the_bridge)
```

AST · строки 381–403

```
384 Цикл — for (vertex_descriptor_t v = x; v != stop_vertex; v = parent(v))
386   Вызывает ds.union_set(v, stop_vertex)
387   Записывает в origin[ds.find_set(stop_vertex)] значение stop_vertex
389   Если (vertex_state[v] == graph::detail::V_ODD)
391     Записывает в bridge[v] значение the_bridge
392     Объявляет — out_edge_iterator_t oei, oei_end;
393     Цикл — for (boost::tie(oei, oei_end) = out_edges(v, g); oei != oei_end; ++oei)
396       Если (target(*oei, g) != v)
398         Вызывает even_edges.push_back(*oei)
```

<a id="sym-1663101"></a>

## boost::edmonds_augmenting_path_finder::retrieve_augmenting_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 420 · function

```
void boost::edmonds_augmenting_path_finder::retrieve_augmenting_path(vertex_descriptor_t v,vertex_descriptor_t w)
```

AST · строки 420–436

```
422 Если (v == w)
423   Вызывает aug_path.push_back(v)
424 Иначе
424   Если (vertex_state[v] == graph::detail::V_EVEN)
426     Вызывает aug_path.push_back(v)
427     Вызывает aug_path.push_back(mate[v])
428     Вызывает retrieve_augmenting_path(pred[mate[v]], w)
430   Иначе
432     Вызывает aug_path.push_back(v)
433     Вызывает reversed_retrieve_augmenting_path(bridge[v].first, mate[v])
434     Вызывает retrieve_augmenting_path(bridge[v].second, w)
```

<a id="sym-1663102"></a>

## boost::edmonds_augmenting_path_finder::reversed_retrieve_augmenting_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 438 · function

```
void boost::edmonds_augmenting_path_finder::reversed_retrieve_augmenting_path(vertex_descriptor_t v,vertex_descriptor_t w)
```

AST · строки 438–456

```
442 Если (v == w)
443   Вызывает aug_path.push_back(v)
444 Иначе
444   Если (vertex_state[v] == graph::detail::V_EVEN)
446     Вызывает reversed_retrieve_augmenting_path(pred[mate[v]], w)
447     Вызывает aug_path.push_back(mate[v])
448     Вызывает aug_path.push_back(v)
450   Иначе
452     Вызывает reversed_retrieve_augmenting_path(bridge[v].second, w)
453     Вызывает retrieve_augmenting_path(bridge[v].first, mate[v])
454     Вызывает aug_path.push_back(v)
```

<a id="sym-1663103"></a>

## boost::greedy_matching::find_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 505 · function

```
void boost::greedy_matching::find_matching(const Graph & g,MateMap mate)
```

AST · строки 505–526

```
507 Объявляет — vertex_iterator_t vi, vi_end;
508 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
509   Вызывает put(mate, *vi, graph_traits< Graph >::null_vertex())
511 Объявляет — edge_iterator_t ei, ei_end;
512 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
514   Объявляет — edge_descriptor_t e = *ei;
515   Объявляет — vertex_descriptor_t u = source(e, g);
516   Объявляет — vertex_descriptor_t v = target(e, g);
518   Если (u != v && get(mate, u) == get(mate, v))
522     Вызывает put(mate, u, v)
523     Вызывает put(mate, v, u)
```

<a id="sym-1663104"></a>

## boost::extra_greedy_matching::select_first::select_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 549 · function

```
vertex_descriptor_t boost::extra_greedy_matching::select_first::select_vertex(const vertex_pair_t p)
```

AST · строки 549–552

```
551 Возвращает p.first
```

<a id="sym-1663105"></a>

## boost::extra_greedy_matching::select_second::select_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 557 · function

```
vertex_descriptor_t boost::extra_greedy_matching::select_second::select_vertex(const vertex_pair_t p)
```

AST · строки 557–560

```
559 Возвращает p.second
```

<a id="sym-1663106"></a>

## boost::extra_greedy_matching::less_than_by_degree::less_than_by_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 566 · function

```
boost::extra_greedy_matching::less_than_by_degree::less_than_by_degree(const Graph & g)
```

AST · строки 566–566

```
566 Инициализирует — : m_g(g)
566 Пустое тело функции.
```

<a id="sym-1663107"></a>

## boost::extra_greedy_matching::less_than_by_degree::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 567 · function

```
bool boost::extra_greedy_matching::less_than_by_degree::operator ()(const vertex_pair_t x,const vertex_pair_t y)
```

AST · строки 567–571

```
569 Возвращает out_degree(PairSelector::select_vertex(x), m_g) < out_degree(PairSelector::select_vertex(y), m_g)
```

<a id="sym-1663108"></a>

## boost::extra_greedy_matching::find_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 577 · function

```
void boost::extra_greedy_matching::find_matching(const Graph & g,MateMap mate)
```

AST · строки 577–620

```
579 Операция — typedef std::vector< std::pair< vertex_descriptor_t, vertex_descriptor_t > > directed_edges_vector_t;
583 Объявляет — directed_edges_vector_t edge_list;
584 Объявляет — vertex_iterator_t vi, vi_end;
585 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
586   Вызывает put(mate, *vi, graph_traits< Graph >::null_vertex())
588 Объявляет — edge_iterator_t ei, ei_end;
589 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
591   Объявляет — edge_descriptor_t e = *ei;
592   Объявляет — vertex_descriptor_t u = source(e, g);
593   Объявляет — vertex_descriptor_t v = target(e, g);
594   Если (u == v)
595     Переходит к следующей итерации — continue;
596   Вызывает edge_list.push_back(std::make_pair(u, v))
597   Вызывает edge_list.push_back(std::make_pair(v, u))
602 Вызывает std::sort(edge_list.begin(), edge_list.end(), less_than_by_degree< select_second >(g))
604 Вызывает std::stable_sort(edge_list.begin(), edge_list.end(), less_than_by_degree< select_first >(g))
608 Цикл — for (typename directed_edges_vector_t::const_iterator itr = edge_list.begin(); itr != edge_list.end(); ++itr)
612   Если (get(mate, itr->first) == get(mate, itr->second))
616     Вызывает put(mate, itr->first, itr->second)
617     Вызывает put(mate, itr->second, itr->first)
```

<a id="sym-1663109"></a>

## boost::empty_matching::find_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 627 · function

```
void boost::empty_matching::find_matching(const Graph & g,MateMap mate)
```

AST · строки 627–632

```
629 Объявляет — vertex_iterator_t vi, vi_end;
630 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
631   Вызывает put(mate, *vi, graph_traits< Graph >::null_vertex())
```

<a id="sym-1663110"></a>

## boost::detail::odd_components_counter::odd_components_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 651 · function

```
boost::detail::odd_components_counter::odd_components_counter(SizeType & c_count)
```

AST · строки 651–654

```
651 Инициализирует — : m_count(c_count)
653 Записывает в m_count значение 0
```

<a id="sym-1663111"></a>

## boost::detail::odd_components_counter::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 656 · function

```
void boost::detail::odd_components_counter::start_vertex(Vertex,Graph &)
```

Выполняет присваивание m_parity из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 656–659

```
658 Записывает в m_parity значение false
```

<a id="sym-1663112"></a>

## boost::detail::odd_components_counter::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 662 · function

```
void boost::detail::odd_components_counter::discover_vertex(Vertex,Graph &)
```

AST · строки 662–666

```
664 Записывает в m_parity значение !m_parity
665 Операция — m_parity ? ++m_count : --m_count
```

<a id="sym-1663113"></a>

## boost::no_matching_verifier::verify_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 681 · function

```
bool boost::no_matching_verifier::verify_matching(const Graph &,MateMap,VertexIndexMap)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 681–684

```
683 Возвращает true
```

<a id="sym-1663114"></a>

## boost::maximum_cardinality_matching_verifier::non_odd_vertex::non_odd_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 710 · function

```
boost::maximum_cardinality_matching_verifier::non_odd_vertex::non_odd_vertex()
```

AST · строки 710–710

```
710 Инициализирует — : vertex_state(0)
710 Пустое тело функции.
```

<a id="sym-1663115"></a>

## boost::maximum_cardinality_matching_verifier::non_odd_vertex::non_odd_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 712 · function

```
boost::maximum_cardinality_matching_verifier::non_odd_vertex::non_odd_vertex(VertexStateMap * arg_vertex_state)
```

AST · строки 712–715

```
713 Инициализирует — : vertex_state(arg_vertex_state)
714 Пустое тело функции.
```

<a id="sym-1663116"></a>

## boost::maximum_cardinality_matching_verifier::non_odd_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 717 · function

```
bool boost::maximum_cardinality_matching_verifier::non_odd_vertex::operator ()(const Vertex & v) const
```

AST · строки 717–721

```
719 Вызывает BOOST_ASSERT(vertex_state)
720 Возвращает get(*vertex_state, v) != graph::detail::V_ODD
```

<a id="sym-1663117"></a>

## boost::maximum_cardinality_matching_verifier::verify_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 726 · function

```
bool boost::maximum_cardinality_matching_verifier::verify_matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 726–786

```
745 Если (!is_a_matching(g, mate, vm))
746   Возвращает false
755 Объявляет — edmonds_augmenting_path_finder< Graph, MateMap, VertexIndexMap > augmentor(g, mate, vm);
757 Если (augmentor.augment_matching())
758   Возвращает false
760 Объявляет — std::vector< int > vertex_state_vector(num_vertices(g));
761 Объявляет — vertex_to_int_map_t vertex_state(vertex_state_vector.begin(), vm);
762 Вызывает augmentor.get_vertex_state_map(vertex_state)
765 Объявляет — v_size_t num_odd_vertices = 0;
766 Объявляет — vertex_iterator_t vi, vi_end;
767 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
768   Если (vertex_state[*vi] == graph::detail::V_ODD)
769     Операция — ++num_odd_vertices
773 Объявляет — non_odd_vertex< vertex_to_int_map_t > filter(&vertex_state);
774 Объявляет — filtered_graph< Graph, keep_all, non_odd_vertex< vertex_to_int_map_t > > fg(g, keep_all(), filter);
777 Объявляет — v_size_t num_odd_components;
778 Объявляет — detail::odd_components_counter< v_size_t > occ(num_odd_components);
779 Вызывает depth_first_search(fg, visitor(occ).vertex_index_map(vm))
781 Если (2 * matching_size(g, mate, vm) == num_vertices(g) + num_odd_vertices - num_odd_components)
783   Возвращает true
784 Иначе
785   Возвращает false
```

<a id="sym-1663118"></a>

## boost::matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 793 · function

```
bool boost::matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 793–809

```
796 Вызывает InitialMatchingFinder< Graph, MateMap >::find_matching(g, mate)
798 Объявляет — AugmentingPathFinder< Graph, MateMap, VertexIndexMap > augmentor( g, mate, vm);
800 Объявляет — bool not_maximum_yet = true;
801 Цикл с условием — while (not_maximum_yet)
803   Записывает в not_maximum_yet значение augmentor.augment_matching()
805 Вызывает augmentor.get_current_matching(mate)
807 Возвращает MatchingVerifier< Graph, MateMap, VertexIndexMap >::verify_matching( g, mate, vm)
```

<a id="sym-1663119"></a>

## boost::checked_edmonds_maximum_cardinality_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 812 · function

```
bool boost::checked_edmonds_maximum_cardinality_matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 812–818

```
815 Возвращает matching< Graph, MateMap, VertexIndexMap, edmonds_augmenting_path_finder, extra_greedy_matching, maximum_cardinality_matching_verifier >(g, mate, vm)
```

<a id="sym-1663120"></a>

## boost::checked_edmonds_maximum_cardinality_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 821 · function

```
bool boost::checked_edmonds_maximum_cardinality_matching(const Graph & g,MateMap mate)
```

AST · строки 821–826

```
824 Возвращает checked_edmonds_maximum_cardinality_matching( g, mate, get(vertex_index, g))
```

<a id="sym-1663121"></a>

## boost::edmonds_maximum_cardinality_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 829 · function

```
void boost::edmonds_maximum_cardinality_matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 829–834

```
832 Вызывает matching< Graph, MateMap, VertexIndexMap, edmonds_augmenting_path_finder, extra_greedy_matching, no_matching_verifier >(g, mate, vm)
```

<a id="sym-1663122"></a>

## boost::edmonds_maximum_cardinality_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/max_cardinality_matching.hpp, строка 837 · function

```
void boost::edmonds_maximum_cardinality_matching(const Graph & g,MateMap mate)
```

AST · строки 837–840

```
839 Вызывает edmonds_maximum_cardinality_matching(g, mate, get(vertex_index, g))
```

<a id="sym-1663123"></a>

## boost::MASVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 55 · function

```
void boost::MASVisitorConcept::constraints()
```

AST · строки 55–63

```
57 Вызывает boost::function_requires< boost::CopyConstructibleConcept< Visitor > >()
59 Вызывает vis.initialize_vertex(u, g)
60 Вызывает vis.start_vertex(u, g)
61 Вызывает vis.examine_edge(e, g)
62 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1663124"></a>

## boost::mas_visitor::mas_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 73 · function

```
boost::mas_visitor::mas_visitor()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1663125"></a>

## boost::mas_visitor::mas_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 74 · function

```
boost::mas_visitor::mas_visitor(Visitors vis)
```

AST · строки 74–74

```
74 Инициализирует — : m_vis(vis)
74 Пустое тело функции.
```

<a id="sym-1663126"></a>

## boost::mas_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 77 · function

```
void boost::mas_visitor::initialize_vertex(Vertex u,Graph & g)
```

AST · строки 77–80

```
79 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_initialize_vertex())
```

<a id="sym-1663127"></a>

## boost::mas_visitor::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 82 · function

```
void boost::mas_visitor::start_vertex(Vertex u,Graph & g)
```

AST · строки 82–85

```
84 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_start_vertex())
```

<a id="sym-1663128"></a>

## boost::mas_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 87 · function

```
void boost::mas_visitor::examine_edge(Edge e,Graph & g)
```

AST · строки 87–90

```
89 Вызывает invoke_visitors(m_vis, e, g, ::boost::on_examine_edge())
```

<a id="sym-1663129"></a>

## boost::mas_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 93 · function

```
void boost::mas_visitor::finish_vertex(Vertex u,Graph & g)
```

AST · строки 93–96

```
95 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_finish_vertex())
```

<a id="sym-1663130"></a>

## boost::make_mas_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 107 · function

```
mas_visitor<Visitors> boost::make_mas_visitor(Visitors vis)
```

AST · строки 107–110

```
109 Возвращает mas_visitor< Visitors >(vis)
```

<a id="sym-1663131"></a>

## boost::detail::maximum_adjacency_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 117 · function

```
void boost::detail::maximum_adjacency_search(const Graph & g,WeightMap weights,MASVisitor vis,const typename boost::graph_traits<Graph>::vertex_descriptor start,VertexAssignmentMap assignments,KeyedUpdatablePriorityQueue pq)
```

AST · строки 117–208

```
122 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_descriptor;
124 Операция — typedef typename boost::property_traits< WeightMap >::value_type weight_type;
127 Объявляет — std::set< vertex_descriptor > assignedVertices;
131 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) { put(assignments, v, v); }
133 Объявляет — typename KeyedUpdatablePriorityQueue::key_map keys = pq.keys();
136 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
146 Вызывает BOOST_ASSERT(pq.size() >= 2)
149 Вызывает put(keys, start, get(keys, start) + num_vertices(g) + 1)
150 Вызывает pq.update(start)
155 Цикл с условием — while (!pq.empty())
157   Объявляет — const vertex_descriptor u = pq.top();
158   Вызывает get(keys, u)
159   Вызывает vis.start_vertex(u, g)
160   Вызывает pq.pop()
162   Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
178   Объявляет — typename std::set< vertex_descriptor >::const_iterator assignedVertexIt, assignedVertexEnd = assignedVertices.end();
181   Цикл — for (assignedVertexIt = assignedVertices.begin(); assignedVertexIt != assignedVertexEnd; ++assignedVertexIt)
184     Объявляет — const vertex_descriptor uPrime = *assignedVertexIt;
186     Если (get(assignments, uPrime) == u)
188       Вложенное определение — BGL_FORALL_OUTEDGES_T(uPrime, e, g, Graph)
206   Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1663132"></a>

## boost::maximum_adjacency_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 213 · function

```
void boost::maximum_adjacency_search(const Graph & g,WeightMap weights,MASVisitor vis,const typename boost::graph_traits<Graph>::vertex_descriptor start,VertexAssignmentMap assignments,KeyedUpdatablePriorityQueue pq)
```

AST · строки 213–250

```
217 Вызывает BOOST_CONCEPT_ASSERT((boost::IncidenceGraphConcept< Graph >))
218 Вызывает BOOST_CONCEPT_ASSERT((boost::VertexListGraphConcept< Graph >))
219 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_descriptor;
221 Операция — typedef typename boost::graph_traits< Graph >::vertices_size_type vertices_size_type;
223 Операция — typedef typename boost::graph_traits< Graph >::edge_descriptor edge_descriptor;
225 Вызывает BOOST_CONCEPT_ASSERT((boost::Convertible< typename boost::graph_traits< Graph >::directed_category, boost::undirected_tag >))
228 Вызывает BOOST_CONCEPT_ASSERT( (boost::ReadablePropertyMapConcept< WeightMap, edge_descriptor >))
232 Вызывает boost::function_requires< MASVisitorConcept< MASVisitor, Graph > >()
233 Вызывает BOOST_CONCEPT_ASSERT( (boost::ReadWritePropertyMapConcept< VertexAssignmentMap, vertex_descriptor >))
236 Вызывает BOOST_CONCEPT_ASSERT((boost::Convertible< vertex_descriptor, typename boost::property_traits< VertexAssignmentMap >::value_type >))
238 Вызывает BOOST_CONCEPT_ASSERT( (boost::KeyedUpdatableQueueConcept< KeyedUpdatablePriorityQueue >))
241 Объявляет — vertices_size_type n = num_vertices(g);
242 Если (n < 2)
243   Выбрасывает исключение — throw boost::bad_graph( "the input graph must have at least two vertices.");
245 Иначе
245   Если (!pq.empty())
246     Выбрасывает исключение — throw std::invalid_argument( "the max-priority queue must be empty initially.");
249 Вызывает detail::maximum_adjacency_search(g, weights, vis, start, assignments, pq)
```

<a id="sym-1663133"></a>

## boost::graph::detail::mas_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 260 · function

```
result_type boost::graph::detail::mas_dispatch::apply(const Graph & g,const ArgPack & params,WeightMap w)
```

AST · строки 260–300

```
265 Объявляет — using namespace boost::graph::keywords;
266 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_descriptor;
268 Операция — typedef typename WeightMap::value_type weight_type;
270 Операция — typedef boost::detail::make_priority_queue_from_arg_pack_gen< boost::graph::keywords::tag::max_priority_queue, weight_type, vertex_descriptor, std::greater< weight_type > > default_pq_gen_type;
276 Объявляет — default_pq_gen_type pq_gen( choose_param(get_param(params, boost::distance_zero_t()), weight_type(0)));
280 Объявляет — typename boost::result_of< default_pq_gen_type( const Graph&, const ArgPack&) >::type pq = pq_gen(g, params);
284 Объявляет — boost::null_visitor null_vis;
285 Объявляет — boost::mas_visitor< boost::null_visitor > default_visitor( null_vis);
287 Объявляет — vertex_descriptor v = vertex_descriptor();
288 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::vertex_assignment_map, vertex_descriptor > map_gen(v);
292 Объявляет — typename boost::detail::map_maker< Graph, ArgPack, boost::graph::keywords::tag::vertex_assignment_map, vertex_descriptor >::map_type default_map = map_gen(g, params);
296 Вызывает boost::maximum_adjacency_search(g, w, params[_visitor | default_visitor], params[_root_vertex | *vertices(g).first], params[_vertex_assignment_map | default_map], pq)
```

<a id="sym-1663134"></a>

## boost::graph::detail::mas_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 308 · function

```
result_type boost::graph::detail::mas_dispatch::apply(const Graph & g,const ArgPack & params,param_not_found)
```

AST · строки 308–351

```
312 Объявляет — using namespace boost::graph::keywords;
313 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_descriptor;
317 Операция — typedef typename boost::property_map< Graph, edge_weight_t > WeightMap;
319 Операция — typedef typename WeightMap::value_type weight_type;
321 Операция — typedef boost::detail::make_priority_queue_from_arg_pack_gen< boost::graph::keywords::tag::max_priority_queue, weight_type, vertex_descriptor, std::greater< weight_type > > default_pq_gen_type;
327 Объявляет — default_pq_gen_type pq_gen( choose_param(get_param(params, boost::distance_zero_t()), weight_type(0)));
331 Объявляет — typename boost::result_of< default_pq_gen_type( const Graph&, const ArgPack&) >::type pq = pq_gen(g, params);
335 Объявляет — boost::null_visitor null_vis;
336 Объявляет — boost::mas_visitor< boost::null_visitor > default_visitor( null_vis);
338 Объявляет — vertex_descriptor v = vertex_descriptor();
339 Объявляет — boost::detail::make_property_map_from_arg_pack_gen< boost::graph::keywords::tag::vertex_assignment_map, vertex_descriptor > map_gen(v);
343 Объявляет — typename boost::detail::map_maker< Graph, ArgPack, boost::graph::keywords::tag::vertex_assignment_map, vertex_descriptor >::map_type default_map = map_gen(g, params);
347 Вызывает boost::maximum_adjacency_search(g, get(edge_weight, g), params[_visitor | default_visitor], params[_root_vertex | *vertices(g).first], params[_vertex_assignment_map | default_map], pq)
```

<a id="sym-1663135"></a>

## boost::maximum_adjacency_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 359 · function

```
void boost::maximum_adjacency_search(const Graph & g,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 359–371

```
363 Операция — typedef bgl_named_params< P, T, R > params_type;
364 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
367 Операция — typedef typename get_param_type< edge_weight_t, bgl_named_params< P, T, R > >::type W;
369 Вызывает graph::detail::mas_dispatch< W >::apply( g, arg_pack, get_param(params, edge_weight))
```

<a id="sym-1663136"></a>

## boost::graph::detail::maximum_adjacency_search_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_adjacency_search.hpp, строка 382 · function

```
void boost::graph::detail::maximum_adjacency_search_impl::operator ()(const Graph & g,const ArgPack & arg_pack) const
```

AST · строки 382–389

```
385 Операция — typedef typename get_param_type< edge_weight_t, ArgPack >::type W;
387 Вызывает graph::detail::mas_dispatch< W >::apply( g, arg_pack, get_param(arg_pack, edge_weight))
```

<a id="sym-1663137"></a>

## boost::matching_weight_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 37 · function

```
property_traits<typename property_map<Graph,edge_weight_t>::type>::value_type boost::matching_weight_sum(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 37–55

```
39 Операция — using vertex_iterator_t = typename graph_traits<Graph>::vertex_iterator;
40 Операция — using vertex_descriptor_t = typename graph_traits<Graph>::vertex_descriptor;
41 Операция — using edge_property_t = typename property_traits< typename property_map<Graph, edge_weight_t>::type>::value_type;
44 Объявляет — edge_property_t weight_sum = 0;
45 Объявляет — vertex_iterator_t vi, vi_end;
47 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
49   Объявляет — vertex_descriptor_t v = *vi;
50   Если (get(mate, v) != graph_traits<Graph>::null_vertex() && get(vm, v) < get(vm, get(mate, v)))
52     Обновляет weight_sum операцией += с get(edge_weight, g, edge(v, mate[v], g).first)
54 Возвращает weight_sum
```

<a id="sym-1663138"></a>

## boost::matching_weight_sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 60 · function

```
property_traits<typename property_map<Graph,edge_weight_t>::type>::value_type boost::matching_weight_sum(const Graph & g,MateMap mate)
```

AST · строки 60–63

```
62 Возвращает matching_weight_sum(g, mate, get(vertex_index, g))
```

<a id="sym-1663139"></a>

## boost::brute_force_matching::brute_force_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 80 · function

```
boost::brute_force_matching::brute_force_matching(const Graph & arg_g,MateMap arg_mate,VertexIndexMap arg_vm)
```

AST · строки 80–92

```
82 Инициализирует — : g(&arg_g) , vm(arg_vm) , mate_vector(num_vertices(*g)) , best_mate_vector(num_vertices(*g)) , mate(mate_vector.begin(), vm) , best_mate(best_mate_vector.begin(), vm)
89 Объявляет — vertex_iterator_t vi, vi_end;
90 Цикл — for (boost::tie(vi, vi_end) = vertices(*g); vi != vi_end; ++vi)
91   Записывает в best_mate[*vi] значение mate[*vi] = get(arg_mate, *vi)
```

<a id="sym-1663140"></a>

## boost::brute_force_matching::find_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 94 · function

```
void boost::brute_force_matching::find_matching(PropertyMap pm)
```

AST · строки 94–103

```
96 Объявляет — edge_iterator_t ei;
97 Записывает в boost::tie(ei, ei_end) значение edges(*g)
98 Вызывает select_edge(ei)
100 Объявляет — vertex_iterator_t vi, vi_end;
101 Цикл — for (boost::tie(vi, vi_end) = vertices(*g); vi != vi_end; ++vi)
102   Вызывает put(pm, *vi, best_mate[*vi])
```

<a id="sym-1663141"></a>

## boost::brute_force_matching::select_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 112 · function

```
void boost::brute_force_matching::select_edge(edge_iterator_t ei)
```

AST · строки 112–140

```
114 Если (ei == ei_end)
116   Если (matching_weight_sum(*g, mate) > matching_weight_sum(*g, best_mate))
119     Объявляет — vertex_iterator_t vi, vi_end;
120     Цикл — for (boost::tie(vi, vi_end) = vertices(*g); vi != vi_end; ++vi)
121       Записывает в best_mate[*vi] значение mate[*vi]
123   Завершает вызов без значения
126 Объявляет — vertex_descriptor_t v, w;
127 Записывает в v значение source(*ei, *g)
128 Записывает в w значение target(*ei, *g)
130 Вызывает select_edge(++ei)
132 Если (mate[v] == graph_traits<Graph>::null_vertex() && mate[w] == graph_traits<Graph>::null_vertex())
135   Записывает в mate[v] значение w
136   Записывает в mate[w] значение v
137   Вызывает select_edge(ei)
138   Записывает в mate[v] значение mate[w] = graph_traits<Graph>::null_vertex()
```

<a id="sym-1663142"></a>

## boost::brute_force_maximum_weighted_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 144 · function

```
void boost::brute_force_maximum_weighted_matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 144–151

```
147 Вызывает empty_matching<Graph, MateMap>::find_matching(g, mate)
148 Объявляет — brute_force_matching<Graph, MateMap, VertexIndexMap> brute_force_matcher( g, mate, vm);
150 Вызывает brute_force_matcher.find_matching(mate)
```

<a id="sym-1663143"></a>

## boost::brute_force_maximum_weighted_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 154 · function

```
void boost::brute_force_maximum_weighted_matching(const Graph & g,MateMap mate)
```

AST · строки 154–157

```
156 Вызывает brute_force_maximum_weighted_matching(g, mate, get(vertex_index, g))
```

<a id="sym-1663144"></a>

## boost::graph::detail::check_vertex_index_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 166 · function

```
void boost::graph::detail::check_vertex_index_range(const Graph & g,VertexIndexMap vm)
```

AST · строки 166–181

```
168 Операция — using index_t = typename property_traits<VertexIndexMap>::value_type;
169 Операция — using unsigned_index_t = typename std::make_unsigned<index_t>::type;
170 Объявляет — auto nv = num_vertices(g);
171 Объявляет — std::vector<bool> got_vertex(nv);
172 Перебор — for (const auto& x : make_iterator_range(vertices(g)))
174   Объявляет — index_t i = get(vm, x);
175   Если ((i < 0) || (static_cast<unsigned_index_t>(i) >= nv))
176     Выбрасывает исключение — throw bad_graph("Invalid vertex index.");
177   Если (got_vertex[i])
178     Выбрасывает исключение — throw bad_graph("Duplicate vertex index.");
179   Записывает в got_vertex[i] значение true
```

<a id="sym-1663145"></a>

## boost::graph::detail::check_maximum_weighted_matching_edge_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 185 · function

```
void boost::graph::detail::check_maximum_weighted_matching_edge_weights(const Graph & g,EdgeWeightMap edge_weights)
```

AST · строки 185–195

```
188 Перебор — for (const auto& e : make_iterator_range(edges(g)))
190   Объявляет — auto w = get(edge_weights, e);
191   Объявляет — auto max_weight = (std::numeric_limits<decltype(w)>::max)() / 4;
192   Если (!(w <= max_weight))
193     Выбрасывает исключение — throw bad_graph("Edge weight exceeds maximum supported value.");
```

<a id="sym-1663146"></a>

## boost::graph::detail::maximum_weighted_matching_context::blossom_t::blossom_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 257 · function

```
boost::graph::detail::maximum_weighted_matching_context::blossom_t::blossom_t(vertex_t base_vertex=graph_traits<Graph>::null_vertex (),bool is_nontrivial_blossom=false)
```

AST · строки 257–263

```
259 Инициализирует — : parent(nullptr) , base_vertex(base_vertex) , label(LABEL_NONE) , is_nontrivial_blossom(is_nontrivial_blossom)
263 Пустое тело функции.
```

<a id="sym-1663147"></a>

## boost::graph::detail::maximum_weighted_matching_context::blossom_t::nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 269 · function

```
nontrivial_blossom_t * boost::graph::detail::maximum_weighted_matching_context::blossom_t::nontrivial()
```

AST · строки 269–274

```
272 Возвращает (is_nontrivial_blossom ? static_cast<nontrivial_blossom_t*>(this) : nullptr)
```

<a id="sym-1663148"></a>

## boost::graph::detail::maximum_weighted_matching_context::blossom_t::nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 276 · function

```
const nontrivial_blossom_t * boost::graph::detail::maximum_weighted_matching_context::blossom_t::nontrivial() const
```

AST · строки 276–280

```
278 Возвращает (is_nontrivial_blossom ? static_cast<const nontrivial_blossom_t*>(this) : nullptr)
```

<a id="sym-1663149"></a>

## boost::graph::detail::maximum_weighted_matching_context::nontrivial_blossom_t::nontrivial_blossom_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 308 · function

```
boost::graph::detail::maximum_weighted_matching_context::nontrivial_blossom_t::nontrivial_blossom_t(const std::vector<blossom_t * > & blossoms,const std::deque<vertex_pair_t> & edges)
```

AST · строки 308–326

```
311 Инициализирует — : blossom_t(blossoms.front()->base_vertex, true) , dual_var(0)
314 Вызывает BOOST_ASSERT(blossoms.size() == edges.size())
315 Вызывает BOOST_ASSERT(blossoms.size() % 2 == 1)
316 Вызывает BOOST_ASSERT(blossoms.size() >= 3)
318 Объявляет — auto blossom_it = blossoms.begin();
319 Объявляет — auto blossom_end = blossoms.end();
320 Объявляет — auto edge_it = edges.begin();
321 Цикл с условием — while (blossom_it != blossom_end)
322   Вызывает subblossoms.push_back({*blossom_it, *edge_it})
323   Операция — ++blossom_it
324   Операция — ++edge_it
```

<a id="sym-1663150"></a>

## boost::graph::detail::maximum_weighted_matching_context::nontrivial_blossom_t::find_subblossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 330 · function

```
std::pair<vertices_size_t,typename std::list<sub_blossom_t>::iterator> boost::graph::detail::maximum_weighted_matching_context::nontrivial_blossom_t::find_subblossom(blossom_t * child)
```

AST · строки 330–340

```
332 Объявляет — vertices_size_t pos = 0;
333 Объявляет — auto it = subblossoms.begin();
334 Цикл с условием — while (it->blossom != child)
335   Операция — ++it
336   Операция — ++pos
337   Вызывает BOOST_ASSERT(it != subblossoms.end())
339 Возвращает std::make_pair(pos, it)
```

<a id="sym-1663151"></a>

## boost::graph::detail::maximum_weighted_matching_context::vertex_map::vertex_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 367 · function

```
boost::graph::detail::maximum_weighted_matching_context::vertex_map::vertex_map(vertices_size_t arg_size,VertexIndexMap arg_vm)
```

AST · строки 367–370

```
368 Инициализирует — : vec(arg_size) , vm(arg_vm)
370 Пустое тело функции.
```

<a id="sym-1663152"></a>

## boost::graph::detail::maximum_weighted_matching_context::vertex_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 372 · function

```
const T & boost::graph::detail::maximum_weighted_matching_context::vertex_map::operator [](const key_type & v) const
```

Границы Ctags · строки 372–375

```
374 Возвращает vec[get(vm, v)]
```

<a id="sym-1663153"></a>

## boost::graph::detail::maximum_weighted_matching_context::vertex_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 377 · function

```
T & boost::graph::detail::maximum_weighted_matching_context::vertex_map::operator [](const key_type & v)
```

Границы Ctags · строки 377–380

```
379 Возвращает vec[get(vm, v)]
```

<a id="sym-1663154"></a>

## boost::graph::detail::maximum_weighted_matching_context::least_slack_edge_t::least_slack_edge_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 389 · function

```
boost::graph::detail::maximum_weighted_matching_context::least_slack_edge_t::least_slack_edge_t()
```

AST · строки 389–389

```
389 Инициализирует — : slack(0)
389 Пустое тело функции.
```

<a id="sym-1663155"></a>

## boost::graph::detail::maximum_weighted_matching_context::least_slack_edge_t::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 391 · function

```
void boost::graph::detail::maximum_weighted_matching_context::least_slack_edge_t::update(const edge_t & e,weight_t s)
```

AST · строки 391–398

```
393 Если ((!edge.has_value()) || (s < slack))
395   Записывает в edge значение e
396   Записывает в slack значение s
```

<a id="sym-1663156"></a>

## boost::graph::detail::maximum_weighted_matching_context::maximum_weighted_matching_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 443 · function

```
boost::graph::detail::maximum_weighted_matching_context::maximum_weighted_matching_context(const Graph & arg_g,VertexIndexMap arg_vm,EdgeWeightMap weights)
```

AST · строки 443–467

```
445 Инициализирует — : g(&arg_g) , vm(arg_vm) , edge_weights(weights) , vertex_mate(num_vertices(*g), arg_vm) , trivial_blossom(num_vertices(*g), arg_vm) , vertex_top_blossom(num_vertices(*g), arg_vm) , vertex_dual(num_vertices(*g), arg_vm) , vertex_best_edge(num_vertices(*g), arg_vm)
455 Объявляет — weight_t max_weight = 0;
456 Перебор — for (const edge_t& e : make_iterator_range(edges(*g)))
457   Записывает в max_weight значение (std::max)(max_weight, get(weights, e))
458 Объявляет — weight_t init_vertex_dual = max_weight * (weight_factor / 2);
460 Перебор — for (const vertex_t& x : make_iterator_range(vertices(*g)))
462   Записывает в vertex_mate[x] значение null_vertex()
463   Записывает в trivial_blossom[x].base_vertex значение x
464   Записывает в vertex_top_blossom[x] значение &trivial_blossom[x]
465   Записывает в vertex_dual[x] значение init_vertex_dual
```

<a id="sym-1663157"></a>

## boost::graph::detail::maximum_weighted_matching_context::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 470 · function

```
vertex_t boost::graph::detail::maximum_weighted_matching_context::null_vertex()
```

AST · строки 470–473

```
472 Возвращает graph_traits<Graph>::null_vertex()
```

<a id="sym-1663158"></a>

## boost::graph::detail::maximum_weighted_matching_context::for_vertices_in_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 477 · function

```
void boost::graph::detail::maximum_weighted_matching_context::for_vertices_in_blossom(const blossom_t & blossom,Func func)
```

AST · строки 477–501

```
479 Объявляет — auto ntb = blossom.nontrivial();
480 Если (ntb)
483   Объявляет — std::vector<const nontrivial_blossom_t*> stack;
484   Вызывает stack.push_back(ntb)
485   Цикл с условием — while (!stack.empty())
486     Объявляет — auto cur = stack.back();
487     Вызывает stack.pop_back()
488     Перебор — for (const auto& sub : cur->subblossoms)
489       Записывает в ntb значение sub.blossom->nontrivial()
490       Если (ntb)
491         Вызывает stack.push_back(ntb)
492       Иначе
493         Вызывает func(sub.blossom->base_vertex)
497 Иначе
499   Вызывает func(blossom.base_vertex)
```

<a id="sym-1663159"></a>

## boost::graph::detail::maximum_weighted_matching_context::update_top_level_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 504 · function

```
void boost::graph::detail::maximum_weighted_matching_context::update_top_level_blossom(blossom_t & blossom)
```

AST · строки 504–512

```
506 Вызывает BOOST_ASSERT(!blossom.parent)
507 Вызывает for_vertices_in_blossom(blossom, [this,&blossom](vertex_t x) { vertex_top_blossom[x] = &blossom; })
```

<a id="sym-1663160"></a>

## boost::graph::detail::maximum_weighted_matching_context::update_top_level_blossom::__anona6f83a990102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 509 · function

```
boost::graph::detail::maximum_weighted_matching_context::update_top_level_blossom::__anona6f83a990102(vertex_t x)
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — [this,&blossom]
510 Записывает в vertex_top_blossom[x] значение &blossom
```

<a id="sym-1663161"></a>

## boost::graph::detail::maximum_weighted_matching_context::edge_slack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 518 · function

```
weight_t boost::graph::detail::maximum_weighted_matching_context::edge_slack(const edge_t & e) const
```

AST · строки 518–525

```
520 Объявляет — vertex_t x = source(e, *g);
521 Объявляет — vertex_t y = target(e, *g);
522 Объявляет — weight_t w = get(edge_weights, e);
523 Вызывает BOOST_ASSERT(vertex_top_blossom[x] != vertex_top_blossom[y])
524 Возвращает vertex_dual[x] + vertex_dual[y] - weight_factor * w
```

<a id="sym-1663162"></a>

## boost::graph::detail::maximum_weighted_matching_context::clear_best_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 528 · function

```
void boost::graph::detail::maximum_weighted_matching_context::clear_best_edge()
```

AST · строки 528–541

```
530 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
532   Вызывает vertex_best_edge[x].reset()
533   Вызывает trivial_blossom[x].best_edge.reset()
536 Перебор — for (nontrivial_blossom_t& b : nontrivial_blossom)
538   Вызывает b.best_edge.reset()
539   Вызывает b.best_edge_set.clear()
```

<a id="sym-1663163"></a>

## boost::graph::detail::maximum_weighted_matching_context::add_delta2_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 544 · function

```
void boost::graph::detail::maximum_weighted_matching_context::add_delta2_edge(vertex_t y,const edge_t & e,weight_t slack)
```

AST · строки 544–549

```
546 Объявляет — auto& best_edge = vertex_best_edge[y];
547 Если ((!best_edge.has_value()) || slack < edge_slack(*best_edge))
548   Записывает в best_edge значение e
```

<a id="sym-1663164"></a>

## boost::graph::detail::maximum_weighted_matching_context::get_least_slack_delta2_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 552 · function

```
least_slack_edge_t boost::graph::detail::maximum_weighted_matching_context::get_least_slack_delta2_edge()
```

AST · строки 552–565

```
554 Объявляет — least_slack_edge_t best_edge;
555 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
557   Если (vertex_top_blossom[x]->label == LABEL_NONE)
559     Объявляет — const auto& vertex_edge = vertex_best_edge[x];
560     Если (vertex_edge.has_value())
561       Вызывает best_edge.update(*vertex_edge, edge_slack(*vertex_edge))
564 Возвращает best_edge
```

<a id="sym-1663165"></a>

## boost::graph::detail::maximum_weighted_matching_context::add_delta3_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 568 · function

```
void boost::graph::detail::maximum_weighted_matching_context::add_delta3_edge(blossom_t & b,const edge_t & e,weight_t slack)
```

AST · строки 568–577

```
570 Объявляет — auto& best_edge = b.best_edge;
571 Если ((!best_edge.has_value()) || slack < edge_slack(*best_edge))
572   Записывает в best_edge значение e
574 Объявляет — auto ntb = b.nontrivial();
575 Если (ntb)
576   Вызывает ntb->best_edge_set.push_back(e)
```

<a id="sym-1663166"></a>

## boost::graph::detail::maximum_weighted_matching_context::merge_delta3_blossoms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 580 · function

```
void boost::graph::detail::maximum_weighted_matching_context::merge_delta3_blossoms(nontrivial_blossom_t & blossom)
```

AST · строки 580–650

```
584 Объявляет — std::vector<least_slack_edge_t> tmp_best_edge(num_vertices(*g));
587 Перебор — for (auto& sub : blossom.subblossoms)
589   Объявляет — blossom_t* b = sub.blossom;
590   Если (b->label == LABEL_S)
592     Вызывает b->best_edge.reset()
593     Объявляет — auto ntb = b->nontrivial();
594     Если (ntb)
597       Перебор — for (const edge_t& e : ntb->best_edge_set)
599         Объявляет — blossom_t* bx = vertex_top_blossom[source(e, *g)];
600         Объявляет — blossom_t* by = vertex_top_blossom[target(e, *g)];
601         Вызывает BOOST_ASSERT(bx == &blossom)
603         Если (bx != by)
605           Вызывает BOOST_ASSERT(by->label == LABEL_S)
606           Вызывает tmp_best_edge[get(vm, by->base_vertex)].update( e, edge_slack(e))
610       Вызывает ntb->best_edge_set.clear()
612     Иначе
616       Перебор — for (const edge_t& e : make_iterator_range(out_edges(b->base_vertex, *g)))
619         Вызывает BOOST_ASSERT(source(e, *g) == b->base_vertex)
620         Объявляет — vertex_t y = target(e, *g);
621         Объявляет — blossom_t* by = vertex_top_blossom[y];
624         Если ((by != &blossom) && (by->label == LABEL_S) && (get(edge_weights, e) >= 0))
628           Вызывает tmp_best_edge[get(vm, by->base_vertex)].update( e, edge_slack(e))
638 Вызывает BOOST_ASSERT(blossom.best_edge_set.empty())
639 Вызывает BOOST_ASSERT(!blossom.best_edge.has_value())
640 Объявляет — least_slack_edge_t best_edge;
641 Перебор — for (const least_slack_edge_t& item : tmp_best_edge)
643   Если (item.edge.has_value())
645     Вызывает blossom.best_edge_set.push_back(*item.edge)
646     Вызывает best_edge.update(*item.edge, item.slack)
649 Записывает в blossom.best_edge значение best_edge.edge
```

<a id="sym-1663167"></a>

## boost::graph::detail::maximum_weighted_matching_context::get_least_slack_delta3_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 653 · function

```
least_slack_edge_t boost::graph::detail::maximum_weighted_matching_context::get_least_slack_delta3_edge()
```

AST · строки 653–666

```
655 Объявляет — least_slack_edge_t best_edge;
657 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
659   Объявляет — blossom_t* b = vertex_top_blossom[x];
660   Вызывает BOOST_ASSERT(!b->parent)
661   Если ((b->label == LABEL_S) && (b->best_edge.has_value()))
662     Вызывает best_edge.update(*b->best_edge, edge_slack(*b->best_edge))
665 Возвращает best_edge
```

<a id="sym-1663168"></a>

## boost::graph::detail::maximum_weighted_matching_context::add_vertices_to_scan_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 669 · function

```
void boost::graph::detail::maximum_weighted_matching_context::add_vertices_to_scan_queue(blossom_t & blossom)
```

AST · строки 669–676

```
671 Вызывает for_vertices_in_blossom(blossom, [this](vertex_t x) { scan_queue.push_back(x); })
```

<a id="sym-1663169"></a>

## boost::graph::detail::maximum_weighted_matching_context::add_vertices_to_scan_queue::__anona6f83a990202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 673 · function

```
boost::graph::detail::maximum_weighted_matching_context::add_vertices_to_scan_queue::__anona6f83a990202(vertex_t x)
```

Лямбда AST · строки 673–675

```
672 Захват лямбды — [this]
674 Вызывает scan_queue.push_back(x)
```

<a id="sym-1663170"></a>

## boost::graph::detail::maximum_weighted_matching_context::trace_alternating_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 679 · function

```
alternating_path_t boost::graph::detail::maximum_weighted_matching_context::trace_alternating_paths(vertex_t x,vertex_t y)
```

AST · строки 679–715

```
682 Объявляет — alternating_path_t path;
683 Вызывает path.emplace_back(x, y)
686 Цикл с условием — while (x != null_vertex())
688   Объявляет — blossom_t* bx = vertex_top_blossom[x];
689   Записывает в x значение bx->tree_edge.first
690   Если (x != null_vertex())
691     Вызывает path.push_front(bx->tree_edge)
695 Цикл с условием — while (y != null_vertex())
697   Объявляет — blossom_t* by = vertex_top_blossom[y];
698   Записывает в y значение by->tree_edge.first
699   Если (y != null_vertex())
700     Вызывает path.emplace_back(by->tree_edge.second, y)
704 Цикл с условием — while (path.front().second == path.back().first)
706   Вызывает BOOST_ASSERT(path.size() > 2)
707   Вызывает path.pop_front()
708   Вызывает path.pop_back()
712 Вызывает BOOST_ASSERT(path.size() % 2 == 1)
714 Возвращает path
```

<a id="sym-1663171"></a>

## boost::graph::detail::maximum_weighted_matching_context::make_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 718 · function

```
void boost::graph::detail::maximum_weighted_matching_context::make_blossom(const alternating_path_t & path)
```

AST · строки 718–762

```
720 Вызывает BOOST_ASSERT(path.size() % 2 == 1)
721 Вызывает BOOST_ASSERT(path.size() >= 3)
724 Объявляет — std::vector<blossom_t*> subblossoms;
725 Вызывает subblossoms.reserve(path.size())
726 Перебор — for (const vertex_pair_t& edge : path)
727   Вызывает subblossoms.push_back(vertex_top_blossom[edge.first])
730 Объявляет — vertices_size_t pos = 0;
731 Перебор — for (const vertex_pair_t& edge : path)
733   Записывает в pos значение (pos + 1) % subblossoms.size()
734   Вызывает BOOST_ASSERT(vertex_top_blossom[edge.second] == subblossoms[pos])
738 Вызывает nontrivial_blossom.emplace_back(subblossoms, path)
739 Объявляет — nontrivial_blossom_t& blossom = nontrivial_blossom.back();
743 Перебор — for (blossom_t* b : subblossoms)
745   Вызывает BOOST_ASSERT(!b->parent)
746   Записывает в b->parent значение &blossom
747   Если (b->label == LABEL_T)
748     Вызывает add_vertices_to_scan_queue(*b)
752 Вызывает update_top_level_blossom(blossom)
755 Вызывает BOOST_ASSERT(subblossoms.front()->label == LABEL_S)
756 Записывает в blossom.label значение LABEL_S
757 Записывает в blossom.tree_edge значение subblossoms.front()->tree_edge
758 Записывает в blossom.tree_root значение subblossoms.front()->tree_root
761 Вызывает merge_delta3_blossoms(blossom)
```

<a id="sym-1663172"></a>

## boost::graph::detail::maximum_weighted_matching_context::expand_t_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 765 · function

```
void boost::graph::detail::maximum_weighted_matching_context::expand_t_blossom(nontrivial_blossom_t * blossom)
```

AST · строки 765–837

```
767 Вызывает BOOST_ASSERT(!blossom->parent)
768 Вызывает BOOST_ASSERT(blossom->label == LABEL_T)
771 Перебор — for (const auto& sub : blossom->subblossoms)
773   Объявляет — blossom_t* b = sub.blossom;
774   Вызывает BOOST_ASSERT(b->parent == blossom)
775   Записывает в b->parent значение nullptr
776   Записывает в b->label значение LABEL_NONE
777   Вызывает update_top_level_blossom(*b)
783 Объявляет — blossom_t* entry = vertex_top_blossom[blossom->tree_edge.second];
785 Объявляет — auto subblossom_loc = blossom->find_subblossom(entry);
786 Объявляет — auto entry_pos = subblossom_loc.first;
787 Объявляет — auto entry_it = subblossom_loc.second;
790 Объявляет — vertex_t x, y;
791 Записывает в std::tie(x, y) значение blossom->tree_edge
794 Объявляет — auto sub_it = entry_it;
795 Если (entry_pos % 2 == 0)
798   Объявляет — auto sub_begin = blossom->subblossoms.begin();
799   Цикл с условием — while (sub_it != sub_begin)
801     Вызывает extend_tree_s_to_t(x, y)
802     Операция — --sub_it
803     Вызывает BOOST_ASSERT(sub_it != sub_begin)
804     Операция — --sub_it
805     Записывает в std::tie(y, x) значение sub_it->edge
808 Иначе
811   Объявляет — auto sub_end = blossom->subblossoms.end();
812   Цикл с условием — while (sub_it != sub_end)
813     Вызывает extend_tree_s_to_t(x, y)
814     Операция — ++sub_it
815     Вызывает BOOST_ASSERT(sub_it != sub_end)
816     Записывает в std::tie(x, y) значение sub_it->edge
817     Операция — ++sub_it
822 Объявляет — blossom_t* base = blossom->subblossoms.front().blossom;
823 Записывает в base->label значение LABEL_T
824 Записывает в base->tree_edge значение std::make_pair(x, y)
825 Записывает в base->tree_root значение blossom->tree_root
828 Объявляет — auto blossom_it = std::find_if( nontrivial_blossom.begin(), nontrivial_blossom.end(), [blossom](const nontrivial_blossom_t& b) { return (&b == blossom); });
835 Вызывает BOOST_ASSERT(blossom_it != nontrivial_blossom.end())
836 Вызывает nontrivial_blossom.erase(blossom_it)
```

<a id="sym-1663173"></a>

## boost::graph::detail::maximum_weighted_matching_context::expand_t_blossom::__anona6f83a990302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 832 · function

```
boost::graph::detail::maximum_weighted_matching_context::expand_t_blossom::__anona6f83a990302(const nontrivial_blossom_t& b)
```

Лямбда AST · строки 832–834

```
831 Захват лямбды — [blossom]
833 Возвращает (&b == blossom)
```

<a id="sym-1663174"></a>

## boost::graph::detail::maximum_weighted_matching_context::augment_blossom_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 839 · function

```
void boost::graph::detail::maximum_weighted_matching_context::augment_blossom_rec(nontrivial_blossom_t & blossom,blossom_t & entry,std::stack<std::pair<nontrivial_blossom_t *,blossom_t * >> & stack)
```

AST · строки 839–898

```
843 Объявляет — auto subblossom_loc = blossom.find_subblossom(&entry);
844 Объявляет — auto entry_pos = subblossom_loc.first;
845 Объявляет — auto entry_it = subblossom_loc.second;
848 Объявляет — auto sub_begin = blossom.subblossoms.begin();
849 Объявляет — auto sub_end = blossom.subblossoms.end();
850 Объявляет — auto sub_it = entry_it;
851 Цикл с условием — while ((sub_it != sub_begin) && (sub_it != sub_end))
852   Объявляет — vertex_t x, y;
853   Объявляет — blossom_t* bx;
854   Объявляет — blossom_t* by;
856   Если (entry_pos % 2 == 0)
859     Операция — --sub_it
860     Записывает в by значение sub_it->blossom
861     Вызывает BOOST_ASSERT(sub_it != sub_begin)
862     Операция — --sub_it
863     Записывает в bx значение sub_it->blossom
864     Записывает в std::tie(x, y) значение sub_it->edge
866   Иначе
869     Операция — ++sub_it
870     Вызывает BOOST_ASSERT(sub_it != sub_end)
871     Записывает в std::tie(x, y) значение sub_it->edge
872     Записывает в bx значение sub_it->blossom
873     Операция — ++sub_it
874     Записывает в by значение (sub_it == sub_end) ? blossom.subblossoms.front().blossom : sub_it->blossom
880   Записывает в vertex_mate[x] значение y
881   Записывает в vertex_mate[y] значение x
884   Объявляет — auto bx_ntb = bx->nontrivial();
885   Если (bx_ntb)
886     Вызывает stack.emplace(bx_ntb, &trivial_blossom[x])
888   Объявляет — auto by_ntb = by->nontrivial();
889   Если (by_ntb)
890     Вызывает stack.emplace(by_ntb, &trivial_blossom[y])
894 Если (entry_it != sub_begin)
895   Вызывает blossom.subblossoms.splice( sub_begin, blossom.subblossoms, entry_it, sub_end)
897 Записывает в blossom.base_vertex значение entry.base_vertex
```

<a id="sym-1663175"></a>

## boost::graph::detail::maximum_weighted_matching_context::augment_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 900 · function

```
void boost::graph::detail::maximum_weighted_matching_context::augment_blossom(nontrivial_blossom_t & blossom,blossom_t & entry)
```

AST · строки 900–921

```
903 Объявляет — std::stack<std::pair<nontrivial_blossom_t*, blossom_t*>> stack;
904 Вызывает stack.emplace(&blossom, &entry)
906 Цикл с условием — while (!stack.empty())
907   Объявляет — nontrivial_blossom_t* outer_blossom;
908   Объявляет — blossom_t* inner_entry;
909   Записывает в std::tie(outer_blossom, inner_entry) значение stack.top()
911   Объявляет — nontrivial_blossom_t* inner_blossom = inner_entry->parent;
912   Вызывает BOOST_ASSERT(inner_blossom)
914   Если (inner_blossom != outer_blossom)
915     Записывает в stack.top() значение std::make_pair(outer_blossom, inner_blossom)
916   Иначе
917     Вызывает stack.pop()
919   Вызывает augment_blossom_rec(*inner_blossom, *inner_entry, stack)
```

<a id="sym-1663176"></a>

## boost::graph::detail::maximum_weighted_matching_context::augment_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 924 · function

```
void boost::graph::detail::maximum_weighted_matching_context::augment_matching(const alternating_path_t & path)
```

AST · строки 924–957

```
926 Вызывает BOOST_ASSERT(path.size() % 2 == 1)
929 Объявляет — auto path_it = path.begin();
930 Объявляет — auto path_end = path.end();
931 Цикл с условием — while (path_it != path_end)
933   Объявляет — vertex_t x = path_it->first;
934   Объявляет — vertex_t y = path_it->second;
937   Объявляет — blossom_t* bx = vertex_top_blossom[x];
938   Объявляет — auto bx_ntb = bx->nontrivial();
939   Если (bx_ntb)
940     Вызывает augment_blossom(*bx_ntb, trivial_blossom[x])
942   Объявляет — blossom_t* by = vertex_top_blossom[y];
943   Объявляет — auto by_ntb = by->nontrivial();
944   Если (by_ntb)
945     Вызывает augment_blossom(*by_ntb, trivial_blossom[y])
948   Записывает в vertex_mate[x] значение y
949   Записывает в vertex_mate[y] значение x
952   Операция — ++path_it
953   Если (path_it == path_end)
954     Выходит из ближайшего цикла или switch — break;
955   Операция — ++path_it
```

<a id="sym-1663177"></a>

## boost::graph::detail::maximum_weighted_matching_context::refresh_scan_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 963 · function

```
void boost::graph::detail::maximum_weighted_matching_context::refresh_scan_queue()
```

AST · строки 963–972

```
965 Объявляет — std::deque<vertex_t> new_scan_queue;
966 Перебор — for (const vertex_t& x : scan_queue)
968   Если (vertex_top_blossom[x]->label == LABEL_S)
969     Вызывает new_scan_queue.push_back(x)
971 Записывает в scan_queue значение std::move(new_scan_queue)
```

<a id="sym-1663178"></a>

## boost::graph::detail::maximum_weighted_matching_context::refresh_delta3_blossom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 975 · function

```
void boost::graph::detail::maximum_weighted_matching_context::refresh_delta3_blossom(blossom_t & b)
```

AST · строки 975–1029

```
978 Если (!b.best_edge.has_value())
979   Завершает вызов без значения
981 Объявляет — auto ntb = b.nontrivial();
982 Если (ntb)
985   Объявляет — least_slack_edge_t best_edge;
986   Объявляет — auto it = ntb->best_edge_set.begin();
987   Объявляет — auto it_end = ntb->best_edge_set.end();
988   Цикл с условием — while (it != it_end)
990     Объявляет — vertex_t y = target(*it, *g);
991     Объявляет — blossom_t* by = vertex_top_blossom[y];
992     Вызывает BOOST_ASSERT(by != &b)
993     Если (by->label == LABEL_S)
995       Вызывает best_edge.update(*it, edge_slack(*it))
996       Операция — ++it
998     Иначе
1001       Записывает в it значение ntb->best_edge_set.erase(it)
1004   Записывает в b.best_edge значение best_edge.edge
1006 Иначе
1010   Объявляет — vertex_t x = b.base_vertex;
1011   Объявляет — vertex_t y = target(*b.best_edge, *g);
1012   Объявляет — blossom_t* by = vertex_top_blossom[y];
1013   Вызывает BOOST_ASSERT(by != &b)
1014   Если (by->label != LABEL_S)
1017     Объявляет — least_slack_edge_t best_edge;
1018     Перебор — for (const edge_t& e : make_iterator_range(out_edges(x, *g)))
1020       Вызывает BOOST_ASSERT(source(e, *g) == x)
1021       Записывает в y значение target(e, *g)
1022       Записывает в by значение vertex_top_blossom[y]
1023       Если ((by != &b) && (by->label == LABEL_S))
1024         Вызывает best_edge.update(e, edge_slack(e))
1026     Записывает в b.best_edge значение best_edge.edge
```

<a id="sym-1663179"></a>

## boost::graph::detail::maximum_weighted_matching_context::recompute_vertex_best_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1032 · function

```
void boost::graph::detail::maximum_weighted_matching_context::recompute_vertex_best_edge(vertex_t x)
```

AST · строки 1032–1045

```
1034 Объявляет — least_slack_edge_t best_edge;
1036 Перебор — for (const edge_t& e : make_iterator_range(out_edges(x, *g)))
1038   Вызывает BOOST_ASSERT(source(e, *g) == x)
1039   Объявляет — vertex_t y = target(e, *g);
1040   Объявляет — blossom_t* by = vertex_top_blossom[y];
1041   Если (by->label == LABEL_S)
1042     Вызывает best_edge.update(e, edge_slack(e))
1044 Записывает в vertex_best_edge[x] значение best_edge.edge
```

<a id="sym-1663180"></a>

## boost::graph::detail::maximum_weighted_matching_context::remove_alternating_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1048 · function

```
void boost::graph::detail::maximum_weighted_matching_context::remove_alternating_tree(vertex_t r1,vertex_t r2)
```

AST · строки 1048–1124

```
1051 Объявляет — std::vector<blossom_t*> former_s_blossoms;
1052 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1054   Объявляет — blossom_t* b = vertex_top_blossom[x];
1055   Если ((!b->parent) && (b->label != LABEL_NONE) && (b->tree_root == r1 || b->tree_root == r2))
1060     Если (b->label == LABEL_S)
1061       Вызывает former_s_blossoms.push_back(b)
1064     Записывает в b->label значение LABEL_NONE
1068 Объявляет — vertex_map<char> blossom_recompute_best_edge(num_vertices(*g), vm);
1069 Объявляет — vertex_map<char> vertex_recompute_best_edge(num_vertices(*g), vm);
1072 Перебор — for (blossom_t* b : former_s_blossoms)
1075   Вызывает b->best_edge.reset()
1076   Объявляет — auto ntb = b->nontrivial();
1077   Если (ntb)
1078     Вызывает ntb->best_edge_set.clear()
1081   Вызывает for_vertices_in_blossom(*b, [&](vertex_t x) { // Mark former S-vertices. vertex_recompute_best_edge[x] = 1; for (const edge_t& e : make_iterator_range(out_edges(x, *g))) { // Mark S-blossoms adjacent to the former S-blossom. BOOST_ASSERT(source(e, *g) == x); vertex_t y = target(e, *g); blossom_t* by = vertex_top_blossom[y]; if (by->label == LABEL_S) blossom_recompute_best_edge[by->base_vertex] = 1; // Mark non-S-vertices with least-slack edge to // former S-blossom. if (by->label != LABEL_S) { const auto& best_edge = vertex_best_edge[y]; if (best_edge.has_value() && (*best_edge == e)) vertex_recompute_best_edge[y] = 1; } } })
1110 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1112   Если (blossom_recompute_best_edge[x])
1113     Вызывает refresh_delta3_blossom(*vertex_top_blossom[x])
1117 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1119   Если (vertex_recompute_best_edge[x])
1120     Вызывает recompute_vertex_best_edge(x)
1123 Вызывает refresh_scan_queue()
```

<a id="sym-1663181"></a>

## boost::graph::detail::maximum_weighted_matching_context::remove_alternating_tree::__anona6f83a990402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1083 · function

```
boost::graph::detail::maximum_weighted_matching_context::remove_alternating_tree::__anona6f83a990402(vertex_t x)
```

Лямбда AST · строки 1083–1106

```
1082 Захват лямбды — [&]
1085 Записывает в vertex_recompute_best_edge[x] значение 1
1087 Перебор — for (const edge_t& e : make_iterator_range(out_edges(x, *g)))
1091   Вызывает BOOST_ASSERT(source(e, *g) == x)
1092   Объявляет — vertex_t y = target(e, *g);
1093   Объявляет — blossom_t* by = vertex_top_blossom[y];
1094   Если (by->label == LABEL_S)
1095     Записывает в blossom_recompute_best_edge[by->base_vertex] значение 1
1099   Если (by->label != LABEL_S)
1101     Объявляет — const auto& best_edge = vertex_best_edge[y];
1102     Если (best_edge.has_value() && (*best_edge == e))
1103       Записывает в vertex_recompute_best_edge[y] значение 1
```

<a id="sym-1663182"></a>

## boost::graph::detail::maximum_weighted_matching_context::extend_tree_s_to_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1133 · function

```
void boost::graph::detail::maximum_weighted_matching_context::extend_tree_s_to_t(vertex_t x,vertex_t y)
```

AST · строки 1133–1155

```
1135 Объявляет — blossom_t* bx = vertex_top_blossom[x];
1136 Объявляет — blossom_t* by = vertex_top_blossom[y];
1138 Вызывает BOOST_ASSERT(bx->label == LABEL_S)
1139 Вызывает BOOST_ASSERT(by->label == LABEL_NONE)
1140 Записывает в by->label значение LABEL_T
1141 Записывает в by->tree_edge значение std::make_pair(x, y)
1142 Записывает в by->tree_root значение bx->tree_root
1144 Объявляет — vertex_t y2 = by->base_vertex;
1145 Объявляет — vertex_t z = vertex_mate[y2];
1146 Вызывает BOOST_ASSERT(z != null_vertex())
1148 Объявляет — blossom_t* bz = vertex_top_blossom[z];
1149 Вызывает BOOST_ASSERT(bz->label == LABEL_NONE)
1150 Вызывает BOOST_ASSERT(!bz->best_edge.has_value())
1151 Записывает в bz->label значение LABEL_S
1152 Записывает в bz->tree_edge значение std::make_pair(y2, z)
1153 Записывает в bz->tree_root значение by->tree_root
1154 Вызывает add_vertices_to_scan_queue(*bz)
```

<a id="sym-1663183"></a>

## boost::graph::detail::maximum_weighted_matching_context::add_s_to_s_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1168 · function

```
bool boost::graph::detail::maximum_weighted_matching_context::add_s_to_s_edge(vertex_t x,vertex_t y)
```

AST · строки 1168–1195

```
1170 Объявляет — blossom_t* bx = vertex_top_blossom[x];
1171 Объявляет — blossom_t* by = vertex_top_blossom[y];
1172 Вызывает BOOST_ASSERT(bx->label == LABEL_S)
1173 Вызывает BOOST_ASSERT(by->label == LABEL_S)
1174 Вызывает BOOST_ASSERT(bx != by)
1176 Объявляет — alternating_path_t path = trace_alternating_paths(x, y);
1179 Объявляет — blossom_t* b1 = vertex_top_blossom[path.front().first];
1180 Объявляет — blossom_t* b2 = vertex_top_blossom[path.back().second];
1181 Если (b1 == b2)
1183   Вызывает make_blossom(path)
1184   Возвращает false
1186 Иначе
1189   Вызывает remove_alternating_tree(bx->tree_root, by->tree_root)
1192   Вызывает augment_matching(path)
1193   Возвращает true
```

<a id="sym-1663184"></a>

## boost::graph::detail::maximum_weighted_matching_context::scan_new_s_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1202 · function

```
bool boost::graph::detail::maximum_weighted_matching_context::scan_new_s_vertices()
```

AST · строки 1202–1256

```
1204 Цикл с условием — while (!scan_queue.empty())
1206   Объявляет — vertex_t x = scan_queue.front();
1207   Вызывает scan_queue.pop_front()
1209   Вызывает BOOST_ASSERT(vertex_top_blossom[x]->label == LABEL_S)
1211   Перебор — for (const edge_t& e : make_iterator_range(out_edges(x, *g)))
1213     Вызывает BOOST_ASSERT(source(e, *g) == x)
1214     Объявляет — vertex_t y = target(e, *g);
1218     Объявляет — blossom_t* bx = vertex_top_blossom[x];
1219     Объявляет — blossom_t* by = vertex_top_blossom[y];
1222     Если (bx == by)
1223       Переходит к следующей итерации — continue;
1226     Если (get(edge_weights, e) < 0)
1227       Переходит к следующей итерации — continue;
1229     Объявляет — weight_t slack = edge_slack(e);
1230     Если (slack <= 0)
1233       Если (by->label == LABEL_NONE)
1234         Вызывает extend_tree_s_to_t(x, y)
1235       Иначе
1235         Если (by->label == LABEL_S)
1237           Объявляет — bool augmented = add_s_to_s_edge(x, y);
1238           Если (augmented)
1239             Возвращает true
1242     Иначе
1245       Если (by->label == LABEL_S)
1246         Вызывает add_delta3_edge(*bx, e, slack)
1250     Если (by->label != LABEL_S)
1251       Вызывает add_delta2_edge(y, e, slack)
1255 Возвращает false
```

<a id="sym-1663185"></a>

## boost::graph::detail::maximum_weighted_matching_context::calc_dual_delta_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1259 · function

```
delta_step_t boost::graph::detail::maximum_weighted_matching_context::calc_dual_delta_step()
```

AST · строки 1259–1304

```
1261 Объявляет — delta_step_t delta{};
1264 Записывает в delta.kind значение 1
1265 Записывает в delta.value значение (std::numeric_limits<weight_t>::max)()
1266 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1268   Если (vertex_top_blossom[x]->label == LABEL_S)
1269     Записывает в delta.value значение (std::min)(delta.value, vertex_dual[x])
1273 Объявляет — least_slack_edge_t best_edge = get_least_slack_delta2_edge();
1274 Если (best_edge.edge.has_value() && (best_edge.slack <= delta.value))
1276   Записывает в delta.kind значение 2
1277   Записывает в delta.edge значение *best_edge.edge
1278   Записывает в delta.value значение best_edge.slack
1282 Записывает в best_edge значение get_least_slack_delta3_edge()
1283 Если (best_edge.edge.has_value() && (best_edge.slack / 2 <= delta.value))
1285   Записывает в delta.kind значение 3
1286   Записывает в delta.edge значение *best_edge.edge
1287   Записывает в delta.value значение best_edge.slack / 2
1291 Перебор — for (nontrivial_blossom_t& blossom : nontrivial_blossom)
1293   Если ((!blossom.parent) && (blossom.label == LABEL_T) && (blossom.dual_var / 2 <= delta.value))
1297     Записывает в delta.kind значение 4
1298     Записывает в delta.blossom значение &blossom
1299     Записывает в delta.value значение blossom.dual_var / 2
1303 Возвращает delta
```

<a id="sym-1663186"></a>

## boost::graph::detail::maximum_weighted_matching_context::apply_delta_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1307 · function

```
void boost::graph::detail::maximum_weighted_matching_context::apply_delta_step(weight_t delta)
```

AST · строки 1307–1328

```
1309 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1311   Объявляет — blossom_t* b = vertex_top_blossom[x];
1312   Если (b->label == LABEL_S)
1313     Обновляет vertex_dual[x] операцией -= с delta
1314   Иначе
1314     Если (b->label == LABEL_T)
1315       Обновляет vertex_dual[x] операцией += с delta
1318 Перебор — for (nontrivial_blossom_t& blossom : nontrivial_blossom)
1320   Если (!blossom.parent)
1322     Если (blossom.label == LABEL_S)
1323       Обновляет blossom.dual_var операцией += с 2 * delta
1324     Иначе
1324       Если (blossom.label == LABEL_T)
1325         Обновляет blossom.dual_var операцией -= с 2 * delta
```

<a id="sym-1663187"></a>

## boost::graph::detail::maximum_weighted_matching_context::run_stage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1336 · function

```
bool boost::graph::detail::maximum_weighted_matching_context::run_stage()
```

AST · строки 1336–1375

```
1339 Цикл с условием — while (true)
1340   Объявляет — bool augmented = scan_new_s_vertices();
1341   Если (augmented)
1342     Возвращает true
1344   Объявляет — delta_step_t delta = calc_dual_delta_step();
1345   Вызывает apply_delta_step(delta.value)
1347   Если (delta.kind == 2)
1349     Объявляет — vertex_t x = source(delta.edge, *g);
1350     Объявляет — vertex_t y = target(delta.edge, *g);
1351     Если (vertex_top_blossom[x]->label != LABEL_S)
1352       Вызывает std::swap(x, y)
1353     Вызывает extend_tree_s_to_t(x, y)
1355   Иначе
1355     Если (delta.kind == 3)
1357       Объявляет — vertex_t x = source(delta.edge, *g);
1358       Объявляет — vertex_t y = target(delta.edge, *g);
1359       Записывает в augmented значение add_s_to_s_edge(x, y)
1360       Если (augmented)
1361         Возвращает true
1363     Иначе
1363       Если (delta.kind == 4)
1365         Вызывает BOOST_ASSERT(delta.blossom)
1366         Вызывает expand_t_blossom(delta.blossom)
1368       Иначе
1371         Вызывает BOOST_ASSERT(delta.kind == 1)
1372         Возвращает false
```

<a id="sym-1663188"></a>

## boost::graph::detail::maximum_weighted_matching_context::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1378 · function

```
void boost::graph::detail::maximum_weighted_matching_context::run()
```

AST · строки 1378–1399

```
1381 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1383   Вызывает BOOST_ASSERT(vertex_mate[x] == null_vertex())
1384   Объявляет — blossom_t* bx = vertex_top_blossom[x];
1385   Вызывает BOOST_ASSERT(bx->label == LABEL_NONE)
1386   Вызывает BOOST_ASSERT(bx->base_vertex == x)
1387   Записывает в bx->label значение LABEL_S
1388   Записывает в bx->tree_edge значение std::make_pair(null_vertex(), x)
1389   Записывает в bx->tree_root значение x
1390   Вызывает scan_queue.push_back(x)
1394 Цикл с условием — while (run_stage())
1394   Операция — ;
1397 Вызывает scan_queue.clear()
1398 Вызывает clear_best_edge()
```

<a id="sym-1663189"></a>

## boost::graph::detail::maximum_weighted_matching_context::extract_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1403 · function

```
void boost::graph::detail::maximum_weighted_matching_context::extract_matching(MateMap mate)
```

AST · строки 1403–1407

```
1405 Перебор — for (vertex_t x : make_iterator_range(vertices(*g)))
1406   Вызывает put(mate, x, vertex_mate[x])
```

<a id="sym-1663190"></a>

## boost::maximum_weighted_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1440 · function

```
void boost::maximum_weighted_matching(const Graph & g,MateMap mate,VertexIndexMap vm,EdgeWeightMap weights)
```

AST · строки 1440–1463

```
1443 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept<Graph>))
1444 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept<Graph>))
1445 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept<Graph>))
1446 Вызывает BOOST_STATIC_ASSERT(is_undirected_graph<Graph>::value)
1448 Операция — using vertex_t = typename graph_traits<Graph>::vertex_descriptor;
1449 Операция — using edge_t = typename graph_traits<Graph>::edge_descriptor;
1450 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept<MateMap, vertex_t>))
1451 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept<VertexIndexMap, vertex_t>))
1453 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept<EdgeWeightMap, edge_t>))
1455 Вызывает graph::detail::check_vertex_index_range(g, vm)
1456 Вызывает graph::detail::check_maximum_weighted_matching_edge_weights(g, weights)
1458 Объявляет — graph::detail::maximum_weighted_matching_context< Graph, VertexIndexMap, EdgeWeightMap> matching(g, vm, weights);
1461 Вызывает matching.run()
1462 Вызывает matching.extract_matching(mate)
```

<a id="sym-1663191"></a>

## boost::maximum_weighted_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1471 · function

```
void boost::maximum_weighted_matching(const Graph & g,MateMap mate,VertexIndexMap vm)
```

AST · строки 1471–1475

```
1474 Вызывает maximum_weighted_matching(g, mate, vm, get(edge_weight, g))
```

<a id="sym-1663192"></a>

## boost::maximum_weighted_matching

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/maximum_weighted_matching.hpp, строка 1484 · function

```
void boost::maximum_weighted_matching(const Graph & g,MateMap mate)
```

AST · строки 1484–1487

```
1486 Вызывает maximum_weighted_matching(g, mate, get(vertex_index, g))
```

<a id="sym-1663193"></a>

## boost::property_map_equivalent::property_map_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 61 · function

```
boost::property_map_equivalent::property_map_equivalent(const PropertyMapFirst property_map1,const PropertyMapSecond property_map2)
```

AST · строки 61–65

```
63 Инициализирует — : m_property_map1(property_map1), m_property_map2(property_map2)
64 Пустое тело функции.
```

<a id="sym-1663194"></a>

## boost::property_map_equivalent::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 68 · function

```
bool boost::property_map_equivalent::operator ()(const ItemFirst item1,const ItemSecond item2)
```

AST · строки 68–71

```
70 Возвращает (get(m_property_map1, item1) == get(m_property_map2, item2))
```

<a id="sym-1663195"></a>

## boost::make_property_map_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 82 · function

```
property_map_equivalent<PropertyMapFirst,PropertyMapSecond> boost::make_property_map_equivalent(const PropertyMapFirst property_map1,const PropertyMapSecond property_map2)
```

AST · строки 82–88

```
86 Возвращает (property_map_equivalent< PropertyMapFirst, PropertyMapSecond >( property_map1, property_map2))
```

<a id="sym-1663196"></a>

## boost::always_equivalent::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 96 · function

```
bool boost::always_equivalent::operator ()(const ItemFirst &,const ItemSecond &)
```

AST · строки 96–99

```
98 Возвращает (true)
```

<a id="sym-1663197"></a>

## boost::detail::can_extend_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 116 · function

```
bool boost::detail::can_extend_graph(const GraphFirst & graph1,const GraphSecond & graph2,CorrespondenceMapFirstToSecond correspondence_map_1_to_2,CorrespondenceMapSecondToFirst,typename graph_traits<GraphFirst>::vertices_size_type subgraph_size,typename graph_traits<GraphFirst>::vertex_descriptor new_vertex1,typename graph_traits<GraphSecond>::vertex_descriptor new_vertex2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs)
```

AST · строки 116–274

```
126 Операция — typedef typename graph_traits< GraphSecond >::vertex_descriptor VertexSecond;
129 Операция — typedef typename graph_traits< GraphFirst >::edge_descriptor EdgeFirst;
130 Операция — typedef typename graph_traits< GraphSecond >::edge_descriptor EdgeSecond;
134 Если (!vertices_equivalent(new_vertex1, new_vertex2))
136   Возвращает (false)
140 Если (subgraph_size == 0)
142   Возвращает (true)
145 Объявляет — bool has_one_edge = false;
148 Вложенное определение — BGL_FORALL_VERTICES_T(existing_vertex1, graph1, GraphFirst)
268 Если (only_connected_subgraphs && !has_one_edge)
270   Возвращает (false)
273 Возвращает (true)
```

<a id="sym-1663198"></a>

## boost::detail::mcgregor_common_subgraphs_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 290 · function

```
bool boost::detail::mcgregor_common_subgraphs_internal(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst & vindex_map1,const VertexIndexMapSecond & vindex_map2,CorrespondenceMapFirstToSecond correspondence_map_1_to_2,CorrespondenceMapSecondToFirst correspondence_map_2_to_1,VertexStackFirst & vertex_stack1,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphInternalCallback subgraph_callback)
```

AST · строки 290–410

```
301 Операция — typedef typename graph_traits< GraphFirst >::vertex_descriptor VertexFirst;
303 Операция — typedef typename graph_traits< GraphSecond >::vertex_descriptor VertexSecond;
305 Операция — typedef typename graph_traits< GraphFirst >::vertices_size_type VertexSizeFirst;
309 Объявляет — typename graph_traits< GraphFirst >::vertex_iterator vertex1_iter, vertex1_end;
312 Объявляет — typename graph_traits< GraphSecond >::vertex_iterator vertex2_begin, vertex2_end, vertex2_iter;
315 Записывает в boost::tie(vertex1_iter, vertex1_end) значение vertices(graph1)
316 Записывает в boost::tie(vertex2_begin, vertex2_end) значение vertices(graph2)
317 Записывает в vertex2_iter значение vertex2_begin
320 Вложенное определение — BGL_FORALL_VERTICES_T(new_vertex1, graph1, GraphFirst)
409 Возвращает (true)
```

<a id="sym-1663199"></a>

## boost::detail::mcgregor_common_subgraphs_internal_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 418 · function

```
void boost::detail::mcgregor_common_subgraphs_internal_init(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphInternalCallback subgraph_callback)
```

AST · строки 418–458

```
427 Операция — typedef mcgregor_common_subgraph_traits< GraphFirst, GraphSecond, VertexIndexMapFirst, VertexIndexMapSecond > SubGraphTraits;
431 Объявляет — typename SubGraphTraits::correspondence_map_first_to_second_type correspondence_map_1_to_2(num_vertices(graph1), vindex_map1);
434 Вложенное определение — BGL_FORALL_VERTICES_T(vertex1, graph1, GraphFirst)
440 Объявляет — typename SubGraphTraits::correspondence_map_second_to_first_type correspondence_map_2_to_1(num_vertices(graph2), vindex_map2);
443 Вложенное определение — BGL_FORALL_VERTICES_T(vertex2, graph2, GraphSecond)
449 Операция — typedef typename graph_traits< GraphFirst >::vertex_descriptor VertexFirst;
452 Объявляет — std::stack< VertexFirst > vertex_stack1;
454 Вызывает mcgregor_common_subgraphs_internal(graph1, graph2, vindex_map1, vindex_map2, correspondence_map_1_to_2, correspondence_map_2_to_1, vertex_stack1, edges_equivalent, vertices_equivalent, only_connected_subgraphs, subgraph_callback)
```

<a id="sym-1663200"></a>

## boost::mcgregor_common_subgraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 471 · function

```
void boost::mcgregor_common_subgraphs(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

Передаёт управление detail::mcgregor_common_subgraphs_internal_init с аргументами graph1, graph2, vindex_map1, vindex_map2, edges_equivalent, vertices_equivalent, only_connected_subgraphs, user_callback. Сам вызов записан как отдельная инструкция.

AST · строки 471–482

```
479 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, vindex_map1, vindex_map2, edges_equivalent, vertices_equivalent, only_connected_subgraphs, user_callback)
```

<a id="sym-1663201"></a>

## boost::mcgregor_common_subgraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 487 · function

```
void boost::mcgregor_common_subgraphs(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 487–496

```
492 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, get(vertex_index, graph1), get(vertex_index, graph2), always_equivalent(), always_equivalent(), only_connected_subgraphs, user_callback)
```

<a id="sym-1663202"></a>

## boost::mcgregor_common_subgraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 501 · function

```
void boost::mcgregor_common_subgraphs(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 501–517

```
507 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, choose_const_pmap( get_param(params, vertex_index1), graph1, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph2, vertex_index), choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()), only_connected_subgraphs, user_callback)
```

<a id="sym-1663203"></a>

## boost::detail::unique_subgraph_interceptor::unique_subgraph_interceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 554 · function

```
boost::detail::unique_subgraph_interceptor::unique_subgraph_interceptor(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,SubGraphCallback user_callback)
```

AST · строки 554–565

```
558 Инициализирует — : m_graph1(graph1) , m_graph2(graph2) , m_vindex_map1(vindex_map1) , m_vindex_map2(vindex_map2) , m_subgraphs(make_shared< SubGraphList >()) , m_user_callback(user_callback)
564 Пустое тело функции.
```

<a id="sym-1663204"></a>

## boost::detail::unique_subgraph_interceptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 569 · function

```
bool boost::detail::unique_subgraph_interceptor::operator ()(CorrespondenceMapFirstToSecond correspondence_map_1_to_2,CorrespondenceMapSecondToFirst correspondence_map_2_to_1,VertexSizeFirst subgraph_size)
```

AST · строки 569–623

```
575 Цикл — for (typename SubGraphList::const_iterator subgraph_iter = m_subgraphs->begin(); subgraph_iter != m_subgraphs->end(); ++subgraph_iter)
580   Объявляет — SubGraph subgraph_cached = *subgraph_iter;
583   Если (subgraph_size != subgraph_cached.first)
585     Переходит к следующей итерации — continue;
588   Если (!are_property_maps_different(correspondence_map_1_to_2, subgraph_cached.second.first, m_graph1))
593     Возвращает (true)
598 Объявляет — CachedCorrespondenceMapFirstToSecond new_subgraph_1_to_2 = CachedCorrespondenceMapFirstToSecond( num_vertices(m_graph1), m_vindex_map1);
602 Объявляет — CachedCorrespondenceMapSecondToFirst new_subgraph_2_to_1 = CorrespondenceMapSecondToFirst( num_vertices(m_graph2), m_vindex_map2);
606 Вложенное определение — BGL_FORALL_VERTICES_T(vertex1, m_graph1, GraphFirst)
612 Вложенное определение — BGL_FORALL_VERTICES_T(vertex2, m_graph2, GraphFirst)
618 Вызывает m_subgraphs->push_back(std::make_pair(subgraph_size, std::make_pair(new_subgraph_1_to_2, new_subgraph_2_to_1)))
621 Возвращает (m_user_callback(correspondence_map_1_to_2, correspondence_map_2_to_1, subgraph_size))
```

<a id="sym-1663205"></a>

## boost::mcgregor_common_subgraphs_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 643 · function

```
void boost::mcgregor_common_subgraphs_unique(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 643–658

```
650 Объявляет — detail::unique_subgraph_interceptor< GraphFirst, GraphSecond, VertexIndexMapFirst, VertexIndexMapSecond, SubGraphCallback > unique_callback( graph1, graph2, vindex_map1, vindex_map2, user_callback);
655 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, vindex_map1, vindex_map2, edges_equivalent, vertices_equivalent, only_connected_subgraphs, unique_callback)
```

<a id="sym-1663206"></a>

## boost::mcgregor_common_subgraphs_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 664 · function

```
void boost::mcgregor_common_subgraphs_unique(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 664–671

```
668 Вызывает mcgregor_common_subgraphs_unique(graph1, graph2, get(vertex_index, graph1), get(vertex_index, graph2), always_equivalent(), always_equivalent(), only_connected_subgraphs, user_callback)
```

<a id="sym-1663207"></a>

## boost::mcgregor_common_subgraphs_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 676 · function

```
void boost::mcgregor_common_subgraphs_unique(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 676–691

```
681 Вызывает mcgregor_common_subgraphs_unique(graph1, graph2, choose_const_pmap( get_param(params, vertex_index1), graph1, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph2, vertex_index), choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()), only_connected_subgraphs, user_callback)
```

<a id="sym-1663208"></a>

## boost::detail::maximum_subgraph_interceptor::maximum_subgraph_interceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 727 · function

```
boost::detail::maximum_subgraph_interceptor::maximum_subgraph_interceptor(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,SubGraphCallback user_callback)
```

AST · строки 727–739

```
731 Инициализирует — : m_graph1(graph1) , m_graph2(graph2) , m_vindex_map1(vindex_map1) , m_vindex_map2(vindex_map2) , m_subgraphs(make_shared< SubGraphList >()) , m_largest_size_so_far(make_shared< VertexSizeFirst >(0)) , m_user_callback(user_callback)
738 Пустое тело функции.
```

<a id="sym-1663209"></a>

## boost::detail::maximum_subgraph_interceptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 743 · function

```
bool boost::detail::maximum_subgraph_interceptor::operator ()(CorrespondenceMapFirstToSecond correspondence_map_1_to_2,CorrespondenceMapSecondToFirst correspondence_map_2_to_1,VertexSizeFirst subgraph_size)
```

AST · строки 743–784

```
749 Если (subgraph_size > *m_largest_size_so_far)
751   Вызывает m_subgraphs->clear()
752   Записывает в *m_largest_size_so_far значение subgraph_size
755 Если (subgraph_size == *m_largest_size_so_far)
759   Объявляет — CachedCorrespondenceMapFirstToSecond new_subgraph_1_to_2 = CachedCorrespondenceMapFirstToSecond( num_vertices(m_graph1), m_vindex_map1);
763   Объявляет — CachedCorrespondenceMapSecondToFirst new_subgraph_2_to_1 = CachedCorrespondenceMapSecondToFirst( num_vertices(m_graph2), m_vindex_map2);
767   Вложенное определение — BGL_FORALL_VERTICES_T(vertex1, m_graph1, GraphFirst)
773   Вложенное определение — BGL_FORALL_VERTICES_T(vertex2, m_graph2, GraphFirst)
779   Вызывает m_subgraphs->push_back(std::make_pair(subgraph_size, std::make_pair(new_subgraph_1_to_2, new_subgraph_2_to_1)))
783 Возвращает (true)
```

<a id="sym-1663210"></a>

## boost::detail::maximum_subgraph_interceptor::output_subgraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 786 · function

```
void boost::detail::maximum_subgraph_interceptor::output_subgraphs()
```

AST · строки 786–797

```
788 Цикл — for (typename SubGraphList::const_iterator subgraph_iter = m_subgraphs->begin(); subgraph_iter != m_subgraphs->end(); ++subgraph_iter)
793   Объявляет — SubGraph subgraph_cached = *subgraph_iter;
794   Вызывает m_user_callback(subgraph_cached.second.first, subgraph_cached.second.second, subgraph_cached.first)
```

<a id="sym-1663211"></a>

## boost::mcgregor_common_subgraphs_maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 818 · function

```
void boost::mcgregor_common_subgraphs_maximum(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 818–836

```
825 Объявляет — detail::maximum_subgraph_interceptor< GraphFirst, GraphSecond, VertexIndexMapFirst, VertexIndexMapSecond, SubGraphCallback > max_interceptor( graph1, graph2, vindex_map1, vindex_map2, user_callback);
830 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, vindex_map1, vindex_map2, edges_equivalent, vertices_equivalent, only_connected_subgraphs, max_interceptor)
835 Вызывает max_interceptor.output_subgraphs()
```

<a id="sym-1663212"></a>

## boost::mcgregor_common_subgraphs_maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 842 · function

```
void boost::mcgregor_common_subgraphs_maximum(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 842–849

```
846 Вызывает mcgregor_common_subgraphs_maximum(graph1, graph2, get(vertex_index, graph1), get(vertex_index, graph2), always_equivalent(), always_equivalent(), only_connected_subgraphs, user_callback)
```

<a id="sym-1663213"></a>

## boost::mcgregor_common_subgraphs_maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 854 · function

```
void boost::mcgregor_common_subgraphs_maximum(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 854–869

```
859 Вызывает mcgregor_common_subgraphs_maximum(graph1, graph2, choose_const_pmap( get_param(params, vertex_index1), graph1, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph2, vertex_index), choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()), only_connected_subgraphs, user_callback)
```

<a id="sym-1663214"></a>

## boost::detail::unique_maximum_subgraph_interceptor::unique_maximum_subgraph_interceptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 905 · function

```
boost::detail::unique_maximum_subgraph_interceptor::unique_maximum_subgraph_interceptor(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,SubGraphCallback user_callback)
```

AST · строки 905–917

```
909 Инициализирует — : m_graph1(graph1) , m_graph2(graph2) , m_vindex_map1(vindex_map1) , m_vindex_map2(vindex_map2) , m_subgraphs(make_shared< SubGraphList >()) , m_largest_size_so_far(make_shared< VertexSizeFirst >(0)) , m_user_callback(user_callback)
916 Пустое тело функции.
```

<a id="sym-1663215"></a>

## boost::detail::unique_maximum_subgraph_interceptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 921 · function

```
bool boost::detail::unique_maximum_subgraph_interceptor::operator ()(CorrespondenceMapFirstToSecond correspondence_map_1_to_2,CorrespondenceMapSecondToFirst correspondence_map_2_to_1,VertexSizeFirst subgraph_size)
```

AST · строки 921–979

```
927 Если (subgraph_size > *m_largest_size_so_far)
929   Вызывает m_subgraphs->clear()
930   Записывает в *m_largest_size_so_far значение subgraph_size
933 Если (subgraph_size == *m_largest_size_so_far)
937   Цикл — for (typename SubGraphList::const_iterator subgraph_iter = m_subgraphs->begin(); subgraph_iter != m_subgraphs->end(); ++subgraph_iter)
942     Объявляет — SubGraph subgraph_cached = *subgraph_iter;
944     Если (!are_property_maps_different(correspondence_map_1_to_2, subgraph_cached.second.first, m_graph1))
949       Возвращает (true)
954   Объявляет — CachedCorrespondenceMapFirstToSecond new_subgraph_1_to_2 = CachedCorrespondenceMapFirstToSecond( num_vertices(m_graph1), m_vindex_map1);
958   Объявляет — CachedCorrespondenceMapSecondToFirst new_subgraph_2_to_1 = CachedCorrespondenceMapSecondToFirst( num_vertices(m_graph2), m_vindex_map2);
962   Вложенное определение — BGL_FORALL_VERTICES_T(vertex1, m_graph1, GraphFirst)
968   Вложенное определение — BGL_FORALL_VERTICES_T(vertex2, m_graph2, GraphFirst)
974   Вызывает m_subgraphs->push_back(std::make_pair(subgraph_size, std::make_pair(new_subgraph_1_to_2, new_subgraph_2_to_1)))
978 Возвращает (true)
```

<a id="sym-1663216"></a>

## boost::detail::unique_maximum_subgraph_interceptor::output_subgraphs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 981 · function

```
void boost::detail::unique_maximum_subgraph_interceptor::output_subgraphs()
```

AST · строки 981–992

```
983 Цикл — for (typename SubGraphList::const_iterator subgraph_iter = m_subgraphs->begin(); subgraph_iter != m_subgraphs->end(); ++subgraph_iter)
988   Объявляет — SubGraph subgraph_cached = *subgraph_iter;
989   Вызывает m_user_callback(subgraph_cached.second.first, subgraph_cached.second.second, subgraph_cached.first)
```

<a id="sym-1663217"></a>

## boost::mcgregor_common_subgraphs_maximum_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 1013 · function

```
void boost::mcgregor_common_subgraphs_maximum_unique(const GraphFirst & graph1,const GraphSecond & graph2,const VertexIndexMapFirst vindex_map1,const VertexIndexMapSecond vindex_map2,EdgeEquivalencePredicate edges_equivalent,VertexEquivalencePredicate vertices_equivalent,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 1013–1031

```
1020 Объявляет — detail::unique_maximum_subgraph_interceptor< GraphFirst, GraphSecond, VertexIndexMapFirst, VertexIndexMapSecond, SubGraphCallback > unique_max_interceptor( graph1, graph2, vindex_map1, vindex_map2, user_callback);
1025 Вызывает detail::mcgregor_common_subgraphs_internal_init(graph1, graph2, vindex_map1, vindex_map2, edges_equivalent, vertices_equivalent, only_connected_subgraphs, unique_max_interceptor)
1030 Вызывает unique_max_interceptor.output_subgraphs()
```

<a id="sym-1663218"></a>

## boost::mcgregor_common_subgraphs_maximum_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 1037 · function

```
void boost::mcgregor_common_subgraphs_maximum_unique(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback)
```

AST · строки 1037–1046

```
1042 Вызывает mcgregor_common_subgraphs_maximum_unique(graph1, graph2, get(vertex_index, graph1), get(vertex_index, graph2), always_equivalent(), always_equivalent(), only_connected_subgraphs, user_callback)
```

<a id="sym-1663219"></a>

## boost::mcgregor_common_subgraphs_maximum_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 1052 · function

```
void boost::mcgregor_common_subgraphs_maximum_unique(const GraphFirst & graph1,const GraphSecond & graph2,bool only_connected_subgraphs,SubGraphCallback user_callback,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 1052–1067

```
1057 Вызывает mcgregor_common_subgraphs_maximum_unique(graph1, graph2, choose_const_pmap( get_param(params, vertex_index1), graph1, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph2, vertex_index), choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()), only_connected_subgraphs, user_callback)
```

<a id="sym-1663220"></a>

## boost::fill_membership_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 1077 · function

```
void boost::fill_membership_map(const GraphFirst & graph1,const CorrespondenceMapFirstToSecond correspondence_map_1_to_2,MembershipMapFirst membership_map1)
```

AST · строки 1077–1088

```
1082 Вложенное определение — BGL_FORALL_VERTICES_T(vertex1, graph1, GraphFirst)
```

<a id="sym-1663221"></a>

## boost::make_membership_filtered_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mcgregor_common_subgraphs.hpp, строка 1103 · function

```
membership_filtered_graph_traits<Graph,MembershipMap>::graph_type boost::make_membership_filtered_graph(const Graph & graph,MembershipMap & membership_map)
```

AST · строки 1103–1113

```
1107 Операция — typedef membership_filtered_graph_traits< Graph, MembershipMap > MFGTraits;
1108 Операция — typedef typename MFGTraits::graph_type MembershipFilteredGraph;
1110 Объявляет — typename MFGTraits::vertex_filter_type v_filter(membership_map);
1112 Возвращает (MembershipFilteredGraph(graph, keep_all(), v_filter))
```

<a id="sym-1663222"></a>

## boost::mesh_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 28 · prototype

```
boost::mesh_iterator::BOOST_STATIC_CONSTANT(bool,is_undirected=(is_base_and_derived<undirected_tag,directed_category>::value||is_same<undirected_tag,directed_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663223"></a>

## boost::mesh_iterator::mesh_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 40 · function

```
boost::mesh_iterator::mesh_iterator()
```

AST · строки 40–40

```
40 Инициализирует — : x(0), y(0), done(true)
40 Пустое тело функции.
```

<a id="sym-1663224"></a>

## boost::mesh_iterator::mesh_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 44 · function

```
boost::mesh_iterator::mesh_iterator(vertices_size_type x,vertices_size_type y,bool toroidal=true)
```

AST · строки 44–56

```
46 Инициализирует — : x(x) , y(y) , n(x * y) , source(0) , target(1) , current(0, 1) , toroidal(toroidal) , done(false)
55 Вызывает BOOST_ASSERT(x > 1 && y > 1)
```

<a id="sym-1663225"></a>

## boost::mesh_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 58 · function

```
reference boost::mesh_iterator::operator *() const
```

AST · строки 58–58

```
58 Возвращает current
```

<a id="sym-1663226"></a>

## boost::mesh_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 59 · function

```
pointer boost::mesh_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 59–59

```
59 Возвращает &current
```

<a id="sym-1663227"></a>

## boost::mesh_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 61 · function

```
mesh_iterator & boost::mesh_iterator::operator ++()
```

Границы Ctags · строки 61–153

```
63 Если (is_undirected)
65   Если (!toroidal)
67     Если (target == source + 1)
68       Если (source < x * (y - 1))
69         Записывает в target значение source + x
70       Иначе
72         Операция — source++
73         Записывает в target значение (source % x) < x - 1 ? source + 1 : source + x
74         Если (target > n)
75           Записывает в done значение true
77     Иначе
77       Если (target == source + x)
79         Операция — source++
80         Записывает в target значение (source % x) < x - 1 ? source + 1 : source + x
83   Иначе
85     Если (target == source + 1 || target == source - (source % x))
86       Записывает в target значение (source + x) % n
87     Иначе
87       Если (target == (source + x) % n)
89         Если (source == n - 1)
90           Записывает в done значение true
91         Иначе
93           Операция — source++
94           Записывает в target значение (source % x) < (x - 1) ? source + 1 : source - (source % x)
100 Иначе
102   Если (!toroidal)
104     Если (target == source - x)
105       Записывает в target значение source % x > 0 ? source - 1 : source + 1
106     Иначе
106       Если (target == source - 1)
107         Если ((source % x) < (x - 1))
108           Записывает в target значение source + 1
109         Иначе
109           Если (source < x * (y - 1))
110             Записывает в target значение source + x
111           Иначе
113             Записывает в done значение true
115       Иначе
115         Если (target == source + 1)
116           Если (source < x * (y - 1))
117             Записывает в target значение source + x
118           Иначе
120             Операция — source++
121             Записывает в target значение source - x
123         Иначе
123           Если (target == source + x)
125             Операция — source++
126             Записывает в target значение (source >= x) ? source - x : source - 1
129   Иначе
131     Если (source == n - 1 && target == (source + x) % n)
132       Записывает в done значение true
133     Иначе
133       Если (target == source - 1 || target == source + x - 1)
134         Записывает в target значение (source + x) % n
135       Иначе
135         Если (target == source + 1 || target == source - (source % x))
137           Записывает в target значение (source - x + n) % n
138         Иначе
138           Если (target == (source - x + n) % n)
139             Записывает в target значение (source % x > 0) ? source - 1 : source + x - 1
140           Иначе
140             Если (target == (source + x) % n)
142               Операция — source++
143               Записывает в target значение (source % x) < (x - 1) ? source + 1 : source - (source % x)
149 Записывает в current.first значение source
150 Записывает в current.second значение target
152 Возвращает *this
```

<a id="sym-1663228"></a>

## boost::mesh_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 155 · function

```
mesh_iterator boost::mesh_iterator::operator ++(int)
```

AST · строки 155–160

```
157 Объявляет — mesh_iterator temp(*this);
158 Операция — ++(*this)
159 Возвращает temp
```

<a id="sym-1663229"></a>

## boost::mesh_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 162 · function

```
bool boost::mesh_iterator::operator ==(const mesh_iterator & other) const
```

Результат определяет оператор == для левого операнда done и правого операнда other.done.

AST · строки 162–165

```
164 Возвращает done == other.done
```

<a id="sym-1663230"></a>

## boost::mesh_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/mesh_graph_generator.hpp, строка 167 · function

```
bool boost::mesh_iterator::operator !=(const mesh_iterator & other) const
```

AST · строки 167–170

```
169 Возвращает !(*this == other)
```

<a id="sym-1663231"></a>

## boost::graph::metis_reader::edge_iterator::postincrement_proxy::postincrement_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 62 · function

```
boost::graph::metis_reader::edge_iterator::postincrement_proxy::postincrement_proxy(const value_type & value)
```

AST · строки 62–62

```
62 Инициализирует — : value(value)
62 Пустое тело функции.
```

<a id="sym-1663232"></a>

## boost::graph::metis_reader::edge_iterator::postincrement_proxy::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 65 · function

```
reference boost::graph::metis_reader::edge_iterator::postincrement_proxy::operator *() const
```

AST · строки 65–65

```
65 Возвращает value
```

<a id="sym-1663233"></a>

## boost::graph::metis_reader::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 73 · prototype

```
edge_iterator & boost::graph::metis_reader::edge_iterator::operator ++()
```

[Разбор связанной реализации](symbols-1664.md#sym-1663265)

<a id="sym-1663234"></a>

## boost::graph::metis_reader::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 74 · prototype

```
postincrement_proxy boost::graph::metis_reader::edge_iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1664.md#sym-1663267)

<a id="sym-1663235"></a>

## boost::graph::metis_reader::edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 76 · function

```
reference boost::graph::metis_reader::edge_iterator::operator *() const
```

AST · строки 76–76

```
76 Возвращает self->edge
```

<a id="sym-1663236"></a>

## boost::graph::metis_reader::edge_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 77 · function

```
pointer boost::graph::metis_reader::edge_iterator::operator ->() const
```

Применяет унарный оператор & к self->edge и возвращает результат.

AST · строки 77–77

```
77 Возвращает &self->edge
```

<a id="sym-1663237"></a>

## boost::graph::metis_reader::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 82 · prototype

```
boost::graph::metis_reader::edge_iterator::edge_iterator(metis_reader * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1663238"></a>

## boost::graph::metis_reader::edge_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 83 · prototype

```
void boost::graph::metis_reader::edge_iterator::advance(bool skip_initial_read)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 201](symbols-1664.md#sym-1663264) · [строка 207](symbols-1664.md#sym-1663265)

<a id="sym-1663239"></a>

## boost::graph::metis_reader::edge_weight_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 103 · function

```
reference boost::graph::metis_reader::edge_weight_iterator::operator *() const
```

AST · строки 103–103

```
103 Возвращает self->edge_weight
```

<a id="sym-1663240"></a>

## boost::graph::metis_reader::edge_weight_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 104 · function

```
pointer boost::graph::metis_reader::edge_weight_iterator::operator ->() const
```

Применяет унарный оператор & к self->edge_weight и возвращает результат.

AST · строки 104–104

```
104 Возвращает &self->edge_weight
```

<a id="sym-1663241"></a>

## boost::graph::metis_reader::edge_weight_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 106 · function

```
edge_weight_iterator & boost::graph::metis_reader::edge_weight_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 106–106

```
106 Возвращает *this
```

<a id="sym-1663242"></a>

## boost::graph::metis_reader::edge_weight_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 107 · function

```
edge_weight_iterator boost::graph::metis_reader::edge_weight_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 107–107

```
107 Возвращает *this
```

<a id="sym-1663243"></a>

## boost::graph::metis_reader::edge_weight_iterator::edge_weight_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 110 · function

```
boost::graph::metis_reader::edge_weight_iterator::edge_weight_iterator(metis_reader * self)
```

AST · строки 110–110

```
110 Инициализирует — : self(self)
110 Пустое тело функции.
```

<a id="sym-1663244"></a>

## boost::graph::metis_reader::metis_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 117 · function

```
boost::graph::metis_reader::metis_reader(std::istream & in)
```

AST · строки 117–117

```
117 Инициализирует — : in(in), edge_weight(1.0)
117 Вызывает start()
```

<a id="sym-1663245"></a>

## boost::graph::metis_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 119 · prototype

```
edge_iterator boost::graph::metis_reader::begin()
```

[Разбор связанной реализации](symbols-1664.md#sym-1663268)

<a id="sym-1663246"></a>

## boost::graph::metis_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 120 · prototype

```
edge_iterator boost::graph::metis_reader::end()
```

[Разбор связанной реализации](symbols-1664.md#sym-1663269)

<a id="sym-1663247"></a>

## boost::graph::metis_reader::weight_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 121 · prototype

```
edge_weight_iterator boost::graph::metis_reader::weight_begin()
```

[Разбор связанной реализации](symbols-1664.md#sym-1663270)

<a id="sym-1663248"></a>

## boost::graph::metis_reader::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 123 · function

```
vertices_size_type boost::graph::metis_reader::num_vertices() const
```

AST · строки 123–123

```
123 Возвращает n_vertices
```

<a id="sym-1663249"></a>

## boost::graph::metis_reader::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 124 · function

```
edges_size_type boost::graph::metis_reader::num_edges() const
```

AST · строки 124–124

```
124 Возвращает n_edges
```

<a id="sym-1663250"></a>

## boost::graph::metis_reader::num_vertex_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 126 · function

```
std::size_t boost::graph::metis_reader::num_vertex_weights() const
```

AST · строки 126–126

```
126 Возвращает n_vertex_weights
```

<a id="sym-1663251"></a>

## boost::graph::metis_reader::vertex_weight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 128 · function

```
vertex_weight_type boost::graph::metis_reader::vertex_weight(vertices_size_type v,std::size_t n)
```

AST · строки 128–131

```
130 Возвращает vertex_weights[v * num_vertex_weights() + n]
```

<a id="sym-1663252"></a>

## boost::graph::metis_reader::has_edge_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 133 · function

```
bool boost::graph::metis_reader::has_edge_weights() const
```

AST · строки 133–133

```
133 Возвращает edge_weights
```

<a id="sym-1663253"></a>

## boost::graph::metis_reader::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 136 · prototype

```
void boost::graph::metis_reader::start()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1664.md#sym-1663244) · [строка 278](symbols-1664.md#sym-1663268)

<a id="sym-1663254"></a>

## boost::graph::metis_distribution::metis_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 164 · prototype

```
boost::graph::metis_distribution::metis_distribution(std::istream & in,process_id_type my_id)
```

[Разбор связанной реализации](symbols-1664.md#sym-1663272)

<a id="sym-1663255"></a>

## boost::graph::metis_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 166 · prototype

```
size_type boost::graph::metis_distribution::block_size(process_id_type id,size_type) const
```

[Разбор связанной реализации](symbols-1664.md#sym-1663273)

<a id="sym-1663256"></a>

## boost::graph::metis_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 167 · function

```
process_id_type boost::graph::metis_distribution::operator ()(size_type n) const
```

Возвращает результат индексирования vertices значением n. Проверка допустимости индекса внутри оператора [] зависит от типа vertices.

AST · строки 167–167

```
167 Возвращает vertices[n]
```

<a id="sym-1663257"></a>

## boost::graph::metis_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 168 · prototype

```
size_type boost::graph::metis_distribution::local(size_type n) const
```

[Разбор связанной реализации](symbols-1664.md#sym-1663274)

<a id="sym-1663258"></a>

## boost::graph::metis_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 169 · function

```
size_type boost::graph::metis_distribution::global(size_type n) const
```

Возвращает результат global с аргументами my_id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает global(my_id, n)
```

<a id="sym-1663259"></a>

## boost::graph::metis_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 170 · prototype

```
size_type boost::graph::metis_distribution::global(process_id_type id,size_type n) const
```

[Разбор связанной реализации](symbols-1664.md#sym-1663275)

<a id="sym-1663260"></a>

## boost::graph::metis_distribution::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 172 · function

```
iterator boost::graph::metis_distribution::begin()
```

Возвращает результат vertices.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает vertices.begin()
```

<a id="sym-1663261"></a>

## boost::graph::metis_distribution::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 173 · function

```
iterator boost::graph::metis_distribution::end()
```

Возвращает результат vertices.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает vertices.end()
```

<a id="sym-1663262"></a>

## boost::graph::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 182 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD bool boost::graph::operator ==(metis_reader::edge_iterator x,metis_reader::edge_iterator y)
```

AST · строки 182–188

```
185 Возвращает (x.self == y.self || (x.self && x.self->edge.first == x.self->num_vertices()) || (y.self && y.self->edge.first == y.self->num_vertices()))
```

<a id="sym-1663263"></a>

## boost::graph::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 191 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD bool boost::graph::operator !=(metis_reader::edge_iterator x,metis_reader::edge_iterator y)
```

AST · строки 191–195

```
194 Возвращает !(x == y)
```

<a id="sym-1663264"></a>

## boost::graph::metis_reader::edge_iterator::edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 198 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD boost::graph::metis_reader::edge_iterator::edge_iterator(metis_reader * self)
```

Границы Ctags · строки 198–202

```
200 Если (self)
201   Вызывает advance(true)
```

<a id="sym-1663265"></a>

## boost::graph::metis_reader::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 205 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD metis_reader::edge_iterator & boost::graph::metis_reader::edge_iterator::operator ++()
```

Границы Ctags · строки 205–209

```
207 Вызывает advance(false)
208 Возвращает *this
```

<a id="sym-1663266"></a>

## boost::graph::metis_reader::edge_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 212 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD void boost::graph::metis_reader::edge_iterator::advance(bool skip_initial_read)
```

Границы Ctags · строки 212–263

```
214 Тело цикла — do
217   Если (!skip_initial_read)
220     Если (self->line_in >> std::ws >> self->edge.second)
222       Операция — --self->edge.second
223       Если (self->has_edge_weights())
225         Если (!(self->line_in >> self->edge_weight))
226           Вызывает boost::throw_exception(metis_input_exception())
228       Завершает вызов без значения
232     Операция — ++self->edge.first
233     Если (self->edge.first == self->num_vertices())
234       Завершает вызов без значения
238   Объявляет — std::string line;
239   Цикл с условием — while (getline(self->in, line) && !line.empty() && line[0] == '%')
243   Если (!self->in)
244     Вызывает boost::throw_exception(metis_input_exception())
245   Вызывает self->line_in.str(line)
246   Вызывает self->line_in.clear()
249   Объявляет — std::size_t weights_left = self->n_vertex_weights;
250   Объявляет — vertex_weight_type weight;
251   Цикл с условием — while (weights_left > 0)
253     Если (self->line_in >> weight)
254       Вызывает self->vertex_weights.push_back(weight)
255     Иначе
256       Вызывает boost::throw_exception(metis_input_exception())
257     Операция — --weights_left
261   Записывает в skip_initial_read значение false
214 Условие продолжения — (true)
```

<a id="sym-1663267"></a>

## boost::graph::metis_reader::edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 267 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD metis_reader::edge_iterator::postincrement_proxy boost::graph::metis_reader::edge_iterator::operator ++(int)
```

Границы Ctags · строки 267–272

```
269 Объявляет — postincrement_proxy result(**this);
270 Операция — ++(*this)
271 Возвращает result
```

<a id="sym-1663268"></a>

## boost::graph::metis_reader::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 275 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD metis_reader::edge_iterator boost::graph::metis_reader::begin()
```

AST · строки 275–280

```
277 Если (edge.first != 0)
278   Вызывает start()
279 Возвращает edge_iterator(this)
```

<a id="sym-1663269"></a>

## boost::graph::metis_reader::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 283 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD metis_reader::edge_iterator boost::graph::metis_reader::end()
```

Возвращает результат edge_iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает edge_iterator(0)
```

<a id="sym-1663270"></a>

## boost::graph::metis_reader::weight_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 286 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD metis_reader::edge_weight_iterator boost::graph::metis_reader::weight_begin()
```

Возвращает результат edge_weight_iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает edge_weight_iterator(this)
```

<a id="sym-1663271"></a>

## boost::graph::metis_reader::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 292 · function

```
BOOST_GRAPH_METIS_INLINE_KEYWORD void boost::graph::metis_reader::start()
```

AST · строки 292–324

```
294 Вызывает in.seekg(0, std::ios::beg)
295 Объявляет — std::string line;
296 Цикл с условием — while (getline(in, line) && !line.empty() && line[0] == '%')
301 Если (!in || line.empty())
302   Вызывает boost::throw_exception(metis_input_exception())
305 Вызывает line_in.str(line)
306 Если (!(line_in >> n_vertices >> n_edges))
307   Вызывает boost::throw_exception(metis_input_exception())
310 Объявляет — int fmt = 0;
311 Операция — line_in >> fmt
312 Записывает в n_vertex_weights значение fmt / 10
313 Записывает в edge_weights значение (fmt % 10 == 1)
316 Если (n_vertex_weights)
317   Операция — line_in >> n_vertex_weights
320 Записывает в edge_weight значение 1.0
321 Записывает в edge.first значение 0
322 Записывает в edge.second значение 0
323 Вызывает vertex_weights.reserve(n_vertex_weights * num_vertices())
```

<a id="sym-1663272"></a>

## boost::graph::metis_distribution::metis_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 326 · function

```
boost::graph::metis_distribution::metis_distribution(std::istream & in,process_id_type my_id)
```

AST · строки 326–332

```
328 Инициализирует — : my_id(my_id) , vertices(std::istream_iterator< process_id_type >(in), std::istream_iterator< process_id_type >())
331 Пустое тело функции.
```

<a id="sym-1663273"></a>

## boost::graph::metis_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 334 · function

```
metis_distribution::size_type boost::graph::metis_distribution::block_size(process_id_type id,size_type) const
```

AST · строки 334–338

```
337 Возвращает std::count(vertices.begin(), vertices.end(), id)
```

<a id="sym-1663274"></a>

## boost::graph::metis_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 340 · function

```
metis_distribution::size_type boost::graph::metis_distribution::local(size_type n) const
```

AST · строки 340–343

```
342 Возвращает std::count(vertices.begin(), vertices.begin() + n, vertices[n])
```

<a id="sym-1663275"></a>

## boost::graph::metis_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metis.hpp, строка 345 · function

```
metis_distribution::size_type boost::graph::metis_distribution::global(process_id_type id,size_type n) const
```

AST · строки 345–362

```
348 Объявляет — std::vector< process_id_type >::const_iterator i = vertices.begin();
349 Цикл с условием — while (*i != id)
350   Операция — ++i
352 Цикл с условием — while (n > 0)
354   Тело цикла — do
356     Операция — ++i
354   Условие продолжения — (*i != id)
358   Операция — --n
361 Возвращает i - vertices.begin()
```

<a id="sym-1663276"></a>

## boost::TSPVertexVisitorConcept::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 51 · function

```
boost::TSPVertexVisitorConcept::BOOST_CONCEPT_USAGE(TSPVertexVisitorConcept)
```

AST · строки 51–57

```
53 Объявляет — Visitor vis(vis_);
54 Объявляет — Graph g(1);
55 Объявляет — Vertex v(*vertices(g).first);
56 Вызывает vis.visit_vertex(v, g)
```

<a id="sym-1663277"></a>

## boost::PreorderTraverser::PreorderTraverser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 71 · function

```
boost::PreorderTraverser::PreorderTraverser(std::vector<Node> & p)
```

AST · строки 71–71

```
71 Инициализирует — : path_(p)
71 Пустое тело функции.
```

<a id="sym-1663278"></a>

## boost::PreorderTraverser::preorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 73 · function

```
void boost::PreorderTraverser::preorder(Node n,const Tree &)
```

Передаёт управление path_.push_back с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает path_.push_back(n)
```

<a id="sym-1663279"></a>

## boost::PreorderTraverser::inorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 75 · function

```
void boost::PreorderTraverser::inorder(Node,const Tree &) const
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1663280"></a>

## boost::PreorderTraverser::postorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 76 · function

```
void boost::PreorderTraverser::postorder(Node,const Tree &) const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1663281"></a>

## boost::PreorderTraverser::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 78 · function

```
const_iterator boost::PreorderTraverser::begin() const
```

Возвращает результат path_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает path_.begin()
```

<a id="sym-1663282"></a>

## boost::PreorderTraverser::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 79 · function

```
const_iterator boost::PreorderTraverser::end() const
```

Возвращает результат path_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает path_.end()
```

<a id="sym-1663283"></a>

## boost::metric_tsp_approx_tour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 87 · function

```
void boost::metric_tsp_approx_tour(VertexListGraph & g,OutputIterator o)
```

AST · строки 87–91

```
89 Вызывает metric_tsp_approx_from_vertex(g, *vertices(g).first, get(edge_weight, g), get(vertex_index, g), tsp_tour_visitor< OutputIterator >(o))
```

<a id="sym-1663284"></a>

## boost::metric_tsp_approx_tour

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 95 · function

```
void boost::metric_tsp_approx_tour(VertexListGraph & g,WeightMap w,OutputIterator o)
```

AST · строки 95–99

```
97 Вызывает metric_tsp_approx_from_vertex( g, *vertices(g).first, w, tsp_tour_visitor< OutputIterator >(o))
```

<a id="sym-1663285"></a>

## boost::metric_tsp_approx_tour_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 102 · function

```
void boost::metric_tsp_approx_tour_from_vertex(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor start,OutputIterator o)
```

AST · строки 102–108

```
106 Вызывает metric_tsp_approx_from_vertex(g, start, get(edge_weight, g), get(vertex_index, g), tsp_tour_visitor< OutputIterator >(o))
```

<a id="sym-1663286"></a>

## boost::metric_tsp_approx_tour_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 112 · function

```
void boost::metric_tsp_approx_tour_from_vertex(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor start,WeightMap w,OutputIterator o)
```

AST · строки 112–118

```
116 Вызывает metric_tsp_approx_from_vertex(g, start, w, get(vertex_index, g), tsp_tour_visitor< OutputIterator >(o))
```

<a id="sym-1663287"></a>

## boost::metric_tsp_approx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 121 · function

```
void boost::metric_tsp_approx(VertexListGraph & g,TSPVertexVisitor vis)
```

AST · строки 121–125

```
123 Вызывает metric_tsp_approx_from_vertex( g, *vertices(g).first, get(edge_weight, g), get(vertex_index, g), vis)
```

<a id="sym-1663288"></a>

## boost::metric_tsp_approx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 129 · function

```
void boost::metric_tsp_approx(VertexListGraph & g,Weightmap w,TSPVertexVisitor vis)
```

AST · строки 129–133

```
131 Вызывает metric_tsp_approx_from_vertex( g, *vertices(g).first, w, get(vertex_index, g), vis)
```

<a id="sym-1663289"></a>

## boost::metric_tsp_approx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 137 · function

```
void boost::metric_tsp_approx(VertexListGraph & g,WeightMap w,VertexIndexMap id,TSPVertexVisitor vis)
```

AST · строки 137–141

```
140 Вызывает metric_tsp_approx_from_vertex(g, *vertices(g).first, w, id, vis)
```

<a id="sym-1663290"></a>

## boost::metric_tsp_approx_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 145 · function

```
void boost::metric_tsp_approx_from_vertex(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor start,WeightMap w,TSPVertexVisitor vis)
```

AST · строки 145–150

```
149 Вызывает metric_tsp_approx_from_vertex(g, start, w, get(vertex_index, g), vis)
```

<a id="sym-1663291"></a>

## boost::metric_tsp_approx_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 154 · function

```
void boost::metric_tsp_approx_from_vertex(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor start,WeightMap weightmap,VertexIndexMap indexmap,TSPVertexVisitor vis)
```

AST · строки 154–229

```
158 Объявляет — using namespace boost;
159 Объявляет — using namespace std;
161 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< VertexListGraph >))
162 Вызывает BOOST_CONCEPT_ASSERT( (TSPVertexVisitorConcept< TSPVertexVisitor, VertexListGraph >))
166 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor GVertex;
167 Операция — typedef typename graph_traits< VertexListGraph >::vertex_iterator GVItr;
170 Операция — typedef adjacency_list< vecS, vecS, directedS, no_property, no_property > MSTImpl;
172 Операция — typedef graph_traits< MSTImpl >::vertex_descriptor Vertex;
173 Операция — typedef graph_traits< MSTImpl >::vertex_iterator VItr;
176 Операция — typedef iterator_property_map< vector< Vertex >::iterator, property_map< MSTImpl, vertex_index_t >::type > ParentMap;
179 Операция — typedef graph_as_tree< MSTImpl, ParentMap > Tree;
180 Операция — typedef tree_traits< Tree >::node_descriptor Node;
183 Операция — typedef vector< GVertex > PredMap;
184 Операция — typedef iterator_property_map< typename PredMap::iterator, VertexIndexMap > PredPMap;
187 Объявляет — PredMap preds(num_vertices(g));
188 Объявляет — PredPMap pred_pmap(preds.begin(), indexmap);
191 Вызывает prim_minimum_spanning_tree(g, pred_pmap, root_vertex(start).vertex_index_map(indexmap).weight_map(weightmap))
195 Объявляет — MSTImpl mst(num_vertices(g));
196 Объявляет — std::size_t cnt = 0;
197 Объявляет — pair< VItr, VItr > mst_verts(vertices(mst));
198 Цикл — for (typename PredMap::iterator vi(preds.begin()); vi != preds.end(); ++vi, ++cnt)
201   Если (indexmap[*vi] != cnt)
203     Вызывает add_edge(*next(mst_verts.first, indexmap[*vi]), *next(mst_verts.first, cnt), mst)
209 Объявляет — vector< Vertex > parent(num_vertices(mst));
210 Объявляет — Tree t(mst, *vertices(mst).first, make_iterator_property_map(parent.begin(), get(vertex_index, mst)));
214 Объявляет — vector< Node > tour;
215 Объявляет — PreorderTraverser< Node, Tree > tvis(tour);
216 Вызывает traverse_tree(indexmap[start], t, tvis)
218 Объявляет — pair< GVItr, GVItr > g_verts(vertices(g));
219 Цикл — for (PreorderTraverser< Node, Tree >::const_iterator curr(tvis.begin()); curr != tvis.end(); ++curr)
223   Объявляет — GVertex v = *next(g_verts.first, get(vertex_index, mst)[*curr]);
224   Вызывает vis.visit_vertex(v, g)
228 Вызывает vis.visit_vertex(start, g)
```

<a id="sym-1663292"></a>

## boost::tsp_tour_visitor::tsp_tour_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 237 · function

```
boost::tsp_tour_visitor::tsp_tour_visitor(OutItr itr)
```

AST · строки 237–237

```
237 Инициализирует — : itr_(itr)
237 Пустое тело функции.
```

<a id="sym-1663293"></a>

## boost::tsp_tour_visitor::visit_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 240 · function

```
void boost::tsp_tour_visitor::visit_vertex(Vertex v,const Graph &)
```

AST · строки 240–244

```
242 Вызывает BOOST_CONCEPT_ASSERT((OutputIterator< OutItr, Vertex >))
243 Записывает в *itr_++ значение v
```

<a id="sym-1663294"></a>

## boost::tsp_tour_len_visitor::null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 261 · function

```
Vertex boost::tsp_tour_len_visitor::null()
```

AST · строки 261–261

```
261 Возвращает graph_traits< Graph >::null_vertex()
```

<a id="sym-1663295"></a>

## boost::tsp_tour_len_visitor::tsp_tour_len_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 264 · function

```
boost::tsp_tour_len_visitor::tsp_tour_len_visitor(Graph const &,OutIter iter,Length & l,WeightMap & map)
```

AST · строки 264–267

```
265 Инициализирует — : iter_(iter), tourlen_(l), wmap_(map), previous_(null())
266 Пустое тело функции.
```

<a id="sym-1663296"></a>

## boost::tsp_tour_len_visitor::visit_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 269 · function

```
void boost::tsp_tour_len_visitor::visit_vertex(Vertex v,const Graph & g)
```

AST · строки 269–294

```
271 Операция — typedef typename graph_traits< Graph >::edge_descriptor Edge;
275 Если (previous_ != null())
281   Объявляет — Edge e;
282   Объявляет — bool found;
283   Записывает в boost::tie(e, found) значение lookup_edge(previous_, v, g)
284   Если (!found)
286     Вызывает BOOST_THROW_EXCEPTION(not_complete())
289   Обновляет tourlen_ операцией += с wmap_[e]
292 Записывает в previous_ значение v
293 Записывает в *iter_++ значение v
```

<a id="sym-1663297"></a>

## boost::make_tsp_tour_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 299 · function

```
tsp_tour_visitor<OutIter> boost::make_tsp_tour_visitor(OutIter iter)
```

AST · строки 299–302

```
301 Возвращает tsp_tour_visitor< OutIter >(iter)
```

<a id="sym-1663298"></a>

## boost::make_tsp_tour_len_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/metric_tsp_approx.hpp, строка 307 · function

```
tsp_tour_len_visitor<Graph,WeightMap,OutIter,Length> boost::make_tsp_tour_len_visitor(Graph const & g,OutIter iter,Length & l,WeightMap map)
```

AST · строки 307–312

```
310 Возвращает tsp_tour_len_visitor< Graph, WeightMap, OutIter, Length >( g, iter, l, map)
```

<a id="sym-1663299"></a>

## boost::detail::Stacks::Stacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 44 · function

```
boost::detail::Stacks::Stacks(size_type n)
```

AST · строки 44–44

```
44 Инициализирует — : data(n)
44 Пустое тело функции.
```

<a id="sym-1663300"></a>

## boost::detail::Stacks::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 52 · function

```
boost::detail::Stacks::stack::stack(Iterator _data,const value_type & head)
```

AST · строки 52–55

```
53 Инициализирует — : data(_data), current(head)
54 Пустое тело функции.
```

<a id="sym-1663301"></a>

## boost::detail::Stacks::stack::stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 59 · function

```
boost::detail::Stacks::stack::stack(Iterator _data)
```

AST · строки 59–62

```
60 Инициализирует — : data(_data), current(-(std::numeric_limits< value_type >::max)())
61 Пустое тело функции.
```

<a id="sym-1663302"></a>

## boost::detail::Stacks::stack::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 64 · function

```
void boost::detail::Stacks::stack::pop()
```

AST · строки 64–68

```
66 Вызывает BOOST_ASSERT(!empty())
67 Записывает в current значение data[current]
```

<a id="sym-1663303"></a>

## boost::detail::Stacks::stack::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 69 · function

```
void boost::detail::Stacks::stack::push(value_type v)
```

AST · строки 69–73

```
71 Записывает в data[v] значение current
72 Записывает в current значение v
```

<a id="sym-1663304"></a>

## boost::detail::Stacks::stack::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 74 · function

```
bool boost::detail::Stacks::stack::empty()
```

AST · строки 74–77

```
76 Возвращает current == -(std::numeric_limits< value_type >::max)()
```

<a id="sym-1663305"></a>

## boost::detail::Stacks::stack::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 78 · function

```
value_type & boost::detail::Stacks::stack::top()
```

Границы Ctags · строки 78–78

```
78 Возвращает current
```

<a id="sym-1663306"></a>

## boost::detail::Stacks::make_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 86 · function

```
stack boost::detail::Stacks::make_stack()
```

AST · строки 86–86

```
86 Возвращает stack(data.begin())
```

<a id="sym-1663307"></a>

## boost::detail::Marker::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 110 · function

```
value_type boost::detail::Marker::done()
```

AST · строки 110–113

```
112 Возвращает (std::numeric_limits< value_type >::max)() / 2
```

<a id="sym-1663308"></a>

## boost::detail::Marker::Marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 116 · function

```
boost::detail::Marker::Marker(size_type _num,VertexIndexMap index_map)
```

AST · строки 116–121

```
117 Инициализирует — : tag(1 - (std::numeric_limits< value_type >::max)()) , data(_num, -(std::numeric_limits< value_type >::max)()) , id(index_map)
120 Пустое тело функции.
```

<a id="sym-1663309"></a>

## boost::detail::Marker::mark_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 123 · function

```
void boost::detail::Marker::mark_done(Vertex node)
```

AST · строки 123–123

```
123 Записывает в data[get(id, node)] значение done()
```

<a id="sym-1663310"></a>

## boost::detail::Marker::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 125 · function

```
bool boost::detail::Marker::is_done(Vertex node)
```

AST · строки 125–125

```
125 Возвращает data[get(id, node)] == done()
```

<a id="sym-1663311"></a>

## boost::detail::Marker::mark_tagged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 127 · function

```
void boost::detail::Marker::mark_tagged(Vertex node)
```

AST · строки 127–127

```
127 Записывает в data[get(id, node)] значение tag
```

<a id="sym-1663312"></a>

## boost::detail::Marker::mark_multiple_tagged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 129 · function

```
void boost::detail::Marker::mark_multiple_tagged(Vertex node)
```

AST · строки 129–132

```
131 Записывает в data[get(id, node)] значение multiple_tag
```

<a id="sym-1663313"></a>

## boost::detail::Marker::is_tagged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 134 · function

```
bool boost::detail::Marker::is_tagged(Vertex node) const
```

AST · строки 134–134

```
134 Возвращает data[get(id, node)] >= tag
```

<a id="sym-1663314"></a>

## boost::detail::Marker::is_not_tagged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 136 · function

```
bool boost::detail::Marker::is_not_tagged(Vertex node) const
```

AST · строки 136–139

```
138 Возвращает data[get(id, node)] < tag
```

<a id="sym-1663315"></a>

## boost::detail::Marker::is_multiple_tagged

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 141 · function

```
bool boost::detail::Marker::is_multiple_tagged(Vertex node) const
```

AST · строки 141–144

```
143 Возвращает data[get(id, node)] >= multiple_tag
```

<a id="sym-1663316"></a>

## boost::detail::Marker::increment_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 146 · function

```
void boost::detail::Marker::increment_tag()
```

AST · строки 146–157

```
148 Объявляет — const size_type num = data.size();
149 Операция — ++tag
150 Если (tag >= done())
152   Записывает в tag значение 1 - (std::numeric_limits< value_type >::max)()
153   Цикл — for (size_type i = 0; i < num; ++i)
154     Если (data[i] < done())
155       Записывает в data[i] значение -(std::numeric_limits< value_type >::max)()
```

<a id="sym-1663317"></a>

## boost::detail::Marker::set_multiple_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 159 · function

```
void boost::detail::Marker::set_multiple_tag(value_type mdeg0)
```

AST · строки 159–174

```
161 Объявляет — const size_type num = data.size();
162 Записывает в multiple_tag значение tag + mdeg0
164 Если (multiple_tag >= done())
166   Записывает в tag значение 1 - (std::numeric_limits< value_type >::max)()
168   Цикл — for (size_type i = 0; i < num; i++)
169     Если (data[i] < done())
170       Записывает в data[i] значение -(std::numeric_limits< value_type >::max)()
172   Записывает в multiple_tag значение tag + mdeg0
```

<a id="sym-1663318"></a>

## boost::detail::Marker::set_tag_as_multiple_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 176 · function

```
void boost::detail::Marker::set_tag_as_multiple_tag()
```

Выполняет присваивание tag из multiple_tag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в tag значение multiple_tag
```

<a id="sym-1663319"></a>

## boost::detail::Numbering::Numbering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 196 · function

```
boost::detail::Numbering::Numbering(Iterator _data,number_type _max_num,VertexIndexMap id)
```

AST · строки 196–199

```
197 Инициализирует — : num(1), data(_data), max_num(_max_num), id(id)
198 Пустое тело функции.
```

<a id="sym-1663320"></a>

## boost::detail::Numbering::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 200 · function

```
void boost::detail::Numbering::operator ()(Vertex node)
```

AST · строки 200–200

```
200 Записывает в data[get(id, node)] значение -num
```

<a id="sym-1663321"></a>

## boost::detail::Numbering::all_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 201 · function

```
bool boost::detail::Numbering::all_done(number_type i=0) const
```

AST · строки 201–201

```
201 Возвращает num + i > max_num
```

<a id="sym-1663322"></a>

## boost::detail::Numbering::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 202 · function

```
void boost::detail::Numbering::increment(number_type i=1)
```

AST · строки 202–202

```
202 Обновляет num операцией += с i
```

<a id="sym-1663323"></a>

## boost::detail::Numbering::is_numbered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 203 · function

```
bool boost::detail::Numbering::is_numbered(Vertex node) const
```

AST · строки 203–203

```
203 Возвращает data[get(id, node)] < 0
```

<a id="sym-1663324"></a>

## boost::detail::Numbering::indistinguishable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 204 · function

```
void boost::detail::Numbering::indistinguishable(Vertex i,Vertex j)
```

AST · строки 204–207

```
206 Записывает в data[get(id, i)] значение -(get(id, j) + offset)
```

<a id="sym-1663325"></a>

## boost::detail::degreelists_marker::degreelists_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 216 · function

```
boost::detail::degreelists_marker::degreelists_marker(size_type n,VertexIndexMap id)
```

AST · строки 216–218

```
216 Инициализирует — : marks(n, 0), id(id)
217 Пустое тело функции.
```

<a id="sym-1663326"></a>

## boost::detail::degreelists_marker::mark_need_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 219 · function

```
void boost::detail::degreelists_marker::mark_need_update(Vertex i)
```

AST · строки 219–219

```
219 Записывает в marks[get(id, i)] значение 1
```

<a id="sym-1663327"></a>

## boost::detail::degreelists_marker::need_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 220 · function

```
bool boost::detail::degreelists_marker::need_update(Vertex i)
```

AST · строки 220–220

```
220 Возвращает marks[get(id, i)] == 1
```

<a id="sym-1663328"></a>

## boost::detail::degreelists_marker::outmatched_or_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 221 · function

```
bool boost::detail::degreelists_marker::outmatched_or_done(Vertex i)
```

AST · строки 221–221

```
221 Возвращает marks[get(id, i)] == -1
```

<a id="sym-1663329"></a>

## boost::detail::degreelists_marker::mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 222 · function

```
void boost::detail::degreelists_marker::mark(Vertex i)
```

AST · строки 222–222

```
222 Записывает в marks[get(id, i)] значение -1
```

<a id="sym-1663330"></a>

## boost::detail::degreelists_marker::unmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 223 · function

```
void boost::detail::degreelists_marker::unmark(Vertex i)
```

AST · строки 223–223

```
223 Записывает в marks[get(id, i)] значение 0
```

<a id="sym-1663331"></a>

## boost::detail::predicateRemoveEdge1::predicateRemoveEdge1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 239 · function

```
boost::detail::predicateRemoveEdge1::predicateRemoveEdge1(Graph & _g,MarkerP & _marker,NumberD _numbering,Stack & n_e,VertexIndexMap id)
```

AST · строки 239–247

```
241 Инициализирует — : g(&_g) , marker(&_marker) , numbering(_numbering) , neighbor_elements(&n_e) , id(id)
246 Пустое тело функции.
```

<a id="sym-1663332"></a>

## boost::detail::predicateRemoveEdge1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 249 · function

```
bool boost::detail::predicateRemoveEdge1::operator ()(edge_t e)
```

AST · строки 249–261

```
251 Объявляет — vertex_t dist = target(e, *g);
252 Если (marker->is_tagged(dist))
253   Возвращает true
254 Вызывает marker->mark_tagged(dist)
255 Если (numbering.is_numbered(dist))
257   Вызывает neighbor_elements->push(get(id, dist))
258   Возвращает true
260 Возвращает false
```

<a id="sym-1663333"></a>

## boost::detail::predicate_remove_tagged_edges::predicate_remove_tagged_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 278 · function

```
boost::detail::predicate_remove_tagged_edges::predicate_remove_tagged_edges(Graph & _g,MarkerP & _marker)
```

AST · строки 278–281

```
279 Инициализирует — : g(&_g), marker(&_marker)
280 Пустое тело функции.
```

<a id="sym-1663334"></a>

## boost::detail::predicate_remove_tagged_edges::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 283 · function

```
bool boost::detail::predicate_remove_tagged_edges::operator ()(edge_t e)
```

AST · строки 283–289

```
285 Объявляет — vertex_t dist = target(e, *g);
286 Если (marker->is_tagged(dist))
287   Возвращает true
288 Возвращает false
```

<a id="sym-1663335"></a>

## boost::detail::mmd_impl::mmd_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 343 · function

```
boost::detail::mmd_impl::mmd_impl(Graph & g,size_type n_,int delta,DegreeMap degree,InversePermutationMap inverse_perm,PermutationMap perm,SuperNodeMap supernode_size,VertexIndexMap id)
```

AST · строки 343–378

```
346 Инициализирует — : has_no_edges(true) , G(g) , delta(delta) , degree(degree) , inverse_perm(inverse_perm) , perm(perm) , supernode_size(supernode_size) , vertex_index_map(id) , index_vertex_vec(n_) , n(n_) , degreelists(n_ + 1, n_, degree, id) , numbering(inverse_perm, n_, vertex_index_map) , degree_lists_marker(n_, vertex_index_map) , marker(n_, vertex_index_map) , work_space(n_)
362 Объявляет — typename graph_traits< Graph >::vertex_iterator v, vend;
363 Объявляет — size_type vid = 0;
364 Цикл — for (boost::tie(v, vend) = vertices(G); v != vend; ++v, ++vid)
365   Записывает в index_vertex_vec[vid] значение *v
366 Записывает в index_vertex_map значение IndexVertexMap(&index_vertex_vec[0])
370 Цикл — for (boost::tie(v, vend) = vertices(G); v != vend; ++v)
372   Объявляет — typename Traits::degree_size_type d = out_degree(*v, G);
373   Вызывает put(degree, *v, d)
374   Если (0 < d)
375     Записывает в has_no_edges значение false
376   Вызывает degreelists.push(*v)
```

<a id="sym-1663336"></a>

## boost::detail::mmd_impl::do_mmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 380 · function

```
void boost::detail::mmd_impl::do_mmd()
```

AST · строки 380–458

```
386 Объявляет — typename DegreeLists::stack list_isolated = degreelists[0];
387 Цикл с условием — while (!list_isolated.empty())
389   Объявляет — vertex_t node = list_isolated.top();
390   Вызывает marker.mark_done(node)
391   Вызывает numbering(node)
392   Вызывает numbering.increment()
393   Вызывает list_isolated.pop()
396 Если (has_no_edges)
398   Завершает вызов без значения
401 Объявляет — size_type min_degree = 1;
402 Объявляет — typename DegreeLists::stack list_min_degree = degreelists[min_degree];
405 Цикл с условием — while (list_min_degree.empty())
407   Операция — ++min_degree
408   Записывает в list_min_degree значение degreelists[min_degree]
412 Цикл с условием — while (!numbering.all_done())
415   Объявляет — size_type min_degree_limit = min_degree + delta;
416   Объявляет — typename Workspace::stack llist = work_space.make_stack();
419   Цикл с условием — while (delta >= 0)
423     Цикл — for (list_min_degree = degreelists[min_degree]; list_min_degree.empty() && min_degree <= min_degree_limit; ++min_degree, list_min_degree = degreelists[min_degree])
428       Операция — ;
429     Если (min_degree > min_degree_limit)
430       Выходит из ближайшего цикла или switch — break;
432     Объявляет — const vertex_t node = list_min_degree.top();
433     Объявляет — const size_type node_id = get(vertex_index_map, node);
434     Вызывает list_min_degree.pop()
435     Вызывает numbering(node)
438     Если (numbering.all_done(supernode_size[node]))
440       Вызывает numbering.increment(supernode_size[node])
441       Выходит из ближайшего цикла или switch — break;
443     Вызывает marker.increment_tag()
444     Вызывает marker.mark_tagged(node)
446     Вызывает this->eliminate(node)
448     Вызывает numbering.increment(supernode_size[node])
449     Вызывает llist.push(node_id)
452   Если (numbering.all_done())
453     Выходит из ближайшего цикла или switch — break;
455   Вызывает this->update(llist, min_degree)
```

<a id="sym-1663337"></a>

## boost::detail::mmd_impl::eliminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 460 · function

```
void boost::detail::mmd_impl::eliminate(vertex_t node)
```

AST · строки 460–523

```
462 Объявляет — typename Workspace::stack element_neighbor = work_space.make_stack();
466 Операция — typedef typename Workspace::stack WorkStack;
467 Объявляет — predicateRemoveEdge1< Graph, MarkerP, NumberingD, WorkStack, VertexIndexMap > p(G, marker, numbering, element_neighbor, vertex_index_map);
471 Объявляет — predicate_remove_tagged_edges< Graph, MarkerP > p2(G, marker);
475 Вызывает remove_out_edge_if(node, p, G)
478 Цикл с условием — while (!element_neighbor.empty())
481   Объявляет — size_type e_id = element_neighbor.top();
482   Объявляет — vertex_t element = get(index_vertex_map, e_id);
483   Объявляет — adj_iter i, i_end;
484   Цикл — for (boost::tie(i, i_end) = adjacent_vertices(element, G); i != i_end; ++i)
487     Объявляет — vertex_t i_node = *i;
488     Если (!marker.is_tagged(i_node) && !numbering.is_numbered(i_node))
491       Вызывает marker.mark_tagged(i_node)
492       Вызывает add_edge(node, i_node, G)
495   Вызывает element_neighbor.pop()
497 Объявляет — adj_iter v, ve;
498 Цикл — for (boost::tie(v, ve) = adjacent_vertices(node, G); v != ve; ++v)
500   Объявляет — vertex_t v_node = *v;
501   Если (!degree_lists_marker.need_update(v_node) && !degree_lists_marker.outmatched_or_done(v_node))
504     Вызывает degreelists.remove(v_node)
507   Вызывает remove_out_edge_if(v_node, p2, G)
509   Если (out_degree(v_node, G) == 0)
511     Обновляет supernode_size[node] операцией += с supernode_size[v_node]
512     Записывает в supernode_size[v_node] значение 0
513     Вызывает numbering.indistinguishable(v_node, node)
514     Вызывает marker.mark_done(v_node)
515     Вызывает degree_lists_marker.mark(v_node)
517   Иначе
519     Вызывает add_edge(v_node, node, G)
520     Вызывает degree_lists_marker.mark_need_update(v_node)
```

<a id="sym-1663338"></a>

## boost::detail::mmd_impl::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 525 · function

```
void boost::detail::mmd_impl::update(Stack llist,size_type & min_degree)
```

AST · строки 525–679

```
527 Объявляет — size_type min_degree0 = min_degree + delta + 1;
529 Цикл с условием — while (!llist.empty())
531   Объявляет — size_type deg, deg0 = 0;
533   Вызывает marker.set_multiple_tag(min_degree0)
534   Объявляет — typename Workspace::stack q2list = work_space.make_stack();
535   Объявляет — typename Workspace::stack qxlist = work_space.make_stack();
537   Объявляет — vertex_t current = get(index_vertex_map, llist.top());
538   Объявляет — adj_iter i, ie;
539   Цикл — for (boost::tie(i, ie) = adjacent_vertices(current, G); i != ie; ++i)
542     Объявляет — vertex_t i_node = *i;
543     Объявляет — const size_type i_id = get(vertex_index_map, i_node);
544     Если (supernode_size[i_node] != 0)
546       Обновляет deg0 операцией += с supernode_size[i_node]
547       Вызывает marker.mark_multiple_tagged(i_node)
548       Если (degree_lists_marker.need_update(i_node))
550         Если (out_degree(i_node, G) == 2)
551           Вызывает q2list.push(i_id)
552         Иначе
553           Вызывает qxlist.push(i_id)
558   Цикл с условием — while (!q2list.empty())
560     Объявляет — const size_type u_id = q2list.top();
561     Объявляет — vertex_t u_node = get(index_vertex_map, u_id);
563     Если (degree_lists_marker.outmatched_or_done(u_node))
565       Вызывает q2list.pop()
566       Переходит к следующей итерации — continue;
568     Вызывает marker.increment_tag()
569     Записывает в deg значение deg0
571     Объявляет — adj_iter nu = adjacent_vertices(u_node, G).first;
572     Объявляет — vertex_t neighbor = *nu;
573     Если (neighbor == u_node)
575       Операция — ++nu
576       Записывает в neighbor значение *nu
578     Если (numbering.is_numbered(neighbor))
580       Объявляет — adj_iter i, ie;
581       Цикл — for (boost::tie(i, ie) = adjacent_vertices(neighbor, G); i != ie; ++i)
584         Объявляет — const vertex_t i_node = *i;
585         Если (i_node == u_node || supernode_size[i_node] == 0)
586           Переходит к следующей итерации — continue;
587         Если (marker.is_tagged(i_node))
589           Если (degree_lists_marker.need_update(i_node))
591             Если (out_degree(i_node, G) == 2)
593               Обновляет supernode_size[u_node] операцией += с supernode_size[i_node]
595               Записывает в supernode_size[i_node] значение 0
596               Вызывает numbering.indistinguishable( i_node, u_node)
598               Вызывает marker.mark_done(i_node)
599               Вызывает degree_lists_marker.mark(i_node)
601             Иначе
602               Вызывает degree_lists_marker.mark(i_node)
605         Иначе
607           Вызывает marker.mark_tagged(i_node)
608           Обновляет deg операцией += с supernode_size[i_node]
612     Иначе
613       Обновляет deg операцией += с supernode_size[neighbor]
615     Обновляет deg операцией -= с supernode_size[u_node]
616     Записывает в degree[u_node] значение deg
617     Вызывает degreelists[deg].push(u_node)
619     Вызывает degree_lists_marker.unmark(u_node)
620     Если (min_degree > deg)
621       Записывает в min_degree значение deg
622     Вызывает q2list.pop()
625   Цикл с условием — while (!qxlist.empty())
627     Объявляет — const size_type u_id = qxlist.top();
628     Объявляет — const vertex_t u_node = get(index_vertex_map, u_id);
631     Если (degree_lists_marker.outmatched_or_done(u_node))
633       Вызывает qxlist.pop()
634       Переходит к следующей итерации — continue;
636     Вызывает marker.increment_tag()
637     Записывает в deg значение deg0
638     Объявляет — adj_iter i, ie;
639     Цикл — for (boost::tie(i, ie) = adjacent_vertices(u_node, G); i != ie; ++i)
642       Объявляет — vertex_t i_node = *i;
643       Если (marker.is_tagged(i_node))
644         Переходит к следующей итерации — continue;
645       Вызывает marker.mark_tagged(i_node)
647       Если (numbering.is_numbered(i_node))
649         Объявляет — adj_iter j, je;
650         Цикл — for (boost::tie(j, je) = adjacent_vertices(i_node, G); j != je; ++j)
654           Объявляет — const vertex_t j_node = *j;
655           Если (marker.is_not_tagged(j_node))
657             Вызывает marker.mark_tagged(j_node)
658             Обновляет deg операцией += с supernode_size[j_node]
662       Иначе
663         Обновляет deg операцией += с supernode_size[i_node]
665     Обновляет deg операцией -= с supernode_size[u_node]
666     Записывает в degree[u_node] значение deg
667     Вызывает degreelists[deg].push(u_node)
669     Вызывает degree_lists_marker.unmark(u_node)
670     Если (min_degree > deg)
671       Записывает в min_degree значение deg
672     Вызывает qxlist.pop()
675   Вызывает marker.set_tag_as_multiple_tag()
676   Вызывает llist.pop()
```

<a id="sym-1663339"></a>

## boost::detail::mmd_impl::build_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 681 · function

```
void boost::detail::mmd_impl::build_permutation(InversePermutationMap next,PermutationMap prev)
```

AST · строки 681–727

```
684 Объявляет — size_type i;
685 Цикл — for (i = 0; i < n; ++i)
687   Объявляет — diff_t size = supernode_size[get(index_vertex_map, i)];
688   Если (size <= 0)
690     Записывает в prev[i] значение next[i]
691     Записывает в supernode_size[get(index_vertex_map, i)] значение next[i] + 1
694   Иначе
695     Записывает в prev[i] значение -next[i]
697 Цикл — for (i = 1; i < n + 1; ++i)
699   Если (prev[i - 1] > 0)
700     Переходит к следующей итерации — continue;
701   Объявляет — diff_t parent = i;
702   Цикл с условием — while (prev[parent - 1] < 0)
704     Записывает в parent значение -prev[parent - 1]
707   Объявляет — diff_t root = parent;
708   Объявляет — diff_t num = prev[root - 1] + 1;
709   Записывает в next[i - 1] значение -num
710   Записывает в prev[root - 1] значение num
712   Записывает в parent значение i
713   Объявляет — diff_t next_node = -prev[parent - 1];
714   Цикл с условием — while (next_node > 0)
716     Записывает в prev[parent - 1] значение -root
717     Записывает в parent значение next_node
718     Записывает в next_node значение -prev[parent - 1]
721 Цикл — for (i = 0; i < n; i++)
723   Объявляет — diff_t num = -next[i] - 1;
724   Записывает в next[i] значение num
725   Записывает в prev[num] значение i
```

<a id="sym-1663340"></a>

## boost::minimum_degree_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/minimum_degree_ordering.hpp, строка 746 · function

```
void boost::minimum_degree_ordering(Graph & G,DegreeMap degree,InversePermutationMap inverse_perm,PermutationMap perm,SuperNodeMap supernode_size,int delta,VertexIndexMap vertex_index_map)
```

AST · строки 746–756

```
750 Объявляет — detail::mmd_impl< Graph, DegreeMap, InversePermutationMap, PermutationMap, SuperNodeMap, VertexIndexMap > impl(G, num_vertices(G), delta, degree, inverse_perm, perm, supernode_size, vertex_index_map);
754 Вызывает impl.do_mmd()
755 Вызывает impl.build_permutation(inverse_perm, perm)
```

<a id="sym-1663341"></a>

## boost::bgl_named_params::bgl_named_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 191 · function

```
boost::bgl_named_params::bgl_named_params(T v=T ())
```

AST · строки 191–191

```
191 Инициализирует — : m_value(v)
191 Пустое тело функции.
```

<a id="sym-1663342"></a>

## boost::bgl_named_params::bgl_named_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 192 · function

```
boost::bgl_named_params::bgl_named_params(T v,const Base & b)
```

AST · строки 192–192

```
192 Инициализирует — : m_value(v), m_base(b)
192 Пустое тело функции.
```

<a id="sym-1663343"></a>

## boost::bgl_named_params::vertex_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 224 · function

```
BOOST_BGL_DECLARE_NAMED_PARAMS bgl_named_params<PType,vertex_color_t,self> boost::bgl_named_params::vertex_color_map(const PType & p) const
```

Возвращает результат this->color_map с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает this->color_map(p)
```

<a id="sym-1663344"></a>

## boost::vertex_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 258 · function

```
BOOST_BGL_DECLARE_NAMED_PARAMS bgl_named_params<PType,vertex_color_t> boost::vertex_color_map(const PType & p)
```

Возвращает результат color_map с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает color_map(p)
```

<a id="sym-1663345"></a>

## boost::lookup_named_param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 282 · function

```
const T & boost::lookup_named_param::get(const bgl_named_params<T,Tag,Base> & p)
```

Границы Ctags · строки 282–285

```
284 Возвращает p.m_value
```

<a id="sym-1663346"></a>

## boost::lookup_named_param::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 292 · function

```
const type & boost::lookup_named_param::get(const bgl_named_params<T,Tag,Base> & p)
```

Границы Ctags · строки 292–295

```
294 Возвращает lookup_named_param< Tag1, Base >::get(p.m_base)
```

<a id="sym-1663347"></a>

## boost::lookup_named_param_def::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 302 · function

```
const Def & boost::lookup_named_param_def::get(const Args &,const Def & def)
```

Границы Ctags · строки 302–302

```
302 Возвращает def
```

<a id="sym-1663348"></a>

## boost::lookup_named_param_def::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 309 · function

```
const type & boost::lookup_named_param_def::get(const bgl_named_params<T,Tag,Base> & p,const Def &)
```

Границы Ctags · строки 309–313

```
312 Возвращает p.m_value
```

<a id="sym-1663349"></a>

## boost::lookup_named_param_def::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 321 · function

```
const type & boost::lookup_named_param_def::get(const bgl_named_params<T,Tag,Base> & p,const Def & def)
```

Границы Ctags · строки 321–325

```
324 Возвращает lookup_named_param_def< Tag1, Base, Def >::get(p.m_base, def)
```

<a id="sym-1663350"></a>

## boost::get_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 341 · function

```
const typename lookup_named_param_def<Tag,Args,param_not_found>::type & boost::get_param(const Args & p,Tag)
```

AST · строки 341–345

```
343 Возвращает lookup_named_param_def< Tag, Args, param_not_found >::get( p, g_param_not_found)
```

<a id="sym-1663351"></a>

## boost::choose_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 348 · function

```
const P & boost::choose_param(const P & param,const Default &)
```

Границы Ctags · строки 348–351

```
350 Возвращает param
```

<a id="sym-1663352"></a>

## boost::choose_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 354 · function

```
Default boost::choose_param(const param_not_found &,const Default & d)
```

AST · строки 354–357

```
356 Возвращает d
```

<a id="sym-1663353"></a>

## boost::is_default_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 359 · function

```
bool boost::is_default_param(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 359–359

```
359 Возвращает false
```

<a id="sym-1663354"></a>

## boost::is_default_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 361 · function

```
bool boost::is_default_param(const param_not_found &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 361–361

```
361 Возвращает true
```

<a id="sym-1663355"></a>

## boost::detail::choose_impl_helper::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 395 · function

```
property_map<typename boost::remove_const<Graph>::type,PropertyTag>::const_type boost::detail::choose_impl_helper::f(boost::mpl::true_,const Graph & g,const Param &,PropertyTag tag)
```

Возвращает результат get с аргументами tag, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает get(tag, g)
```

<a id="sym-1663356"></a>

## boost::detail::choose_impl_helper::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 404 · function

```
property_map<typename boost::remove_const<Graph>::type,PropertyTag>::type boost::detail::choose_impl_helper::f(boost::mpl::false_,Graph & g,const Param &,PropertyTag tag)
```

Возвращает результат get с аргументами tag, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает get(tag, g)
```

<a id="sym-1663357"></a>

## boost::detail::choose_impl_helper::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 414 · function

```
Param boost::detail::choose_impl_helper::f(GraphIsConst,const Graph &,const Param & p,PropertyTag)
```

AST · строки 414–417

```
416 Возвращает p
```

<a id="sym-1663358"></a>

## boost::choose_const_pmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 424 · function

```
detail::choose_impl_result<boost::mpl::true_,Graph,Param,PropertyTag>::type boost::choose_const_pmap(const Param & p,const Graph & g,PropertyTag tag)
```

AST · строки 424–428

```
426 Возвращает detail::choose_impl_helper< !boost::is_same< Param, param_not_found >::value >::f(boost::mpl::true_(), g, p, tag)
```

<a id="sym-1663359"></a>

## boost::choose_pmap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 433 · function

```
detail::choose_impl_result<boost::mpl::false_,Graph,Param,PropertyTag>::type boost::choose_pmap(const Param & p,Graph & g,PropertyTag tag)
```

AST · строки 433–437

```
435 Возвращает detail::choose_impl_helper< !boost::is_same< Param, param_not_found >::value >::f(boost::mpl::false_(), g, p, tag)
```

<a id="sym-1663360"></a>

## boost::detail::convert_bgl_params_to_boost_parameter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 504 · function

```
type boost::detail::convert_bgl_params_to_boost_parameter::conv(const T & x)
```

AST · строки 504–507

```
506 Возвращает type(tagged_arg_type(x.m_value), rest_conv::conv(x.m_base))
```

<a id="sym-1663361"></a>

## boost::detail::convert_bgl_params_to_boost_parameter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 516 · function

```
type boost::detail::convert_bgl_params_to_boost_parameter::conv(const bgl_named_params<P,int,R> & x)
```

Возвращает результат rest_conv::conv с аргументами x.m_base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает rest_conv::conv(x.m_base)
```

<a id="sym-1663362"></a>

## boost::detail::convert_bgl_params_to_boost_parameter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 526 · function

```
type boost::detail::convert_bgl_params_to_boost_parameter::conv(const boost::no_property &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает type()
```

<a id="sym-1663363"></a>

## boost::detail::convert_bgl_params_to_boost_parameter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 533 · function

```
type boost::detail::convert_bgl_params_to_boost_parameter::conv(const boost::no_named_parameters &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает type()
```

<a id="sym-1663364"></a>

## boost::detail::override_const_property_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 555 · function

```
result_type boost::detail::override_const_property_t::operator ()(const Graph &,const ArgType & a) const
```

AST · строки 555–558

```
557 Возвращает a
```

<a id="sym-1663365"></a>

## boost::detail::override_const_property_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 566 · function

```
result_type boost::detail::override_const_property_t::operator ()(const Graph & g,const ArgType &) const
```

AST · строки 566–569

```
568 Возвращает get(Prop(), g)
```

<a id="sym-1663366"></a>

## boost::detail::override_const_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 584 · function

```
override_const_property_result<ArgPack,Tag,Prop,Graph>::type boost::detail::override_const_property(const ArgPack & ap,const boost::parameter::keyword<Tag> & t,const Graph & g,Prop)
```

AST · строки 584–592

```
587 Операция — typedef typename boost::mpl::has_key< ArgPack, Tag >::type _parameter_exists;
589 Возвращает override_const_property_t< typename boost::parameter::value_type< ArgPack, Tag, int >::type, Prop, Graph, _parameter_exists::value >()(g, ap[t | 0])
```

<a id="sym-1663367"></a>

## boost::detail::override_property_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 598 · function

```
result_type boost::detail::override_property_t::operator ()(const Graph &,typename boost::add_lvalue_reference<ArgType>::type a) const
```

AST · строки 598–602

```
601 Возвращает a
```

<a id="sym-1663368"></a>

## boost::detail::override_property_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 609 · function

```
result_type boost::detail::override_property_t::operator ()(const Graph & g,const ArgType &) const
```

AST · строки 609–612

```
611 Возвращает get(Prop(), g)
```

<a id="sym-1663369"></a>

## boost::detail::override_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 627 · function

```
override_property_result<ArgPack,Tag,Prop,Graph>::type boost::detail::override_property(const ArgPack & ap,const boost::parameter::keyword<Tag> & t,const Graph & g,Prop)
```

AST · строки 627–635

```
630 Операция — typedef typename boost::mpl::has_key< ArgPack, Tag >::type _parameter_exists;
632 Возвращает override_property_t< typename boost::parameter::value_type< ArgPack, Tag, int >::type, Prop, Graph, _parameter_exists::value >()(g, ap[t | 0])
```

<a id="sym-1663370"></a>

## boost::detail::map_maker_helper::make_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 762 · function

```
PM boost::detail::map_maker_helper::make_map(const Graph &,Value,const PM & pm,const ArgPack &)
```

AST · строки 762–765

```
764 Возвращает pm
```

<a id="sym-1663371"></a>

## boost::detail::map_maker_helper::make_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 781 · function

```
map_type boost::detail::map_maker_helper::make_map(const Graph & g,Value v,const PM &,const ArgPack & ap)
```

AST · строки 781–788

```
784 Возвращает make_shared_array_property_map(num_vertices(g), v, override_const_property(ap, boost::graph::keywords::_vertex_index_map, g, vertex_index))
```

<a id="sym-1663372"></a>

## boost::detail::map_maker::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 797 · prototype

```
boost::detail::map_maker::BOOST_STATIC_CONSTANT(bool,has_map=(_parameter_exists::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663373"></a>

## boost::detail::map_maker::make_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 803 · function

```
map_type boost::detail::map_maker::make_map(const Graph & g,const ArgPack & ap,ValueType default_value)
```

Возвращает результат helper::make_map с аргументами g, default_value, ap[::boost::parameter::keyword< MapTag >::instance | 0], ap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–808

```
806 Возвращает helper::make_map(g, default_value, ap[::boost::parameter::keyword< MapTag >::instance | 0], ap)
```

<a id="sym-1663374"></a>

## boost::detail::make_property_map_from_arg_pack_gen::make_property_map_from_arg_pack_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 817 · function

```
boost::detail::make_property_map_from_arg_pack_gen::make_property_map_from_arg_pack_gen(ValueType default_value)
```

AST · строки 817–820

```
818 Инициализирует — : default_value(default_value)
819 Пустое тело функции.
```

<a id="sym-1663375"></a>

## boost::detail::make_property_map_from_arg_pack_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 824 · function

```
map_maker<Graph,ArgPack,MapTag,ValueType>::map_type boost::detail::make_property_map_from_arg_pack_gen::operator ()(const Graph & g,const ArgPack & ap) const
```

AST · строки 824–828

```
826 Возвращает map_maker< Graph, ArgPack, MapTag, ValueType >::make_map( g, ap, default_value)
```

<a id="sym-1663376"></a>

## boost::detail::make_property_map_from_arg_pack_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 837 · function

```
map_maker<Graph,ArgPack,MapTag,ValueType>::map_type boost::detail::make_property_map_from_arg_pack_gen::operator ()(const Graph & g,const ArgPack & ap,ValueType default_value) const
```

AST · строки 837–842

```
840 Возвращает map_maker< Graph, ArgPack, MapTag, ValueType >::make_map( g, ap, default_value)
```

<a id="sym-1663377"></a>

## boost::detail::make_color_map_from_arg_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 847 · prototype

```
const make_property_map_from_arg_pack_gen<boost::graph::keywords::tag::color_map,default_color_type> boost::detail::make_color_map_from_arg_pack(white_color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1663378"></a>

## boost::detail::priority_queue_maker_helper::make_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 856 · function

```
priority_queue_type boost::detail::priority_queue_maker_helper::make_queue(const Graph &,const ArgPack &,KeyT,const Q & q)
```

AST · строки 856–860

```
859 Возвращает q
```

<a id="sym-1663379"></a>

## boost::detail::priority_queue_maker_helper::make_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 878 · function

```
priority_queue_type boost::detail::priority_queue_maker_helper::make_queue(const Graph & g,const ArgPack & ap,KeyT defaultKey,const Q &)
```

AST с фрагментами · строки 878–888

```
881 Возвращает priority_queue_type( map_maker< Graph, ArgPack, KeyMapTag, KeyT >::make_map( g, ap, defaultKey), map_maker< Graph, ArgPack, IndexInHeapMapTag, default_index_in_heap_type >::make_map(g, ap, typename boost::property_traits< index_in_heap_map >::value_type(-1)))
```

<a id="sym-1663380"></a>

## boost::detail::priority_queue_maker::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 898 · prototype

```
boost::detail::priority_queue_maker::BOOST_STATIC_CONSTANT(bool,g_hasQ=(_parameter_exists::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663381"></a>

## boost::detail::priority_queue_maker::make_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 911 · function

```
priority_queue_type boost::detail::priority_queue_maker::make_queue(const Graph & g,const ArgPack & ap,KeyT defaultKey)
```

Возвращает результат helper::make_queue с аргументами g, ap, defaultKey, ap[::boost::parameter::keyword< PriorityQueueTag >::instance | 0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–917

```
914 Возвращает helper::make_queue(g, ap, defaultKey, ap[::boost::parameter::keyword< PriorityQueueTag >::instance | 0])
```

<a id="sym-1663382"></a>

## boost::detail::make_priority_queue_from_arg_pack_gen::make_priority_queue_from_arg_pack_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 929 · function

```
boost::detail::make_priority_queue_from_arg_pack_gen::make_priority_queue_from_arg_pack_gen(KeyT defaultKey_)
```

AST · строки 929–932

```
930 Инициализирует — : defaultKey(defaultKey_)
931 Пустое тело функции.
```

<a id="sym-1663383"></a>

## boost::detail::make_priority_queue_from_arg_pack_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 951 · function

```
priority_queue_maker<Graph,ArgPack,KeyT,ValueT,PriorityQueueTag,KeyMapTag,IndexInHeapMapTag,Compare>::priority_queue_type boost::detail::make_priority_queue_from_arg_pack_gen::operator ()(const Graph & g,const ArgPack & ap) const
```

AST · строки 951–956

```
953 Возвращает priority_queue_maker< Graph, ArgPack, KeyT, ValueT, PriorityQueueTag, KeyMapTag, IndexInHeapMapTag, Compare >::make_queue(g, ap, defaultKey)
```

<a id="sym-1663384"></a>

## boost::detail::get_null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 960 · function

```
boost::graph_traits<G>::vertex_descriptor boost::detail::get_null_vertex(const G &)
```

AST · строки 960–964

```
963 Возвращает boost::graph_traits< G >::null_vertex()
```

<a id="sym-1663385"></a>

## boost::detail::get_default_starting_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 968 · function

```
boost::graph_traits<G>::vertex_descriptor boost::detail::get_default_starting_vertex(const G & g)
```

AST · строки 968–976

```
970 Объявляет — std::pair< typename boost::graph_traits< G >::vertex_iterator, typename boost::graph_traits< G >::vertex_iterator > iters = vertices(g);
973 Возвращает (iters.first == iters.second) ? boost::graph_traits< G >::null_vertex() : *iters.first
```

<a id="sym-1663386"></a>

## boost::detail::get_default_starting_vertex_t::get_default_starting_vertex_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 983 · function

```
boost::detail::get_default_starting_vertex_t::get_default_starting_vertex_t(const G & g)
```

AST · строки 983–983

```
983 Инициализирует — : g(g)
983 Пустое тело функции.
```

<a id="sym-1663387"></a>

## boost::detail::get_default_starting_vertex_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 984 · function

```
result_type boost::detail::get_default_starting_vertex_t::operator ()() const
```

Возвращает результат get_default_starting_vertex с аргументами g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–987

```
986 Возвращает get_default_starting_vertex(g)
```

<a id="sym-1663388"></a>

## boost::detail::get_max::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_function_params.hpp, строка 994 · function

```
T boost::detail::get_max::operator ()() const
```

AST · строки 994–994

```
994 Возвращает (std::numeric_limits< T >::max)()
```

<a id="sym-1663389"></a>

## boost::graph::vertex_from_name::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 96 · function

```
VertexProperty boost::graph::vertex_from_name::operator ()(const vertex_name_type & name)
```

Возвращает результат VertexProperty с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает VertexProperty(name)
```

<a id="sym-1663390"></a>

## boost::graph::cannot_add_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 120 · function

```
VertexProperty boost::graph::cannot_add_vertex::operator ()(const vertex_name_type &)
```

AST · строки 120–125

```
122 Вызывает boost::throw_exception( std::runtime_error("add_vertex: " "unable to create a vertex from its name"))
```

<a id="sym-1663391"></a>

## boost::graph::named_graph::extract_name_from_vertex::extract_name_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 221 · function

```
boost::graph::named_graph::extract_name_from_vertex::extract_name_from_vertex(Graph & graph,const extract_name_type & extract)
```

AST · строки 221–225

```
223 Инициализирует — : graph(graph), extract(extract)
224 Пустое тело функции.
```

<a id="sym-1663392"></a>

## boost::graph::named_graph::extract_name_from_vertex::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 227 · function

```
const result_type & boost::graph::named_graph::extract_name_from_vertex::operator ()(Vertex vertex) const
```

Возвращает результат extract с аргументами graph[vertex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–230

```
229 Возвращает extract(graph[vertex])
```

<a id="sym-1663393"></a>

## boost::graph::named_graph::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 252 · prototype

```
boost::graph::named_graph::named_graph(const extract_name_type & extract=extract_name_type (),const vertex_constructor_type & vertex_constructor=vertex_constructor_type ())
```

Комментарий исходника

```
Construct an instance of the named graph mixin, using the given
function object to extract a name from the bundled property
associated with a vertex.
```

<a id="sym-1663394"></a>

## boost::graph::named_graph::added_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 258 · prototype

```
void boost::graph::named_graph::added_vertex(Vertex vertex)
```

Комментарий исходника

```
Notify the named_graph that we have added the given vertex. The
name of the vertex will be added to the mapping.
```

<a id="sym-1663395"></a>

## boost::graph::named_graph::removing_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 263 · prototype

```
void boost::graph::named_graph::removing_vertex(Vertex vertex,VertexIterStability)
```

Комментарий исходника

```
Notify the named_graph that we are removing the given
vertex. The name of the vertex will be removed from the mapping.
```

<a id="sym-1663396"></a>

## boost::graph::named_graph::clearing_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 267 · prototype

```
void boost::graph::named_graph::clearing_graph()
```

Комментарий исходника

```
Notify the named_graph that we are clearing the graph.
This will clear out all of the name->vertex mappings
```

<a id="sym-1663397"></a>

## boost::graph::named_graph::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 270 · function

```
Graph & boost::graph::named_graph::derived()
```

Границы Ctags · строки 270–270

```
270 Возвращает static_cast< Graph& >(*this)
```

<a id="sym-1663398"></a>

## boost::graph::named_graph::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 271 · function

```
const Graph & boost::graph::named_graph::derived() const
```

Границы Ctags · строки 271–274

```
273 Возвращает static_cast< const Graph& >(*this)
```

<a id="sym-1663399"></a>

## boost::graph::named_graph::extract_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 277 · prototype

```
extract_name_type::result_type boost::graph::named_graph::extract_name(const bundled_vertex_property_type & property) const
```

Комментарий исходника

```
Extract the name from a vertex property instance
```

<a id="sym-1663400"></a>

## boost::graph::named_graph::vertex_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 282 · prototype

```
optional<vertex_descriptor> boost::graph::named_graph::vertex_by_property(const bundled_vertex_property_type & property) const
```

Комментарий исходника

```
Search for a vertex that has the given property (based on its
name)
```

<a id="sym-1663401"></a>

## boost::graph::BGL_NAMED_GRAPH::named_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 299 · function

```
boost::graph::BGL_NAMED_GRAPH::named_graph(const extract_name_type & extract,const vertex_constructor_type & vertex_constructor)
```

AST · строки 299–308

```
301 Инициализирует — : named_vertices(typename named_vertices_type::ctor_args_list( boost::make_tuple(boost::make_tuple(0, // initial number of buckets extract_name_from_vertex(derived(), extract), boost::hash< vertex_name_type >(), std::equal_to< vertex_name_type >())))) , vertex_constructor(vertex_constructor)
307 Пустое тело функции.
```

<a id="sym-1663402"></a>

## boost::graph::BGL_NAMED_GRAPH::added_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 311 · function

```
void boost::graph::BGL_NAMED_GRAPH::added_vertex(Vertex vertex)
```

Передаёт управление named_vertices.insert с аргументами vertex. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает named_vertices.insert(vertex)
```

<a id="sym-1663403"></a>

## boost::graph::BGL_NAMED_GRAPH::removing_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 318 · function

```
void boost::graph::BGL_NAMED_GRAPH::removing_vertex(Vertex vertex,VertexIterStability)
```

AST · строки 318–333

```
321 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::is_base_of< boost::graph_detail::stable_tag, VertexIterStability >::value), "Named graphs cannot use vecS as vertex container and remove " "vertices; the lack of vertex descriptor stability (which iterator " "stability is a proxy for) means that the name -> vertex mapping " "would need to be completely rebuilt after each deletion.  See " "https://svn.boost.org/trac/boost/ticket/7863 for more information " "and a test case.")
330 Операция — typedef typename BGL_NAMED_GRAPH::vertex_name_type vertex_name_type;
331 Объявляет — const vertex_name_type& vertex_name = extract_name(derived()[vertex]);
332 Вызывает named_vertices.erase(vertex_name)
```

<a id="sym-1663404"></a>

## boost::graph::BGL_NAMED_GRAPH::clearing_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 336 · function

```
void boost::graph::BGL_NAMED_GRAPH::clearing_graph()
```

Передаёт управление named_vertices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает named_vertices.clear()
```

<a id="sym-1663405"></a>

## boost::graph::BGL_NAMED_GRAPH::extract_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 343 · function

```
BGL_NAMED_GRAPH::extract_name_type::result_type boost::graph::BGL_NAMED_GRAPH::extract_name(const bundled_vertex_property_type & property) const
```

AST · строки 343–346

```
345 Возвращает named_vertices.key_extractor().extract(property)
```

<a id="sym-1663406"></a>

## boost::graph::BGL_NAMED_GRAPH::vertex_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 350 · function

```
optional<typename BGL_NAMED_GRAPH::vertex_descriptor> boost::graph::BGL_NAMED_GRAPH::vertex_by_property(const bundled_vertex_property_type & property) const
```

AST · строки 350–354

```
353 Возвращает find_vertex(extract_name(property), *this)
```

<a id="sym-1663407"></a>

## boost::graph::find_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 358 · function

```
optional<Vertex> boost::graph::find_vertex(typename BGL_NAMED_GRAPH::vertex_name_type const & name,const BGL_NAMED_GRAPH & g)
```

AST · строки 358–377

```
362 Операция — typedef typename BGL_NAMED_GRAPH::vertices_by_name_type vertices_by_name_type;
366 Объявляет — vertices_by_name_type const& vertices_by_name = g.named_vertices.template get< vertex_name_t >();
370 Объявляет — typename vertices_by_name_type::const_iterator iter = vertices_by_name.find(name);
373 Если (iter == vertices_by_name.end())
374   Возвращает optional< Vertex >()
375 Иначе
376   Возвращает *iter
```

<a id="sym-1663408"></a>

## boost::graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 388 · function

```
disable_if<is_same<typename BGL_NAMED_GRAPH::vertex_name_type,VertexProperty>,Vertex>::type boost::graph::add_vertex(typename BGL_NAMED_GRAPH::vertex_name_type const & name,BGL_NAMED_GRAPH & g)
```

AST · строки 388–397

```
391 Если (optional< Vertex > vertex = find_vertex(name, g))
393   Возвращает *vertex
394 Иначе
396   Возвращает add_vertex(g.vertex_constructor(name), g.derived())
```

<a id="sym-1663409"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 401 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,BGL_NAMED_GRAPH & g)
```

AST · строки 401–408

```
406 Возвращает add_edge(add_vertex(u_name, g.derived()), add_vertex(v_name, g.derived()), g.derived())
```

<a id="sym-1663410"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 412 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_descriptor const & u,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,BGL_NAMED_GRAPH & g)
```

AST · строки 412–418

```
417 Возвращает add_edge(u, add_vertex(v_name, g.derived()), g.derived())
```

<a id="sym-1663411"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 422 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_descriptor const & v,BGL_NAMED_GRAPH & g)
```

AST · строки 422–428

```
427 Возвращает add_edge(add_vertex(u_name, g.derived()), v, g.derived())
```

<a id="sym-1663412"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 432 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_descriptor const & u,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,typename edge_property_type<Graph>::type const & p,BGL_NAMED_GRAPH & g)
```

AST · строки 432–438

```
437 Возвращает add_edge(u, add_vertex(v_name, g.derived()), p, g.derived())
```

<a id="sym-1663413"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 441 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_descriptor const & v,typename edge_property_type<Graph>::type const & p,BGL_NAMED_GRAPH & g)
```

AST · строки 441–447

```
446 Возвращает add_edge(add_vertex(u_name, g.derived()), v, p, g.derived())
```

<a id="sym-1663414"></a>

## boost::graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 450 · function

```
std::pair<typename graph_traits<Graph>::edge_descriptor,bool> boost::graph::add_edge(typename BGL_NAMED_GRAPH::vertex_name_type const & u_name,typename BGL_NAMED_GRAPH::vertex_name_type const & v_name,typename edge_property_type<Graph>::type const & p,BGL_NAMED_GRAPH & g)
```

AST · строки 450–457

```
455 Возвращает add_edge(add_vertex(u_name, g.derived()), add_vertex(v_name, g.derived()), p, g.derived())
```

<a id="sym-1663415"></a>

## boost::graph::maybe_named_graph::added_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 495 · function

```
void boost::graph::maybe_named_graph::added_vertex(Vertex)
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1663416"></a>

## boost::graph::maybe_named_graph::removing_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 500 · function

```
void boost::graph::maybe_named_graph::removing_vertex(Vertex,VertexIterStability)
```

AST · строки 500–502

```
501 Пустое тело функции.
```

<a id="sym-1663417"></a>

## boost::graph::maybe_named_graph::clearing_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 506 · function

```
void boost::graph::maybe_named_graph::clearing_graph()
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-1663418"></a>

## boost::graph::maybe_named_graph::vertex_by_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/named_graph.hpp, строка 510 · function

```
optional<Vertex> boost::graph::maybe_named_graph::vertex_by_property(const bundled_vertex_property_type &)
```

AST · строки 510–514

```
513 Возвращает optional< Vertex >()
```

<a id="sym-1663419"></a>

## boost::NeighborBFSVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 34 · function

```
void boost::NeighborBFSVisitorConcept::constraints()
```

AST · строки 34–51

```
36 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
37 Вызывает vis.initialize_vertex(u, g)
38 Вызывает vis.discover_vertex(u, g)
39 Вызывает vis.examine_vertex(u, g)
40 Вызывает vis.examine_out_edge(e, g)
41 Вызывает vis.examine_in_edge(e, g)
42 Вызывает vis.tree_out_edge(e, g)
43 Вызывает vis.tree_in_edge(e, g)
44 Вызывает vis.non_tree_out_edge(e, g)
45 Вызывает vis.non_tree_in_edge(e, g)
46 Вызывает vis.gray_target(e, g)
47 Вызывает vis.black_target(e, g)
48 Вызывает vis.gray_source(e, g)
49 Вызывает vis.black_source(e, g)
50 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1663420"></a>

## boost::neighbor_bfs_visitor::neighbor_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 61 · function

```
boost::neighbor_bfs_visitor::neighbor_bfs_visitor(Visitors vis=Visitors ())
```

AST · строки 61–61

```
61 Инициализирует — : m_vis(vis)
61 Пустое тело функции.
```

<a id="sym-1663421"></a>

## boost::neighbor_bfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 64 · function

```
void boost::neighbor_bfs_visitor::initialize_vertex(Vertex u,Graph & g)
```

AST · строки 64–67

```
66 Вызывает invoke_visitors(m_vis, u, g, on_initialize_vertex())
```

<a id="sym-1663422"></a>

## boost::neighbor_bfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 69 · function

```
void boost::neighbor_bfs_visitor::discover_vertex(Vertex u,Graph & g)
```

AST · строки 69–72

```
71 Вызывает invoke_visitors(m_vis, u, g, on_discover_vertex())
```

<a id="sym-1663423"></a>

## boost::neighbor_bfs_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 74 · function

```
void boost::neighbor_bfs_visitor::examine_vertex(Vertex u,Graph & g)
```

AST · строки 74–77

```
76 Вызывает invoke_visitors(m_vis, u, g, on_examine_vertex())
```

<a id="sym-1663424"></a>

## boost::neighbor_bfs_visitor::examine_out_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 78 · function

```
void boost::neighbor_bfs_visitor::examine_out_edge(Edge e,Graph & g)
```

AST · строки 78–81

```
80 Вызывает invoke_visitors(m_vis, e, g, on_examine_edge())
```

<a id="sym-1663425"></a>

## boost::neighbor_bfs_visitor::tree_out_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 82 · function

```
void boost::neighbor_bfs_visitor::tree_out_edge(Edge e,Graph & g)
```

AST · строки 82–85

```
84 Вызывает invoke_visitors(m_vis, e, g, on_tree_edge())
```

<a id="sym-1663426"></a>

## boost::neighbor_bfs_visitor::non_tree_out_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 87 · function

```
void boost::neighbor_bfs_visitor::non_tree_out_edge(Edge e,Graph & g)
```

AST · строки 87–90

```
89 Вызывает invoke_visitors(m_vis, e, g, on_non_tree_edge())
```

<a id="sym-1663427"></a>

## boost::neighbor_bfs_visitor::gray_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 91 · function

```
void boost::neighbor_bfs_visitor::gray_target(Edge e,Graph & g)
```

AST · строки 91–94

```
93 Вызывает invoke_visitors(m_vis, e, g, on_gray_target())
```

<a id="sym-1663428"></a>

## boost::neighbor_bfs_visitor::black_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 95 · function

```
void boost::neighbor_bfs_visitor::black_target(Edge e,Graph & g)
```

AST · строки 95–98

```
97 Вызывает invoke_visitors(m_vis, e, g, on_black_target())
```

<a id="sym-1663429"></a>

## boost::neighbor_bfs_visitor::examine_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 99 · function

```
void boost::neighbor_bfs_visitor::examine_in_edge(Edge e,Graph & g)
```

AST · строки 99–102

```
101 Вызывает invoke_visitors(m_vis, e, g, on_examine_edge())
```

<a id="sym-1663430"></a>

## boost::neighbor_bfs_visitor::tree_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 103 · function

```
void boost::neighbor_bfs_visitor::tree_in_edge(Edge e,Graph & g)
```

AST · строки 103–106

```
105 Вызывает invoke_visitors(m_vis, e, g, on_tree_edge())
```

<a id="sym-1663431"></a>

## boost::neighbor_bfs_visitor::non_tree_in_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 107 · function

```
void boost::neighbor_bfs_visitor::non_tree_in_edge(Edge e,Graph & g)
```

AST · строки 107–110

```
109 Вызывает invoke_visitors(m_vis, e, g, on_non_tree_edge())
```

<a id="sym-1663432"></a>

## boost::neighbor_bfs_visitor::gray_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 111 · function

```
void boost::neighbor_bfs_visitor::gray_source(Edge e,Graph & g)
```

AST · строки 111–114

```
113 Вызывает invoke_visitors(m_vis, e, g, on_gray_target())
```

<a id="sym-1663433"></a>

## boost::neighbor_bfs_visitor::black_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 115 · function

```
void boost::neighbor_bfs_visitor::black_source(Edge e,Graph & g)
```

AST · строки 115–118

```
117 Вызывает invoke_visitors(m_vis, e, g, on_black_target())
```

<a id="sym-1663434"></a>

## boost::neighbor_bfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 120 · function

```
void boost::neighbor_bfs_visitor::finish_vertex(Vertex u,Graph & g)
```

AST · строки 120–123

```
122 Вызывает invoke_visitors(m_vis, u, g, on_finish_vertex())
```

<a id="sym-1663435"></a>

## boost::make_neighbor_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 130 · function

```
neighbor_bfs_visitor<Visitors> boost::make_neighbor_bfs_visitor(Visitors vis)
```

AST · строки 130–133

```
132 Возвращает neighbor_bfs_visitor< Visitors >(vis)
```

<a id="sym-1663436"></a>

## boost::detail::neighbor_bfs_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 140 · function

```
void boost::detail::neighbor_bfs_impl(const BidirectionalGraph & g,typename graph_traits<BidirectionalGraph>::vertex_descriptor s,Buffer & Q,BFSVisitor vis,ColorMap color)
```

AST · строки 140–216

```
145 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< BidirectionalGraph >))
146 Операция — typedef graph_traits< BidirectionalGraph > GTraits;
147 Операция — typedef typename GTraits::vertex_descriptor Vertex;
148 Операция — typedef typename GTraits::edge_descriptor Edge;
149 Вызывает BOOST_CONCEPT_ASSERT( (NeighborBFSVisitorConcept< BFSVisitor, BidirectionalGraph >))
151 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ColorMap, Vertex >))
152 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
153 Операция — typedef color_traits< ColorValue > Color;
155 Вызывает put(color, s, Color::gray())
156 Вызывает vis.discover_vertex(s, g)
157 Вызывает Q.push(s)
158 Цикл с условием — while (!Q.empty())
160   Объявляет — Vertex u = Q.top();
161   Вызывает Q.pop()
162   Вызывает vis.examine_vertex(u, g)
164   Объявляет — typename GTraits::out_edge_iterator ei, ei_end;
165   Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
167     Объявляет — Edge e = *ei;
168     Вызывает vis.examine_out_edge(e, g)
169     Объявляет — Vertex v = target(e, g);
170     Объявляет — ColorValue v_color = get(color, v);
171     Если (v_color == Color::white())
173       Вызывает vis.tree_out_edge(e, g)
174       Вызывает put(color, v, Color::gray())
175       Вызывает vis.discover_vertex(v, g)
176       Вызывает Q.push(v)
178     Иначе
180       Вызывает vis.non_tree_out_edge(e, g)
181       Если (v_color == Color::gray())
182         Вызывает vis.gray_target(e, g)
183       Иначе
184         Вызывает vis.black_target(e, g)
188   Объявляет — typename GTraits::in_edge_iterator in_ei, in_ei_end;
189   Цикл — for (boost::tie(in_ei, in_ei_end) = in_edges(u, g); in_ei != in_ei_end; ++in_ei)
192     Объявляет — Edge e = *in_ei;
193     Вызывает vis.examine_in_edge(e, g)
194     Объявляет — Vertex v = source(e, g);
195     Объявляет — ColorValue v_color = get(color, v);
196     Если (v_color == Color::white())
198       Вызывает vis.tree_in_edge(e, g)
199       Вызывает put(color, v, Color::gray())
200       Вызывает vis.discover_vertex(v, g)
201       Вызывает Q.push(v)
203     Иначе
205       Вызывает vis.non_tree_in_edge(e, g)
206       Если (v_color == Color::gray())
207         Вызывает vis.gray_source(e, g)
208       Иначе
209         Вызывает vis.black_source(e, g)
213   Вызывает put(color, u, Color::black())
214   Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1663437"></a>

## boost::detail::neighbor_bfs_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 220 · function

```
void boost::detail::neighbor_bfs_helper(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,ColorMap color,BFSVisitor vis,const bgl_named_params<P,T,R> & params)
```

AST · строки 220–244

```
225 Операция — typedef graph_traits< VertexListGraph > Traits;
227 Операция — typedef typename Traits::vertex_descriptor Vertex;
228 Операция — typedef boost::queue< Vertex > queue_t;
229 Объявляет — queue_t Q;
231 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
232 Операция — typedef color_traits< ColorValue > Color;
233 Объявляет — typename boost::graph_traits< VertexListGraph >::vertex_iterator i, i_end;
235 Цикл — for (boost::tie(i, i_end) = vertices(g); i != i_end; ++i)
237   Вызывает put(color, *i, Color::white())
238   Вызывает vis.initialize_vertex(*i, g)
240 Вызывает neighbor_bfs_impl(g, s, choose_param(get_param(params, buffer_param_t()), boost::ref(Q)) .get(), vis, color)
```

<a id="sym-1663438"></a>

## boost::detail::neighbor_bfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 254 · function

```
void boost::detail::neighbor_bfs_dispatch::apply(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params,ColorMap color)
```

AST · строки 254–262

```
258 Вызывает neighbor_bfs_helper(g, s, color, choose_param(get_param(params, graph_visitor), make_neighbor_bfs_visitor(null_visitor())), params)
```

<a id="sym-1663439"></a>

## boost::detail::neighbor_bfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 268 · function

```
void boost::detail::neighbor_bfs_dispatch::apply(VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 268–283

```
272 Объявляет — std::vector< default_color_type > color_vec(num_vertices(g));
273 Объявляет — null_visitor null_vis;
275 Вызывает neighbor_bfs_helper(g, s, make_iterator_property_map(color_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), color_vec[0]), choose_param(get_param(params, graph_visitor), make_neighbor_bfs_visitor(null_vis)), params)
```

<a id="sym-1663440"></a>

## boost::neighbor_breadth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 290 · function

```
void boost::neighbor_breadth_first_search(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params)
```

AST · строки 290–303

```
298 Объявляет — VertexListGraph& ng = const_cast< VertexListGraph& >(g);
299 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params< P, T, R > >::type C;
301 Вызывает detail::neighbor_bfs_dispatch< C >::apply( ng, s, params, get_param(params, vertex_color))
```

<a id="sym-1663441"></a>

## boost::neighbor_breadth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/neighbor_bfs.hpp, строка 308 · function

```
void boost::neighbor_breadth_first_visit(IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params)
```

AST · строки 308–322

```
312 Операция — typedef graph_traits< IncidenceGraph > Traits;
314 Операция — typedef boost::queue< typename Traits::vertex_descriptor > queue_t;
315 Объявляет — queue_t Q;
317 Вызывает detail::neighbor_bfs_impl(g, s, choose_param(get_param(params, buffer_param_t()), boost::ref(Q)).get(), choose_param(get_param(params, graph_visitor), make_neighbor_bfs_visitor(null_visitor())), choose_pmap(get_param(params, vertex_color), g, vertex_color))
```

<a id="sym-1663442"></a>

## boost::numeric_values::zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/numeric_values.hpp, строка 39 · function

```
T boost::numeric_values::zero()
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает T()
```

<a id="sym-1663443"></a>

## boost::numeric_values::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/numeric_values.hpp, строка 41 · function

```
T boost::numeric_values::infinity()
```

AST · строки 41–41

```
41 Возвращает (std::numeric_limits< T >::max)()
```

<a id="sym-1663444"></a>

## boost::color_traits::white

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 37 · function

```
one_bit_color_type boost::color_traits::white()
```

AST · строки 37–37

```
37 Возвращает one_bit_white
```

<a id="sym-1663445"></a>

## boost::color_traits::gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 38 · function

```
one_bit_color_type boost::color_traits::gray()
```

AST · строки 38–38

```
38 Возвращает one_bit_not_white
```

<a id="sym-1663446"></a>

## boost::color_traits::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 39 · function

```
one_bit_color_type boost::color_traits::black()
```

AST · строки 39–39

```
39 Возвращает one_bit_not_white
```

<a id="sym-1663447"></a>

## boost::one_bit_color_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 44 · prototype

```
boost::one_bit_color_map::BOOST_STATIC_CONSTANT(int,bits_per_char=std::numeric_limits<unsigned char>::digits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663448"></a>

## boost::one_bit_color_map::one_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 55 · function

```
boost::one_bit_color_map::one_bit_color_map(std::size_t n,const IndexMap & index=IndexMap ())
```

AST · строки 55–61

```
57 Инициализирует — : n(n) , index(index) , data(new unsigned char[(n + bits_per_char - 1) / bits_per_char]())
60 Пустое тело функции.
```

<a id="sym-1663449"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 65 · function

```
one_bit_color_type boost::get(const one_bit_color_map<IndexMap> & pm,typename property_traits<IndexMap>::key_type key)
```

AST с фрагментами · строки 65–74

```
68 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT( int, bits_per_char = one_bit_color_map< IndexMap >::bits_per_char)
69 Операция — ;
70 Объявляет — typename property_traits< IndexMap >::value_type i = get(pm.index, key);
71 Вызывает BOOST_ASSERT((std::size_t)i < pm.n)
72 Возвращает one_bit_color_type( (pm.data.get()[i / bits_per_char] >> (i % bits_per_char)) & 1)
```

<a id="sym-1663450"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 77 · function

```
void boost::put(const one_bit_color_map<IndexMap> & pm,typename property_traits<IndexMap>::key_type key,one_bit_color_type value)
```

AST с фрагментами · строки 77–91

```
81 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT( int, bits_per_char = one_bit_color_map< IndexMap >::bits_per_char)
82 Операция — ;
83 Объявляет — typename property_traits< IndexMap >::value_type i = get(pm.index, key);
84 Вызывает BOOST_ASSERT((std::size_t)i < pm.n)
85 Вызывает BOOST_ASSERT(value >= 0 && value < 2)
86 Объявляет — std::size_t byte_num = i / bits_per_char;
87 Объявляет — std::size_t bit_position = (i % bits_per_char);
88 Записывает в pm.data.get()[byte_num] значение (unsigned char)((pm.data.get()[byte_num] & ~(1 << bit_position)) | (value << bit_position))
```

<a id="sym-1663451"></a>

## boost::make_one_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/one_bit_color_map.hpp, строка 94 · function

```
one_bit_color_map<IndexMap> boost::make_one_bit_color_map(std::size_t n,const IndexMap & index_map)
```

AST · строки 94–98

```
97 Возвращает one_bit_color_map< IndexMap >(n, index_map)
```

<a id="sym-1663452"></a>

## boost::graph::n_iterations::n_iterations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 29 · function

```
boost::graph::n_iterations::n_iterations(std::size_t n)
```

AST · строки 29–29

```
29 Инициализирует — : n(n)
29 Пустое тело функции.
```

<a id="sym-1663453"></a>

## boost::graph::n_iterations::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 32 · function

```
bool boost::graph::n_iterations::operator ()(const RankMap &,const Graph &)
```

AST · строки 32–35

```
34 Возвращает n-- == 0
```

<a id="sym-1663454"></a>

## boost::graph::detail::page_rank_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 44 · function

```
void boost::graph::detail::page_rank_step(const Graph & g,RankMap from_rank,RankMap2 to_rank,typename property_traits<RankMap>::value_type damping,incidence_graph_tag)
```

AST с фрагментами · строки 44–61

```
48 Операция — typedef typename property_traits< RankMap >::value_type rank_type;
51 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
52 Вызывает put(to_rank, v, rank_type(1 - damping))
54 Вложенное определение — BGL_FORALL_VERTICES_T(u, g, Graph)
```

<a id="sym-1663455"></a>

## boost::graph::detail::page_rank_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 64 · function

```
void boost::graph::detail::page_rank_step(const Graph & g,RankMap from_rank,RankMap2 to_rank,typename property_traits<RankMap>::value_type damping,bidirectional_graph_tag)
```

AST с фрагментами · строки 64–78

```
68 Операция — typedef typename property_traits< RankMap >::value_type damping_type;
70 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1663456"></a>

## boost::graph::page_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 83 · function

```
void boost::graph::page_rank(const Graph & g,RankMap rank_map,Done done,typename property_traits<RankMap>::value_type damping,typename graph_traits<Graph>::vertices_size_type n,RankMap2 rank_map2 BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST с фрагментами · строки 83–118

```
89 Операция — typedef typename property_traits< RankMap >::value_type rank_type;
91 Объявляет — rank_type initial_rank = rank_type(rank_type(1) / n);
92 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
92 Вызывает put(rank_map, v, initial_rank)
94 Объявляет — bool to_map_2 = true;
95 Цикл с условием — while ((to_map_2 && !done(rank_map, g)) || (!to_map_2 && !done(rank_map2, g)))
98   Операция — typedef typename graph_traits< Graph >::traversal_category category;
100   Если (to_map_2)
102     Вызывает detail::page_rank_step( g, rank_map, rank_map2, damping, category())
105   Иначе
107     Вызывает detail::page_rank_step( g, rank_map2, rank_map, damping, category())
110   Записывает в to_map_2 значение !to_map_2
113 Если (!to_map_2)
115   Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
116   Вызывает put(rank_map, v, get(rank_map2, v))
```

<a id="sym-1663457"></a>

## boost::graph::page_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 121 · function

```
void boost::graph::page_rank(const Graph & g,RankMap rank_map,Done done,typename property_traits<RankMap>::value_type damping,typename graph_traits<Graph>::vertices_size_type n)
```

AST · строки 121–130

```
125 Операция — typedef typename property_traits< RankMap >::value_type rank_type;
127 Объявляет — std::vector< rank_type > ranks2(num_vertices(g));
128 Вызывает page_rank(g, rank_map, done, damping, n, make_iterator_property_map(ranks2.begin(), get(vertex_index, g)))
```

<a id="sym-1663458"></a>

## boost::graph::page_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 133 · function

```
void boost::graph::page_rank(const Graph & g,RankMap rank_map,Done done,typename property_traits<RankMap>::value_type damping=0.85)
```

AST · строки 133–137

```
136 Вызывает page_rank(g, rank_map, done, damping, num_vertices(g))
```

<a id="sym-1663459"></a>

## boost::graph::page_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 140 · function

```
void boost::graph::page_rank(const Graph & g,RankMap rank_map)
```

AST · строки 140–143

```
142 Вызывает page_rank(g, rank_map, n_iterations(20))
```

<a id="sym-1663460"></a>

## boost::graph::remove_dangling_links

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/page_rank.hpp, строка 150 · function

```
void boost::graph::remove_dangling_links(MutableGraph & g BOOST_GRAPH_ENABLE_IF_MODELS_PARM (MutableGraph,vertex_list_graph_tag))
```

Границы Ctags · строки 150–172

```
154 Объявляет — typename graph_traits< MutableGraph >::vertices_size_type old_n;
155 Тело цикла — do
157   Записывает в old_n значение num_vertices(g)
159   Объявляет — typename graph_traits< MutableGraph >::vertex_iterator vi, vi_end;
160   Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; /* in loop */)
163     Объявляет — typename graph_traits< MutableGraph >::vertex_descriptor v = *vi++;
165     Если (out_degree(v, g) == 0)
167       Вызывает clear_vertex(v, g)
168       Вызывает remove_vertex(v, g)
155 Условие продолжения — (num_vertices(g) < old_n)
```

<a id="sym-1663461"></a>

## boost::parallel::is_commutative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 24 · prototype

```
boost::parallel::is_commutative::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663462"></a>

## boost::parallel::minimum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 33 · function

```
const T & boost::parallel::minimum::operator ()(const T & x,const T & y) const
```

Границы Ctags · строки 33–33

```
33 Возвращает x < y? x : y
```

<a id="sym-1663463"></a>

## boost::parallel::maximum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 42 · function

```
const T & boost::parallel::maximum::operator ()(const T & x,const T & y) const
```

Границы Ctags · строки 42–42

```
42 Возвращает x < y? y : x
```

<a id="sym-1663464"></a>

## boost::parallel::sum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 51 · function

```
const T boost::parallel::sum::operator ()(const T & x,const T & y) const
```

AST · строки 51–51

```
51 Возвращает x + y
```

<a id="sym-1663465"></a>

## boost::parallel::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 57 · prototype

```
OutputIterator boost::parallel::reduce(ProcessGroup pg,typename ProcessGroup::process_id_type root,InputIterator first,InputIterator last,OutputIterator out,BinaryOperation bin_op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1663466"></a>

## boost::parallel::all_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 63 · function

```
T boost::parallel::all_reduce(ProcessGroup pg,const T & value,BinaryOperation bin_op)
```

AST · строки 63–70

```
65 Объявляет — T result;
66 Вызывает all_reduce(pg, const_cast<T*>(&value), const_cast<T*>(&value+1), &result, bin_op)
69 Возвращает result
```

<a id="sym-1663467"></a>

## boost::parallel::scan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 74 · function

```
T boost::parallel::scan(ProcessGroup pg,const T & value,BinaryOperation bin_op)
```

AST · строки 74–81

```
76 Объявляет — T result;
77 Вызывает scan(pg, const_cast<T*>(&value), const_cast<T*>(&value+1), &result, bin_op)
80 Возвращает result
```

<a id="sym-1663468"></a>

## boost::parallel::all_gather

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/algorithm.hpp, строка 86 · prototype

```
void boost::parallel::all_gather(ProcessGroup pg,InputIterator first,InputIterator last,std::vector<T> & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1663469"></a>

## boost::graph::parallel::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/container_traits.hpp, строка 30 · function

```
process_group_type<T>::type boost::graph::parallel::process_group(const T & x)
```

Возвращает результат x.process_group без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–31

```
31 Возвращает x.process_group()
```

<a id="sym-1663470"></a>

## boost::graph::parallel::process_group_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/container_traits.hpp, строка 37 · function

```
process_group_type<Container>::type boost::graph::parallel::process_group_adl(const Container & container)
```

Возвращает результат process_group с аргументами container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает process_group(container)
```

<a id="sym-1663471"></a>

## boost::parallel::inplace_all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/inplace_all_to_all.hpp, строка 28 · function

```
void boost::parallel::inplace_all_to_all(ProcessGroup pg,const std::vector<std::vector<T>> & outgoing,std::vector<std::vector<T>> & incoming)
```

AST · строки 28–66

```
32 Операция — typedef typename std::vector<T>::size_type size_type;
34 Операция — typedef typename ProcessGroup::process_size_type process_size_type;
35 Операция — typedef typename ProcessGroup::process_id_type process_id_type;
37 Объявляет — process_size_type p = num_processes(pg);
40 Вызывает synchronize(pg)
43 Цикл — for (process_id_type dest = 0; dest < p; ++dest)
44   Если (dest != process_id(pg))
45     Вызывает send(pg, dest, 0, outgoing[dest].size())
46     Если (!outgoing[dest].empty())
47       Вызывает send(pg, dest, 1, &outgoing[dest].front(), outgoing[dest].size())
52 Вызывает synchronize(pg)
55 Цикл — for (process_id_type source = 0; source < p; ++source)
56   Если (source != process_id(pg))
57     Объявляет — size_type size;
58     Вызывает receive(pg, source, 0, size)
59     Вызывает incoming[source].resize(size)
60     Если (size > 0)
61       Вызывает receive(pg, source, 1, &incoming[source].front(), size)
62   Иначе
62     Если (&incoming != &outgoing)
63       Записывает в incoming[source] значение outgoing[source]
```

<a id="sym-1663472"></a>

## boost::parallel::inplace_all_to_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/inplace_all_to_all.hpp, строка 71 · function

```
void boost::parallel::inplace_all_to_all(ProcessGroup pg,std::vector<std::vector<T>> & data)
```

Передаёт управление inplace_all_to_all с аргументами pg, data, data. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает inplace_all_to_all(pg, data, data)
```

<a id="sym-1663473"></a>

## boost::detail::parallel::maybe_store_property::maybe_store_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 33 · function

```
boost::detail::parallel::maybe_store_property::maybe_store_property()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1663474"></a>

## boost::detail::parallel::maybe_store_property::maybe_store_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 34 · function

```
boost::detail::parallel::maybe_store_property::maybe_store_property(const Property & p)
```

AST · строки 34–34

```
34 Инициализирует — : p(p)
34 Пустое тело функции.
```

<a id="sym-1663475"></a>

## boost::detail::parallel::maybe_store_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 36 · function

```
Property & boost::detail::parallel::maybe_store_property::get_property()
```

Границы Ctags · строки 36–36

```
36 Возвращает p
```

<a id="sym-1663476"></a>

## boost::detail::parallel::maybe_store_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 37 · function

```
const Property & boost::detail::parallel::maybe_store_property::get_property() const
```

Границы Ctags · строки 37–37

```
37 Возвращает p
```

<a id="sym-1663477"></a>

## boost::detail::parallel::maybe_store_property::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 45 · function

```
void boost::detail::parallel::maybe_store_property::serialize(Archiver & ar,const unsigned int)
```

AST · строки 45–48

```
47 Объявляет — ar & p;
```

<a id="sym-1663478"></a>

## boost::detail::parallel::maybe_store_property::maybe_store_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 54 · function

```
boost::detail::parallel::maybe_store_property::maybe_store_property()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1663479"></a>

## boost::detail::parallel::maybe_store_property::maybe_store_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 55 · function

```
boost::detail::parallel::maybe_store_property::maybe_store_property(no_property)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1663480"></a>

## boost::detail::parallel::maybe_store_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 57 · function

```
no_property boost::detail::parallel::maybe_store_property::get_property() const
```

Возвращает результат no_property без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает no_property()
```

<a id="sym-1663481"></a>

## boost::detail::parallel::maybe_store_property::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 63 · function

```
void boost::detail::parallel::maybe_store_property::serialize(Archiver &,const unsigned int)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1663482"></a>

## boost::detail::parallel::pair_with_property::pair_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 78 · function

```
boost::detail::parallel::pair_with_property::pair_with_property()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1663483"></a>

## boost::detail::parallel::pair_with_property::pair_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 80 · function

```
boost::detail::parallel::pair_with_property::pair_with_property(const T & t,const U & u,const Property & property)
```

AST · строки 80–81

```
81 Инициализирует — : pair_base(t, u), property_base(property)
81 Пустое тело функции.
```

<a id="sym-1663484"></a>

## boost::detail::parallel::pair_with_property::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 87 · function

```
void boost::detail::parallel::pair_with_property::serialize(Archiver & ar,const unsigned int)
```

AST · строки 87–91

```
89 Операция — ar & boost::serialization::base_object<pair_base>(*this) & boost::serialization::base_object<property_base>(*this)
```

<a id="sym-1663485"></a>

## boost::detail::parallel::make_pair_with_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/detail/property_holders.hpp, строка 96 · function

```
pair_with_property<T,U,Property> boost::detail::parallel::make_pair_with_property(const T & t,const U & u,const Property & property)
```

AST · строки 96–99

```
98 Возвращает pair_with_property<T, U, Property>(t, u, property)
```

<a id="sym-1663486"></a>

## boost::parallel::variant_distribution::basic_distribution::~basic_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 41 · function

```
boost::parallel::variant_distribution::basic_distribution::~basic_distribution()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1663487"></a>

## boost::parallel::variant_distribution::basic_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 42 · prototype

```
size_type boost::parallel::variant_distribution::basic_distribution::block_size(process_id_type,size_type) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663488"></a>

## boost::parallel::variant_distribution::basic_distribution::in_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 43 · prototype

```
process_id_type boost::parallel::variant_distribution::basic_distribution::in_process(size_type) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663489"></a>

## boost::parallel::variant_distribution::basic_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 44 · prototype

```
size_type boost::parallel::variant_distribution::basic_distribution::local(size_type) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663490"></a>

## boost::parallel::variant_distribution::basic_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 45 · prototype

```
size_type boost::parallel::variant_distribution::basic_distribution::global(size_type) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663491"></a>

## boost::parallel::variant_distribution::basic_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 46 · prototype

```
size_type boost::parallel::variant_distribution::basic_distribution::global(process_id_type,size_type) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663492"></a>

## boost::parallel::variant_distribution::basic_distribution::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 47 · prototype

```
void * boost::parallel::variant_distribution::basic_distribution::address()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663493"></a>

## boost::parallel::variant_distribution::basic_distribution::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 48 · prototype

```
const void * boost::parallel::variant_distribution::basic_distribution::address() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663494"></a>

## boost::parallel::variant_distribution::basic_distribution::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 49 · prototype

```
const std::type_info & boost::parallel::variant_distribution::basic_distribution::type() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1663495"></a>

## boost::parallel::variant_distribution::poly_distribution::poly_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 55 · function

```
boost::parallel::variant_distribution::poly_distribution::poly_distribution(const Distribution & distribution)
```

AST · строки 55–56

```
56 Инициализирует — : distribution_(distribution)
56 Пустое тело функции.
```

<a id="sym-1663496"></a>

## boost::parallel::variant_distribution::poly_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 58 · function

```
size_type boost::parallel::variant_distribution::poly_distribution::block_size(process_id_type id,size_type n) const
```

Возвращает результат distribution_.block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–59

```
59 Возвращает distribution_.block_size(id, n)
```

<a id="sym-1663497"></a>

## boost::parallel::variant_distribution::poly_distribution::in_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 61 · function

```
process_id_type boost::parallel::variant_distribution::poly_distribution::in_process(size_type i) const
```

Возвращает результат distribution_ с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–62

```
62 Возвращает distribution_(i)
```

<a id="sym-1663498"></a>

## boost::parallel::variant_distribution::poly_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 64 · function

```
size_type boost::parallel::variant_distribution::poly_distribution::local(size_type i) const
```

Возвращает результат distribution_.local с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–65

```
65 Возвращает distribution_.local(i)
```

<a id="sym-1663499"></a>

## boost::parallel::variant_distribution::poly_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 67 · function

```
size_type boost::parallel::variant_distribution::poly_distribution::global(size_type n) const
```

Возвращает результат distribution_.global с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает distribution_.global(n)
```

<a id="sym-1663500"></a>

## boost::parallel::variant_distribution::poly_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 70 · function

```
size_type boost::parallel::variant_distribution::poly_distribution::global(process_id_type id,size_type n) const
```

Возвращает результат distribution_.global с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–71

```
71 Возвращает distribution_.global(id, n)
```

<a id="sym-1663501"></a>

## boost::parallel::variant_distribution::poly_distribution::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 73 · function

```
void * boost::parallel::variant_distribution::poly_distribution::address()
```

Применяет унарный оператор & к distribution_ и возвращает результат.

AST · строки 73–73

```
73 Возвращает &distribution_
```

<a id="sym-1663502"></a>

## boost::parallel::variant_distribution::poly_distribution::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 74 · function

```
const void * boost::parallel::variant_distribution::poly_distribution::address() const
```

Применяет унарный оператор & к distribution_ и возвращает результат.

AST · строки 74–74

```
74 Возвращает &distribution_
```

<a id="sym-1663503"></a>

## boost::parallel::variant_distribution::poly_distribution::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 75 · function

```
const std::type_info & boost::parallel::variant_distribution::poly_distribution::type() const
```

Возвращает результат typeid с аргументами Distribution. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает typeid(Distribution)
```

<a id="sym-1663504"></a>

## boost::parallel::variant_distribution::variant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 82 · function

```
boost::parallel::variant_distribution::variant_distribution()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1663505"></a>

## boost::parallel::variant_distribution::variant_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 85 · function

```
boost::parallel::variant_distribution::variant_distribution(const Distribution & distribution)
```

AST · строки 85–86

```
86 Инициализирует — : distribution_(new poly_distribution<Distribution>(distribution))
86 Пустое тело функции.
```

<a id="sym-1663506"></a>

## boost::parallel::variant_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 88 · function

```
size_type boost::parallel::variant_distribution::block_size(process_id_type id,size_type n) const
```

Возвращает результат distribution_->block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–89

```
89 Возвращает distribution_->block_size(id, n)
```

<a id="sym-1663507"></a>

## boost::parallel::variant_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 91 · function

```
process_id_type boost::parallel::variant_distribution::operator ()(size_type i) const
```

Возвращает результат distribution_->in_process с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–92

```
92 Возвращает distribution_->in_process(i)
```

<a id="sym-1663508"></a>

## boost::parallel::variant_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 94 · function

```
size_type boost::parallel::variant_distribution::local(size_type i) const
```

Возвращает результат distribution_->local с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–95

```
95 Возвращает distribution_->local(i)
```

<a id="sym-1663509"></a>

## boost::parallel::variant_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 97 · function

```
size_type boost::parallel::variant_distribution::global(size_type n) const
```

Возвращает результат distribution_->global с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–98

```
98 Возвращает distribution_->global(n)
```

<a id="sym-1663510"></a>

## boost::parallel::variant_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 100 · function

```
size_type boost::parallel::variant_distribution::global(process_id_type id,size_type n) const
```

Возвращает результат distribution_->global с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–101

```
101 Возвращает distribution_->global(id, n)
```

<a id="sym-1663511"></a>

## boost::parallel::variant_distribution::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 103 · function

```
boost::parallel::variant_distribution::operator bool() const
```

Границы Ctags · строки 103–103

```
103 Возвращает distribution_
```

<a id="sym-1663512"></a>

## boost::parallel::variant_distribution::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 105 · function

```
void boost::parallel::variant_distribution::clear()
```

Передаёт управление distribution_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает distribution_.reset()
```

<a id="sym-1663513"></a>

## boost::parallel::variant_distribution::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 108 · function

```
T * boost::parallel::variant_distribution::as()
```

AST · строки 108–114

```
110 Если (distribution_->type() == typeid(T))
111   Возвращает static_cast<T*>(distribution_->address())
112 Иначе
113   Возвращает 0
```

<a id="sym-1663514"></a>

## boost::parallel::variant_distribution::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 117 · function

```
const T * boost::parallel::variant_distribution::as() const
```

AST · строки 117–123

```
119 Если (distribution_->type() == typeid(T))
120   Возвращает static_cast<T*>(distribution_->address())
121 Иначе
122   Возвращает 0
```

<a id="sym-1663515"></a>

## boost::parallel::block::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 132 · function

```
boost::parallel::block::block(const LinearProcessGroup & pg,std::size_t n)
```

AST · строки 132–133

```
133 Инициализирует — : id(process_id(pg)), p(num_processes(pg)), n(n)
133 Пустое тело функции.
```

<a id="sym-1663516"></a>

## boost::parallel::block::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 137 · function

```
SizeType boost::parallel::block::block_size(SizeType n) const
```

AST · строки 137–138

```
138 Возвращает (n / p) + ((std::size_t)(n % p) > id? 1 : 0)
```

<a id="sym-1663517"></a>

## boost::parallel::block::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 142 · function

```
SizeType boost::parallel::block::block_size(ProcessID id,SizeType n) const
```

AST · строки 142–143

```
143 Возвращает (n / p) + ((ProcessID)(n % p) > id? 1 : 0)
```

<a id="sym-1663518"></a>

## boost::parallel::block::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 147 · function

```
SizeType boost::parallel::block::operator ()(SizeType i) const
```

AST · строки 147–154

```
149 Объявляет — SizeType cutoff_processor = n % p;
150 Объявляет — SizeType cutoff = cutoff_processor * (n / p + 1);
152 Если (i < cutoff)
152   Возвращает i / (n / p + 1)
153 Иначе
153   Возвращает cutoff_processor + (i - cutoff) / (n / p)
```

<a id="sym-1663519"></a>

## boost::parallel::block::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 158 · function

```
std::size_t boost::parallel::block::start(ID id) const
```

AST · строки 158–164

```
160 Объявляет — std::size_t estimate = id * (n / p + 1);
161 Объявляет — ID cutoff_processor = n % p;
162 Если (id < cutoff_processor)
162   Возвращает estimate
163 Иначе
163   Возвращает estimate - (id - cutoff_processor)
```

<a id="sym-1663520"></a>

## boost::parallel::block::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 168 · function

```
SizeType boost::parallel::block::local(SizeType i) const
```

AST · строки 168–172

```
170 Объявляет — SizeType owner = (*this)(i);
171 Возвращает i - start(owner)
```

<a id="sym-1663521"></a>

## boost::parallel::block::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 176 · function

```
SizeType boost::parallel::block::global(SizeType i) const
```

Возвращает результат global с аргументами id, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–177

```
177 Возвращает global(id, i)
```

<a id="sym-1663522"></a>

## boost::parallel::block::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 181 · function

```
SizeType boost::parallel::block::global(ProcessID id,SizeType i) const
```

AST · строки 181–182

```
182 Возвращает i + start(id)
```

<a id="sym-1663523"></a>

## boost::parallel::uneven_block::uneven_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 196 · function

```
boost::parallel::uneven_block::uneven_block(const LinearProcessGroup & pg,const std::vector<std::size_t> & local_sizes)
```

AST · строки 196–204

```
197 Инициализирует — : id(process_id(pg)), p(num_processes(pg)), local_sizes(local_sizes)
199 Вызывает BOOST_ASSERT(local_sizes.size() == p)
200 Вызывает local_starts.resize(p + 1)
201 Записывает в local_starts[0] значение 0
202 Вызывает std::partial_sum(local_sizes.begin(), local_sizes.end(), &local_starts[1])
203 Записывает в n значение local_starts[p]
```

<a id="sym-1663524"></a>

## boost::parallel::uneven_block::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 212 · function

```
SizeType boost::parallel::uneven_block::block_size(SizeType) const
```

Возвращает результат индексирования local_sizes значением id. Проверка допустимости индекса внутри оператора [] зависит от типа local_sizes.

AST · строки 212–213

```
213 Возвращает local_sizes[id]
```

<a id="sym-1663525"></a>

## boost::parallel::uneven_block::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 217 · function

```
SizeType boost::parallel::uneven_block::block_size(ProcessID id,SizeType) const
```

Возвращает результат индексирования local_sizes значением id. Проверка допустимости индекса внутри оператора [] зависит от типа local_sizes.

AST · строки 217–218

```
218 Возвращает local_sizes[id]
```

<a id="sym-1663526"></a>

## boost::parallel::uneven_block::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 222 · function

```
SizeType boost::parallel::uneven_block::operator ()(SizeType i) const
```

AST · строки 222–227

```
224 Вызывает BOOST_ASSERT (i >= (SizeType) 0 && i < (SizeType) n)
225 Объявляет — size_vector::const_iterator lb = std::lower_bound(local_starts.begin(), local_starts.end(), (std::size_t) i);
226 Возвращает ((SizeType)(*lb) == i ? lb : --lb) - local_starts.begin()
```

<a id="sym-1663527"></a>

## boost::parallel::uneven_block::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 231 · function

```
std::size_t boost::parallel::uneven_block::start(ID id) const
```

Возвращает результат индексирования local_starts значением id. Проверка допустимости индекса внутри оператора [] зависит от типа local_starts.

AST · строки 231–234

```
233 Возвращает local_starts[id]
```

<a id="sym-1663528"></a>

## boost::parallel::uneven_block::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 238 · function

```
SizeType boost::parallel::uneven_block::local(SizeType i) const
```

AST · строки 238–242

```
240 Объявляет — SizeType owner = (*this)(i);
241 Возвращает i - start(owner)
```

<a id="sym-1663529"></a>

## boost::parallel::uneven_block::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 246 · function

```
SizeType boost::parallel::uneven_block::global(SizeType i) const
```

Возвращает результат global с аргументами id, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–247

```
247 Возвращает global(id, i)
```

<a id="sym-1663530"></a>

## boost::parallel::uneven_block::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 251 · function

```
SizeType boost::parallel::uneven_block::global(ProcessID id,SizeType i) const
```

AST · строки 251–252

```
252 Возвращает i + start(id)
```

<a id="sym-1663531"></a>

## boost::parallel::oned_block_cyclic::oned_block_cyclic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 266 · function

```
boost::parallel::oned_block_cyclic::oned_block_cyclic(const LinearProcessGroup & pg,std::size_t size)
```

AST · строки 266–267

```
267 Инициализирует — : id(process_id(pg)), p(num_processes(pg)), size(size)
267 Пустое тело функции.
```

<a id="sym-1663532"></a>

## boost::parallel::oned_block_cyclic::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 270 · function

```
SizeType boost::parallel::oned_block_cyclic::block_size(SizeType n) const
```

Возвращает результат block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает block_size(id, n)
```

<a id="sym-1663533"></a>

## boost::parallel::oned_block_cyclic::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 276 · function

```
SizeType boost::parallel::oned_block_cyclic::block_size(ProcessID id,SizeType n) const
```

AST · строки 276–286

```
278 Объявляет — SizeType all_blocks = n / size;
279 Объявляет — SizeType extra_elements = n % size;
280 Объявляет — SizeType everyone_gets = all_blocks / p;
281 Объявляет — SizeType extra_blocks = all_blocks % p;
282 Объявляет — SizeType my_blocks = everyone_gets + (p < extra_blocks? 1 : 0);
283 Объявляет — SizeType my_elements = my_blocks * size + (p == extra_blocks? extra_elements : 0);
285 Возвращает my_elements
```

<a id="sym-1663534"></a>

## boost::parallel::oned_block_cyclic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 289 · function

```
SizeType boost::parallel::oned_block_cyclic::operator ()(SizeType i) const
```

AST · строки 289–292

```
291 Возвращает (i / size) % p
```

<a id="sym-1663535"></a>

## boost::parallel::oned_block_cyclic::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 295 · function

```
SizeType boost::parallel::oned_block_cyclic::local(SizeType i) const
```

AST · строки 295–298

```
297 Возвращает ((i / size) / p) * size + i % size
```

<a id="sym-1663536"></a>

## boost::parallel::oned_block_cyclic::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 301 · function

```
SizeType boost::parallel::oned_block_cyclic::global(SizeType i) const
```

Возвращает результат global с аргументами id, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–302

```
302 Возвращает global(id, i)
```

<a id="sym-1663537"></a>

## boost::parallel::oned_block_cyclic::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 305 · function

```
SizeType boost::parallel::oned_block_cyclic::global(ProcessID id,SizeType i) const
```

AST · строки 305–308

```
307 Возвращает ((i / size) * p + id) * size + i % size
```

<a id="sym-1663538"></a>

## boost::parallel::twod_block_cyclic::twod_block_cyclic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 319 · function

```
boost::parallel::twod_block_cyclic::twod_block_cyclic(const LinearProcessGroup & pg,std::size_t block_rows,std::size_t block_columns,std::size_t data_columns_per_row)
```

AST · строки 319–325

```
322 Инициализирует — : id(process_id(pg)), p(num_processes(pg)), block_rows(block_rows), block_columns(block_columns), data_columns_per_row(data_columns_per_row)
325 Пустое тело функции.
```

<a id="sym-1663539"></a>

## boost::parallel::twod_block_cyclic::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 328 · function

```
SizeType boost::parallel::twod_block_cyclic::block_size(SizeType n) const
```

Возвращает результат block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает block_size(id, n)
```

<a id="sym-1663540"></a>

## boost::parallel::twod_block_cyclic::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 334 · function

```
SizeType boost::parallel::twod_block_cyclic::block_size(ProcessID id,SizeType n) const
```

AST · строки 334–346

```
337 Объявляет — int result = -1;
338 Цикл с условием — while (n > 0)
339   Операция — --n
340   Если ((*this)(n) == id && (int)local(n) > result)
340     Записывает в result значение local(n)
342 Операция — ++result
345 Возвращает result
```

<a id="sym-1663541"></a>

## boost::parallel::twod_block_cyclic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 349 · function

```
SizeType boost::parallel::twod_block_cyclic::operator ()(SizeType i) const
```

AST · строки 349–354

```
351 Объявляет — SizeType result = get_block_num(i) % p;
353 Возвращает result
```

<a id="sym-1663542"></a>

## boost::parallel::twod_block_cyclic::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 357 · function

```
SizeType boost::parallel::twod_block_cyclic::local(SizeType i) const
```

AST · строки 357–374

```
360 Объявляет — std::size_t block_num = get_block_num(i);
363 Объявляет — std::size_t local_block_num = block_num / p;
364 Объявляет — std::size_t block_start = local_block_num * block_rows * block_columns;
367 Объявляет — std::size_t data_row = i / data_columns_per_row;
368 Объявляет — std::size_t data_col = i % data_columns_per_row;
369 Объявляет — std::size_t block_offset = (data_row % block_rows) * block_columns + (data_col % block_columns);
373 Возвращает block_start + block_offset
```

<a id="sym-1663543"></a>

## boost::parallel::twod_block_cyclic::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 377 · function

```
SizeType boost::parallel::twod_block_cyclic::global(SizeType i) const
```

AST · строки 377–409

```
380 Объявляет — SizeType local_block_num = i / (block_rows * block_columns);
381 Объявляет — SizeType block_offset = i % (block_rows * block_columns);
382 Объявляет — SizeType block_num = local_block_num * p + id;
385 Объявляет — SizeType block_start = block_num * block_rows * block_columns;
387 Операция — std::cerr << "Block " << block_num << " starts at index " << block_start << std::endl
391 Объявляет — SizeType block_row = block_num / (data_columns_per_row / block_columns);
392 Объявляет — SizeType block_col = block_num % (data_columns_per_row / block_columns);
394 Объявляет — SizeType row_in_block = block_offset / block_columns;
395 Объявляет — SizeType col_in_block = block_offset % block_columns;
397 Операция — std::cerr << "Local index " << i << " is in block at row " << block_row << ", column " << block_col << ", in-block row " << row_in_block << ", in-block col " << col_in_block << std::endl
401 Объявляет — SizeType result = block_row * block_rows + block_col * block_columns + row_in_block * block_rows + col_in_block;
405 Операция — std::cerr << "global(" << i << "@" << id << ") = " << result << " =? " << local(result) << std::endl
407 Вызывает BOOST_ASSERT(i == local(result))
408 Возвращает result
```

<a id="sym-1663544"></a>

## boost::parallel::twod_block_cyclic::get_block_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 413 · function

```
std::size_t boost::parallel::twod_block_cyclic::get_block_num(SizeType i) const
```

AST · строки 413–422

```
415 Объявляет — std::size_t data_row = i / data_columns_per_row;
416 Объявляет — std::size_t data_col = i % data_columns_per_row;
417 Объявляет — std::size_t block_row = data_row / block_rows;
418 Объявляет — std::size_t block_col = data_col / block_columns;
419 Объявляет — std::size_t blocks_in_row = data_columns_per_row / block_columns;
420 Объявляет — std::size_t block_num = block_col * blocks_in_row + block_row;
421 Возвращает block_num
```

<a id="sym-1663545"></a>

## boost::parallel::twod_random::random_int::random_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 436 · function

```
boost::parallel::twod_random::random_int::random_int(RandomNumberGen & gen)
```

AST · строки 436–436

```
436 Инициализирует — : gen(gen)
436 Пустое тело функции.
```

<a id="sym-1663546"></a>

## boost::parallel::twod_random::random_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 439 · function

```
T boost::parallel::twod_random::random_int::operator ()(T n) const
```

AST · строки 439–443

```
441 Объявляет — uniform_int<T> distrib(0, n-1);
442 Возвращает distrib(gen)
```

<a id="sym-1663547"></a>

## boost::parallel::twod_random::twod_random

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 451 · function

```
boost::parallel::twod_random::twod_random(const LinearProcessGroup & pg,std::size_t block_rows,std::size_t block_columns,std::size_t data_columns_per_row,std::size_t n,RandomNumberGen & gen)
```

AST · строки 451–471

```
456 Инициализирует — : id(process_id(pg)), p(num_processes(pg)), block_rows(block_rows), block_columns(block_columns), data_columns_per_row(data_columns_per_row), global_to_local(n / (block_rows * block_columns))
461 Вызывает std::copy(make_counting_iterator(std::size_t(0)), make_counting_iterator(global_to_local.size()), global_to_local.begin())
465 Ветка препроцессора — #if defined(BOOST_NO_CXX98_RANDOM_SHUFFLE)
466   Вызывает std::shuffle(global_to_local.begin(), global_to_local.end(), gen)
467   Ветка препроцессора — #else
468     Объявляет — random_int<RandomNumberGen> rand(gen);
469     Вызывает std::random_shuffle(global_to_local.begin(), global_to_local.end(), rand)
```

<a id="sym-1663548"></a>

## boost::parallel::twod_random::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 474 · function

```
SizeType boost::parallel::twod_random::block_size(SizeType n) const
```

Возвращает результат block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает block_size(id, n)
```

<a id="sym-1663549"></a>

## boost::parallel::twod_random::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 480 · function

```
SizeType boost::parallel::twod_random::block_size(ProcessID id,SizeType n) const
```

AST · строки 480–492

```
483 Объявляет — int result = -1;
484 Цикл с условием — while (n > 0)
485   Операция — --n
486   Если ((*this)(n) == id && (int)local(n) > result)
486     Записывает в result значение local(n)
488 Операция — ++result
491 Возвращает result
```

<a id="sym-1663550"></a>

## boost::parallel::twod_random::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 495 · function

```
SizeType boost::parallel::twod_random::operator ()(SizeType i) const
```

AST · строки 495–500

```
497 Объявляет — SizeType result = get_block_num(i) % p;
499 Возвращает result
```

<a id="sym-1663551"></a>

## boost::parallel::twod_random::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 503 · function

```
SizeType boost::parallel::twod_random::local(SizeType i) const
```

AST · строки 503–520

```
506 Объявляет — std::size_t block_num = get_block_num(i);
509 Объявляет — std::size_t local_block_num = block_num / p;
510 Объявляет — std::size_t block_start = local_block_num * block_rows * block_columns;
513 Объявляет — std::size_t data_row = i / data_columns_per_row;
514 Объявляет — std::size_t data_col = i % data_columns_per_row;
515 Объявляет — std::size_t block_offset = (data_row % block_rows) * block_columns + (data_col % block_columns);
519 Возвращает block_start + block_offset
```

<a id="sym-1663552"></a>

## boost::parallel::twod_random::get_block_num

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 524 · function

```
std::size_t boost::parallel::twod_random::get_block_num(SizeType i) const
```

AST · строки 524–533

```
526 Объявляет — std::size_t data_row = i / data_columns_per_row;
527 Объявляет — std::size_t data_col = i % data_columns_per_row;
528 Объявляет — std::size_t block_row = data_row / block_rows;
529 Объявляет — std::size_t block_col = data_col / block_columns;
530 Объявляет — std::size_t blocks_in_row = data_columns_per_row / block_columns;
531 Объявляет — std::size_t block_num = block_col * blocks_in_row + block_row;
532 Возвращает global_to_local[block_num]
```

<a id="sym-1663553"></a>

## boost::parallel::random_distribution::random_int::random_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 548 · function

```
boost::parallel::random_distribution::random_int::random_int(RandomNumberGen & gen)
```

AST · строки 548–548

```
548 Инициализирует — : gen(gen)
548 Пустое тело функции.
```

<a id="sym-1663554"></a>

## boost::parallel::random_distribution::random_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 551 · function

```
T boost::parallel::random_distribution::random_int::operator ()(T n) const
```

AST · строки 551–555

```
553 Объявляет — uniform_int<T> distrib(0, n-1);
554 Возвращает distrib(gen)
```

<a id="sym-1663555"></a>

## boost::parallel::random_distribution::random_distribution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 563 · function

```
boost::parallel::random_distribution::random_distribution(const LinearProcessGroup & pg,RandomNumberGen & gen,std::size_t n)
```

AST · строки 563–580

```
565 Инициализирует — : base(pg, n), local_to_global(n), global_to_local(n)
567 Вызывает std::copy(make_counting_iterator(std::size_t(0)), make_counting_iterator(n), local_to_global.begin())
571 Ветка препроцессора — #if defined(BOOST_NO_CXX98_RANDOM_SHUFFLE)
572   Вызывает std::shuffle(local_to_global.begin(), local_to_global.end(), gen)
573   Ветка препроцессора — #else
574     Объявляет — random_int<RandomNumberGen> rand(gen);
575     Вызывает std::random_shuffle(local_to_global.begin(), local_to_global.end(), rand)
578 Цикл — for (std::vector<std::size_t>::size_type i = 0; i < n; ++i)
579   Записывает в global_to_local[local_to_global[i]] значение i
```

<a id="sym-1663556"></a>

## boost::parallel::random_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 583 · function

```
SizeType boost::parallel::random_distribution::block_size(SizeType n) const
```

Возвращает результат base.block_size с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–584

```
584 Возвращает base.block_size(n)
```

<a id="sym-1663557"></a>

## boost::parallel::random_distribution::block_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 587 · function

```
SizeType boost::parallel::random_distribution::block_size(ProcessID id,SizeType n) const
```

Возвращает результат base.block_size с аргументами id, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–588

```
588 Возвращает base.block_size(id, n)
```

<a id="sym-1663558"></a>

## boost::parallel::random_distribution::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 591 · function

```
SizeType boost::parallel::random_distribution::operator ()(SizeType i) const
```

Возвращает результат base с аргументами global_to_local[i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает base(global_to_local[i])
```

<a id="sym-1663559"></a>

## boost::parallel::random_distribution::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 597 · function

```
SizeType boost::parallel::random_distribution::local(SizeType i) const
```

Возвращает результат base.local с аргументами global_to_local[i]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает base.local(global_to_local[i])
```

<a id="sym-1663560"></a>

## boost::parallel::random_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 603 · function

```
SizeType boost::parallel::random_distribution::global(ProcessID p,SizeType i) const
```

AST · строки 603–606

```
605 Возвращает local_to_global[base.global(p, i)]
```

<a id="sym-1663561"></a>

## boost::parallel::random_distribution::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/distribution.hpp, строка 609 · function

```
SizeType boost::parallel::random_distribution::global(SizeType i) const
```

AST · строки 609–612

```
611 Возвращает local_to_global[base.global(i)]
```

<a id="sym-1663562"></a>

## boost::property_reduce::apply::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 51 · prototype

```
boost::property_reduce::apply::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663563"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 54 · function

```
Color boost::property_reduce::apply::operator ()(const Key &) const
```

Возвращает результат traits::white без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает traits::white()
```

<a id="sym-1663564"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 57 · function

```
Color boost::property_reduce::apply::operator ()(const Key &,Color local,Color remote) const
```

AST · строки 57–61

```
58 Если (local == traits::white())
58   Возвращает remote
59 Иначе
59   Если (remote == traits::black())
59     Возвращает remote
60   Иначе
60     Возвращает local
```

<a id="sym-1663565"></a>

## boost::property_reduce::apply::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 76 · prototype

```
boost::property_reduce::apply::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663566"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 79 · function

```
T boost::property_reduce::apply::operator ()(const Key &) const
```

AST · строки 79–79

```
79 Возвращает (std::numeric_limits<T>::max)()
```

<a id="sym-1663567"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 82 · function

```
T boost::property_reduce::apply::operator ()(const Key &,T x,T y) const
```

AST · строки 82–82

```
82 Возвращает x < y? x : y
```

<a id="sym-1663568"></a>

## boost::property_reduce::apply::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 93 · prototype

```
boost::property_reduce::apply::BOOST_STATIC_CONSTANT(bool,non_default_resolver=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1663569"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 96 · function

```
T boost::property_reduce::apply::operator ()(Key key) const
```

AST · строки 96–96

```
96 Возвращает key
```

<a id="sym-1663570"></a>

## boost::property_reduce::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 98 · function

```
T boost::property_reduce::apply::operator ()(Key key,T,T y) const
```

AST · строки 98–98

```
98 Возвращает y
```

<a id="sym-1663571"></a>

## boost::set_property_map_role

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/parallel/properties.hpp, строка 103 · function

```
void boost::set_property_map_role(Property p,PropertyMap pm)
```

AST · строки 103–110

```
105 Операция — typedef typename property_traits<PropertyMap>::value_type value_type;
106 Операция — typedef property_reduce<Property> property_red;
107 Операция — typedef typename property_red::template apply<value_type> reduce;
109 Вызывает pm.set_reduce(reduce())
```

<a id="sym-1663572"></a>

## boost::planar_canonical_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_canonical_ordering.hpp, строка 36 · function

```
void boost::planar_canonical_ordering(const Graph & g,PlanarEmbedding embedding,OutputIterator ordering,VertexIndexMap vm)
```

AST · строки 36–194

```
40 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
41 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
42 Операция — typedef typename graph_traits< Graph >::adjacency_iterator adjacency_iterator_t;
44 Операция — typedef typename property_traits< PlanarEmbedding >::value_type embedding_value_t;
46 Операция — typedef typename embedding_value_t::const_iterator embedding_iterator_t;
47 Операция — typedef iterator_property_map< typename std::vector< vertex_t >::iterator, VertexIndexMap > vertex_to_vertex_map_t;
50 Операция — typedef iterator_property_map< typename std::vector< std::size_t >::iterator, VertexIndexMap > vertex_to_size_t_map_t;
54 Объявляет — std::vector< vertex_t > processed_neighbor_vector(num_vertices(g));
55 Объявляет — vertex_to_vertex_map_t processed_neighbor( processed_neighbor_vector.begin(), vm);
58 Объявляет — std::vector< std::size_t > status_vector( num_vertices(g), detail::PCO_UNPROCESSED);
60 Объявляет — vertex_to_size_t_map_t status(status_vector.begin(), vm);
62 Объявляет — std::list< vertex_t > ready_to_be_processed;
64 Объявляет — vertex_t first_vertex = *vertices(g).first;
65 Объявляет — vertex_t second_vertex = first_vertex;
66 Объявляет — adjacency_iterator_t ai, ai_end;
67 Цикл — for (boost::tie(ai, ai_end) = adjacent_vertices(first_vertex, g); ai != ai_end; ++ai)
70   Если (*ai == first_vertex)
71     Переходит к следующей итерации — continue;
72   Записывает в second_vertex значение *ai
73   Выходит из ближайшего цикла или switch — break;
76 Вызывает ready_to_be_processed.push_back(first_vertex)
77 Записывает в status[first_vertex] значение detail::PCO_READY_TO_BE_PROCESSED
78 Вызывает ready_to_be_processed.push_back(second_vertex)
79 Записывает в status[second_vertex] значение detail::PCO_READY_TO_BE_PROCESSED
81 Цикл с условием — while (!ready_to_be_processed.empty())
83   Объявляет — vertex_t u = ready_to_be_processed.front();
84   Вызывает ready_to_be_processed.pop_front()
86   Если (status[u] != detail::PCO_READY_TO_BE_PROCESSED && u != second_vertex)
88     Переходит к следующей итерации — continue;
90   Объявляет — embedding_iterator_t ei, ei_start, ei_end;
91   Объявляет — embedding_iterator_t next_edge_itr, prior_edge_itr;
93   Записывает в ei_start значение embedding[u].begin()
94   Записывает в ei_end значение embedding[u].end()
95   Записывает в prior_edge_itr значение prior(ei_end)
96   Цикл с условием — while (source(*prior_edge_itr, g) == target(*prior_edge_itr, g))
97     Записывает в prior_edge_itr значение prior(prior_edge_itr)
99   Цикл — for (ei = ei_start; ei != ei_end; ++ei)
102     Объявляет — edge_t e(*ei);
103     Записывает в next_edge_itr значение boost::next(ei) == ei_end ? ei_start : boost::next(ei)
105     Объявляет — vertex_t v = source(e, g) == u ? target(e, g) : source(e, g);
107     Объявляет — vertex_t prior_vertex = source(*prior_edge_itr, g) == u ? target(*prior_edge_itr, g) : source(*prior_edge_itr, g);
110     Объявляет — vertex_t next_vertex = source(*next_edge_itr, g) == u ? target(*next_edge_itr, g) : source(*next_edge_itr, g);
118     Если (prior_vertex == v || prior_vertex == u)
120       Записывает в prior_edge_itr значение ei
121       Переходит к следующей итерации — continue;
125     Если (u == v)
126       Переходит к следующей итерации — continue;
130     Цикл с условием — while (next_vertex == v || next_vertex == u)
132       Записывает в next_edge_itr значение boost::next(next_edge_itr) == ei_end ? ei_start : boost::next(next_edge_itr)
135       Записывает в next_vertex значение source(*next_edge_itr, g) == u ? target(*next_edge_itr, g) : source(*next_edge_itr, g)
140     Если (status[v] == detail::PCO_UNPROCESSED)
142       Записывает в status[v] значение detail::PCO_ONE_NEIGHBOR_PROCESSED
143       Записывает в processed_neighbor[v] значение u
145     Иначе
145       Если (status[v] == detail::PCO_ONE_NEIGHBOR_PROCESSED)
147         Объявляет — vertex_t x = processed_neighbor[v];
152         Если ((next_vertex == x && !(first_vertex == u && second_vertex == x)) || (prior_vertex == x && !(first_vertex == x && second_vertex == u)))
157           Записывает в status[v] значение detail::PCO_READY_TO_BE_PROCESSED
159         Иначе
161           Записывает в status[v] значение detail::PCO_READY_TO_BE_PROCESSED + 1
164       Иначе
164         Если (status[v] > detail::PCO_ONE_NEIGHBOR_PROCESSED)
169           Объявляет — bool processed_before = false;
170           Если (status[prior_vertex] == detail::PCO_PROCESSED)
171             Записывает в processed_before значение true
173           Объявляет — bool processed_after = false;
174           Если (status[next_vertex] == detail::PCO_PROCESSED)
175             Записывает в processed_after значение true
177           Если (!processed_before && !processed_after)
178             Операция — ++status[v]
180           Иначе
180             Если (processed_before && processed_after)
181               Операция — --status[v]
184     Если (status[v] == detail::PCO_READY_TO_BE_PROCESSED)
185       Вызывает ready_to_be_processed.push_back(v)
187     Записывает в prior_edge_itr значение ei
190   Записывает в status[u] значение detail::PCO_PROCESSED
191   Записывает в *ordering значение u
192   Операция — ++ordering
```

<a id="sym-1663573"></a>

## boost::planar_canonical_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_canonical_ordering.hpp, строка 197 · function

```
void boost::planar_canonical_ordering(const Graph & g,PlanarEmbedding embedding,OutputIterator ordering)
```

AST · строки 197–201

```
200 Вызывает planar_canonical_ordering(g, embedding, ordering, get(vertex_index, g))
```

<a id="sym-1663574"></a>

## boost::default_add_edge_visitor::visit_vertex_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/add_edge_visitors.hpp, строка 20 · function

```
void boost::default_add_edge_visitor::visit_vertex_pair(Vertex u,Vertex v,Graph & g)
```

Передаёт управление add_edge с аргументами u, v, g. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает add_edge(u, v, g)
```

<a id="sym-1663575"></a>

## boost::edge_index_update_visitor::edge_index_update_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/add_edge_visitors.hpp, строка 32 · function

```
boost::edge_index_update_visitor::edge_index_update_visitor(EdgeIndexMap em,edge_index_value_t next_index_available)
```

AST · строки 32–36

```
34 Инициализирует — : m_em(em), m_next_index(next_index_available)
35 Пустое тело функции.
```

<a id="sym-1663576"></a>

## boost::edge_index_update_visitor::visit_vertex_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/add_edge_visitors.hpp, строка 39 · function

```
void boost::edge_index_update_visitor::visit_vertex_pair(Vertex u,Vertex v,Graph & g)
```

AST · строки 39–45

```
41 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
42 Объявляет — std::pair< edge_t, bool > return_value = add_edge(u, v, g);
43 Если (return_value.second)
44   Вызывает put(m_em, return_value.first, m_next_index++)
```

<a id="sym-1663577"></a>

## boost::planar_dfs_visitor::planar_dfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 43 · function

```
boost::planar_dfs_visitor::planar_dfs_visitor(LowPointMap lpm,DFSParentMap dfs_p,DFSNumberMap dfs_n,LeastAncestorMap lam,DFSParentEdgeMap dfs_edge)
```

AST · строки 43–52

```
45 Инициализирует — : low(lpm) , parent(dfs_p) , df_number(dfs_n) , least_ancestor(lam) , df_edge(dfs_edge) , count(0)
51 Пустое тело функции.
```

<a id="sym-1663578"></a>

## boost::planar_dfs_visitor::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 55 · function

```
void boost::planar_dfs_visitor::start_vertex(const Vertex & u,Graph &)
```

AST · строки 55–59

```
57 Вызывает put(parent, u, u)
58 Вызывает put(least_ancestor, u, count)
```

<a id="sym-1663579"></a>

## boost::planar_dfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 62 · function

```
void boost::planar_dfs_visitor::discover_vertex(const Vertex & u,Graph &)
```

AST · строки 62–67

```
64 Вызывает put(low, u, count)
65 Вызывает put(df_number, u, count)
66 Операция — ++count
```

<a id="sym-1663580"></a>

## boost::planar_dfs_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 70 · function

```
void boost::planar_dfs_visitor::tree_edge(const Edge & e,Graph & g)
```

AST · строки 70–79

```
72 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
73 Объявляет — vertex_t s(source(e, g));
74 Объявляет — vertex_t t(target(e, g));
76 Вызывает put(parent, t, s)
77 Вызывает put(df_edge, t, e)
78 Вызывает put(least_ancestor, t, get(df_number, s))
```

<a id="sym-1663581"></a>

## boost::planar_dfs_visitor::back_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 82 · function

```
void boost::planar_dfs_visitor::back_edge(const Edge & e,Graph & g)
```

AST с фрагментами · строки 82–105

```
84 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
85 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
87 Объявляет — vertex_t s(source(e, g));
88 Объявляет — vertex_t t(target(e, g));
89 Вызывает BOOST_USING_STD_MIN()
91 Если (t != get(parent, s))
93   Объявляет — v_size_t s_low_df_number = get(low, s);
94   Объявляет — v_size_t t_df_number = get(df_number, t);
95   Объявляет — v_size_t s_least_ancestor_df_number = get(least_ancestor, s);
97   Фрагмент с неоднозначным синтаксисом — put(low, s, min BOOST_PREVENT_MACRO_SUBSTITUTION( s_low_df_number, t_df_number))
99   Операция — ;
101   Фрагмент с неоднозначным синтаксисом — put(least_ancestor, s, min BOOST_PREVENT_MACRO_SUBSTITUTION( s_least_ancestor_df_number, t_df_number))
103   Операция — ;
```

<a id="sym-1663582"></a>

## boost::planar_dfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 108 · function

```
void boost::planar_dfs_visitor::finish_vertex(const Vertex & u,Graph &)
```

AST с фрагментами · строки 108–123

```
110 Операция — typedef typename graph_traits< Graph >::vertices_size_type v_size_t;
112 Объявляет — Vertex u_parent = get(parent, u);
113 Объявляет — v_size_t u_parent_lowpoint = get(low, u_parent);
114 Объявляет — v_size_t u_lowpoint = get(low, u);
115 Вызывает BOOST_USING_STD_MIN()
117 Если (u_parent != u)
119   Фрагмент с неоднозначным синтаксисом — put(low, u_parent, min BOOST_PREVENT_MACRO_SUBSTITUTION( u_lowpoint, u_parent_lowpoint))
121   Операция — ;
```

<a id="sym-1663583"></a>

## boost::boyer_myrvold_impl::boyer_myrvold_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 199 · function

```
boost::boyer_myrvold_impl::boyer_myrvold_impl(const Graph & arg_g,VertexIndexMap arg_vm)
```

AST · строки 199–368

```
200 Инициализирует — : g(arg_g) , vm(arg_vm) , low_point_vector(num_vertices(g)) , dfs_parent_vector(num_vertices(g)) , dfs_number_vector(num_vertices(g)) , least_ancestor_vector(num_vertices(g)) , pertinent_roots_vector(num_vertices(g)) , backedge_flag_vector(num_vertices(g), num_vertices(g) + 1) , visited_vector(num_vertices(g), num_vertices(g) + 1) , face_handles_vector(num_vertices(g)) , dfs_child_handles_vector(num_vertices(g)) , separated_dfs_child_list_vector(num_vertices(g)) , separated_node_in_parent_list_vector(num_vertices(g)) , canonical_dfs_child_vector(num_vertices(g)) , flipped_vector(num_vertices(g), false) , backedges_vector(num_vertices(g)) , dfs_parent_edge_vector(num_vertices(g)) , vertices_by_dfs_num(num_vertices(g)) , low_point(low_point_vector.begin(), vm) , dfs_parent(dfs_parent_vector.begin(), vm) , dfs_number(dfs_number_vector.begin(), vm) , least_ancestor(least_ancestor_vector.begin(), vm) , pertinent_roots(pertinent_roots_vector.begin(), vm) , backedge_flag(backedge_flag_vector.begin(), vm) , visited(visited_vector.begin(), vm) , face_handles(face_handles_vector.begin(), vm) , dfs_child_handles(dfs_child_handles_vector.begin(), vm) , separated_dfs_child_list(separated_dfs_child_list_vector.begin(), vm) , separated_node_in_parent_list( separated_node_in_parent_list_vector.begin(), vm) , canonical_dfs_child(canonical_dfs_child_vector.begin(), vm) , flipped(flipped_vector.begin(), vm) , backedges(backedges_vector.begin(), vm) , dfs_parent_edge(dfs_parent_edge_vector.begin(), vm)
243 Объявляет — planar_dfs_visitor< vertex_to_v_size_map_t, vertex_to_vertex_map_t, vertex_to_v_size_map_t, vertex_to_v_size_map_t, vertex_to_edge_map_t, v_size_t > vis(low_point, dfs_parent, dfs_number, least_ancestor, dfs_parent_edge);
251 Вызывает depth_first_search(g, visitor(vis).vertex_index_map(vm))
254 Объявляет — vertex_vector_t vertices_by_lowpoint(num_vertices(g));
255 Вызывает std::copy(vertices(g).first, vertices(g).second, vertices_by_lowpoint.begin())
257 Вызывает bucket_sort(vertices_by_lowpoint.begin(), vertices_by_lowpoint.end(), low_point, num_vertices(g))
262 Вызывает std::copy( vertices(g).first, vertices(g).second, vertices_by_dfs_num.begin())
264 Вызывает bucket_sort(vertices_by_dfs_num.begin(), vertices_by_dfs_num.end(), dfs_number, num_vertices(g))
321 Объявляет — vertex_iterator_t vi, vi_end;
322 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
324   Объявляет — vertex_t v(*vi);
325   Объявляет — vertex_t parent = dfs_parent[v];
327   Если (parent != v)
329     Объявляет — edge_t parent_edge = dfs_parent_edge[v];
330     Вызывает add_to_embedded_edges(parent_edge, StoreOldHandlesPolicy())
331     Записывает в face_handles[v] значение face_handle_t(v, parent_edge, g)
332     Записывает в dfs_child_handles[v] значение face_handle_t(parent, parent_edge, g)
334   Иначе
336     Записывает в face_handles[v] значение face_handle_t(v)
337     Записывает в dfs_child_handles[v] значение face_handle_t(parent)
340   Записывает в canonical_dfs_child[v] значение v
341   Записывает в pertinent_roots[v] значение face_handle_list_ptr_t(new face_handle_list_t)
342   Записывает в separated_dfs_child_list[v] значение vertex_list_ptr_t(new vertex_list_t)
352 Цикл — for (typename vertex_vector_t::iterator itr = vertices_by_lowpoint.begin(); itr != vertices_by_lowpoint.end(); ++itr)
356   Объявляет — vertex_t v(*itr);
357   Объявляет — vertex_t parent(dfs_parent[v]);
358   Если (v != parent)
360     Записывает в separated_node_in_parent_list[v] значение separated_dfs_child_list[parent]->insert( separated_dfs_child_list[parent]->end(), v)
367 Вызывает merge_stack.reserve(num_vertices(g))
```

<a id="sym-1663584"></a>

## boost::boyer_myrvold_impl::is_planar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 370 · function

```
bool boost::boyer_myrvold_impl::is_planar()
```

AST · строки 370–413

```
394 Объявляет — typename vertex_vector_t::reverse_iterator vi, vi_end;
396 Записывает в vi_end значение vertices_by_dfs_num.rend()
397 Цикл — for (vi = vertices_by_dfs_num.rbegin(); vi != vi_end; ++vi)
400   Вызывает store_old_face_handles(StoreOldHandlesPolicy())
402   Объявляет — vertex_t v(*vi);
404   Вызывает walkup(v)
406   Если (!walkdown(v))
407     Возвращает false
410 Вызывает clean_up_embedding(StoreEmbeddingPolicy())
412 Возвращает true
```

<a id="sym-1663585"></a>

## boost::boyer_myrvold_impl::walkup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 416 · function

```
void boost::boyer_myrvold_impl::walkup(vertex_t v)
```

AST · строки 416–509

```
425 Операция — typedef typename face_vertex_iterator< both_sides >::type walkup_iterator_t;
428 Объявляет — out_edge_iterator_t oi, oi_end;
429 Цикл — for (boost::tie(oi, oi_end) = out_edges(v, g); oi != oi_end; ++oi)
431   Объявляет — edge_t e(*oi);
432   Объявляет — vertex_t e_source(source(e, g));
433   Объявляет — vertex_t e_target(target(e, g));
435   Если (e_source == e_target)
437     Вызывает self_loops.push_back(e)
438     Переходит к следующей итерации — continue;
441   Объявляет — vertex_t w(e_source == v ? e_target : e_source);
444   Если (dfs_number[w] < dfs_number[v] || e == dfs_parent_edge[w])
445     Переходит к следующей итерации — continue;
447   Вызывает backedges[w].push_back(e)
449   Объявляет — v_size_t timestamp = dfs_number[v];
450   Записывает в backedge_flag[w] значение timestamp
452   Объявляет — walkup_iterator_t walkup_itr(w, face_handles);
453   Объявляет — walkup_iterator_t walkup_end;
454   Объявляет — vertex_t lead_vertex = w;
456   Цикл с условием — while (true)
462     Цикл с условием — while (walkup_itr != walkup_end && visited[*walkup_itr] != timestamp)
465       Записывает в lead_vertex значение *walkup_itr
466       Записывает в visited[lead_vertex] значение timestamp
467       Операция — ++walkup_itr
475     Если (walkup_itr == walkup_end)
477       Объявляет — vertex_t dfs_child = canonical_dfs_child[lead_vertex];
478       Объявляет — vertex_t parent = dfs_parent[dfs_child];
480       Записывает в visited[dfs_child_handles[dfs_child].first_vertex()] значение timestamp
482       Записывает в visited[dfs_child_handles[dfs_child].second_vertex()] значение timestamp
485       Если (low_point[dfs_child] < dfs_number[v] || least_ancestor[dfs_child] < dfs_number[v])
488         Вызывает pertinent_roots[parent]->push_back( dfs_child_handles[dfs_child])
491       Иначе
493         Вызывает pertinent_roots[parent]->push_front( dfs_child_handles[dfs_child])
497       Если (parent != v && visited[parent] != timestamp)
499         Записывает в walkup_itr значение walkup_iterator_t(parent, face_handles)
500         Записывает в lead_vertex значение parent
502       Иначе
503         Выходит из ближайшего цикла или switch — break;
505     Иначе
506       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1663586"></a>

## boost::boyer_myrvold_impl::walkdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 511 · function

```
bool boost::boyer_myrvold_impl::walkdown(vertex_t v)
```

AST с фрагментами · строки 511–797

```
521 Объявляет — vertex_t w;
523 Цикл с условием — while (!pertinent_roots[v]->empty())
526   Объявляет — face_handle_t root_face_handle = pertinent_roots[v]->front();
527   Объявляет — face_handle_t curr_face_handle = root_face_handle;
528   Вызывает pertinent_roots[v]->pop_front()
530   Вызывает merge_stack.clear()
532   Цикл с условием — while (true)
535     Объявляет — typename face_vertex_iterator<>::type first_face_itr, second_face_itr, face_end;
537     Объявляет — vertex_t first_side_vertex = graph_traits< Graph >::null_vertex();
539     Объявляет — vertex_t second_side_vertex = graph_traits< Graph >::null_vertex();
541     Объявляет — vertex_t first_tail, second_tail;
543     Записывает в first_tail значение second_tail = curr_face_handle.get_anchor()
544     Обновляет first_face_itr операцией = typename с face_vertex_iterator<>::type( curr_face_handle, face_handles, first_side())
546     Обновляет second_face_itr операцией = typename с face_vertex_iterator<>::type( curr_face_handle, face_handles, second_side())
549     Цикл — for (; first_face_itr != face_end; ++first_face_itr)
551       Объявляет — vertex_t face_vertex(*first_face_itr);
552       Если (pertinent(face_vertex, v) || externally_active(face_vertex, v))
555         Записывает в first_side_vertex значение face_vertex
556         Записывает в second_side_vertex значение face_vertex
557         Выходит из ближайшего цикла или switch — break;
559       Записывает в first_tail значение face_vertex
562     Если (first_side_vertex == graph_traits< Graph >::null_vertex() || first_side_vertex == curr_face_handle.get_anchor())
564       Выходит из ближайшего цикла или switch — break;
566     Цикл — for (; second_face_itr != face_end; ++second_face_itr)
568       Объявляет — vertex_t face_vertex(*second_face_itr);
569       Если (pertinent(face_vertex, v) || externally_active(face_vertex, v))
572         Записывает в second_side_vertex значение face_vertex
573         Выходит из ближайшего цикла или switch — break;
575       Записывает в second_tail значение face_vertex
578     Объявляет — vertex_t chosen;
579     Объявляет — bool chose_first_upper_path;
580     Если (internally_active(first_side_vertex, v))
582       Записывает в chosen значение first_side_vertex
583       Записывает в chose_first_upper_path значение true
585     Иначе
585       Если (internally_active(second_side_vertex, v))
587         Записывает в chosen значение second_side_vertex
588         Записывает в chose_first_upper_path значение false
590       Иначе
590         Если (pertinent(first_side_vertex, v))
592           Записывает в chosen значение first_side_vertex
593           Записывает в chose_first_upper_path значение true
595         Иначе
595           Если (pertinent(second_side_vertex, v))
597             Записывает в chosen значение second_side_vertex
598             Записывает в chose_first_upper_path значение false
600           Иначе
606             Цикл — for (; *first_face_itr != second_side_vertex; ++first_face_itr)
609               Объявляет — vertex_t p(*first_face_itr);
610               Если (pertinent(p, v))
613                 Записывает в kuratowski_v значение v
614                 Записывает в kuratowski_x значение first_side_vertex
615                 Записывает в kuratowski_y значение second_side_vertex
616                 Возвращает false
625             Если (first_side_vertex == second_side_vertex)
627               Если (first_tail != v)
629                 Объявляет — vertex_t first = face_handles[first_tail].first_vertex();
631                 Объявляет — vertex_t second = face_handles[first_tail].second_vertex();
633                 Записывает в boost::tie(first_side_vertex, first_tail) значение make_tuple(first_tail, first == first_side_vertex ? second : first)
638               Иначе
638                 Если (second_tail != v)
640                   Объявляет — vertex_t first = face_handles[second_tail].first_vertex();
642                   Объявляет — vertex_t second = face_handles[second_tail].second_vertex();
644                   Записывает в boost::tie(second_side_vertex, second_tail) значение make_tuple(second_tail, first == second_side_vertex ? second : first)
649                 Иначе
650                   Выходит из ближайшего цикла или switch — break;
653             Записывает в canonical_dfs_child[first_side_vertex] значение canonical_dfs_child[root_face_handle.first_vertex()]
655             Записывает в canonical_dfs_child[second_side_vertex] значение canonical_dfs_child[root_face_handle.second_vertex()]
657             Вызывает root_face_handle.set_first_vertex(first_side_vertex)
658             Вызывает root_face_handle.set_second_vertex(second_side_vertex)
660             Если (face_handles[first_side_vertex].first_vertex() == first_tail)
662               Вызывает face_handles[first_side_vertex].set_first_vertex(v)
663             Иначе
664               Вызывает face_handles[first_side_vertex].set_second_vertex(v)
666             Если (face_handles[second_side_vertex].first_vertex() == second_tail)
668               Вызывает face_handles[second_side_vertex].set_first_vertex(v)
669             Иначе
670               Вызывает face_handles[second_side_vertex].set_second_vertex(v)
672             Выходит из ближайшего цикла или switch — break;
678     Объявляет — bool chose_first_lower_path = (chose_first_upper_path && face_handles[chosen].first_vertex() == first_tail) || (!chose_first_upper_path && face_handles[chosen].first_vertex() == second_tail);
685     Если (backedge_flag[chosen] == dfs_number[v])
687       Записывает в w значение chosen
689       Записывает в backedge_flag[chosen] значение num_vertices(g) + 1
690       Вызывает add_to_merge_points(chosen, StoreOldHandlesPolicy())
692       Объявляет — typename edge_vector_t::iterator ei, ei_end;
693       Записывает в ei_end значение backedges[chosen].end()
694       Цикл — for (ei = backedges[chosen].begin(); ei != ei_end; ++ei)
696         Объявляет — edge_t e(*ei);
697         Вызывает add_to_embedded_edges(e, StoreOldHandlesPolicy())
699         Если (chose_first_lower_path)
700           Вызывает face_handles[chosen].push_first(e, g)
701         Иначе
702           Вызывает face_handles[chosen].push_second(e, g)
705     Иначе
707       Вызывает merge_stack.push_back(make_tuple(chosen, chose_first_upper_path, chose_first_lower_path))
709       Записывает в curr_face_handle значение *pertinent_roots[chosen]->begin()
710       Переходит к следующей итерации — continue;
715     Объявляет — bool bottom_path_follows_first;
716     Объявляет — bool top_path_follows_first;
717     Объявляет — bool next_bottom_follows_first = chose_first_upper_path;
719     Объявляет — vertex_t merge_point = chosen;
721     Цикл с условием — while (!merge_stack.empty())
724       Записывает в bottom_path_follows_first значение next_bottom_follows_first
725       Записывает в boost::tie(merge_point, next_bottom_follows_first, top_path_follows_first) значение merge_stack.back()
728       Вызывает merge_stack.pop_back()
730       Объявляет — face_handle_t top_handle(face_handles[merge_point]);
731       Объявляет — face_handle_t bottom_handle( *pertinent_roots[merge_point]->begin());
734       Объявляет — vertex_t bottom_dfs_child = canonical_dfs_child [pertinent_roots[merge_point]->begin()->first_vertex()];
737       Вызывает remove_vertex_from_separated_dfs_child_list( canonical_dfs_child[pertinent_roots[merge_point] ->begin() ->first_vertex()])
742       Вызывает pertinent_roots[merge_point]->pop_front()
744       Вызывает add_to_merge_points( top_handle.get_anchor(), StoreOldHandlesPolicy())
747       Если (top_path_follows_first && bottom_path_follows_first)
749         Вызывает bottom_handle.flip()
750         Вызывает top_handle.glue_first_to_second(bottom_handle)
752       Иначе
752         Если (!top_path_follows_first && bottom_path_follows_first)
755           Записывает в flipped[bottom_dfs_child] значение true
756           Вызывает top_handle.glue_second_to_first(bottom_handle)
758         Иначе
758           Если (top_path_follows_first && !bottom_path_follows_first)
761             Записывает в flipped[bottom_dfs_child] значение true
762             Вызывает top_handle.glue_first_to_second(bottom_handle)
764           Иначе
767             Вызывает bottom_handle.flip()
768             Вызывает top_handle.glue_second_to_first(bottom_handle)
773     Записывает в canonical_dfs_child[w] значение canonical_dfs_child[root_face_handle.first_vertex()]
776     Вызывает add_to_merge_points( root_face_handle.get_anchor(), StoreOldHandlesPolicy())
779     Объявляет — typename edge_vector_t::iterator ei, ei_end;
780     Записывает в ei_end значение backedges[chosen].end()
781     Цикл — for (ei = backedges[chosen].begin(); ei != ei_end; ++ei)
783       Если (next_bottom_follows_first)
784         Вызывает root_face_handle.push_first(*ei, g)
785       Иначе
786         Вызывает root_face_handle.push_second(*ei, g)
789     Вызывает backedges[chosen].clear()
790     Записывает в curr_face_handle значение root_face_handle
796 Возвращает true
```

<a id="sym-1663587"></a>

## boost::boyer_myrvold_impl::store_old_face_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 799 · function

```
void boost::boyer_myrvold_impl::store_old_face_handles(graph::detail::no_old_handles)
```

AST · строки 799–799

```
799 Пустое тело функции.
```

<a id="sym-1663588"></a>

## boost::boyer_myrvold_impl::store_old_face_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 801 · function

```
void boost::boyer_myrvold_impl::store_old_face_handles(graph::detail::store_old_handles)
```

AST · строки 801–810

```
803 Цикл — for (typename std::vector< vertex_t >::iterator mp_itr = current_merge_points.begin(); mp_itr != current_merge_points.end(); ++mp_itr)
807   Вызывает face_handles[*mp_itr].store_old_face_handles()
809 Вызывает current_merge_points.clear()
```

<a id="sym-1663589"></a>

## boost::boyer_myrvold_impl::add_to_merge_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 812 · function

```
void boost::boyer_myrvold_impl::add_to_merge_points(vertex_t,graph::detail::no_old_handles)
```

AST · строки 812–812

```
812 Пустое тело функции.
```

<a id="sym-1663590"></a>

## boost::boyer_myrvold_impl::add_to_merge_points

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 814 · function

```
void boost::boyer_myrvold_impl::add_to_merge_points(vertex_t v,graph::detail::store_old_handles)
```

Передаёт управление current_merge_points.push_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 814–817

```
816 Вызывает current_merge_points.push_back(v)
```

<a id="sym-1663591"></a>

## boost::boyer_myrvold_impl::add_to_embedded_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 819 · function

```
void boost::boyer_myrvold_impl::add_to_embedded_edges(edge_t,graph::detail::no_old_handles)
```

AST · строки 819–819

```
819 Пустое тело функции.
```

<a id="sym-1663592"></a>

## boost::boyer_myrvold_impl::add_to_embedded_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 821 · function

```
void boost::boyer_myrvold_impl::add_to_embedded_edges(edge_t e,graph::detail::store_old_handles)
```

Передаёт управление embedded_edges.push_back с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает embedded_edges.push_back(e)
```

<a id="sym-1663593"></a>

## boost::boyer_myrvold_impl::clean_up_embedding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 826 · function

```
void boost::boyer_myrvold_impl::clean_up_embedding(graph::detail::no_embedding)
```

AST · строки 826–826

```
826 Пустое тело функции.
```

<a id="sym-1663594"></a>

## boost::boyer_myrvold_impl::clean_up_embedding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 828 · function

```
void boost::boyer_myrvold_impl::clean_up_embedding(graph::detail::store_embedding)
```

AST · строки 828–896

```
836 Объявляет — vertex_iterator_t xi, xi_end;
837 Цикл — for (boost::tie(xi, xi_end) = vertices(g); xi != xi_end; ++xi)
839   Если (!separated_dfs_child_list[*xi]->empty())
841     Объявляет — typename vertex_list_t::iterator yi, yi_end;
842     Записывает в yi_end значение separated_dfs_child_list[*xi]->end()
843     Цикл — for (yi = separated_dfs_child_list[*xi]->begin(); yi != yi_end; ++yi)
846       Вызывает dfs_child_handles[*yi].flip()
847       Вызывает face_handles[*xi].glue_first_to_second( dfs_child_handles[*yi])
860 Операция — typedef typename vertex_vector_t::iterator vertex_vector_itr_t;
861 Объявляет — vertex_vector_itr_t vi_end = vertices_by_dfs_num.end();
862 Цикл — for (vertex_vector_itr_t vi = vertices_by_dfs_num.begin(); vi != vi_end; ++vi)
865   Объявляет — vertex_t v(*vi);
866   Объявляет — bool v_flipped = flipped[v];
867   Объявляет — bool p_flipped = flipped[dfs_parent[v]];
868   Если (v_flipped && !p_flipped)
870     Вызывает face_handles[v].flip()
872   Иначе
872     Если (p_flipped && !v_flipped)
874       Вызывает face_handles[v].flip()
875       Записывает в flipped[v] значение true
877     Иначе
879       Записывает в flipped[v] значение false
889 Объявляет — typename edge_vector_t::iterator ei, ei_end;
890 Записывает в ei_end значение self_loops.end()
891 Цикл — for (ei = self_loops.begin(); ei != ei_end; ++ei)
893   Объявляет — edge_t e(*ei);
894   Вызывает face_handles[source(e, g)].push_second(e, g)
```

<a id="sym-1663595"></a>

## boost::boyer_myrvold_impl::pertinent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 898 · function

```
bool boost::boyer_myrvold_impl::pertinent(vertex_t w,vertex_t v)
```

AST · строки 898–905

```
903 Возвращает backedge_flag[w] == dfs_number[v] || !pertinent_roots[w]->empty()
```

<a id="sym-1663596"></a>

## boost::boyer_myrvold_impl::externally_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 907 · function

```
bool boost::boyer_myrvold_impl::externally_active(vertex_t w,vertex_t v)
```

AST · строки 907–918

```
913 Объявляет — v_size_t dfs_number_of_v = dfs_number[v];
914 Возвращает (least_ancestor[w] < dfs_number_of_v) || (!separated_dfs_child_list[w]->empty() && low_point[separated_dfs_child_list[w]->front()] < dfs_number_of_v)
```

<a id="sym-1663597"></a>

## boost::boyer_myrvold_impl::internally_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 920 · function

```
bool boost::boyer_myrvold_impl::internally_active(vertex_t w,vertex_t v)
```

AST · строки 920–923

```
922 Возвращает pertinent(w, v) && !externally_active(w, v)
```

<a id="sym-1663598"></a>

## boost::boyer_myrvold_impl::remove_vertex_from_separated_dfs_child_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 925 · function

```
void boost::boyer_myrvold_impl::remove_vertex_from_separated_dfs_child_list(vertex_t v)
```

AST · строки 925–931

```
927 Объявляет — typename vertex_list_t::iterator to_delete = separated_node_in_parent_list[v];
929 Вызывает garbage.splice(garbage.end(), *separated_dfs_child_list[dfs_parent[v]], to_delete, boost::next(to_delete))
```

<a id="sym-1663599"></a>

## boost::boyer_myrvold_impl::kuratowski_walkup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 940 · function

```
vertex_t boost::boyer_myrvold_impl::kuratowski_walkup(vertex_t v,EdgeToBoolPropertyMap forbidden_edge,EdgeToBoolPropertyMap goal_edge,EdgeToBoolPropertyMap is_embedded,EdgeContainer & path_edges)
```

AST · строки 940–1018

```
944 Объявляет — vertex_t current_endpoint;
945 Объявляет — bool seen_goal_edge = false;
946 Объявляет — out_edge_iterator_t oi, oi_end;
948 Цикл — for (boost::tie(oi, oi_end) = out_edges(v, g); oi != oi_end; ++oi)
949   Записывает в forbidden_edge[*oi] значение true
951 Цикл — for (boost::tie(oi, oi_end) = out_edges(v, g); oi != oi_end; ++oi)
953   Вызывает path_edges.clear()
955   Объявляет — edge_t e(*oi);
956   Записывает в current_endpoint значение target(*oi, g) == v ? source(*oi, g) : target(*oi, g)
959   Если (dfs_number[current_endpoint] < dfs_number[v] || is_embedded[e] || v == current_endpoint // self-loop )
964     Переходит к следующей итерации — continue;
967   Вызывает path_edges.push_back(e)
968   Если (goal_edge[e])
970     Возвращает current_endpoint
973   Операция — typedef typename face_edge_iterator<>::type walkup_itr_t;
975   Объявляет — walkup_itr_t walkup_itr( current_endpoint, face_handles, first_side());
977   Объявляет — walkup_itr_t walkup_end;
979   Записывает в seen_goal_edge значение false
981   Цикл с условием — while (true)
984     Если (walkup_itr != walkup_end && forbidden_edge[*walkup_itr])
985       Выходит из ближайшего цикла или switch — break;
987     Цикл с условием — while (walkup_itr != walkup_end && !goal_edge[*walkup_itr] && !forbidden_edge[*walkup_itr])
990       Объявляет — edge_t f(*walkup_itr);
991       Записывает в forbidden_edge[f] значение true
992       Вызывает path_edges.push_back(f)
993       Записывает в current_endpoint значение source(f, g) == current_endpoint ? target(f, g) : source(f, g)
996       Операция — ++walkup_itr
999     Если (walkup_itr != walkup_end && goal_edge[*walkup_itr])
1001       Вызывает path_edges.push_back(*walkup_itr)
1002       Записывает в seen_goal_edge значение true
1003       Выходит из ближайшего цикла или switch — break;
1006     Записывает в walkup_itr значение walkup_itr_t( current_endpoint, face_handles, first_side())
1010   Если (seen_goal_edge)
1011     Выходит из ближайшего цикла или switch — break;
1014 Если (seen_goal_edge)
1015   Возвращает current_endpoint
1016 Иначе
1017   Возвращает graph_traits< Graph >::null_vertex()
```

<a id="sym-1663600"></a>

## boost::boyer_myrvold_impl::extract_kuratowski_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 1021 · function

```
void boost::boyer_myrvold_impl::extract_kuratowski_subgraph(OutputIterator o_itr,EdgeIndexMap em)
```

AST с фрагментами · строки 1021–1742

```
1064 Объявляет — vertex_iterator_t vi, vi_end;
1065 Объявляет — edge_iterator_t ei, ei_end;
1066 Объявляет — out_edge_iterator_t oei, oei_end;
1067 Объявляет — typename std::vector< edge_t >::iterator xi, xi_end;
1072 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
1074   Вызывает face_handles[*vi].reset_vertex_cache()
1075   Вызывает dfs_child_handles[*vi].reset_vertex_cache()
1078 Объявляет — vertex_t v = kuratowski_v;
1079 Объявляет — vertex_t x = kuratowski_x;
1080 Объявляет — vertex_t y = kuratowski_y;
1082 Операция — typedef iterator_property_map< typename std::vector< bool >::iterator, EdgeIndexMap > edge_to_bool_map_t;
1086 Объявляет — std::vector< bool > is_in_subgraph_vector(num_edges(g), false);
1087 Объявляет — edge_to_bool_map_t is_in_subgraph(is_in_subgraph_vector.begin(), em);
1089 Объявляет — std::vector< bool > is_embedded_vector(num_edges(g), false);
1090 Объявляет — edge_to_bool_map_t is_embedded(is_embedded_vector.begin(), em);
1092 Объявляет — typename std::vector< edge_t >::iterator embedded_itr, embedded_end;
1093 Записывает в embedded_end значение embedded_edges.end()
1094 Цикл — for (embedded_itr = embedded_edges.begin(); embedded_itr != embedded_end; ++embedded_itr)
1096   Записывает в is_embedded[*embedded_itr] значение true
1100 Объявляет — std::vector< bool > upper_face_vertex_vector(num_vertices(g), false);
1101 Объявляет — vertex_to_bool_map_t upper_face_vertex( upper_face_vertex_vector.begin(), vm);
1104 Объявляет — std::vector< bool > lower_face_vertex_vector(num_vertices(g), false);
1105 Объявляет — vertex_to_bool_map_t lower_face_vertex( lower_face_vertex_vector.begin(), vm);
1110 Объявляет — vertex_t z = graph_traits< Graph >::null_vertex();
1111 Объявляет — vertex_t bicomp_root;
1112 Объявляет — vertex_t w = graph_traits< Graph >::null_vertex();
1113 Объявляет — face_handle_t w_handle;
1114 Объявляет — face_handle_t v_dfchild_handle;
1115 Объявляет — vertex_t first_x_y_path_endpoint = graph_traits< Graph >::null_vertex();
1116 Объявляет — vertex_t second_x_y_path_endpoint = graph_traits< Graph >::null_vertex();
1118 Объявляет — vertex_t w_ancestor = v;
1120 Объявляет — detail::bm_case_t chosen_case = detail::BM_NO_CASE_CHOSEN;
1122 Объявляет — std::vector< edge_t > x_external_path;
1123 Объявляет — std::vector< edge_t > y_external_path;
1124 Объявляет — std::vector< edge_t > case_d_edges;
1126 Объявляет — std::vector< edge_t > z_v_path;
1127 Объявляет — std::vector< edge_t > w_path;
1133 Объявляет — typename face_vertex_iterator<>::type x_upper_itr( x, face_handles, first_side());
1135 Объявляет — typename face_vertex_iterator<>::type x_lower_itr( x, face_handles, second_side());
1137 Объявляет — typename face_vertex_iterator<>::type face_itr, face_end;
1141 Цикл — for (face_itr = x_upper_itr; face_itr != face_end; ++face_itr)
1143   Если (*face_itr == y)
1145     Вызывает std::swap(x_upper_itr, x_lower_itr)
1146     Выходит из ближайшего цикла или switch — break;
1150 Записывает в upper_face_vertex[x] значение true
1152 Объявляет — vertex_t current_vertex = x;
1153 Объявляет — vertex_t previous_vertex;
1154 Цикл — for (face_itr = x_upper_itr; face_itr != face_end; ++face_itr)
1156   Записывает в previous_vertex значение current_vertex
1157   Записывает в current_vertex значение *face_itr
1158   Записывает в upper_face_vertex[current_vertex] значение true
1161 Записывает в v_dfchild_handle значение dfs_child_handles[canonical_dfs_child[previous_vertex]]
1164 Цикл — for (face_itr = x_lower_itr; *face_itr != y; ++face_itr)
1166   Объявляет — vertex_t current_vertex(*face_itr);
1167   Записывает в lower_face_vertex[current_vertex] значение true
1169   Объявляет — typename face_handle_list_t::iterator roots_itr, roots_end;
1171   Если (w == graph_traits< Graph >::null_vertex())
1174     Записывает в roots_end значение pertinent_roots[current_vertex]->end()
1175     Цикл — for (roots_itr = pertinent_roots[current_vertex]->begin(); roots_itr != roots_end; ++roots_itr)
1178       Если (low_point [canonical_dfs_child[roots_itr->first_vertex()]] < dfs_number[v])
1182         Записывает в w значение current_vertex
1183         Записывает в w_handle значение *roots_itr
1184         Выходит из ближайшего цикла или switch — break;
1190 Цикл — for (; face_itr != face_end; ++face_itr)
1192   Объявляет — vertex_t current_vertex(*face_itr);
1193   Записывает в upper_face_vertex[current_vertex] значение true
1194   Записывает в bicomp_root значение current_vertex
1197 Операция — typedef typename face_edge_iterator<>::type walkup_itr_t;
1199 Объявляет — std::vector< bool > outer_face_edge_vector(num_edges(g), false);
1200 Объявляет — edge_to_bool_map_t outer_face_edge(outer_face_edge_vector.begin(), em);
1202 Объявляет — walkup_itr_t walkup_end;
1203 Цикл — for (walkup_itr_t walkup_itr(x, face_handles, first_side()); walkup_itr != walkup_end; ++walkup_itr)
1206   Записывает в outer_face_edge[*walkup_itr] значение true
1207   Записывает в is_in_subgraph[*walkup_itr] значение true
1210 Цикл — for (walkup_itr_t walkup_itr(x, face_handles, second_side()); walkup_itr != walkup_end; ++walkup_itr)
1213   Записывает в outer_face_edge[*walkup_itr] значение true
1214   Записывает в is_in_subgraph[*walkup_itr] значение true
1217 Объявляет — std::vector< bool > forbidden_edge_vector(num_edges(g), false);
1218 Объявляет — edge_to_bool_map_t forbidden_edge(forbidden_edge_vector.begin(), em);
1220 Объявляет — std::vector< bool > goal_edge_vector(num_edges(g), false);
1221 Объявляет — edge_to_bool_map_t goal_edge(goal_edge_vector.begin(), em);
1225 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1227   Объявляет — edge_t e(*ei);
1228   Записывает в goal_edge[e] значение !outer_face_edge[e] && (source(e, g) == x || target(e, g) == x)
1230   Записывает в forbidden_edge[*ei] значение outer_face_edge[*ei]
1233 Объявляет — vertex_t x_ancestor = v;
1234 Объявляет — vertex_t x_endpoint = graph_traits< Graph >::null_vertex();
1236 Цикл с условием — while (x_endpoint == graph_traits< Graph >::null_vertex())
1238   Записывает в x_ancestor значение dfs_parent[x_ancestor]
1239   Записывает в x_endpoint значение kuratowski_walkup(x_ancestor, forbidden_edge, goal_edge, is_embedded, x_external_path)
1243 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1245   Объявляет — edge_t e(*ei);
1246   Записывает в goal_edge[e] значение !outer_face_edge[e] && (source(e, g) == y || target(e, g) == y)
1248   Записывает в forbidden_edge[*ei] значение outer_face_edge[*ei]
1251 Объявляет — vertex_t y_ancestor = v;
1252 Объявляет — vertex_t y_endpoint = graph_traits< Graph >::null_vertex();
1254 Цикл с условием — while (y_endpoint == graph_traits< Graph >::null_vertex())
1256   Записывает в y_ancestor значение dfs_parent[y_ancestor]
1257   Записывает в y_endpoint значение kuratowski_walkup(y_ancestor, forbidden_edge, goal_edge, is_embedded, y_external_path)
1261 Объявляет — vertex_t parent, child;
1264 Если (bicomp_root != v)
1266   Записывает в chosen_case значение detail::BM_CASE_A
1268   Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
1269     Если (lower_face_vertex[*vi])
1270       Цикл — for (boost::tie(oei, oei_end) = out_edges(*vi, g); oei != oei_end; ++oei)
1272         Если (!outer_face_edge[*oei])
1273           Записывает в goal_edge[*oei] значение true
1275   Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1276     Записывает в forbidden_edge[*ei] значение outer_face_edge[*ei]
1278   Записывает в z значение kuratowski_walkup( v, forbidden_edge, goal_edge, is_embedded, z_v_path)
1281 Иначе
1281   Если (w != graph_traits< Graph >::null_vertex())
1283     Записывает в chosen_case значение detail::BM_CASE_B
1285     Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1287       Объявляет — edge_t e(*ei);
1288       Записывает в goal_edge[e] значение false
1289       Записывает в forbidden_edge[e] значение outer_face_edge[e]
1292     Записывает в goal_edge[w_handle.first_edge()] значение true
1293     Записывает в goal_edge[w_handle.second_edge()] значение true
1295     Записывает в z значение kuratowski_walkup( v, forbidden_edge, goal_edge, is_embedded, z_v_path)
1298     Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1300       Записывает в forbidden_edge[*ei] значение outer_face_edge[*ei]
1303     Объявляет — typename std::vector< edge_t >::iterator pi, pi_end;
1304     Записывает в pi_end значение z_v_path.end()
1305     Цикл — for (pi = z_v_path.begin(); pi != pi_end; ++pi)
1307       Записывает в goal_edge[*pi] значение true
1310     Записывает в w_ancestor значение v
1311     Объявляет — vertex_t w_endpoint = graph_traits< Graph >::null_vertex();
1313     Цикл с условием — while (w_endpoint == graph_traits< Graph >::null_vertex())
1315       Записывает в w_ancestor значение dfs_parent[w_ancestor]
1316       Записывает в w_endpoint значение kuratowski_walkup( w_ancestor, forbidden_edge, goal_edge, is_embedded, w_path)
1328     Если ((w_path.back() == w_handle.first_edge() && z_v_path.back() == w_handle.second_edge()) || (w_path.back() == w_handle.second_edge() && z_v_path.back() == w_handle.first_edge()))
1333       Объявляет — walkup_itr_t wi, wi_end;
1334       Объявляет — edge_t final_edge = w_path.back();
1335       Объявляет — vertex_t anchor = source(final_edge, g) == w_handle.get_anchor() ? target(final_edge, g) : source(final_edge, g);
1338       Если (face_handles[anchor].first_edge() == final_edge)
1339         Записывает в wi значение walkup_itr_t(anchor, face_handles, second_side())
1340       Иначе
1341         Записывает в wi значение walkup_itr_t(anchor, face_handles, first_side())
1343       Вызывает w_path.pop_back()
1345       Цикл — for (; wi != wi_end; ++wi)
1347         Объявляет — edge_t e(*wi);
1348         Если (w_path.back() == e)
1349           Вызывает w_path.pop_back()
1350         Иначе
1351           Вызывает w_path.push_back(e)
1355   Иначе
1362     Записывает в chosen_case значение detail::BM_CASE_E
1375     Цикл — for (face_itr = x_lower_itr; *face_itr != y; ++face_itr)
1377       Объявляет — vertex_t possible_z(*face_itr);
1378       Если (pertinent(possible_z, v) && outer_face_edge[face_handles[possible_z] .old_first_edge()] && outer_face_edge[face_handles[possible_z] .old_second_edge()])
1384         Записывает в z значение possible_z
1385         Выходит из ближайшего цикла или switch — break;
1391     Если (externally_active(z, v))
1392       Записывает в w значение z
1394     Операция — typedef typename face_edge_iterator< single_side, previous_iteration >::type old_face_iterator_t;
1397     Объявляет — old_face_iterator_t first_old_face_itr( z, face_handles, first_side());
1399     Объявляет — old_face_iterator_t second_old_face_itr( z, face_handles, second_side());
1401     Объявляет — old_face_iterator_t old_face_itr, old_face_end;
1403     Объявляет — std::vector< old_face_iterator_t > old_face_iterators;
1404     Вызывает old_face_iterators.push_back(first_old_face_itr)
1405     Вызывает old_face_iterators.push_back(second_old_face_itr)
1407     Объявляет — std::vector< bool > x_y_path_vertex_vector(num_vertices(g), false);
1408     Объявляет — vertex_to_bool_map_t x_y_path_vertex( x_y_path_vertex_vector.begin(), vm);
1411     Объявляет — typename std::vector< old_face_iterator_t >::iterator of_itr, of_itr_end;
1413     Записывает в of_itr_end значение old_face_iterators.end()
1414     Цикл — for (of_itr = old_face_iterators.begin(); of_itr != of_itr_end; ++of_itr)
1418       Записывает в old_face_itr значение *of_itr
1420       Объявляет — vertex_t previous_vertex;
1421       Объявляет — bool seen_x_or_y = false;
1422       Объявляет — vertex_t current_vertex = z;
1423       Цикл — for (; old_face_itr != old_face_end; ++old_face_itr)
1425         Объявляет — edge_t e(*old_face_itr);
1426         Записывает в previous_vertex значение current_vertex
1427         Записывает в current_vertex значение source(e, g) == current_vertex ? target(e, g) : source(e, g)
1431         Если (current_vertex == x || current_vertex == y)
1432           Записывает в seen_x_or_y значение true
1434         Если (w == graph_traits< Graph >::null_vertex() && externally_active(current_vertex, v) && outer_face_edge[e] && outer_face_edge[*boost::next(old_face_itr)] && !seen_x_or_y)
1440           Записывает в w значение current_vertex
1443         Если (!outer_face_edge[e])
1445           Если (!upper_face_vertex[current_vertex] && !lower_face_vertex[current_vertex])
1448             Записывает в x_y_path_vertex[current_vertex] значение true
1451           Записывает в is_in_subgraph[e] значение true
1452           Если (upper_face_vertex[source(e, g)] || lower_face_vertex[source(e, g)])
1455             Если (first_x_y_path_endpoint == graph_traits< Graph >::null_vertex())
1457               Записывает в first_x_y_path_endpoint значение source(e, g)
1458             Иначе
1459               Записывает в second_x_y_path_endpoint значение source(e, g)
1461           Если (upper_face_vertex[target(e, g)] || lower_face_vertex[target(e, g)])
1464             Если (first_x_y_path_endpoint == graph_traits< Graph >::null_vertex())
1466               Записывает в first_x_y_path_endpoint значение target(e, g)
1467             Иначе
1468               Записывает в second_x_y_path_endpoint значение target(e, g)
1471         Иначе
1471           Если (previous_vertex == x || previous_vertex == y)
1473             Записывает в chosen_case значение detail::BM_CASE_C
1483     Объявляет — out_edge_iterator_t v_edge_itr, v_edge_end;
1484     Цикл — for (boost::tie(v_edge_itr, v_edge_end) = out_edges(v, g); v_edge_itr != v_edge_end; ++v_edge_itr)
1487       Объявляет — edge_t embedded_edge(*v_edge_itr);
1489       Если (!is_embedded[embedded_edge] || embedded_edge == dfs_parent_edge[v])
1491         Переходит к следующей итерации — continue;
1493       Вызывает case_d_edges.push_back(embedded_edge)
1495       Объявляет — vertex_t current_vertex = source(embedded_edge, g) == v ? target(embedded_edge, g) : source(embedded_edge, g);
1499       Объявляет — typename face_edge_iterator<>::type internal_face_itr, internal_face_end;
1501       Если (face_handles[current_vertex].first_vertex() == v)
1503         Обновляет internal_face_itr операцией = typename с face_edge_iterator<>::type( current_vertex, face_handles, second_side())
1506       Иначе
1508         Обновляет internal_face_itr операцией = typename с face_edge_iterator<>::type( current_vertex, face_handles, first_side())
1512       Цикл с условием — while (internal_face_itr != internal_face_end && !outer_face_edge[*internal_face_itr] && !x_y_path_vertex[current_vertex])
1516         Объявляет — edge_t e(*internal_face_itr);
1517         Вызывает case_d_edges.push_back(e)
1518         Записывает в current_vertex значение source(e, g) == current_vertex ? target(e, g) : source(e, g)
1521         Операция — ++internal_face_itr
1524       Если (x_y_path_vertex[current_vertex])
1526         Записывает в chosen_case значение detail::BM_CASE_D
1527         Выходит из ближайшего цикла или switch — break;
1529       Иначе
1531         Вызывает case_d_edges.clear()
1536 Если (chosen_case != detail::BM_CASE_B && chosen_case != detail::BM_CASE_A)
1542   Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1544     Объявляет — edge_t e(*ei);
1545     Записывает в goal_edge[e] значение !outer_face_edge[e] && (source(e, g) == z || target(e, g) == z)
1547     Записывает в forbidden_edge[e] значение outer_face_edge[e]
1550   Вызывает kuratowski_walkup( v, forbidden_edge, goal_edge, is_embedded, z_v_path)
1553   Если (chosen_case == detail::BM_CASE_E)
1556     Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1558       Записывает в forbidden_edge[*ei] значение outer_face_edge[*ei]
1559       Записывает в goal_edge[*ei] значение !outer_face_edge[*ei] && (source(*ei, g) == w || target(*ei, g) == w)
1563     Цикл — for (boost::tie(oei, oei_end) = out_edges(w, g); oei != oei_end; ++oei)
1566       Если (!outer_face_edge[*oei])
1567         Записывает в goal_edge[*oei] значение true
1570     Объявляет — typename std::vector< edge_t >::iterator pi, pi_end;
1571     Записывает в pi_end значение z_v_path.end()
1572     Цикл — for (pi = z_v_path.begin(); pi != pi_end; ++pi)
1574       Записывает в goal_edge[*pi] значение true
1577     Записывает в w_ancestor значение v
1578     Объявляет — vertex_t w_endpoint = graph_traits< Graph >::null_vertex();
1580     Цикл с условием — while (w_endpoint == graph_traits< Graph >::null_vertex())
1582       Записывает в w_ancestor значение dfs_parent[w_ancestor]
1583       Записывает в w_endpoint значение kuratowski_walkup(w_ancestor, forbidden_edge, goal_edge, is_embedded, w_path)
1594 Записывает в xi_end значение x_external_path.end()
1595 Цикл — for (xi = x_external_path.begin(); xi != xi_end; ++xi)
1596   Записывает в is_in_subgraph[*xi] значение true
1598 Записывает в xi_end значение y_external_path.end()
1599 Цикл — for (xi = y_external_path.begin(); xi != xi_end; ++xi)
1600   Записывает в is_in_subgraph[*xi] значение true
1602 Записывает в xi_end значение z_v_path.end()
1603 Цикл — for (xi = z_v_path.begin(); xi != xi_end; ++xi)
1604   Записывает в is_in_subgraph[*xi] значение true
1606 Записывает в xi_end значение case_d_edges.end()
1607 Цикл — for (xi = case_d_edges.begin(); xi != xi_end; ++xi)
1608   Записывает в is_in_subgraph[*xi] значение true
1610 Записывает в xi_end значение w_path.end()
1611 Цикл — for (xi = w_path.begin(); xi != xi_end; ++xi)
1612   Записывает в is_in_subgraph[*xi] значение true
1614 Записывает в child значение bicomp_root
1615 Записывает в parent значение dfs_parent[child]
1616 Цикл с условием — while (child != parent)
1618   Записывает в is_in_subgraph[dfs_parent_edge[child]] значение true
1619   Записывает в boost::tie(parent, child) значение std::make_pair(dfs_parent[parent], parent)
1629 Если (chosen_case == detail::BM_CASE_B)
1631   Записывает в is_in_subgraph[dfs_parent_edge[v]] значение false
1633 Иначе
1633   Если (chosen_case == detail::BM_CASE_C)
1642     Объявляет — typename face_vertex_iterator< single_side, follow_visitor >::type face_itr, face_end;
1645     Если (face_handles[v_dfchild_handle.first_vertex()].first_edge() == v_dfchild_handle.first_edge())
1648       Обновляет face_itr операцией = typename с face_vertex_iterator< single_side, follow_visitor >::type(v_dfchild_handle.first_vertex(), face_handles, second_side())
1652     Иначе
1654       Обновляет face_itr операцией = typename с face_vertex_iterator< single_side, follow_visitor >::type(v_dfchild_handle.first_vertex(), face_handles, first_side())
1659     Цикл — for (; true; ++face_itr)
1661       Объявляет — vertex_t current_vertex(*face_itr);
1662       Если (current_vertex == x || current_vertex == y)
1664         Записывает в is_in_subgraph[v_dfchild_handle.first_edge()] значение false
1665         Выходит из ближайшего цикла или switch — break;
1667       Иначе
1667         Если (current_vertex == first_x_y_path_endpoint || current_vertex == second_x_y_path_endpoint)
1670           Записывает в is_in_subgraph[v_dfchild_handle.second_edge()] значение false
1671           Выходит из ближайшего цикла или switch — break;
1675   Иначе
1675     Если (chosen_case == detail::BM_CASE_D)
1682       Записывает в is_in_subgraph[v_dfchild_handle.first_edge()] значение false
1683       Записывает в is_in_subgraph[v_dfchild_handle.second_edge()] значение false
1685     Иначе
1685       Если (chosen_case == detail::BM_CASE_E)
1691         Если ((first_x_y_path_endpoint != x && first_x_y_path_endpoint != y) || (second_x_y_path_endpoint != x && second_x_y_path_endpoint != y))
1695           Записывает в is_in_subgraph[dfs_parent_edge[v]] значение false
1697           Объявляет — vertex_t deletion_endpoint, other_endpoint;
1698           Если (lower_face_vertex[first_x_y_path_endpoint])
1700             Записывает в deletion_endpoint значение second_x_y_path_endpoint
1701             Записывает в other_endpoint значение first_x_y_path_endpoint
1703           Иначе
1705             Записывает в deletion_endpoint значение first_x_y_path_endpoint
1706             Записывает в other_endpoint значение second_x_y_path_endpoint
1709           Объявляет — typename face_edge_iterator<>::type face_itr, face_end;
1711           Объявляет — bool found_other_endpoint = false;
1712           Цикл — for (face_itr = typename face_edge_iterator<>::type( deletion_endpoint, face_handles, first_side()); face_itr != face_end; ++face_itr)
1716             Объявляет — edge_t e(*face_itr);
1717             Если (source(e, g) == other_endpoint || target(e, g) == other_endpoint)
1720               Записывает в found_other_endpoint значение true
1721               Выходит из ближайшего цикла или switch — break;
1725           Если (found_other_endpoint)
1727             Записывает в is_in_subgraph[face_handles[deletion_endpoint].first_edge()] значение false
1730           Иначе
1732             Записывает в is_in_subgraph[face_handles[deletion_endpoint] .second_edge()] значение false
1739 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
1740   Если (is_in_subgraph[*ei])
1741     Записывает в *o_itr значение *ei
```

<a id="sym-1663601"></a>

## boost::boyer_myrvold_impl::make_edge_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/boyer_myrvold_impl.hpp, строка 1745 · function

```
void boost::boyer_myrvold_impl::make_edge_permutation(EdgePermutation perm)
```

AST · строки 1745–1754

```
1747 Объявляет — vertex_iterator_t vi, vi_end;
1748 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
1750   Объявляет — vertex_t v(*vi);
1751   Вызывает perm[v].clear()
1752   Вызывает face_handles[v].get_list(std::back_inserter(perm[v]))
```

<a id="sym-1663602"></a>

## boost::rank_comparison::rank_comparison

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 20 · function

```
boost::rank_comparison::rank_comparison(ItemToRankMap arg_itrm)
```

AST · строки 20–20

```
20 Инициализирует — : itrm(arg_itrm)
20 Пустое тело функции.
```

<a id="sym-1663603"></a>

## boost::rank_comparison::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 22 · function

```
bool boost::rank_comparison::operator ()(Item x,Item y) const
```

AST · строки 22–25

```
24 Возвращает get(itrm, x) < get(itrm, y)
```

<a id="sym-1663604"></a>

## boost::property_map_tuple_adaptor::property_map_tuple_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 42 · function

```
boost::property_map_tuple_adaptor::property_map_tuple_adaptor()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1663605"></a>

## boost::property_map_tuple_adaptor::property_map_tuple_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 44 · function

```
boost::property_map_tuple_adaptor::property_map_tuple_adaptor(PropertyMapWrapper wrapper_map)
```

AST · строки 44–47

```
45 Инициализирует — : m_wrapper_map(wrapper_map)
46 Пустое тело функции.
```

<a id="sym-1663606"></a>

## boost::property_map_tuple_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 49 · function

```
value_type boost::property_map_tuple_adaptor::operator [](const key_type & x) const
```

AST · строки 49–52

```
51 Возвращает get(m_wrapper_map, get< n >(x))
```

<a id="sym-1663607"></a>

## boost::bucket_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 61 · function

```
void boost::bucket_sort(ForwardIterator begin,ForwardIterator end,ItemToRankMap rank,SizeType range=0)
```

AST · строки 61–102

```
64 Ветка препроцессора — #ifdef BOOST_GRAPH_PREFER_STD_LIB
65   Вызывает std::stable_sort(begin, end, rank_comparison< ItemToRankMap >(rank))
66   Ветка препроцессора — #else
67     Операция — typedef std::vector< typename boost::property_traits< ItemToRankMap >::key_type > vector_of_values_t;
70     Операция — typedef std::vector< vector_of_values_t > vector_of_vectors_t;
72     Если (!range)
74       Объявляет — rank_comparison< ItemToRankMap > cmp(rank);
75       Объявляет — ForwardIterator max_by_rank = std::max_element(begin, end, cmp);
76       Если (max_by_rank == end)
77         Завершает вызов без значения
78       Записывает в range значение get(rank, *max_by_rank) + 1
81     Объявляет — vector_of_vectors_t temp_values(range);
83     Цикл — for (ForwardIterator itr = begin; itr != end; ++itr)
85       Вызывает temp_values[get(rank, *itr)].push_back(*itr)
88     Объявляет — ForwardIterator orig_seq_itr = begin;
89     Объявляет — typename vector_of_vectors_t::iterator itr_end = temp_values.end();
90     Цикл — for (typename vector_of_vectors_t::iterator itr = temp_values.begin(); itr != itr_end; ++itr)
93       Объявляет — typename vector_of_values_t::iterator jtr_end = itr->end();
94       Цикл — for (typename vector_of_values_t::iterator jtr = itr->begin(); jtr != jtr_end; ++jtr)
97         Записывает в *orig_seq_itr значение *jtr
98         Операция — ++orig_seq_itr
```

<a id="sym-1663608"></a>

## boost::bucket_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 105 · function

```
void boost::bucket_sort(ForwardIterator begin,ForwardIterator end,ItemToRankMap rank)
```

Передаёт управление bucket_sort с аргументами begin, end, rank, 0. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает bucket_sort(begin, end, rank, 0)
```

<a id="sym-1663609"></a>

## boost::bucket_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/bucket_sort.hpp, строка 111 · function

```
void boost::bucket_sort(ForwardIterator begin,ForwardIterator end)
```

AST · строки 111–114

```
113 Вызывает bucket_sort(begin, end, identity_property_map())
```

<a id="sym-1663610"></a>

## boost::graph::detail::lazy_list_node::lazy_list_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 79 · function

```
boost::graph::detail::lazy_list_node::lazy_list_node(const DataType & data)
```

AST · строки 79–82

```
80 Инициализирует — : m_reversed(false), m_data(data), m_has_data(true)
81 Пустое тело функции.
```

<a id="sym-1663611"></a>

## boost::graph::detail::lazy_list_node::lazy_list_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 84 · function

```
boost::graph::detail::lazy_list_node::lazy_list_node(ptr_t left_child,ptr_t right_child)
```

AST · строки 84–90

```
85 Инициализирует — : m_reversed(false) , m_has_data(false) , m_left_child(left_child) , m_right_child(right_child)
89 Пустое тело функции.
```

<a id="sym-1663612"></a>

## boost::graph::detail::edge_list_storage::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 125 · function

```
void boost::graph::detail::edge_list_storage::push_back(Edge)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1663613"></a>

## boost::graph::detail::edge_list_storage::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 126 · function

```
void boost::graph::detail::edge_list_storage::push_front(Edge)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1663614"></a>

## boost::graph::detail::edge_list_storage::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 127 · function

```
void boost::graph::detail::edge_list_storage::reverse()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1663615"></a>

## boost::graph::detail::edge_list_storage::concat_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 128 · function

```
void boost::graph::detail::edge_list_storage::concat_front(edge_list_storage<no_embedding,Edge>)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1663616"></a>

## boost::graph::detail::edge_list_storage::concat_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 129 · function

```
void boost::graph::detail::edge_list_storage::concat_back(edge_list_storage<no_embedding,Edge>)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1663617"></a>

## boost::graph::detail::edge_list_storage::get_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 130 · function

```
void boost::graph::detail::edge_list_storage::get_list(OutputIterator)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1663618"></a>

## boost::graph::detail::edge_list_storage::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 142 · function

```
void boost::graph::detail::edge_list_storage::push_back(Edge e)
```

AST · строки 142–146

```
144 Объявляет — type new_node(new node_type(e));
145 Записывает в value значение type(new node_type(value, new_node))
```

<a id="sym-1663619"></a>

## boost::graph::detail::edge_list_storage::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 148 · function

```
void boost::graph::detail::edge_list_storage::push_front(Edge e)
```

AST · строки 148–152

```
150 Объявляет — type new_node(new node_type(e));
151 Записывает в value значение type(new node_type(new_node, value))
```

<a id="sym-1663620"></a>

## boost::graph::detail::edge_list_storage::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 154 · function

```
void boost::graph::detail::edge_list_storage::reverse()
```

AST · строки 154–154

```
154 Записывает в value->m_reversed значение !value->m_reversed
```

<a id="sym-1663621"></a>

## boost::graph::detail::edge_list_storage::concat_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 156 · function

```
void boost::graph::detail::edge_list_storage::concat_front(edge_list_storage<recursive_lazy_list,Edge> other)
```

AST · строки 156–160

```
159 Записывает в value значение type(new node_type(other.value, value))
```

<a id="sym-1663622"></a>

## boost::graph::detail::edge_list_storage::concat_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 162 · function

```
void boost::graph::detail::edge_list_storage::concat_back(edge_list_storage<recursive_lazy_list,Edge> other)
```

AST · строки 162–166

```
165 Записывает в value значение type(new node_type(value, other.value))
```

<a id="sym-1663623"></a>

## boost::graph::detail::edge_list_storage::get_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 169 · function

```
void boost::graph::detail::edge_list_storage::get_list(OutputIterator out)
```

Передаёт управление get_list_helper с аргументами out, value. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает get_list_helper(out, value)
```

<a id="sym-1663624"></a>

## boost::graph::detail::edge_list_storage::get_list_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 176 · function

```
void boost::graph::detail::edge_list_storage::get_list_helper(OutputIterator o_itr,type root,bool flipped=false)
```

AST · строки 176–196

```
179 Если (!root)
180   Завершает вызов без значения
182 Если (root->m_has_data)
183   Записывает в *o_itr значение root->m_data
185 Если ((flipped && !root->m_reversed) || (!flipped && root->m_reversed))
188   Вызывает get_list_helper(o_itr, root->m_right_child, true)
189   Вызывает get_list_helper(o_itr, root->m_left_child, true)
191 Иначе
193   Вызывает get_list_helper(o_itr, root->m_left_child, false)
194   Вызывает get_list_helper(o_itr, root->m_right_child, false)
```

<a id="sym-1663625"></a>

## boost::graph::detail::edge_list_storage::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 204 · function

```
void boost::graph::detail::edge_list_storage::push_back(Edge e)
```

Передаёт управление value.push_back с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает value.push_back(e)
```

<a id="sym-1663626"></a>

## boost::graph::detail::edge_list_storage::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 206 · function

```
void boost::graph::detail::edge_list_storage::push_front(Edge e)
```

Передаёт управление value.push_front с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает value.push_front(e)
```

<a id="sym-1663627"></a>

## boost::graph::detail::edge_list_storage::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 208 · function

```
void boost::graph::detail::edge_list_storage::reverse()
```

Передаёт управление value.reverse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает value.reverse()
```

<a id="sym-1663628"></a>

## boost::graph::detail::edge_list_storage::concat_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 210 · function

```
void boost::graph::detail::edge_list_storage::concat_front(edge_list_storage<std_list,Edge> other)
```

AST · строки 210–213

```
212 Вызывает value.splice(value.begin(), other.value)
```

<a id="sym-1663629"></a>

## boost::graph::detail::edge_list_storage::concat_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 215 · function

```
void boost::graph::detail::edge_list_storage::concat_back(edge_list_storage<std_list,Edge> other)
```

AST · строки 215–218

```
217 Вызывает value.splice(value.end(), other.value)
```

<a id="sym-1663630"></a>

## boost::graph::detail::edge_list_storage::get_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 221 · function

```
void boost::graph::detail::edge_list_storage::get_list(OutputIterator out)
```

AST · строки 221–224

```
223 Вызывает std::copy(value.begin(), value.end(), out)
```

<a id="sym-1663631"></a>

## boost::graph::detail::face_handle_impl::face_handle_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 237 · function

```
boost::graph::detail::face_handle_impl::face_handle_impl()
```

AST · строки 237–245

```
238 Инициализирует — : cached_first_vertex(graph_traits< Graph >::null_vertex()) , cached_second_vertex(graph_traits< Graph >::null_vertex()) , true_first_vertex(graph_traits< Graph >::null_vertex()) , true_second_vertex(graph_traits< Graph >::null_vertex()) , anchor(graph_traits< Graph >::null_vertex())
244 Вызывает initialize_old_vertices_dispatch(StoreOldHandlesPolicy())
```

<a id="sym-1663632"></a>

## boost::graph::detail::face_handle_impl::initialize_old_vertices_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 247 · function

```
void boost::graph::detail::face_handle_impl::initialize_old_vertices_dispatch(store_old_handles)
```

AST · строки 247–252

```
249 Записывает в old_handles.first_vertex значение graph_traits< Graph >::null_vertex()
250 Записывает в old_handles.second_vertex значение graph_traits< Graph >::null_vertex()
```

<a id="sym-1663633"></a>

## boost::graph::detail::face_handle_impl::initialize_old_vertices_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 254 · function

```
void boost::graph::detail::face_handle_impl::initialize_old_vertices_dispatch(no_old_handles)
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1663634"></a>

## boost::graph::detail::face_handle::face_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 284 · function

```
boost::graph::detail::face_handle::face_handle(vertex_t anchor=graph_traits<Graph>::null_vertex ())
```

AST · строки 284–288

```
285 Инициализирует — : pimpl(new impl_t())
287 Записывает в pimpl->anchor значение anchor
```

<a id="sym-1663635"></a>

## boost::graph::detail::face_handle::face_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 290 · function

```
boost::graph::detail::face_handle::face_handle(vertex_t anchor,edge_t initial_edge,const Graph & g)
```

AST · строки 290–306

```
291 Инициализирует — : pimpl(new impl_t())
293 Объявляет — vertex_t s(source(initial_edge, g));
294 Объявляет — vertex_t t(target(initial_edge, g));
295 Объявляет — vertex_t other_vertex = s == anchor ? t : s;
296 Записывает в pimpl->anchor значение anchor
297 Записывает в pimpl->cached_first_edge значение initial_edge
298 Записывает в pimpl->cached_second_edge значение initial_edge
299 Записывает в pimpl->cached_first_vertex значение other_vertex
300 Записывает в pimpl->cached_second_vertex значение other_vertex
301 Записывает в pimpl->true_first_vertex значение other_vertex
302 Записывает в pimpl->true_second_vertex значение other_vertex
304 Вызывает pimpl->edge_list.push_back(initial_edge)
305 Вызывает store_old_face_handles_dispatch(StoreOldHandlesPolicy())
```

<a id="sym-1663636"></a>

## boost::graph::detail::face_handle::push_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 310 · function

```
void boost::graph::detail::face_handle::push_first(edge_t e,const Graph & g)
```

AST · строки 310–317

```
312 Вызывает pimpl->edge_list.push_front(e)
313 Записывает в pimpl->cached_first_vertex значение pimpl->true_first_vertex = source(e, g) == pimpl->anchor ? target(e, g) : source(e, g)
316 Записывает в pimpl->cached_first_edge значение e
```

<a id="sym-1663637"></a>

## boost::graph::detail::face_handle::push_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 319 · function

```
void boost::graph::detail::face_handle::push_second(edge_t e,const Graph & g)
```

AST · строки 319–326

```
321 Вызывает pimpl->edge_list.push_back(e)
322 Записывает в pimpl->cached_second_vertex значение pimpl->true_second_vertex = source(e, g) == pimpl->anchor ? target(e, g) : source(e, g)
325 Записывает в pimpl->cached_second_edge значение e
```

<a id="sym-1663638"></a>

## boost::graph::detail::face_handle::store_old_face_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 328 · function

```
void boost::graph::detail::face_handle::store_old_face_handles()
```

AST · строки 328–331

```
330 Вызывает store_old_face_handles_dispatch(StoreOldHandlesPolicy())
```

<a id="sym-1663639"></a>

## boost::graph::detail::face_handle::first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 333 · function

```
vertex_t boost::graph::detail::face_handle::first_vertex() const
```

AST · строки 333–336

```
335 Возвращает pimpl->cached_first_vertex
```

<a id="sym-1663640"></a>

## boost::graph::detail::face_handle::second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 338 · function

```
vertex_t boost::graph::detail::face_handle::second_vertex() const
```

AST · строки 338–341

```
340 Возвращает pimpl->cached_second_vertex
```

<a id="sym-1663641"></a>

## boost::graph::detail::face_handle::true_first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 343 · function

```
vertex_t boost::graph::detail::face_handle::true_first_vertex() const
```

AST · строки 343–346

```
345 Возвращает pimpl->true_first_vertex
```

<a id="sym-1663642"></a>

## boost::graph::detail::face_handle::true_second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 348 · function

```
vertex_t boost::graph::detail::face_handle::true_second_vertex() const
```

AST · строки 348–351

```
350 Возвращает pimpl->true_second_vertex
```

<a id="sym-1663643"></a>

## boost::graph::detail::face_handle::old_first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 353 · function

```
vertex_t boost::graph::detail::face_handle::old_first_vertex() const
```

AST · строки 353–356

```
355 Возвращает pimpl->old_handles.first_vertex
```

<a id="sym-1663644"></a>

## boost::graph::detail::face_handle::old_second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 358 · function

```
vertex_t boost::graph::detail::face_handle::old_second_vertex() const
```

AST · строки 358–361

```
360 Возвращает pimpl->old_handles.second_vertex
```

<a id="sym-1663645"></a>

## boost::graph::detail::face_handle::old_first_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 363 · function

```
edge_t boost::graph::detail::face_handle::old_first_edge() const
```

AST · строки 363–366

```
365 Возвращает pimpl->old_handles.first_edge
```

<a id="sym-1663646"></a>

## boost::graph::detail::face_handle::old_second_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 368 · function

```
edge_t boost::graph::detail::face_handle::old_second_edge() const
```

AST · строки 368–371

```
370 Возвращает pimpl->old_handles.second_edge
```

<a id="sym-1663647"></a>

## boost::graph::detail::face_handle::first_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 373 · function

```
edge_t boost::graph::detail::face_handle::first_edge() const
```

AST · строки 373–376

```
375 Возвращает pimpl->cached_first_edge
```

<a id="sym-1663648"></a>

## boost::graph::detail::face_handle::second_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 378 · function

```
edge_t boost::graph::detail::face_handle::second_edge() const
```

AST · строки 378–381

```
380 Возвращает pimpl->cached_second_edge
```

<a id="sym-1663649"></a>

## boost::graph::detail::face_handle::get_anchor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 383 · function

```
vertex_t boost::graph::detail::face_handle::get_anchor() const
```

AST · строки 383–383

```
383 Возвращает pimpl->anchor
```

<a id="sym-1663650"></a>

## boost::graph::detail::face_handle::glue_first_to_second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 385 · function

```
void boost::graph::detail::face_handle::glue_first_to_second(face_handle<Graph,StoreOldHandlesPolicy,StoreEmbeddingPolicy> & bottom)
```

AST · строки 385–392

```
388 Вызывает pimpl->edge_list.concat_front(bottom.pimpl->edge_list)
389 Записывает в pimpl->true_first_vertex значение bottom.pimpl->true_first_vertex
390 Записывает в pimpl->cached_first_vertex значение bottom.pimpl->cached_first_vertex
391 Записывает в pimpl->cached_first_edge значение bottom.pimpl->cached_first_edge
```

<a id="sym-1663651"></a>

## boost::graph::detail::face_handle::glue_second_to_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 394 · function

```
void boost::graph::detail::face_handle::glue_second_to_first(face_handle<Graph,StoreOldHandlesPolicy,StoreEmbeddingPolicy> & bottom)
```

AST · строки 394–402

```
397 Вызывает pimpl->edge_list.concat_back(bottom.pimpl->edge_list)
398 Записывает в pimpl->true_second_vertex значение bottom.pimpl->true_second_vertex
399 Записывает в pimpl->cached_second_vertex значение bottom.pimpl->cached_second_vertex
401 Записывает в pimpl->cached_second_edge значение bottom.pimpl->cached_second_edge
```

<a id="sym-1663652"></a>

## boost::graph::detail::face_handle::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 404 · function

```
void boost::graph::detail::face_handle::flip()
```

AST · строки 404–411

```
406 Вызывает pimpl->edge_list.reverse()
407 Вызывает std::swap(pimpl->true_first_vertex, pimpl->true_second_vertex)
408 Вызывает std::swap( pimpl->cached_first_vertex, pimpl->cached_second_vertex)
410 Вызывает std::swap(pimpl->cached_first_edge, pimpl->cached_second_edge)
```

<a id="sym-1663653"></a>

## boost::graph::detail::face_handle::get_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 414 · function

```
void boost::graph::detail::face_handle::get_list(OutputIterator o_itr)
```

Передаёт управление pimpl->edge_list.get_list с аргументами o_itr. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает pimpl->edge_list.get_list(o_itr)
```

<a id="sym-1663654"></a>

## boost::graph::detail::face_handle::reset_vertex_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 419 · function

```
void boost::graph::detail::face_handle::reset_vertex_cache()
```

AST · строки 419–423

```
421 Записывает в pimpl->cached_first_vertex значение pimpl->true_first_vertex
422 Записывает в pimpl->cached_second_vertex значение pimpl->true_second_vertex
```

<a id="sym-1663655"></a>

## boost::graph::detail::face_handle::set_first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 425 · function

```
void boost::graph::detail::face_handle::set_first_vertex(vertex_t v)
```

Выполняет присваивание pimpl->cached_first_vertex из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в pimpl->cached_first_vertex значение v
```

<a id="sym-1663656"></a>

## boost::graph::detail::face_handle::set_second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 430 · function

```
void boost::graph::detail::face_handle::set_second_vertex(vertex_t v)
```

Выполняет присваивание pimpl->cached_second_vertex из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в pimpl->cached_second_vertex значение v
```

<a id="sym-1663657"></a>

## boost::graph::detail::face_handle::store_old_face_handles_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 436 · function

```
void boost::graph::detail::face_handle::store_old_face_handles_dispatch(store_old_handles)
```

AST · строки 436–442

```
438 Записывает в pimpl->old_handles.first_vertex значение pimpl->true_first_vertex
439 Записывает в pimpl->old_handles.second_vertex значение pimpl->true_second_vertex
440 Записывает в pimpl->old_handles.first_edge значение pimpl->cached_first_edge
441 Записывает в pimpl->old_handles.second_edge значение pimpl->cached_second_edge
```

<a id="sym-1663658"></a>

## boost::graph::detail::face_handle::store_old_face_handles_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_handles.hpp, строка 444 · function

```
void boost::graph::detail::face_handle::store_old_face_handles_dispatch(no_old_handles)
```

AST · строки 444–444

```
444 Пустое тело функции.
```

<a id="sym-1663659"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 102 · function

```
boost::face_iterator::face_iterator()
```

AST · строки 102–106

```
103 Инициализирует — : m_lead(graph_traits< Graph >::null_vertex()) , m_follow(graph_traits< Graph >::null_vertex())
105 Пустое тело функции.
```

<a id="sym-1663660"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 109 · function

```
boost::face_iterator::face_iterator(face_handle_t anchor_handle,FaceHandlesMap face_handles,TraversalSubType traversal_type)
```

AST · строки 109–114

```
111 Инициализирует — : m_follow(anchor_handle.get_anchor()), m_face_handles(face_handles)
113 Вызывает set_lead_dispatch(anchor_handle, traversal_type)
```

<a id="sym-1663661"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 117 · function

```
boost::face_iterator::face_iterator(vertex_t anchor,FaceHandlesMap face_handles,TraversalSubType traversal_type)
```

AST · строки 117–122

```
119 Инициализирует — : m_follow(anchor), m_face_handles(face_handles)
121 Вызывает set_lead_dispatch(m_face_handles[anchor], traversal_type)
```

<a id="sym-1663662"></a>

## boost::face_iterator::get_first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 127 · function

```
vertex_t boost::face_iterator::get_first_vertex(face_handle_t anchor_handle,current_iteration)
```

Возвращает результат anchor_handle.first_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–131

```
130 Возвращает anchor_handle.first_vertex()
```

<a id="sym-1663663"></a>

## boost::face_iterator::get_second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 133 · function

```
vertex_t boost::face_iterator::get_second_vertex(face_handle_t anchor_handle,current_iteration)
```

Возвращает результат anchor_handle.second_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–137

```
136 Возвращает anchor_handle.second_vertex()
```

<a id="sym-1663664"></a>

## boost::face_iterator::get_first_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 139 · function

```
vertex_t boost::face_iterator::get_first_vertex(face_handle_t anchor_handle,previous_iteration)
```

Возвращает результат anchor_handle.old_first_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
142 Возвращает anchor_handle.old_first_vertex()
```

<a id="sym-1663665"></a>

## boost::face_iterator::get_second_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 145 · function

```
vertex_t boost::face_iterator::get_second_vertex(face_handle_t anchor_handle,previous_iteration)
```

Возвращает результат anchor_handle.old_second_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–149

```
148 Возвращает anchor_handle.old_second_vertex()
```

<a id="sym-1663666"></a>

## boost::face_iterator::set_lead_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 151 · function

```
void boost::face_iterator::set_lead_dispatch(face_handle_t anchor_handle,first_side)
```

AST · строки 151–155

```
153 Записывает в m_lead значение get_first_vertex(anchor_handle, Time())
154 Вызывает set_edge_to_first_dispatch(anchor_handle, ValueType(), Time())
```

<a id="sym-1663667"></a>

## boost::face_iterator::set_lead_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 157 · function

```
void boost::face_iterator::set_lead_dispatch(face_handle_t anchor_handle,second_side)
```

AST · строки 157–161

```
159 Записывает в m_lead значение get_second_vertex(anchor_handle, Time())
160 Вызывает set_edge_to_second_dispatch(anchor_handle, ValueType(), Time())
```

<a id="sym-1663668"></a>

## boost::face_iterator::set_edge_to_first_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 163 · function

```
void boost::face_iterator::set_edge_to_first_dispatch(face_handle_t anchor_handle,edge_t,current_iteration)
```

AST · строки 163–167

```
166 Записывает в m_edge.value значение anchor_handle.first_edge()
```

<a id="sym-1663669"></a>

## boost::face_iterator::set_edge_to_second_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 169 · function

```
void boost::face_iterator::set_edge_to_second_dispatch(face_handle_t anchor_handle,edge_t,current_iteration)
```

AST · строки 169–173

```
172 Записывает в m_edge.value значение anchor_handle.second_edge()
```

<a id="sym-1663670"></a>

## boost::face_iterator::set_edge_to_first_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 175 · function

```
void boost::face_iterator::set_edge_to_first_dispatch(face_handle_t anchor_handle,edge_t,previous_iteration)
```

AST · строки 175–179

```
178 Записывает в m_edge.value значение anchor_handle.old_first_edge()
```

<a id="sym-1663671"></a>

## boost::face_iterator::set_edge_to_second_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 181 · function

```
void boost::face_iterator::set_edge_to_second_dispatch(face_handle_t anchor_handle,edge_t,previous_iteration)
```

AST · строки 181–185

```
184 Записывает в m_edge.value значение anchor_handle.old_second_edge()
```

<a id="sym-1663672"></a>

## boost::face_iterator::set_edge_to_first_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 188 · function

```
void boost::face_iterator::set_edge_to_first_dispatch(face_handle_t,vertex_t,T)
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1663673"></a>

## boost::face_iterator::set_edge_to_second_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 193 · function

```
void boost::face_iterator::set_edge_to_second_dispatch(face_handle_t,vertex_t,T)
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-1663674"></a>

## boost::face_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 197 · function

```
void boost::face_iterator::increment()
```

AST · строки 197–216

```
199 Объявляет — face_handle_t curr_face_handle(m_face_handles[m_lead]);
200 Объявляет — vertex_t first = get_first_vertex(curr_face_handle, Time());
201 Объявляет — vertex_t second = get_second_vertex(curr_face_handle, Time());
202 Если (first == m_follow)
204   Записывает в m_follow значение m_lead
205   Вызывает set_edge_to_second_dispatch(curr_face_handle, ValueType(), Time())
206   Записывает в m_lead значение second
208 Иначе
208   Если (second == m_follow)
210     Записывает в m_follow значение m_lead
211     Вызывает set_edge_to_first_dispatch(curr_face_handle, ValueType(), Time())
212     Записывает в m_lead значение first
214   Иначе
215     Записывает в m_lead значение m_follow = graph_traits< Graph >::null_vertex()
```

<a id="sym-1663675"></a>

## boost::face_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 218 · function

```
bool boost::face_iterator::equal(self const & other) const
```

AST · строки 218–221

```
220 Возвращает m_lead == other.m_lead && m_follow == other.m_follow
```

<a id="sym-1663676"></a>

## boost::face_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 223 · function

```
ValueType boost::face_iterator::dereference() const
```

AST · строки 223–226

```
225 Возвращает dereference_dispatch(VisitorType(), ValueType())
```

<a id="sym-1663677"></a>

## boost::face_iterator::dereference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 228 · function

```
ValueType boost::face_iterator::dereference_dispatch(lead_visitor,vertex_t) const
```

AST · строки 228–231

```
230 Возвращает m_lead
```

<a id="sym-1663678"></a>

## boost::face_iterator::dereference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 233 · function

```
ValueType boost::face_iterator::dereference_dispatch(follow_visitor,vertex_t) const
```

AST · строки 233–236

```
235 Возвращает m_follow
```

<a id="sym-1663679"></a>

## boost::face_iterator::dereference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 238 · function

```
ValueType boost::face_iterator::dereference_dispatch(lead_visitor,edge_t) const
```

AST · строки 238–241

```
240 Возвращает m_edge.value
```

<a id="sym-1663680"></a>

## boost::face_iterator::dereference_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 243 · function

```
ValueType boost::face_iterator::dereference_dispatch(follow_visitor,edge_t) const
```

AST · строки 243–246

```
245 Возвращает m_edge.value
```

<a id="sym-1663681"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 269 · function

```
boost::face_iterator::face_iterator()
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1663682"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 271 · function

```
boost::face_iterator::face_iterator(face_handle_t anchor_handle,FaceHandlesMap face_handles)
```

AST · строки 271–277

```
272 Инициализирует — : first_itr(anchor_handle, face_handles, first_side()) , second_itr(anchor_handle, face_handles, second_side()) , first_is_active(true) , first_increment(true)
276 Пустое тело функции.
```

<a id="sym-1663683"></a>

## boost::face_iterator::face_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 279 · function

```
boost::face_iterator::face_iterator(vertex_t anchor,FaceHandlesMap face_handles)
```

AST · строки 279–285

```
280 Инициализирует — : first_itr(face_handles[anchor], face_handles, first_side()) , second_itr(face_handles[anchor], face_handles, second_side()) , first_is_active(true) , first_increment(true)
284 Пустое тело функции.
```

<a id="sym-1663684"></a>

## boost::face_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 294 · function

```
void boost::face_iterator::increment()
```

AST · строки 294–307

```
296 Если (first_increment)
298   Операция — ++first_itr
299   Операция — ++second_itr
300   Записывает в first_increment значение false
302 Иначе
302   Если (first_is_active)
303     Операция — ++first_itr
304   Иначе
305     Операция — ++second_itr
306 Записывает в first_is_active значение !first_is_active
```

<a id="sym-1663685"></a>

## boost::face_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 309 · function

```
bool boost::face_iterator::equal(self const & other) const
```

AST · строки 309–316

```
315 Возвращает (first_itr == other.first_itr || second_itr == other.second_itr)
```

<a id="sym-1663686"></a>

## boost::face_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_detail/face_iterators.hpp, строка 318 · function

```
ValueType boost::face_iterator::dereference() const
```

AST · строки 318–321

```
320 Возвращает first_is_active ? *first_itr : *second_itr
```

<a id="sym-1663687"></a>

## boost::planar_face_traversal_visitor::begin_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 24 · function

```
void boost::planar_face_traversal_visitor::begin_traversal()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1663688"></a>

## boost::planar_face_traversal_visitor::begin_face

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 26 · function

```
void boost::planar_face_traversal_visitor::begin_face()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1663689"></a>

## boost::planar_face_traversal_visitor::next_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 28 · function

```
void boost::planar_face_traversal_visitor::next_edge(Edge)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1663690"></a>

## boost::planar_face_traversal_visitor::next_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 30 · function

```
void boost::planar_face_traversal_visitor::next_vertex(Vertex)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1663691"></a>

## boost::planar_face_traversal_visitor::end_face

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 32 · function

```
void boost::planar_face_traversal_visitor::end_face()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1663692"></a>

## boost::planar_face_traversal_visitor::end_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 34 · function

```
void boost::planar_face_traversal_visitor::end_traversal()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1663693"></a>

## boost::planar_face_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 39 · function

```
void boost::planar_face_traversal(const Graph & g,PlanarEmbedding embedding,Visitor & visitor,EdgeIndexMap em)
```

AST · строки 39–167

```
42 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_t;
43 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_t;
44 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator_t;
45 Операция — typedef typename graph_traits< Graph >::edge_iterator edge_iterator_t;
46 Операция — typedef typename property_traits< PlanarEmbedding >::value_type embedding_value_t;
48 Операция — typedef typename embedding_value_t::const_iterator embedding_iterator_t;
50 Операция — typedef typename std::vector< std::set< vertex_t > > distinguished_edge_storage_t;
52 Операция — typedef typename std::vector< std::map< vertex_t, edge_t > > distinguished_edge_to_edge_storage_t;
55 Операция — typedef typename boost::iterator_property_map< typename distinguished_edge_storage_t::iterator, EdgeIndexMap > distinguished_edge_map_t;
59 Операция — typedef typename boost::iterator_property_map< typename distinguished_edge_to_edge_storage_t::iterator, EdgeIndexMap > distinguished_edge_to_edge_map_t;
63 Объявляет — distinguished_edge_storage_t visited_vector(num_edges(g));
64 Объявляет — distinguished_edge_to_edge_storage_t next_edge_vector(num_edges(g));
66 Объявляет — distinguished_edge_map_t visited(visited_vector.begin(), em);
67 Объявляет — distinguished_edge_to_edge_map_t next_edge(next_edge_vector.begin(), em);
69 Объявляет — vertex_iterator_t vi, vi_end;
70 Объявляет — typename std::vector< edge_t >::iterator ei, ei_end;
71 Объявляет — edge_iterator_t fi, fi_end;
72 Объявляет — embedding_iterator_t pi, pi_begin, pi_end;
74 Вызывает visitor.begin_traversal()
80 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
82   Объявляет — vertex_t v(*vi);
83   Записывает в pi_begin значение embedding[v].begin()
84   Записывает в pi_end значение embedding[v].end()
85   Цикл — for (pi = pi_begin; pi != pi_end; ++pi)
87     Объявляет — edge_t e(*pi);
88     Объявляет — std::map< vertex_t, edge_t > m = get(next_edge, e);
89     Записывает в m[v] значение boost::next(pi) == pi_end ? *pi_begin : *boost::next(pi)
90     Вызывает put(next_edge, e, m)
100 Объявляет — std::vector< edge_t > self_loops;
101 Объявляет — std::vector< edge_t > edges_cache;
102 Объявляет — std::vector< vertex_t > vertices_in_edge;
104 Цикл — for (boost::tie(fi, fi_end) = edges(g); fi != fi_end; ++fi)
106   Объявляет — edge_t e(*fi);
107   Вызывает edges_cache.push_back(e)
108   Если (source(e, g) == target(e, g))
109     Вызывает self_loops.push_back(e)
113 Записывает в ei_end значение edges_cache.end()
114 Цикл — for (ei = edges_cache.begin(); ei != ei_end; ++ei)
117   Объявляет — edge_t e(*ei);
118   Вызывает vertices_in_edge.clear()
119   Вызывает vertices_in_edge.push_back(source(e, g))
120   Вызывает vertices_in_edge.push_back(target(e, g))
122   Объявляет — typename std::vector< vertex_t >::iterator vi, vi_end;
123   Записывает в vi_end значение vertices_in_edge.end()
126   Цикл — for (vi = vertices_in_edge.begin(); vi != vi_end; ++vi)
129     Объявляет — vertex_t v(*vi);
130     Объявляет — std::set< vertex_t > e_visited = get(visited, e);
131     Объявляет — typename std::set< vertex_t >::iterator e_visited_found = e_visited.find(v);
134     Если (e_visited_found == e_visited.end())
135       Вызывает visitor.begin_face()
137     Цикл с условием — while (e_visited.find(v) == e_visited.end())
139       Вызывает visitor.next_vertex(v)
140       Вызывает visitor.next_edge(e)
141       Вызывает e_visited.insert(v)
142       Вызывает put(visited, e, e_visited)
143       Записывает в v значение source(e, g) == v ? target(e, g) : source(e, g)
144       Записывает в e значение get(next_edge, e)[v]
145       Записывает в e_visited значение get(visited, e)
148     Если (e_visited_found == e_visited.end())
149       Вызывает visitor.end_face()
157 Записывает в ei_end значение self_loops.end()
158 Цикл — for (ei = self_loops.begin(); ei != ei_end; ++ei)
160   Вызывает visitor.begin_face()
161   Вызывает visitor.next_edge(*ei)
162   Вызывает visitor.next_vertex(source(*ei, g))
163   Вызывает visitor.end_face()
166 Вызывает visitor.end_traversal()
```

<a id="sym-1663694"></a>

## boost::planar_face_traversal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/planar_face_traversal.hpp, строка 170 · function

```
void boost::planar_face_traversal(const Graph & g,PlanarEmbedding embedding,Visitor & visitor)
```

AST · строки 170–174

```
173 Вызывает planar_face_traversal(g, embedding, visitor, get(edge_index, g))
```

<a id="sym-1663695"></a>

## boost::out_directed_plod_iterator::out_directed_plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 33 · function

```
boost::out_directed_plod_iterator::out_directed_plod_iterator()
```

AST · строки 33–33

```
33 Инициализирует — : gen(0), at_end(true)
33 Пустое тело функции.
```

<a id="sym-1663696"></a>

## boost::out_directed_plod_iterator::out_directed_plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 35 · function

```
boost::out_directed_plod_iterator::out_directed_plod_iterator(RandomGenerator & gen,std::size_t n,double alpha,double beta,bool allow_self_loops)
```

AST · строки 35–51

```
37 Инициализирует — : gen(&gen) , n(n) , alpha(alpha) , beta(beta) , allow_self_loops(allow_self_loops) , at_end(false) , degree(0) , current(0, 0)
46 Объявляет — using std::pow;
48 Объявляет — uniform_int< std::size_t > x(0, n - 1);
49 Объявляет — std::size_t xv = x(gen);
50 Записывает в degree значение (xv == 0 ? 0 : std::size_t(beta * pow(xv, -alpha)))
```

<a id="sym-1663697"></a>

## boost::out_directed_plod_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 53 · function

```
reference boost::out_directed_plod_iterator::operator *() const
```

AST · строки 53–53

```
53 Возвращает current
```

<a id="sym-1663698"></a>

## boost::out_directed_plod_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 54 · function

```
pointer boost::out_directed_plod_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 54–54

```
54 Возвращает &current
```

<a id="sym-1663699"></a>

## boost::out_directed_plod_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 56 · function

```
out_directed_plod_iterator & boost::out_directed_plod_iterator::operator ++()
```

Границы Ctags · строки 56–85

```
58 Объявляет — using std::pow;
60 Объявляет — uniform_int< std::size_t > x(0, n - 1);
64 Цикл с условием — while (degree == 0)
68   Если (++current.first >= n)
70     Записывает в at_end значение true
71     Возвращает *this
74   Объявляет — std::size_t xv = x(*gen);
75   Записывает в degree значение (xv == 0 ? 0 : std::size_t(beta * pow(xv, -alpha)))
78 Тело цикла — do
80   Записывает в current.second значение x(*gen)
78 Условие продолжения — (current.first == current.second && !allow_self_loops)
82 Операция — --degree
84 Возвращает *this
```

<a id="sym-1663700"></a>

## boost::out_directed_plod_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 87 · function

```
out_directed_plod_iterator boost::out_directed_plod_iterator::operator ++(int)
```

AST · строки 87–92

```
89 Объявляет — out_directed_plod_iterator temp(*this);
90 Операция — ++(*this)
91 Возвращает temp
```

<a id="sym-1663701"></a>

## boost::out_directed_plod_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 94 · function

```
bool boost::out_directed_plod_iterator::operator ==(const out_directed_plod_iterator & other) const
```

Результат определяет оператор == для левого операнда at_end и правого операнда other.at_end.

AST · строки 94–97

```
96 Возвращает at_end == other.at_end
```

<a id="sym-1663702"></a>

## boost::out_directed_plod_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 99 · function

```
bool boost::out_directed_plod_iterator::operator !=(const out_directed_plod_iterator & other) const
```

AST · строки 99–102

```
101 Возвращает !(*this == other)
```

<a id="sym-1663703"></a>

## boost::undirected_plod_iterator::undirected_plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 126 · function

```
boost::undirected_plod_iterator::undirected_plod_iterator()
```

AST · строки 126–129

```
127 Инициализирует — : gen(0), out_degrees(), degrees_left(0), allow_self_loops(false)
128 Пустое тело функции.
```

<a id="sym-1663704"></a>

## boost::undirected_plod_iterator::undirected_plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 131 · function

```
boost::undirected_plod_iterator::undirected_plod_iterator(RandomGenerator & gen,std::size_t n,double alpha,double beta,bool allow_self_loops=false)
```

AST · строки 131–156

```
133 Инициализирует — : gen(&gen) , n(n) , out_degrees(new out_degrees_t) , degrees_left(0) , allow_self_loops(allow_self_loops)
139 Объявляет — using std::pow;
141 Объявляет — uniform_int< std::size_t > x(0, n - 1);
142 Цикл — for (std::size_t i = 0; i != n; ++i)
144   Объявляет — std::size_t xv = x(gen);
145   Объявляет — std::size_t degree = (xv == 0 ? 0 : std::size_t(beta * pow(xv, -alpha)));
147   Если (degree == 0)
148     Записывает в degree значение 1
149   Иначе
149     Если (degree >= n)
150       Записывает в degree значение n - 1
151   Вызывает out_degrees->push_back(std::make_pair(i, degree))
152   Обновляет degrees_left операцией += с degree
155 Вызывает next()
```

<a id="sym-1663705"></a>

## boost::undirected_plod_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 158 · function

```
reference boost::undirected_plod_iterator::operator *() const
```

AST · строки 158–158

```
158 Возвращает current
```

<a id="sym-1663706"></a>

## boost::undirected_plod_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 159 · function

```
pointer boost::undirected_plod_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 159–159

```
159 Возвращает &current
```

<a id="sym-1663707"></a>

## boost::undirected_plod_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 161 · function

```
undirected_plod_iterator & boost::undirected_plod_iterator::operator ++()
```

Границы Ctags · строки 161–165

```
163 Вызывает next()
164 Возвращает *this
```

<a id="sym-1663708"></a>

## boost::undirected_plod_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 167 · function

```
undirected_plod_iterator boost::undirected_plod_iterator::operator ++(int)
```

AST · строки 167–172

```
169 Объявляет — undirected_plod_iterator temp(*this);
170 Операция — ++(*this)
171 Возвращает temp
```

<a id="sym-1663709"></a>

## boost::undirected_plod_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 174 · function

```
bool boost::undirected_plod_iterator::operator ==(const undirected_plod_iterator & other) const
```

Результат определяет оператор == для левого операнда degrees_left и правого операнда other.degrees_left.

AST · строки 174–177

```
176 Возвращает degrees_left == other.degrees_left
```

<a id="sym-1663710"></a>

## boost::undirected_plod_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 179 · function

```
bool boost::undirected_plod_iterator::operator !=(const undirected_plod_iterator & other) const
```

AST · строки 179–182

```
181 Возвращает !(*this == other)
```

<a id="sym-1663711"></a>

## boost::undirected_plod_iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 185 · function

```
void boost::undirected_plod_iterator::next()
```

AST · строки 185–239

```
187 Объявляет — std::size_t source, target;
188 Цикл с условием — while (true)
193   Если (out_degrees->size() < 2)
195     Объявляет — uniform_int< std::size_t > x(0, n - 1);
196     Записывает в current.first значение x(*gen)
197     Тело цикла — do
199       Записывает в current.second значение x(*gen)
197     Условие продолжения — (current.first == current.second && !allow_self_loops)
201     Записывает в degrees_left значение 0
202     Вызывает out_degrees->clear()
203     Завершает вызов без значения
206   Объявляет — uniform_int< std::size_t > x(0, out_degrees->size() - 1);
209   Записывает в source значение x(*gen)
210   Если ((*out_degrees)[source].second == 0)
212     Записывает в (*out_degrees)[source] значение out_degrees->back()
213     Вызывает out_degrees->pop_back()
214     Переходит к следующей итерации — continue;
218   Записывает в target значение x(*gen)
219   Если ((*out_degrees)[target].second == 0)
221     Записывает в (*out_degrees)[target] значение out_degrees->back()
222     Вызывает out_degrees->pop_back()
223     Переходит к следующей итерации — continue;
225   Иначе
225     Если (source != target || (allow_self_loops && (*out_degrees)[source].second > 2))
228       Выходит из ближайшего цикла или switch — break;
233 Операция — --(*out_degrees)[source].second
234 Операция — --degrees_left
235 Операция — --(*out_degrees)[target].second
236 Операция — --degrees_left
237 Записывает в current.first значение (*out_degrees)[source].first
238 Записывает в current.second значение (*out_degrees)[target].first
```

<a id="sym-1663712"></a>

## boost::plod_iterator::plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 264 · function

```
boost::plod_iterator::plod_iterator()
```

AST · строки 264–264

```
264 Инициализирует — : inherited()
264 Пустое тело функции.
```

<a id="sym-1663713"></a>

## boost::plod_iterator::plod_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/plod_generator.hpp, строка 266 · function

```
boost::plod_iterator::plod_iterator(RandomGenerator & gen,std::size_t n,double alpha,double beta,bool allow_self_loops=false)
```

AST · строки 266–270

```
268 Инициализирует — : inherited(gen, n, alpha, beta, allow_self_loops)
269 Пустое тело функции.
```

<a id="sym-1663714"></a>

## boost::graph::point_traits::dimensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/point_traits.hpp, строка 25 · prototype

```
std::size_t boost::graph::point_traits::dimensions(const Point & point)
```

Комментарий исходника

```
The number of dimensions in the point
```

<a id="sym-1663715"></a>

## boost::detail::_project2nd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/prim_minimum_spanning_tree.hpp, строка 25 · function

```
V boost::detail::_project2nd::operator ()(U,V v) const
```

AST · строки 25–25

```
25 Возвращает v
```

<a id="sym-1663716"></a>

## boost::detail::prim_mst_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/prim_minimum_spanning_tree.hpp, строка 36 · function

```
void boost::detail::prim_mst_impl(const Graph & G,typename graph_traits<Graph>::vertex_descriptor s,const bgl_named_params<P,T,R> & params,Weight)
```

AST · строки 36–45

```
40 Операция — typedef typename property_traits< Weight >::value_type W;
41 Объявляет — std::less< W > compare;
42 Объявляет — detail::_project2nd< W, W > combine;
43 Вызывает dijkstra_shortest_paths( G, s, params.distance_compare(compare).distance_combine(combine))
```

<a id="sym-1663717"></a>

## boost::prim_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/prim_minimum_spanning_tree.hpp, строка 50 · function

```
void boost::prim_minimum_spanning_tree(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,DijkstraVisitor vis)
```

AST · строки 50–60

```
55 Операция — typedef typename property_traits< WeightMap >::value_type W;
56 Объявляет — std::less< W > compare;
57 Объявляет — detail::_project2nd< W, W > combine;
58 Вызывает dijkstra_shortest_paths(g, s, predecessor, distance, weight, index_map, compare, combine, (std::numeric_limits< W >::max)(), 0, vis)
```

<a id="sym-1663718"></a>

## boost::prim_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/prim_minimum_spanning_tree.hpp, строка 64 · function

```
void boost::prim_minimum_spanning_tree(const VertexListGraph & g,PredecessorMap p_map,const bgl_named_params<P,T,R> & params)
```

AST · строки 64–71

```
67 Вызывает detail::prim_mst_impl(g, choose_param(get_param(params, root_vertex_t()), *vertices(g).first), params.predecessor_map(p_map), choose_const_pmap(get_param(params, edge_weight), g, edge_weight))
```

<a id="sym-1663719"></a>

## boost::prim_minimum_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/prim_minimum_spanning_tree.hpp, строка 74 · function

```
void boost::prim_minimum_spanning_tree(const VertexListGraph & g,PredecessorMap p_map)
```

AST · строки 74–80

```
77 Вызывает detail::prim_mst_impl(g, *vertices(g).first, predecessor_map(p_map).weight_map(get(edge_weight, g)), get(edge_weight, g))
```

<a id="sym-1663720"></a>

## boost::profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/profile.hpp, строка 23 · function

```
graph_traits<Graph>::vertices_size_type boost::profile(const Graph & g,VertexIndexMap index)
```

AST · строки 23–34

```
26 Объявляет — typename graph_traits< Graph >::vertices_size_type b = 0;
27 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
28 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
30   Обновляет b операцией += с ith_bandwidth(*i, g, index) + 1
33 Возвращает b
```

<a id="sym-1663721"></a>

## boost::profile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/profile.hpp, строка 37 · function

```
graph_traits<Graph>::vertices_size_type boost::profile(const Graph & g)
```

AST · строки 37–40

```
39 Возвращает profile(g, get(vertex_index, g))
```

<a id="sym-1663722"></a>

## boost::color_traits::white

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 44 · function

```
default_color_type boost::color_traits::white()
```

AST · строки 44–44

```
44 Возвращает white_color
```

<a id="sym-1663723"></a>

## boost::color_traits::gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 45 · function

```
default_color_type boost::color_traits::gray()
```

AST · строки 45–45

```
45 Возвращает gray_color
```

<a id="sym-1663724"></a>

## boost::color_traits::green

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 46 · function

```
default_color_type boost::color_traits::green()
```

AST · строки 46–46

```
46 Возвращает green_color
```

<a id="sym-1663725"></a>

## boost::color_traits::red

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 47 · function

```
default_color_type boost::color_traits::red()
```

AST · строки 47–47

```
47 Возвращает red_color
```

<a id="sym-1663726"></a>

## boost::color_traits::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 48 · function

```
default_color_type boost::color_traits::black()
```

AST · строки 48–48

```
48 Возвращает black_color
```

<a id="sym-1663727"></a>

## boost::white

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 52 · function

```
default_color_type boost::white(default_color_type)
```

AST · строки 52–52

```
52 Возвращает white_color
```

<a id="sym-1663728"></a>

## boost::gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 53 · function

```
default_color_type boost::gray(default_color_type)
```

AST · строки 53–53

```
53 Возвращает gray_color
```

<a id="sym-1663729"></a>

## boost::green

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 54 · function

```
default_color_type boost::green(default_color_type)
```

AST · строки 54–54

```
54 Возвращает green_color
```

<a id="sym-1663730"></a>

## boost::red

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 55 · function

```
default_color_type boost::red(default_color_type)
```

AST · строки 55–55

```
55 Возвращает red_color
```

<a id="sym-1663731"></a>

## boost::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 56 · function

```
default_color_type boost::black(default_color_type)
```

AST · строки 56–56

```
56 Возвращает black_color
```

<a id="sym-1663732"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 80 · prototype

```
boost::BOOST_INSTALL_PROPERTY(vertex,all)
```

[Одноимённые определения макроса](macros.md#macro-95)

Комментарий исходника

```
These three are defined in boost/pending/property.hpp
```

<a id="sym-1663733"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 81 · prototype

```
boost::BOOST_INSTALL_PROPERTY(edge,all)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1663734"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 82 · prototype

```
boost::BOOST_INSTALL_PROPERTY(graph,all)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1663735"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 83 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,index)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663736"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 84 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,index1)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663737"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 85 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,index2)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663738"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 86 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,root)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663739"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 87 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,index)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663740"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 88 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,name)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663741"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 89 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,weight)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663742"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 90 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,weight2)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663743"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 91 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,color)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663744"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 92 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,name)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663745"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 93 · prototype

```
boost::BOOST_DEF_PROPERTY(graph,name)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663746"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 94 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,distance)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663747"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 95 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,distance2)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663748"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 96 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,color)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663749"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 97 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,degree)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663750"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 98 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,in_degree)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663751"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 99 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,out_degree)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663752"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 100 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,current_degree)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663753"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 101 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,priority)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663754"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 102 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,discover_time)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663755"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 103 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,finish_time)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663756"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 104 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,predecessor)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663757"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 105 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,rank)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663758"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 106 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,centrality)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663759"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 107 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,lowpoint)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663760"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 108 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,potential)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663761"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 109 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,update)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663762"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 110 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,underlying)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663763"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 111 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,reverse)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663764"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 112 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,capacity)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663765"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 113 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,flow)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663766"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 114 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,residual_capacity)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663767"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 115 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,centrality)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663768"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 116 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,discover_time)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663769"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 117 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,update)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663770"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 118 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,finished)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663771"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 119 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,underlying)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663772"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 120 · prototype

```
boost::BOOST_DEF_PROPERTY(graph,visitor)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663773"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 124 · prototype

```
boost::BOOST_INSTALL_PROPERTY(graph,bundle)
```

[Одноимённые определения макроса](macros.md#macro-95)

Комментарий исходника

```
These tags are used for property bundles
These three are defined in boost/pending/property.hpp
```

<a id="sym-1663774"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 125 · prototype

```
boost::BOOST_INSTALL_PROPERTY(vertex,bundle)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1663775"></a>

## boost::BOOST_INSTALL_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 126 · prototype

```
boost::BOOST_INSTALL_PROPERTY(edge,bundle)
```

[Одноимённые определения макроса](macros.md#macro-95)

<a id="sym-1663776"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 130 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,global)
```

[Одноимённые определения макроса](macros.md#macro-67)

Комментарий исходника

```
These tags are used to denote the owners and local descriptors
for the vertices and edges of a distributed graph.
```

<a id="sym-1663777"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 131 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,owner)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663778"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 132 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,local)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663779"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 133 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,global)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663780"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 134 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,owner)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663781"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 135 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,local)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663782"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 136 · prototype

```
boost::BOOST_DEF_PROPERTY(vertex,local_index)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663783"></a>

## boost::BOOST_DEF_PROPERTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 137 · prototype

```
boost::BOOST_DEF_PROPERTY(edge,local_index)
```

[Одноимённые определения макроса](macros.md#macro-67)

<a id="sym-1663784"></a>

## boost::degree_property_map::degree_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 278 · function

```
boost::degree_property_map::degree_property_map(const Graph & g)
```

AST · строки 278–278

```
278 Инициализирует — : m_g(g)
278 Пустое тело функции.
```

<a id="sym-1663785"></a>

## boost::degree_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 279 · function

```
value_type boost::degree_property_map::operator [](const key_type & v) const
```

Возвращает результат degree с аргументами v, m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает degree(v, m_g)
```

<a id="sym-1663786"></a>

## boost::make_degree_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 285 · function

```
degree_property_map<Graph> boost::make_degree_map(const Graph & g)
```

AST · строки 285–288

```
287 Возвращает degree_property_map< Graph >(g)
```

<a id="sym-1663787"></a>

## boost::make_iterator_vertex_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 304 · function

```
boost::make_iterator_vertex_map(RandomAccessIterator iter,const PropertyGraph & g)
```

AST · строки 304–307

```
306 Возвращает make_iterator_property_map(iter, get(vertex_index, g))
```

<a id="sym-1663788"></a>

## boost::make_iterator_vertex_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 316 · function

```
iterator_property_map<RandomAccessIterator,identity_property_map,typename std::iterator_traits<RandomAccessIterator>::value_type,typename std::iterator_traits<RandomAccessIterator>::reference> boost::make_iterator_vertex_map(RandomAccessIterator iter)
```

AST · строки 316–319

```
318 Возвращает make_iterator_property_map(iter, identity_property_map())
```

<a id="sym-1663789"></a>

## boost::make_container_vertex_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 327 · function

```
iterator_property_map<typename RandomAccessContainer::iterator,typename property_map<PropertyGraph,vertex_index_t>::type,typename RandomAccessContainer::value_type,typename RandomAccessContainer::reference> boost::make_container_vertex_map(RandomAccessContainer & c,const PropertyGraph & g)
```

AST · строки 327–331

```
329 Вызывает BOOST_ASSERT(c.size() >= num_vertices(g))
330 Возвращает make_iterator_vertex_map(c.begin(), g)
```

<a id="sym-1663790"></a>

## boost::make_container_vertex_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 337 · function

```
iterator_property_map<typename RandomAccessContainer::iterator,identity_property_map,typename RandomAccessContainer::value_type,typename RandomAccessContainer::reference> boost::make_container_vertex_map(RandomAccessContainer & c)
```

AST · строки 337–340

```
339 Возвращает make_iterator_vertex_map(c.begin())
```

<a id="sym-1663791"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 346 · prototype

```
graph_property<Graph,graph_bundle_t>::type & boost::get_property(Graph & g,Tag)
```

Комментарий исходника

```
NOTE: These functions are declared, but never defined since they need to
be overloaded by graph implementations. However, we need them to be
declared for the functions below.
```

<a id="sym-1663792"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 350 · prototype

```
graph_property<Graph,graph_bundle_t>::type const & boost::get_property(Graph const & g,Tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1663793"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 357 · function

```
graph_property<Graph,graph_bundle_t>::type & boost::get_property(Graph & g)
```

Возвращает результат get_property с аргументами g, graph_bundle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–361

```
360 Возвращает get_property(g, graph_bundle)
```

<a id="sym-1663794"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/properties.hpp, строка 365 · function

```
graph_property<Graph,graph_bundle_t>::type const & boost::get_property(const Graph & g)
```

Возвращает результат get_property с аргументами g, graph_bundle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает get_property(g, graph_bundle)
```

<a id="sym-1663795"></a>

## boost::detail::get_property_iter_range_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 57 · function

```
graph_property_iter_range<Graph,Tag>::type boost::detail::get_property_iter_range_kind(Graph & graph,const Tag & tag,const vertex_property_tag &)
```

AST · строки 57–63

```
60 Операция — typedef typename graph_property_iter_range< Graph, Tag >::iterator iter;
61 Возвращает std::make_pair(iter(vertices(graph).first, get(tag, graph)), iter(vertices(graph).second, get(tag, graph)))
```

<a id="sym-1663796"></a>

## boost::detail::get_property_iter_range_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 67 · function

```
graph_property_iter_range<Graph,Tag>::const_type boost::detail::get_property_iter_range_kind(const Graph & graph,const Tag & tag,const vertex_property_tag &)
```

AST · строки 67–74

```
70 Операция — typedef typename graph_property_iter_range< Graph, Tag >::const_iterator iter;
72 Возвращает std::make_pair(iter(vertices(graph).first, get(tag, graph)), iter(vertices(graph).second, get(tag, graph)))
```

<a id="sym-1663797"></a>

## boost::detail::get_property_iter_range_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 78 · function

```
graph_property_iter_range<Graph,Tag>::type boost::detail::get_property_iter_range_kind(Graph & graph,const Tag & tag,const edge_property_tag &)
```

AST · строки 78–84

```
81 Операция — typedef typename graph_property_iter_range< Graph, Tag >::iterator iter;
82 Возвращает std::make_pair(iter(edges(graph).first, get(tag, graph)), iter(edges(graph).second, get(tag, graph)))
```

<a id="sym-1663798"></a>

## boost::detail::get_property_iter_range_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 88 · function

```
graph_property_iter_range<Graph,Tag>::const_type boost::detail::get_property_iter_range_kind(const Graph & graph,const Tag & tag,const edge_property_tag &)
```

AST · строки 88–95

```
91 Операция — typedef typename graph_property_iter_range< Graph, Tag >::const_iterator iter;
93 Возвращает std::make_pair(iter(edges(graph).first, get(tag, graph)), iter(edges(graph).second, get(tag, graph)))
```

<a id="sym-1663799"></a>

## boost::get_property_iter_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 103 · function

```
graph_property_iter_range<Graph,Tag>::type boost::get_property_iter_range(Graph & graph,const Tag & tag)
```

AST · строки 103–108

```
106 Операция — typedef typename property_kind< Tag >::type Kind;
107 Возвращает detail::get_property_iter_range_kind(graph, tag, Kind())
```

<a id="sym-1663800"></a>

## boost::get_property_iter_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_iter_range.hpp, строка 112 · function

```
graph_property_iter_range<Graph,Tag>::const_type boost::get_property_iter_range(const Graph & graph,const Tag & tag)
```

AST · строки 112–116

```
114 Операция — typedef typename property_kind< Tag >::type Kind;
115 Возвращает detail::get_property_iter_range_kind(graph, tag, Kind())
```

<a id="sym-1663801"></a>

## boost::constant_property_map::constant_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 31 · function

```
boost::constant_property_map::constant_property_map()
```

AST · строки 31–31

```
31 Инициализирует — : m_value()
31 Пустое тело функции.
```

<a id="sym-1663802"></a>

## boost::constant_property_map::constant_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 33 · function

```
boost::constant_property_map::constant_property_map(const value_type & value)
```

AST · строки 33–33

```
33 Инициализирует — : m_value(value)
33 Пустое тело функции.
```

<a id="sym-1663803"></a>

## boost::constant_property_map::constant_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 35 · function

```
boost::constant_property_map::constant_property_map(const constant_property_map & copy)
```

AST · строки 35–38

```
36 Инициализирует — : m_value(copy.m_value)
37 Пустое тело функции.
```

<a id="sym-1663804"></a>

## boost::constant_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 40 · function

```
reference boost::constant_property_map::operator [](const key_type &) const
```

AST · строки 40–40

```
40 Возвращает m_value
```

<a id="sym-1663805"></a>

## boost::make_constant_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 46 · function

```
constant_property_map<Key,Value> boost::make_constant_property(const Value & value)
```

AST · строки 46–50

```
49 Возвращает constant_property_map< Key, Value >(value)
```

<a id="sym-1663806"></a>

## boost::constant_writable_property_map::constant_writable_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 62 · function

```
boost::constant_writable_property_map::constant_writable_property_map()
```

AST · строки 62–62

```
62 Инициализирует — : m_value()
62 Пустое тело функции.
```

<a id="sym-1663807"></a>

## boost::constant_writable_property_map::constant_writable_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 64 · function

```
boost::constant_writable_property_map::constant_writable_property_map(const value_type & value)
```

AST · строки 64–64

```
64 Инициализирует — : m_value(value)
64 Пустое тело функции.
```

<a id="sym-1663808"></a>

## boost::constant_writable_property_map::constant_writable_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 66 · function

```
boost::constant_writable_property_map::constant_writable_property_map(const constant_writable_property_map & copy)
```

AST · строки 66–69

```
67 Инициализирует — : m_value(copy.m_value)
68 Пустое тело функции.
```

<a id="sym-1663809"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 71 · function

```
Value boost::get(const constant_writable_property_map & me,Key)
```

AST · строки 71–74

```
73 Возвращает me.m_value
```

<a id="sym-1663810"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 75 · function

```
void boost::put(const constant_writable_property_map &,Key,Value)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1663811"></a>

## boost::make_constant_writable_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/constant_property_map.hpp, строка 82 · function

```
constant_writable_property_map<Key,Value> boost::make_constant_writable_property(const Value & value)
```

AST · строки 82–85

```
84 Возвращает constant_writable_property_map< Key, Value >(value)
```

<a id="sym-1663812"></a>

## boost::container_property_map::container_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/container_property_map.hpp, строка 42 · function

```
boost::container_property_map::container_property_map()
```

AST · строки 42–42

```
42 Инициализирует — : m_map()
42 Пустое тело функции.
```

<a id="sym-1663813"></a>

## boost::container_property_map::container_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/container_property_map.hpp, строка 52 · function

```
boost::container_property_map::container_property_map(Container & c,const Graph & g)
```

AST · строки 52–55

```
53 Инициализирует — : m_map(c.begin(), indexer_type::index_map(const_cast< Graph& >(g)))
54 Пустое тело функции.
```

<a id="sym-1663814"></a>

## boost::container_property_map::container_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/container_property_map.hpp, строка 58 · function

```
boost::container_property_map::container_property_map(const container_property_map & x)
```

AST · строки 58–61

```
59 Инициализирует — : m_map(x.m_map)
60 Пустое тело функции.
```

<a id="sym-1663815"></a>

## boost::container_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/container_property_map.hpp, строка 64 · function

```
reference boost::container_property_map::operator [](const key_type & k) const
```

Возвращает результат индексирования m_map значением k. Проверка допустимости индекса внутри оператора [] зависит от типа m_map.

AST · строки 64–64

```
64 Возвращает m_map[k]
```

<a id="sym-1663816"></a>

## boost::matrix_property_map::matrix_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/matrix_property_map.hpp, строка 43 · function

```
boost::matrix_property_map::matrix_property_map()
```

AST · строки 43–43

```
43 Инициализирует — : m_matrix(0), m_graph(0)
43 Пустое тело функции.
```

<a id="sym-1663817"></a>

## boost::matrix_property_map::matrix_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/matrix_property_map.hpp, строка 45 · function

```
boost::matrix_property_map::matrix_property_map(Matrix & m,const Graph & g)
```

AST · строки 45–48

```
46 Инициализирует — : m_matrix(&m), m_graph(const_cast< Graph* >(&g))
47 Пустое тело функции.
```

<a id="sym-1663818"></a>

## boost::matrix_property_map::matrix_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/matrix_property_map.hpp, строка 50 · function

```
boost::matrix_property_map::matrix_property_map(const matrix_property_map & x)
```

AST · строки 50–53

```
51 Инициализирует — : m_matrix(x.m_matrix), m_graph(x.m_graph)
52 Пустое тело функции.
```

<a id="sym-1663819"></a>

## boost::matrix_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/matrix_property_map.hpp, строка 55 · function

```
reference boost::matrix_property_map::operator [](key_type k) const
```

AST · строки 55–60

```
57 Операция — typedef typename indexer_type::value_type Index;
58 Объявляет — Index x = indexer_type::index(k, *m_graph);
59 Возвращает map_type((*m_matrix)[x], *m_graph)
```

<a id="sym-1663820"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/null_property_map.hpp, строка 31 · function

```
void boost::put(null_property_map<K,V> &,const K &,const V &)
```

AST · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-1663821"></a>

## boost::make_null_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/property_maps/null_property_map.hpp, строка 38 · function

```
null_property_map<Key,Value> boost::make_null_property()
```

AST · строки 38–41

```
40 Возвращает null_property_map< Key, Value >()
```

<a id="sym-1663822"></a>

## boost::detail::push_relabel::is_admissible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 78 · function

```
bool boost::detail::push_relabel::is_admissible(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 78–81

```
80 Возвращает get(distance, u) == get(distance, v) + 1
```

<a id="sym-1663823"></a>

## boost::detail::push_relabel::is_residual_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 82 · function

```
bool boost::detail::push_relabel::is_residual_edge(edge_descriptor a)
```

AST · строки 82–85

```
84 Возвращает 0 < get(residual_capacity, a)
```

<a id="sym-1663824"></a>

## boost::detail::push_relabel::is_saturated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 86 · function

```
bool boost::detail::push_relabel::is_saturated(edge_descriptor a)
```

AST · строки 86–89

```
88 Возвращает get(residual_capacity, a) == 0
```

<a id="sym-1663825"></a>

## boost::detail::push_relabel::add_to_active_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 96 · function

```
void boost::detail::push_relabel::add_to_active_list(vertex_descriptor u,Layer & layer)
```

AST с фрагментами · строки 96–106

```
98 Вызывает BOOST_USING_STD_MIN()
99 Вызывает BOOST_USING_STD_MAX()
100 Вызывает layer.active_vertices.push_front(u)
101 Обновляет max_active операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( get(distance, u), max_active)
103 Обновляет min_active операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( get(distance, u), min_active)
105 Записывает в layer_list_ptr[u] значение layer.active_vertices.begin()
```

<a id="sym-1663826"></a>

## boost::detail::push_relabel::remove_from_active_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 107 · function

```
void boost::detail::push_relabel::remove_from_active_list(vertex_descriptor u)
```

AST · строки 107–110

```
109 Вызывает layers[get(distance, u)].active_vertices.erase(layer_list_ptr[u])
```

<a id="sym-1663827"></a>

## boost::detail::push_relabel::add_to_inactive_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 112 · function

```
void boost::detail::push_relabel::add_to_inactive_list(vertex_descriptor u,Layer & layer)
```

AST · строки 112–116

```
114 Вызывает layer.inactive_vertices.push_front(u)
115 Записывает в layer_list_ptr[u] значение layer.inactive_vertices.begin()
```

<a id="sym-1663828"></a>

## boost::detail::push_relabel::remove_from_inactive_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 117 · function

```
void boost::detail::push_relabel::remove_from_inactive_list(vertex_descriptor u)
```

AST · строки 117–120

```
119 Вызывает layers[get(distance, u)].inactive_vertices.erase(layer_list_ptr[u])
```

<a id="sym-1663829"></a>

## boost::detail::push_relabel::push_relabel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 124 · function

```
boost::detail::push_relabel::push_relabel(Graph & g_,EdgeCapacityMap cap,ResidualCapacityEdgeMap res,ReverseEdgeMap rev,vertex_descriptor src_,vertex_descriptor sink_,VertexIndexMap idx)
```

AST · строки 124–237

```
127 Инициализирует — : g(g_) , n(num_vertices(g_)) , capacity(cap) , src(src_) , sink(sink_) , index(idx) , excess_flow_data(num_vertices(g_)) , excess_flow(excess_flow_data.begin(), idx) , current_data(num_vertices(g_), out_edges(*vertices(g_).first, g_)) , current(current_data.begin(), idx) , distance_data(num_vertices(g_)) , distance(distance_data.begin(), idx) , color_data(num_vertices(g_)) , color(color_data.begin(), idx) , reverse_edge(rev) , residual_capacity(res) , layers(num_vertices(g_)) , layer_list_ptr_data( num_vertices(g_), layers.front().inactive_vertices.end()) , layer_list_ptr(layer_list_ptr_data.begin(), idx) , push_count(0) , update_count(0) , relabel_count(0) , gap_count(0) , gap_node_count(0) , work_since_last_update(0)
154 Объявляет — vertex_iterator u_iter, u_end;
156 Объявляет — edges_size_type m = num_edges(g) / 2;
157 Записывает в nm значение alpha() * n + m
161 Объявляет — out_edge_iterator ei, e_end;
162 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
164   Цикл — for (boost::tie(ei, e_end) = out_edges(*u_iter, g); ei != e_end; ++ei)
167     Вызывает put(residual_capacity, *ei, get(capacity, *ei))
170 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
173   Объявляет — vertex_descriptor u = *u_iter;
174   Вызывает put(excess_flow, u, 0)
175   Записывает в current[u] значение out_edges(u, g)
178 Объявляет — bool overflow_detected = false;
179 Объявляет — FlowValue test_excess = 0;
181 Объявляет — out_edge_iterator a_iter, a_end;
182 Цикл — for (boost::tie(a_iter, a_end) = out_edges(src, g); a_iter != a_end; ++a_iter)
184   Если (target(*a_iter, g) != src)
185     Обновляет test_excess операцией += с get(residual_capacity, *a_iter)
186 Если (test_excess > (std::numeric_limits< FlowValue >::max)())
187   Записывает в overflow_detected значение true
189 Если (overflow_detected)
190   Вызывает put(excess_flow, src, (std::numeric_limits< FlowValue >::max)())
192 Иначе
194   Вызывает put(excess_flow, src, 0)
195   Цикл — for (boost::tie(a_iter, a_end) = out_edges(src, g); a_iter != a_end; ++a_iter)
198     Объявляет — edge_descriptor a = *a_iter;
199     Объявляет — vertex_descriptor tgt = target(a, g);
200     Если (tgt != src)
202       Операция — ++push_count
203       Объявляет — FlowValue delta = get(residual_capacity, a);
204       Вызывает put(residual_capacity, a, get(residual_capacity, a) - delta)
206       Объявляет — edge_descriptor rev = get(reverse_edge, a);
207       Вызывает put(residual_capacity, rev, get(residual_capacity, rev) + delta)
209       Вызывает put(excess_flow, tgt, get(excess_flow, tgt) + delta)
213 Записывает в max_distance значение num_vertices(g) - 1
214 Записывает в max_active значение 0
215 Записывает в min_active значение n
217 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
220   Объявляет — vertex_descriptor u = *u_iter;
221   Если (u == sink)
223     Вызывает put(distance, u, 0)
224     Переходит к следующей итерации — continue;
226   Иначе
226     Если (u == src && !overflow_detected)
227       Вызывает put(distance, u, n)
228     Иначе
229       Вызывает put(distance, u, 1)
231   Если (get(excess_flow, u) > 0)
232     Вызывает add_to_active_list(u, layers[1])
233   Иначе
233     Если (get(distance, u) < n)
234       Вызывает add_to_inactive_list(u, layers[1])
```

<a id="sym-1663830"></a>

## boost::detail::push_relabel::global_distance_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 245 · function

```
void boost::detail::push_relabel::global_distance_update()
```

AST с фрагментами · строки 245–298

```
247 Вызывает BOOST_USING_STD_MAX()
248 Операция — ++update_count
249 Объявляет — vertex_iterator u_iter, u_end;
250 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
253   Вызывает put(color, *u_iter, ColorTraits::white())
254   Вызывает put(distance, *u_iter, n)
256 Вызывает put(color, sink, ColorTraits::gray())
257 Вызывает put(distance, sink, 0)
259 Цикл — for (distance_size_type l = 0; l <= max_distance; ++l)
261   Вызывает layers[l].active_vertices.clear()
262   Вызывает layers[l].inactive_vertices.clear()
265 Записывает в max_distance значение max_active = 0
266 Записывает в min_active значение n
268 Вызывает Q.push(sink)
269 Цикл с условием — while (!Q.empty())
271   Объявляет — vertex_descriptor u = Q.top();
272   Вызывает Q.pop()
273   Объявляет — distance_size_type d_v = get(distance, u) + 1;
275   Объявляет — out_edge_iterator ai, a_end;
276   Цикл — for (boost::tie(ai, a_end) = out_edges(u, g); ai != a_end; ++ai)
278     Объявляет — edge_descriptor a = *ai;
279     Объявляет — vertex_descriptor v = target(a, g);
280     Если (get(color, v) == ColorTraits::white() && is_residual_edge(get(reverse_edge, a)))
283       Вызывает put(distance, v, d_v)
284       Вызывает put(color, v, ColorTraits::gray())
285       Записывает в current[v] значение out_edges(v, g)
286       Обновляет max_distance операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( d_v, max_distance)
289       Если (get(excess_flow, v) > 0)
290         Вызывает add_to_active_list(v, layers[d_v])
291       Иначе
292         Вызывает add_to_inactive_list(v, layers[d_v])
294       Вызывает Q.push(v)
```

<a id="sym-1663831"></a>

## boost::detail::push_relabel::discharge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 303 · function

```
void boost::detail::push_relabel::discharge(vertex_descriptor u)
```

AST · строки 303–349

```
305 Вызывает BOOST_ASSERT(get(excess_flow, u) > 0)
306 Цикл с условием — while (1)
308   Объявляет — out_edge_iterator ai, ai_end;
309   Цикл — for (boost::tie(ai, ai_end) = current[u]; ai != ai_end; ++ai)
311     Объявляет — edge_descriptor a = *ai;
312     Если (is_residual_edge(a))
314       Объявляет — vertex_descriptor v = target(a, g);
315       Если (is_admissible(u, v))
317         Операция — ++push_count
318         Если (v != sink && get(excess_flow, v) == 0)
320           Вызывает remove_from_inactive_list(v)
321           Вызывает add_to_active_list(v, layers[get(distance, v)])
323         Вызывает push_flow(a)
324         Если (get(excess_flow, u) == 0)
325           Выходит из ближайшего цикла или switch — break;
330   Объявляет — Layer& layer = layers[get(distance, u)];
331   Объявляет — distance_size_type du = get(distance, u);
333   Если (ai == ai_end)
335     Вызывает relabel_distance(u)
336     Если (layer.active_vertices.empty() && layer.inactive_vertices.empty())
338       Вызывает gap(du)
339     Если (get(distance, u) == n)
340       Выходит из ближайшего цикла или switch — break;
342   Иначе
344     Записывает в current[u].first значение ai
345     Вызывает add_to_inactive_list(u, layer)
346     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1663832"></a>

## boost::detail::push_relabel::push_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 355 · function

```
void boost::detail::push_relabel::push_flow(edge_descriptor u_v)
```

AST с фрагментами · строки 355–371

```
357 Объявляет — vertex_descriptor u = source(u_v, g), v = target(u_v, g);
359 Вызывает BOOST_USING_STD_MIN()
360 Объявляет — FlowValue flow_delta = min BOOST_PREVENT_MACRO_SUBSTITUTION( get(excess_flow, u), get(residual_capacity, u_v));
363 Вызывает put(residual_capacity, u_v, get(residual_capacity, u_v) - flow_delta)
365 Объявляет — edge_descriptor rev = get(reverse_edge, u_v);
366 Вызывает put(residual_capacity, rev, get(residual_capacity, rev) + flow_delta)
369 Вызывает put(excess_flow, u, get(excess_flow, u) - flow_delta)
370 Вызывает put(excess_flow, v, get(excess_flow, v) + flow_delta)
```

<a id="sym-1663833"></a>

## boost::detail::push_relabel::relabel_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 380 · function

```
distance_size_type boost::detail::push_relabel::relabel_distance(vertex_descriptor u)
```

AST с фрагментами · строки 380–412

```
382 Вызывает BOOST_USING_STD_MAX()
383 Операция — ++relabel_count
384 Обновляет work_since_last_update операцией += с beta()
386 Объявляет — distance_size_type min_distance = num_vertices(g);
387 Вызывает put(distance, u, min_distance)
391 Объявляет — out_edge_iterator ai, a_end, min_edge_iter;
392 Цикл — for (boost::tie(ai, a_end) = out_edges(u, g); ai != a_end; ++ai)
394   Операция — ++work_since_last_update
395   Объявляет — edge_descriptor a = *ai;
396   Объявляет — vertex_descriptor v = target(a, g);
397   Если (is_residual_edge(a) && get(distance, v) < min_distance)
399     Записывает в min_distance значение get(distance, v)
400     Записывает в min_edge_iter значение ai
403 Операция — ++min_distance
404 Если (min_distance < n)
406   Вызывает put(distance, u, min_distance)
407   Записывает в current[u].first значение min_edge_iter
408   Обновляет max_distance операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( min_distance, max_distance)
411 Возвращает min_distance
```

<a id="sym-1663834"></a>

## boost::detail::push_relabel::gap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 416 · function

```
void boost::detail::push_relabel::gap(distance_size_type empty_distance)
```

AST · строки 416–438

```
418 Операция — ++gap_count
420 Объявляет — distance_size_type r;
421 Записывает в r значение empty_distance - 1
424 Цикл — for (layer_iterator l = layers.begin() + empty_distance + 1; l < layers.begin() + max_distance; ++l)
427   Объявляет — list_iterator i;
428   Цикл — for (i = l->inactive_vertices.begin(); i != l->inactive_vertices.end(); ++i)
431     Вызывает put(distance, *i, n)
432     Операция — ++gap_node_count
434   Вызывает l->inactive_vertices.clear()
436 Записывает в max_distance значение r
437 Записывает в max_active значение r
```

<a id="sym-1663835"></a>

## boost::detail::push_relabel::maximum_preflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 442 · function

```
FlowValue boost::detail::push_relabel::maximum_preflow()
```

AST · строки 442–470

```
444 Записывает в work_since_last_update значение 0
446 Цикл с условием — while (max_active >= min_active)
449   Объявляет — Layer& layer = layers[max_active];
450   Объявляет — list_iterator u_iter = layer.active_vertices.begin();
452   Если (u_iter == layer.active_vertices.end())
453     Операция — --max_active
454   Иначе
456     Объявляет — vertex_descriptor u = *u_iter;
457     Вызывает remove_from_active_list(u)
459     Вызывает discharge(u)
461     Если (work_since_last_update * global_update_frequency() > nm)
463       Вызывает global_distance_update()
464       Записывает в work_since_last_update значение 0
469 Возвращает get(excess_flow, sink)
```

<a id="sym-1663836"></a>

## boost::detail::push_relabel::convert_preflow_to_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 482 · function

```
void boost::detail::push_relabel::convert_preflow_to_flow()
```

AST с фрагментами · строки 482–658

```
484 Объявляет — vertex_iterator u_iter, u_end;
485 Объявляет — out_edge_iterator ai, a_end;
487 Объявляет — vertex_descriptor r, restart, u;
489 Объявляет — std::vector< vertex_descriptor > parent(n);
490 Объявляет — std::vector< vertex_descriptor > topo_next(n);
492 Объявляет — vertex_descriptor tos(parent[0]), bos(parent[0]);
494 Объявляет — bool bos_null = true;
497 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
499   Цикл — for (boost::tie(ai, a_end) = out_edges(*u_iter, g); ai != a_end; ++ai)
501     Если (target(*ai, g) == *u_iter)
502       Вызывает put(residual_capacity, *ai, get(capacity, *ai))
505 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
508   Записывает в u значение *u_iter
509   Вызывает put(color, u, ColorTraits::white())
510   Записывает в parent[get(index, u)] значение u
511   Записывает в current[u] значение out_edges(u, g)
514 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
517   Записывает в u значение *u_iter
518   Если (get(color, u) == ColorTraits::white() && get(excess_flow, u) > 0 && u != src && u != sink)
521     Записывает в r значение u
522     Вызывает put(color, r, ColorTraits::gray())
523     Цикл с условием — while (1)
525       Цикл — for (; current[u].first != current[u].second; ++current[u].first)
528         Объявляет — edge_descriptor a = *current[u].first;
529         Если (get(capacity, a) == 0 && is_residual_edge(a))
531           Объявляет — vertex_descriptor v = target(a, g);
532           Если (get(color, v) == ColorTraits::white())
534             Вызывает put(color, v, ColorTraits::gray())
535             Записывает в parent[get(index, v)] значение u
536             Записывает в u значение v
537             Выходит из ближайшего цикла или switch — break;
539           Иначе
539             Если (get(color, v) == ColorTraits::gray())
542               Объявляет — FlowValue delta = get(residual_capacity, a);
543               Цикл с условием — while (1)
545                 Вызывает BOOST_USING_STD_MIN()
546                 Обновляет delta операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( delta, get(residual_capacity, *current[v].first))
551                 Если (v == u)
552                   Выходит из ближайшего цикла или switch — break;
553                 Иначе
554                   Записывает в v значение target(*current[v].first, g)
557               Записывает в v значение u
558               Цикл с условием — while (1)
560                 Записывает в a значение *current[v].first
561                 Вызывает put(residual_capacity, a, get(residual_capacity, a) - delta)
563                 Объявляет — edge_descriptor rev = get(reverse_edge, a);
565                 Вызывает put(residual_capacity, rev, get(residual_capacity, rev) + delta)
568                 Записывает в v значение target(a, g)
569                 Если (v == u)
570                   Выходит из ближайшего цикла или switch — break;
575               Записывает в restart значение u
576               Цикл — for (v = target(*current[u].first, g); v != u; v = target(a, g))
579                 Записывает в a значение *current[v].first
580                 Если (get(color, v) == ColorTraits::white() || is_saturated(a))
584                   Вызывает put(color, target(*current[v].first, g), ColorTraits::white())
587                   Если (get(color, v) != ColorTraits::white())
589                     Записывает в restart значение v
592               Если (restart != u)
594                 Записывает в u значение restart
595                 Операция — ++current[u].first
596                 Выходит из ближайшего цикла или switch — break;
603       Если (current[u].first == current[u].second)
606         Вызывает put(color, u, ColorTraits::black())
607         Если (u != src)
609           Если (bos_null)
611             Записывает в bos значение u
612             Записывает в bos_null значение false
613             Записывает в tos значение u
615           Иначе
617             Записывает в topo_next[get(index, u)] значение tos
618             Записывает в tos значение u
621         Если (u != r)
623           Записывает в u значение parent[get(index, u)]
624           Операция — ++current[u].first
626         Иначе
627           Выходит из ближайшего цикла или switch — break;
635 Если (!bos_null)
637   Цикл — for (u = tos; u != bos; u = topo_next[get(index, u)])
639     Записывает в boost::tie(ai, a_end) значение out_edges(u, g)
640     Цикл с условием — while (get(excess_flow, u) > 0 && ai != a_end)
642       Если (get(capacity, *ai) == 0 && is_residual_edge(*ai))
643         Вызывает push_flow(*ai)
644       Операция — ++ai
648   Записывает в u значение bos
649   Записывает в boost::tie(ai, a_end) значение out_edges(u, g)
650   Цикл с условием — while (get(excess_flow, u) > 0 && ai != a_end)
652     Если (get(capacity, *ai) == 0 && is_residual_edge(*ai))
653       Вызывает push_flow(*ai)
654     Операция — ++ai
```

<a id="sym-1663837"></a>

## boost::detail::push_relabel::is_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 661 · function

```
bool boost::detail::push_relabel::is_flow()
```

AST · строки 661–712

```
663 Объявляет — vertex_iterator u_iter, u_end;
664 Объявляет — out_edge_iterator ai, a_end;
667 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
670   Цикл — for (boost::tie(ai, a_end) = out_edges(*u_iter, g); ai != a_end; ++ai)
673     Объявляет — edge_descriptor a = *ai;
674     Если (get(capacity, a) > 0)
675       Если ((get(residual_capacity, a) + get( residual_capacity, get(reverse_edge, a)) != get(capacity, a) + get(capacity, get(reverse_edge, a))) || (get(residual_capacity, a) < 0) || (get(residual_capacity, get(reverse_edge, a)) < 0))
683         Возвращает false
688 Объявляет — FlowValue sum;
689 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
692   Объявляет — vertex_descriptor u = *u_iter;
693   Если (u != src && u != sink)
695     Если (get(excess_flow, u) != 0)
696       Возвращает false
697     Записывает в sum значение 0
698     Цикл — for (boost::tie(ai, a_end) = out_edges(u, g); ai != a_end; ++ai)
700       Если (get(capacity, *ai) > 0)
701         Обновляет sum операцией -= с get(capacity, *ai) - get(residual_capacity, *ai)
703       Иначе
704         Обновляет sum операцией += с get(residual_capacity, *ai)
706     Если (get(excess_flow, u) != sum)
707       Возвращает false
711 Возвращает true
```

<a id="sym-1663838"></a>

## boost::detail::push_relabel::is_optimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 714 · function

```
bool boost::detail::push_relabel::is_optimal()
```

AST · строки 714–719

```
717 Вызывает global_distance_update()
718 Возвращает get(distance, src) >= n
```

<a id="sym-1663839"></a>

## boost::detail::push_relabel::print_statistics

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 721 · function

```
void boost::detail::push_relabel::print_statistics(std::ostream & os) const
```

AST · строки 721–729

```
723 Операция — os << "pushes:     " << push_count << std::endl << "relabels:   " << relabel_count << std::endl << "updates:    " << update_count << std::endl << "gaps:       " << gap_count << std::endl << "gap nodes:  " << gap_node_count << std::endl << std::endl
```

<a id="sym-1663840"></a>

## boost::detail::push_relabel::print_flow_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 731 · function

```
void boost::detail::push_relabel::print_flow_values(std::ostream & os) const
```

AST · строки 731–745

```
733 Операция — os << "flow values" << std::endl
734 Объявляет — vertex_iterator u_iter, u_end;
735 Объявляет — out_edge_iterator ei, e_end;
736 Цикл — for (boost::tie(u_iter, u_end) = vertices(g); u_iter != u_end; ++u_iter)
738   Цикл — for (boost::tie(ei, e_end) = out_edges(*u_iter, g); ei != e_end; ++ei)
740     Если (get(capacity, *ei) > 0)
741       Операция — os << *u_iter << " " << target(*ei, g) << " " << (get(capacity, *ei) - get(residual_capacity, *ei)) << std::endl
744 Операция — os << std::endl
```

<a id="sym-1663841"></a>

## boost::detail::push_relabel::global_update_frequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 800 · function

```
double boost::detail::push_relabel::global_update_frequency()
```

AST · строки 800–800

```
800 Возвращает 0.5
```

<a id="sym-1663842"></a>

## boost::detail::push_relabel::alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 801 · function

```
vertices_size_type boost::detail::push_relabel::alpha()
```

AST · строки 801–801

```
801 Возвращает 6
```

<a id="sym-1663843"></a>

## boost::detail::push_relabel::beta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 802 · function

```
long boost::detail::push_relabel::beta()
```

AST · строки 802–802

```
802 Возвращает 12
```

<a id="sym-1663844"></a>

## boost::push_relabel_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 811 · function

```
property_traits<CapacityEdgeMap>::value_type boost::push_relabel_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,CapacityEdgeMap cap,ResidualCapacityEdgeMap res,ReverseEdgeMap rev,VertexIndexMap index_map)
```

AST · строки 811–830

```
816 Операция — typedef typename property_traits< CapacityEdgeMap >::value_type FlowValue;
818 Объявляет — detail::push_relabel< Graph, CapacityEdgeMap, ResidualCapacityEdgeMap, ReverseEdgeMap, VertexIndexMap, FlowValue > algo(g, cap, res, rev, src, sink, index_map);
822 Объявляет — FlowValue flow = algo.maximum_preflow();
824 Вызывает algo.convert_preflow_to_flow()
826 Вызывает BOOST_ASSERT(algo.is_flow())
827 Вызывает BOOST_ASSERT(algo.is_optimal())
829 Возвращает flow
```

<a id="sym-1663845"></a>

## boost::push_relabel_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 834 · function

```
detail::edge_capacity_value<Graph,P,T,R>::type boost::push_relabel_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,const bgl_named_params<P,T,R> & params)
```

AST · строки 834–845

```
839 Возвращает push_relabel_max_flow(g, src, sink, choose_const_pmap(get_param(params, edge_capacity), g, edge_capacity), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap(get_param(params, edge_reverse), g, edge_reverse), choose_const_pmap(get_param(params, vertex_index), g, vertex_index))
```

<a id="sym-1663846"></a>

## boost::push_relabel_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/push_relabel_max_flow.hpp, строка 850 · function

```
property_traits<typename property_map<Graph,edge_capacity_t>::const_type>::value_type boost::push_relabel_max_flow(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink)
```

AST · строки 850–856

```
854 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
855 Возвращает push_relabel_max_flow(g, src, sink, params)
```

<a id="sym-1663847"></a>

## boost::r_c_shortest_paths_label::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 52 · function

```
r_c_shortest_paths_label & boost::r_c_shortest_paths_label::operator =(const r_c_shortest_paths_label & other)
```

Границы Ctags · строки 52–59

```
54 Если (this == &other)
55   Возвращает *this
56 Вызывает this->~r_c_shortest_paths_label()
57 Операция — new (this) r_c_shortest_paths_label(other)
58 Возвращает *this
```

<a id="sym-1663848"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 72 · function

```
bool boost::operator ==(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

Результат определяет оператор == для левого операнда l1.cumulated_resource_consumption и правого операнда l2.cumulated_resource_consumption.

AST · строки 72–78

```
76 Возвращает l1.cumulated_resource_consumption == l2.cumulated_resource_consumption
```

<a id="sym-1663849"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 81 · function

```
bool boost::operator !=(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

AST · строки 81–86

```
85 Возвращает !(l1 == l2)
```

<a id="sym-1663850"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 89 · function

```
bool boost::operator <(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

Результат определяет оператор < для левого операнда l1.cumulated_resource_consumption и правого операнда l2.cumulated_resource_consumption.

AST · строки 89–95

```
93 Возвращает l1.cumulated_resource_consumption < l2.cumulated_resource_consumption
```

<a id="sym-1663851"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 98 · function

```
bool boost::operator >(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

Результат определяет оператор < для левого операнда l2.cumulated_resource_consumption и правого операнда l1.cumulated_resource_consumption.

AST · строки 98–104

```
102 Возвращает l2.cumulated_resource_consumption < l1.cumulated_resource_consumption
```

<a id="sym-1663852"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 107 · function

```
bool boost::operator <=(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

AST · строки 107–112

```
111 Возвращает l1 < l2 || l1 == l2
```

<a id="sym-1663853"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 115 · function

```
bool boost::operator >=(const r_c_shortest_paths_label<Graph,Resource_Container> & l1,const r_c_shortest_paths_label<Graph,Resource_Container> & l2)
```

AST · строки 115–120

```
119 Возвращает l2 < l1 || l1 == l2
```

<a id="sym-1663854"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 123 · function

```
bool boost::operator <(const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & t,const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & u)
```

AST · строки 123–130

```
129 Возвращает *t < *u
```

<a id="sym-1663855"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 133 · function

```
bool boost::operator <=(const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & t,const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & u)
```

AST · строки 133–140

```
139 Возвращает *t <= *u
```

<a id="sym-1663856"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 143 · function

```
bool boost::operator >(const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & t,const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & u)
```

AST · строки 143–150

```
149 Возвращает *t > *u
```

<a id="sym-1663857"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 153 · function

```
bool boost::operator >=(const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & t,const boost::shared_ptr<r_c_shortest_paths_label<Graph,Resource_Container>> & u)
```

AST · строки 153–160

```
159 Возвращает *t >= *u
```

<a id="sym-1663858"></a>

## boost::detail::r_c_shortest_paths_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 169 · function

```
void boost::detail::r_c_shortest_paths_dispatch(const Graph & g,const VertexIndexMap & vertex_index_map,const EdgeIndexMap &,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,std::vector<std::vector<typename graph_traits<Graph>::edge_descriptor>> & pareto_optimal_solutions,std::vector<Resource_Container> & pareto_optimal_resource_containers,bool b_all_pareto_optimal_solutions,const Resource_Container & rc,Resource_Extension_Function & ref,Dominance_Function & dominance,Label_Allocator,Visitor vis)
```

AST с фрагментами · строки 169–493

```
187 Вызывает pareto_optimal_resource_containers.clear()
188 Вызывает pareto_optimal_solutions.clear()
190 Объявляет — size_t i_label_num = 0;
191 Ветка препроцессора — #if defined(BOOST_NO_CXX11_ALLOCATOR)
192   Операция — typedef typename Label_Allocator::template rebind< r_c_shortest_paths_label< Graph, Resource_Container > >::other LAlloc;
195   Ветка препроцессора — #else
196     Операция — typedef typename std::allocator_traits< Label_Allocator >:: template rebind_alloc< r_c_shortest_paths_label< Graph, Resource_Container > > LAlloc;
200     Операция — typedef std::allocator_traits< LAlloc > LTraits;
202 Объявляет — LAlloc l_alloc;
203 Операция — typedef boost::shared_ptr< r_c_shortest_paths_label< Graph, Resource_Container > > Splabel;
206 Объявляет — std::priority_queue< Splabel, std::vector< Splabel >, std::greater< Splabel > > unprocessed_labels;
210 Объявляет — bool b_feasible = true;
211 Объявляет — Splabel splabel_first_label = boost::allocate_shared< r_c_shortest_paths_label< Graph, Resource_Container > >(l_alloc, i_label_num++, rc, boost::shared_ptr< r_c_shortest_paths_label< Graph, Resource_Container > >(), typename graph_traits< Graph >::edge_descriptor(), s);
218 Вызывает unprocessed_labels.push(splabel_first_label)
219 Объявляет — std::vector< std::list< Splabel > > vec_vertex_labels_data( num_vertices(g));
221 Объявляет — iterator_property_map< typename std::vector< std::list< Splabel > >::iterator, VertexIndexMap > vec_vertex_labels(vec_vertex_labels_data.begin(), vertex_index_map);
225 Вызывает vec_vertex_labels[s].push_back(splabel_first_label)
226 Операция — typedef std::vector< typename std::list< Splabel >::iterator > vec_last_valid_positions_for_dominance_data_type;
228 Объявляет — vec_last_valid_positions_for_dominance_data_type vec_last_valid_positions_for_dominance_data(num_vertices(g));
230 Объявляет — iterator_property_map< typename vec_last_valid_positions_for_dominance_data_type::iterator, VertexIndexMap > vec_last_valid_positions_for_dominance( vec_last_valid_positions_for_dominance_data.begin(), vertex_index_map);
236 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
241 Объявляет — std::vector< size_t > vec_last_valid_index_for_dominance_data( num_vertices(g), 0);
243 Объявляет — iterator_property_map< std::vector< size_t >::iterator, VertexIndexMap > vec_last_valid_index_for_dominance( vec_last_valid_index_for_dominance_data.begin(), vertex_index_map);
247 Объявляет — std::vector< bool > b_vec_vertex_already_checked_for_dominance_data( num_vertices(g), false);
249 Объявляет — iterator_property_map< std::vector< bool >::iterator, VertexIndexMap > b_vec_vertex_already_checked_for_dominance( b_vec_vertex_already_checked_for_dominance_data.begin(), vertex_index_map);
254 Цикл с условием — while (!unprocessed_labels.empty() && vis.on_enter_loop(unprocessed_labels, g))
257   Объявляет — Splabel cur_label = unprocessed_labels.top();
258   Вызывает unprocessed_labels.pop()
259   Вызывает vis.on_label_popped(*cur_label, g)
272   Если (!cur_label->b_is_dominated)
274     Объявляет — typename boost::graph_traits< Graph >::vertex_descriptor i_cur_resident_vertex = cur_label->resident_vertex;
277     Объявляет — std::list< Splabel >& list_labels_cur_vertex = get(vec_vertex_labels, i_cur_resident_vertex);
279     Если (list_labels_cur_vertex.size() >= 2 && vec_last_valid_index_for_dominance[i_cur_resident_vertex] < list_labels_cur_vertex.size())
283       Объявляет — typename std::list< Splabel >::iterator outer_iter = list_labels_cur_vertex.begin();
285       Объявляет — bool b_outer_iter_at_or_beyond_last_valid_pos_for_dominance = false;
287       Цикл с условием — while (outer_iter != list_labels_cur_vertex.end())
289         Объявляет — Splabel cur_outer_splabel = *outer_iter;
290         Объявляет — typename std::list< Splabel >::iterator inner_iter = outer_iter;
292         Если (!b_outer_iter_at_or_beyond_last_valid_pos_for_dominance && outer_iter == get(vec_last_valid_positions_for_dominance, i_cur_resident_vertex))
296           Записывает в b_outer_iter_at_or_beyond_last_valid_pos_for_dominance значение true
298         Если (!get(b_vec_vertex_already_checked_for_dominance, i_cur_resident_vertex) || b_outer_iter_at_or_beyond_last_valid_pos_for_dominance)
302           Операция — ++inner_iter
304         Иначе
306           Записывает в inner_iter значение get(vec_last_valid_positions_for_dominance, i_cur_resident_vertex)
309           Операция — ++inner_iter
311         Объявляет — bool b_outer_iter_erased = false;
312         Цикл с условием — while (inner_iter != list_labels_cur_vertex.end())
314           Объявляет — Splabel cur_inner_splabel = *inner_iter;
315           Если (dominance(cur_outer_splabel ->cumulated_resource_consumption, cur_inner_splabel ->cumulated_resource_consumption))
320             Объявляет — typename std::list< Splabel >::iterator buf = inner_iter;
322             Операция — ++inner_iter
323             Вызывает list_labels_cur_vertex.erase(buf)
324             Если (cur_inner_splabel->b_is_processed)
326               Вызывает cur_inner_splabel.reset()
328             Иначе
329               Записывает в cur_inner_splabel->b_is_dominated значение true
330             Переходит к следующей итерации — continue;
332           Иначе
333             Операция — ++inner_iter
334           Если (dominance(cur_inner_splabel ->cumulated_resource_consumption, cur_outer_splabel ->cumulated_resource_consumption))
339             Объявляет — typename std::list< Splabel >::iterator buf = outer_iter;
341             Операция — ++outer_iter
342             Вызывает list_labels_cur_vertex.erase(buf)
343             Записывает в b_outer_iter_erased значение true
344             Если (cur_outer_splabel->b_is_processed)
346               Вызывает cur_outer_splabel.reset()
348             Иначе
349               Записывает в cur_outer_splabel->b_is_dominated значение true
350             Выходит из ближайшего цикла или switch — break;
353         Если (!b_outer_iter_erased)
354           Операция — ++outer_iter
356       Если (list_labels_cur_vertex.size() > 1)
357         Вызывает put(vec_last_valid_positions_for_dominance, i_cur_resident_vertex, (--(list_labels_cur_vertex.end())))
360       Иначе
361         Вызывает put(vec_last_valid_positions_for_dominance, i_cur_resident_vertex, list_labels_cur_vertex.begin())
364       Вызывает put(b_vec_vertex_already_checked_for_dominance, i_cur_resident_vertex, true)
366       Вызывает put(vec_last_valid_index_for_dominance, i_cur_resident_vertex, list_labels_cur_vertex.size() - 1)
371   Если (!b_all_pareto_optimal_solutions && cur_label->resident_vertex == t)
375     Если (cur_label->b_is_dominated)
377       Вызывает cur_label.reset()
379     Цикл с условием — while (unprocessed_labels.size())
381       Объявляет — Splabel l = unprocessed_labels.top();
382       Вызывает unprocessed_labels.pop()
385       Если (l->b_is_dominated)
387         Вызывает l.reset()
390     Выходит из ближайшего цикла или switch — break;
392   Если (!cur_label->b_is_dominated)
394     Записывает в cur_label->b_is_processed значение true
395     Вызывает vis.on_label_not_dominated(*cur_label, g)
396     Объявляет — typename graph_traits< Graph >::vertex_descriptor cur_vertex = cur_label->resident_vertex;
398     Объявляет — typename graph_traits< Graph >::out_edge_iterator oei, oei_end;
399     Цикл — for (boost::tie(oei, oei_end) = out_edges(cur_vertex, g); oei != oei_end; ++oei)
402       Записывает в b_feasible значение true
403       Объявляет — Splabel new_label = boost::allocate_shared< r_c_shortest_paths_label< Graph, Resource_Container > >( l_alloc, i_label_num++, cur_label->cumulated_resource_consumption, cur_label, *oei, target(*oei, g));
408       Записывает в b_feasible значение ref(g, new_label->cumulated_resource_consumption, new_label->p_pred_label->cumulated_resource_consumption, new_label->pred_edge)
413       Если (!b_feasible)
415         Вызывает vis.on_label_not_feasible(*new_label, g)
416         Вызывает new_label.reset()
418       Иначе
420         Вызывает vis.on_label_feasible(*new_label, g)
421         Вызывает vec_vertex_labels[new_label->resident_vertex].push_back( new_label)
423         Вызывает unprocessed_labels.push(new_label)
427   Иначе
429     Вызывает vis.on_label_dominated(*cur_label, g)
430     Вызывает cur_label.reset()
433 Объявляет — std::list< Splabel > dsplabels = get(vec_vertex_labels, t);
434 Если (!b_all_pareto_optimal_solutions)
436   Вызывает dsplabels.sort()
438 Объявляет — typename std::list< Splabel >::const_iterator csi = dsplabels.begin();
439 Объявляет — typename std::list< Splabel >::const_iterator csi_end = dsplabels.end();
441 Если (!dsplabels.empty())
443   Цикл — for (; csi != csi_end; ++csi)
445     Объявляет — std::vector< typename graph_traits< Graph >::edge_descriptor > cur_pareto_optimal_path;
447     Объявляет — boost::shared_ptr< r_c_shortest_paths_label< Graph, Resource_Container > > p_cur_label = *csi;
450     Вызывает pareto_optimal_resource_containers.push_back( p_cur_label->cumulated_resource_consumption)
452     Цикл с условием — while (p_cur_label->num != 0)
454       Вызывает cur_pareto_optimal_path.push_back(p_cur_label->pred_edge)
455       Записывает в p_cur_label значение p_cur_label->p_pred_label
475     Вызывает pareto_optimal_solutions.push_back(cur_pareto_optimal_path)
476     Если (!b_all_pareto_optimal_solutions)
477       Выходит из ближайшего цикла или switch — break;
481 Вложенное определение — BGL_FORALL_VERTICES_T(i, g, Graph)
```

<a id="sym-1663859"></a>

## boost::default_r_c_shortest_paths_visitor::on_label_popped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 501 · function

```
void boost::default_r_c_shortest_paths_visitor::on_label_popped(const Label &,const Graph &)
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-1663860"></a>

## boost::default_r_c_shortest_paths_visitor::on_label_feasible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 505 · function

```
void boost::default_r_c_shortest_paths_visitor::on_label_feasible(const Label &,const Graph &)
```

AST · строки 505–507

```
506 Пустое тело функции.
```

<a id="sym-1663861"></a>

## boost::default_r_c_shortest_paths_visitor::on_label_not_feasible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 509 · function

```
void boost::default_r_c_shortest_paths_visitor::on_label_not_feasible(const Label &,const Graph &)
```

AST · строки 509–511

```
510 Пустое тело функции.
```

<a id="sym-1663862"></a>

## boost::default_r_c_shortest_paths_visitor::on_label_dominated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 513 · function

```
void boost::default_r_c_shortest_paths_visitor::on_label_dominated(const Label &,const Graph &)
```

AST · строки 513–515

```
514 Пустое тело функции.
```

<a id="sym-1663863"></a>

## boost::default_r_c_shortest_paths_visitor::on_label_not_dominated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 517 · function

```
void boost::default_r_c_shortest_paths_visitor::on_label_not_dominated(const Label &,const Graph &)
```

AST · строки 517–519

```
518 Пустое тело функции.
```

<a id="sym-1663864"></a>

## boost::default_r_c_shortest_paths_visitor::on_enter_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 521 · function

```
bool boost::default_r_c_shortest_paths_visitor::on_enter_loop(const Queue & queue,const Graph & graph)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 521–524

```
523 Возвращает true
```

<a id="sym-1663865"></a>

## boost::r_c_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 538 · function

```
void boost::r_c_shortest_paths(const Graph & g,const VertexIndexMap & vertex_index_map,const EdgeIndexMap & edge_index_map,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,std::vector<std::vector<typename graph_traits<Graph>::edge_descriptor>> & pareto_optimal_solutions,std::vector<Resource_Container> & pareto_optimal_resource_containers,const Resource_Container & rc,const Resource_Extension_Function & ref,const Dominance_Function & dominance,Label_Allocator la,Visitor vis)
```

Передаёт управление r_c_shortest_paths_dispatch с аргументами g, vertex_index_map, edge_index_map, s, t, pareto_optimal_solutions, pareto_optimal_resource_containers, true, rc, ref, dominance, la, vis. Сам вызов записан как отдельная инструкция.

AST · строки 538–557

```
554 Вызывает r_c_shortest_paths_dispatch(g, vertex_index_map, edge_index_map, s, t, pareto_optimal_solutions, pareto_optimal_resource_containers, true, rc, ref, dominance, la, vis)
```

<a id="sym-1663866"></a>

## boost::r_c_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 565 · function

```
void boost::r_c_shortest_paths(const Graph & g,const VertexIndexMap & vertex_index_map,const EdgeIndexMap & edge_index_map,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,std::vector<typename graph_traits<Graph>::edge_descriptor> & pareto_optimal_solution,Resource_Container & pareto_optimal_resource_container,const Resource_Container & rc,const Resource_Extension_Function & ref,const Dominance_Function & dominance,Label_Allocator la,Visitor vis)
```

AST · строки 565–593

```
580 Объявляет — std::vector< std::vector< typename graph_traits< Graph >::edge_descriptor > > pareto_optimal_solutions;
583 Объявляет — std::vector< Resource_Container > pareto_optimal_resource_containers;
584 Вызывает r_c_shortest_paths_dispatch(g, vertex_index_map, edge_index_map, s, t, pareto_optimal_solutions, pareto_optimal_resource_containers, false, rc, ref, dominance, la, vis)
587 Если (!pareto_optimal_solutions.empty())
589   Записывает в pareto_optimal_solution значение pareto_optimal_solutions[0]
590   Записывает в pareto_optimal_resource_container значение pareto_optimal_resource_containers[0]
```

<a id="sym-1663867"></a>

## boost::r_c_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 601 · function

```
void boost::r_c_shortest_paths(const Graph & g,const VertexIndexMap & vertex_index_map,const EdgeIndexMap & edge_index_map,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,std::vector<std::vector<typename graph_traits<Graph>::edge_descriptor>> & pareto_optimal_solutions,std::vector<Resource_Container> & pareto_optimal_resource_containers,const Resource_Container & rc,const Resource_Extension_Function & ref,const Dominance_Function & dominance)
```

AST · строки 601–619

```
615 Вызывает r_c_shortest_paths_dispatch(g, vertex_index_map, edge_index_map, s, t, pareto_optimal_solutions, pareto_optimal_resource_containers, true, rc, ref, dominance, default_r_c_shortest_paths_allocator(), default_r_c_shortest_paths_visitor())
```

<a id="sym-1663868"></a>

## boost::r_c_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 627 · function

```
void boost::r_c_shortest_paths(const Graph & g,const VertexIndexMap & vertex_index_map,const EdgeIndexMap & edge_index_map,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,std::vector<typename graph_traits<Graph>::edge_descriptor> & pareto_optimal_solution,Resource_Container & pareto_optimal_resource_container,const Resource_Container & rc,const Resource_Extension_Function & ref,const Dominance_Function & dominance)
```

AST · строки 627–654

```
640 Объявляет — std::vector< std::vector< typename graph_traits< Graph >::edge_descriptor > > pareto_optimal_solutions;
643 Объявляет — std::vector< Resource_Container > pareto_optimal_resource_containers;
644 Вызывает r_c_shortest_paths_dispatch(g, vertex_index_map, edge_index_map, s, t, pareto_optimal_solutions, pareto_optimal_resource_containers, false, rc, ref, dominance, default_r_c_shortest_paths_allocator(), default_r_c_shortest_paths_visitor())
648 Если (!pareto_optimal_solutions.empty())
650   Записывает в pareto_optimal_solution значение pareto_optimal_solutions[0]
651   Записывает в pareto_optimal_resource_container значение pareto_optimal_resource_containers[0]
```

<a id="sym-1663869"></a>

## boost::check_r_c_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/r_c_shortest_paths.hpp, строка 660 · function

```
void boost::check_r_c_path(const Graph & g,const std::vector<typename graph_traits<Graph>::edge_descriptor> & ed_vec_path,const Resource_Container & initial_resource_levels,bool b_result_must_be_equal_to_desired_final_resource_levels,const Resource_Container & desired_final_resource_levels,Resource_Container & actual_final_resource_levels,const Resource_Extension_Function & ref,bool & b_is_a_path_at_all,bool & b_feasible,bool & b_correctly_extended,typename graph_traits<Graph>::edge_descriptor & ed_last_extended_arc)
```

AST · строки 660–723

```
675 Объявляет — size_t i_size_ed_vec_path = ed_vec_path.size();
676 Объявляет — std::vector< typename graph_traits< Graph >::edge_descriptor > buf_path;
677 Если (i_size_ed_vec_path == 0)
678   Записывает в b_feasible значение true
679 Иначе
681   Если (i_size_ed_vec_path == 1 || target(ed_vec_path[0], g) == source(ed_vec_path[1], g))
683     Записывает в buf_path значение ed_vec_path
684   Иначе
685     Цикл — for (size_t i = i_size_ed_vec_path; i > 0; --i)
686       Вызывает buf_path.push_back(ed_vec_path[i - 1])
687   Цикл — for (size_t i = 0; i < i_size_ed_vec_path - 1; ++i)
689     Если (target(buf_path[i], g) != source(buf_path[i + 1], g))
691       Записывает в b_is_a_path_at_all значение false
692       Записывает в b_feasible значение false
693       Записывает в b_correctly_extended значение false
694       Завершает вызов без значения
698 Записывает в b_is_a_path_at_all значение true
699 Записывает в b_feasible значение true
700 Записывает в b_correctly_extended значение false
701 Объявляет — Resource_Container current_resource_levels = initial_resource_levels;
702 Записывает в actual_final_resource_levels значение current_resource_levels
703 Цикл — for (size_t i = 0; i < i_size_ed_vec_path; ++i)
705   Записывает в ed_last_extended_arc значение buf_path[i]
706   Записывает в b_feasible значение ref(g, actual_final_resource_levels, current_resource_levels, buf_path[i])
708   Записывает в current_resource_levels значение actual_final_resource_levels
709   Если (!b_feasible)
710     Завершает вызов без значения
712 Если (b_result_must_be_equal_to_desired_final_resource_levels)
713   Записывает в b_correctly_extended значение actual_final_resource_levels == desired_final_resource_levels ? true : false
717 Иначе
719   Если (actual_final_resource_levels < desired_final_resource_levels || actual_final_resource_levels == desired_final_resource_levels)
721     Записывает в b_correctly_extended значение true
```

<a id="sym-1663870"></a>

## boost::random_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 36 · function

```
graph_traits<Graph>::vertex_descriptor boost::random_vertex(Graph & g,RandomNumGen & gen)
```

AST · строки 36–54

```
39 Если (num_vertices(g) > 1)
41   Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
42     Объявляет — std::size_t n = std::random(num_vertices(g));
43     Ветка препроцессора — #else
44       Объявляет — uniform_int<> distrib(0, num_vertices(g) - 1);
45       Объявляет — variate_generator< RandomNumGen&, uniform_int<> > rand_gen( gen, distrib);
47       Объявляет — std::size_t n = rand_gen();
49   Объявляет — typename graph_traits< Graph >::vertex_iterator i = vertices(g).first;
50   Возвращает *(boost::next(i, n))
52 Иначе
53   Возвращает *vertices(g).first
```

<a id="sym-1663871"></a>

## boost::random_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 57 · function

```
graph_traits<Graph>::edge_descriptor boost::random_edge(Graph & g,RandomNumGen & gen)
```

AST · строки 57–76

```
60 Если (num_edges(g) > 1)
62   Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x581))
63     Объявляет — typename graph_traits< Graph >::edges_size_type n = std::random(num_edges(g));
65     Ветка препроцессора — #else
66       Объявляет — uniform_int<> distrib(0, num_edges(g) - 1);
67       Объявляет — variate_generator< RandomNumGen&, uniform_int<> > rand_gen( gen, distrib);
69       Объявляет — typename graph_traits< Graph >::edges_size_type n = rand_gen();
71   Объявляет — typename graph_traits< Graph >::edge_iterator i = edges(g).first;
72   Возвращает *(boost::next(i, n))
74 Иначе
75   Возвращает *edges(g).first
```

<a id="sym-1663872"></a>

## boost::random_out_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 79 · function

```
graph_traits<Graph>::edge_descriptor boost::random_out_edge(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,RandomNumGen & gen)
```

AST · строки 79–90

```
82 Операция — typedef typename graph_traits< Graph >::degree_size_type degree_size_type;
83 Операция — typedef boost::uniform_int< degree_size_type > ui_type;
84 Объявляет — ui_type ui(0, out_degree(src, g) - 1);
85 Объявляет — boost::variate_generator< RandomNumGen&, ui_type > variate(gen, ui);
86 Объявляет — typename graph_traits< Graph >::out_edge_iterator it = out_edges(src, g).first;
88 Вызывает std::advance(it, variate())
89 Возвращает *it
```

<a id="sym-1663873"></a>

## boost::weighted_random_out_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 93 · function

```
graph_traits<Graph>::edge_descriptor boost::weighted_random_out_edge(Graph & g,typename graph_traits<Graph>::vertex_descriptor src,WeightMap weight,RandomNumGen & gen)
```

AST с фрагментами · строки 93–118

```
97 Операция — typedef typename property_traits< WeightMap >::value_type weight_type;
98 Объявляет — weight_type weight_sum(0);
99 Вложенное определение — BGL_FORALL_OUTEDGES_T(src, e, g, Graph) { weight_sum += get(weight, e); }
100 Операция — typedef boost::uniform_real<> ur_type;
101 Объявляет — ur_type ur(0, weight_sum);
102 Объявляет — boost::variate_generator< RandomNumGen&, ur_type > variate(gen, ur);
103 Объявляет — weight_type chosen_weight = variate();
104 Вложенное определение — BGL_FORALL_OUTEDGES_T(src, e, g, Graph)
116 Вызывает BOOST_ASSERT(false)
117 Возвращает typename graph_traits< Graph >::edge_descriptor()
```

<a id="sym-1663874"></a>

## boost::detail::dummy_property_copier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 126 · function

```
void boost::detail::dummy_property_copier::operator ()(const V1 &,const V2 &) const
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1663875"></a>

## boost::generate_random_graph1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 133 · function

```
void boost::generate_random_graph1(MutableGraph & g,typename graph_traits<MutableGraph>::vertices_size_type V,typename graph_traits<MutableGraph>::vertices_size_type E,RandNumGen & gen,bool allow_parallel=true,bool self_edges=false)
```

AST · строки 133–195

```
138 Операция — typedef graph_traits< MutableGraph > Traits;
139 Операция — typedef typename Traits::edge_descriptor edge_t;
140 Операция — typedef typename Traits::vertices_size_type v_size_t;
141 Операция — typedef typename Traits::edges_size_type e_size_t;
142 Операция — typedef typename Traits::vertex_descriptor vertex_descriptor;
148 Если (!allow_parallel)
151   Операция — typedef typename boost::graph_traits< MutableGraph >::directed_category dir;
153   Операция — typedef typename mpl::if_< is_convertible< dir, directed_tag >, directedS, undirectedS >::type select;
155   Объявляет — adjacency_list< setS, vecS, select > g2;
156   Вызывает generate_random_graph1(g2, V, E, gen, true, self_edges)
158   Вызывает copy_graph(g2, g, vertex_copy(detail::dummy_property_copier()) .edge_copy(detail::dummy_property_copier()))
162 Иначе
165   Цикл — for (v_size_t i = 0; i < V; ++i)
166     Вызывает add_vertex(g)
168   Объявляет — e_size_t not_inserted_counter = 0;
170   Объявляет — e_size_t num_vertices_squared = num_vertices(g) * num_vertices(g);
171   Цикл — for (e_size_t j = 0; j < E; /* Increment in body */)
173     Объявляет — vertex_descriptor a = random_vertex(g, gen), b;
174     Тело цикла — do
176       Записывает в b значение random_vertex(g, gen)
174     Условие продолжения — (self_edges == false && a == b)
178     Объявляет — edge_t e;
179     Объявляет — bool inserted;
180     Записывает в boost::tie(e, inserted) значение add_edge(a, b, g)
181     Если (inserted)
183       Операция — ++j
185     Иначе
187       Операция — ++not_inserted_counter
189     Если (not_inserted_counter >= num_vertices_squared)
191       Завершает вызов без значения
```

<a id="sym-1663876"></a>

## boost::generate_random_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 198 · function

```
void boost::generate_random_graph(MutableGraph & g,typename graph_traits<MutableGraph>::vertices_size_type V,typename graph_traits<MutableGraph>::vertices_size_type E,RandNumGen & gen,bool allow_parallel=true,bool self_edges=false)
```

Передаёт управление generate_random_graph1 с аргументами g, V, E, gen, allow_parallel, self_edges. Сам вызов записан как отдельная инструкция.

AST · строки 198–204

```
203 Вызывает generate_random_graph1(g, V, E, gen, allow_parallel, self_edges)
```

<a id="sym-1663877"></a>

## boost::generate_random_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 208 · function

```
void boost::generate_random_graph(MutableGraph & g,typename graph_traits<MutableGraph>::vertices_size_type V,typename graph_traits<MutableGraph>::vertices_size_type E,RandNumGen & gen,VertexOutputIterator vertex_out,EdgeOutputIterator edge_out,bool self_edges=false)
```

AST · строки 208–249

```
214 Операция — typedef graph_traits< MutableGraph > Traits;
215 Операция — typedef typename Traits::vertices_size_type v_size_t;
216 Операция — typedef typename Traits::edges_size_type e_size_t;
217 Операция — typedef typename Traits::vertex_descriptor vertex_t;
218 Операция — typedef typename Traits::edge_descriptor edge_t;
220 Цикл — for (v_size_t i = 0; i < V; ++i)
221   Записывает в *vertex_out++ значение add_vertex(g)
223 Объявляет — e_size_t not_inserted_counter = 0;
224 Объявляет — e_size_t num_vertices_squared = num_vertices(g) * num_vertices(g);
225 Цикл — for (e_size_t j = 0; j < E; /* Increment in body */)
227   Объявляет — vertex_t a = random_vertex(g, gen), b;
228   Тело цикла — do
230     Записывает в b значение random_vertex(g, gen)
228   Условие продолжения — (self_edges == false && a == b)
232   Объявляет — edge_t e;
233   Объявляет — bool inserted;
234   Записывает в boost::tie(e, inserted) значение add_edge(a, b, g)
235   Если (inserted)
237     Записывает в *edge_out++ значение std::make_pair(source(e, g), target(e, g))
238     Операция — ++j
240   Иначе
242     Операция — ++not_inserted_counter
244   Если (not_inserted_counter >= num_vertices_squared)
246     Завершает вызов без значения
```

<a id="sym-1663878"></a>

## boost::detail::randomize_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 255 · function

```
void boost::detail::randomize_property(G & g,RandomGenerator & rg,Property,vertex_property_tag)
```

AST · строки 255–264

```
258 Объявляет — typename property_map< G, Property >::type pm = get(Property(), g);
259 Объявляет — typename graph_traits< G >::vertex_iterator vi, ve;
260 Цикл — for (boost::tie(vi, ve) = vertices(g); vi != ve; ++vi)
262   Записывает в pm[*vi] значение rg()
```

<a id="sym-1663879"></a>

## boost::detail::randomize_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 267 · function

```
void boost::detail::randomize_property(G & g,RandomGenerator & rg,Property,edge_property_tag)
```

AST · строки 267–276

```
270 Объявляет — typename property_map< G, Property >::type pm = get(Property(), g);
271 Объявляет — typename graph_traits< G >::edge_iterator ei, ee;
272 Цикл — for (boost::tie(ei, ee) = edges(g); ei != ee; ++ei)
274   Записывает в pm[*ei] значение rg()
```

<a id="sym-1663880"></a>

## boost::randomize_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random.hpp, строка 280 · function

```
void boost::randomize_property(G & g,RandomGenerator & rg)
```

AST с фрагментами · строки 280–284

```
282 Фрагмент с неоднозначным синтаксисом — detail::randomize_property( g, rg, Property(), typename property_kind< Property >::type())
283 Операция — ;
```

<a id="sym-1663881"></a>

## boost::random_graph_layout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random_layout.hpp, строка 24 · function

```
void boost::random_graph_layout(const Graph & g,PositionMap position_map,const Topology & topology)
```

AST · строки 24–31

```
27 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1663882"></a>

## boost::detail::random_spanning_tree_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random_spanning_tree.hpp, строка 37 · function

```
void boost::detail::random_spanning_tree_internal(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,PredMap pred,ColorMap color,NextEdge next_edge)
```

AST с фрагментами · строки 37–78

```
41 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
44 Вызывает BOOST_ASSERT(num_vertices(g) >= 1)
47 Операция — typedef color_traits< typename property_traits< ColorMap >::value_type > color_gen;
49 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
49 Вызывает put(color, v, color_gen::white())
51 Объявляет — std::vector< vertex_descriptor > path;
53 Вызывает put(color, s, color_gen::black())
54 Вызывает put(pred, s, graph_traits< Graph >::null_vertex())
56 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1663883"></a>

## boost::random_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random_spanning_tree.hpp, строка 96 · function

```
void boost::random_spanning_tree(const Graph & g,Gen & gen,typename graph_traits<Graph>::vertex_descriptor root,PredMap pred,static_property_map<double>,ColorMap color)
```

AST · строки 96–102

```
100 Объявляет — unweighted_random_out_edge_gen< Graph, Gen > random_oe(gen);
101 Вызывает detail::random_spanning_tree_internal(g, root, pred, color, random_oe)
```

<a id="sym-1663884"></a>

## boost::random_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random_spanning_tree.hpp, строка 107 · function

```
void boost::random_spanning_tree(const Graph & g,Gen & gen,typename graph_traits<Graph>::vertex_descriptor root,PredMap pred,WeightMap weight,ColorMap color)
```

AST · строки 107–114

```
111 Объявляет — weighted_random_out_edge_gen< Graph, WeightMap, Gen > random_oe( weight, gen);
113 Вызывает detail::random_spanning_tree_internal(g, root, pred, color, random_oe)
```

<a id="sym-1663885"></a>

## boost::random_spanning_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/random_spanning_tree.hpp, строка 117 · function

```
void boost::random_spanning_tree(const Graph & g,Gen & gen,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 117–139

```
120 Объявляет — using namespace boost::graph::keywords;
121 Операция — typedef bgl_named_params< P, T, R > params_type;
122 Вызывает BOOST_GRAPH_DECLARE_CONVERTED_PARAMETERS(params_type, params)
123 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
124 Объявляет — vertex_descriptor default_vertex = *vertices(g).first;
125 Объявляет — vertex_descriptor start_vertex = arg_pack[_root_vertex | default_vertex];
126 Объявляет — typename boost::parameter::binding< arg_pack_type, boost::graph::keywords::tag::predecessor_map >::type pred_map = arg_pack[_predecessor_map];
129 Объявляет — static_property_map< double > default_weight_map(1.);
130 Объявляет — typename boost::parameter::value_type< arg_pack_type, boost::graph::keywords::tag::weight_map, static_property_map< double > >::type e_w_map = arg_pack[_weight_map | default_weight_map];
134 Объявляет — typename boost::detail::map_maker< Graph, arg_pack_type, boost::graph::keywords::tag::color_map, boost::default_color_type >::map_type c_map = boost::detail::make_color_map_from_arg_pack(g, arg_pack);
138 Вызывает random_spanning_tree(g, gen, start_vertex, pred_map, e_w_map, c_map)
```

<a id="sym-1663886"></a>

## boost::detail::read_dimacs_max_flow_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/read_dimacs.hpp, строка 36 · function

```
int boost::detail::read_dimacs_max_flow_internal(Graph & g,CapacityMap capacity,ReverseEdgeMap reverse_edge,typename graph_traits<Graph>::vertex_descriptor & src,typename graph_traits<Graph>::vertex_descriptor & sink,std::istream & in,bool require_source_and_sink,const std::string & problem_type)
```

AST · строки 36–342

```
45 Объявляет — const int ARC_FIELDS = 3;
46 Объявляет — const int NODE_FIELDS = 2;
47 Объявляет — const int P_FIELDS = 3;
49 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex_descriptor;
51 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
53 Объявляет — std::vector< vertex_descriptor > verts;
55 Объявляет — long m, n, /* number of edges and nodes */ i, head, tail, cap;
58 Объявляет — long no_lines = 0, /* no of current input line */ no_plines = 0, /* no of problem-lines */ no_nslines = 0, /* no of node-source-lines */ no_nklines = 0, /* no of node-source-lines */ no_alines = 0;
64 Объявляет — std::string in_line;
65 Объявляет — char pr_type[4];
66 Объявляет — char nd;
68 Объявляет — int k, /* temporary */ err_no;
72 Объявляет — const int EN1 = 0;
73 Объявляет — const int EN2 = 1;
74 Объявляет — const int EN3 = 2;
75 Объявляет — const int EN4 = 3;
79 Объявляет — const int EN8 = 7;
80 Объявляет — const int EN9 = 8;
81 Объявляет — const int EN11 = 9;
82 Объявляет — const int EN12 = 10;
84 Объявляет — const int EN14 = 12;
85 Объявляет — const int EN16 = 13;
86 Объявляет — const int EN15 = 14;
87 Объявляет — const int EN17 = 15;
88 Объявляет — const int EN18 = 16;
89 Объявляет — const int EN21 = 17;
90 Объявляет — const int EN19 = 18;
91 Объявляет — const int EN20 = 19;
92 Объявляет — const int EN22 = 20;
94 Объявляет — static const char* err_message[] = { /* 0*/ "more than one problem line.", /* 1*/ "wrong number of parameters in the problem line.", /* 2*/ "it is not a Max Flow problem line.", /* 3*/ "bad value of a parameter in the problem line.", /* 4*/ "can't obtain enough memory to solve this problem.", /* 5*/ "more than one line with the problem name.", /* 6*/ "can't read problem name.", /* 7*/ "problem description must be before node description.", /* 8*/ "this parser doesn't support multiply sources and sinks.", /* 9*/ "wrong number of parameters in the node line.", /*10*/ "wrong value of parameters in the node line.", /*11*/ " ", /*12*/ "source and sink descriptions must be before arc descriptions.", /*13*/ "too many arcs in the input.", /*14*/ "wrong number of parameters in the arc line.", /*15*/ "wrong value of parameters in the arc line.", /*16*/ "unknown line type in the input.", /*17*/ "reading error.", /*18*/ "not enough arcs in the input.", /*19*/ "source or sink doesn't have incident arcs.", /*20*/ "can't read anything from the input file." };
128 Цикл с условием — while (std::getline(in, in_line))
130   Операция — ++no_lines
132   Выбор ветви — switch (in_line[0])
134     Ветка 'c'
135     Ветка '\n'
136     Ветка '\0'
137       Выходит из ближайшего цикла или switch — break;
139     Ветка 'p'
140       Если (no_plines > 0)
143         Записывает в err_no значение EN1
144         Переходит к метке — goto error;
147       Записывает в no_plines значение 1
149       Если ( /* reading problem line: type of problem, no of nodes, no of arcs */ std::sscanf( in_line.c_str(), "%*c %3s %ld %ld", pr_type, &n, &m) != P_FIELDS)
157         Записывает в err_no значение EN2
158         Переходит к метке — goto error;
161       Если (pr_type != problem_type)
164         Записывает в err_no значение EN3
165         Переходит к метке — goto error;
168       Если (n <= 0 || m <= 0)
171         Записывает в err_no значение EN4
172         Переходит к метке — goto error;
176       Цикл — for (long vi = 0; vi < n; ++vi)
177         Вызывает verts.push_back(add_vertex(g))
179       Выходит из ближайшего цикла или switch — break;
181     Ветка 'n'
182       Если (no_plines == 0)
185         Записывает в err_no значение EN8
186         Переходит к метке — goto error;
190       Записывает в k значение std::sscanf(in_line.c_str(), "%*c %ld %c", &i, &nd)
191       Операция — --i
192       Если (k < NODE_FIELDS)
195         Записывает в err_no значение EN11
196         Переходит к метке — goto error;
199       Если (i < 0 || i > n)
202         Записывает в err_no значение EN12
203         Переходит к метке — goto error;
206       Выбор ветви — switch (nd)
208         Ветка 's'
210           Если (no_nslines != 0)
213             Записывает в err_no значение EN9
214             Переходит к метке — goto error;
217           Записывает в no_nslines значение 1
218           Записывает в src значение verts[i]
219           Выходит из ближайшего цикла или switch — break;
221         Ветка 't'
223           Если (no_nklines != 0)
226             Записывает в err_no значение EN9
227             Переходит к метке — goto error;
230           Записывает в no_nklines значение 1
231           Записывает в sink значение verts[i]
232           Выходит из ближайшего цикла или switch — break;
234         Ветка default
236           Записывает в err_no значение EN12
237           Переходит к метке — goto error;
239       Выходит из ближайшего цикла или switch — break;
241     Ветка 'a'
242       Если (require_source_and_sink && (no_nslines == 0 || no_nklines == 0))
246         Записывает в err_no значение EN14
247         Переходит к метке — goto error;
250       Если (no_alines >= m)
253         Записывает в err_no значение EN16
254         Переходит к метке — goto error;
257       Если ( /* reading an arc description */ std::sscanf( in_line.c_str(), "%*c %ld %ld %ld", &tail, &head, &cap) != ARC_FIELDS)
264         Записывает в err_no значение EN15
265         Переходит к метке — goto error;
268       Операция — --tail
269       Операция — --head
270       Если (tail < 0 || tail > n || head < 0 || head > n)
273         Записывает в err_no значение EN17
274         Переходит к метке — goto error;
278       Объявляет — edge_descriptor e1, e2;
279       Объявляет — bool in1, in2;
280       Записывает в boost::tie(e1, in1) значение add_edge(verts[tail], verts[head], g)
281       Записывает в boost::tie(e2, in2) значение add_edge(verts[head], verts[tail], g)
282       Если (!in1 || !in2)
284         Операция — std::cerr << "unable to add edge (" << head << "," << tail << ")" << std::endl
286         Возвращает -1
288       Записывает в capacity[e1] значение cap
289       Записывает в capacity[e2] значение 0
290       Записывает в reverse_edge[e1] значение e2
291       Записывает в reverse_edge[e2] значение e1
293       Операция — ++no_alines
294       Выходит из ближайшего цикла или switch — break;
296     Ветка default
298       Записывает в err_no значение EN18
299       Переходит к метке — goto error;
306 Если (in.eof() == 0)
308   Записывает в err_no значение EN21
309   Переходит к метке — goto error;
312 Если (no_lines == 0)
314   Записывает в err_no значение EN22
315   Переходит к метке — goto error;
318 Если (no_alines < m)
320   Записывает в err_no значение EN19
321   Переходит к метке — goto error;
324 Если (require_source_and_sink && (out_degree(src, g) == 0 || out_degree(sink, g) == 0))
328   Записывает в err_no значение EN20
329   Переходит к метке — goto error;
333 Возвращает (0)
336 Операция — error: /* error found reading input */ std::printf( "\nline %ld of input - %s\n", no_lines, err_message[err_no]);
341 Возвращает -1
```

<a id="sym-1663887"></a>

## boost::read_dimacs_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/read_dimacs.hpp, строка 348 · function

```
int boost::read_dimacs_max_flow(Graph & g,CapacityMap capacity,ReverseEdgeMap reverse_edge,typename graph_traits<Graph>::vertex_descriptor & src,typename graph_traits<Graph>::vertex_descriptor & sink,std::istream & in=std::cin)
```

Возвращает результат detail::read_dimacs_max_flow_internal с аргументами  g, capacity, reverse_edge, src, sink, in, true, "max". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–356

```
354 Возвращает detail::read_dimacs_max_flow_internal( g, capacity, reverse_edge, src, sink, in, true, "max")
```

<a id="sym-1663888"></a>

## boost::read_dimacs_min_cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/read_dimacs.hpp, строка 359 · function

```
int boost::read_dimacs_min_cut(Graph & g,CapacityMap capacity,ReverseEdgeMap reverse_edge,std::istream & in=std::cin)
```

AST · строки 359–366

```
362 Объявляет — typename graph_traits< Graph >::vertex_descriptor dummy_src, dummy_sink;
364 Возвращает detail::read_dimacs_max_flow_internal( g, capacity, reverse_edge, dummy_src, dummy_sink, in, false, "cut")
```

<a id="sym-1663889"></a>

## boost::closed_plus::closed_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 27 · function

```
boost::closed_plus::closed_plus()
```

AST · строки 27–27

```
27 Инициализирует — : inf((std::numeric_limits< T >::max)())
27 Пустое тело функции.
```

<a id="sym-1663890"></a>

## boost::closed_plus::closed_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 28 · function

```
boost::closed_plus::closed_plus(T inf)
```

AST · строки 28–28

```
28 Инициализирует — : inf(inf)
28 Пустое тело функции.
```

<a id="sym-1663891"></a>

## boost::closed_plus::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 30 · function

```
T boost::closed_plus::operator ()(const T & a,const T & b) const
```

AST · строки 30–38

```
32 Объявляет — using namespace std;
33 Если (a == inf)
34   Возвращает inf
35 Если (b == inf)
36   Возвращает inf
37 Возвращает a + b
```

<a id="sym-1663892"></a>

## boost::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 43 · function

```
bool boost::relax(typename graph_traits<Graph>::edge_descriptor e,const Graph & g,const WeightMap & w,PredecessorMap & p,DistanceMap & d,const BinaryFunction & combine,const BinaryPredicate & compare)
```

AST · строки 43–89

```
47 Операция — typedef typename graph_traits< Graph >::directed_category DirCat;
48 Объявляет — bool is_undirected = is_same< DirCat, undirected_tag >::value;
49 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
50 Объявляет — Vertex u = source(e, g), v = target(e, g);
51 Операция — typedef typename property_traits< DistanceMap >::value_type D;
52 Операция — typedef typename property_traits< WeightMap >::value_type W;
53 Объявляет — const D d_u = get(d, u);
54 Объявляет — const D d_v = get(d, v);
55 Объявляет — const W& w_e = get(w, e);
61 Если (compare(combine(d_u, w_e), d_v))
63   Вызывает put(d, v, combine(d_u, w_e))
64   Если (compare(get(d, v), d_v))
66     Вызывает put(p, v, u)
67     Возвращает true
69   Иначе
71     Возвращает false
74 Иначе
74   Если (is_undirected && compare(combine(d_v, w_e), d_u))
76     Вызывает put(d, u, combine(d_v, w_e))
77     Если (compare(get(d, u), d_u))
79       Вызывает put(p, u, v)
80       Возвращает true
82     Иначе
84       Возвращает false
87   Иначе
88     Возвращает false
```

<a id="sym-1663893"></a>

## boost::relax_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 93 · function

```
bool boost::relax_target(typename graph_traits<Graph>::edge_descriptor e,const Graph & g,const WeightMap & w,PredecessorMap & p,DistanceMap & d,const BinaryFunction & combine,const BinaryPredicate & compare)
```

AST · строки 93–120

```
97 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
98 Операция — typedef typename property_traits< DistanceMap >::value_type D;
99 Операция — typedef typename property_traits< WeightMap >::value_type W;
100 Объявляет — const Vertex u = source(e, g);
101 Объявляет — const Vertex v = target(e, g);
102 Объявляет — const D d_u = get(d, u);
103 Объявляет — const D d_v = get(d, v);
104 Объявляет — const W& w_e = get(w, e);
110 Если (compare(combine(d_u, w_e), d_v))
112   Вызывает put(d, v, combine(d_u, w_e))
113   Если (compare(get(d, v), d_v))
115     Вызывает put(p, v, u)
116     Возвращает true
119 Возвращает false
```

<a id="sym-1663894"></a>

## boost::relax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/relax.hpp, строка 124 · function

```
bool boost::relax(typename graph_traits<Graph>::edge_descriptor e,const Graph & g,WeightMap w,PredecessorMap p,DistanceMap d)
```

AST · строки 124–131

```
127 Операция — typedef typename property_traits< DistanceMap >::value_type D;
128 Операция — typedef closed_plus< D > Combine;
129 Операция — typedef std::less< D > Compare;
130 Возвращает relax(e, g, w, p, d, Combine(), Compare())
```

<a id="sym-1663895"></a>

## boost::detail::reverse_graph_edge_descriptor::reverse_graph_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 37 · function

```
boost::detail::reverse_graph_edge_descriptor::reverse_graph_edge_descriptor(const EdgeDesc & underlying_descx=EdgeDesc ())
```

AST · строки 37–41

```
39 Инициализирует — : underlying_descx(underlying_descx)
40 Пустое тело функции.
```

<a id="sym-1663896"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 43 · function

```
bool boost::detail::operator ==(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор == для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 43–47

```
46 Возвращает a.underlying_descx == b.underlying_descx
```

<a id="sym-1663897"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 48 · function

```
bool boost::detail::operator !=(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор != для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 48–52

```
51 Возвращает a.underlying_descx != b.underlying_descx
```

<a id="sym-1663898"></a>

## boost::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 53 · function

```
bool boost::detail::operator <(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор < для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 53–57

```
56 Возвращает a.underlying_descx < b.underlying_descx
```

<a id="sym-1663899"></a>

## boost::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 58 · function

```
bool boost::detail::operator >(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор > для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 58–62

```
61 Возвращает a.underlying_descx > b.underlying_descx
```

<a id="sym-1663900"></a>

## boost::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 63 · function

```
bool boost::detail::operator <=(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор <= для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 63–67

```
66 Возвращает a.underlying_descx <= b.underlying_descx
```

<a id="sym-1663901"></a>

## boost::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 68 · function

```
bool boost::detail::operator >=(const reverse_graph_edge_descriptor & a,const reverse_graph_edge_descriptor & b)
```

Результат определяет оператор >= для левого операнда a.underlying_descx и правого операнда b.underlying_descx.

AST · строки 68–72

```
71 Возвращает a.underlying_descx >= b.underlying_descx
```

<a id="sym-1663902"></a>

## boost::detail::reverse_graph_edge_descriptor_maker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 79 · function

```
reverse_graph_edge_descriptor<EdgeDesc> boost::detail::reverse_graph_edge_descriptor_maker::operator ()(const EdgeDesc & ed) const
```

AST · строки 79–83

```
82 Возвращает reverse_graph_edge_descriptor< EdgeDesc >(ed)
```

<a id="sym-1663903"></a>

## boost::detail::reverse_edge_iter_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 91 · function

```
std::pair<transform_iterator<reverse_graph_edge_descriptor_maker<EdgeDesc>,Iter>,transform_iterator<reverse_graph_edge_descriptor_maker<EdgeDesc>,Iter>> boost::detail::reverse_edge_iter_pair(const std::pair<Iter,Iter> & ip)
```

AST · строки 91–98

```
93 Возвращает std::make_pair( make_transform_iterator( ip.first, reverse_graph_edge_descriptor_maker< EdgeDesc >()), make_transform_iterator( ip.second, reverse_graph_edge_descriptor_maker< EdgeDesc >()))
```

<a id="sym-1663904"></a>

## boost::detail::get_underlying_descriptor_from_reverse_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 105 · function

```
Desc boost::detail::get_underlying_descriptor_from_reverse_descriptor::convert(const Desc & d)
```

AST · строки 105–105

```
105 Возвращает d
```

<a id="sym-1663905"></a>

## boost::detail::get_underlying_descriptor_from_reverse_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 112 · function

```
Desc boost::detail::get_underlying_descriptor_from_reverse_descriptor::convert(const reverse_graph_edge_descriptor<Desc> & d)
```

AST · строки 112–115

```
114 Возвращает d.underlying_descx
```

<a id="sym-1663906"></a>

## boost::reverse_graph::reverse_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 154 · function

```
boost::reverse_graph::reverse_graph(GraphRef g)
```

AST · строки 154–154

```
154 Инициализирует — : m_g(g)
154 Пустое тело функции.
```

<a id="sym-1663907"></a>

## boost::reverse_graph::reverse_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 157 · function

```
boost::reverse_graph::reverse_graph(const reverse_graph<BidirectionalGraph,BidirectionalGraph &> & o)
```

AST · строки 157–161

```
159 Инициализирует — : m_g(o.m_g)
160 Пустое тело функции.
```

<a id="sym-1663908"></a>

## boost::reverse_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 212 · function

```
graph::detail::bundled_result<BidirectionalGraph,typename detail::get_underlying_descriptor_from_reverse_descriptor<Descriptor>::type>::type & boost::reverse_graph::operator [](Descriptor x)
```

AST · строки 212–216

```
214 Возвращает m_g[detail::get_underlying_descriptor_from_reverse_descriptor< Descriptor >::convert(x)]
```

<a id="sym-1663909"></a>

## boost::reverse_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 222 · function

```
graph::detail::bundled_result<BidirectionalGraph,typename detail::get_underlying_descriptor_from_reverse_descriptor<Descriptor>::type>::type const & boost::reverse_graph::operator [](Descriptor x) const
```

AST · строки 222–226

```
224 Возвращает m_g[detail::get_underlying_descriptor_from_reverse_descriptor< Descriptor >::convert(x)]
```

<a id="sym-1663910"></a>

## boost::reverse_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 229 · function

```
vertex_descriptor boost::reverse_graph::null_vertex()
```

Возвращает результат Traits::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает Traits::null_vertex()
```

<a id="sym-1663911"></a>

## boost::make_reverse_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 278 · function

```
reverse_graph<BidirectionalGraph> boost::make_reverse_graph(const BidirectionalGraph & g)
```

AST · строки 278–282

```
281 Возвращает reverse_graph< BidirectionalGraph >(g)
```

<a id="sym-1663912"></a>

## boost::make_reverse_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 286 · function

```
reverse_graph<BidirectionalGraph,BidirectionalGraph &> boost::make_reverse_graph(BidirectionalGraph & g)
```

AST · строки 286–289

```
288 Возвращает reverse_graph< BidirectionalGraph, BidirectionalGraph& >(g)
```

<a id="sym-1663913"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 294 · function

```
std::pair<typename reverse_graph<BidirectionalGraph>::vertex_iterator,typename reverse_graph<BidirectionalGraph>::vertex_iterator> boost::vertices(const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат vertices с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает vertices(g.m_g)
```

<a id="sym-1663914"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 302 · function

```
std::pair<typename reverse_graph<BidirectionalGraph>::edge_iterator,typename reverse_graph<BidirectionalGraph>::edge_iterator> boost::edges(const reverse_graph<BidirectionalGraph,GRef> & g)
```

AST · строки 302–307

```
304 Возвращает detail::reverse_edge_iter_pair< typename graph_traits< BidirectionalGraph >::edge_descriptor >( edges(g.m_g))
```

<a id="sym-1663915"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 313 · function

```
std::pair<typename reverse_graph<BidirectionalGraph>::out_edge_iterator,typename reverse_graph<BidirectionalGraph>::out_edge_iterator> boost::out_edges(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

AST · строки 313–320

```
317 Возвращает detail::reverse_edge_iter_pair< typename graph_traits< BidirectionalGraph >::edge_descriptor >( in_edges(u, g.m_g))
```

<a id="sym-1663916"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 324 · function

```
graph_traits<BidirectionalGraph>::vertices_size_type boost::num_vertices(const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат num_vertices с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает num_vertices(g.m_g)
```

<a id="sym-1663917"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 330 · function

```
reverse_graph<BidirectionalGraph>::edges_size_type boost::num_edges(const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат num_edges с аргументами g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–334

```
333 Возвращает num_edges(g.m_g)
```

<a id="sym-1663918"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 337 · function

```
graph_traits<BidirectionalGraph>::degree_size_type boost::out_degree(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат in_degree с аргументами u, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–342

```
341 Возвращает in_degree(u, g.m_g)
```

<a id="sym-1663919"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 345 · function

```
graph_traits<BidirectionalGraph>::vertex_descriptor boost::vertex(const typename graph_traits<BidirectionalGraph>::vertices_size_type v,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат vertex с аргументами v, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–350

```
349 Возвращает vertex(v, g.m_g)
```

<a id="sym-1663920"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 356 · function

```
std::pair<typename graph_traits<reverse_graph<BidirectionalGraph,GRef>>::edge_descriptor,bool> boost::edge(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const typename graph_traits<BidirectionalGraph>::vertex_descriptor v,const reverse_graph<BidirectionalGraph,GRef> & g)
```

AST · строки 356–367

```
360 Операция — typedef typename graph_traits< BidirectionalGraph >::edge_descriptor underlying_edge_descriptor;
362 Объявляет — std::pair< underlying_edge_descriptor, bool > e = edge(v, u, g.m_g);
363 Возвращает std::make_pair( detail::reverse_graph_edge_descriptor< underlying_edge_descriptor >( e.first), e.second)
```

<a id="sym-1663921"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 373 · function

```
std::pair<typename reverse_graph<BidirectionalGraph>::in_edge_iterator,typename reverse_graph<BidirectionalGraph>::in_edge_iterator> boost::in_edges(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

AST · строки 373–379

```
376 Возвращает detail::reverse_edge_iter_pair< typename graph_traits< BidirectionalGraph >::edge_descriptor >( out_edges(u, g.m_g))
```

<a id="sym-1663922"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 385 · function

```
std::pair<typename reverse_graph<BidirectionalGraph,GRef>::adjacency_iterator,typename reverse_graph<BidirectionalGraph,GRef>::adjacency_iterator> boost::adjacent_vertices(typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

AST · строки 385–396

```
389 Операция — typedef reverse_graph< BidirectionalGraph, GRef > Graph;
390 Объявляет — typename graph_traits< Graph >::out_edge_iterator first, last;
391 Записывает в boost::tie(first, last) значение out_edges(u, g)
392 Операция — typedef typename graph_traits< Graph >::adjacency_iterator adjacency_iterator;
394 Возвращает std::make_pair(adjacency_iterator(first, const_cast< Graph* >(&g)), adjacency_iterator(last, const_cast< Graph* >(&g)))
```

<a id="sym-1663923"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 399 · function

```
graph_traits<BidirectionalGraph>::degree_size_type boost::in_degree(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат out_degree с аргументами u, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–404

```
403 Возвращает out_degree(u, g.m_g)
```

<a id="sym-1663924"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 407 · function

```
graph_traits<BidirectionalGraph>::vertex_descriptor boost::source(const detail::reverse_graph_edge_descriptor<Edge> & e,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат target с аргументами e.underlying_descx, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–412

```
411 Возвращает target(e.underlying_descx, g.m_g)
```

<a id="sym-1663925"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 415 · function

```
graph_traits<BidirectionalGraph>::vertex_descriptor boost::target(const detail::reverse_graph_edge_descriptor<Edge> & e,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат source с аргументами e.underlying_descx, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–420

```
419 Возвращает source(e.underlying_descx, g.m_g)
```

<a id="sym-1663926"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 423 · function

```
graph_traits<BidirectionalGraph>::degree_size_type boost::degree(const typename graph_traits<BidirectionalGraph>::vertex_descriptor u,const reverse_graph<BidirectionalGraph,GRef> & g)
```

Возвращает результат degree с аргументами u, g.m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–428

```
427 Возвращает degree(u, g.m_g)
```

<a id="sym-1663927"></a>

## boost::detail::reverse_graph_edge_property_map::reverse_graph_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 446 · function

```
boost::detail::reverse_graph_edge_property_map::reverse_graph_edge_property_map(const PM & pm)
```

AST · строки 446–449

```
447 Инициализирует — : underlying_pm(pm)
448 Пустое тело функции.
```

<a id="sym-1663928"></a>

## boost::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 451 · function

```
reference boost::detail::get(const reverse_graph_edge_property_map & m,const key_type & e)
```

Возвращает результат get с аргументами m.underlying_pm, e.underlying_descx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–455

```
454 Возвращает get(m.underlying_pm, e.underlying_descx)
```

<a id="sym-1663929"></a>

## boost::detail::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 457 · function

```
void boost::detail::put(const reverse_graph_edge_property_map & m,const key_type & e,const value_type & v)
```

Передаёт управление put с аргументами m.underlying_pm, e.underlying_descx, v. Сам вызов записан как отдельная инструкция.

AST · строки 457–461

```
460 Вызывает put(m.underlying_pm, e.underlying_descx, v)
```

<a id="sym-1663930"></a>

## boost::detail::reverse_graph_edge_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 463 · function

```
reference boost::detail::reverse_graph_edge_property_map::operator [](const key_type & k) const
```

AST · строки 463–466

```
465 Возвращает (this->underlying_pm)[k.underlying_descx]
```

<a id="sym-1663931"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 512 · function

```
disable_if<is_same<Property,edge_underlying_t>,typename property_map<reverse_graph<BidirGraph,GRef>,Property>::type>::type boost::get(Property p,reverse_graph<BidirGraph,GRef> & g)
```

AST с фрагментами · строки 512–516

```
514 Возвращает typename property_map< reverse_graph< BidirGraph, GRef >, Property >::type(get(p, g.m_g))
```

<a id="sym-1663932"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 522 · function

```
disable_if<is_same<Property,edge_underlying_t>,typename property_map<reverse_graph<BidirGraph,GRef>,Property>::const_type>::type boost::get(Property p,const reverse_graph<BidirGraph,GRef> & g)
```

AST с фрагментами · строки 522–527

```
524 Объявляет — const BidirGraph& gref = g.m_g;
525 Возвращает typename property_map< reverse_graph< BidirGraph, GRef >, Property >::const_type(get(p, gref))
```

<a id="sym-1663933"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 534 · function

```
boost::get(Property p,const reverse_graph<BidirectionalGraph,GRef> & g,const Key & k)
```

AST · строки 534–538

```
537 Возвращает get(get(p, g), k)
```

<a id="sym-1663934"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 542 · function

```
void boost::put(Property p,reverse_graph<BidirectionalGraph,GRef> & g,const Key & k,const Value & val)
```

AST · строки 542–546

```
545 Вызывает put(get(p, g), k, val)
```

<a id="sym-1663935"></a>

## boost::detail::underlying_edge_desc_map_type::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 554 · function

```
E boost::detail::underlying_edge_desc_map_type::operator [](const reverse_graph_edge_descriptor<E> & k) const
```

AST · строки 554–557

```
556 Возвращает k.underlying_descx
```

<a id="sym-1663936"></a>

## boost::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 561 · function

```
E boost::detail::get(underlying_edge_desc_map_type<E> m,const reverse_graph_edge_descriptor<E> & k)
```

Возвращает результат индексирования m значением k. Проверка допустимости индекса внутри оператора [] зависит от типа m.

AST · строки 561–565

```
564 Возвращает m[k]
```

<a id="sym-1663937"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 600 · function

```
enable_if<is_reverse_graph<G>,detail::underlying_edge_desc_map_type<typename graph_traits<typename G::base_type>::edge_descriptor>>::type boost::get(edge_underlying_t,G &)
```

AST · строки 600–604

```
602 Возвращает detail::underlying_edge_desc_map_type< typename graph_traits< typename G::base_type >::edge_descriptor >()
```

<a id="sym-1663938"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 609 · function

```
enable_if<is_reverse_graph<G>,typename graph_traits<typename G::base_type>::edge_descriptor>::type boost::get(edge_underlying_t,G &,const typename graph_traits<G>::edge_descriptor & k)
```

AST · строки 609–612

```
611 Возвращает k.underlying_descx
```

<a id="sym-1663939"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 618 · function

```
enable_if<is_reverse_graph<G>,detail::underlying_edge_desc_map_type<typename graph_traits<typename G::base_type>::edge_descriptor>>::type boost::get(edge_underlying_t,const G &)
```

AST · строки 618–622

```
620 Возвращает detail::underlying_edge_desc_map_type< typename graph_traits< typename G::base_type >::edge_descriptor >()
```

<a id="sym-1663940"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 627 · function

```
enable_if<is_reverse_graph<G>,typename graph_traits<typename G::base_type>::edge_descriptor>::type boost::get(edge_underlying_t,const G &,const typename graph_traits<G>::edge_descriptor & k)
```

AST · строки 627–631

```
630 Возвращает k.underlying_descx
```

<a id="sym-1663941"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 637 · function

```
void boost::set_property(const reverse_graph<BidirectionalGraph,GRef> & g,Tag tag,const Value & value)
```

Передаёт управление set_property с аргументами g.m_g, tag, value. Сам вызов записан как отдельная инструкция.

AST · строки 637–641

```
640 Вызывает set_property(g.m_g, tag, value)
```

<a id="sym-1663942"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/reverse_graph.hpp, строка 648 · function

```
boost::get_property(const reverse_graph<BidirectionalGraph,GRef> & g,Tag tag)
```

Возвращает результат get_property с аргументами g.m_g, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает get_property(g.m_g, tag)
```

<a id="sym-1663943"></a>

## int_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 32 · function

```
int int_log2(IntegerType n)
```

AST · строки 32–41

```
34 Объявляет — int l = 0;
35 Цикл с условием — while (n > 0)
37   Операция — ++l
38   Обновляет n операцией >>= с 1
40 Возвращает l - 1
```

<a id="sym-1663944"></a>

## keep_all_edges::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 45 · function

```
bool keep_all_edges::operator ()(const T &,const T &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1663945"></a>

## keep_local_edges::keep_local_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 51 · function

```
keep_local_edges::keep_local_edges(const Distribution & distrib,const ProcessId & id)
```

AST · строки 51–54

```
52 Инициализирует — : distrib(distrib), id(id)
53 Пустое тело функции.
```

<a id="sym-1663946"></a>

## keep_local_edges::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 56 · function

```
bool keep_local_edges::operator ()(const T & x,const T & y)
```

AST · строки 56–59

```
58 Возвращает distrib(x) == id || distrib(y) == id
```

<a id="sym-1663947"></a>

## generate_permutation_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 67 · function

```
void generate_permutation_vector(RandomGenerator & gen,std::vector<T> & vertexPermutation,T n)
```

AST · строки 67–83

```
70 Объявляет — using boost::uniform_int;
72 Вызывает vertexPermutation.resize(n)
75 Объявляет — uniform_int< T > rand_vertex(0, n - 1);
76 Цикл — for (T i = 0; i < n; ++i)
77   Записывает в vertexPermutation[i] значение i
81 Цикл — for (T i = 0; i < n; ++i)
82   Вызывает std::swap(vertexPermutation[i], vertexPermutation[rand_vertex(gen)])
```

<a id="sym-1663948"></a>

## generate_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 86 · function

```
std::pair<T,T> generate_edge(shared_ptr<uniform_01<RandomGenerator>> prob,T n,unsigned int SCALE,double a,double b,double c,double d)
```

AST · строки 86–128

```
90 Объявляет — T u = 0, v = 0;
91 Объявляет — T step = n / 2;
92 Цикл — for (unsigned int j = 0; j < SCALE; ++j)
94   Объявляет — double p = (*prob)();
96   Если (p < a)
97     Операция — ;
98   Иначе
98     Если (p >= a && p < a + b)
99       Обновляет v операцией += с step
100     Иначе
100       Если (p >= a + b && p < a + b + c)
101         Обновляет u операцией += с step
102       Иначе
104         Обновляет u операцией += с step
105         Обновляет v операцией += с step
108   Обновляет step операцией /= с 2
112   Обновляет a операцией *= с 0.9 + 0.2 * (*prob)()
113   Обновляет b операцией *= с 0.9 + 0.2 * (*prob)()
114   Обновляет c операцией *= с 0.9 + 0.2 * (*prob)()
115   Обновляет d операцией *= с 0.9 + 0.2 * (*prob)()
117   Объявляет — double S = a + b + c + d;
119   Обновляет a операцией /= с S
120   Обновляет b операцией /= с S
121   Обновляет c операцией /= с S
124   Записывает в d значение 1. - a - b - c
127 Возвращает std::make_pair(u, v)
```

<a id="sym-1663949"></a>

## boost::rmat_iterator::rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 158 · function

```
boost::rmat_iterator::rmat_iterator()
```

AST · строки 158–158

```
158 Инициализирует — : gen(), edge(0)
158 Пустое тело функции.
```

<a id="sym-1663950"></a>

## boost::rmat_iterator::rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 161 · function

```
boost::rmat_iterator::rmat_iterator(RandomGenerator & gen,vertices_size_type n,edges_size_type m,double a,double b,double c,double d,bool permute_vertices=true)
```

AST · строки 161–196

```
163 Инициализирует — : gen() , n(n) , a(a) , b(b) , c(c) , d(d) , edge(m) , permute_vertices(permute_vertices) , SCALE(int_log2(n))
174 Вызывает this->gen.reset(new uniform_01< RandomGenerator >(gen))
179 Если (permute_vertices)
180   Вызывает generate_permutation_vector(gen, vertexPermutation, n)
186 Объявляет — vertices_size_type u, v;
187 Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
189 Если (permute_vertices)
190   Записывает в current значение std::make_pair(vertexPermutation[u], vertexPermutation[v])
192 Иначе
193   Записывает в current значение std::make_pair(u, v)
195 Операция — --edge
```

<a id="sym-1663951"></a>

## boost::rmat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 198 · function

```
reference boost::rmat_iterator::operator *() const
```

AST · строки 198–198

```
198 Возвращает current
```

<a id="sym-1663952"></a>

## boost::rmat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 199 · function

```
pointer boost::rmat_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 199–199

```
199 Возвращает &current
```

<a id="sym-1663953"></a>

## boost::rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 201 · function

```
rmat_iterator & boost::rmat_iterator::operator ++()
```

Границы Ctags · строки 201–215

```
203 Объявляет — vertices_size_type u, v;
204 Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
206 Если (permute_vertices)
207   Записывает в current значение std::make_pair(vertexPermutation[u], vertexPermutation[v])
209 Иначе
210   Записывает в current значение std::make_pair(u, v)
212 Операция — --edge
214 Возвращает *this
```

<a id="sym-1663954"></a>

## boost::rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 217 · function

```
rmat_iterator boost::rmat_iterator::operator ++(int)
```

AST · строки 217–222

```
219 Объявляет — rmat_iterator temp(*this);
220 Операция — ++(*this)
221 Возвращает temp
```

<a id="sym-1663955"></a>

## boost::rmat_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 224 · function

```
bool boost::rmat_iterator::operator ==(const rmat_iterator & other) const
```

Результат определяет оператор == для левого операнда edge и правого операнда other.edge.

AST · строки 224–227

```
226 Возвращает edge == other.edge
```

<a id="sym-1663956"></a>

## boost::rmat_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 229 · function

```
bool boost::rmat_iterator::operator !=(const rmat_iterator & other) const
```

AST · строки 229–232

```
231 Возвращает !(*this == other)
```

<a id="sym-1663957"></a>

## boost::sort_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 251 · function

```
bool boost::sort_pair::operator ()(const std::pair<T,T> & x,const std::pair<T,T> & y)
```

AST · строки 251–257

```
253 Если (x.first == y.first)
254   Возвращает x.second > y.second
255 Иначе
256   Возвращает x.first > y.first
```

<a id="sym-1663958"></a>

## boost::sorted_rmat_iterator::sorted_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 277 · function

```
boost::sorted_rmat_iterator::sorted_rmat_iterator()
```

AST · строки 277–280

```
278 Инициализирует — : gen(), values(sort_pair< vertices_size_type >()), done(true)
279 Пустое тело функции.
```

<a id="sym-1663959"></a>

## boost::sorted_rmat_iterator::sorted_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 283 · function

```
boost::sorted_rmat_iterator::sorted_rmat_iterator(RandomGenerator & gen,vertices_size_type n,edges_size_type m,double a,double b,double c,double d,bool permute_vertices=true,EdgePredicate ep=keep_all_edges ())
```

AST · строки 283–325

```
286 Инициализирует — : gen() , permute_vertices(permute_vertices) , values(sort_pair< vertices_size_type >()) , done(false)
295 Вызывает this->gen.reset(new uniform_01< RandomGenerator >(gen))
297 Объявляет — std::vector< vertices_size_type > vertexPermutation;
298 Если (permute_vertices)
299   Вызывает generate_permutation_vector(gen, vertexPermutation, n)
302 Объявляет — int SCALE = int_log2(n);
304 Цикл — for (edges_size_type i = 0; i < m; ++i)
307   Объявляет — vertices_size_type u, v;
308   Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
310   Если (permute_vertices)
312     Если (ep(vertexPermutation[u], vertexPermutation[v]))
313       Вызывает values.push(std::make_pair( vertexPermutation[u], vertexPermutation[v]))
316   Иначе
318     Если (ep(u, v))
319       Вызывает values.push(std::make_pair(u, v))
323 Записывает в current значение values.top()
324 Вызывает values.pop()
```

<a id="sym-1663960"></a>

## boost::sorted_rmat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 327 · function

```
reference boost::sorted_rmat_iterator::operator *() const
```

AST · строки 327–327

```
327 Возвращает current
```

<a id="sym-1663961"></a>

## boost::sorted_rmat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 328 · function

```
pointer boost::sorted_rmat_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 328–328

```
328 Возвращает &current
```

<a id="sym-1663962"></a>

## boost::sorted_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 330 · function

```
sorted_rmat_iterator & boost::sorted_rmat_iterator::operator ++()
```

Границы Ctags · строки 330–341

```
332 Если (!values.empty())
334   Записывает в current значение values.top()
335   Вызывает values.pop()
337 Иначе
338   Записывает в done значение true
340 Возвращает *this
```

<a id="sym-1663963"></a>

## boost::sorted_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 343 · function

```
sorted_rmat_iterator boost::sorted_rmat_iterator::operator ++(int)
```

AST · строки 343–348

```
345 Объявляет — sorted_rmat_iterator temp(*this);
346 Операция — ++(*this)
347 Возвращает temp
```

<a id="sym-1663964"></a>

## boost::sorted_rmat_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 350 · function

```
bool boost::sorted_rmat_iterator::operator ==(const sorted_rmat_iterator & other) const
```

AST · строки 350–353

```
352 Возвращает values.empty() && other.values.empty() && done && other.done
```

<a id="sym-1663965"></a>

## boost::sorted_rmat_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 355 · function

```
bool boost::sorted_rmat_iterator::operator !=(const sorted_rmat_iterator & other) const
```

AST · строки 355–358

```
357 Возвращает !(*this == other)
```

<a id="sym-1663966"></a>

## boost::unique_rmat_iterator::unique_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 391 · function

```
boost::unique_rmat_iterator::unique_rmat_iterator()
```

AST · строки 391–391

```
391 Инициализирует — : gen(), done(true)
391 Пустое тело функции.
```

<a id="sym-1663967"></a>

## boost::unique_rmat_iterator::unique_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 394 · function

```
boost::unique_rmat_iterator::unique_rmat_iterator(RandomGenerator & gen,vertices_size_type n,edges_size_type m,double a,double b,double c,double d,bool permute_vertices=true,EdgePredicate ep=keep_all_edges ())
```

AST · строки 394–450

```
397 Инициализирует — : gen(), done(false)
403 Вызывает this->gen.reset(new uniform_01< RandomGenerator >(gen))
405 Объявляет — std::vector< vertices_size_type > vertexPermutation;
406 Если (permute_vertices)
407   Вызывает generate_permutation_vector(gen, vertexPermutation, n)
409 Объявляет — int SCALE = int_log2(n);
411 Объявляет — std::map< value_type, bool > edge_map;
413 Объявляет — edges_size_type edges = 0;
414 Тело цикла — do
416   Объявляет — vertices_size_type u, v;
417   Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
422   Если (u > v && is_same< directed_category, undirected_tag >::value)
423     Вызывает std::swap(u, v)
425   Если (edge_map.find(std::make_pair(u, v)) == edge_map.end())
427     Записывает в edge_map[std::make_pair(u, v)] значение true
429     Если (permute_vertices)
431       Если (ep(vertexPermutation[u], vertexPermutation[v]))
432         Вызывает values.push_back(std::make_pair( vertexPermutation[u], vertexPermutation[v]))
435     Иначе
437       Если (ep(u, v))
438         Вызывает values.push_back(std::make_pair(u, v))
441     Операция — edges++
414 Условие продолжения — (edges < m)
448 Записывает в current значение values.back()
449 Вызывает values.pop_back()
```

<a id="sym-1663968"></a>

## boost::unique_rmat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 452 · function

```
reference boost::unique_rmat_iterator::operator *() const
```

AST · строки 452–452

```
452 Возвращает current
```

<a id="sym-1663969"></a>

## boost::unique_rmat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 453 · function

```
pointer boost::unique_rmat_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 453–453

```
453 Возвращает &current
```

<a id="sym-1663970"></a>

## boost::unique_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 455 · function

```
unique_rmat_iterator & boost::unique_rmat_iterator::operator ++()
```

Границы Ctags · строки 455–466

```
457 Если (!values.empty())
459   Записывает в current значение values.back()
460   Вызывает values.pop_back()
462 Иначе
463   Записывает в done значение true
465 Возвращает *this
```

<a id="sym-1663971"></a>

## boost::unique_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 468 · function

```
unique_rmat_iterator boost::unique_rmat_iterator::operator ++(int)
```

AST · строки 468–473

```
470 Объявляет — unique_rmat_iterator temp(*this);
471 Операция — ++(*this)
472 Возвращает temp
```

<a id="sym-1663972"></a>

## boost::unique_rmat_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 475 · function

```
bool boost::unique_rmat_iterator::operator ==(const unique_rmat_iterator & other) const
```

AST · строки 475–478

```
477 Возвращает values.empty() && other.values.empty() && done && other.done
```

<a id="sym-1663973"></a>

## boost::unique_rmat_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 480 · function

```
bool boost::unique_rmat_iterator::operator !=(const unique_rmat_iterator & other) const
```

AST · строки 480–483

```
482 Возвращает !(*this == other)
```

<a id="sym-1663974"></a>

## boost::sorted_unique_rmat_iterator::sorted_unique_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 513 · function

```
boost::sorted_unique_rmat_iterator::sorted_unique_rmat_iterator()
```

AST · строки 513–516

```
514 Инициализирует — : gen(), values(sort_pair< vertices_size_type >()), done(true)
515 Пустое тело функции.
```

<a id="sym-1663975"></a>

## boost::sorted_unique_rmat_iterator::sorted_unique_rmat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 519 · function

```
boost::sorted_unique_rmat_iterator::sorted_unique_rmat_iterator(RandomGenerator & gen,vertices_size_type n,edges_size_type m,double a,double b,double c,double d,bool bidirectional=false,bool permute_vertices=true,EdgePredicate ep=keep_all_edges ())
```

AST · строки 519–611

```
523 Инициализирует — : gen() , bidirectional(bidirectional) , values(sort_pair< vertices_size_type >()) , done(false)
532 Вызывает this->gen.reset(new uniform_01< RandomGenerator >(gen))
534 Объявляет — std::vector< vertices_size_type > vertexPermutation;
535 Если (permute_vertices)
536   Вызывает generate_permutation_vector(gen, vertexPermutation, n)
538 Объявляет — int SCALE = int_log2(n);
540 Объявляет — std::map< value_type, bool > edge_map;
542 Объявляет — edges_size_type edges = 0;
543 Тело цикла — do
546   Объявляет — vertices_size_type u, v;
547   Записывает в boost::tie(u, v) значение generate_edge(this->gen, n, SCALE, a, b, c, d)
549   Если (bidirectional)
551     Если (edge_map.find(std::make_pair(u, v)) == edge_map.end())
553       Записывает в edge_map[std::make_pair(u, v)] значение true
554       Записывает в edge_map[std::make_pair(v, u)] значение true
556       Если (ep(u, v))
558         Если (permute_vertices)
560           Вызывает values.push(std::make_pair( vertexPermutation[u], vertexPermutation[v]))
562           Вызывает values.push(std::make_pair( vertexPermutation[v], vertexPermutation[u]))
565         Иначе
567           Вызывает values.push(std::make_pair(u, v))
568           Вызывает values.push(std::make_pair(v, u))
572       Операция — ++edges
575   Иначе
580     Если (u > v && is_same< directed_category, undirected_tag >::value)
582       Вызывает std::swap(u, v)
584     Если (edge_map.find(std::make_pair(u, v)) == edge_map.end())
586       Записывает в edge_map[std::make_pair(u, v)] значение true
588       Если (permute_vertices)
590         Если (ep(vertexPermutation[u], vertexPermutation[v]))
591           Вызывает values.push(std::make_pair( vertexPermutation[u], vertexPermutation[v]))
594       Иначе
596         Если (ep(u, v))
597           Вызывает values.push(std::make_pair(u, v))
600       Операция — ++edges
543 Условие продолжения — (edges < m)
609 Записывает в current значение values.top()
610 Вызывает values.pop()
```

<a id="sym-1663976"></a>

## boost::sorted_unique_rmat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 613 · function

```
reference boost::sorted_unique_rmat_iterator::operator *() const
```

AST · строки 613–613

```
613 Возвращает current
```

<a id="sym-1663977"></a>

## boost::sorted_unique_rmat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 614 · function

```
pointer boost::sorted_unique_rmat_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 614–614

```
614 Возвращает &current
```

<a id="sym-1663978"></a>

## boost::sorted_unique_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 616 · function

```
sorted_unique_rmat_iterator & boost::sorted_unique_rmat_iterator::operator ++()
```

Границы Ctags · строки 616–627

```
618 Если (!values.empty())
620   Записывает в current значение values.top()
621   Вызывает values.pop()
623 Иначе
624   Записывает в done значение true
626 Возвращает *this
```

<a id="sym-1663979"></a>

## boost::sorted_unique_rmat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 629 · function

```
sorted_unique_rmat_iterator boost::sorted_unique_rmat_iterator::operator ++(int)
```

AST · строки 629–634

```
631 Объявляет — sorted_unique_rmat_iterator temp(*this);
632 Операция — ++(*this)
633 Возвращает temp
```

<a id="sym-1663980"></a>

## boost::sorted_unique_rmat_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 636 · function

```
bool boost::sorted_unique_rmat_iterator::operator ==(const sorted_unique_rmat_iterator & other) const
```

AST · строки 636–639

```
638 Возвращает values.empty() && other.values.empty() && done && other.done
```

<a id="sym-1663981"></a>

## boost::sorted_unique_rmat_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/rmat_graph_generator.hpp, строка 641 · function

```
bool boost::sorted_unique_rmat_iterator::operator !=(const sorted_unique_rmat_iterator & other) const
```

AST · строки 641–644

```
643 Возвращает !(*this == other)
```

<a id="sym-1663982"></a>

## boost::sequential_vertex_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sequential_vertex_coloring.hpp, строка 43 · function

```
property_traits<ColorMap>::value_type boost::sequential_vertex_coloring(const VertexListGraph & G,OrderPA order,ColorMap color)
```

AST · строки 43–99

```
46 Операция — typedef graph_traits< VertexListGraph > GraphTraits;
47 Операция — typedef typename GraphTraits::vertex_descriptor Vertex;
48 Операция — typedef typename property_traits< ColorMap >::value_type size_type;
50 Объявляет — size_type max_color = 0;
51 Объявляет — const size_type V = num_vertices(G);
59 Объявляет — std::vector< size_type > mark(V, std::numeric_limits< size_type >::max BOOST_PREVENT_MACRO_SUBSTITUTION());
64 Объявляет — typename GraphTraits::vertex_iterator v, vend;
65 Цикл — for (boost::tie(v, vend) = vertices(G); v != vend; ++v)
66   Вызывает put(color, *v, V - 1)
69 Цикл — for (size_type i = 0; i < V; i++)
71   Объявляет — Vertex current = get(order, i);
72   Объявляет — typename GraphTraits::adjacency_iterator v, vend;
76   Цикл — for (boost::tie(v, vend) = adjacent_vertices(current, G); v != vend; ++v)
78     Записывает в mark[get(color, *v)] значение i
82   Объявляет — size_type j = 0;
88   Цикл с условием — while (j < max_color && mark[j] == i)
89     Операция — ++j
91   Если (j == max_color)
92     Операция — ++max_color
95   Вызывает put(color, current, j)
98 Возвращает max_color
```

<a id="sym-1663983"></a>

## boost::sequential_vertex_coloring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sequential_vertex_coloring.hpp, строка 102 · function

```
property_traits<ColorMap>::value_type boost::sequential_vertex_coloring(const VertexListGraph & G,ColorMap color)
```

AST · строки 102–123

```
105 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor vertex_descriptor;
107 Операция — typedef typename graph_traits< VertexListGraph >::vertex_iterator vertex_iterator;
110 Объявляет — std::pair< vertex_iterator, vertex_iterator > v = vertices(G);
111 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
112   Объявляет — std::vector< vertex_descriptor > order(v.first, v.second);
113   Ветка препроцессора — #else
114     Объявляет — std::vector< vertex_descriptor > order;
115     Вызывает order.reserve(std::distance(v.first, v.second))
116     Цикл с условием — while (v.first != v.second)
117       Вызывает order.push_back(*v.first++)
119 Возвращает sequential_vertex_coloring(G, make_iterator_property_map(order.begin(), identity_property_map(), graph_traits< VertexListGraph >::null_vertex()), color)
```

<a id="sym-1663984"></a>

## boost::RLS_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 49 · function

```
Distance::value_type boost::RLS_depth(Distance & d)
```

AST · строки 49–63

```
51 Объявляет — typename Distance::value_type h_s = 0;
52 Объявляет — typename Distance::iterator iter;
54 Цикл — for (iter = d.begin(); iter != d.end(); ++iter)
56   Если (*iter > h_s)
58     Записывает в h_s значение *iter
62 Возвращает h_s
```

<a id="sym-1663985"></a>

## boost::RLS_max_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 71 · function

```
Distance::value_type boost::RLS_max_width(Distance & d,my_int depth)
```

AST · строки 71–94

```
74 Операция — typedef typename Distance::value_type Degree;
77 Объявляет — std::vector< Degree > dummy_width(depth + 1, 0);
78 Объявляет — typename std::vector< Degree >::iterator my_it;
79 Объявляет — typename Distance::iterator iter;
80 Объявляет — Degree w_max = 0;
82 Цикл — for (iter = d.begin(); iter != d.end(); ++iter)
84   Операция — dummy_width[*iter]++
87 Цикл — for (my_it = dummy_width.begin(); my_it != dummy_width.end(); ++my_it)
89   Если (*my_it > w_max)
90     Записывает в w_max значение *my_it
93 Возвращает w_max
```

<a id="sym-1663986"></a>

## boost::sloan_start_end_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 103 · function

```
graph_traits<Graph>::vertex_descriptor boost::sloan_start_end_vertices(Graph & G,typename graph_traits<Graph>::vertex_descriptor & s,ColorMap color,DegreeMap degree)
```

AST · строки 103–251

```
107 Операция — typedef typename property_traits< DegreeMap >::value_type Degree;
108 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
109 Операция — typedef typename std::vector< typename graph_traits< Graph >::vertices_size_type >::iterator vec_iter;
111 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
113 Операция — typedef typename property_map< Graph, vertex_index_t >::const_type VertexID;
115 Записывает в s значение *(vertices(G).first)
116 Объявляет — Vertex e = s;
117 Объявляет — Vertex i;
118 Объявляет — Degree my_degree = get(degree, s);
119 Объявляет — Degree dummy, h_i, h_s, w_i, w_e;
120 Объявляет — bool new_start = true;
121 Объявляет — Degree maximum_degree = 0;
125 Объявляет — std::vector< typename graph_traits< Graph >::vertices_size_type > dist( num_vertices(G), 0);
129 Объявляет — boost::iterator_property_map< vec_iter, VertexID, size_type, size_type& > dist_pmap(dist.begin(), get(vertex_index, G));
133 Объявляет — typename property_map< Graph, vertex_index_t >::type index_map = get(vertex_index, G);
137 Операция — typedef indirect_cmp< DegreeMap, std::greater< Degree > > Compare;
138 Объявляет — Compare comp(degree);
139 Объявляет — std::priority_queue< Vertex, std::vector< Vertex >, Compare > degree_queue( comp);
144 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
145 Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
147   Записывает в dummy значение get(degree, *ui)
149   Если (dummy < my_degree)
151     Записывает в my_degree значение dummy
152     Записывает в s значение *ui
155   Если (dummy > maximum_degree)
157     Записывает в maximum_degree значение dummy
162 Тело цикла — do
164   Записывает в new_start значение false
168   Цикл — for (typename std::vector< typename graph_traits< Graph >::vertices_size_type >::iterator iter = dist.begin(); iter != dist.end(); ++iter)
172     Записывает в *iter значение 0
175   Вызывает breadth_first_search(G, s, visitor( make_bfs_visitor(record_distances(dist_pmap, on_tree_edge()))))
183   Записывает в h_s значение RLS_depth(dist)
188   Объявляет — std::vector< bool > shrink_trace(maximum_degree, false);
189   Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
191     Записывает в dummy значение get(degree, *ui)
193     Если ((dist[index_map[*ui]] == h_s) && (!shrink_trace[dummy]))
195       Вызывает degree_queue.push(*ui)
196       Записывает в shrink_trace[dummy] значение true
204   Записывает в w_e значение (std::numeric_limits< Degree >::max)()
209   Цикл с условием — while (!degree_queue.empty())
211     Записывает в i значение degree_queue.top()
213     Вызывает degree_queue.pop()
217     Цикл — for (typename std::vector< typename graph_traits< Graph >::vertices_size_type >::iterator iter = dist.begin(); iter != dist.end(); ++iter)
221       Записывает в *iter значение 0
223     Вызывает breadth_first_search(G, i, boost::visitor(make_bfs_visitor( record_distances(dist_pmap, on_tree_edge()))))
228     Записывает в h_i значение RLS_depth(dist)
229     Записывает в w_i значение RLS_max_width(dist, h_i)
232     Если ((h_i > h_s) && (w_i < w_e))
234       Записывает в h_s значение h_i
235       Записывает в s значение i
236       Цикл с условием — while (!degree_queue.empty())
237         Вызывает degree_queue.pop()
238       Записывает в new_start значение true
240     Иначе
240       Если (w_i < w_e)
242         Записывает в w_e значение w_i
243         Записывает в e значение i
162 Условие продолжения — (new_start)
250 Возвращает e
```

<a id="sym-1663987"></a>

## boost::sloan_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 261 · function

```
OutputIterator boost::sloan_ordering(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor e,OutputIterator permutation,ColorMap color,DegreeMap degree,PriorityMap priority,Weight W1,Weight W2)
```

AST · строки 261–397

```
268 Операция — typedef typename property_traits< PriorityMap >::value_type Degree;
269 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
270 Операция — typedef color_traits< ColorValue > Color;
271 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
272 Операция — typedef typename std::vector< typename graph_traits< Graph >::vertices_size_type >::iterator vec_iter;
274 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
276 Операция — typedef typename property_map< Graph, vertex_index_t >::const_type VertexID;
279 Объявляет — typename std::vector< typename graph_traits< Graph >::vertices_size_type > dist(num_vertices(g), 0);
283 Объявляет — boost::iterator_property_map< vec_iter, VertexID, size_type, size_type& > dist_pmap(dist.begin(), get(vertex_index, g));
286 Вызывает breadth_first_search(g, e, visitor(make_bfs_visitor(record_distances(dist_pmap, on_tree_edge()))))
290 Объявляет — typename property_map< Graph, vertex_index_t >::type index_map = get(vertex_index, g);
294 Объявляет — Degree cdeg;
295 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
296 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
298   Вызывает put(color, *ui, Color::white())
299   Записывает в cdeg значение get(degree, *ui) + 1
300   Вызывает put(priority, *ui, W1 * dist[index_map[*ui]] - W2 * cdeg)
304 Операция — typedef indirect_cmp< PriorityMap, std::greater< Degree > > Compare;
305 Объявляет — Compare comp(priority);
306 Объявляет — std::list< Vertex > priority_list;
309 Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end, ei2, ei2_end;
310 Объявляет — Vertex u, v, w;
312 Вызывает put(color, s, Color::green())
314 Вызывает priority_list.push_front(s)
316 Цикл с условием — while (!priority_list.empty())
318   Вызывает priority_list.sort(comp)
321   Записывает в u значение priority_list .front()
323   Вызывает priority_list .pop_front()
326   Если (get(color, u) == Color::green())
329     Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
331       Записывает в v значение target(*ei, g)
333       Вызывает put(priority, v, get(priority, v) + W2)
335       Если (get(color, v) == Color::white())
338         Вызывает put(color, v, Color::green())
340         Вызывает priority_list.push_front( v)
347   Записывает в *permutation++ значение u
349   Вызывает put(color, u, Color::black())
352   Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
355     Записывает в v значение target(*ei, g)
357     Если (get(color, v) == Color::green())
360       Вызывает put(color, v, Color::red())
362       Вызывает put(priority, v, get(priority, v) + W2)
365       Цикл — for (boost::tie(ei2, ei2_end) = out_edges(v, g); ei2 != ei2_end; ++ei2)
368         Записывает в w значение target(*ei2, g)
370         Если (get(color, w) != Color::black())
373           Вызывает put(priority, w, get(priority, w) + W2)
376           Если (get(color, w) == Color::white())
379             Вызывает put(color, w, Color::green())
381             Вызывает priority_list.push_front( w)
396 Возвращает permutation
```

<a id="sym-1663988"></a>

## boost::sloan_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 404 · function

```
OutputIterator boost::sloan_ordering(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor e,OutputIterator permutation,ColorMap color,DegreeMap degree,PriorityMap priority)
```

Возвращает результат sloan_ordering с аргументами  g, s, e, permutation, color, degree, priority, WEIGHT1, WEIGHT2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–412

```
410 Возвращает sloan_ordering( g, s, e, permutation, color, degree, priority, WEIGHT1, WEIGHT2)
```

<a id="sym-1663989"></a>

## boost::sloan_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 423 · function

```
OutputIterator boost::sloan_ordering(Graph & G,OutputIterator permutation,Color color,Degree degree,Priority priority,Weight W1,Weight W2)
```

AST · строки 423–433

```
426 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor Vertex;
428 Объявляет — Vertex s, e;
429 Записывает в e значение sloan_start_end_vertices(G, s, color, degree)
431 Возвращает sloan_ordering( G, s, e, permutation, color, degree, priority, W1, W2)
```

<a id="sym-1663990"></a>

## boost::sloan_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/sloan_ordering.hpp, строка 439 · function

```
OutputIterator boost::sloan_ordering(Graph & G,OutputIterator permutation,Color color,Degree degree,Priority priority)
```

Возвращает результат sloan_ordering с аргументами  G, permutation, color, degree, priority, WEIGHT1, WEIGHT2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–444

```
442 Возвращает sloan_ordering( G, permutation, color, degree, priority, WEIGHT1, WEIGHT2)
```

<a id="sym-1663991"></a>

## boost::small_world_iterator::small_world_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 34 · function

```
boost::small_world_iterator::small_world_iterator()
```

AST · строки 34–34

```
34 Инициализирует — : gen(0)
34 Пустое тело функции.
```

<a id="sym-1663992"></a>

## boost::small_world_iterator::small_world_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 35 · function

```
boost::small_world_iterator::small_world_iterator(RandomGenerator & gen,vertices_size_type n,vertices_size_type k,double prob=0.0,bool allow_self_loops=false)
```

AST · строки 35–46

```
37 Инициализирует — : gen(&gen) , n(n) , k(k) , prob(prob) , source(0) , target(allow_self_loops ? 0 : 1) , allow_self_loops(allow_self_loops) , current(0, allow_self_loops ? 0 : 1)
45 Пустое тело функции.
```

<a id="sym-1663993"></a>

## boost::small_world_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 48 · function

```
reference boost::small_world_iterator::operator *() const
```

AST · строки 48–48

```
48 Возвращает current
```

<a id="sym-1663994"></a>

## boost::small_world_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 49 · function

```
pointer boost::small_world_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 49–49

```
49 Возвращает &current
```

<a id="sym-1663995"></a>

## boost::small_world_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 51 · function

```
small_world_iterator & boost::small_world_iterator::operator ++()
```

Границы Ctags · строки 51–84

```
53 Записывает в target значение (target + 1) % n
54 Если (target == (source + k / 2 + 1) % n)
56   Операция — ++source
57   Если (allow_self_loops)
58     Записывает в target значение source
59   Иначе
60     Записывает в target значение (source + 1) % n
62 Записывает в current.first значение source
64 Объявляет — uniform_01< RandomGenerator, double > rand01(*gen);
65 Объявляет — uniform_int< vertices_size_type > rand_vertex_gen(0, n - 1);
66 Объявляет — double x = rand01();
67 Записывает в *gen значение rand01.base()
68 Если (x < prob)
70   Объявляет — vertices_size_type lower = (source + n - k / 2) % n;
71   Объявляет — vertices_size_type upper = (source + k / 2) % n;
72   Тело цикла — do
74     Записывает в current.second значение rand_vertex_gen(*gen)
72   Условие продолжения — ((current.second >= lower && current.second <= upper) || (upper < lower && (current.second >= lower || current.second <= upper)))
79 Иначе
81   Записывает в current.second значение target
83 Возвращает *this
```

<a id="sym-1663996"></a>

## boost::small_world_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 86 · function

```
small_world_iterator boost::small_world_iterator::operator ++(int)
```

AST · строки 86–91

```
88 Объявляет — small_world_iterator temp(*this);
89 Операция — ++(*this)
90 Возвращает temp
```

<a id="sym-1663997"></a>

## boost::small_world_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 93 · function

```
bool boost::small_world_iterator::operator ==(const small_world_iterator & other) const
```

AST · строки 93–102

```
95 Если (!gen && other.gen)
96   Возвращает other == *this
97 Иначе
97   Если (gen && !other.gen)
98     Возвращает source == n
99   Иначе
99     Если (!gen && !other.gen)
100       Возвращает true
101 Возвращает source == other.source && target == other.target
```

<a id="sym-1663998"></a>

## boost::small_world_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 104 · function

```
bool boost::small_world_iterator::operator !=(const small_world_iterator & other) const
```

AST · строки 104–107

```
106 Возвращает !(*this == other)
```

<a id="sym-1663999"></a>

## boost::small_world_iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/small_world_generator.hpp, строка 110 · function

```
void boost::small_world_iterator::next()
```

AST · строки 110–118

```
112 Объявляет — uniform_int< vertices_size_type > rand_vertex(0, n - 1);
113 Записывает в current.first значение rand_vertex(*gen)
114 Тело цикла — do
116   Записывает в current.second значение rand_vertex(*gen)
114 Условие продолжения — (current.first == current.second && !allow_self_loops)
```

<a id="sym-1664000"></a>

## boost::smallest_last_vertex_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/smallest_last_ordering.hpp, строка 37 · function

```
void boost::smallest_last_vertex_ordering(const VertexListGraph & G,Order order,Degree degree,Marker marker)
```

AST · строки 37–56

```
40 Операция — typedef typename boost::graph_traits< VertexListGraph > GraphTraits;
41 Операция — typedef typename GraphTraits::vertex_descriptor Vertex;
43 Операция — typedef std::size_t size_type;
45 Объявляет — const size_type num = num_vertices(G);
47 Операция — typedef typename boost::property_map< VertexListGraph, vertex_index_t >::type ID;
50 Операция — typedef bucket_sorter< size_type, Vertex, Degree, ID > BucketSorter;
52 Объявляет — BucketSorter degree_bucket_sorter(num, num, degree, get(vertex_index, G));
54 Вызывает smallest_last_vertex_ordering( G, order, degree, marker, degree_bucket_sorter)
```

