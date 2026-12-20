# Записи 1660001–1661000

[По модулям](README.md) · [Предыдущий том](symbols-1660.md) · [Следующий том](symbols-1662.md)

<a id="sym-1660001"></a>

## boost::all_closeness_centralities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/closeness_centrality.hpp, строка 133 · function

```
void boost::all_closeness_centralities(const Graph & g,DistanceMatrixMap dist,CentralityMap cent)
```

AST · строки 133–147

```
136 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
137 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
138 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMatrixMap, Vertex >))
140 Операция — typedef typename property_traits< DistanceMatrixMap >::value_type DistanceMap;
142 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< DistanceMap, Vertex >))
143 Операция — typedef typename property_traits< CentralityMap >::value_type Result;
145 Вызывает all_closeness_centralities( g, dist, cent, measure_closeness< Result >(g, DistanceMap()))
```

<a id="sym-1660002"></a>

## boost::detail::possible_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 21 · function

```
graph_traits<Graph>::degree_size_type boost::detail::possible_edges(const Graph & g,std::size_t k,directed_tag)
```

AST · строки 21–27

```
24 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
25 Операция — typedef typename graph_traits< Graph >::degree_size_type T;
26 Возвращает T(k) * (T(k) - 1)
```

<a id="sym-1660003"></a>

## boost::detail::possible_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 30 · function

```
graph_traits<Graph>::degree_size_type boost::detail::possible_edges(const Graph & g,size_t k,undirected_tag)
```

AST · строки 30–35

```
34 Возвращает possible_edges(g, k, directed_tag()) / 2
```

<a id="sym-1660004"></a>

## boost::detail::count_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 39 · function

```
graph_traits<Graph>::degree_size_type boost::detail::count_edges(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,typename graph_traits<Graph>::vertex_descriptor v,directed_tag)
```

AST · строки 39–47

```
44 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< Graph >))
45 Возвращает (lookup_edge(u, v, g).second ? 1 : 0) + (lookup_edge(v, u, g).second ? 1 : 0)
```

<a id="sym-1660005"></a>

## boost::detail::count_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 51 · function

```
graph_traits<Graph>::degree_size_type boost::detail::count_edges(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,typename graph_traits<Graph>::vertex_descriptor v,undirected_tag)
```

AST · строки 51–57

```
55 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< Graph >))
56 Возвращает lookup_edge(u, v, g).second ? 1 : 0
```

<a id="sym-1660006"></a>

## boost::num_paths_through_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 62 · function

```
graph_traits<Graph>::degree_size_type boost::num_paths_through_vertex(const Graph & g,Vertex v)
```

AST · строки 62–76

```
64 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyGraphConcept< Graph >))
65 Операция — typedef typename graph_traits< Graph >::directed_category Directed;
66 Операция — typedef typename graph_traits< Graph >::adjacency_iterator AdjacencyIterator;
72 Объявляет — AdjacencyIterator i, end;
73 Записывает в boost::tie(i, end) значение adjacent_vertices(v, g)
74 Объявляет — std::size_t k = std::distance(i, end);
75 Возвращает detail::possible_edges(g, k, Directed())
```

<a id="sym-1660007"></a>

## boost::num_triangles_on_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 79 · function

```
graph_traits<Graph>::degree_size_type boost::num_triangles_on_vertex(const Graph & g,Vertex v)
```

AST · строки 79–102

```
82 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
83 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyGraphConcept< Graph >))
84 Операция — typedef typename graph_traits< Graph >::degree_size_type Degree;
85 Операция — typedef typename graph_traits< Graph >::directed_category Directed;
86 Операция — typedef typename graph_traits< Graph >::adjacency_iterator AdjacencyIterator;
92 Объявляет — Degree count(0);
93 Объявляет — AdjacencyIterator i, j, end;
94 Цикл — for (boost::tie(i, end) = adjacent_vertices(v, g); i != end; ++i)
96   Цикл — for (j = boost::next(i); j != end; ++j)
98     Обновляет count операцией += с detail::count_edges(g, *i, *j, Directed())
101 Возвращает count
```

<a id="sym-1660008"></a>

## boost::clustering_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 105 · function

```
T boost::clustering_coefficient(const Graph & g,Vertex v)
```

AST · строки 105–110

```
107 Объявляет — T zero(0);
108 Объявляет — T routes = T(num_paths_through_vertex(g, v));
109 Возвращает (routes > zero) ? T(num_triangles_on_vertex(g, v)) / routes : zero
```

<a id="sym-1660009"></a>

## boost::clustering_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 113 · function

```
double boost::clustering_coefficient(const Graph & g,Vertex v)
```

AST · строки 113–116

```
115 Возвращает clustering_coefficient< double >(g, v)
```

<a id="sym-1660010"></a>

## boost::all_clustering_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 120 · function

```
property_traits<ClusteringMap>::value_type boost::all_clustering_coefficients(const Graph & g,ClusteringMap cm)
```

AST · строки 120–137

```
122 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
123 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
124 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
125 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< ClusteringMap, Vertex >))
126 Операция — typedef typename property_traits< ClusteringMap >::value_type Coefficient;
128 Объявляет — Coefficient sum(0);
129 Объявляет — VertexIterator i, end;
130 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
132   Объявляет — Coefficient cc = clustering_coefficient< Coefficient >(g, *i);
133   Вызывает put(cm, *i, cc)
134   Обновляет sum операцией += с cc
136 Возвращает sum / Coefficient(num_vertices(g))
```

<a id="sym-1660011"></a>

## boost::mean_clustering_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/clustering_coefficient.hpp, строка 141 · function

```
property_traits<ClusteringMap>::value_type boost::mean_clustering_coefficient(const Graph & g,ClusteringMap cm)
```

AST · строки 141–156

```
143 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
144 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
145 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
146 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept< ClusteringMap, Vertex >))
147 Операция — typedef typename property_traits< ClusteringMap >::value_type Coefficient;
149 Объявляет — Coefficient cc(0);
150 Объявляет — VertexIterator i, end;
151 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
153   Обновляет cc операцией += с get(cm, *i)
155 Возвращает cc / Coefficient(num_vertices(g))
```

<a id="sym-1660012"></a>

## boost::detail::default_construct_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 171 · function

```
const T & boost::detail::default_construct_iterator::dereference() const
```

Границы Ctags · строки 171–171

```
171 Возвращает saved_value
```

<a id="sym-1660013"></a>

## boost::detail::default_construct_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 172 · function

```
bool boost::detail::default_construct_iterator::equal(default_construct_iterator) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-1660014"></a>

## boost::detail::default_construct_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 173 · function

```
void boost::detail::default_construct_iterator::increment()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1660015"></a>

## boost::detail::default_construct_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 174 · function

```
void boost::detail::default_construct_iterator::decrement()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1660016"></a>

## boost::detail::default_construct_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 175 · function

```
void boost::detail::default_construct_iterator::advance(typename base_type::difference_type)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1660017"></a>

## boost::detail::default_construct_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 176 · function

```
base_type::difference_type boost::detail::default_construct_iterator::distance_to(default_construct_iterator) const
```

AST · строки 176–180

```
179 Возвращает 0
```

<a id="sym-1660018"></a>

## boost::detail::compare_first::compare_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 186 · function

```
boost::detail::compare_first::compare_first(Less less=Less ())
```

AST · строки 186–186

```
186 Инициализирует — : less(less)
186 Пустое тело функции.
```

<a id="sym-1660019"></a>

## boost::detail::compare_first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 188 · function

```
bool boost::detail::compare_first::operator ()(const Tuple & a,const Tuple & b) const
```

AST · строки 188–191

```
190 Возвращает less(a.template get< 0 >(), b.template get< 0 >())
```

<a id="sym-1660020"></a>

## boost::detail::my_tuple_get_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 197 · function

```
result_type boost::detail::my_tuple_get_class::operator ()(const Tuple & t) const
```

AST · строки 197–200

```
199 Возвращает t.template get< N >()
```

<a id="sym-1660021"></a>

## boost::compressed_sparse_row_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 264 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::null_vertex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_GRAPH_COMPRESSED_SPARSE_ROW_GRAPH_HPP
```

Возвращает результат vertex_descriptor с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает vertex_descriptor(-1)
```

<a id="sym-1660022"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 302 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph()
```

AST · строки 302–302

```
302 Инициализирует — : m_property()
302 Пустое тело функции.
```

<a id="sym-1660023"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 305 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts)
```

AST · строки 305–308

```
306 Инициализирует — : inherited_vertex_properties(numverts), m_forward(numverts)
307 Пустое тело функции.
```

<a id="sym-1660024"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 312 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 312–321

```
316 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
318 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, numverts, typed_identity_property_map< vertices_size_type >(), keep_all())
```

<a id="sym-1660025"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 325 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 325–334

```
329 Инициализирует — : inherited_vertex_properties(numverts), m_forward(), m_property(prop)
331 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, ep_iter, numverts, typed_identity_property_map< vertices_size_type >(), keep_all())
```

<a id="sym-1660026"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 340 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_global_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 340–349

```
345 Инициализирует — : inherited_vertex_properties(numlocalverts), m_forward(), m_property(prop)
347 Вызывает m_forward.assign_unsorted_multi_pass_edges( edge_begin, edge_end, numlocalverts, global_to_local, source_pred)
```

<a id="sym-1660027"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 355 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_global_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 355–364

```
360 Инициализирует — : inherited_vertex_properties(numlocalverts), m_forward(), m_property(prop)
362 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, ep_iter, numlocalverts, global_to_local, source_pred)
```

<a id="sym-1660028"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 368 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,edges_size_type numedges=0,const GraphProperty & prop=GraphProperty ())
```

AST · строки 368–378

```
372 Инициализирует — : m_property(prop)
374 Вызывает m_forward.assign_from_sorted_edges(edge_begin, edge_end, typed_identity_property_map< vertices_size_type >(), keep_all(), numverts, numedges)
377 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660029"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 382 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,edges_size_type numedges=0,const GraphProperty & prop=GraphProperty ())
```

AST · строки 382–392

```
386 Инициализирует — : m_property(prop)
388 Вызывает m_forward.assign_from_sorted_edges(edge_begin, edge_end, ep_iter, typed_identity_property_map< vertices_size_type >(), keep_all(), numverts, numedges)
391 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660030"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 398 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_global_t,InputIterator edge_begin,InputIterator edge_end,const GlobalToLocal & global_to_local,const SourcePred & source_pred,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 398–408

```
403 Инициализирует — : m_property(prop)
405 Вызывает m_forward.assign_from_sorted_edges( edge_begin, edge_end, global_to_local, source_pred, numverts, 0)
407 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660031"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 413 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_sorted_global_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,const GlobalToLocal & global_to_local,const SourcePred & source_pred,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 413–423

```
418 Инициализирует — : m_property(prop)
420 Вызывает m_forward.assign_from_sorted_edges(edge_begin, edge_end, ep_iter, global_to_local, source_pred, numverts, 0)
422 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660032"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 428 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(construct_inplace_from_sources_and_targets_t,std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 428–436

```
432 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
434 Вызывает m_forward.assign_sources_and_targets_global(sources, targets, numverts, boost::typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660033"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 444 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(construct_inplace_from_sources_and_targets_global_t,std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numlocalverts,GlobalToLocal global_to_local,const GraphProperty & prop=GraphProperty ())
```

AST · строки 444–454

```
450 Инициализирует — : inherited_vertex_properties(numlocalverts), m_property(prop)
452 Вызывает m_forward.assign_sources_and_targets_global( sources, targets, numlocalverts, global_to_local)
```

<a id="sym-1660034"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 459 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(construct_inplace_from_sources_and_targets_t,std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,std::vector<typename forward_type::inherited_edge_properties::edge_bundled> & edge_props,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 459–472

```
467 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
469 Вызывает m_forward.assign_sources_and_targets_global(sources, targets, edge_props, numverts, boost::typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660035"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 480 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(construct_inplace_from_sources_and_targets_global_t,std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,std::vector<typename forward_type::inherited_edge_properties::edge_bundled> & edge_props,vertices_size_type numlocalverts,GlobalToLocal global_to_local,const GraphProperty & prop=GraphProperty ())
```

AST · строки 480–493

```
489 Инициализирует — : inherited_vertex_properties(numlocalverts), m_property(prop)
491 Вызывает m_forward.assign_sources_and_targets_global( sources, targets, edge_props, numlocalverts, global_to_local)
```

<a id="sym-1660036"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 498 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 498–508

```
501 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
503 Объявляет — std::vector< vertex_descriptor > sources, targets;
504 Вызывает boost::graph::detail::split_into_separate_coords( edge_begin, edge_end, sources, targets)
506 Вызывает m_forward.assign_sources_and_targets_global(sources, targets, numverts, boost::typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660037"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 514 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 514–534

```
518 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
520 Объявляет — std::vector< vertex_descriptor > sources, targets;
521 Вызывает boost::graph::detail::split_into_separate_coords( edge_begin, edge_end, sources, targets)
523 Объявляет — size_t numedges = sources.size();
524 Объявляет — std::vector< typename forward_type::inherited_edge_properties::edge_bundled > edge_props(numedges);
527 Цикл — for (size_t i = 0; i < numedges; ++i)
529   Записывает в edge_props[i] значение *ep_iter++
531 Вызывает m_forward.assign_sources_and_targets_global(sources, targets, edge_props, numverts, boost::typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660038"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 541 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_global_t,InputIterator edge_begin,InputIterator edge_end,vertices_size_type numlocalverts,GlobalToLocal global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 541–553

```
546 Инициализирует — : inherited_vertex_properties(numlocalverts), m_property(prop)
548 Объявляет — std::vector< vertex_descriptor > sources, targets;
549 Вызывает boost::graph::detail::split_into_separate_coords_filtered( edge_begin, edge_end, sources, targets, source_pred)
551 Вызывает m_forward.assign_sources_and_targets_global( sources, targets, numlocalverts, global_to_local)
```

<a id="sym-1660039"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 561 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_global_t,InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numlocalverts,GlobalToLocal global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 561–574

```
566 Инициализирует — : inherited_vertex_properties(numlocalverts), m_property(prop)
568 Объявляет — std::vector< vertex_descriptor > sources, targets;
569 Объявляет — std::vector< edge_bundled > edge_props;
570 Вызывает boost::graph::detail::split_into_separate_coords_filtered(edge_begin, edge_end, ep_iter, sources, targets, edge_props, source_pred)
572 Вызывает m_forward.assign_sources_and_targets_global( sources, targets, edge_props, numlocalverts, global_to_local)
```

<a id="sym-1660040"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 578 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g,const VertexIndexMap & vi,vertices_size_type numverts,edges_size_type numedges)
```

AST · строки 578–584

```
580 Инициализирует — : m_property()
582 Вызывает assign(g, vi, numverts, numedges)
583 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660041"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 588 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g,const VertexIndexMap & vi)
```

AST · строки 588–601

```
589 Инициализирует — : m_property()
591 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
592 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
595   Обновляет numedges операцией *= с 2
598 Объявляет — vertices_size_type numverts = num_vertices(g);
599 Вызывает assign(g, vi, numverts, numedges)
600 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660042"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 605 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g)
```

AST · строки 605–615

```
605 Инициализирует — : m_property()
607 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
608 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
611   Обновляет numedges операцией *= с 2
614 Вызывает assign(g, get(vertex_index, g), num_vertices(g), numedges)
```

<a id="sym-1660043"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 622 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g,const VertexIndexMap & vi,vertices_size_type numverts,edges_size_type numedges)
```

AST · строки 622–627

```
625 Вызывает m_forward.assign(g, vi, numverts, numedges)
626 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660044"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 631 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g,const VertexIndexMap & vi)
```

AST · строки 631–643

```
633 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
634 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
637   Обновляет numedges операцией *= с 2
640 Объявляет — vertices_size_type numverts = num_vertices(g);
641 Вызывает m_forward.assign(g, vi, numverts, numedges)
642 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660045"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 646 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g)
```

AST · строки 646–658

```
648 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
649 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
652   Обновляет numedges операцией *= с 2
655 Объявляет — vertices_size_type numverts = num_vertices(g);
656 Вызывает m_forward.assign(g, get(vertex_index, g), numverts, numedges)
657 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660046"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 664 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted_internal(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted,const GlobalToLocal & global_to_local)
```

Передаёт управление m_forward.add_edges_sorted_internal с аргументами  first_sorted, last_sorted, ep_iter_sorted, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 664–670

```
668 Вызывает m_forward.add_edges_sorted_internal( first_sorted, last_sorted, ep_iter_sorted, global_to_local)
```

<a id="sym-1660047"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 673 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted_internal(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted)
```

AST · строки 673–679

```
676 Вызывает m_forward.add_edges_sorted_internal(first_sorted, last_sorted, ep_iter_sorted, typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660048"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 683 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted_internal(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted)
```

AST · строки 683–688

```
686 Вызывает m_forward.add_edges_sorted_internal(first_sorted, last_sorted, detail::default_construct_iterator< edge_bundled >())
```

<a id="sym-1660049"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted_internal_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 691 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted_internal_global(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,const GlobalToLocal & global_to_local)
```

AST · строки 691–699

```
696 Вызывает m_forward.add_edges_sorted_internal(first_sorted, last_sorted, detail::default_construct_iterator< edge_bundled >(), global_to_local)
```

<a id="sym-1660050"></a>

## boost::compressed_sparse_row_graph::add_edges_sorted_internal_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 703 · function

```
void boost::compressed_sparse_row_graph::add_edges_sorted_internal_global(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted,const GlobalToLocal & global_to_local)
```

Передаёт управление m_forward.add_edges_sorted_internal с аргументами  first_sorted, last_sorted, ep_iter_sorted, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 703–710

```
708 Вызывает m_forward.add_edges_sorted_internal( first_sorted, last_sorted, ep_iter_sorted, global_to_local)
```

<a id="sym-1660051"></a>

## boost::compressed_sparse_row_graph::add_edges_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 714 · function

```
void boost::compressed_sparse_row_graph::add_edges_internal(InputIterator first,InputIterator last,const GlobalToLocal & global_to_local)
```

AST · строки 714–727

```
717 Операция — typedef compressed_sparse_row_graph Graph;
718 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_t;
720 Операция — typedef std::vector< std::pair< vertex_t, vertex_t > > edge_vector_t;
721 Объявляет — edge_vector_t new_edges(first, last);
722 Если (new_edges.empty())
723   Завершает вызов без значения
724 Вызывает std::sort(new_edges.begin(), new_edges.end())
725 Вызывает this->add_edges_sorted_internal_global( new_edges.begin(), new_edges.end(), global_to_local)
```

<a id="sym-1660052"></a>

## boost::compressed_sparse_row_graph::add_edges_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 730 · function

```
void boost::compressed_sparse_row_graph::add_edges_internal(InputIterator first,InputIterator last)
```

AST · строки 730–734

```
732 Вызывает this->add_edges_internal( first, last, typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660053"></a>

## boost::compressed_sparse_row_graph::add_edges_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 740 · function

```
void boost::compressed_sparse_row_graph::add_edges_internal(InputIterator first,InputIterator last,EPIterator ep_iter,EPIterator ep_iter_end,const GlobalToLocal & global_to_local)
```

AST · строки 740–765

```
744 Операция — typedef compressed_sparse_row_graph Graph;
745 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor vertex_t;
747 Операция — typedef std::pair< vertex_t, vertex_t > vertex_pair;
748 Операция — typedef std::vector< boost::tuple< vertex_pair, edge_bundled > > edge_vector_t;
750 Объявляет — edge_vector_t new_edges( boost::make_zip_iterator(boost::make_tuple(first, ep_iter)), boost::make_zip_iterator(boost::make_tuple(last, ep_iter_end)));
753 Если (new_edges.empty())
754   Завершает вызов без значения
755 Вызывает std::sort(new_edges.begin(), new_edges.end(), boost::detail::compare_first< std::less< vertex_pair > >())
757 Вызывает m_forward.add_edges_sorted_internal( boost::make_transform_iterator(new_edges.begin(), boost::detail::my_tuple_get_class< 0, vertex_pair >()), boost::make_transform_iterator(new_edges.end(), boost::detail::my_tuple_get_class< 0, vertex_pair >()), boost::make_transform_iterator(new_edges.begin(), boost::detail::my_tuple_get_class< 1, edge_bundled >()), global_to_local)
```

<a id="sym-1660054"></a>

## boost::compressed_sparse_row_graph::add_edges_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 770 · function

```
void boost::compressed_sparse_row_graph::add_edges_internal(InputIterator first,InputIterator last,EPIterator ep_iter,EPIterator ep_iter_end)
```

AST · строки 770–775

```
773 Вызывает this->add_edges_internal(first, last, ep_iter, ep_iter_end, typed_identity_property_map< vertices_size_type >())
```

<a id="sym-1660055"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 780 · function

```
edge_push_back_type & boost::compressed_sparse_row_graph::operator [](const edge_descriptor & v)
```

Границы Ctags · строки 780–783

```
782 Возвращает m_forward.m_edge_properties[get(edge_index, *this, v)]
```

<a id="sym-1660056"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 785 · function

```
const edge_push_back_type & boost::compressed_sparse_row_graph::operator [](const edge_descriptor & v) const
```

Границы Ctags · строки 785–788

```
787 Возвращает m_forward.m_edge_properties[get(edge_index, *this, v)]
```

<a id="sym-1660057"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 791 · function

```
graph_bundled & boost::compressed_sparse_row_graph::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 791–791

```
791 Возвращает get_property(*this)
```

<a id="sym-1660058"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 793 · function

```
const graph_bundled & boost::compressed_sparse_row_graph::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 793–796

```
795 Возвращает get_property(*this)
```

<a id="sym-1660059"></a>

## boost::compressed_sparse_row_graph::vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 799 · function

```
inherited_vertex_properties & boost::compressed_sparse_row_graph::vertex_properties()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 799–799

```
799 Возвращает *this
```

<a id="sym-1660060"></a>

## boost::compressed_sparse_row_graph::vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 800 · function

```
const inherited_vertex_properties & boost::compressed_sparse_row_graph::vertex_properties() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 800–803

```
802 Возвращает *this
```

<a id="sym-1660061"></a>

## boost::compressed_sparse_row_graph::edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 804 · function

```
forward_type::inherited_edge_properties & boost::compressed_sparse_row_graph::edge_properties()
```

Границы Ctags · строки 804–807

```
806 Возвращает m_forward
```

<a id="sym-1660062"></a>

## boost::compressed_sparse_row_graph::edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 809 · function

```
const typename forward_type::inherited_edge_properties & boost::compressed_sparse_row_graph::edge_properties() const
```

AST · строки 809–812

```
811 Возвращает m_forward
```

<a id="sym-1660063"></a>

## boost::compressed_sparse_row_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 862 · function

```
vertex_descriptor boost::compressed_sparse_row_graph::null_vertex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_GRAPH_COMPRESSED_SPARSE_ROW_GRAPH_HPP
```

Возвращает результат vertex_descriptor с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–862

```
862 Возвращает vertex_descriptor(-1)
```

<a id="sym-1660064"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 901 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph()
```

AST · строки 901–901

```
901 Инициализирует — : m_property()
901 Пустое тело функции.
```

<a id="sym-1660065"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 904 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(vertices_size_type numverts)
```

AST · строки 904–909

```
905 Инициализирует — : inherited_vertex_properties(numverts) , m_forward(numverts) , m_backward(numverts)
908 Пустое тело функции.
```

<a id="sym-1660066"></a>

## boost::compressed_sparse_row_graph::set_up_backward_property_links

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 912 · function

```
void boost::compressed_sparse_row_graph::set_up_backward_property_links()
```

AST · строки 912–923

```
914 Объявляет — std::pair< edge_iterator, edge_iterator > e = edges(*this);
915 Вызывает m_backward.assign_unsorted_multi_pass_edges( detail::transpose_edges(detail::make_edge_to_index_pair_iter( *this, get(vertex_index, *this), e.first)), detail::transpose_edges(detail::make_edge_to_index_pair_iter( *this, get(vertex_index, *this), e.second)), boost::counting_iterator< EdgeIndex >(0), m_forward.m_rowstart.size() - 1, typed_identity_property_map< Vertex >(), keep_all())
```

<a id="sym-1660067"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 928 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 928–937

```
932 Инициализирует — : inherited_vertex_properties(numverts), m_property(prop)
934 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, numverts, typed_identity_property_map< Vertex >(), keep_all())
936 Вызывает set_up_backward_property_links()
```

<a id="sym-1660068"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 941 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numverts,const GraphProperty & prop=GraphProperty ())
```

AST · строки 941–951

```
945 Инициализирует — : inherited_vertex_properties(numverts), m_forward(), m_property(prop)
947 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, ep_iter, numverts, typed_identity_property_map< Vertex >(), keep_all())
950 Вызывает set_up_backward_property_links()
```

<a id="sym-1660069"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 957 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_global_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 957–967

```
962 Инициализирует — : inherited_vertex_properties(numlocalverts), m_forward(), m_property(prop)
964 Вызывает m_forward.assign_unsorted_multi_pass_edges( edge_begin, edge_end, numlocalverts, global_to_local, source_pred)
966 Вызывает set_up_backward_property_links()
```

<a id="sym-1660070"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 973 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(edges_are_unsorted_multi_pass_global_t,MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred,const GraphProperty & prop=GraphProperty ())
```

AST · строки 973–983

```
978 Инициализирует — : inherited_vertex_properties(numlocalverts), m_forward(), m_property(prop)
980 Вызывает m_forward.assign_unsorted_multi_pass_edges(edge_begin, edge_end, ep_iter, numlocalverts, global_to_local, source_pred)
982 Вызывает set_up_backward_property_links()
```

<a id="sym-1660071"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 987 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g,const VertexIndexMap & vi,vertices_size_type numverts,edges_size_type numedges)
```

AST · строки 987–993

```
989 Инициализирует — : m_property()
991 Вызывает assign(g, vi, numverts, numedges)
992 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660072"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 997 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g,const VertexIndexMap & vi)
```

AST · строки 997–1010

```
998 Инициализирует — : m_property()
1000 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
1001 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
1004   Обновляет numedges операцией *= с 2
1007 Объявляет — vertices_size_type numverts = num_vertices(g);
1008 Вызывает assign(g, vi, numverts, numedges)
1009 Вызывает inherited_vertex_properties::resize(numverts)
```

<a id="sym-1660073"></a>

## boost::compressed_sparse_row_graph::compressed_sparse_row_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1014 · function

```
boost::compressed_sparse_row_graph::compressed_sparse_row_graph(const Graph & g)
```

AST · строки 1014–1024

```
1014 Инициализирует — : m_property()
1016 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
1017 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
1020   Обновляет numedges операцией *= с 2
1023 Вызывает assign(g, get(vertex_index, g), num_vertices(g), numedges)
```

<a id="sym-1660074"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1031 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g,const VertexIndexMap & vi,vertices_size_type numverts,edges_size_type numedges)
```

AST · строки 1031–1037

```
1034 Вызывает m_forward.assign(g, vi, numverts, numedges)
1035 Вызывает inherited_vertex_properties::resize(numverts)
1036 Вызывает set_up_backward_property_links()
```

<a id="sym-1660075"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1041 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g,const VertexIndexMap & vi)
```

AST · строки 1041–1054

```
1043 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
1044 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
1047   Обновляет numedges операцией *= с 2
1050 Объявляет — vertices_size_type numverts = num_vertices(g);
1051 Вызывает m_forward.assign(g, vi, numverts, numedges)
1052 Вызывает inherited_vertex_properties::resize(numverts)
1053 Вызывает set_up_backward_property_links()
```

<a id="sym-1660076"></a>

## boost::compressed_sparse_row_graph::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1057 · function

```
void boost::compressed_sparse_row_graph::assign(const Graph & g)
```

AST · строки 1057–1070

```
1059 Объявляет — typename graph_traits< Graph >::edges_size_type numedges = num_edges(g);
1060 Если (is_same< typename graph_traits< Graph >::directed_category, undirectedS >::value)
1063   Обновляет numedges операцией *= с 2
1066 Объявляет — vertices_size_type numverts = num_vertices(g);
1067 Вызывает m_forward.assign(g, get(vertex_index, g), numverts, numedges)
1068 Вызывает inherited_vertex_properties::resize(numverts)
1069 Вызывает set_up_backward_property_links()
```

<a id="sym-1660077"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1075 · function

```
edge_push_back_type & boost::compressed_sparse_row_graph::operator [](const edge_descriptor & v)
```

Границы Ctags · строки 1075–1078

```
1077 Возвращает m_forward.m_edge_properties[get(edge_index, *this, v)]
```

<a id="sym-1660078"></a>

## boost::compressed_sparse_row_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1080 · function

```
const edge_push_back_type & boost::compressed_sparse_row_graph::operator [](const edge_descriptor & v) const
```

Границы Ctags · строки 1080–1083

```
1082 Возвращает m_forward.m_edge_properties[get(edge_index, *this, v)]
```

<a id="sym-1660079"></a>

## boost::compressed_sparse_row_graph::vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1086 · function

```
inherited_vertex_properties & boost::compressed_sparse_row_graph::vertex_properties()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1086–1086

```
1086 Возвращает *this
```

<a id="sym-1660080"></a>

## boost::compressed_sparse_row_graph::vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1087 · function

```
const inherited_vertex_properties & boost::compressed_sparse_row_graph::vertex_properties() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1087–1090

```
1089 Возвращает *this
```

<a id="sym-1660081"></a>

## boost::compressed_sparse_row_graph::edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1091 · function

```
forward_type::inherited_edge_properties & boost::compressed_sparse_row_graph::edge_properties()
```

Границы Ctags · строки 1091–1094

```
1093 Возвращает m_forward
```

<a id="sym-1660082"></a>

## boost::compressed_sparse_row_graph::edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1096 · function

```
const typename forward_type::inherited_edge_properties & boost::compressed_sparse_row_graph::edge_properties() const
```

AST · строки 1096–1099

```
1098 Возвращает m_forward
```

<a id="sym-1660083"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1108 · function

```
Vertex boost::add_vertex(BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1108–1111

```
1110 Фрагмент с неоднозначным синтаксисом — add_vertex(g, typename BOOST_CSR_GRAPH_TYPE::vertex_bundled())
1110 Операция — ;
```

<a id="sym-1660084"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1114 · function

```
Vertex boost::add_vertex(BOOST_DIR_CSR_GRAPH_TYPE & g,typename BOOST_DIR_CSR_GRAPH_TYPE::vertex_bundled const & p)
```

AST · строки 1114–1121

```
1117 Объявляет — Vertex old_num_verts_plus_one = g.m_forward.m_rowstart.size();
1118 Вызывает g.m_forward.m_rowstart.push_back(g.m_forward.m_rowstart.back())
1119 Вызывает g.vertex_properties().push_back(p)
1120 Возвращает old_num_verts_plus_one - 1
```

<a id="sym-1660085"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1124 · function

```
Vertex boost::add_vertex(BOOST_BIDIR_CSR_GRAPH_TYPE & g,typename BOOST_BIDIR_CSR_GRAPH_TYPE::vertex_bundled const & p)
```

AST · строки 1124–1132

```
1127 Объявляет — Vertex old_num_verts_plus_one = g.m_forward.m_rowstart.size();
1128 Вызывает g.m_forward.m_rowstart.push_back(g.m_forward.m_rowstart.back())
1129 Вызывает g.m_backward.m_rowstart.push_back(g.m_backward.m_rowstart.back())
1130 Вызывает g.vertex_properties().push_back(p)
1131 Возвращает old_num_verts_plus_one - 1
```

<a id="sym-1660086"></a>

## boost::add_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1135 · function

```
Vertex boost::add_vertices(typename BOOST_DIR_CSR_GRAPH_TYPE::vertices_size_type count,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

AST · строки 1135–1144

```
1139 Объявляет — Vertex old_num_verts_plus_one = g.m_forward.m_rowstart.size();
1140 Объявляет — EdgeIndex numedges = g.m_forward.m_rowstart.back();
1141 Вызывает g.m_forward.m_rowstart.resize(old_num_verts_plus_one + count, numedges)
1142 Вызывает g.vertex_properties().resize(num_vertices(g))
1143 Возвращает old_num_verts_plus_one - 1
```

<a id="sym-1660087"></a>

## boost::add_edges_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1150 · function

```
void boost::add_edges_sorted(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_sorted_internal с аргументами first_sorted, last_sorted, ep_iter_sorted. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1155

```
1154 Вызывает g.add_edges_sorted_internal(first_sorted, last_sorted, ep_iter_sorted)
```

<a id="sym-1660088"></a>

## boost::add_edges_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1160 · function

```
void boost::add_edges_sorted(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_sorted_internal с аргументами first_sorted, last_sorted. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1164

```
1163 Вызывает g.add_edges_sorted_internal(first_sorted, last_sorted)
```

<a id="sym-1660089"></a>

## boost::add_edges_sorted_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1169 · function

```
void boost::add_edges_sorted_global(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted,const GlobalToLocal & global_to_local,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_sorted_internal_global с аргументами  first_sorted, last_sorted, ep_iter_sorted, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 1169–1175

```
1173 Вызывает g.add_edges_sorted_internal_global( first_sorted, last_sorted, ep_iter_sorted, global_to_local)
```

<a id="sym-1660090"></a>

## boost::add_edges_sorted_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1180 · function

```
void boost::add_edges_sorted_global(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,const GlobalToLocal & global_to_local,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_sorted_internal_global с аргументами  first_sorted, last_sorted, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 1180–1186

```
1184 Вызывает g.add_edges_sorted_internal_global( first_sorted, last_sorted, global_to_local)
```

<a id="sym-1660091"></a>

## boost::add_edges_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1191 · function

```
void boost::add_edges_global(InputIterator first,InputIterator last,const GlobalToLocal & global_to_local,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_internal с аргументами first, last, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 1191–1195

```
1194 Вызывает g.add_edges_internal(first, last, global_to_local)
```

<a id="sym-1660092"></a>

## boost::add_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1199 · function

```
void boost::add_edges(InputIterator first,InputIterator last,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_internal с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1199–1203

```
1202 Вызывает g.add_edges_internal(first, last)
```

<a id="sym-1660093"></a>

## boost::add_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1209 · function

```
void boost::add_edges(InputIterator first,InputIterator last,EPIterator ep_iter,EPIterator ep_iter_end,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_internal с аргументами first, last, ep_iter, ep_iter_end. Сам вызов записан как отдельная инструкция.

AST · строки 1209–1213

```
1212 Вызывает g.add_edges_internal(first, last, ep_iter, ep_iter_end)
```

<a id="sym-1660094"></a>

## boost::add_edges_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1217 · function

```
void boost::add_edges_global(InputIterator first,InputIterator last,EPIterator ep_iter,EPIterator ep_iter_end,const GlobalToLocal & global_to_local,BOOST_DIR_CSR_GRAPH_TYPE & g)
```

Передаёт управление g.add_edges_internal с аргументами first, last, ep_iter, ep_iter_end, global_to_local. Сам вызов записан как отдельная инструкция.

AST · строки 1217–1222

```
1221 Вызывает g.add_edges_internal(first, last, ep_iter, ep_iter_end, global_to_local)
```

<a id="sym-1660095"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1226 · function

```
Vertex boost::num_vertices(const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1226–1229

```
1228 Возвращает g.m_forward.m_rowstart.size() - 1
```

<a id="sym-1660096"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1233 · function

```
std::pair<counting_iterator<Vertex>,counting_iterator<Vertex>> boost::vertices(const BOOST_CSR_GRAPH_TYPE & g)
```

Границы Ctags · строки 1233–1237

```
1235 Возвращает std::make_pair(counting_iterator< Vertex >(0), counting_iterator< Vertex >(num_vertices(g)))
```

<a id="sym-1660097"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1241 · function

```
Vertex boost::source(typename BOOST_CSR_GRAPH_TYPE::edge_descriptor e,const BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1241–1245

```
1244 Возвращает e.src
```

<a id="sym-1660098"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1248 · function

```
Vertex boost::target(typename BOOST_CSR_GRAPH_TYPE::edge_descriptor e,const BOOST_CSR_GRAPH_TYPE & g)
```

Возвращает результат индексирования g.m_forward.m_column значением e.idx. Проверка допустимости индекса внутри оператора [] зависит от типа g.m_forward.m_column.

AST · строки 1248–1252

```
1251 Возвращает g.m_forward.m_column[e.idx]
```

<a id="sym-1660099"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1257 · function

```
std::pair<typename BOOST_CSR_GRAPH_TYPE::out_edge_iterator,typename BOOST_CSR_GRAPH_TYPE::out_edge_iterator> boost::out_edges(Vertex v,const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1257–1264

```
1259 Операция — typedef typename BOOST_CSR_GRAPH_TYPE::edge_descriptor ed;
1260 Операция — typedef typename BOOST_CSR_GRAPH_TYPE::out_edge_iterator it;
1261 Объявляет — EdgeIndex v_row_start = g.m_forward.m_rowstart[v];
1262 Объявляет — EdgeIndex next_row_start = g.m_forward.m_rowstart[v + 1];
1263 Возвращает std::make_pair(it(ed(v, v_row_start)), it(ed(v, next_row_start)))
```

<a id="sym-1660100"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1267 · function

```
EdgeIndex boost::out_degree(Vertex v,const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1267–1272

```
1269 Объявляет — EdgeIndex v_row_start = g.m_forward.m_rowstart[v];
1270 Объявляет — EdgeIndex next_row_start = g.m_forward.m_rowstart[v + 1];
1271 Возвращает next_row_start - v_row_start
```

<a id="sym-1660101"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1277 · function

```
std::pair<typename BOOST_BIDIR_CSR_GRAPH_TYPE::in_edge_iterator,typename BOOST_BIDIR_CSR_GRAPH_TYPE::in_edge_iterator> boost::in_edges(Vertex v,const BOOST_BIDIR_CSR_GRAPH_TYPE & g)
```

AST · строки 1277–1283

```
1279 Операция — typedef typename BOOST_BIDIR_CSR_GRAPH_TYPE::in_edge_iterator it;
1280 Объявляет — EdgeIndex v_row_start = g.m_backward.m_rowstart[v];
1281 Объявляет — EdgeIndex next_row_start = g.m_backward.m_rowstart[v + 1];
1282 Возвращает std::make_pair(it(g, v_row_start), it(g, next_row_start))
```

<a id="sym-1660102"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1286 · function

```
EdgeIndex boost::in_degree(Vertex v,const BOOST_BIDIR_CSR_GRAPH_TYPE & g)
```

AST · строки 1286–1291

```
1288 Объявляет — EdgeIndex v_row_start = g.m_backward.m_rowstart[v];
1289 Объявляет — EdgeIndex next_row_start = g.m_backward.m_rowstart[v + 1];
1290 Возвращает next_row_start - v_row_start
```

<a id="sym-1660103"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1297 · function

```
std::pair<typename BOOST_CSR_GRAPH_TYPE::adjacency_iterator,typename BOOST_CSR_GRAPH_TYPE::adjacency_iterator> boost::adjacent_vertices(Vertex v,const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1297–1303

```
1299 Объявляет — EdgeIndex v_row_start = g.m_forward.m_rowstart[v];
1300 Объявляет — EdgeIndex next_row_start = g.m_forward.m_rowstart[v + 1];
1301 Возвращает std::make_pair(g.m_forward.m_column.begin() + v_row_start, g.m_forward.m_column.begin() + next_row_start)
```

<a id="sym-1660104"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1307 · function

```
graph_traits<BOOST_CSR_GRAPH_TYPE>::vertex_descriptor boost::vertex(typename graph_traits<BOOST_CSR_GRAPH_TYPE>::vertex_descriptor i,const BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1307–1312

```
1311 Возвращает i
```

<a id="sym-1660105"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1317 · function

```
std::pair<typename BOOST_CSR_GRAPH_TYPE::edge_descriptor,bool> boost::edge(Vertex i,Vertex j,const BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1317–1329

```
1320 Операция — typedef typename BOOST_CSR_GRAPH_TYPE::out_edge_iterator out_edge_iter;
1321 Объявляет — std::pair< out_edge_iter, out_edge_iter > range = out_edges(i, g);
1322 Цикл — for (; range.first != range.second; ++range.first)
1324   Если (target(*range.first, g) == j)
1325     Возвращает std::make_pair(*range.first, true)
1327 Возвращает std::make_pair( typename BOOST_CSR_GRAPH_TYPE::edge_descriptor(), false)
```

<a id="sym-1660106"></a>

## boost::edge_from_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1333 · function

```
BOOST_CSR_GRAPH_TYPE::edge_descriptor boost::edge_from_index(EdgeIndex idx,const BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1333–1344

```
1336 Операция — typedef typename std::vector< EdgeIndex >::const_iterator row_start_iter;
1337 Вызывает BOOST_ASSERT(idx < num_edges(g))
1338 Объявляет — row_start_iter src_plus_1 = std::upper_bound( g.m_forward.m_rowstart.begin(), g.m_forward.m_rowstart.end(), idx);
1342 Объявляет — Vertex src = (src_plus_1 - g.m_forward.m_rowstart.begin()) - 1;
1343 Возвращает typename BOOST_CSR_GRAPH_TYPE::edge_descriptor(src, idx)
```

<a id="sym-1660107"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1347 · function

```
EdgeIndex boost::num_edges(const BOOST_CSR_GRAPH_TYPE & g)
```

Возвращает результат g.m_forward.m_column.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1347–1350

```
1349 Возвращает g.m_forward.m_column.size()
```

<a id="sym-1660108"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1355 · function

```
std::pair<typename BOOST_CSR_GRAPH_TYPE::edge_iterator,typename BOOST_CSR_GRAPH_TYPE::edge_iterator> boost::edges(const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1355–1373

```
1357 Операция — typedef typename BOOST_CSR_GRAPH_TYPE::edge_iterator ei;
1358 Операция — typedef typename BOOST_CSR_GRAPH_TYPE::edge_descriptor edgedesc;
1359 Если (g.m_forward.m_rowstart.size() == 1 || g.m_forward.m_column.empty())
1361   Возвращает std::make_pair(ei(), ei())
1363 Иначе
1366   Объявляет — Vertex src = 0;
1367   Цикл с условием — while (g.m_forward.m_rowstart[src + 1] == 0)
1368     Операция — ++src
1369   Возвращает std::make_pair( ei(g, edgedesc(src, 0), g.m_forward.m_rowstart[src + 1]), ei(g, edgedesc(num_vertices(g), g.m_forward.m_column.size()), 0))
```

<a id="sym-1660109"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1379 · function

```
void boost::set_property(BOOST_CSR_GRAPH_TYPE & g,Tag tag,const Value & value)
```

AST · строки 1379–1382

```
1381 Записывает в get_property_value(g.m_property, tag) значение value
```

<a id="sym-1660110"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1385 · function

```
graph_property<BOOST_CSR_GRAPH_TYPE,Tag>::type & boost::get_property(BOOST_CSR_GRAPH_TYPE & g,Tag tag)
```

Возвращает результат get_property_value с аргументами g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1385–1389

```
1388 Возвращает get_property_value(g.m_property, tag)
```

<a id="sym-1660111"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1393 · function

```
const typename graph_property<BOOST_CSR_GRAPH_TYPE,Tag>::type & boost::get_property(const BOOST_CSR_GRAPH_TYPE & g,Tag tag)
```

Возвращает результат get_property_value с аргументами g.m_property, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1396

```
1395 Возвращает get_property_value(g.m_property, tag)
```

<a id="sym-1660112"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1477 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,Tag>::type boost::get(Tag tag,BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1477–1482

```
1480 Возвращает typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::type(tag, get(typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::all_tag(), g))
```

<a id="sym-1660113"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1485 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,Tag>::const_type boost::get(Tag tag,const BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1485–1490

```
1488 Возвращает typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::const_type(tag, get(typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::all_tag(), g))
```

<a id="sym-1660114"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1495 · function

```
property_traits<typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::type>::reference boost::get(Tag tag,BOOST_CSR_GRAPH_TYPE & g,typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::key_type k)
```

AST · строки 1495–1504

```
1498 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::all_tag all_tag;
1499 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, all_tag >::type outer_pm;
1501 Возвращает lookup_one_property< typename property_traits< outer_pm >::value_type, Tag >::lookup(get(all_tag(), g, k), tag)
```

<a id="sym-1660115"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1509 · function

```
property_traits<typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::const_type>::reference boost::get(Tag tag,const BOOST_CSR_GRAPH_TYPE & g,typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::key_type k)
```

AST · строки 1509–1518

```
1512 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::all_tag all_tag;
1513 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, all_tag >::const_type outer_pm;
1515 Возвращает lookup_one_property< const typename property_traits< outer_pm >::value_type, Tag >::lookup(get(all_tag(), g, k), tag)
```

<a id="sym-1660116"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1521 · function

```
void boost::put(Tag tag,BOOST_CSR_GRAPH_TYPE & g,typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::key_type k,typename lookup_one_property<typename property_map<BOOST_CSR_GRAPH_TYPE,Tag>::plist_type,Tag>::type val)
```

AST · строки 1521–1532

```
1527 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::all_tag all_tag;
1528 Записывает в lookup_one_property< typename property_map< BOOST_CSR_GRAPH_TYPE, Tag >::plist_type, Tag >::lookup(get(all_tag(), g, k), tag) значение val
```

<a id="sym-1660117"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1583 · function

```
typed_identity_property_map<Vertex> boost::get(vertex_index_t,const BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1583–1587

```
1586 Возвращает typed_identity_property_map< Vertex >()
```

<a id="sym-1660118"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1590 · function

```
Vertex boost::get(vertex_index_t,const BOOST_CSR_GRAPH_TYPE &,Vertex v)
```

AST · строки 1590–1593

```
1592 Возвращает v
```

<a id="sym-1660119"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1596 · function

```
typed_identity_property_map<Vertex> boost::get(vertex_index_t,BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1596–1600

```
1599 Возвращает typed_identity_property_map< Vertex >()
```

<a id="sym-1660120"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1603 · function

```
Vertex boost::get(vertex_index_t,BOOST_CSR_GRAPH_TYPE &,Vertex v)
```

AST · строки 1603–1606

```
1605 Возвращает v
```

<a id="sym-1660121"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1610 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,edge_index_t>::const_type boost::get(edge_index_t,const BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1610–1616

```
1612 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, edge_index_t >::const_type result_type;
1615 Возвращает result_type()
```

<a id="sym-1660122"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1619 · function

```
EdgeIndex boost::get(edge_index_t,const BOOST_CSR_GRAPH_TYPE &,typename BOOST_CSR_GRAPH_TYPE::edge_descriptor e)
```

AST · строки 1619–1623

```
1622 Возвращает e.idx
```

<a id="sym-1660123"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1627 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,edge_index_t>::const_type boost::get(edge_index_t,BOOST_CSR_GRAPH_TYPE &)
```

AST · строки 1627–1633

```
1629 Операция — typedef typename property_map< BOOST_CSR_GRAPH_TYPE, edge_index_t >::const_type result_type;
1632 Возвращает result_type()
```

<a id="sym-1660124"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1636 · function

```
EdgeIndex boost::get(edge_index_t,BOOST_CSR_GRAPH_TYPE &,typename BOOST_CSR_GRAPH_TYPE::edge_descriptor e)
```

AST · строки 1636–1640

```
1639 Возвращает e.idx
```

<a id="sym-1660125"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1643 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,vertex_all_t>::type boost::get(vertex_all_t,BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1643–1647

```
1646 Возвращает g.get_vertex_bundle(get(vertex_index, g))
```

<a id="sym-1660126"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1651 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,vertex_all_t>::const_type boost::get(vertex_all_t,const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1651–1654

```
1653 Возвращает g.get_vertex_bundle(get(vertex_index, g))
```

<a id="sym-1660127"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1657 · function

```
VertexProperty & boost::get(vertex_all_t,BOOST_CSR_GRAPH_TYPE & g,Vertex v)
```

Границы Ctags · строки 1657–1660

```
1659 Возвращает get(vertex_all, g)[v]
```

<a id="sym-1660128"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1663 · function

```
const VertexProperty & boost::get(vertex_all_t,const BOOST_CSR_GRAPH_TYPE & g,Vertex v)
```

Границы Ctags · строки 1663–1667

```
1666 Возвращает get(vertex_all, g)[v]
```

<a id="sym-1660129"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1670 · function

```
void boost::put(vertex_all_t,BOOST_CSR_GRAPH_TYPE & g,Vertex v,const VertexProperty & val)
```

AST · строки 1670–1674

```
1673 Вызывает put(get(vertex_all, g), v, val)
```

<a id="sym-1660130"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1677 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,edge_all_t>::type boost::get(edge_all_t,BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1677–1681

```
1680 Возвращает g.m_forward.get_edge_bundle(get(edge_index, g))
```

<a id="sym-1660131"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1685 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,edge_all_t>::const_type boost::get(edge_all_t,const BOOST_CSR_GRAPH_TYPE & g)
```

AST · строки 1685–1688

```
1687 Возвращает g.m_forward.get_edge_bundle(get(edge_index, g))
```

<a id="sym-1660132"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1691 · function

```
EdgeProperty & boost::get(edge_all_t,BOOST_CSR_GRAPH_TYPE & g,const typename BOOST_CSR_GRAPH_TYPE::edge_descriptor & e)
```

Границы Ctags · строки 1691–1695

```
1694 Возвращает get(edge_all, g)[e]
```

<a id="sym-1660133"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1698 · function

```
const EdgeProperty & boost::get(edge_all_t,const BOOST_CSR_GRAPH_TYPE & g,const typename BOOST_CSR_GRAPH_TYPE::edge_descriptor & e)
```

Границы Ctags · строки 1698–1702

```
1701 Возвращает get(edge_all, g)[e]
```

<a id="sym-1660134"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1705 · function

```
void boost::put(edge_all_t,BOOST_CSR_GRAPH_TYPE & g,const typename BOOST_CSR_GRAPH_TYPE::edge_descriptor & e,const EdgeProperty & val)
```

AST · строки 1705–1710

```
1709 Вызывает put(get(edge_all, g), e, val)
```

<a id="sym-1660135"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1713 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,graph_all_t>::type boost::get(graph_all_t,BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1713–1718

```
1716 Возвращает typename property_map< BOOST_CSR_GRAPH_TYPE, graph_all_t >::type( g.m_property)
```

<a id="sym-1660136"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1722 · function

```
property_map<BOOST_CSR_GRAPH_TYPE,graph_all_t>::const_type boost::get(graph_all_t,const BOOST_CSR_GRAPH_TYPE & g)
```

AST с фрагментами · строки 1722–1727

```
1724 Возвращает typename property_map< BOOST_CSR_GRAPH_TYPE, graph_all_t >::const_type( g.m_property)
```

<a id="sym-1660137"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1730 · function

```
GraphProperty & boost::get(graph_all_t,BOOST_CSR_GRAPH_TYPE & g,BOOST_CSR_GRAPH_TYPE *)
```

Границы Ctags · строки 1730–1734

```
1733 Возвращает g.m_property
```

<a id="sym-1660138"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1737 · function

```
const GraphProperty & boost::get(graph_all_t,const BOOST_CSR_GRAPH_TYPE & g,BOOST_CSR_GRAPH_TYPE *)
```

Границы Ctags · строки 1737–1741

```
1740 Возвращает g.m_property
```

<a id="sym-1660139"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/compressed_sparse_row_graph.hpp, строка 1744 · function

```
void boost::put(graph_all_t,BOOST_CSR_GRAPH_TYPE & g,BOOST_CSR_GRAPH_TYPE *,const GraphProperty & val)
```

Выполняет присваивание g.m_property из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1744–1748

```
1747 Записывает в g.m_property значение val
```

<a id="sym-1660140"></a>

## boost::detail::components_recorder::components_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/connected_components.hpp, строка 38 · function

```
boost::detail::components_recorder::components_recorder(ComponentsMap c,comp_type & c_count)
```

AST · строки 38–41

```
39 Инициализирует — : m_component(c), m_count(c_count)
40 Пустое тело функции.
```

<a id="sym-1660141"></a>

## boost::detail::components_recorder::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/connected_components.hpp, строка 43 · function

```
void boost::detail::components_recorder::start_vertex(Vertex,Graph &)
```

AST · строки 43–49

```
45 Если (m_count == (std::numeric_limits< comp_type >::max)())
46   Записывает в m_count значение 0
47 Иначе
48   Операция — ++m_count
```

<a id="sym-1660142"></a>

## boost::detail::components_recorder::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/connected_components.hpp, строка 51 · function

```
void boost::detail::components_recorder::discover_vertex(Vertex u,Graph &)
```

Передаёт управление put с аргументами m_component, u, m_count. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает put(m_component, u, m_count)
```

<a id="sym-1660143"></a>

## boost::connected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/connected_components.hpp, строка 68 · function

```
property_traits<ComponentMap>::value_type boost::connected_components(const Graph & g,ComponentMap c,const bgl_named_params<P,T,R> & params BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 68–86

```
72 Если (num_vertices(g) == 0)
73   Возвращает 0
75 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
76 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< ComponentMap, Vertex >))
77 Операция — typedef typename boost::graph_traits< Graph >::directed_category directed;
78 Вызывает BOOST_STATIC_ASSERT((boost::is_same< directed, undirected_tag >::value))
80 Операция — typedef typename property_traits< ComponentMap >::value_type comp_type;
82 Объявляет — comp_type c_count((std::numeric_limits< comp_type >::max)());
83 Объявляет — detail::components_recorder< ComponentMap > vis(c, c_count);
84 Вызывает depth_first_search(g, params.visitor(vis))
85 Возвращает c_count + 1
```

<a id="sym-1660144"></a>

## boost::connected_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/connected_components.hpp, строка 90 · function

```
property_traits<ComponentMap>::value_type boost::connected_components(const Graph & g,ComponentMap c BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 90–108

```
94 Если (num_vertices(g) == 0)
95   Возвращает 0
97 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
98 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< ComponentMap, Vertex >))
102 Операция — typedef typename property_traits< ComponentMap >::value_type comp_type;
104 Объявляет — comp_type c_count((std::numeric_limits< comp_type >::max)());
105 Объявляет — detail::components_recorder< ComponentMap > vis(c, c_count);
106 Вызывает depth_first_search(g, visitor(vis))
107 Возвращает c_count + 1
```

<a id="sym-1660145"></a>

## boost::detail::remove_reverse_edge_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 63 · function

```
Desc boost::detail::remove_reverse_edge_descriptor::convert(const Desc & d,const Graph &)
```

AST · строки 63–63

```
63 Возвращает d
```

<a id="sym-1660146"></a>

## boost::detail::remove_reverse_edge_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 71 · function

```
Desc boost::detail::remove_reverse_edge_descriptor::convert(const reverse_graph_edge_descriptor<Desc> & d,const Graph & g)
```

Возвращает результат get с аргументами edge_underlying, g, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–75

```
74 Возвращает get(edge_underlying, g, d)
```

<a id="sym-1660147"></a>

## boost::detail::add_reverse_edge_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 87 · function

```
Desc boost::detail::add_reverse_edge_descriptor::convert(const Desc & d)
```

AST · строки 87–87

```
87 Возвращает d
```

<a id="sym-1660148"></a>

## boost::detail::add_reverse_edge_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 94 · function

```
reverse_graph_edge_descriptor<Desc> boost::detail::add_reverse_edge_descriptor::convert(const Desc & d)
```

AST · строки 94–97

```
96 Возвращает reverse_graph_edge_descriptor< Desc >(d)
```

<a id="sym-1660149"></a>

## boost::detail::add_reverse_edge_descriptor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 105 · function

```
reverse_graph_edge_descriptor<Desc> boost::detail::add_reverse_edge_descriptor::convert(const reverse_graph_edge_descriptor<Desc> & d)
```

AST · строки 105–109

```
108 Возвращает d
```

<a id="sym-1660150"></a>

## boost::detail::edge_copier::edge_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 116 · function

```
boost::detail::edge_copier::edge_copier(const Graph1 & g1,Graph2 & g2)
```

AST · строки 116–119

```
117 Инициализирует — : edge_all_map1(get(edge_all, g1)), edge_all_map2(get(edge_all, g2))
118 Пустое тело функции.
```

<a id="sym-1660151"></a>

## boost::detail::edge_copier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 122 · function

```
void boost::detail::edge_copier::operator ()(const Edge1 & e1,Edge2 & e2) const
```

AST · строки 122–127

```
124 Вызывает put(edge_all_map2, e2, get(edge_all_map1, add_reverse_edge_descriptor< Edge1, Graph1 >::convert(e1)))
```

<a id="sym-1660152"></a>

## boost::detail::make_edge_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 132 · function

```
edge_copier<Graph1,Graph2> boost::detail::make_edge_copier(const Graph1 & g1,Graph2 & g2)
```

AST · строки 132–136

```
135 Возвращает edge_copier< Graph1, Graph2 >(g1, g2)
```

<a id="sym-1660153"></a>

## boost::detail::vertex_copier::vertex_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 140 · function

```
boost::detail::vertex_copier::vertex_copier(const Graph1 & g1,Graph2 & g2)
```

AST · строки 140–144

```
141 Инициализирует — : vertex_all_map1(get(vertex_all, g1)) , vertex_all_map2(get(vertex_all, g2))
143 Пустое тело функции.
```

<a id="sym-1660154"></a>

## boost::detail::vertex_copier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 147 · function

```
void boost::detail::vertex_copier::operator ()(const Vertex1 & v1,Vertex2 & v2) const
```

AST · строки 147–150

```
149 Вызывает put(vertex_all_map2, v2, get(vertex_all_map1, v1))
```

<a id="sym-1660155"></a>

## boost::detail::make_vertex_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 157 · function

```
vertex_copier<Graph1,Graph2> boost::detail::make_vertex_copier(const Graph1 & g1,Graph2 & g2)
```

AST · строки 157–161

```
160 Возвращает vertex_copier< Graph1, Graph2 >(g1, g2)
```

<a id="sym-1660156"></a>

## boost::detail::copy_graph_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 176 · function

```
void boost::detail::copy_graph_impl::apply(const Graph & g_in,MutableGraph & g_out,CopyVertex copy_vertex,CopyEdge copy_edge,Orig2CopyVertexIndexMap orig2copy,IndexMap)
```

AST · строки 176–201

```
180 Операция — typedef remove_reverse_edge_descriptor< Graph, typename graph_traits< Graph >::edge_descriptor > cvt;
183 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
184 Цикл — for (boost::tie(vi, vi_end) = vertices(g_in); vi != vi_end; ++vi)
186   Объявляет — typename graph_traits< MutableGraph >::vertex_descriptor new_v = add_vertex(g_out);
188   Вызывает put(orig2copy, *vi, new_v)
189   Вызывает copy_vertex(*vi, new_v)
191 Объявляет — typename graph_traits< Graph >::edge_iterator ei, ei_end;
192 Цикл — for (boost::tie(ei, ei_end) = edges(g_in); ei != ei_end; ++ei)
194   Объявляет — typename graph_traits< MutableGraph >::edge_descriptor new_e;
195   Объявляет — bool inserted;
196   Записывает в boost::tie(new_e, inserted) значение add_edge(get(orig2copy, source(*ei, g_in)), get(orig2copy, target(*ei, g_in)), g_out)
199   Вызывает copy_edge(cvt::convert(*ei, g_in), new_e)
```

<a id="sym-1660157"></a>

## boost::detail::copy_graph_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 210 · function

```
void boost::detail::copy_graph_impl::apply(const Graph & g_in,MutableGraph & g_out,CopyVertex copy_vertex,CopyEdge copy_edge,Orig2CopyVertexIndexMap orig2copy,IndexMap)
```

AST · строки 210–240

```
214 Операция — typedef remove_reverse_edge_descriptor< Graph, typename graph_traits< Graph >::edge_descriptor > cvt;
217 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
218 Цикл — for (boost::tie(vi, vi_end) = vertices(g_in); vi != vi_end; ++vi)
220   Объявляет — typename graph_traits< MutableGraph >::vertex_descriptor new_v = add_vertex(g_out);
222   Вызывает put(orig2copy, *vi, new_v)
223   Вызывает copy_vertex(*vi, new_v)
225 Цикл — for (boost::tie(vi, vi_end) = vertices(g_in); vi != vi_end; ++vi)
227   Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end;
228   Цикл — for (boost::tie(ei, ei_end) = out_edges(*vi, g_in); ei != ei_end; ++ei)
231     Объявляет — typename graph_traits< MutableGraph >::edge_descriptor new_e;
233     Объявляет — bool inserted;
234     Записывает в boost::tie(new_e, inserted) значение add_edge(get(orig2copy, source(*ei, g_in)), get(orig2copy, target(*ei, g_in)), g_out)
237     Вызывает copy_edge(cvt::convert(*ei, g_in), new_e)
```

<a id="sym-1660158"></a>

## boost::detail::copy_graph_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 249 · function

```
void boost::detail::copy_graph_impl::apply(const Graph & g_in,MutableGraph & g_out,CopyVertex copy_vertex,CopyEdge copy_edge,Orig2CopyVertexIndexMap orig2copy,IndexMap index_map)
```

AST · строки 249–287

```
253 Операция — typedef remove_reverse_edge_descriptor< Graph, typename graph_traits< Graph >::edge_descriptor > cvt;
256 Операция — typedef color_traits< default_color_type > Color;
257 Объявляет — std::vector< default_color_type > color( num_vertices(g_in), Color::white());
259 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
260 Цикл — for (boost::tie(vi, vi_end) = vertices(g_in); vi != vi_end; ++vi)
262   Объявляет — typename graph_traits< MutableGraph >::vertex_descriptor new_v = add_vertex(g_out);
264   Вызывает put(orig2copy, *vi, new_v)
265   Вызывает copy_vertex(*vi, new_v)
267 Цикл — for (boost::tie(vi, vi_end) = vertices(g_in); vi != vi_end; ++vi)
269   Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end;
270   Цикл — for (boost::tie(ei, ei_end) = out_edges(*vi, g_in); ei != ei_end; ++ei)
273     Объявляет — typename graph_traits< MutableGraph >::edge_descriptor new_e;
275     Объявляет — bool inserted;
276     Если (color[get(index_map, target(*ei, g_in))] == Color::white())
279       Записывает в boost::tie(new_e, inserted) значение add_edge(get(orig2copy, source(*ei, g_in)), get(orig2copy, target(*ei, g_in)), g_out)
282       Вызывает copy_edge(cvt::convert(*ei, g_in), new_e)
285   Записывает в color[get(index_map, *vi)] значение Color::black()
```

<a id="sym-1660159"></a>

## boost::detail::choose_copier_parameter::bind_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 310 · function

```
result_type boost::detail::choose_copier_parameter::bind_::apply(const P & p,const G1 &,G2 &)
```

AST · строки 310–310

```
310 Возвращает p
```

<a id="sym-1660160"></a>

## boost::detail::choose_default_edge_copier::bind_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 318 · function

```
result_type boost::detail::choose_default_edge_copier::bind_::apply(const P &,const G1 & g1,G2 & g2)
```

Возвращает результат result_type с аргументами g1, g2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает result_type(g1, g2)
```

<a id="sym-1660161"></a>

## boost::detail::choose_edge_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 342 · function

```
detail::choose_edge_copier_helper<Param,G1,G2>::result_type boost::detail::choose_edge_copier(const Param & params,const G1 & g_in,G2 & g_out)
```

AST · строки 342–348

```
344 Операция — typedef typename detail::choose_edge_copier_helper< Param, G1, G2 >::type Choice;
347 Возвращает Choice::apply(params, g_in, g_out)
```

<a id="sym-1660162"></a>

## boost::detail::choose_default_vertex_copier::bind_::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 355 · function

```
result_type boost::detail::choose_default_vertex_copier::bind_::apply(const P &,const G1 & g1,G2 & g2)
```

Возвращает результат result_type с аргументами g1, g2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает result_type(g1, g2)
```

<a id="sym-1660163"></a>

## boost::detail::choose_vertex_copier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 379 · function

```
detail::choose_vertex_copier_helper<Param,G1,G2>::result_type boost::detail::choose_vertex_copier(const Param & params,const G1 & g_in,G2 & g_out)
```

AST · строки 379–385

```
381 Операция — typedef typename detail::choose_vertex_copier_helper< Param, G1, G2 >::type Choice;
384 Возвращает Choice::apply(params, g_in, g_out)
```

<a id="sym-1660164"></a>

## boost::copy_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 390 · function

```
void boost::copy_graph(const VertexListGraph & g_in,MutableGraph & g_out)
```

AST · строки 390–403

```
392 Если (num_vertices(g_in) == 0)
393   Завершает вызов без значения
394 Операция — typedef typename graph_traits< MutableGraph >::vertex_descriptor vertex_t;
395 Объявляет — std::vector< vertex_t > orig2copy(num_vertices(g_in));
396 Операция — typedef typename detail::choose_graph_copy< VertexListGraph >::type copy_impl;
398 Вызывает copy_impl::apply(g_in, g_out, detail::make_vertex_copier(g_in, g_out), detail::make_edge_copier(g_in, g_out), make_iterator_property_map( orig2copy.begin(), get(vertex_index, g_in), orig2copy[0]), get(vertex_index, g_in))
```

<a id="sym-1660165"></a>

## boost::copy_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 407 · function

```
void boost::copy_graph(const VertexListGraph & g_in,MutableGraph & g_out,const bgl_named_params<P,T,R> & params)
```

AST с фрагментами · строки 407–433

```
410 Объявляет — typename std::vector< T >::size_type n;
411 Записывает в n значение is_default_param(get_param(params, orig_to_copy_t())) ? num_vertices(g_in) : 1
414 Если (n == 0)
415   Завершает вызов без значения
416 Объявляет — std::vector< BOOST_DEDUCED_TYPENAME graph_traits< MutableGraph >::vertex_descriptor > orig2copy(n);
420 Операция — typedef typename detail::choose_graph_copy< VertexListGraph >::type copy_impl;
422 Вызывает copy_impl::apply(g_in, g_out, detail::choose_vertex_copier( get_param(params, vertex_copy_t()), g_in, g_out), detail::choose_edge_copier( get_param(params, edge_copy_t()), g_in, g_out), choose_param(get_param(params, orig_to_copy_t()), make_iterator_property_map(orig2copy.begin(), choose_const_pmap( get_param(params, vertex_index), g_in, vertex_index), orig2copy[0])), choose_const_pmap(get_param(params, vertex_index), g_in, vertex_index))
```

<a id="sym-1660166"></a>

## boost::detail::graph_copy_visitor::graph_copy_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 442 · function

```
boost::detail::graph_copy_visitor::graph_copy_visitor(NewGraph & graph,Copy2OrigIndexMap c,CopyVertex cv,CopyEdge ce)
```

AST · строки 442–446

```
444 Инициализирует — : g_out(graph), orig2copy(c), copy_vertex(cv), copy_edge(ce)
445 Пустое тело функции.
```

<a id="sym-1660167"></a>

## boost::detail::graph_copy_visitor::copy_one_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 449 · function

```
graph_traits<NewGraph>::vertex_descriptor boost::detail::graph_copy_visitor::copy_one_vertex(Vertex u) const
```

AST · строки 449–457

```
452 Объявляет — typename graph_traits< NewGraph >::vertex_descriptor new_u = add_vertex(g_out);
454 Вызывает put(orig2copy, u, new_u)
455 Вызывает copy_vertex(u, new_u)
456 Возвращает new_u
```

<a id="sym-1660168"></a>

## boost::detail::graph_copy_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 460 · function

```
void boost::detail::graph_copy_visitor::tree_edge(Edge e,const Graph & g_in) const
```

AST · строки 460–469

```
463 Объявляет — typename graph_traits< NewGraph >::edge_descriptor new_e;
464 Объявляет — bool inserted;
465 Записывает в boost::tie(new_e, inserted) значение add_edge(get(orig2copy, source(e, g_in)), this->copy_one_vertex(target(e, g_in)), g_out)
468 Вызывает copy_edge(e, new_e)
```

<a id="sym-1660169"></a>

## boost::detail::graph_copy_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 472 · function

```
void boost::detail::graph_copy_visitor::non_tree_edge(Edge e,const Graph & g_in) const
```

AST · строки 472–481

```
475 Объявляет — typename graph_traits< NewGraph >::edge_descriptor new_e;
476 Объявляет — bool inserted;
477 Записывает в boost::tie(new_e, inserted) значение add_edge(get(orig2copy, source(e, g_in)), get(orig2copy, target(e, g_in)), g_out)
480 Вызывает copy_edge(e, new_e)
```

<a id="sym-1660170"></a>

## boost::detail::copy_component_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 493 · function

```
graph_traits<MutableGraph>::vertex_descriptor boost::detail::copy_component_impl(const Graph & g_in,typename graph_traits<Graph>::vertex_descriptor src,MutableGraph & g_out,CopyVertex copy_vertex,CopyEdge copy_edge,Orig2CopyVertexIndexMap orig2copy,const Params & params)
```

AST · строки 493–505

```
498 Объявляет — graph_copy_visitor< MutableGraph, Orig2CopyVertexIndexMap, CopyVertex, CopyEdge > vis(g_out, orig2copy, copy_vertex, copy_edge);
501 Объявляет — typename graph_traits< MutableGraph >::vertex_descriptor src_copy = vis.copy_one_vertex(src);
503 Вызывает breadth_first_search(g_in, src, params.visitor(vis))
504 Возвращает src_copy
```

<a id="sym-1660171"></a>

## boost::copy_component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 514 · function

```
graph_traits<MutableGraph>::vertex_descriptor boost::copy_component(IncidenceGraph & g_in,typename graph_traits<IncidenceGraph>::vertex_descriptor src,MutableGraph & g_out,const bgl_named_params<P,T,R> & params)
```

AST · строки 514–537

```
519 Объявляет — typename std::vector< T >::size_type n;
520 Записывает в n значение is_default_param(get_param(params, orig_to_copy_t())) ? num_vertices(g_in) : 1
523 Объявляет — std::vector< typename graph_traits< IncidenceGraph >::vertex_descriptor > orig2copy(n);
526 Возвращает detail::copy_component_impl(g_in, src, g_out, detail::choose_vertex_copier( get_param(params, vertex_copy_t()), g_in, g_out), detail::choose_edge_copier( get_param(params, edge_copy_t()), g_in, g_out), choose_param(get_param(params, orig_to_copy_t()), make_iterator_property_map(orig2copy.begin(), choose_pmap( get_param(params, vertex_index), g_in, vertex_index), orig2copy[0])), params)
```

<a id="sym-1660172"></a>

## boost::copy_component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/copy.hpp, строка 540 · function

```
graph_traits<MutableGraph>::vertex_descriptor boost::copy_component(IncidenceGraph & g_in,typename graph_traits<IncidenceGraph>::vertex_descriptor src,MutableGraph & g_out)
```

AST · строки 540–554

```
545 Объявляет — std::vector< typename graph_traits< IncidenceGraph >::vertex_descriptor > orig2copy(num_vertices(g_in));
548 Возвращает detail::copy_component_impl(g_in, src, g_out, make_vertex_copier(g_in, g_out), make_edge_copier(g_in, g_out), make_iterator_property_map( orig2copy.begin(), get(vertex_index, g_in), orig2copy[0]), bgl_named_params< char, char >('x') // dummy param object )
```

<a id="sym-1660173"></a>

## boost::CoreNumbersVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 48 · function

```
void boost::CoreNumbersVisitorConcept::constraints()
```

AST · строки 48–54

```
50 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
51 Вызывает vis.examine_vertex(u, g)
52 Вызывает vis.finish_vertex(u, g)
53 Вызывает vis.examine_edge(e, g)
```

<a id="sym-1660174"></a>

## boost::core_numbers_visitor::core_numbers_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 65 · function

```
boost::core_numbers_visitor::core_numbers_visitor()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1660175"></a>

## boost::core_numbers_visitor::core_numbers_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 66 · function

```
boost::core_numbers_visitor::core_numbers_visitor(Visitors vis)
```

AST · строки 66–66

```
66 Инициализирует — : bfs_visitor< Visitors >(vis)
66 Пустое тело функции.
```

<a id="sym-1660176"></a>

## boost::core_numbers_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 70 · function

```
void boost::core_numbers_visitor::initialize_vertex(Vertex,Graph &)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1660177"></a>

## boost::core_numbers_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 74 · function

```
void boost::core_numbers_visitor::discover_vertex(Vertex,Graph &)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1660178"></a>

## boost::core_numbers_visitor::gray_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 78 · function

```
void boost::core_numbers_visitor::gray_target(Vertex,Graph &)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1660179"></a>

## boost::core_numbers_visitor::black_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 80 · function

```
void boost::core_numbers_visitor::black_target(Vertex,Graph &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1660180"></a>

## boost::core_numbers_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 82 · function

```
void boost::core_numbers_visitor::tree_edge(Edge,Graph &)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1660181"></a>

## boost::core_numbers_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 84 · function

```
void boost::core_numbers_visitor::non_tree_edge(Edge,Graph &)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1660182"></a>

## boost::make_core_numbers_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 88 · function

```
core_numbers_visitor<Visitors> boost::make_core_numbers_visitor(Visitors vis)
```

AST · строки 88–91

```
90 Возвращает core_numbers_visitor< Visitors >(vis)
```

<a id="sym-1660183"></a>

## boost::detail::constant_value_property_map::constant_value_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 111 · function

```
boost::detail::constant_value_property_map::constant_value_property_map(ValueType cc)
```

AST · строки 111–111

```
111 Инициализирует — : c(cc)
111 Пустое тело функции.
```

<a id="sym-1660184"></a>

## boost::detail::constant_value_property_map::constant_value_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 112 · function

```
boost::detail::constant_value_property_map::constant_value_property_map(const constant_value_property_map<ValueType> & x)
```

AST · строки 112–116

```
114 Инициализирует — : c(x.c)
115 Пустое тело функции.
```

<a id="sym-1660185"></a>

## boost::detail::constant_value_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 117 · function

```
reference boost::detail::constant_value_property_map::operator [](Vertex) const
```

AST · строки 117–120

```
119 Возвращает c
```

<a id="sym-1660186"></a>

## boost::detail::compute_in_degree_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 129 · function

```
void boost::detail::compute_in_degree_map(Graph & g,CoreMap d,EdgeWeightMap wm)
```

AST · строки 129–144

```
131 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
132 Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end;
133 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
135   Вызывает put(d, *vi, 0)
137 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
139   Цикл — for (boost::tie(ei, ei_end) = out_edges(*vi, g); ei != ei_end; ++ei)
141     Вызывает put(d, target(*ei, g), get(d, target(*ei, g)) + get(wm, *ei))
```

<a id="sym-1660187"></a>

## boost::detail::core_numbers_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 149 · function

```
property_traits<CoreMap>::value_type boost::detail::core_numbers_impl(Graph & g,CoreMap c,EdgeWeightMap wm,MutableQueue & Q,Visitor vis)
```

AST · строки 149–179

```
152 Объявляет — typename property_traits< CoreMap >::value_type v_cn = 0;
153 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex;
154 Цикл с условием — while (!Q.empty())
158   Объявляет — vertex v = Q.top();
159   Вызывает vis.examine_vertex(v, g)
160   Вызывает Q.pop()
161   Записывает в v_cn значение get(c, v)
162   Объявляет — typename graph_traits< Graph >::out_edge_iterator oi, oi_end;
163   Цикл — for (boost::tie(oi, oi_end) = out_edges(v, g); oi != oi_end; ++oi)
165     Вызывает vis.examine_edge(*oi, g)
166     Объявляет — vertex u = target(*oi, g);
168     Если (get(c, u) > v_cn)
171       Вызывает put(c, u, get(c, u) - get(wm, *oi))
172       Если (Q.contains(u))
173         Вызывает Q.update(u)
176   Вызывает vis.finish_vertex(v, g)
178 Возвращает (v_cn)
```

<a id="sym-1660188"></a>

## boost::detail::core_numbers_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 183 · function

```
property_traits<CoreMap>::value_type boost::detail::core_numbers_dispatch(Graph & g,CoreMap c,EdgeWeightMap wm,IndexMap im,CoreNumVisitor vis)
```

AST · строки 183–206

```
186 Операция — typedef typename property_traits< CoreMap >::value_type D;
187 Операция — typedef std::less< D > Cmp;
189 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex;
190 Объявляет — std::vector< std::size_t > index_in_heap_data(num_vertices(g));
191 Операция — typedef iterator_property_map< std::vector< std::size_t >::iterator, IndexMap > index_in_heap_map_type;
194 Объявляет — index_in_heap_map_type index_in_heap_map( index_in_heap_data.begin(), im);
196 Операция — typedef d_ary_heap_indirect< vertex, 4, index_in_heap_map_type, CoreMap, Cmp > MutableQueue;
199 Объявляет — MutableQueue Q(c, index_in_heap_map, Cmp());
200 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
201 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
203   Вызывает Q.push(*vi)
205 Возвращает core_numbers_impl(g, c, wm, Q, vis)
```

<a id="sym-1660189"></a>

## boost::detail::core_numbers_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 213 · function

```
property_traits<CoreMap>::value_type boost::detail::core_numbers_impl(Graph & g,CoreMap c,PositionMap pos,Visitor vis)
```

AST · строки 213–309

```
216 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
217 Операция — typedef typename graph_traits< Graph >::degree_size_type degree_type;
218 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex;
219 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
222 Объявляет — typename property_traits< CoreMap >::value_type v_cn = 0;
225 Объявляет — typename graph_traits< Graph >::degree_size_type max_deg = 0;
226 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
228   Записывает в max_deg значение (std::max< typename graph_traits< Graph >::degree_size_type >)(max_deg, get(c, *vi))
235 Объявляет — std::vector< size_type > bin(max_deg + 2);
236 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
238   Операция — ++bin[get(c, *vi)]
243 Объявляет — size_type cur_pos = 0;
244 Цикл — for (degree_type cur_deg = 0; cur_deg < max_deg + 2; ++cur_deg)
246   Объявляет — degree_type tmp = bin[cur_deg];
247   Записывает в bin[cur_deg] значение cur_pos
248   Обновляет cur_pos операцией += с tmp
253 Объявляет — std::vector< vertex > vert(num_vertices(g));
254 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
256   Объявляет — vertex v = *vi;
257   Объявляет — size_type p = bin[get(c, v)];
258   Вызывает put(pos, v, p)
259   Записывает в vert[p] значение v
260   Операция — ++bin[get(c, v)]
264 Вызывает std::copy(boost::make_reverse_iterator(bin.end() - 2), boost::make_reverse_iterator(bin.begin()), boost::make_reverse_iterator(bin.end() - 1))
268 Цикл — for (size_type i = 0; i < num_vertices(g); ++i)
270   Объявляет — vertex v = vert[i];
271   Вызывает vis.examine_vertex(v, g)
272   Записывает в v_cn значение get(c, v)
273   Объявляет — typename graph_traits< Graph >::out_edge_iterator oi, oi_end;
274   Цикл — for (boost::tie(oi, oi_end) = out_edges(v, g); oi != oi_end; ++oi)
276     Вызывает vis.examine_edge(*oi, g)
277     Объявляет — vertex u = target(*oi, g);
279     Если (get(c, u) > v_cn)
281       Объявляет — degree_type deg_u = get(c, u);
282       Объявляет — degree_type pos_u = get(pos, u);
285       Объявляет — degree_type pos_w = bin[deg_u];
286       Объявляет — vertex w = vert[pos_w];
287       Если (u != v)
290         Вызывает put(pos, u, pos_w)
291         Вызывает put(pos, w, pos_u)
292         Записывает в vert[pos_w] значение u
293         Записывает в vert[pos_u] значение w
300       Операция — ++bin[deg_u]
303       Вызывает put(c, u, get(c, u) - 1)
306   Вызывает vis.finish_vertex(v, g)
308 Возвращает v_cn
```

<a id="sym-1660190"></a>

## boost::core_numbers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 315 · function

```
property_traits<CoreMap>::value_type boost::core_numbers(Graph & g,CoreMap c,CoreNumVisitor vis)
```

AST · строки 315–327

```
318 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
319 Вызывает detail::compute_in_degree_map(g, c, detail::constant_value_property_map< typename property_traits< CoreMap >::value_type >(1))
322 Возвращает detail::core_numbers_impl(g, c, make_iterator_property_map( std::vector< size_type >(num_vertices(g)).begin(), get(vertex_index, g)), vis)
```

<a id="sym-1660191"></a>

## boost::core_numbers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 331 · function

```
property_traits<CoreMap>::value_type boost::core_numbers(Graph & g,CoreMap c)
```

AST · строки 331–335

```
334 Возвращает core_numbers(g, c, make_core_numbers_visitor(null_visitor()))
```

<a id="sym-1660192"></a>

## boost::core_numbers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 340 · function

```
property_traits<CoreMap>::value_type boost::core_numbers(Graph & g,CoreMap c,EdgeWeightMap wm,VertexIndexMap vim,CoreNumVisitor vis)
```

AST · строки 340–345

```
343 Вызывает detail::compute_in_degree_map(g, c, wm)
344 Возвращает detail::core_numbers_dispatch(g, c, wm, vim, vis)
```

<a id="sym-1660193"></a>

## boost::weighted_core_numbers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 359 · function

```
property_traits<CoreMap>::value_type boost::weighted_core_numbers(Graph & g,CoreMap c)
```

AST · строки 359–364

```
362 Возвращает weighted_core_numbers( g, c, make_core_numbers_visitor(null_visitor()))
```

<a id="sym-1660194"></a>

## boost::weighted_core_numbers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/core_numbers.hpp, строка 367 · function

```
property_traits<CoreMap>::value_type boost::weighted_core_numbers(Graph & g,CoreMap c,CoreNumVisitor vis)
```

AST · строки 367–371

```
370 Возвращает core_numbers(g, c, get(edge_weight, g), get(vertex_index, g), vis)
```

<a id="sym-1660195"></a>

## boost::create_condensation_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/create_condensation_graph.hpp, строка 21 · function

```
void boost::create_condensation_graph(const Graph & g,const ComponentLists & components,ComponentNumberMap component_number,CondensationGraph & cg,EdgeMultiplicityMap edge_mult_map)
```

AST · строки 21–73

```
25 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex;
26 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
27 Операция — typedef typename graph_traits< CondensationGraph >::vertex_descriptor cg_vertex;
29 Объявляет — std::vector< cg_vertex > to_cg_vertex(components.size());
30 Цикл — for (size_type s = 0; s < components.size(); ++s)
31   Записывает в to_cg_vertex[s] значение add_vertex(cg)
33 Цикл — for (size_type si = 0; si < components.size(); ++si)
35   Объявляет — cg_vertex s = to_cg_vertex[si];
36   Объявляет — std::vector< cg_vertex > adj;
37   Цикл — for (size_type i = 0; i < components[si].size(); ++i)
39     Объявляет — vertex u = components[s][i];
40     Объявляет — typename graph_traits< Graph >::adjacency_iterator v, v_end;
41     Цикл — for (boost::tie(v, v_end) = adjacent_vertices(u, g); v != v_end; ++v)
44       Объявляет — cg_vertex t = to_cg_vertex[component_number[*v]];
45       Если (s != t)
46         Вызывает adj.push_back(t)
49   Вызывает std::sort(adj.begin(), adj.end())
50   Если (!adj.empty())
52     Объявляет — size_type i = 0;
53     Объявляет — cg_vertex t = adj[i];
54     Объявляет — typename graph_traits< CondensationGraph >::edge_descriptor e;
55     Объявляет — bool inserted;
56     Записывает в boost::tie(e, inserted) значение add_edge(s, t, cg)
57     Вызывает put(edge_mult_map, e, 1)
58     Операция — ++i
59     Цикл с условием — while (i < adj.size())
61       Если (adj[i] == t)
62         Вызывает put(edge_mult_map, e, get(edge_mult_map, e) + 1)
63       Иначе
65         Записывает в t значение adj[i]
66         Записывает в boost::tie(e, inserted) значение add_edge(s, t, cg)
67         Вызывает put(edge_mult_map, e, 1)
69       Операция — ++i
```

<a id="sym-1660196"></a>

## boost::create_condensation_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/create_condensation_graph.hpp, строка 77 · function

```
void boost::create_condensation_graph(const Graph & g,const ComponentLists & components,ComponentNumberMap component_number,CondensationGraph & cg)
```

AST · строки 77–82

```
80 Вызывает create_condensation_graph( g, components, component_number, cg, dummy_property_map())
```

<a id="sym-1660197"></a>

## boost::detail::bfs_rcm_visitor::bfs_rcm_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 33 · function

```
boost::detail::bfs_rcm_visitor::bfs_rcm_visitor(OutputIterator * iter,Buffer * b,DegreeMap deg)
```

AST · строки 33–36

```
34 Инициализирует — : permutation(iter), Qptr(b), degree(deg)
35 Пустое тело функции.
```

<a id="sym-1660198"></a>

## boost::detail::bfs_rcm_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 38 · function

```
void boost::detail::bfs_rcm_visitor::examine_vertex(Vertex u,Graph &)
```

AST · строки 38–42

```
40 Записывает в *(*permutation)++ значение u
41 Записывает в index_begin значение Qptr->size()
```

<a id="sym-1660199"></a>

## boost::detail::bfs_rcm_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 44 · function

```
void boost::detail::bfs_rcm_visitor::finish_vertex(Vertex,Graph &)
```

AST · строки 44–54

```
46 Объявляет — using std::sort;
48 Операция — typedef typename property_traits< DegreeMap >::value_type ds_type;
50 Операция — typedef indirect_cmp< DegreeMap, std::less< ds_type > > Compare;
51 Объявляет — Compare comp(degree);
53 Вызывает sort(Qptr->begin() + index_begin, Qptr->end(), comp)
```

<a id="sym-1660200"></a>

## boost::cuthill_mckee_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 71 · function

```
OutputIterator boost::cuthill_mckee_ordering(const Graph & g,std::deque<typename graph_traits<Graph>::vertex_descriptor> vertex_queue,OutputIterator permutation,ColorMap color,DegreeMap degree)
```

AST · строки 71–108

```
78 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
79 Операция — typedef typename boost::sparse::sparse_ordering_queue< Vertex > queue;
80 Операция — typedef typename detail::bfs_rcm_visitor< OutputIterator, queue, DegreeMap > Visitor;
82 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
83 Операция — typedef color_traits< ColorValue > Color;
85 Объявляет — queue Q;
88 Объявляет — Visitor vis(&permutation, &Q, degree);
90 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
94 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
96   Вызывает put(color, *ui, Color::white())
99 Цикл с условием — while (!vertex_queue.empty())
101   Объявляет — Vertex s = vertex_queue.front();
102   Вызывает vertex_queue.pop_front()
105   Вызывает breadth_first_visit(g, s, Q, vis, color)
107 Возвращает permutation
```

<a id="sym-1660201"></a>

## boost::cuthill_mckee_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 112 · function

```
OutputIterator boost::cuthill_mckee_ordering(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,OutputIterator permutation,ColorMap color,DegreeMap degree)
```

AST · строки 112–122

```
117 Объявляет — std::deque< typename graph_traits< Graph >::vertex_descriptor > vertex_queue;
119 Вызывает vertex_queue.push_front(s)
121 Возвращает cuthill_mckee_ordering(g, vertex_queue, permutation, color, degree)
```

<a id="sym-1660202"></a>

## boost::cuthill_mckee_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 126 · function

```
OutputIterator boost::cuthill_mckee_ordering(const Graph & G,OutputIterator permutation,ColorMap color,DegreeMap degree)
```

AST с фрагментами · строки 126–158

```
129 Если (boost::graph::has_no_vertices(G))
130   Возвращает permutation
132 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor Vertex;
133 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
134 Операция — typedef color_traits< ColorValue > Color;
136 Объявляет — std::deque< Vertex > vertex_queue;
139 Вызывает BGL_FORALL_VERTICES_T(v, G, Graph)
139 Вызывает put(color, v, Color::white())
142 Вложенное определение — BGL_FORALL_VERTICES_T(v, G, Graph)
153 Цикл — for (typename std::deque< Vertex >::iterator i = vertex_queue.begin(); i != vertex_queue.end(); ++i)
155   Записывает в *i значение find_starting_node(G, *i, color, degree)
157 Возвращает cuthill_mckee_ordering(G, vertex_queue, permutation, color, degree)
```

<a id="sym-1660203"></a>

## boost::cuthill_mckee_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 161 · function

```
OutputIterator boost::cuthill_mckee_ordering(const Graph & G,OutputIterator permutation,VertexIndexMap index_map)
```

AST · строки 161–171

```
164 Если (boost::graph::has_no_vertices(G))
165   Возвращает permutation
167 Объявляет — std::vector< default_color_type > colors(num_vertices(G));
168 Возвращает cuthill_mckee_ordering(G, permutation, make_iterator_property_map(&colors[0], index_map, colors[0]), make_out_degree_map(G))
```

<a id="sym-1660204"></a>

## boost::cuthill_mckee_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cuthill_mckee_ordering.hpp, строка 174 · function

```
OutputIterator boost::cuthill_mckee_ordering(const Graph & G,OutputIterator permutation)
```

AST · строки 174–178

```
177 Возвращает cuthill_mckee_ordering(G, permutation, get(vertex_index, G))
```

<a id="sym-1660205"></a>

## boost::detail::RecordEdgeMapAndCycleVertex::RecordEdgeMapAndCycleVertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 44 · function

```
boost::detail::RecordEdgeMapAndCycleVertex::RecordEdgeMapAndCycleVertex(PredEdgeMap pred,Vertex & v)
```

AST · строки 44–47

```
45 Инициализирует — : bellman_visitor< PredRec >(PredRec(pred)), m_v(v), m_pred(pred)
46 Пустое тело функции.
```

<a id="sym-1660206"></a>

## boost::detail::RecordEdgeMapAndCycleVertex::edge_not_minimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 50 · function

```
void boost::detail::RecordEdgeMapAndCycleVertex::edge_not_minimized(Edge e,const Graph & g) const
```

AST · строки 50–64

```
52 Объявляет — typename graph_traits< Graph >::vertices_size_type n = num_vertices(g) + 1;
58 Цикл с условием — while (n > 0)
60   Записывает в e значение get(m_pred, source(e, g))
61   Операция — --n
63 Записывает в m_v значение source(e, g)
```

<a id="sym-1660207"></a>

## boost::cycle_canceling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 75 · function

```
void boost::cycle_canceling(const Graph & g,Weight weight,Reversed rev,ResidualCapacity residual_capacity,Pred pred,Distance distance)
```

AST · строки 75–111

```
78 Операция — typedef filtered_graph< const Graph, is_residual_edge< ResidualCapacity > > ResGraph;
80 Объявляет — ResGraph gres = detail::residual_graph(g, residual_capacity);
82 Операция — typedef graph_traits< ResGraph > ResGTraits;
83 Операция — typedef graph_traits< Graph > GTraits;
84 Операция — typedef typename ResGTraits::edge_descriptor edge_descriptor;
85 Операция — typedef typename ResGTraits::vertex_descriptor vertex_descriptor;
87 Объявляет — typename GTraits::vertices_size_type N = num_vertices(g);
89 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
95 Объявляет — vertex_descriptor cycleStart;
96 Цикл с условием — while (!bellman_ford_shortest_paths(gres, N, weight_map(weight).distance_map(distance).visitor( detail::RecordEdgeMapAndCycleVertex< Pred, vertex_descriptor >( pred, cycleStart))))
102   Вызывает detail::augment( g, cycleStart, cycleStart, pred, residual_capacity, rev)
105   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
```

<a id="sym-1660208"></a>

## boost::detail::cycle_canceling_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 119 · function

```
void boost::detail::cycle_canceling_dispatch2(const Graph & g,Weight weight,Reversed rev,ResidualCapacity residual_capacity,Pred pred,Distance dist,const bgl_named_params<P,T,R> & params)
```

Передаёт управление cycle_canceling с аргументами g, weight, rev, residual_capacity, pred, dist. Сам вызов записан как отдельная инструкция.

AST · строки 119–124

```
123 Вызывает cycle_canceling(g, weight, rev, residual_capacity, pred, dist)
```

<a id="sym-1660209"></a>

## boost::detail::cycle_canceling_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 129 · function

```
void boost::detail::cycle_canceling_dispatch2(Graph & g,Weight weight,Reversed rev,ResidualCapacity residual_capacity,Pred pred,param_not_found,const bgl_named_params<P,T,R> & params)
```

AST · строки 129–141

```
133 Операция — typedef typename property_traits< Weight >::value_type D;
135 Объявляет — std::vector< D > d_map(num_vertices(g));
137 Вызывает cycle_canceling(g, weight, rev, residual_capacity, pred, make_iterator_property_map(d_map.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index)))
```

<a id="sym-1660210"></a>

## boost::detail::cycle_canceling_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 145 · function

```
void boost::detail::cycle_canceling_dispatch1(Graph & g,Weight weight,Reversed rev,ResidualCapacity residual_capacity,Pred pred,const bgl_named_params<P,T,R> & params)
```

AST · строки 145–151

```
149 Вызывает cycle_canceling_dispatch2(g, weight, rev, residual_capacity, pred, get_param(params, vertex_distance), params)
```

<a id="sym-1660211"></a>

## boost::detail::cycle_canceling_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 156 · function

```
void boost::detail::cycle_canceling_dispatch1(Graph & g,Weight weight,Reversed rev,ResidualCapacity residual_capacity,param_not_found,const bgl_named_params<P,T,R> & params)
```

AST · строки 156–168

```
160 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
161 Объявляет — std::vector< edge_descriptor > p_map(num_vertices(g));
163 Вызывает cycle_canceling_dispatch2(g, weight, rev, residual_capacity, make_iterator_property_map(p_map.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index)), get_param(params, vertex_distance), params)
```

<a id="sym-1660212"></a>

## boost::cycle_canceling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 173 · function

```
void boost::cycle_canceling(Graph & g,const bgl_named_params<P,T,R> & params)
```

AST · строки 173–181

```
175 Вызывает detail::cycle_canceling_dispatch1(g, choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_const_pmap(get_param(params, edge_reverse), g, edge_reverse), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), get_param(params, vertex_predecessor), params)
```

<a id="sym-1660213"></a>

## boost::cycle_canceling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/cycle_canceling.hpp, строка 183 · function

```
void boost::cycle_canceling(Graph & g)
```

AST · строки 183–187

```
185 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
186 Вызывает cycle_canceling(g, params)
```

<a id="sym-1660214"></a>

## boost::dag_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dag_shortest_paths.hpp, строка 25 · function

```
void boost::dag_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,DistanceMap distance,WeightMap weight,ColorMap color,PredecessorMap pred,DijkstraVisitor vis,Compare compare,Combine combine,DistInf inf,DistZero zero)
```

AST · строки 25–71

```
31 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor Vertex;
32 Объявляет — std::vector< Vertex > rev_topo_order;
33 Вызывает rev_topo_order.reserve(num_vertices(g))
40 Объявляет — topo_sort_visitor< std::back_insert_iterator< std::vector< Vertex > > > topo_visitor(std::back_inserter(rev_topo_order));
42 Вызывает depth_first_visit(g, s, topo_visitor, color)
44 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end;
45 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
47   Вызывает put(distance, *ui, inf)
48   Вызывает put(pred, *ui, *ui)
51 Вызывает put(distance, s, zero)
52 Вызывает vis.discover_vertex(s, g)
53 Объявляет — typename std::vector< Vertex >::reverse_iterator i;
54 Цикл — for (i = rev_topo_order.rbegin(); i != rev_topo_order.rend(); ++i)
56   Объявляет — Vertex u = *i;
57   Вызывает vis.examine_vertex(u, g)
58   Объявляет — typename graph_traits< VertexListGraph >::out_edge_iterator e, e_end;
59   Цикл — for (boost::tie(e, e_end) = out_edges(u, g); e != e_end; ++e)
61     Вызывает vis.discover_vertex(target(*e, g), g)
62     Объявляет — bool decreased = relax(*e, g, weight, pred, distance, combine, compare);
64     Если (decreased)
65       Вызывает vis.edge_relaxed(*e, g)
66     Иначе
67       Вызывает vis.edge_not_relaxed(*e, g)
69   Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1660215"></a>

## boost::detail::dag_sp_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dag_shortest_paths.hpp, строка 81 · function

```
void boost::detail::dag_sp_dispatch2(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,DistanceMap distance,WeightMap weight,ColorMap color,IndexMap,DijkstraVisitor vis,const Params & params)
```

AST · строки 81–97

```
86 Операция — typedef typename property_traits< DistanceMap >::value_type D;
87 Объявляет — dummy_property_map p_map;
88 Объявляет — D inf = choose_param(get_param(params, distance_inf_t()), (std::numeric_limits< D >::max)());
90 Вызывает dag_shortest_paths(g, s, distance, weight, color, choose_param(get_param(params, vertex_predecessor), p_map), vis, choose_param( get_param(params, distance_compare_t()), std::less< D >()), choose_param( get_param(params, distance_combine_t()), closed_plus< D >(inf)), inf, choose_param(get_param(params, distance_zero_t()), D()))
```

<a id="sym-1660216"></a>

## boost::detail::dag_sp_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dag_shortest_paths.hpp, строка 102 · function

```
void boost::detail::dag_sp_dispatch1(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,DistanceMap distance,WeightMap weight,ColorMap color,IndexMap id,DijkstraVisitor vis,const Params & params)
```

AST · строки 102–123

```
107 Операция — typedef typename property_traits< WeightMap >::value_type T;
108 Объявляет — typename std::vector< T >::size_type n;
109 Записывает в n значение is_default_param(distance) ? num_vertices(g) : 1
110 Объявляет — std::vector< T > distance_map(n);
111 Записывает в n значение is_default_param(color) ? num_vertices(g) : 1
112 Объявляет — std::vector< default_color_type > color_map(n);
114 Вызывает dag_sp_dispatch2(g, s, choose_param(distance, make_iterator_property_map( distance_map.begin(), id, distance_map[0])), weight, choose_param(color, make_iterator_property_map( color_map.begin(), id, color_map[0])), id, vis, params)
```

<a id="sym-1660217"></a>

## boost::dag_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dag_shortest_paths.hpp, строка 128 · function

```
void boost::dag_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 128–141

```
133 Объявляет — null_visitor null_vis;
134 Вызывает detail::dag_sp_dispatch1(g, s, get_param(params, vertex_distance), choose_const_pmap(get_param(params, edge_weight), g, edge_weight), get_param(params, vertex_color), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), choose_param( get_param(params, graph_visitor), make_dijkstra_visitor(null_vis)), params)
```

<a id="sym-1660218"></a>

## boost::influence_measure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 29 · function

```
degree_type boost::influence_measure::operator ()(vertex_type v,const Graph & g)
```

AST · строки 29–33

```
31 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
32 Возвращает out_degree(v, g)
```

<a id="sym-1660219"></a>

## boost::measure_influence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 37 · function

```
influence_measure<Graph> boost::measure_influence(const Graph &)
```

AST · строки 37–40

```
39 Возвращает influence_measure< Graph >()
```

<a id="sym-1660220"></a>

## boost::prestige_measure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 49 · function

```
degree_type boost::prestige_measure::operator ()(vertex_type v,const Graph & g)
```

AST · строки 49–53

```
51 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph >))
52 Возвращает in_degree(v, g)
```

<a id="sym-1660221"></a>

## boost::measure_prestige

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 57 · function

```
prestige_measure<Graph> boost::measure_prestige(const Graph &)
```

AST · строки 57–60

```
59 Возвращает prestige_measure< Graph >()
```

<a id="sym-1660222"></a>

## boost::degree_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 63 · function

```
Measure::degree_type boost::degree_centrality(const Graph & g,Vertex v,Measure measure)
```

AST · строки 63–68

```
66 Вызывает BOOST_CONCEPT_ASSERT((DegreeMeasureConcept< Measure, Graph >))
67 Возвращает measure(v, g)
```

<a id="sym-1660223"></a>

## boost::degree_centrality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 71 · function

```
graph_traits<Graph>::degree_size_type boost::degree_centrality(const Graph & g,Vertex v)
```

AST · строки 71–75

```
74 Возвращает degree_centrality(g, v, measure_influence(g))
```

<a id="sym-1660224"></a>

## boost::influence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 80 · function

```
graph_traits<Graph>::degree_size_type boost::influence(const Graph & g,Vertex v)
```

AST · строки 80–84

```
83 Возвращает degree_centrality(g, v, measure_influence(g))
```

<a id="sym-1660225"></a>

## boost::prestige

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 87 · function

```
graph_traits<Graph>::degree_size_type boost::prestige(const Graph & g,Vertex v)
```

AST · строки 87–91

```
90 Возвращает degree_centrality(g, v, measure_prestige(g))
```

<a id="sym-1660226"></a>

## boost::all_degree_centralities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 94 · function

```
void boost::all_degree_centralities(const Graph & g,CentralityMap cent,Measure measure)
```

AST · строки 94–109

```
97 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
98 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
99 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
100 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept< CentralityMap, Vertex >))
101 Операция — typedef typename property_traits< CentralityMap >::value_type Centrality;
103 Объявляет — VertexIterator i, end;
104 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
106   Объявляет — Centrality c = degree_centrality(g, *i, measure);
107   Вызывает put(cent, *i, c)
```

<a id="sym-1660227"></a>

## boost::all_degree_centralities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 112 · function

```
void boost::all_degree_centralities(const Graph & g,CentralityMap cent)
```

AST · строки 112–115

```
114 Вызывает all_degree_centralities(g, cent, measure_influence(g))
```

<a id="sym-1660228"></a>

## boost::all_influence_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 122 · function

```
void boost::all_influence_values(const Graph & g,CentralityMap cent)
```

AST · строки 122–125

```
124 Вызывает all_degree_centralities(g, cent, measure_influence(g))
```

<a id="sym-1660229"></a>

## boost::all_prestige_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/degree_centrality.hpp, строка 128 · function

```
void boost::all_prestige_values(const Graph & g,CentralityMap cent)
```

AST · строки 128–131

```
130 Вызывает all_degree_centralities(g, cent, measure_prestige(g))
```

<a id="sym-1660230"></a>

## boost::DFSVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 39 · function

```
void boost::DFSVisitorConcept::constraints()
```

AST · строки 39–51

```
41 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
42 Вызывает vis.initialize_vertex(u, g)
43 Вызывает vis.start_vertex(u, g)
44 Вызывает vis.discover_vertex(u, g)
45 Вызывает vis.examine_edge(e, g)
46 Вызывает vis.tree_edge(e, g)
47 Вызывает vis.back_edge(e, g)
48 Вызывает vis.forward_or_cross_edge(e, g)
50 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1660231"></a>

## boost::detail::nontruth2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 66 · function

```
bool boost::detail::nontruth2::operator ()(const T &,const T2 &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-1660232"></a>

## boost::detail::do_call_finish_edge::call_finish_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 77 · function

```
void boost::detail::do_call_finish_edge::call_finish_edge(Vis & vis,E e,const G & g)
```

Передаёт управление vis.finish_edge с аргументами e, g. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает vis.finish_edge(e, g)
```

<a id="sym-1660233"></a>

## boost::detail::do_call_finish_edge::call_finish_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 86 · function

```
void boost::detail::do_call_finish_edge::call_finish_edge(Vis &,E,const G &)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1660234"></a>

## boost::detail::call_finish_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 92 · function

```
void boost::detail::call_finish_edge(Vis & vis,E e,const G & g)
```

AST · строки 92–105

```
94 Ветка препроцессора — #if ((defined(__GNUC__) && (__GNUC__ > 4) \
98   Вызывает do_call_finish_edge< has_member_function_finish_edge< Vis, void, boost::mpl::vector< E, const G& > >::value >::call_finish_edge(vis, e, g)
101   Ветка препроцессора — #else
102     Вызывает do_call_finish_edge< has_member_function_finish_edge< Vis, void >::value >::call_finish_edge(vis, e, g)
```

<a id="sym-1660235"></a>

## boost::detail::depth_first_visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 125 · function

```
void boost::detail::depth_first_visit_impl(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor & vis,ColorMap color,TerminatorFunc func=TerminatorFunc ())
```

AST · строки 125–216

```
129 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< IncidenceGraph >))
130 Вызывает BOOST_CONCEPT_ASSERT((DFSVisitorConcept< DFSVisitor, IncidenceGraph >))
131 Операция — typedef typename graph_traits< IncidenceGraph >::vertex_descriptor Vertex;
133 Операция — typedef typename graph_traits< IncidenceGraph >::edge_descriptor Edge;
134 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ColorMap, Vertex >))
135 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
136 Вызывает BOOST_CONCEPT_ASSERT((ColorValueConcept< ColorValue >))
137 Операция — typedef color_traits< ColorValue > Color;
138 Операция — typedef typename graph_traits< IncidenceGraph >::out_edge_iterator Iter;
139 Операция — typedef std::pair< Vertex, std::pair< boost::optional< Edge >, std::pair< Iter, Iter > > > VertexInfo;
143 Объявляет — boost::optional< Edge > src_e;
144 Объявляет — Iter ei, ei_end;
145 Объявляет — std::vector< VertexInfo > stack;
150 Вызывает put(color, u, Color::gray())
151 Вызывает vis.discover_vertex(u, g)
152 Записывает в boost::tie(ei, ei_end) значение out_edges(u, g)
153 Если (func(u, g))
156   Вызывает stack.push_back(std::make_pair(u, std::make_pair(boost::optional< Edge >(), std::make_pair(ei_end, ei_end))))
160 Иначе
162   Вызывает stack.push_back(std::make_pair(u, std::make_pair( boost::optional< Edge >(), std::make_pair(ei, ei_end))))
166 Цикл с условием — while (!stack.empty())
168   Объявляет — VertexInfo& back = stack.back();
169   Записывает в u значение back.first
170   Записывает в src_e значение back.second.first
171   Записывает в boost::tie(ei, ei_end) значение back.second.second
172   Вызывает stack.pop_back()
175   Если (src_e)
177     Вызывает call_finish_edge(vis, src_e.get(), g)
179   Цикл с условием — while (ei != ei_end)
181     Объявляет — Vertex v = target(*ei, g);
182     Вызывает vis.examine_edge(*ei, g)
183     Объявляет — ColorValue v_color = get(color, v);
184     Если (v_color == Color::white())
186       Вызывает vis.tree_edge(*ei, g)
187       Записывает в src_e значение *ei
188       Вызывает stack.push_back(std::make_pair(u, std::make_pair(src_e, std::make_pair(++ei, ei_end))))
190       Записывает в u значение v
191       Вызывает put(color, u, Color::gray())
192       Вызывает vis.discover_vertex(u, g)
193       Записывает в boost::tie(ei, ei_end) значение out_edges(u, g)
194       Если (func(u, g))
196         Записывает в ei значение ei_end
199     Иначе
201       Если (v_color == Color::gray())
203         Вызывает vis.back_edge(*ei, g)
205       Иначе
207         Вызывает vis.forward_or_cross_edge(*ei, g)
209       Вызывает call_finish_edge(vis, *ei, g)
210       Операция — ++ei
213   Вызывает put(color, u, Color::black())
214   Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1660236"></a>

## boost::detail::depth_first_visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 222 · function

```
void boost::detail::depth_first_visit_impl(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor & vis,ColorMap color,TerminatorFunc func)
```

AST · строки 222–259

```
227 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< IncidenceGraph >))
228 Вызывает BOOST_CONCEPT_ASSERT((DFSVisitorConcept< DFSVisitor, IncidenceGraph >))
229 Операция — typedef typename graph_traits< IncidenceGraph >::vertex_descriptor Vertex;
231 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< ColorMap, Vertex >))
232 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
233 Вызывает BOOST_CONCEPT_ASSERT((ColorValueConcept< ColorValue >))
234 Операция — typedef color_traits< ColorValue > Color;
235 Объявляет — typename graph_traits< IncidenceGraph >::out_edge_iterator ei, ei_end;
237 Вызывает put(color, u, Color::gray())
238 Вызывает vis.discover_vertex(u, g)
240 Если (!func(u, g))
241   Цикл — for (boost::tie(ei, ei_end) = out_edges(u, g); ei != ei_end; ++ei)
243     Объявляет — Vertex v = target(*ei, g);
244     Вызывает vis.examine_edge(*ei, g)
245     Объявляет — ColorValue v_color = get(color, v);
246     Если (v_color == Color::white())
248       Вызывает vis.tree_edge(*ei, g)
249       Вызывает depth_first_visit_impl(g, v, vis, color, func)
251     Иначе
251       Если (v_color == Color::gray())
252         Вызывает vis.back_edge(*ei, g)
253       Иначе
254         Вызывает vis.forward_or_cross_edge(*ei, g)
255     Вызывает call_finish_edge(vis, *ei, g)
257 Вызывает put(color, u, Color::black())
258 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1660237"></a>

## boost::depth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 266 · function

```
void boost::depth_first_search(const VertexListGraph & g,DFSVisitor vis,ColorMap color,typename graph_traits<VertexListGraph>::vertex_descriptor start_vertex)
```

AST · строки 266–301

```
270 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor Vertex;
271 Вызывает BOOST_CONCEPT_ASSERT((DFSVisitorConcept< DFSVisitor, VertexListGraph >))
272 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
273 Операция — typedef color_traits< ColorValue > Color;
275 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end;
276 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
278   Объявляет — Vertex u = implicit_cast< Vertex >(*ui);
279   Вызывает put(color, u, Color::white())
280   Вызывает vis.initialize_vertex(u, g)
283 Если (start_vertex != detail::get_default_starting_vertex(g))
285   Вызывает vis.start_vertex(start_vertex, g)
286   Вызывает detail::depth_first_visit_impl( g, start_vertex, vis, color, detail::nontruth2())
290 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
292   Объявляет — Vertex u = implicit_cast< Vertex >(*ui);
293   Объявляет — ColorValue u_color = get(color, u);
294   Если (u_color == Color::white())
296     Вызывает vis.start_vertex(u, g)
297     Вызывает detail::depth_first_visit_impl( g, u, vis, color, detail::nontruth2())
```

<a id="sym-1660238"></a>

## boost::depth_first_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 304 · function

```
void boost::depth_first_search(const VertexListGraph & g,DFSVisitor vis,ColorMap color)
```

AST · строки 304–313

```
307 Операция — typedef typename boost::graph_traits< VertexListGraph >::vertex_iterator vi;
308 Объявляет — std::pair< vi, vi > verts = vertices(g);
309 Если (verts.first == verts.second)
310   Завершает вызов без значения
312 Вызывает depth_first_search(g, vis, color, detail::get_default_starting_vertex(g))
```

<a id="sym-1660239"></a>

## boost::dfs_visitor::dfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 318 · function

```
boost::dfs_visitor::dfs_visitor()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1660240"></a>

## boost::dfs_visitor::dfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 319 · function

```
boost::dfs_visitor::dfs_visitor(Visitors vis)
```

AST · строки 319–319

```
319 Инициализирует — : m_vis(vis)
319 Пустое тело функции.
```

<a id="sym-1660241"></a>

## boost::dfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 322 · function

```
void boost::dfs_visitor::initialize_vertex(Vertex u,const Graph & g)
```

AST · строки 322–325

```
324 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_initialize_vertex())
```

<a id="sym-1660242"></a>

## boost::dfs_visitor::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 327 · function

```
void boost::dfs_visitor::start_vertex(Vertex u,const Graph & g)
```

AST · строки 327–330

```
329 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_start_vertex())
```

<a id="sym-1660243"></a>

## boost::dfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 332 · function

```
void boost::dfs_visitor::discover_vertex(Vertex u,const Graph & g)
```

AST · строки 332–335

```
334 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_discover_vertex())
```

<a id="sym-1660244"></a>

## boost::dfs_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 337 · function

```
void boost::dfs_visitor::examine_edge(Edge u,const Graph & g)
```

AST · строки 337–340

```
339 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_examine_edge())
```

<a id="sym-1660245"></a>

## boost::dfs_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 341 · function

```
void boost::dfs_visitor::tree_edge(Edge u,const Graph & g)
```

AST · строки 341–344

```
343 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_tree_edge())
```

<a id="sym-1660246"></a>

## boost::dfs_visitor::back_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 345 · function

```
void boost::dfs_visitor::back_edge(Edge u,const Graph & g)
```

AST · строки 345–348

```
347 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_back_edge())
```

<a id="sym-1660247"></a>

## boost::dfs_visitor::forward_or_cross_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 350 · function

```
void boost::dfs_visitor::forward_or_cross_edge(Edge u,const Graph & g)
```

AST · строки 350–353

```
352 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_forward_or_cross_edge())
```

<a id="sym-1660248"></a>

## boost::dfs_visitor::finish_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 355 · function

```
void boost::dfs_visitor::finish_edge(Edge u,const Graph & g)
```

AST · строки 355–358

```
357 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_finish_edge())
```

<a id="sym-1660249"></a>

## boost::dfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 360 · function

```
void boost::dfs_visitor::finish_vertex(Vertex u,const Graph & g)
```

AST · строки 360–363

```
362 Вызывает invoke_visitors(m_vis, u, g, ::boost::on_finish_vertex())
```

<a id="sym-1660250"></a>

## boost::make_dfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 379 · function

```
dfs_visitor<Visitors> boost::make_dfs_visitor(Visitors vis)
```

AST · строки 379–382

```
381 Возвращает dfs_visitor< Visitors >(vis)
```

<a id="sym-1660251"></a>

## boost::graph::detail::depth_first_search_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 394 · function

```
void boost::graph::detail::depth_first_search_impl::operator ()(const Graph & g,const ArgPack & arg_pack) const
```

AST · строки 394–403

```
396 Объявляет — using namespace boost::graph::keywords;
397 Вызывает boost::depth_first_search(g, arg_pack[_visitor | make_dfs_visitor(null_visitor())], boost::detail::make_color_map_from_arg_pack(g, arg_pack), arg_pack[_root_vertex || boost::detail::get_default_starting_vertex_t< Graph >(g)])
```

<a id="sym-1660252"></a>

## boost::depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 412 · function

```
BOOST_GRAPH_MAKE_OLD_STYLE_PARAMETER_FUNCTION (depth_first_search,1)void boost::depth_first_visit(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor vis,ColorMap color)
```

AST · строки 412–418

```
416 Вызывает vis.start_vertex(u, g)
417 Вызывает detail::depth_first_visit_impl(g, u, vis, color, detail::nontruth2())
```

<a id="sym-1660253"></a>

## boost::depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/depth_first_search.hpp, строка 422 · function

```
void boost::depth_first_visit(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor vis,ColorMap color,TerminatorFunc func=TerminatorFunc ())
```

AST · строки 422–428

```
426 Вызывает vis.start_vertex(u, g)
427 Вызывает detail::depth_first_visit_impl(g, u, vis, color, func)
```

<a id="sym-1660254"></a>

## boost::detail::adj_list_edge_iterator::adj_list_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 48 · function

```
boost::detail::adj_list_edge_iterator::adj_list_edge_iterator()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1660255"></a>

## boost::detail::adj_list_edge_iterator::adj_list_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 50 · function

```
boost::detail::adj_list_edge_iterator::adj_list_edge_iterator(const self & x)
```

AST · строки 50–57

```
51 Инициализирует — : vBegin(x.vBegin) , vCurr(x.vCurr) , vEnd(x.vEnd) , edges(x.edges) , m_g(x.m_g)
56 Пустое тело функции.
```

<a id="sym-1660256"></a>

## boost::detail::adj_list_edge_iterator::adj_list_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 60 · function

```
boost::detail::adj_list_edge_iterator::adj_list_edge_iterator(VertexIterator b,VertexIterator c,VertexIterator e,const G & g)
```

AST · строки 60–71

```
62 Инициализирует — : vBegin(b), vCurr(c), vEnd(e), m_g(&g)
64 Если (vCurr != vEnd)
66   Цикл с условием — while (vCurr != vEnd && out_degree(*vCurr, *m_g) == 0)
67     Операция — ++vCurr
68   Если (vCurr != vEnd)
69     Записывает в edges значение out_edges(*vCurr, *m_g)
```

<a id="sym-1660257"></a>

## boost::detail::adj_list_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 77 · function

```
self & boost::detail::adj_list_edge_iterator::operator ++()
```

Границы Ctags с фрагментами · строки 77–90

```
79 Операция — ++edges
80 Если (edges BOOST_GRAPH_MEMBER first == edges BOOST_GRAPH_MEMBER second) { ++vCurr; while (vCurr != vEnd && out_degree(*vCurr, *m_g) == 0) ++
85   Операция — vCurr
86 Если (vCurr != vEnd)
87   Записывает в edges значение out_edges(*vCurr, *m_g)
```

<a id="sym-1660258"></a>

## boost::detail::adj_list_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 91 · function

```
self boost::detail::adj_list_edge_iterator::operator ++(int)
```

AST · строки 91–96

```
93 Объявляет — self tmp = *this;
94 Операция — ++(*this)
95 Возвращает tmp
```

<a id="sym-1660259"></a>

## boost::detail::adj_list_edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 97 · function

```
value_type boost::detail::adj_list_edge_iterator::operator *() const
```

AST с фрагментами · строки 97–100

```
99 Возвращает *edges
99 Объявляет — BOOST_GRAPH_MEMBER first;
```

<a id="sym-1660260"></a>

## boost::detail::adj_list_edge_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 101 · function

```
bool boost::detail::adj_list_edge_iterator::operator ==(const self & x) const
```

AST с фрагментами · строки 101–107

```
103 Возвращает vCurr == x.vCurr && (vCurr == vEnd || edges BOOST_GRAPH_MEMBER first == x.edges BOOST_GRAPH_MEMBER first)
```

<a id="sym-1660261"></a>

## boost::detail::adj_list_edge_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adj_list_edge_iterator.hpp, строка 108 · function

```
bool boost::detail::adj_list_edge_iterator::operator !=(const self & x) const
```

AST с фрагментами · строки 108–114

```
110 Возвращает vCurr != x.vCurr || (vCurr != vEnd && edges BOOST_GRAPH_MEMBER first != x.edges BOOST_GRAPH_MEMBER first)
```

<a id="sym-1660262"></a>

## boost::detail::target_is::target_is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 99 · function

```
boost::detail::target_is::target_is(const Vertex & v)
```

AST · строки 99–99

```
99 Инициализирует — : m_target(v)
99 Пустое тело функции.
```

<a id="sym-1660263"></a>

## boost::detail::target_is::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 100 · function

```
bool boost::detail::target_is::operator ()(const StoredEdge & e) const
```

AST · строки 100–103

```
102 Возвращает e.get_target() == m_target
```

<a id="sym-1660264"></a>

## boost::detail::erase_from_incidence_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 109 · function

```
void boost::detail::erase_from_incidence_list(EdgeList & el,vertex_descriptor v,allow_parallel_edge_tag)
```

AST · строки 109–114

```
112 Вызывает boost::graph_detail::erase_if( el, detail::target_is< vertex_descriptor >(v))
```

<a id="sym-1660265"></a>

## boost::detail::erase_from_incidence_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 117 · function

```
void boost::detail::erase_from_incidence_list(EdgeList & el,vertex_descriptor v,disallow_parallel_edge_tag)
```

AST · строки 117–122

```
120 Операция — typedef typename EdgeList::value_type StoredEdge;
121 Вызывает el.erase(StoredEdge(v))
```

<a id="sym-1660266"></a>

## boost::detail::out_edge_iter::out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 139 · function

```
boost::detail::out_edge_iter::out_edge_iter()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1660267"></a>

## boost::detail::out_edge_iter::out_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 140 · function

```
boost::detail::out_edge_iter::out_edge_iter(const BaseIter & i,const VertexDescriptor & src)
```

AST · строки 140–143

```
141 Инициализирует — : super_t(i), m_src(src)
142 Пустое тело функции.
```

<a id="sym-1660268"></a>

## boost::detail::out_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 145 · function

```
EdgeDescriptor boost::detail::out_edge_iter::dereference() const
```

AST · строки 145–149

```
147 Возвращает EdgeDescriptor(m_src, (*this->base()).get_target(), &(*this->base()).get_property())
```

<a id="sym-1660269"></a>

## boost::detail::in_edge_iter::in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 165 · function

```
boost::detail::in_edge_iter::in_edge_iter()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1660270"></a>

## boost::detail::in_edge_iter::in_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 166 · function

```
boost::detail::in_edge_iter::in_edge_iter(const BaseIter & i,const VertexDescriptor & src)
```

AST · строки 166–169

```
167 Инициализирует — : super_t(i), m_src(src)
168 Пустое тело функции.
```

<a id="sym-1660271"></a>

## boost::detail::in_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 171 · function

```
EdgeDescriptor boost::detail::in_edge_iter::dereference() const
```

AST · строки 171–175

```
173 Возвращает EdgeDescriptor((*this->base()).get_target(), m_src, &this->base()->get_property())
```

<a id="sym-1660272"></a>

## boost::detail::undirected_edge_iter::undirected_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 193 · function

```
boost::detail::undirected_edge_iter::undirected_edge_iter()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1660273"></a>

## boost::detail::undirected_edge_iter::undirected_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 195 · function

```
boost::detail::undirected_edge_iter::undirected_edge_iter(EdgeIter i)
```

AST · строки 195–195

```
195 Инициализирует — : super_t(i)
195 Пустое тело функции.
```

<a id="sym-1660274"></a>

## boost::detail::undirected_edge_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 197 · function

```
EdgeDescriptor boost::detail::undirected_edge_iter::dereference() const
```

AST · строки 197–201

```
199 Возвращает EdgeDescriptor((*this->base()).m_source, (*this->base()).m_target, &this->base()->get_property())
```

<a id="sym-1660275"></a>

## boost::detail::stored_edge::stored_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 214 · function

```
boost::detail::stored_edge::stored_edge()
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1660276"></a>

## boost::detail::stored_edge::stored_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 215 · function

```
boost::detail::stored_edge::stored_edge(Vertex target,const no_property &=no_property ())
```

AST · строки 215–218

```
216 Инициализирует — : m_target(target)
217 Пустое тело функции.
```

<a id="sym-1660277"></a>

## boost::detail::stored_edge::get_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 219 · function

```
Vertex & boost::detail::stored_edge::get_target() const
```

Границы Ctags · строки 219–219

```
219 Возвращает m_target
```

<a id="sym-1660278"></a>

## boost::detail::stored_edge::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 220 · function

```
const no_property & boost::detail::stored_edge::get_property() const
```

Границы Ctags · строки 220–220

```
220 Возвращает s_prop
```

<a id="sym-1660279"></a>

## boost::detail::stored_edge::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 221 · function

```
bool boost::detail::stored_edge::operator ==(const stored_edge & x) const
```

AST · строки 221–224

```
223 Возвращает m_target == x.get_target()
```

<a id="sym-1660280"></a>

## boost::detail::stored_edge::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 225 · function

```
bool boost::detail::stored_edge::operator <(const stored_edge & x) const
```

AST · строки 225–228

```
227 Возвращает m_target < x.get_target()
```

<a id="sym-1660281"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 247 · function

```
boost::detail::stored_edge_property::stored_edge_property()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1660282"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 248 · function

```
boost::detail::stored_edge_property::stored_edge_property(Vertex target,const Property & p=Property ())
```

AST · строки 248–252

```
250 Инициализирует — : stored_edge< Vertex >(target), m_property(new Property(p))
251 Пустое тело функции.
```

<a id="sym-1660283"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 253 · function

```
boost::detail::stored_edge_property::stored_edge_property(const self & x)
```

AST · строки 253–257

```
254 Инициализирует — : Base(static_cast< Base const& >(x)) , m_property(const_cast< self& >(x).m_property)
256 Пустое тело функции.
```

<a id="sym-1660284"></a>

## boost::detail::stored_edge_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 258 · function

```
self & boost::detail::stored_edge_property::operator =(const self & x)
```

Границы Ctags · строки 258–265

```
262 Записывает в static_cast< Base& >(*this) значение static_cast< Base const& >(x)
263 Записывает в m_property значение const_cast< self& >(x).m_property
264 Возвращает *this
```

<a id="sym-1660285"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 269 · function

```
boost::detail::stored_edge_property::stored_edge_property(self && x)
```

AST · строки 269–272

```
270 Инициализирует — : Base(static_cast< Base&& >(x)), m_property(std::move(x.m_property))
271 Пустое тело функции.
```

<a id="sym-1660286"></a>

## boost::detail::stored_edge_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 273 · function

```
self & boost::detail::stored_edge_property::operator =(self && x)
```

Границы Ctags · строки 273–280

```
277 Записывает в static_cast< Base& >(*this) значение static_cast< Base&& >(x)
278 Записывает в m_property значение std::move(x.m_property)
279 Возвращает *this
```

<a id="sym-1660287"></a>

## boost::detail::stored_edge_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 282 · function

```
Property & boost::detail::stored_edge_property::get_property()
```

Границы Ctags · строки 282–282

```
282 Возвращает *m_property
```

<a id="sym-1660288"></a>

## boost::detail::stored_edge_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 283 · function

```
const Property & boost::detail::stored_edge_property::get_property() const
```

Границы Ctags · строки 283–283

```
283 Возвращает *m_property
```

<a id="sym-1660289"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 305 · function

```
boost::detail::stored_edge_property::stored_edge_property()
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1660290"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 306 · function

```
boost::detail::stored_edge_property::stored_edge_property(Vertex target,const Property & p=Property ())
```

AST · строки 306–310

```
308 Инициализирует — : stored_edge< Vertex >(target), m_property(new Property(p))
309 Пустое тело функции.
```

<a id="sym-1660291"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 311 · function

```
boost::detail::stored_edge_property::stored_edge_property(self && x)
```

AST · строки 311–314

```
312 Инициализирует — : Base(static_cast< Base&& >(x)), m_property(std::move(x.m_property))
313 Пустое тело функции.
```

<a id="sym-1660292"></a>

## boost::detail::stored_edge_property::stored_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 315 · function

```
boost::detail::stored_edge_property::stored_edge_property(self const & x)
```

AST · строки 315–319

```
316 Инициализирует — : Base(static_cast< Base const& >(x)) , m_property(std::move(const_cast< self& >(x).m_property))
318 Пустое тело функции.
```

<a id="sym-1660293"></a>

## boost::detail::stored_edge_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 320 · function

```
self & boost::detail::stored_edge_property::operator =(self && x)
```

Границы Ctags · строки 320–327

```
324 Записывает в static_cast< Base& >(*this) значение static_cast< Base&& >(x)
325 Записывает в m_property значение std::move(x.m_property)
326 Возвращает *this
```

<a id="sym-1660294"></a>

## boost::detail::stored_edge_property::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 328 · function

```
self & boost::detail::stored_edge_property::operator =(self const & x)
```

Границы Ctags · строки 328–335

```
332 Записывает в static_cast< Base& >(*this) значение static_cast< Base const& >(x)
333 Записывает в m_property значение std::move(const_cast< self& >(x).m_property)
334 Возвращает *this
```

<a id="sym-1660295"></a>

## boost::detail::stored_edge_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 336 · function

```
Property & boost::detail::stored_edge_property::get_property()
```

Границы Ctags · строки 336–336

```
336 Возвращает *m_property
```

<a id="sym-1660296"></a>

## boost::detail::stored_edge_property::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 337 · function

```
const Property & boost::detail::stored_edge_property::get_property() const
```

Границы Ctags · строки 337–337

```
337 Возвращает *m_property
```

<a id="sym-1660297"></a>

## boost::detail::stored_edge_iter::stored_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 349 · function

```
boost::detail::stored_edge_iter::stored_edge_iter()
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-1660298"></a>

## boost::detail::stored_edge_iter::stored_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 350 · function

```
boost::detail::stored_edge_iter::stored_edge_iter(Vertex v)
```

AST · строки 350–350

```
350 Инициализирует — : stored_edge< Vertex >(v)
350 Пустое тело функции.
```

<a id="sym-1660299"></a>

## boost::detail::stored_edge_iter::stored_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 351 · function

```
boost::detail::stored_edge_iter::stored_edge_iter(Vertex v,Iter i,void * =0)
```

AST · строки 351–354

```
352 Инициализирует — : stored_edge< Vertex >(v), m_iter(i)
353 Пустое тело функции.
```

<a id="sym-1660300"></a>

## boost::detail::stored_edge_iter::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 355 · function

```
Property & boost::detail::stored_edge_iter::get_property()
```

Возвращает результат m_iter->get_property без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–355

```
355 Возвращает m_iter->get_property()
```

<a id="sym-1660301"></a>

## boost::detail::stored_edge_iter::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 356 · function

```
const Property & boost::detail::stored_edge_iter::get_property() const
```

Возвращает результат m_iter->get_property без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 356–359

```
358 Возвращает m_iter->get_property()
```

<a id="sym-1660302"></a>

## boost::detail::stored_edge_iter::get_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 360 · function

```
Iter boost::detail::stored_edge_iter::get_iter() const
```

AST · строки 360–360

```
360 Возвращает m_iter
```

<a id="sym-1660303"></a>

## boost::detail::stored_ra_edge_iter::stored_ra_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 376 · function

```
boost::detail::stored_ra_edge_iter::stored_ra_edge_iter()
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-1660304"></a>

## boost::detail::stored_ra_edge_iter::stored_ra_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 377 · function

```
boost::detail::stored_ra_edge_iter::stored_ra_edge_iter(Vertex v)
```

AST · строки 377–381

```
379 Инициализирует — : stored_edge< Vertex >(v), m_i(0), m_vec(0)
380 Пустое тело функции.
```

<a id="sym-1660305"></a>

## boost::detail::stored_ra_edge_iter::stored_ra_edge_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 382 · function

```
boost::detail::stored_ra_edge_iter::stored_ra_edge_iter(Vertex v,Iter i,EdgeVec * edge_vec)
```

AST · строки 382–385

```
383 Инициализирует — : stored_edge< Vertex >(v), m_i(i - edge_vec->begin()), m_vec(edge_vec)
384 Пустое тело функции.
```

<a id="sym-1660306"></a>

## boost::detail::stored_ra_edge_iter::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 386 · function

```
Property & boost::detail::stored_ra_edge_iter::get_property()
```

Границы Ctags · строки 386–390

```
388 Вызывает BOOST_ASSERT((m_vec != 0))
389 Возвращает (*m_vec)[m_i].get_property()
```

<a id="sym-1660307"></a>

## boost::detail::stored_ra_edge_iter::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 391 · function

```
const Property & boost::detail::stored_ra_edge_iter::get_property() const
```

Границы Ctags · строки 391–395

```
393 Вызывает BOOST_ASSERT((m_vec != 0))
394 Возвращает (*m_vec)[m_i].get_property()
```

<a id="sym-1660308"></a>

## boost::detail::stored_ra_edge_iter::get_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 396 · function

```
Iter boost::detail::stored_ra_edge_iter::get_iter() const
```

AST · строки 396–400

```
398 Вызывает BOOST_ASSERT((m_vec != 0))
399 Возвращает m_vec->begin() + m_i
```

<a id="sym-1660309"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 410 · function

```
const typename property_value<Property,Tag>::type & boost::get(Tag property_tag,const detail::stored_edge_property<Vertex,Property> & e)
```

Границы Ctags · строки 410–414

```
413 Возвращает get_property_value(e.get_property(), property_tag)
```

<a id="sym-1660310"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 417 · function

```
const typename property_value<Property,Tag>::type & boost::get(Tag property_tag,const detail::stored_edge_iter<Vertex,Iter,Property> & e)
```

Границы Ctags · строки 417–421

```
420 Возвращает get_property_value(e.get_property(), property_tag)
```

<a id="sym-1660311"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 424 · function

```
const typename property_value<Property,Tag>::type & boost::get(Tag property_tag,const detail::stored_ra_edge_iter<Vertex,EdgeVec,Property> & e)
```

Границы Ctags · строки 424–428

```
427 Возвращает get_property_value(e.get_property(), property_tag)
```

<a id="sym-1660312"></a>

## boost::detail::remove_directed_edge_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 438 · function

```
void boost::detail::remove_directed_edge_dispatch(edge_descriptor,EdgeList & el,StoredProperty & p)
```

AST · строки 438–447

```
441 Цикл — for (typename EdgeList::iterator i = el.begin(); i != el.end(); ++i)
442   Если (&(*i).get_property() == &p)
444     Вызывает el.erase(i)
445     Завершает вызов без значения
```

<a id="sym-1660313"></a>

## boost::detail::remove_directed_edge_if_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 450 · function

```
void boost::detail::remove_directed_edge_if_dispatch(incidence_iterator first,incidence_iterator last,EdgeList & el,Predicate pred,boost::allow_parallel_edge_tag)
```

AST · строки 450–466

```
455 Цикл с условием — while (first != last && !pred(*first))
456   Операция — ++first
457 Объявляет — incidence_iterator i = first;
458 Если (first != last)
459   Цикл — for (++i; i != last; ++i)
460     Если (!pred(*i))
462       Записывает в *first.base() значение BOOST_GRAPH_MOVE_IF_POSSIBLE(*i.base())
463       Операция — ++first
465 Вызывает el.erase(first.base(), el.end())
```

<a id="sym-1660314"></a>

## boost::detail::remove_directed_edge_if_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 468 · function

```
void boost::detail::remove_directed_edge_if_dispatch(incidence_iterator first,incidence_iterator last,EdgeList & el,Predicate pred,boost::disallow_parallel_edge_tag)
```

AST · строки 468–478

```
472 Цикл — for (incidence_iterator next = first; first != last; first = next)
474   Операция — ++next
475   Если (pred(*first))
476     Вызывает el.erase(first.base())
```

<a id="sym-1660315"></a>

## boost::detail::undirected_remove_out_edge_if_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 482 · function

```
void boost::detail::undirected_remove_out_edge_if_dispatch(Graph & g,incidence_iterator first,incidence_iterator last,EdgeList & el,Predicate pred,boost::allow_parallel_edge_tag)
```

AST · строки 482–527

```
486 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
487 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
490 Цикл с условием — while (first != last && !pred(*first))
491   Операция — ++first
492 Объявляет — incidence_iterator i = first;
493 Объявляет — bool self_loop_removed = false;
494 Если (first != last)
495   Цикл — for (; i != last; ++i)
497     Если (self_loop_removed)
503       Записывает в self_loop_removed значение false
505     Иначе
505       Если (!pred(*i))
507         Записывает в *first.base() значение BOOST_GRAPH_MOVE_IF_POSSIBLE(*i.base())
508         Операция — ++first
510       Иначе
512         Если (source(*i, g) == target(*i, g))
513           Записывает в self_loop_removed значение true
514         Иначе
517           Вызывает detail::remove_directed_edge_dispatch(*i, g.out_edge_list(target(*i, g)), *(PropT*)(*i).get_property())
523         Вызывает g.m_edges.erase((*i.base()).get_iter())
526 Вызывает el.erase(first.base(), el.end())
```

<a id="sym-1660316"></a>

## boost::detail::undirected_remove_out_edge_if_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 530 · function

```
void boost::detail::undirected_remove_out_edge_if_dispatch(Graph & g,incidence_iterator first,incidence_iterator last,EdgeList & el,Predicate pred,boost::disallow_parallel_edge_tag)
```

AST · строки 530–557

```
534 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
535 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
537 Цикл — for (incidence_iterator next = first; first != last; first = next)
539   Операция — ++next
540   Если (pred(*first))
542     Если (source(*first, g) != target(*first, g))
545       Вызывает detail::remove_directed_edge_dispatch(*first, g.out_edge_list(target(*first, g)), *(PropT*)(*first).get_property())
551     Вызывает g.m_edges.erase((*first.base()).get_iter())
554     Вызывает el.erase(first.base())
```

<a id="sym-1660317"></a>

## boost::detail::remove_directed_edge_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 561 · function

```
void boost::detail::remove_directed_edge_dispatch(edge_descriptor e,EdgeList & el,no_property &)
```

AST · строки 561–570

```
564 Цикл — for (typename EdgeList::iterator i = el.begin(); i != el.end(); ++i)
565   Если ((*i).get_target() == e.m_target)
567     Вызывает el.erase(i)
568     Завершает вызов без значения
```

<a id="sym-1660318"></a>

## boost::directed_edges_helper::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 581 · function

```
void boost::directed_edges_helper::remove_edge(typename Config::edge_descriptor e)
```

AST · строки 581–588

```
583 Операция — typedef typename Config::graph_type graph_type;
584 Объявляет — graph_type& g = static_cast< graph_type& >(*this);
585 Объявляет — typename Config::OutEdgeList& el = g.out_edge_list(source(e, g));
586 Операция — typedef typename Config::OutEdgeList::value_type::property_type PType;
587 Вызывает detail::remove_directed_edge_dispatch(e, el, *(PType*)e.get_property())
```

<a id="sym-1660319"></a>

## boost::directed_edges_helper::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 591 · function

```
void boost::directed_edges_helper::remove_edge(typename Config::out_edge_iterator iter)
```

AST · строки 591–598

```
593 Операция — typedef typename Config::graph_type graph_type;
594 Объявляет — graph_type& g = static_cast< graph_type& >(*this);
595 Объявляет — typename Config::edge_descriptor e = *iter;
596 Объявляет — typename Config::OutEdgeList& el = g.out_edge_list(source(e, g));
597 Вызывает el.erase(iter.base())
```

<a id="sym-1660320"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 605 · function

```
std::pair<typename Config::edge_iterator,typename Config::edge_iterator> boost::edges(const directed_edges_helper<Config> & g_)
```

AST · строки 605–615

```
607 Операция — typedef typename Config::graph_type graph_type;
608 Операция — typedef typename Config::edge_iterator edge_iterator;
609 Объявляет — const graph_type& cg = static_cast< const graph_type& >(g_);
610 Объявляет — graph_type& g = const_cast< graph_type& >(cg);
611 Возвращает std::make_pair(edge_iterator(g.vertex_set().begin(), g.vertex_set().begin(), g.vertex_set().end(), g), edge_iterator(g.vertex_set().begin(), g.vertex_set().end(), g.vertex_set().end(), g))
```

<a id="sym-1660321"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 636 · function

```
void boost::remove_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,directed_graph_helper<Config> & g_)
```

AST · строки 636–643

```
639 Операция — typedef typename Config::graph_type graph_type;
640 Операция — typedef typename Config::edge_parallel_category Cat;
641 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
642 Вызывает detail::erase_from_incidence_list(g.out_edge_list(u), v, Cat())
```

<a id="sym-1660322"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 646 · function

```
void boost::remove_out_edge_if(typename Config::vertex_descriptor u,Predicate pred,directed_graph_helper<Config> & g_)
```

AST · строки 646–656

```
649 Операция — typedef typename Config::graph_type graph_type;
650 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
651 Объявляет — typename Config::out_edge_iterator first, last;
652 Записывает в boost::tie(first, last) значение out_edges(u, g)
653 Операция — typedef typename Config::edge_parallel_category edge_parallel_category;
654 Вызывает detail::remove_directed_edge_if_dispatch( first, last, g.out_edge_list(u), pred, edge_parallel_category())
```

<a id="sym-1660323"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 659 · function

```
void boost::remove_edge_if(Predicate pred,directed_graph_helper<Config> & g_)
```

AST · строки 659–667

```
661 Операция — typedef typename Config::graph_type graph_type;
662 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
664 Объявляет — typename Config::vertex_iterator vi, vi_end;
665 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
666   Вызывает remove_out_edge_if(*vi, pred, g)
```

<a id="sym-1660324"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 670 · function

```
void boost::remove_edge(EdgeOrIter e_or_iter,directed_graph_helper<Config> & g_)
```

Передаёт управление g_.remove_edge с аргументами e_or_iter. Сам вызов записан как отдельная инструкция.

AST · строки 670–674

```
673 Вызывает g_.remove_edge(e_or_iter)
```

<a id="sym-1660325"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 679 · function

```
void boost::clear_vertex(typename Config::vertex_descriptor u,directed_graph_helper<Config> & g_)
```

AST · строки 679–691

```
682 Операция — typedef typename Config::graph_type graph_type;
683 Операция — typedef typename Config::edge_parallel_category Cat;
684 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
685 Объявляет — typename Config::vertex_iterator vi, viend;
686 Цикл — for (boost::tie(vi, viend) = vertices(g); vi != viend; ++vi)
687   Вызывает detail::erase_from_incidence_list(g.out_edge_list(*vi), u, Cat())
688 Вызывает g.out_edge_list(u).clear()
```

<a id="sym-1660326"></a>

## boost::clear_out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 694 · function

```
void boost::clear_out_edges(typename Config::vertex_descriptor u,directed_graph_helper<Config> & g_)
```

AST · строки 694–702

```
697 Операция — typedef typename Config::graph_type graph_type;
698 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
699 Вызывает g.out_edge_list(u).clear()
```

<a id="sym-1660327"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 706 · function

```
Config::edges_size_type boost::num_edges(const directed_graph_helper<Config> & g_)
```

AST · строки 706–716

```
709 Операция — typedef typename Config::graph_type graph_type;
710 Объявляет — const graph_type& g = static_cast< const graph_type& >(g_);
711 Объявляет — typename Config::edges_size_type num_e = 0;
712 Объявляет — typename Config::vertex_iterator vi, vi_end;
713 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
714   Обновляет num_e операцией += с out_degree(*vi, g)
715 Возвращает num_e
```

<a id="sym-1660328"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 722 · function

```
std::pair<typename directed_graph_helper<Config>::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,directed_graph_helper<Config> & g_)
```

AST · строки 722–737

```
727 Операция — typedef typename Config::edge_descriptor edge_descriptor;
728 Операция — typedef typename Config::graph_type graph_type;
729 Операция — typedef typename Config::StoredEdge StoredEdge;
730 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
731 Объявляет — typename Config::OutEdgeList::iterator i;
732 Объявляет — bool inserted;
733 Записывает в boost::tie(i, inserted) значение boost::graph_detail::push(g.out_edge_list(u), StoredEdge(v, p))
735 Возвращает std::make_pair( edge_descriptor(u, v, &(*i).get_property()), inserted)
```

<a id="sym-1660329"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 741 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,directed_graph_helper<Config> & g_)
```

AST · строки 741–747

```
745 Объявляет — typename Config::edge_property_type p;
746 Возвращает add_edge(u, v, p, g_)
```

<a id="sym-1660330"></a>

## boost::detail::remove_undirected_edge_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 770 · function

```
void boost::detail::remove_undirected_edge_dispatch::apply(edge_descriptor e,undirected_graph_helper<Config> & g_,StoredProperty & p)
```

AST · строки 770–799

```
773 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
774 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
776 Операция — typedef typename Config::graph_type graph_type;
777 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
779 Объявляет — typename Config::OutEdgeList& out_el = g.out_edge_list(source(e, g));
781 Объявляет — typename Config::OutEdgeList::iterator out_i = out_el.begin();
782 Объявляет — typename Config::EdgeIter edge_iter_to_erase;
783 Цикл — for (; out_i != out_el.end(); ++out_i)
784   Если (&(*out_i).get_property() == &p)
786     Записывает в edge_iter_to_erase значение (*out_i).get_iter()
787     Вызывает out_el.erase(out_i)
788     Выходит из ближайшего цикла или switch — break;
790 Объявляет — typename Config::OutEdgeList& in_el = g.out_edge_list(target(e, g));
791 Объявляет — typename Config::OutEdgeList::iterator in_i = in_el.begin();
792 Цикл — for (; in_i != in_el.end(); ++in_i)
793   Если (&(*in_i).get_property() == &p)
795     Вызывает in_el.erase(in_i)
796     Выходит из ближайшего цикла или switch — break;
798 Вызывает g.m_edges.erase(edge_iter_to_erase)
```

<a id="sym-1660331"></a>

## boost::detail::remove_undirected_edge_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 806 · function

```
void boost::detail::remove_undirected_edge_dispatch::apply(edge_descriptor e,undirected_graph_helper<Config> & g_,no_property &)
```

AST · строки 806–835

```
809 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
810 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
812 Операция — typedef typename Config::graph_type graph_type;
813 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
814 Объявляет — no_property* p = (no_property*)e.get_property();
815 Объявляет — typename Config::OutEdgeList& out_el = g.out_edge_list(source(e, g));
817 Объявляет — typename Config::OutEdgeList::iterator out_i = out_el.begin();
818 Объявляет — typename Config::EdgeIter edge_iter_to_erase;
819 Цикл — for (; out_i != out_el.end(); ++out_i)
820   Если (&(*out_i).get_property() == p)
822     Записывает в edge_iter_to_erase значение (*out_i).get_iter()
823     Вызывает out_el.erase(out_i)
824     Выходит из ближайшего цикла или switch — break;
826 Объявляет — typename Config::OutEdgeList& in_el = g.out_edge_list(target(e, g));
827 Объявляет — typename Config::OutEdgeList::iterator in_i = in_el.begin();
828 Цикл — for (; in_i != in_el.end(); ++in_i)
829   Если (&(*in_i).get_property() == p)
831     Вызывает in_el.erase(in_i)
832     Выходит из ближайшего цикла или switch — break;
834 Вызывает g.m_edges.erase(edge_iter_to_erase)
```

<a id="sym-1660332"></a>

## boost::detail::remove_edge_and_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 840 · function

```
void boost::detail::remove_edge_and_property(Graph & g,EdgeList & el,Vertex v,boost::allow_parallel_edge_tag cat)
```

AST · строки 840–864

```
843 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
844 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
846 Объявляет — typename EdgeList::iterator i = el.begin(), end = el.end();
847 Цикл — for (; i != end; ++i)
849   Если ((*i).get_target() == v)
856     Объявляет — bool skip = (boost::next(i) != end && i->get_iter() == boost::next(i)->get_iter());
858     Вызывает g.m_edges.erase((*i).get_iter())
859     Если (skip)
860       Операция — ++i
863 Вызывает detail::erase_from_incidence_list(el, v, cat)
```

<a id="sym-1660333"></a>

## boost::detail::remove_edge_and_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 867 · function

```
void boost::detail::remove_edge_and_property(Graph & g,EdgeList & el,Vertex v,boost::disallow_parallel_edge_tag)
```

AST · строки 867–880

```
870 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
871 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
873 Операция — typedef typename EdgeList::value_type StoredEdge;
874 Объявляет — typename EdgeList::iterator i = el.find(StoredEdge(v)), end = el.end();
875 Если (i != end)
877   Вызывает g.m_edges.erase((*i).get_iter())
878   Вызывает el.erase(i)
```

<a id="sym-1660334"></a>

## boost::list_edge::list_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 890 · function

```
boost::list_edge::list_edge(Vertex u,Vertex v,const EdgeProperty & p=EdgeProperty ())
```

AST · строки 890–893

```
891 Инициализирует — : Base(u, v), m_property(p)
892 Пустое тело функции.
```

<a id="sym-1660335"></a>

## boost::list_edge::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 894 · function

```
EdgeProperty & boost::list_edge::get_property()
```

Границы Ctags · строки 894–894

```
894 Возвращает m_property
```

<a id="sym-1660336"></a>

## boost::list_edge::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 895 · function

```
const EdgeProperty & boost::list_edge::get_property() const
```

Границы Ctags · строки 895–895

```
895 Возвращает m_property
```

<a id="sym-1660337"></a>

## boost::list_edge::list_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 898 · function

```
boost::list_edge::list_edge()
```

AST · строки 898–898

```
898 Пустое тело функции.
```

<a id="sym-1660338"></a>

## boost::list_edge::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 899 · function

```
bool boost::list_edge::operator ==(const list_edge &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 899–899

```
899 Возвращает false
```

<a id="sym-1660339"></a>

## boost::list_edge::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 900 · function

```
bool boost::list_edge::operator <(const list_edge &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 900–900

```
900 Возвращает false
```

<a id="sym-1660340"></a>

## boost::undirected_graph_helper::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 913 · function

```
void boost::undirected_graph_helper::remove_edge(typename Config::edge_descriptor e)
```

AST · строки 913–921

```
915 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
916 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
918 Операция — typedef typename Config::OutEdgeList::value_type::property_type PType;
919 Вызывает detail::remove_undirected_edge_dispatch< PType >::apply( e, *this, *(PType*)e.get_property())
```

<a id="sym-1660341"></a>

## boost::undirected_graph_helper::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 923 · function

```
void boost::undirected_graph_helper::remove_edge(typename Config::out_edge_iterator iter)
```

Передаёт управление this->remove_edge с аргументами *iter. Сам вызов записан как отдельная инструкция.

AST · строки 923–926

```
925 Вызывает this->remove_edge(*iter)
```

<a id="sym-1660342"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 932 · function

```
C::InEdgeList & boost::in_edge_list(undirected_graph_helper<C> &,typename C::vertex_descriptor v)
```

Границы Ctags · строки 932–937

```
935 Объявляет — typename C::stored_vertex* sv = (typename C::stored_vertex*)v;
936 Возвращает sv->m_out_edges
```

<a id="sym-1660343"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 939 · function

```
const typename C::InEdgeList & boost::in_edge_list(const undirected_graph_helper<C> &,typename C::vertex_descriptor v)
```

Границы Ctags · строки 939–944

```
942 Объявляет — typename C::stored_vertex* sv = (typename C::stored_vertex*)v;
943 Возвращает sv->m_out_edges
```

<a id="sym-1660344"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 948 · function

```
void boost::remove_edge(EdgeOrIter e,undirected_graph_helper<Config> & g_)
```

AST · строки 948–954

```
950 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
951 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
953 Вызывает g_.remove_edge(e)
```

<a id="sym-1660345"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 958 · function

```
void boost::remove_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,undirected_graph_helper<Config> & g_)
```

AST · строки 958–969

```
961 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
962 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
964 Операция — typedef typename Config::graph_type graph_type;
965 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
966 Операция — typedef typename Config::edge_parallel_category Cat;
967 Вызывает detail::remove_edge_and_property(g, g.out_edge_list(u), v, Cat())
968 Вызывает detail::erase_from_incidence_list(g.out_edge_list(v), u, Cat())
```

<a id="sym-1660346"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 972 · function

```
void boost::remove_out_edge_if(typename Config::vertex_descriptor u,Predicate pred,undirected_graph_helper<Config> & g_)
```

AST · строки 972–986

```
975 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
976 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
978 Операция — typedef typename Config::graph_type graph_type;
979 Операция — typedef typename Config::OutEdgeList::value_type::property_type PropT;
980 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
981 Объявляет — typename Config::out_edge_iterator first, last;
982 Записывает в boost::tie(first, last) значение out_edges(u, g)
983 Операция — typedef typename Config::edge_parallel_category Cat;
984 Вызывает detail::undirected_remove_out_edge_if_dispatch< PropT >( g, first, last, g.out_edge_list(u), pred, Cat())
```

<a id="sym-1660347"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 988 · function

```
void boost::remove_in_edge_if(typename Config::vertex_descriptor u,Predicate pred,undirected_graph_helper<Config> & g_)
```

AST · строки 988–995

```
991 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
992 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
994 Вызывает remove_out_edge_if(u, pred, g_)
```

<a id="sym-1660348"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 999 · function

```
void boost::remove_edge_if(Predicate pred,undirected_graph_helper<Config> & g_)
```

AST · строки 999–1014

```
1001 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1002 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1004 Операция — typedef typename Config::graph_type graph_type;
1005 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1006 Объявляет — typename Config::edge_iterator ei, ei_end, next;
1007 Записывает в boost::tie(ei, ei_end) значение edges(g)
1008 Цикл — for (next = ei; ei != ei_end; ei = next)
1010   Операция — ++next
1011   Если (pred(*ei))
1012     Вызывает remove_edge(*ei, g)
```

<a id="sym-1660349"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1020 · function

```
std::pair<typename Config::edge_iterator,typename Config::edge_iterator> boost::edges(const undirected_graph_helper<Config> & g_)
```

AST · строки 1020–1028

```
1022 Операция — typedef typename Config::graph_type graph_type;
1023 Операция — typedef typename Config::edge_iterator edge_iterator;
1024 Объявляет — const graph_type& cg = static_cast< const graph_type& >(g_);
1025 Объявляет — graph_type& g = const_cast< graph_type& >(cg);
1026 Возвращает std::make_pair( edge_iterator(g.m_edges.begin()), edge_iterator(g.m_edges.end()))
```

<a id="sym-1660350"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1031 · function

```
Config::edges_size_type boost::num_edges(const undirected_graph_helper<Config> & g_)
```

AST · строки 1031–1037

```
1034 Операция — typedef typename Config::graph_type graph_type;
1035 Объявляет — const graph_type& g = static_cast< const graph_type& >(g_);
1036 Возвращает g.m_edges.size()
```

<a id="sym-1660351"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1040 · function

```
void boost::clear_vertex(typename Config::vertex_descriptor u,undirected_graph_helper<Config> & g_)
```

AST · строки 1040–1056

```
1043 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1044 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1046 Операция — typedef typename Config::graph_type graph_type;
1047 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1048 Цикл с условием — while (true)
1050   Объявляет — typename Config::out_edge_iterator ei, ei_end;
1051   Записывает в boost::tie(ei, ei_end) значение out_edges(u, g)
1052   Если (ei == ei_end)
1053     Выходит из ближайшего цикла или switch — break;
1054   Вызывает remove_edge(*ei, g)
```

<a id="sym-1660352"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1060 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,undirected_graph_helper<Config> & g_)
```

AST · строки 1060–1091

```
1065 Операция — typedef typename Config::StoredEdge StoredEdge;
1066 Операция — typedef typename Config::edge_descriptor edge_descriptor;
1067 Операция — typedef typename Config::graph_type graph_type;
1068 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1070 Объявляет — bool inserted;
1071 Объявляет — typename Config::EdgeContainer::value_type e(u, v, p);
1072 Объявляет — typename Config::EdgeContainer::iterator p_iter = graph_detail::push(g.m_edges, e).first;
1075 Объявляет — typename Config::OutEdgeList::iterator i;
1076 Записывает в boost::tie(i, inserted) значение boost::graph_detail::push( g.out_edge_list(u), StoredEdge(v, p_iter, &g.m_edges))
1078 Если (inserted)
1080   Вызывает boost::graph_detail::push( g.out_edge_list(v), StoredEdge(u, p_iter, &g.m_edges))
1082   Возвращает std::make_pair( edge_descriptor(u, v, &p_iter->get_property()), true)
1085 Иначе
1087   Вызывает g.m_edges.erase(p_iter)
1088   Возвращает std::make_pair( edge_descriptor(u, v, &i->get_iter()->get_property()), false)
```

<a id="sym-1660353"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1093 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,undirected_graph_helper<Config> & g_)
```

AST · строки 1093–1099

```
1097 Объявляет — typename Config::edge_property_type p;
1098 Возвращает add_edge(u, v, p, g_)
```

<a id="sym-1660354"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1103 · function

```
Config::degree_size_type boost::degree(typename Config::vertex_descriptor u,const undirected_graph_helper<Config> & g_)
```

AST · строки 1103–1110

```
1107 Операция — typedef typename Config::graph_type Graph;
1108 Объявляет — const Graph& g = static_cast< const Graph& >(g_);
1109 Возвращает out_degree(u, g)
```

<a id="sym-1660355"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1115 · function

```
std::pair<typename Config::in_edge_iterator,typename Config::in_edge_iterator> boost::in_edges(typename Config::vertex_descriptor u,const undirected_graph_helper<Config> & g_)
```

AST · строки 1115–1124

```
1118 Операция — typedef typename Config::graph_type Graph;
1119 Объявляет — const Graph& cg = static_cast< const Graph& >(g_);
1120 Объявляет — Graph& g = const_cast< Graph& >(cg);
1121 Операция — typedef typename Config::in_edge_iterator in_edge_iterator;
1122 Возвращает std::make_pair(in_edge_iterator(g.out_edge_list(u).begin(), u), in_edge_iterator(g.out_edge_list(u).end(), u))
```

<a id="sym-1660356"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1127 · function

```
Config::degree_size_type boost::in_degree(typename Config::vertex_descriptor u,const undirected_graph_helper<Config> & g_)
```

Возвращает результат degree с аргументами u, g_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1132

```
1131 Возвращает degree(u, g_)
```

<a id="sym-1660357"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1154 · function

```
C::InEdgeList & boost::in_edge_list(bidirectional_graph_helper<C> &,typename C::vertex_descriptor v)
```

Границы Ctags · строки 1154–1159

```
1157 Объявляет — typename C::stored_vertex* sv = (typename C::stored_vertex*)v;
1158 Возвращает sv->m_in_edges
```

<a id="sym-1660358"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1161 · function

```
const typename C::InEdgeList & boost::in_edge_list(const bidirectional_graph_helper<C> &,typename C::vertex_descriptor v)
```

Границы Ctags · строки 1161–1166

```
1164 Объявляет — typename C::stored_vertex* sv = (typename C::stored_vertex*)v;
1165 Возвращает sv->m_in_edges
```

<a id="sym-1660359"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1169 · function

```
void boost::remove_edge_if(Predicate pred,bidirectional_graph_helper<Config> & g_)
```

AST · строки 1169–1185

```
1172 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1173 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1175 Операция — typedef typename Config::graph_type graph_type;
1176 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1177 Объявляет — typename Config::edge_iterator ei, ei_end, next;
1178 Записывает в boost::tie(ei, ei_end) значение edges(g)
1179 Цикл — for (next = ei; ei != ei_end; ei = next)
1181   Операция — ++next
1182   Если (pred(*ei))
1183     Вызывает remove_edge(*ei, g)
```

<a id="sym-1660360"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1190 · function

```
std::pair<typename Config::in_edge_iterator,typename Config::in_edge_iterator> boost::in_edges(typename Config::vertex_descriptor u,const bidirectional_graph_helper<Config> & g_)
```

AST · строки 1190–1199

```
1193 Операция — typedef typename Config::graph_type graph_type;
1194 Объявляет — const graph_type& cg = static_cast< const graph_type& >(g_);
1195 Объявляет — graph_type& g = const_cast< graph_type& >(cg);
1196 Операция — typedef typename Config::in_edge_iterator in_edge_iterator;
1197 Возвращает std::make_pair(in_edge_iterator(in_edge_list(g, u).begin(), u), in_edge_iterator(in_edge_list(g, u).end(), u))
```

<a id="sym-1660361"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1205 · function

```
std::pair<typename Config::edge_iterator,typename Config::edge_iterator> boost::edges(const bidirectional_graph_helper<Config> & g_)
```

AST · строки 1205–1213

```
1207 Операция — typedef typename Config::graph_type graph_type;
1208 Операция — typedef typename Config::edge_iterator edge_iterator;
1209 Объявляет — const graph_type& cg = static_cast< const graph_type& >(g_);
1210 Объявляет — graph_type& g = const_cast< graph_type& >(cg);
1211 Возвращает std::make_pair( edge_iterator(g.m_edges.begin()), edge_iterator(g.m_edges.end()))
```

<a id="sym-1660362"></a>

## boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1225 · function

```
std::pair<out_edge_iterator,out_edge_iterator> boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist(typename Config::edge_descriptor e,const graph_type & g,void *)
```

AST · строки 1225–1229

```
1228 Возвращает out_edges(source(e, g), g)
```

<a id="sym-1660363"></a>

## boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1231 · function

```
std::pair<out_edge_iterator,out_edge_iterator> boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist(typename Config::edge_descriptor e,const graph_type & g,setS *)
```

AST · строки 1231–1235

```
1234 Возвращает edge_range(source(e, g), target(e, g), g)
```

<a id="sym-1660364"></a>

## boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1237 · function

```
std::pair<out_edge_iterator,out_edge_iterator> boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist(typename Config::edge_descriptor e,const graph_type & g,multisetS *)
```

AST · строки 1237–1241

```
1240 Возвращает edge_range(source(e, g), target(e, g), g)
```

<a id="sym-1660365"></a>

## boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1243 · function

```
std::pair<out_edge_iterator,out_edge_iterator> boost::bidirectional_graph_helper_with_property::get_parallel_edge_sublist(typename Config::edge_descriptor e,const graph_type & g,hash_setS *)
```

AST · строки 1243–1247

```
1246 Возвращает edge_range(source(e, g), target(e, g), g)
```

<a id="sym-1660366"></a>

## boost::bidirectional_graph_helper_with_property::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1253 · function

```
void boost::bidirectional_graph_helper_with_property::remove_edge(typename Config::edge_descriptor e)
```

AST · строки 1253–1267

```
1255 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1256 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1258 Объявляет — graph_type& g = static_cast< graph_type& >(*this);
1260 Операция — typedef typename Config::edgelist_selector OutEdgeListS;
1262 Объявляет — std::pair< out_edge_iterator, out_edge_iterator > rng = get_parallel_edge_sublist(e, g, (OutEdgeListS*)(0));
1264 Записывает в rng.first значение std::find(rng.first, rng.second, e)
1265 Вызывает BOOST_ASSERT(rng.first != rng.second)
1266 Вызывает remove_edge(rng.first)
```

<a id="sym-1660367"></a>

## boost::bidirectional_graph_helper_with_property::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1269 · function

```
void boost::bidirectional_graph_helper_with_property::remove_edge(typename Config::out_edge_iterator iter)
```

AST · строки 1269–1284

```
1271 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1272 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1274 Операция — typedef typename Config::graph_type graph_type;
1275 Объявляет — graph_type& g = static_cast< graph_type& >(*this);
1276 Объявляет — typename Config::edge_descriptor e = *iter;
1277 Объявляет — typename Config::OutEdgeList& oel = g.out_edge_list(source(e, g));
1278 Объявляет — typename Config::InEdgeList& iel = in_edge_list(g, target(e, g));
1279 Операция — typedef typename Config::OutEdgeList::value_type::property_type PType;
1280 Объявляет — PType& p = *(PType*)e.get_property();
1281 Вызывает detail::remove_directed_edge_dispatch(*iter, iel, p)
1282 Вызывает g.m_edges.erase(iter.base()->get_iter())
1283 Вызывает oel.erase(iter.base())
```

<a id="sym-1660368"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1290 · function

```
void boost::remove_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1290–1302

```
1294 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1295 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1297 Операция — typedef typename Config::graph_type graph_type;
1298 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1299 Операция — typedef typename Config::edge_parallel_category Cat;
1300 Вызывает detail::remove_edge_and_property(g, g.out_edge_list(u), v, Cat())
1301 Вызывает detail::erase_from_incidence_list(in_edge_list(g, v), u, Cat())
```

<a id="sym-1660369"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1306 · function

```
void boost::remove_edge(EdgeOrIter e,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1306–1313

```
1309 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1310 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1312 Вызывает g_.remove_edge(e)
```

<a id="sym-1660370"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1316 · function

```
void boost::remove_out_edge_if(typename Config::vertex_descriptor u,Predicate pred,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1316–1356

```
1319 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1320 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1322 Операция — typedef typename Config::graph_type graph_type;
1323 Операция — typedef typename Config::OutEdgeList::value_type::property_type PropT;
1324 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1326 Операция — typedef typename Config::EdgeIter EdgeIter;
1327 Операция — typedef std::vector< EdgeIter > Garbage;
1328 Объявляет — Garbage garbage;
1332 Объявляет — typename Config::out_edge_iterator out_i, out_end;
1333 Цикл — for (boost::tie(out_i, out_end) = out_edges(u, g); out_i != out_end; ++out_i)
1335   Если (pred(*out_i))
1337     Вызывает detail::remove_directed_edge_dispatch(*out_i, in_edge_list(g, target(*out_i, g)), *(PropT*)(*out_i).get_property())
1342     Вызывает garbage.push_back((*out_i.base()).get_iter())
1346 Объявляет — typename Config::out_edge_iterator first, last;
1347 Записывает в boost::tie(first, last) значение out_edges(u, g)
1348 Операция — typedef typename Config::edge_parallel_category Cat;
1349 Вызывает detail::remove_directed_edge_if_dispatch( first, last, g.out_edge_list(u), pred, Cat())
1353 Цикл — for (typename Garbage::iterator i = garbage.begin(); i != garbage.end(); ++i)
1355   Вызывает g.m_edges.erase(*i)
```

<a id="sym-1660371"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1358 · function

```
void boost::remove_in_edge_if(typename Config::vertex_descriptor v,Predicate pred,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1358–1396

```
1361 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1362 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1364 Операция — typedef typename Config::graph_type graph_type;
1365 Операция — typedef typename Config::OutEdgeList::value_type::property_type PropT;
1366 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1368 Операция — typedef typename Config::EdgeIter EdgeIter;
1369 Операция — typedef std::vector< EdgeIter > Garbage;
1370 Объявляет — Garbage garbage;
1374 Объявляет — typename Config::in_edge_iterator in_i, in_end;
1375 Цикл — for (boost::tie(in_i, in_end) = in_edges(v, g); in_i != in_end; ++in_i)
1376   Если (pred(*in_i))
1378     Объявляет — typename Config::vertex_descriptor u = source(*in_i, g);
1379     Вызывает detail::remove_directed_edge_dispatch( *in_i, g.out_edge_list(u), *(PropT*)(*in_i).get_property())
1383     Вызывает garbage.push_back((*in_i.base()).get_iter())
1386 Объявляет — typename Config::in_edge_iterator first, last;
1387 Записывает в boost::tie(first, last) значение in_edges(v, g)
1388 Операция — typedef typename Config::edge_parallel_category Cat;
1389 Вызывает detail::remove_directed_edge_if_dispatch( first, last, in_edge_list(g, v), pred, Cat())
1393 Цикл — for (typename Garbage::iterator i = garbage.begin(); i != garbage.end(); ++i)
1395   Вызывает g.m_edges.erase(*i)
```

<a id="sym-1660372"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1400 · function

```
Config::edges_size_type boost::num_edges(const bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1400–1406

```
1403 Операция — typedef typename Config::graph_type graph_type;
1404 Объявляет — const graph_type& g = static_cast< const graph_type& >(g_);
1405 Возвращает g.m_edges.size()
```

<a id="sym-1660373"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1410 · function

```
void boost::clear_vertex(typename Config::vertex_descriptor u,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1410–1438

```
1413 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1414 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1416 Операция — typedef typename Config::graph_type graph_type;
1417 Операция — typedef typename Config::edge_parallel_category Cat;
1418 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1419 Объявляет — typename Config::OutEdgeList& el = g.out_edge_list(u);
1420 Объявляет — typename Config::OutEdgeList::iterator ei = el.begin(), ei_end = el.end();
1421 Цикл — for (; ei != ei_end; ++ei)
1423   Вызывает detail::erase_from_incidence_list( in_edge_list(g, (*ei).get_target()), u, Cat())
1425   Вызывает g.m_edges.erase((*ei).get_iter())
1427 Объявляет — typename Config::InEdgeList& in_el = in_edge_list(g, u);
1428 Объявляет — typename Config::InEdgeList::iterator in_ei = in_el.begin(), in_ei_end = in_el.end();
1430 Цикл — for (; in_ei != in_ei_end; ++in_ei)
1432   Вызывает detail::erase_from_incidence_list( g.out_edge_list((*in_ei).get_target()), u, Cat())
1434   Вызывает g.m_edges.erase((*in_ei).get_iter())
1436 Вызывает g.out_edge_list(u).clear()
1437 Вызывает in_edge_list(g, u).clear()
```

<a id="sym-1660374"></a>

## boost::clear_out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1441 · function

```
void boost::clear_out_edges(typename Config::vertex_descriptor u,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1441–1459

```
1444 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1445 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1447 Операция — typedef typename Config::graph_type graph_type;
1448 Операция — typedef typename Config::edge_parallel_category Cat;
1449 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1450 Объявляет — typename Config::OutEdgeList& el = g.out_edge_list(u);
1451 Объявляет — typename Config::OutEdgeList::iterator ei = el.begin(), ei_end = el.end();
1452 Цикл — for (; ei != ei_end; ++ei)
1454   Вызывает detail::erase_from_incidence_list( in_edge_list(g, (*ei).get_target()), u, Cat())
1456   Вызывает g.m_edges.erase((*ei).get_iter())
1458 Вызывает g.out_edge_list(u).clear()
```

<a id="sym-1660375"></a>

## boost::clear_in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1462 · function

```
void boost::clear_in_edges(typename Config::vertex_descriptor u,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1462–1481

```
1465 Операция — typedef typename Config::global_edgelist_selector EdgeListS;
1466 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
1468 Операция — typedef typename Config::graph_type graph_type;
1469 Операция — typedef typename Config::edge_parallel_category Cat;
1470 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1471 Объявляет — typename Config::InEdgeList& in_el = in_edge_list(g, u);
1472 Объявляет — typename Config::InEdgeList::iterator in_ei = in_el.begin(), in_ei_end = in_el.end();
1474 Цикл — for (; in_ei != in_ei_end; ++in_ei)
1476   Вызывает detail::erase_from_incidence_list( g.out_edge_list((*in_ei).get_target()), u, Cat())
1478   Вызывает g.m_edges.erase((*in_ei).get_iter())
1480 Вызывает in_edge_list(g, u).clear()
```

<a id="sym-1660376"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1486 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1486–1514

```
1491 Операция — typedef typename Config::graph_type graph_type;
1492 Объявляет — graph_type& g = static_cast< graph_type& >(g_);
1493 Операция — typedef typename Config::edge_descriptor edge_descriptor;
1494 Операция — typedef typename Config::StoredEdge StoredEdge;
1495 Объявляет — bool inserted;
1496 Объявляет — typename Config::EdgeContainer::value_type e(u, v, p);
1497 Объявляет — typename Config::EdgeContainer::iterator p_iter = graph_detail::push(g.m_edges, e).first;
1499 Объявляет — typename Config::OutEdgeList::iterator i;
1500 Записывает в boost::tie(i, inserted) значение boost::graph_detail::push( g.out_edge_list(u), StoredEdge(v, p_iter, &g.m_edges))
1502 Если (inserted)
1504   Вызывает boost::graph_detail::push( in_edge_list(g, v), StoredEdge(u, p_iter, &g.m_edges))
1506   Возвращает std::make_pair(edge_descriptor(u, v, &p_iter->m_property), true)
1508 Иначе
1510   Вызывает g.m_edges.erase(p_iter)
1511   Возвращает std::make_pair( edge_descriptor(u, v, &i->get_iter()->get_property()), false)
```

<a id="sym-1660377"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1517 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1517–1523

```
1521 Объявляет — typename Config::edge_property_type p;
1522 Возвращает add_edge(u, v, p, g_)
```

<a id="sym-1660378"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1526 · function

```
Config::degree_size_type boost::degree(typename Config::vertex_descriptor u,const bidirectional_graph_helper_with_property<Config> & g_)
```

AST · строки 1526–1533

```
1530 Операция — typedef typename Config::graph_type graph_type;
1531 Объявляет — const graph_type& g = static_cast< const graph_type& >(g_);
1532 Возвращает in_degree(u, g) + out_degree(u, g)
```

<a id="sym-1660379"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1573 · function

```
std::pair<typename Config::adjacency_iterator,typename Config::adjacency_iterator> boost::adjacent_vertices(typename Config::vertex_descriptor u,const adj_list_helper<Config,Base> & g_)
```

AST · строки 1573–1584

```
1576 Операция — typedef typename Config::graph_type AdjList;
1577 Объявляет — const AdjList& cg = static_cast< const AdjList& >(g_);
1578 Объявляет — AdjList& g = const_cast< AdjList& >(cg);
1579 Операция — typedef typename Config::adjacency_iterator adjacency_iterator;
1580 Объявляет — typename Config::out_edge_iterator first, last;
1581 Записывает в boost::tie(first, last) значение out_edges(u, g)
1582 Возвращает std::make_pair( adjacency_iterator(first, &g), adjacency_iterator(last, &g))
```

<a id="sym-1660380"></a>

## boost::inv_adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1588 · function

```
std::pair<typename Config::inv_adjacency_iterator,typename Config::inv_adjacency_iterator> boost::inv_adjacent_vertices(typename Config::vertex_descriptor u,const adj_list_helper<Config,Base> & g_)
```

AST · строки 1588–1599

```
1591 Операция — typedef typename Config::graph_type AdjList;
1592 Объявляет — const AdjList& cg = static_cast< const AdjList& >(g_);
1593 Объявляет — AdjList& g = const_cast< AdjList& >(cg);
1594 Операция — typedef typename Config::inv_adjacency_iterator inv_adjacency_iterator;
1595 Объявляет — typename Config::in_edge_iterator first, last;
1596 Записывает в boost::tie(first, last) значение in_edges(u, g)
1597 Возвращает std::make_pair( inv_adjacency_iterator(first, &g), inv_adjacency_iterator(last, &g))
```

<a id="sym-1660381"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1603 · function

```
std::pair<typename Config::out_edge_iterator,typename Config::out_edge_iterator> boost::out_edges(typename Config::vertex_descriptor u,const adj_list_helper<Config,Base> & g_)
```

AST · строки 1603–1612

```
1606 Операция — typedef typename Config::graph_type AdjList;
1607 Операция — typedef typename Config::out_edge_iterator out_edge_iterator;
1608 Объявляет — const AdjList& cg = static_cast< const AdjList& >(g_);
1609 Объявляет — AdjList& g = const_cast< AdjList& >(cg);
1610 Возвращает std::make_pair(out_edge_iterator(g.out_edge_list(u).begin(), u), out_edge_iterator(g.out_edge_list(u).end(), u))
```

<a id="sym-1660382"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1616 · function

```
std::pair<typename Config::vertex_iterator,typename Config::vertex_iterator> boost::vertices(const adj_list_helper<Config,Base> & g_)
```

AST · строки 1616–1622

```
1618 Операция — typedef typename Config::graph_type AdjList;
1619 Объявляет — const AdjList& cg = static_cast< const AdjList& >(g_);
1620 Объявляет — AdjList& g = const_cast< AdjList& >(cg);
1621 Возвращает std::make_pair(g.vertex_set().begin(), g.vertex_set().end())
```

<a id="sym-1660383"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1624 · function

```
Config::vertices_size_type boost::num_vertices(const adj_list_helper<Config,Base> & g_)
```

AST · строки 1624–1630

```
1627 Операция — typedef typename Config::graph_type AdjList;
1628 Объявляет — const AdjList& g = static_cast< const AdjList& >(g_);
1629 Возвращает g.vertex_set().size()
```

<a id="sym-1660384"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1632 · function

```
Config::degree_size_type boost::out_degree(typename Config::vertex_descriptor u,const adj_list_helper<Config,Base> & g_)
```

AST · строки 1632–1639

```
1636 Операция — typedef typename Config::graph_type AdjList;
1637 Объявляет — const AdjList& g = static_cast< const AdjList& >(g_);
1638 Возвращает g.out_edge_list(u).size()
```

<a id="sym-1660385"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1641 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const adj_list_helper<Config,Base> & g_)
```

AST с фрагментами · строки 1641–1654

```
1645 Операция — typedef typename Config::graph_type Graph;
1646 Операция — typedef typename Config::StoredEdge StoredEdge;
1647 Объявляет — const Graph& cg = static_cast< const Graph& >(g_);
1648 Объявляет — const typename Config::OutEdgeList& el = cg.out_edge_list(u);
1649 Объявляет — typename Config::OutEdgeList::const_iterator it = graph_detail::find(el, StoredEdge(v));
1651 Возвращает std::make_pair(typename Config::edge_descriptor(u, v, (it == el.end() ? 0 : &(*it).get_property())), (it != el.end()))
```

<a id="sym-1660386"></a>

## boost::edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1659 · function

```
std::pair<typename Config::out_edge_iterator,typename Config::out_edge_iterator> boost::edge_range(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const adj_list_helper<Config,Base> & g_)
```

AST · строки 1659–1674

```
1663 Операция — typedef typename Config::graph_type Graph;
1664 Операция — typedef typename Config::StoredEdge StoredEdge;
1665 Объявляет — const Graph& cg = static_cast< const Graph& >(g_);
1666 Объявляет — Graph& g = const_cast< Graph& >(cg);
1667 Операция — typedef typename Config::out_edge_iterator out_edge_iterator;
1668 Объявляет — typename Config::OutEdgeList& el = g.out_edge_list(u);
1669 Объявляет — typename Config::OutEdgeList::iterator first, last;
1670 Объявляет — typename Config::EdgeContainer fake_edge_container;
1671 Записывает в boost::tie(first, last) значение graph_detail::equal_range(el, StoredEdge(v))
1672 Возвращает std::make_pair( out_edge_iterator(first, u), out_edge_iterator(last, u))
```

<a id="sym-1660387"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1677 · function

```
Config::degree_size_type boost::in_degree(typename Config::vertex_descriptor u,const directed_edges_helper<Config> & g_)
```

AST · строки 1677–1685

```
1681 Операция — typedef typename Config::graph_type Graph;
1682 Объявляет — const Graph& cg = static_cast< const Graph& >(g_);
1683 Объявляет — Graph& g = const_cast< Graph& >(cg);
1684 Возвращает in_edge_list(g, u).size()
```

<a id="sym-1660388"></a>

## boost::detail::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1692 · function

```
boost::property_map<typename Config::graph_type,Property>::type boost::detail::get_dispatch(adj_list_helper<Config,Base> &,Property p,boost::edge_property_tag)
```

AST · строки 1692–1698

```
1695 Операция — typedef typename Config::graph_type Graph;
1696 Операция — typedef typename boost::property_map< Graph, Property >::type PA;
1697 Возвращает PA(p)
```

<a id="sym-1660389"></a>

## boost::detail::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1702 · function

```
boost::property_map<typename Config::graph_type,Property>::const_type boost::detail::get_dispatch(const adj_list_helper<Config,Base> &,Property p,boost::edge_property_tag)
```

AST · строки 1702–1708

```
1705 Операция — typedef typename Config::graph_type Graph;
1706 Операция — typedef typename boost::property_map< Graph, Property >::const_type PA;
1707 Возвращает PA(p)
```

<a id="sym-1660390"></a>

## boost::detail::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1713 · function

```
boost::property_map<typename Config::graph_type,Property>::type boost::detail::get_dispatch(adj_list_helper<Config,Base> & g,Property p,boost::vertex_property_tag)
```

AST · строки 1713–1719

```
1716 Операция — typedef typename Config::graph_type Graph;
1717 Операция — typedef typename boost::property_map< Graph, Property >::type PA;
1718 Возвращает PA(&static_cast< Graph& >(g), p)
```

<a id="sym-1660391"></a>

## boost::detail::get_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1723 · function

```
boost::property_map<typename Config::graph_type,Property>::const_type boost::detail::get_dispatch(const adj_list_helper<Config,Base> & g,Property p,boost::vertex_property_tag)
```

AST · строки 1723–1730

```
1726 Операция — typedef typename Config::graph_type Graph;
1727 Операция — typedef typename boost::property_map< Graph, Property >::const_type PA;
1728 Объявляет — const Graph& cg = static_cast< const Graph& >(g);
1729 Возвращает PA(&cg, p)
```

<a id="sym-1660392"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1738 · function

```
boost::property_map<typename Config::graph_type,Property>::type boost::get(Property p,adj_list_helper<Config,Base> & g)
```

AST · строки 1738–1743

```
1740 Операция — typedef typename detail::property_kind_from_graph< adj_list_helper< Config, Base >, Property >::type Kind;
1742 Возвращает detail::get_dispatch(g, p, Kind())
```

<a id="sym-1660393"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1747 · function

```
boost::property_map<typename Config::graph_type,Property>::const_type boost::get(Property p,const adj_list_helper<Config,Base> & g)
```

AST · строки 1747–1752

```
1749 Операция — typedef typename detail::property_kind_from_graph< adj_list_helper< Config, Base >, Property >::type Kind;
1751 Возвращает detail::get_dispatch(g, p, Kind())
```

<a id="sym-1660394"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1757 · function

```
boost::property_traits<typename boost::property_map<typename Config::graph_type,Property>::type>::reference boost::get(Property p,adj_list_helper<Config,Base> & g,const Key & key)
```

AST · строки 1757–1760

```
1759 Возвращает get(get(p, g), key)
```

<a id="sym-1660395"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1765 · function

```
boost::property_traits<typename boost::property_map<typename Config::graph_type,Property>::const_type>::reference boost::get(Property p,const adj_list_helper<Config,Base> & g,const Key & key)
```

AST · строки 1765–1768

```
1767 Возвращает get(get(p, g), key)
```

<a id="sym-1660396"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1771 · function

```
void boost::put(Property p,adj_list_helper<Config,Base> & g,const Key & key,const Value & value)
```

AST · строки 1771–1778

```
1774 Операция — typedef typename Config::graph_type Graph;
1775 Операция — typedef typename boost::property_map< Graph, Property >::type Map;
1776 Объявляет — Map pmap = get(p, static_cast< Graph& >(g));
1777 Вызывает put(pmap, key, value)
```

<a id="sym-1660397"></a>

## boost::adj_list_impl::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1808 · function

```
vertex_descriptor boost::adj_list_impl::null_vertex()
```

AST · строки 1808–1808

```
1808 Возвращает 0
```

<a id="sym-1660398"></a>

## boost::adj_list_impl::adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1810 · function

```
boost::adj_list_impl::adj_list_impl()
```

AST · строки 1810–1810

```
1810 Пустое тело функции.
```

<a id="sym-1660399"></a>

## boost::adj_list_impl::adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1812 · function

```
boost::adj_list_impl::adj_list_impl(const adj_list_impl & x)
```

Передаёт управление copy_impl с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 1812–1812

```
1812 Вызывает copy_impl(x)
```

<a id="sym-1660400"></a>

## boost::adj_list_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1813 · function

```
adj_list_impl & boost::adj_list_impl::operator =(const adj_list_impl & x)
```

Границы Ctags · строки 1813–1818

```
1815 Вызывает this->clear()
1816 Вызывает copy_impl(x)
1817 Возвращает *this
```

<a id="sym-1660401"></a>

## boost::adj_list_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1819 · function

```
void boost::adj_list_impl::clear()
```

AST · строки 1819–1826

```
1821 Цикл — for (typename StoredVertexList::iterator i = m_vertices.begin(); i != m_vertices.end(); ++i)
1823   Операция — delete (stored_vertex*)*i
1824 Вызывает m_vertices.clear()
1825 Вызывает m_edges.clear()
```

<a id="sym-1660402"></a>

## boost::adj_list_impl::adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1827 · function

```
boost::adj_list_impl::adj_list_impl(vertices_size_type num_vertices)
```

AST · строки 1827–1831

```
1829 Цикл — for (vertices_size_type i = 0; i < num_vertices; ++i)
1830   Вызывает add_vertex(static_cast< Derived& >(*this))
```

<a id="sym-1660403"></a>

## boost::adj_list_impl::adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1833 · function

```
boost::adj_list_impl::adj_list_impl(vertices_size_type num_vertices,EdgeIterator first,EdgeIterator last)
```

AST · строки 1833–1846

```
1836 Объявляет — vertex_descriptor* v = new vertex_descriptor[num_vertices];
1837 Цикл — for (vertices_size_type i = 0; i < num_vertices; ++i)
1838   Записывает в v[i] значение add_vertex(static_cast< Derived& >(*this))
1840 Цикл с условием — while (first != last)
1842   Вызывает add_edge(v[(*first).first], v[(*first).second], *this)
1843   Операция — ++first
1845 Операция — delete[] v
```

<a id="sym-1660404"></a>

## boost::adj_list_impl::adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1848 · function

```
boost::adj_list_impl::adj_list_impl(vertices_size_type num_vertices,EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter)
```

AST · строки 1848–1862

```
1851 Объявляет — vertex_descriptor* v = new vertex_descriptor[num_vertices];
1852 Цикл — for (vertices_size_type i = 0; i < num_vertices; ++i)
1853   Записывает в v[i] значение add_vertex(static_cast< Derived& >(*this))
1855 Цикл с условием — while (first != last)
1857   Вызывает add_edge(v[(*first).first], v[(*first).second], *ep_iter, *this)
1858   Операция — ++first
1859   Операция — ++ep_iter
1861 Операция — delete[] v
```

<a id="sym-1660405"></a>

## boost::adj_list_impl::~adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1863 · function

```
boost::adj_list_impl::~adj_list_impl()
```

AST · строки 1863–1868

```
1865 Цикл — for (typename StoredVertexList::iterator i = m_vertices.begin(); i != m_vertices.end(); ++i)
1867   Операция — delete (stored_vertex*)*i
```

<a id="sym-1660406"></a>

## boost::adj_list_impl::out_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1870 · function

```
OutEdgeList & boost::adj_list_impl::out_edge_list(vertex_descriptor v)
```

Границы Ctags · строки 1870–1874

```
1872 Объявляет — stored_vertex* sv = (stored_vertex*)v;
1873 Возвращает sv->m_out_edges
```

<a id="sym-1660407"></a>

## boost::adj_list_impl::out_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1875 · function

```
const OutEdgeList & boost::adj_list_impl::out_edge_list(vertex_descriptor v) const
```

Границы Ctags · строки 1875–1879

```
1877 Объявляет — stored_vertex* sv = (stored_vertex*)v;
1878 Возвращает sv->m_out_edges
```

<a id="sym-1660408"></a>

## boost::adj_list_impl::vertex_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1880 · function

```
StoredVertexList & boost::adj_list_impl::vertex_set()
```

Границы Ctags · строки 1880–1880

```
1880 Возвращает m_vertices
```

<a id="sym-1660409"></a>

## boost::adj_list_impl::vertex_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1881 · function

```
const StoredVertexList & boost::adj_list_impl::vertex_set() const
```

Границы Ctags · строки 1881–1881

```
1881 Возвращает m_vertices
```

<a id="sym-1660410"></a>

## boost::adj_list_impl::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1883 · function

```
void boost::adj_list_impl::copy_impl(const adj_list_impl & x_)
```

AST · строки 1883–1913

```
1885 Объявляет — const Derived& x = static_cast< const Derived& >(x_);
1889 Объявляет — std::map< stored_vertex*, stored_vertex* > vertex_map;
1893 Объявляет — vertex_iterator vi, vi_end;
1894 Цикл — for (boost::tie(vi, vi_end) = vertices(x); vi != vi_end; ++vi)
1896   Объявляет — stored_vertex* v = (stored_vertex*)add_vertex(*this);
1897   Записывает в v->m_property значение ((stored_vertex*)*vi)->m_property
1898   Записывает в vertex_map[(stored_vertex*)*vi] значение v
1902 Объявляет — edge_iterator ei, ei_end;
1903 Цикл — for (boost::tie(ei, ei_end) = edges(x); ei != ei_end; ++ei)
1905   Объявляет — edge_descriptor e;
1906   Объявляет — bool inserted;
1907   Объявляет — vertex_descriptor s = source(*ei, x), t = target(*ei, x);
1908   Записывает в boost::tie(e, inserted) значение add_edge(vertex_map[(stored_vertex*)s], vertex_map[(stored_vertex*)t], *this)
1910   Записывает в *((edge_property_type*)e.m_eproperty) значение *((edge_property_type*)(*ei).m_eproperty)
```

<a id="sym-1660411"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1921 · function

```
Config::vertex_descriptor boost::add_vertex(adj_list_impl<Derived,Config,Base> & g_)
```

AST · строки 1921–1933

```
1924 Объявляет — Derived& g = static_cast< Derived& >(g_);
1925 Операция — typedef typename Config::stored_vertex stored_vertex;
1926 Объявляет — stored_vertex* v = new stored_vertex;
1927 Объявляет — typename Config::StoredVertexList::iterator pos;
1928 Объявляет — bool inserted;
1929 Записывает в boost::tie(pos, inserted) значение boost::graph_detail::push(g.m_vertices, v)
1930 Записывает в v->m_position значение pos
1931 Вызывает g.added_vertex(v)
1932 Возвращает v
```

<a id="sym-1660412"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1936 · function

```
Config::vertex_descriptor boost::add_vertex(const typename Config::vertex_property_type & p,adj_list_impl<Derived,Config,Base> & g_)
```

AST · строки 1936–1954

```
1940 Операция — typedef typename Config::vertex_descriptor vertex_descriptor;
1941 Объявляет — Derived& g = static_cast< Derived& >(g_);
1942 Если (optional< vertex_descriptor > v = g.vertex_by_property(get_property_value(p, vertex_bundle)))
1944   Возвращает *v
1946 Операция — typedef typename Config::stored_vertex stored_vertex;
1947 Объявляет — stored_vertex* v = new stored_vertex(p);
1948 Объявляет — typename Config::StoredVertexList::iterator pos;
1949 Объявляет — bool inserted;
1950 Записывает в boost::tie(pos, inserted) значение boost::graph_detail::push(g.m_vertices, v)
1951 Записывает в v->m_position значение pos
1952 Вызывает g.added_vertex(v)
1953 Возвращает v
```

<a id="sym-1660413"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1957 · function

```
void boost::remove_vertex(typename Config::vertex_descriptor u,adj_list_impl<Derived,Config,Base> & g_)
```

AST · строки 1957–1967

```
1960 Операция — typedef typename Config::stored_vertex stored_vertex;
1961 Объявляет — Derived& g = static_cast< Derived& >(g_);
1962 Вызывает g.removing_vertex( u, boost::graph_detail::iterator_stability(g_.m_vertices))
1964 Объявляет — stored_vertex* su = (stored_vertex*)u;
1965 Вызывает g.m_vertices.erase(su->m_position)
1966 Операция — delete su
```

<a id="sym-1660414"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1970 · function

```
Config::vertex_descriptor boost::vertex(typename Config::vertices_size_type n,const adj_list_impl<Derived,Config,Base> & g_)
```

AST · строки 1970–1979

```
1974 Объявляет — const Derived& g = static_cast< const Derived& >(g_);
1975 Объявляет — typename Config::vertex_iterator i = vertices(g).first;
1976 Цикл с условием — while (n--)
1977   Операция — ++i
1978 Возвращает *i
```

<a id="sym-1660415"></a>

## boost::detail::remove_vertex_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 1988 · function

```
void boost::detail::remove_vertex_dispatch(Graph & g,vertex_descriptor u,boost::directed_tag)
```

AST · строки 1988–2000

```
1991 Операция — typedef typename Graph::edge_parallel_category edge_parallel_category;
1992 Вызывает g.m_vertices.erase(g.m_vertices.begin() + u)
1993 Объявляет — vertex_descriptor V = num_vertices(g);
1994 Если (u != V)
1996   Цикл — for (vertex_descriptor v = 0; v < V; ++v)
1997     Вызывает reindex_edge_list( g.out_edge_list(v), u, edge_parallel_category())
```

<a id="sym-1660416"></a>

## boost::detail::remove_vertex_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2003 · function

```
void boost::detail::remove_vertex_dispatch(Graph & g,vertex_descriptor u,boost::undirected_tag)
```

AST · строки 2003–2024

```
2006 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
2007 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
2009 Операция — typedef typename Graph::edge_parallel_category edge_parallel_category;
2010 Вызывает g.m_vertices.erase(g.m_vertices.begin() + u)
2011 Объявляет — vertex_descriptor V = num_vertices(g);
2012 Цикл — for (vertex_descriptor v = 0; v < V; ++v)
2013   Вызывает reindex_edge_list(g.out_edge_list(v), u, edge_parallel_category())
2014 Операция — typedef typename Graph::EdgeContainer Container;
2015 Операция — typedef typename Container::iterator Iter;
2016 Объявляет — Iter ei = g.m_edges.begin(), ei_end = g.m_edges.end();
2017 Цикл — for (; ei != ei_end; ++ei)
2019   Если (ei->m_source > u)
2020     Операция — --ei->m_source
2021   Если (ei->m_target > u)
2022     Операция — --ei->m_target
```

<a id="sym-1660417"></a>

## boost::detail::remove_vertex_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2026 · function

```
void boost::detail::remove_vertex_dispatch(Graph & g,vertex_descriptor u,boost::bidirectional_tag)
```

AST · строки 2026–2056

```
2029 Операция — typedef typename Graph::global_edgelist_selector EdgeListS;
2030 Вызывает BOOST_STATIC_ASSERT((!is_same< EdgeListS, vecS >::value))
2032 Операция — typedef typename Graph::edge_parallel_category edge_parallel_category;
2033 Вызывает g.m_vertices.erase(g.m_vertices.begin() + u)
2034 Объявляет — vertex_descriptor V = num_vertices(g);
2035 Объявляет — vertex_descriptor v;
2036 Если (u != V)
2038   Цикл — for (v = 0; v < V; ++v)
2039     Вызывает reindex_edge_list( g.out_edge_list(v), u, edge_parallel_category())
2041   Цикл — for (v = 0; v < V; ++v)
2042     Вызывает reindex_edge_list( in_edge_list(g, v), u, edge_parallel_category())
2045   Операция — typedef typename Graph::EdgeContainer Container;
2046   Операция — typedef typename Container::iterator Iter;
2047   Объявляет — Iter ei = g.m_edges.begin(), ei_end = g.m_edges.end();
2048   Цикл — for (; ei != ei_end; ++ei)
2050     Если (ei->m_source > u)
2051       Операция — --ei->m_source
2052     Если (ei->m_target > u)
2053       Операция — --ei->m_target
```

<a id="sym-1660418"></a>

## boost::detail::reindex_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2059 · function

```
void boost::detail::reindex_edge_list(EdgeList & el,vertex_descriptor u,boost::allow_parallel_edge_tag)
```

AST · строки 2059–2066

```
2062 Объявляет — typename EdgeList::iterator ei = el.begin(), e_end = el.end();
2063 Цикл — for (; ei != e_end; ++ei)
2064   Если ((*ei).get_target() > u)
2065     Операция — --(*ei).get_target()
```

<a id="sym-1660419"></a>

## boost::detail::reindex_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2069 · function

```
void boost::detail::reindex_edge_list(EdgeList & el,vertex_descriptor u,boost::disallow_parallel_edge_tag)
```

AST · строки 2069–2087

```
2072 Объявляет — typename EdgeList::iterator ei = el.begin(), e_end = el.end();
2073 Цикл с условием — while (ei != e_end)
2075   Если (ei->get_target() > u)
2077     Объявляет — typename EdgeList::value_type ce = *ei;
2078     Операция — ++ei
2079     Вызывает el.erase(ce)
2080     Операция — --ce.get_target()
2081     Вызывает el.insert(ce)
2083   Иначе
2084     Операция — ++ei
```

<a id="sym-1660420"></a>

## boost::vec_adj_list_impl::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2116 · function

```
vertex_descriptor boost::vec_adj_list_impl::null_vertex()
```

AST · строки 2116–2119

```
2118 Возвращает (std::numeric_limits< vertex_descriptor >::max)()
```

<a id="sym-1660421"></a>

## boost::vec_adj_list_impl::vec_adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2121 · function

```
boost::vec_adj_list_impl::vec_adj_list_impl()
```

AST · строки 2121–2121

```
2121 Пустое тело функции.
```

<a id="sym-1660422"></a>

## boost::vec_adj_list_impl::vec_adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2123 · function

```
boost::vec_adj_list_impl::vec_adj_list_impl(const vec_adj_list_impl & x)
```

Передаёт управление copy_impl с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 2123–2123

```
2123 Вызывает copy_impl(x)
```

<a id="sym-1660423"></a>

## boost::vec_adj_list_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2124 · function

```
vec_adj_list_impl & boost::vec_adj_list_impl::operator =(const vec_adj_list_impl & x)
```

Границы Ctags · строки 2124–2129

```
2126 Вызывает this->clear()
2127 Вызывает copy_impl(x)
2128 Возвращает *this
```

<a id="sym-1660424"></a>

## boost::vec_adj_list_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2130 · function

```
void boost::vec_adj_list_impl::clear()
```

AST · строки 2130–2134

```
2132 Вызывает m_vertices.clear()
2133 Вызывает m_edges.clear()
```

<a id="sym-1660425"></a>

## boost::vec_adj_list_impl::vec_adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2136 · function

```
boost::vec_adj_list_impl::vec_adj_list_impl(vertices_size_type _num_vertices)
```

AST · строки 2136–2139

```
2137 Инициализирует — : m_vertices(_num_vertices)
2138 Пустое тело функции.
```

<a id="sym-1660426"></a>

## boost::vec_adj_list_impl::vec_adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2142 · function

```
boost::vec_adj_list_impl::vec_adj_list_impl(vertices_size_type num_vertices,EdgeIterator first,EdgeIterator last)
```

AST · строки 2142–2152

```
2144 Инициализирует — : m_vertices(num_vertices)
2146 Цикл с условием — while (first != last)
2148   Вызывает add_edge( (*first).first, (*first).second, static_cast< Graph& >(*this))
2150   Операция — ++first
```

<a id="sym-1660427"></a>

## boost::vec_adj_list_impl::vec_adj_list_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2154 · function

```
boost::vec_adj_list_impl::vec_adj_list_impl(vertices_size_type num_vertices,EdgeIterator first,EdgeIterator last,EdgePropertyIterator ep_iter)
```

AST · строки 2154–2165

```
2156 Инициализирует — : m_vertices(num_vertices)
2158 Цикл с условием — while (first != last)
2160   Вызывает add_edge((*first).first, (*first).second, *ep_iter, static_cast< Graph& >(*this))
2162   Операция — ++first
2163   Операция — ++ep_iter
```

<a id="sym-1660428"></a>

## boost::vec_adj_list_impl::vertex_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2168 · function

```
boost::integer_range<vertex_descriptor> boost::vec_adj_list_impl::vertex_set() const
```

AST · строки 2168–2171

```
2170 Возвращает boost::integer_range< vertex_descriptor >(0, m_vertices.size())
```

<a id="sym-1660429"></a>

## boost::vec_adj_list_impl::out_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2172 · function

```
OutEdgeList & boost::vec_adj_list_impl::out_edge_list(vertex_descriptor v)
```

Границы Ctags · строки 2172–2175

```
2174 Возвращает m_vertices[v].m_out_edges
```

<a id="sym-1660430"></a>

## boost::vec_adj_list_impl::out_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2176 · function

```
const OutEdgeList & boost::vec_adj_list_impl::out_edge_list(vertex_descriptor v) const
```

Границы Ctags · строки 2176–2179

```
2178 Возвращает m_vertices[v].m_out_edges
```

<a id="sym-1660431"></a>

## boost::vec_adj_list_impl::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2180 · function

```
void boost::vec_adj_list_impl::copy_impl(const vec_adj_list_impl & x_)
```

AST с фрагментами · строки 2180–2206

```
2182 Объявляет — const Graph& x = static_cast< const Graph& >(x_);
2185 Цикл — for (vertices_size_type i = 0; i < num_vertices(x); ++i)
2187   Объявляет — vertex_descriptor v = add_vertex(*this);
2188   Записывает в m_vertices[v].m_property значение x.m_vertices[i].m_property
2192 Ветка препроцессора — #ifdef BOOST_NO_CXX17_STRUCTURED_BINDINGS
2193   Объявляет — edge_iterator ei, ei_end;
2194   Цикл — for (boost::tie(ei, ei_end) = edges(x); ei != ei_end; ++ei) #else // Silences -Wmaybe-uninitialized in adj_list_edge_iterator::operator++().
2196     Цикл — for (auto [ei, ei_end] = edges(x); ei != ei_end; ++ei)
2196       Операция — 
2199 Объявляет — edge_descriptor e;
2200 Объявляет — bool inserted;
2201 Записывает в boost::tie(e, inserted) значение add_edge(source(*ei, x), target(*ei, x), *this)
2203 Записывает в *((edge_property_type*)e.m_eproperty) значение *((edge_property_type*)(*ei).m_eproperty)
```

<a id="sym-1660432"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2213 · function

```
C::InEdgeList & boost::in_edge_list(vec_adj_list_impl<G,C,B> & g,typename C::vertex_descriptor v)
```

Границы Ctags · строки 2213–2217

```
2216 Возвращает g.m_vertices[v].m_in_edges
```

<a id="sym-1660433"></a>

## boost::in_edge_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2219 · function

```
const typename C::InEdgeList & boost::in_edge_list(const vec_adj_list_impl<G,C,B> & g,typename C::vertex_descriptor v)
```

Границы Ctags · строки 2219–2223

```
2222 Возвращает g.m_vertices[v].m_in_edges
```

<a id="sym-1660434"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2227 · function

```
Config::vertex_descriptor boost::add_vertex(vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST · строки 2227–2235

```
2230 Объявляет — Graph& g = static_cast< Graph& >(g_);
2231 Объявляет — auto const added_descriptor = g.m_vertices.size();
2232 Вызывает g.m_vertices.emplace_back()
2233 Вызывает g.added_vertex(added_descriptor)
2234 Возвращает added_descriptor
```

<a id="sym-1660435"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2238 · function

```
Config::vertex_descriptor boost::add_vertex(const typename Config::vertex_property_type & p,vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST · строки 2238–2251

```
2242 Операция — typedef typename Config::vertex_descriptor vertex_descriptor;
2243 Объявляет — Graph& g = static_cast< Graph& >(g_);
2244 Если (optional< vertex_descriptor > v = g.vertex_by_property(get_property_value(p, vertex_bundle)))
2246   Возвращает *v
2247 Объявляет — auto const added_descriptor = g.m_vertices.size();
2248 Вызывает g.m_vertices.emplace_back(p)
2249 Вызывает g.added_vertex(added_descriptor)
2250 Возвращает added_descriptor
```

<a id="sym-1660436"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2257 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,const typename Config::edge_property_type & p,vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST с фрагментами · строки 2257–2269

```
2262 Вызывает BOOST_USING_STD_MAX()
2263 Объявляет — typename Config::vertex_descriptor x = max BOOST_PREVENT_MACRO_SUBSTITUTION(u, v);
2265 Если (x >= num_vertices(g_))
2266   Вызывает g_.m_vertices.resize(x + 1)
2267 Объявляет — adj_list_helper< Config, Base >& g = g_;
2268 Возвращает add_edge(u, v, p, g)
```

<a id="sym-1660437"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2271 · function

```
std::pair<typename Config::edge_descriptor,bool> boost::add_edge(typename Config::vertex_descriptor u,typename Config::vertex_descriptor v,vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST · строки 2271–2277

```
2275 Объявляет — typename Config::edge_property_type p;
2276 Возвращает add_edge(u, v, p, g_)
```

<a id="sym-1660438"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2281 · function

```
void boost::remove_vertex(typename Config::vertex_descriptor v,vec_adj_list_impl<Graph,Config,Base> & g_)
```

AST · строки 2281–2289

```
2284 Операция — typedef typename Config::directed_category Cat;
2285 Объявляет — Graph& g = static_cast< Graph& >(g_);
2286 Вызывает g.removing_vertex( v, boost::graph_detail::iterator_stability(g_.m_vertices))
2288 Вызывает detail::remove_vertex_dispatch(g, v, Cat())
```

<a id="sym-1660439"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2292 · function

```
Config::vertex_descriptor boost::vertex(typename Config::vertices_size_type n,const vec_adj_list_impl<Graph,Config,Base> &)
```

AST · строки 2292–2297

```
2296 Возвращает n
```

<a id="sym-1660440"></a>

## boost::detail::adj_list_gen::config::seq_stored_vertex::seq_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2432 · function

```
boost::detail::adj_list_gen::config::seq_stored_vertex::seq_stored_vertex()
```

AST · строки 2432–2432

```
2432 Пустое тело функции.
```

<a id="sym-1660441"></a>

## boost::detail::adj_list_gen::config::seq_stored_vertex::seq_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2433 · function

```
boost::detail::adj_list_gen::config::seq_stored_vertex::seq_stored_vertex(const VertexProperty & p)
```

AST · строки 2433–2433

```
2433 Инициализирует — : m_property(p)
2433 Пустое тело функции.
```

<a id="sym-1660442"></a>

## boost::detail::adj_list_gen::config::bidir_seq_stored_vertex::bidir_seq_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2440 · function

```
boost::detail::adj_list_gen::config::bidir_seq_stored_vertex::bidir_seq_stored_vertex()
```

AST · строки 2440–2440

```
2440 Пустое тело функции.
```

<a id="sym-1660443"></a>

## boost::detail::adj_list_gen::config::bidir_seq_stored_vertex::bidir_seq_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2441 · function

```
boost::detail::adj_list_gen::config::bidir_seq_stored_vertex::bidir_seq_stored_vertex(const VertexProperty & p)
```

AST · строки 2441–2443

```
2441 Инициализирует — : m_property(p)
2442 Пустое тело функции.
```

<a id="sym-1660444"></a>

## boost::detail::adj_list_gen::config::rand_stored_vertex::rand_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2451 · function

```
boost::detail::adj_list_gen::config::rand_stored_vertex::rand_stored_vertex()
```

AST · строки 2451–2451

```
2451 Пустое тело функции.
```

<a id="sym-1660445"></a>

## boost::detail::adj_list_gen::config::rand_stored_vertex::rand_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2452 · function

```
boost::detail::adj_list_gen::config::rand_stored_vertex::rand_stored_vertex(const VertexProperty & p)
```

AST · строки 2452–2452

```
2452 Инициализирует — : m_property(p)
2452 Пустое тело функции.
```

<a id="sym-1660446"></a>

## boost::detail::adj_list_gen::config::bidir_rand_stored_vertex::bidir_rand_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2458 · function

```
boost::detail::adj_list_gen::config::bidir_rand_stored_vertex::bidir_rand_stored_vertex()
```

AST · строки 2458–2458

```
2458 Пустое тело функции.
```

<a id="sym-1660447"></a>

## boost::detail::adj_list_gen::config::bidir_rand_stored_vertex::bidir_rand_stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2459 · function

```
boost::detail::adj_list_gen::config::bidir_rand_stored_vertex::bidir_rand_stored_vertex(const VertexProperty & p)
```

AST · строки 2459–2462

```
2460 Инициализирует — : m_property(p)
2461 Пустое тело функции.
```

<a id="sym-1660448"></a>

## boost::detail::adj_list_gen::config::stored_vertex::stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2474 · function

```
boost::detail::adj_list_gen::config::stored_vertex::stored_vertex()
```

AST · строки 2474–2474

```
2474 Пустое тело функции.
```

<a id="sym-1660449"></a>

## boost::detail::adj_list_gen::config::stored_vertex::stored_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2475 · function

```
boost::detail::adj_list_gen::config::stored_vertex::stored_vertex(const VertexProperty & p)
```

AST · строки 2475–2475

```
2475 Инициализирует — : StoredVertex(p)
2475 Пустое тело функции.
```

<a id="sym-1660450"></a>

## boost::adj_list_vertex_property_map::adj_list_vertex_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2510 · function

```
boost::adj_list_vertex_property_map::adj_list_vertex_property_map(const Graph * =0,Tag tag=Tag ())
```

AST · строки 2510–2513

```
2511 Инициализирует — : m_tag(tag)
2512 Пустое тело функции.
```

<a id="sym-1660451"></a>

## boost::adj_list_vertex_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2514 · function

```
Reference boost::adj_list_vertex_property_map::operator [](key_type v) const
```

AST · строки 2514–2518

```
2516 Объявляет — StoredVertex* sv = (StoredVertex*)v;
2517 Возвращает get_property_value(sv->m_property, m_tag)
```

<a id="sym-1660452"></a>

## boost::adj_list_vertex_property_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2519 · function

```
Reference boost::adj_list_vertex_property_map::operator ()(key_type v) const
```

AST с фрагментами · строки 2519–2522

```
2521 Возвращает this->operator[](v)
```

<a id="sym-1660453"></a>

## boost::adj_list_vertex_all_properties_map::adj_list_vertex_all_properties_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2536 · function

```
boost::adj_list_vertex_all_properties_map::adj_list_vertex_all_properties_map(const Graph * =0,vertex_all_t=vertex_all_t ())
```

AST · строки 2536–2539

```
2538 Пустое тело функции.
```

<a id="sym-1660454"></a>

## boost::adj_list_vertex_all_properties_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2540 · function

```
PropRef boost::adj_list_vertex_all_properties_map::operator [](key_type v) const
```

AST · строки 2540–2544

```
2542 Объявляет — StoredVertex* sv = (StoredVertex*)v;
2543 Возвращает sv->m_property
```

<a id="sym-1660455"></a>

## boost::adj_list_vertex_all_properties_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2545 · function

```
PropRef boost::adj_list_vertex_all_properties_map::operator ()(key_type v) const
```

AST с фрагментами · строки 2545–2545

```
2545 Возвращает this->operator[](v)
```

<a id="sym-1660456"></a>

## boost::vec_adj_list_vertex_property_map::vec_adj_list_vertex_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2559 · function

```
boost::vec_adj_list_vertex_property_map::vec_adj_list_vertex_property_map(GraphPtr g=0,Tag tag=Tag ())
```

AST · строки 2559–2562

```
2560 Инициализирует — : m_g(g), m_tag(tag)
2561 Пустое тело функции.
```

<a id="sym-1660457"></a>

## boost::vec_adj_list_vertex_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2563 · function

```
Reference boost::vec_adj_list_vertex_property_map::operator [](key_type v) const
```

Возвращает результат get_property_value с аргументами m_g->m_vertices[v].m_property, m_tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2563–2566

```
2565 Возвращает get_property_value(m_g->m_vertices[v].m_property, m_tag)
```

<a id="sym-1660458"></a>

## boost::vec_adj_list_vertex_property_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2567 · function

```
Reference boost::vec_adj_list_vertex_property_map::operator ()(key_type v) const
```

AST с фрагментами · строки 2567–2570

```
2569 Возвращает this->operator[](v)
```

<a id="sym-1660459"></a>

## boost::vec_adj_list_vertex_all_properties_map::vec_adj_list_vertex_all_properties_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2585 · function

```
boost::vec_adj_list_vertex_all_properties_map::vec_adj_list_vertex_all_properties_map(GraphPtr g=0,vertex_all_t=vertex_all_t ())
```

AST · строки 2585–2589

```
2587 Инициализирует — : m_g(g)
2588 Пустое тело функции.
```

<a id="sym-1660460"></a>

## boost::vec_adj_list_vertex_all_properties_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2590 · function

```
PropertyRef boost::vec_adj_list_vertex_all_properties_map::operator [](key_type v) const
```

AST · строки 2590–2593

```
2592 Возвращает m_g->m_vertices[v].m_property
```

<a id="sym-1660461"></a>

## boost::vec_adj_list_vertex_all_properties_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2594 · function

```
PropertyRef boost::vec_adj_list_vertex_all_properties_map::operator ()(key_type v) const
```

AST с фрагментами · строки 2594–2597

```
2596 Возвращает this->operator[](v)
```

<a id="sym-1660462"></a>

## boost::vec_adj_list_vertex_id_map::vec_adj_list_vertex_id_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2639 · function

```
boost::vec_adj_list_vertex_id_map::vec_adj_list_vertex_id_map()
```

AST · строки 2639–2639

```
2639 Пустое тело функции.
```

<a id="sym-1660463"></a>

## boost::vec_adj_list_vertex_id_map::vec_adj_list_vertex_id_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2641 · function

```
boost::vec_adj_list_vertex_id_map::vec_adj_list_vertex_id_map(const Graph &,vertex_index_t)
```

AST · строки 2641–2643

```
2642 Пустое тело функции.
```

<a id="sym-1660464"></a>

## boost::vec_adj_list_vertex_id_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2644 · function

```
value_type boost::vec_adj_list_vertex_id_map::operator [](key_type v) const
```

AST · строки 2644–2644

```
2644 Возвращает v
```

<a id="sym-1660465"></a>

## boost::vec_adj_list_vertex_id_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2645 · function

```
value_type boost::vec_adj_list_vertex_id_map::operator ()(key_type v) const
```

AST · строки 2645–2645

```
2645 Возвращает v
```

<a id="sym-1660466"></a>

## boost::adj_list_edge_property_map::adj_list_edge_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2727 · function

```
boost::adj_list_edge_property_map::adj_list_edge_property_map(Tag tag=Tag ())
```

AST · строки 2727–2727

```
2727 Инициализирует — : tag(tag)
2727 Пустое тело функции.
```

<a id="sym-1660467"></a>

## boost::adj_list_edge_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2733 · function

```
Ref boost::adj_list_edge_property_map::operator [](key_type e) const
```

AST · строки 2733–2737

```
2735 Объявляет — Property& p = *(Property*)e.get_property();
2736 Возвращает get_property_value(p, tag)
```

<a id="sym-1660468"></a>

## boost::adj_list_edge_property_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2738 · function

```
Ref boost::adj_list_edge_property_map::operator ()(key_type e) const
```

AST с фрагментами · строки 2738–2738

```
2738 Возвращает this->operator[](e)
```

<a id="sym-1660469"></a>

## boost::adj_list_edge_all_properties_map::adj_list_edge_all_properties_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2748 · function

```
boost::adj_list_edge_all_properties_map::adj_list_edge_all_properties_map(edge_all_t=edge_all_t ())
```

AST · строки 2748–2748

```
2748 Пустое тело функции.
```

<a id="sym-1660470"></a>

## boost::adj_list_edge_all_properties_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2753 · function

```
PropRef boost::adj_list_edge_all_properties_map::operator [](key_type e) const
```

AST · строки 2753–2756

```
2755 Возвращает *(PropPtr)e.get_property()
```

<a id="sym-1660471"></a>

## boost::adj_list_edge_all_properties_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2757 · function

```
PropRef boost::adj_list_edge_all_properties_map::operator ()(key_type e) const
```

AST с фрагментами · строки 2757–2757

```
2757 Возвращает this->operator[](e)
```

<a id="sym-1660472"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2862 · function

```
std::size_t boost::hash::operator ()(const boost::detail::stored_edge<V> & e) const
```

AST · строки 2862–2865

```
2864 Возвращает hash< V >()(e.m_target)
```

<a id="sym-1660473"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2871 · function

```
std::size_t boost::hash::operator ()(const boost::detail::stored_edge_property<V,P> & e) const
```

AST · строки 2871–2875

```
2874 Возвращает hash< V >()(e.m_target)
```

<a id="sym-1660474"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/adjacency_list.hpp, строка 2881 · function

```
std::size_t boost::hash::operator ()(const boost::detail::stored_edge_iter<V,I,P> & e) const
```

AST · строки 2881–2885

```
2884 Возвращает hash< V >()(e.m_target)
```

<a id="sym-1660475"></a>

## boost::array_binary_tree_node::children_type::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 56 · function

```
boost::array_binary_tree_node::children_type::iterator::iterator()
```

AST · строки 56–56

```
56 Инициализирует — : i(0), n(0)
56 Пустое тело функции.
```

<a id="sym-1660476"></a>

## boost::array_binary_tree_node::children_type::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 57 · function

```
boost::array_binary_tree_node::children_type::iterator::iterator(const iterator & x)
```

AST · строки 57–60

```
58 Инициализирует — : r(x.r), i(x.i), n(x.n), id(x.id)
59 Пустое тело функции.
```

<a id="sym-1660477"></a>

## boost::array_binary_tree_node::children_type::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 61 · function

```
iterator & boost::array_binary_tree_node::children_type::iterator::operator =(const iterator & x)
```

Границы Ctags · строки 61–69

```
63 Записывает в r значение x.r
64 Записывает в i значение x.i
65 Записывает в n значение x.n
67 Записывает в id значение x.id
68 Возвращает *this
```

<a id="sym-1660478"></a>

## boost::array_binary_tree_node::children_type::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 70 · function

```
boost::array_binary_tree_node::children_type::iterator::iterator(rep_iterator rr,size_type ii,size_type nn,const ID & _id)
```

AST · строки 70–74

```
72 Инициализирует — : r(rr), i(ii), n(nn), id(_id)
73 Пустое тело функции.
```

<a id="sym-1660479"></a>

## boost::array_binary_tree_node::children_type::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 75 · function

```
array_binary_tree_node boost::array_binary_tree_node::children_type::iterator::operator *()
```

Возвращает результат ArrayBinaryTreeNode с аргументами r, i, n, id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ArrayBinaryTreeNode(r, i, n, id)
```

<a id="sym-1660480"></a>

## boost::array_binary_tree_node::children_type::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 79 · function

```
iterator & boost::array_binary_tree_node::children_type::iterator::operator ++()
```

Границы Ctags · строки 79–83

```
81 Операция — ++i
82 Возвращает *this
```

<a id="sym-1660481"></a>

## boost::array_binary_tree_node::children_type::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 84 · function

```
iterator boost::array_binary_tree_node::children_type::iterator::operator ++(int)
```

AST · строки 84–89

```
86 Объявляет — iterator t = *this;
87 Операция — ++(*this)
88 Возвращает t
```

<a id="sym-1660482"></a>

## boost::array_binary_tree_node::children_type::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 90 · function

```
iterator & boost::array_binary_tree_node::children_type::iterator::operator --()
```

Границы Ctags · строки 90–94

```
92 Операция — --i
93 Возвращает *this
```

<a id="sym-1660483"></a>

## boost::array_binary_tree_node::children_type::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 95 · function

```
iterator boost::array_binary_tree_node::children_type::iterator::operator --(int)
```

AST · строки 95–100

```
97 Объявляет — iterator t = *this;
98 Операция — --(*this)
99 Возвращает t
```

<a id="sym-1660484"></a>

## boost::array_binary_tree_node::children_type::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 101 · function

```
bool boost::array_binary_tree_node::children_type::iterator::operator ==(const iterator & x) const
```

Результат определяет оператор == для левого операнда i и правого операнда x.i.

AST · строки 101–101

```
101 Возвращает i == x.i
```

<a id="sym-1660485"></a>

## boost::array_binary_tree_node::children_type::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 102 · function

```
bool boost::array_binary_tree_node::children_type::iterator::operator !=(const iterator & x) const
```

AST · строки 102–105

```
104 Возвращает !(*this == x)
```

<a id="sym-1660486"></a>

## boost::array_binary_tree_node::children_type::children_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 111 · function

```
boost::array_binary_tree_node::children_type::children_type()
```

AST · строки 111–111

```
111 Инициализирует — : i(0), n(0)
111 Пустое тело функции.
```

<a id="sym-1660487"></a>

## boost::array_binary_tree_node::children_type::children_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 112 · function

```
boost::array_binary_tree_node::children_type::children_type(const children_type & x)
```

AST · строки 112–115

```
113 Инициализирует — : r(x.r), i(x.i), n(x.n), id(x.id)
114 Пустое тело функции.
```

<a id="sym-1660488"></a>

## boost::array_binary_tree_node::children_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 116 · function

```
children_type & boost::array_binary_tree_node::children_type::operator =(const children_type & x)
```

Границы Ctags · строки 116–124

```
118 Записывает в r значение x.r
119 Записывает в i значение x.i
120 Записывает в n значение x.n
122 Записывает в id значение x.id
123 Возвращает *this
```

<a id="sym-1660489"></a>

## boost::array_binary_tree_node::children_type::children_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 125 · function

```
boost::array_binary_tree_node::children_type::children_type(rep_iterator rr,size_type ii,size_type nn,const ID & _id)
```

AST · строки 125–129

```
127 Инициализирует — : r(rr), i(ii), n(nn), id(_id)
128 Пустое тело функции.
```

<a id="sym-1660490"></a>

## boost::array_binary_tree_node::children_type::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 130 · function

```
iterator boost::array_binary_tree_node::children_type::begin()
```

Возвращает результат iterator с аргументами r, 2 * i + 1, n, id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает iterator(r, 2 * i + 1, n, id)
```

<a id="sym-1660491"></a>

## boost::array_binary_tree_node::children_type::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 131 · function

```
iterator boost::array_binary_tree_node::children_type::end()
```

AST · строки 131–131

```
131 Возвращает iterator(r, 2 * i + 1 + size(), n, id)
```

<a id="sym-1660492"></a>

## boost::array_binary_tree_node::children_type::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 132 · function

```
size_type boost::array_binary_tree_node::children_type::size() const
```

AST · строки 132–143

```
134 Объявляет — size_type c = 2 * i + 1;
135 Объявляет — size_type s;
136 Если (c + 1 < n)
137   Записывает в s значение 2
138 Иначе
138   Если (c < n)
139     Записывает в s значение 1
140   Иначе
141     Записывает в s значение 0
142 Возвращает s
```

<a id="sym-1660493"></a>

## boost::array_binary_tree_node::array_binary_tree_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 149 · function

```
boost::array_binary_tree_node::array_binary_tree_node()
```

AST · строки 149–149

```
149 Инициализирует — : i(0), n(0)
149 Пустое тело функции.
```

<a id="sym-1660494"></a>

## boost::array_binary_tree_node::array_binary_tree_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 150 · function

```
boost::array_binary_tree_node::array_binary_tree_node(const array_binary_tree_node & x)
```

AST · строки 150–153

```
151 Инициализирует — : r(x.r), i(x.i), n(x.n), id(x.id)
152 Пустое тело функции.
```

<a id="sym-1660495"></a>

## boost::array_binary_tree_node::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 154 · function

```
ArrayBinaryTreeNode & boost::array_binary_tree_node::operator =(const ArrayBinaryTreeNode & x)
```

Границы Ctags · строки 154–162

```
156 Записывает в r значение x.r
157 Записывает в i значение x.i
158 Записывает в n значение x.n
160 Записывает в id значение x.id
161 Возвращает *this
```

<a id="sym-1660496"></a>

## boost::array_binary_tree_node::array_binary_tree_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 163 · function

```
boost::array_binary_tree_node::array_binary_tree_node(rep_iterator start,rep_iterator end,rep_iterator pos,const ID & _id)
```

AST · строки 163–167

```
165 Инициализирует — : r(start), i(pos - start), n(end - start), id(_id)
166 Пустое тело функции.
```

<a id="sym-1660497"></a>

## boost::array_binary_tree_node::array_binary_tree_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 168 · function

```
boost::array_binary_tree_node::array_binary_tree_node(rep_iterator rr,size_type ii,size_type nn,const ID & _id)
```

AST · строки 168–172

```
170 Инициализирует — : r(rr), i(ii), n(nn), id(_id)
171 Пустое тело функции.
```

<a id="sym-1660498"></a>

## boost::array_binary_tree_node::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 173 · function

```
value_type & boost::array_binary_tree_node::value()
```

Границы Ctags · строки 173–173

```
173 Возвращает *(r + i)
```

<a id="sym-1660499"></a>

## boost::array_binary_tree_node::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 174 · function

```
const value_type & boost::array_binary_tree_node::value() const
```

Границы Ctags · строки 174–174

```
174 Возвращает *(r + i)
```

<a id="sym-1660500"></a>

## boost::array_binary_tree_node::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 175 · function

```
ArrayBinaryTreeNode boost::array_binary_tree_node::parent() const
```

AST · строки 175–178

```
177 Возвращает ArrayBinaryTreeNode(r, (i - 1) / 2, n, id)
```

<a id="sym-1660501"></a>

## boost::array_binary_tree_node::has_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 179 · function

```
bool boost::array_binary_tree_node::has_parent() const
```

Результат определяет оператор != для левого операнда i и правого операнда 0.

AST · строки 179–179

```
179 Возвращает i != 0
```

<a id="sym-1660502"></a>

## boost::array_binary_tree_node::children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 180 · function

```
children_type boost::array_binary_tree_node::children()
```

Возвращает результат children_type с аргументами r, i, n, id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает children_type(r, i, n, id)
```

<a id="sym-1660503"></a>

## boost::array_binary_tree_node::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 190 · function

```
void boost::array_binary_tree_node::swap(ArrayBinaryTreeNode x,ExternalData & edata)
```

AST · строки 190–203

```
192 Объявляет — using boost::get;
194 Объявляет — value_type tmp = x.value();
197 Записывает в edata[get(id, tmp)] значение i
198 Записывает в edata[get(id, value())] значение x.i
200 Записывает в x.value() значение value()
201 Записывает в value() значение tmp
202 Записывает в i значение x.i
```

<a id="sym-1660504"></a>

## boost::array_binary_tree_node::children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 204 · function

```
const children_type boost::array_binary_tree_node::children() const
```

Возвращает результат children_type с аргументами r, i, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает children_type(r, i, n)
```

<a id="sym-1660505"></a>

## boost::array_binary_tree_node::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 208 · function

```
size_type boost::array_binary_tree_node::index() const
```

AST · строки 208–208

```
208 Возвращает i
```

<a id="sym-1660506"></a>

## boost::compare_array_node::compare_array_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 220 · function

```
boost::compare_array_node::compare_array_node(const Compare & x)
```

AST · строки 220–220

```
220 Инициализирует — : comp(x)
220 Пустое тело функции.
```

<a id="sym-1660507"></a>

## boost::compare_array_node::compare_array_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 221 · function

```
boost::compare_array_node::compare_array_node(const compare_array_node & x)
```

AST · строки 221–221

```
221 Инициализирует — : comp(x.comp)
221 Пустое тело функции.
```

<a id="sym-1660508"></a>

## boost::compare_array_node::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 224 · function

```
bool boost::compare_array_node::operator ()(const node_type & x,const node_type & y)
```

AST · строки 224–227

```
226 Возвращает comp(x.value(), y.value())
```

<a id="sym-1660509"></a>

## boost::compare_array_node::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/array_binary_tree.hpp, строка 230 · function

```
bool boost::compare_array_node::operator ()(const node_type & x,const node_type & y) const
```

AST · строки 230–233

```
232 Возвращает comp(x.value(), y.value())
```

<a id="sym-1660510"></a>

## boost::detail::residual_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/augment.hpp, строка 21 · function

```
filtered_graph<const Graph,is_residual_edge<ResCapMap>> boost::detail::residual_graph(const Graph & g,ResCapMap residual_capacity)
```

AST · строки 21–26

```
24 Возвращает filtered_graph< const Graph, is_residual_edge< ResCapMap > >( g, is_residual_edge< ResCapMap >(residual_capacity))
```

<a id="sym-1660511"></a>

## boost::detail::augment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/augment.hpp, строка 30 · function

```
void boost::detail::augment(const Graph & g,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,PredEdgeMap p,ResCapMap residual_capacity,RevEdgeMap reverse_edge)
```

AST с фрагментами · строки 30–61

```
35 Объявляет — typename graph_traits< Graph >::edge_descriptor e;
36 Объявляет — typename graph_traits< Graph >::vertex_descriptor u;
37 Операция — typedef typename property_traits< ResCapMap >::value_type FlowValue;
40 Объявляет — FlowValue delta = (std::numeric_limits< FlowValue >::max)();
41 Записывает в e значение get(p, sink)
42 Тело цикла — do
44   Вызывает BOOST_USING_STD_MIN()
45   Обновляет delta операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( delta, get(residual_capacity, e))
47   Записывает в u значение source(e, g)
48   Записывает в e значение get(p, u)
42 Условие продолжения — (u != src)
52 Записывает в e значение get(p, sink)
53 Тело цикла — do
55   Вызывает put(residual_capacity, e, get(residual_capacity, e) - delta)
56   Вызывает put(residual_capacity, get(reverse_edge, e), get(residual_capacity, get(reverse_edge, e)) + delta)
58   Записывает в u значение source(e, g)
59   Записывает в e значение get(p, u)
53 Условие продолжения — (u != src)
```

<a id="sym-1660512"></a>

## boost::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 67 · function

```
EdgeIndex boost::detail::get(const csr_edge_index_map<Vertex,EdgeIndex> &,const csr_edge_descriptor<Vertex,EdgeIndex> & key)
```

AST · строки 67–71

```
70 Возвращает key.idx
```

<a id="sym-1660513"></a>

## boost::detail::compressed_sparse_row_structure::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 97 · function

```
vertex_descriptor boost::detail::compressed_sparse_row_structure::null_vertex()
```

Возвращает результат vertex_descriptor с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает vertex_descriptor(-1)
```

<a id="sym-1660514"></a>

## boost::detail::compressed_sparse_row_structure::compressed_sparse_row_structure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 102 · function

```
boost::detail::compressed_sparse_row_structure::compressed_sparse_row_structure(Vertex numverts=0)
```

AST · строки 102–105

```
103 Инициализирует — : m_rowstart(numverts + 1, EdgeIndex(0)), m_column()
104 Пустое тело функции.
```

<a id="sym-1660515"></a>

## boost::detail::compressed_sparse_row_structure::assign_unsorted_multi_pass_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 112 · function

```
void boost::detail::compressed_sparse_row_structure::assign_unsorted_multi_pass_edges(MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred)
```

AST · строки 112–148

```
116 Вызывает m_rowstart.clear()
117 Вызывает m_rowstart.resize(numlocalverts + 1, 0)
118 Операция — typedef std::pair< vertices_size_type, vertices_size_type > edge_type;
120 Операция — typedef boost::transform_iterator< boost::graph::detail::project1st< edge_type >, MultiPassInputIterator > source_iterator;
124 Операция — typedef boost::transform_iterator< boost::graph::detail::project2nd< edge_type >, MultiPassInputIterator > target_iterator;
128 Объявляет — source_iterator sources_begin( edge_begin, boost::graph::detail::project1st< edge_type >());
130 Объявляет — source_iterator sources_end( edge_end, boost::graph::detail::project1st< edge_type >());
132 Объявляет — target_iterator targets_begin( edge_begin, boost::graph::detail::project2nd< edge_type >());
134 Объявляет — target_iterator targets_end( edge_end, boost::graph::detail::project2nd< edge_type >());
137 Вызывает boost::graph::detail::count_starts(sources_begin, sources_end, m_rowstart.begin(), numlocalverts, source_pred, boost::make_property_map_function(global_to_local))
141 Вызывает m_column.resize(m_rowstart.back())
142 Вызывает inherited_edge_properties::resize(m_rowstart.back())
144 Вызывает boost::graph::detail::histogram_sort(sources_begin, sources_end, m_rowstart.begin(), numlocalverts, targets_begin, m_column.begin(), source_pred, boost::make_property_map_function(global_to_local))
```

<a id="sym-1660516"></a>

## boost::detail::compressed_sparse_row_structure::assign_unsorted_multi_pass_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 156 · function

```
void boost::detail::compressed_sparse_row_structure::assign_unsorted_multi_pass_edges(MultiPassInputIterator edge_begin,MultiPassInputIterator edge_end,EdgePropertyIterator ep_iter,vertices_size_type numlocalverts,const GlobalToLocal & global_to_local,const SourcePred & source_pred)
```

AST · строки 156–194

```
161 Вызывает m_rowstart.clear()
162 Вызывает m_rowstart.resize(numlocalverts + 1, 0)
163 Операция — typedef std::pair< vertices_size_type, vertices_size_type > edge_type;
165 Операция — typedef boost::transform_iterator< boost::graph::detail::project1st< edge_type >, MultiPassInputIterator > source_iterator;
169 Операция — typedef boost::transform_iterator< boost::graph::detail::project2nd< edge_type >, MultiPassInputIterator > target_iterator;
173 Объявляет — source_iterator sources_begin( edge_begin, boost::graph::detail::project1st< edge_type >());
175 Объявляет — source_iterator sources_end( edge_end, boost::graph::detail::project1st< edge_type >());
177 Объявляет — target_iterator targets_begin( edge_begin, boost::graph::detail::project2nd< edge_type >());
179 Объявляет — target_iterator targets_end( edge_end, boost::graph::detail::project2nd< edge_type >());
182 Вызывает boost::graph::detail::count_starts(sources_begin, sources_end, m_rowstart.begin(), numlocalverts, source_pred, boost::make_property_map_function(global_to_local))
186 Вызывает m_column.resize(m_rowstart.back())
187 Вызывает inherited_edge_properties::resize(m_rowstart.back())
189 Вызывает boost::graph::detail::histogram_sort(sources_begin, sources_end, m_rowstart.begin(), numlocalverts, targets_begin, m_column.begin(), ep_iter, inherited_edge_properties::begin(), source_pred, boost::make_property_map_function(global_to_local))
```

<a id="sym-1660517"></a>

## boost::detail::compressed_sparse_row_structure::assign_from_sorted_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 199 · function

```
void boost::detail::compressed_sparse_row_structure::assign_from_sorted_edges(InputIterator edge_begin,InputIterator edge_end,const GlobalToLocal & global_to_local,const SourcePred & source_pred,vertices_size_type numlocalverts,edges_size_type numedges_or_zero)
```

AST · строки 199–230

```
204 Вызывает m_column.clear()
205 Вызывает m_column.reserve(numedges_or_zero)
206 Вызывает m_rowstart.resize(numlocalverts + 1)
207 Объявляет — EdgeIndex current_edge = 0;
208 Объявляет — Vertex current_vertex_plus_one = 1;
209 Записывает в m_rowstart[0] значение 0
210 Цикл — for (InputIterator ei = edge_begin; ei != edge_end; ++ei)
212   Если (!source_pred(ei->first))
213     Переходит к следующей итерации — continue;
214   Объявляет — Vertex src = get(global_to_local, ei->first);
215   Объявляет — Vertex tgt = ei->second;
216   Цикл — for (; current_vertex_plus_one != src + 1; ++current_vertex_plus_one)
218     Записывает в m_rowstart[current_vertex_plus_one] значение current_edge
219   Вызывает m_column.push_back(tgt)
220   Операция — ++current_edge
224 Цикл — for (; current_vertex_plus_one != numlocalverts + 1; ++current_vertex_plus_one)
226   Записывает в m_rowstart[current_vertex_plus_one] значение current_edge
229 Вызывает inherited_edge_properties::resize(m_column.size())
```

<a id="sym-1660518"></a>

## boost::detail::compressed_sparse_row_structure::assign_from_sorted_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 235 · function

```
void boost::detail::compressed_sparse_row_structure::assign_from_sorted_edges(InputIterator edge_begin,InputIterator edge_end,EdgePropertyIterator ep_iter,const GlobalToLocal & global_to_local,const SourcePred & source_pred,vertices_size_type numlocalverts,edges_size_type numedges_or_zero)
```

AST · строки 235–275

```
243 Объявляет — edges_size_type numedges = numedges_or_zero;
244 Если (numedges == 0)
246   Записывает в numedges значение boost::graph::detail::reserve_count_for_single_pass( edge_begin, edge_end)
249 Вызывает m_column.clear()
250 Вызывает m_column.reserve(numedges_or_zero)
251 Вызывает inherited_edge_properties::clear()
252 Вызывает inherited_edge_properties::reserve(numedges_or_zero)
253 Вызывает m_rowstart.resize(numlocalverts + 1)
254 Объявляет — EdgeIndex current_edge = 0;
255 Объявляет — Vertex current_vertex_plus_one = 1;
256 Записывает в m_rowstart[0] значение 0
257 Цикл — for (InputIterator ei = edge_begin; ei != edge_end; ++ei, ++ep_iter)
259   Если (!source_pred(ei->first))
260     Переходит к следующей итерации — continue;
261   Объявляет — Vertex src = get(global_to_local, ei->first);
262   Объявляет — Vertex tgt = ei->second;
263   Цикл — for (; current_vertex_plus_one != src + 1; ++current_vertex_plus_one)
265     Записывает в m_rowstart[current_vertex_plus_one] значение current_edge
266   Вызывает m_column.push_back(tgt)
267   Вызывает inherited_edge_properties::push_back(*ep_iter)
268   Операция — ++current_edge
272 Цикл — for (; current_vertex_plus_one != numlocalverts + 1; ++current_vertex_plus_one)
274   Записывает в m_rowstart[current_vertex_plus_one] значение current_edge
```

<a id="sym-1660519"></a>

## boost::detail::compressed_sparse_row_structure::assign_sources_and_targets_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 281 · function

```
void boost::detail::compressed_sparse_row_structure::assign_sources_and_targets_global(std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,vertices_size_type numverts,GlobalToLocal global_to_local)
```

AST · строки 281–301

```
286 Вызывает BOOST_ASSERT(sources.size() == targets.size())
289 Вызывает m_rowstart.clear()
290 Вызывает m_rowstart.resize(numverts + 1)
291 Вызывает boost::graph::detail::count_starts(sources.begin(), sources.end(), m_rowstart.begin(), numverts, keep_all(), boost::make_property_map_function(global_to_local))
294 Вызывает boost::graph::detail::histogram_sort_inplace(sources.begin(), m_rowstart.begin(), numverts, targets.begin(), boost::make_property_map_function(global_to_local))
299 Вызывает m_column.swap(targets)
300 Вызывает inherited_edge_properties::resize(m_rowstart.back())
```

<a id="sym-1660520"></a>

## boost::detail::compressed_sparse_row_structure::assign_sources_and_targets_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 307 · function

```
void boost::detail::compressed_sparse_row_structure::assign_sources_and_targets_global(std::vector<vertex_descriptor> & sources,std::vector<vertex_descriptor> & targets,std::vector<typename inherited_edge_properties::edge_bundled> & edge_props,vertices_size_type numverts,GlobalToLocal global_to_local)
```

AST · строки 307–331

```
314 Вызывает BOOST_ASSERT(sources.size() == targets.size())
315 Вызывает BOOST_ASSERT(sources.size() == edge_props.size())
318 Вызывает m_rowstart.clear()
319 Вызывает m_rowstart.resize(numverts + 1)
320 Вызывает boost::graph::detail::count_starts(sources.begin(), sources.end(), m_rowstart.begin(), numverts, keep_all(), boost::make_property_map_function(global_to_local))
323 Вызывает boost::graph::detail::histogram_sort_inplace(sources.begin(), m_rowstart.begin(), numverts, targets.begin(), edge_props.begin(), boost::make_property_map_function(global_to_local))
329 Вызывает m_column.swap(targets)
330 Вызывает this->m_edge_properties.swap(edge_props)
```

<a id="sym-1660521"></a>

## boost::detail::compressed_sparse_row_structure::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 338 · function

```
void boost::detail::compressed_sparse_row_structure::assign(const Graph & g,const VertexIndexMap & vi,vertices_size_type numverts,edges_size_type numedges)
```

AST · строки 338–367

```
341 Вызывает m_rowstart.resize(numverts + 1)
342 Вызывает m_column.resize(numedges)
343 Вызывает inherited_edge_properties::resize(numedges)
344 Объявляет — EdgeIndex current_edge = 0;
345 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor g_vertex;
347 Операция — typedef typename boost::graph_traits< Graph >::out_edge_iterator g_out_edge_iter;
350 Объявляет — std::vector< g_vertex > ordered_verts_of_g(numverts);
351 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
355 Цикл — for (Vertex i = 0; i != numverts; ++i)
357   Записывает в m_rowstart[i] значение current_edge
358   Объявляет — g_vertex v = ordered_verts_of_g[i];
359   Объявляет — g_out_edge_iter ei, ei_end;
360   Цикл — for (boost::tie(ei, ei_end) = out_edges(v, g); ei != ei_end; ++ei)
363     Записывает в m_column[current_edge++] значение get(vi, target(*ei, g))
366 Записывает в m_rowstart[numverts] значение current_edge
```

<a id="sym-1660522"></a>

## boost::detail::compressed_sparse_row_structure::add_edges_sorted_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 373 · function

```
void boost::detail::compressed_sparse_row_structure::add_edges_sorted_internal(BidirectionalIteratorOrig first_sorted,BidirectionalIteratorOrig last_sorted,EPIterOrig ep_iter_sorted,const GlobalToLocal & global_to_local)
```

AST · строки 373–450

```
377 Операция — typedef boost::reverse_iterator< BidirectionalIteratorOrig > BidirectionalIterator;
379 Операция — typedef boost::reverse_iterator< EPIterOrig > EPIter;
381 Объявляет — BidirectionalIterator first(last_sorted);
382 Объявляет — BidirectionalIterator last(first_sorted);
383 Операция — typedef Vertex vertex_num;
384 Операция — typedef EdgeIndex edge_num;
385 Объявляет — edge_num new_edge_count = std::distance(first, last);
387 Объявляет — EPIter ep_iter(ep_iter_sorted);
388 Вызывает std::advance(ep_iter, -(std::ptrdiff_t)new_edge_count)
389 Объявляет — edge_num edges_added_before_i = new_edge_count;
391 Вызывает m_column.resize(m_column.size() + new_edge_count)
392 Вызывает inherited_edge_properties::resize( inherited_edge_properties::size() + new_edge_count)
394 Объявляет — BidirectionalIterator current_new_edge = first, prev_new_edge = first;
396 Объявляет — EPIter current_new_edge_prop = ep_iter;
397 Цикл — for (vertex_num i_plus_1 = m_rowstart.size() - 1; i_plus_1 > 0; --i_plus_1)
400   Объявляет — vertex_num i = i_plus_1 - 1;
401   Записывает в prev_new_edge значение current_new_edge
404   Объявляет — edge_num edges_added_to_this_vertex = 0;
405   Цикл с условием — while (current_new_edge != last)
407     Если (get(global_to_local, current_new_edge->first) != i)
408       Выходит из ближайшего цикла или switch — break;
409     Операция — ++current_new_edge
410     Операция — ++current_new_edge_prop
411     Операция — ++edges_added_to_this_vertex
413   Обновляет edges_added_before_i операцией -= с edges_added_to_this_vertex
416   Объявляет — edge_num old_rowstart = m_rowstart[i];
417   Объявляет — edge_num new_rowstart = m_rowstart[i] + edges_added_before_i;
418   Объявляет — edge_num old_degree = m_rowstart[i + 1] - m_rowstart[i];
419   Объявляет — edge_num new_degree = old_degree + edges_added_to_this_vertex;
422   Если (old_rowstart != new_rowstart)
424     Вызывает std::copy_backward(m_column.begin() + old_rowstart, m_column.begin() + old_rowstart + old_degree, m_column.begin() + new_rowstart + old_degree)
427     Вызывает inherited_edge_properties::move_range( old_rowstart, old_rowstart + old_degree, new_rowstart)
432   Объявляет — BidirectionalIterator temp = current_new_edge;
433   Объявляет — EPIter temp_prop = current_new_edge_prop;
434   Цикл — for (; temp != prev_new_edge; ++old_degree)
436     Операция — --temp
437     Операция — --temp_prop
438     Записывает в m_column[new_rowstart + old_degree] значение temp->second
439     Вызывает inherited_edge_properties::write_by_index( new_rowstart + old_degree, *temp_prop)
442   Записывает в m_rowstart[i + 1] значение new_rowstart + new_degree
443   Если (edges_added_before_i == 0)
444     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1660523"></a>

## boost::detail::csr_edge_descriptor::csr_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 459 · function

```
boost::detail::csr_edge_descriptor::csr_edge_descriptor(Vertex src,EdgeIndex idx)
```

AST · строки 459–459

```
459 Инициализирует — : src(src), idx(idx)
459 Пустое тело функции.
```

<a id="sym-1660524"></a>

## boost::detail::csr_edge_descriptor::csr_edge_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 460 · function

```
boost::detail::csr_edge_descriptor::csr_edge_descriptor()
```

AST · строки 460–460

```
460 Инициализирует — : src(0), idx(0)
460 Пустое тело функции.
```

<a id="sym-1660525"></a>

## boost::detail::csr_edge_descriptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 462 · function

```
bool boost::detail::csr_edge_descriptor::operator ==(const csr_edge_descriptor & e) const
```

Результат определяет оператор == для левого операнда idx и правого операнда e.idx.

AST · строки 462–465

```
464 Возвращает idx == e.idx
```

<a id="sym-1660526"></a>

## boost::detail::csr_edge_descriptor::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 466 · function

```
bool boost::detail::csr_edge_descriptor::operator !=(const csr_edge_descriptor & e) const
```

Результат определяет оператор != для левого операнда idx и правого операнда e.idx.

AST · строки 466–469

```
468 Возвращает idx != e.idx
```

<a id="sym-1660527"></a>

## boost::detail::csr_edge_descriptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 470 · function

```
bool boost::detail::csr_edge_descriptor::operator <(const csr_edge_descriptor & e) const
```

Результат определяет оператор < для левого операнда idx и правого операнда e.idx.

AST · строки 470–473

```
472 Возвращает idx < e.idx
```

<a id="sym-1660528"></a>

## boost::detail::csr_edge_descriptor::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 474 · function

```
bool boost::detail::csr_edge_descriptor::operator >(const csr_edge_descriptor & e) const
```

Результат определяет оператор > для левого операнда idx и правого операнда e.idx.

AST · строки 474–477

```
476 Возвращает idx > e.idx
```

<a id="sym-1660529"></a>

## boost::detail::csr_edge_descriptor::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 478 · function

```
bool boost::detail::csr_edge_descriptor::operator <=(const csr_edge_descriptor & e) const
```

Результат определяет оператор <= для левого операнда idx и правого операнда e.idx.

AST · строки 478–481

```
480 Возвращает idx <= e.idx
```

<a id="sym-1660530"></a>

## boost::detail::csr_edge_descriptor::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 482 · function

```
bool boost::detail::csr_edge_descriptor::operator >=(const csr_edge_descriptor & e) const
```

Результат определяет оператор >= для левого операнда idx и правого операнда e.idx.

AST · строки 482–485

```
484 Возвращает idx >= e.idx
```

<a id="sym-1660531"></a>

## boost::detail::csr_edge_descriptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 488 · function

```
void boost::detail::csr_edge_descriptor::serialize(Archiver & ar,const unsigned int)
```

AST · строки 488–491

```
490 Операция — ar& src& idx
```

<a id="sym-1660532"></a>

## boost::detail::csr_out_edge_iterator::csr_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 509 · function

```
boost::detail::csr_out_edge_iterator::csr_out_edge_iterator()
```

AST · строки 509–509

```
509 Пустое тело функции.
```

<a id="sym-1660533"></a>

## boost::detail::csr_out_edge_iterator::csr_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 511 · function

```
boost::detail::csr_out_edge_iterator::csr_out_edge_iterator(edge_descriptor edge)
```

AST · строки 511–511

```
511 Инициализирует — : m_edge(edge)
511 Пустое тело функции.
```

<a id="sym-1660534"></a>

## boost::detail::csr_out_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 515 · function

```
const edge_descriptor & boost::detail::csr_out_edge_iterator::dereference() const
```

Границы Ctags · строки 515–515

```
515 Возвращает m_edge
```

<a id="sym-1660535"></a>

## boost::detail::csr_out_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 517 · function

```
bool boost::detail::csr_out_edge_iterator::equal(const csr_out_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда m_edge и правого операнда other.m_edge.

AST · строки 517–520

```
519 Возвращает m_edge == other.m_edge
```

<a id="sym-1660536"></a>

## boost::detail::csr_out_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 522 · function

```
void boost::detail::csr_out_edge_iterator::increment()
```

AST · строки 522–522

```
522 Операция — ++m_edge.idx
```

<a id="sym-1660537"></a>

## boost::detail::csr_out_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 523 · function

```
void boost::detail::csr_out_edge_iterator::decrement()
```

AST · строки 523–523

```
523 Операция — --m_edge.idx
```

<a id="sym-1660538"></a>

## boost::detail::csr_out_edge_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 524 · function

```
void boost::detail::csr_out_edge_iterator::advance(difference_type n)
```

AST · строки 524–524

```
524 Обновляет m_edge.idx операцией += с n
```

<a id="sym-1660539"></a>

## boost::detail::csr_out_edge_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 526 · function

```
difference_type boost::detail::csr_out_edge_iterator::distance_to(const csr_out_edge_iterator & other) const
```

AST · строки 526–529

```
528 Возвращает other.m_edge.idx - m_edge.idx
```

<a id="sym-1660540"></a>

## boost::detail::csr_edge_iterator::csr_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 547 · function

```
boost::detail::csr_edge_iterator::csr_edge_iterator()
```

AST · строки 547–553

```
548 Инициализирует — : rowstart_array(0) , current_edge() , end_of_this_vertex(0) , total_num_edges(0)
552 Пустое тело функции.
```

<a id="sym-1660541"></a>

## boost::detail::csr_edge_iterator::csr_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 555 · function

```
boost::detail::csr_edge_iterator::csr_edge_iterator(const CSRGraph & graph,edge_descriptor current_edge,EdgeIndex end_of_this_vertex)
```

AST · строки 555–562

```
557 Инициализирует — : rowstart_array(&graph.m_forward.m_rowstart[0]) , current_edge(current_edge) , end_of_this_vertex(end_of_this_vertex) , total_num_edges(num_edges(graph))
561 Пустое тело функции.
```

<a id="sym-1660542"></a>

## boost::detail::csr_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 567 · function

```
edge_descriptor boost::detail::csr_edge_iterator::dereference() const
```

AST · строки 567–567

```
567 Возвращает current_edge
```

<a id="sym-1660543"></a>

## boost::detail::csr_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 569 · function

```
bool boost::detail::csr_edge_iterator::equal(const csr_edge_iterator & o) const
```

Результат определяет оператор == для левого операнда current_edge и правого операнда o.current_edge.

AST · строки 569–572

```
571 Возвращает current_edge == o.current_edge
```

<a id="sym-1660544"></a>

## boost::detail::csr_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 574 · function

```
void boost::detail::csr_edge_iterator::increment()
```

AST · строки 574–584

```
576 Операция — ++current_edge.idx
577 Если (current_edge.idx == total_num_edges)
578   Завершает вызов без значения
579 Цикл с условием — while (current_edge.idx == end_of_this_vertex)
581   Операция — ++current_edge.src
582   Записывает в end_of_this_vertex значение rowstart_array[current_edge.src + 1]
```

<a id="sym-1660545"></a>

## boost::detail::csr_in_edge_iterator::csr_in_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 603 · function

```
boost::detail::csr_in_edge_iterator::csr_in_edge_iterator()
```

AST · строки 603–603

```
603 Инициализирует — : m_graph(0)
603 Пустое тело функции.
```

<a id="sym-1660546"></a>

## boost::detail::csr_in_edge_iterator::csr_in_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 605 · function

```
boost::detail::csr_in_edge_iterator::csr_in_edge_iterator(const CSRGraph & graph,EdgeIndex index_in_backward_graph)
```

AST · строки 605–609

```
607 Инициализирует — : m_index_in_backward_graph(index_in_backward_graph), m_graph(&graph)
608 Пустое тело функции.
```

<a id="sym-1660547"></a>

## boost::detail::csr_in_edge_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 613 · function

```
edge_descriptor boost::detail::csr_in_edge_iterator::dereference() const
```

Возвращает результат edge_descriptor с аргументами  m_graph->m_backward.m_column[m_index_in_backward_graph], m_graph->m_backward .m_edge_properties[m_index_in_backward_graph]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–619

```
615 Возвращает edge_descriptor( m_graph->m_backward.m_column[m_index_in_backward_graph], m_graph->m_backward .m_edge_properties[m_index_in_backward_graph])
```

<a id="sym-1660548"></a>

## boost::detail::csr_in_edge_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 621 · function

```
bool boost::detail::csr_in_edge_iterator::equal(const csr_in_edge_iterator & other) const
```

Результат определяет оператор == для левого операнда m_index_in_backward_graph и правого операнда other.m_index_in_backward_graph.

AST · строки 621–624

```
623 Возвращает m_index_in_backward_graph == other.m_index_in_backward_graph
```

<a id="sym-1660549"></a>

## boost::detail::csr_in_edge_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 626 · function

```
void boost::detail::csr_in_edge_iterator::increment()
```

AST · строки 626–626

```
626 Операция — ++m_index_in_backward_graph
```

<a id="sym-1660550"></a>

## boost::detail::csr_in_edge_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 627 · function

```
void boost::detail::csr_in_edge_iterator::decrement()
```

AST · строки 627–627

```
627 Операция — --m_index_in_backward_graph
```

<a id="sym-1660551"></a>

## boost::detail::csr_in_edge_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 628 · function

```
void boost::detail::csr_in_edge_iterator::advance(std::ptrdiff_t n)
```

AST · строки 628–628

```
628 Обновляет m_index_in_backward_graph операцией += с n
```

<a id="sym-1660552"></a>

## boost::detail::csr_in_edge_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 630 · function

```
std::ptrdiff_t boost::detail::csr_in_edge_iterator::distance_to(const csr_in_edge_iterator & other) const
```

AST · строки 630–633

```
632 Возвращает other.m_index_in_backward_graph - m_index_in_backward_graph
```

<a id="sym-1660553"></a>

## boost::detail::transpose_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 644 · function

```
result_type boost::detail::transpose_pair::operator ()(const std::pair<A,B> & p) const
```

Возвращает результат result_type с аргументами p.second, p.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает result_type(p.second, p.first)
```

<a id="sym-1660554"></a>

## boost::detail::transpose_iterator_gen::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 657 · function

```
type boost::detail::transpose_iterator_gen::make(Iter it)
```

AST · строки 657–657

```
657 Возвращает type(it, transpose())
```

<a id="sym-1660555"></a>

## boost::detail::transpose_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 661 · function

```
transpose_iterator_gen<Iter>::type boost::detail::transpose_edges(Iter i)
```

AST · строки 661–664

```
663 Возвращает transpose_iterator_gen< Iter >::make(i)
```

<a id="sym-1660556"></a>

## boost::detail::edge_to_index_pair::edge_to_index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 677 · function

```
boost::detail::edge_to_index_pair::edge_to_index_pair()
```

AST · строки 677–677

```
677 Инициализирует — : g(0), index()
677 Пустое тело функции.
```

<a id="sym-1660557"></a>

## boost::detail::edge_to_index_pair::edge_to_index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 678 · function

```
boost::detail::edge_to_index_pair::edge_to_index_pair(const GraphT & g,const VertexIndexMap & index)
```

AST · строки 678–681

```
679 Инициализирует — : g(&g), index(index)
680 Пустое тело функции.
```

<a id="sym-1660558"></a>

## boost::detail::edge_to_index_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 683 · function

```
result_type boost::detail::edge_to_index_pair::operator ()(edge_descriptor e) const
```

AST · строки 683–687

```
685 Возвращает result_type( get(index, source(e, *g)), get(index, target(e, *g)))
```

<a id="sym-1660559"></a>

## boost::detail::make_edge_to_index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 695 · function

```
edge_to_index_pair<GraphT,VertexIndexMap> boost::detail::make_edge_to_index_pair(const GraphT & g,const VertexIndexMap & index)
```

AST · строки 695–699

```
698 Возвращает edge_to_index_pair< GraphT, VertexIndexMap >(g, index)
```

<a id="sym-1660560"></a>

## boost::detail::make_edge_to_index_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 705 · function

```
edge_to_index_pair<GraphT,typename boost::property_map<GraphT,boost::vertex_index_t>::const_type> boost::detail::make_edge_to_index_pair(const GraphT & g)
```

AST · строки 705–711

```
707 Операция — typedef typename boost::property_map< GraphT, boost::vertex_index_t >::const_type VertexIndexMap;
709 Возвращает edge_to_index_pair< GraphT, VertexIndexMap >( g, get(boost::vertex_index, g))
```

<a id="sym-1660561"></a>

## boost::detail::make_edge_to_index_pair_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 716 · function

```
boost::transform_iterator<edge_to_index_pair<GraphT,VertexIndexMap>,Iter> boost::detail::make_edge_to_index_pair_iter(const GraphT & g,const VertexIndexMap & index,Iter it)
```

AST · строки 716–722

```
719 Возвращает boost::transform_iterator< edge_to_index_pair< GraphT, VertexIndexMap >, Iter >( it, edge_to_index_pair< GraphT, VertexIndexMap >(g, index))
```

<a id="sym-1660562"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/compressed_sparse_row_struct.hpp, строка 729 · function

```
std::size_t boost::hash::operator ()(detail::csr_edge_descriptor<Vertex,EdgeIndex> const & x) const
```

AST · строки 729–735

```
732 Объявляет — std::size_t hash = hash_value(x.src);
733 Вызывает hash_combine(hash, x.idx)
734 Возвращает hash
```

<a id="sym-1660563"></a>

## boost::detail::components_recorder::components_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 36 · function

```
boost::detail::components_recorder::components_recorder(ComponentsPA c,comp_type & c_count,DFSVisitor v)
```

AST · строки 36–39

```
37 Инициализирует — : DFSVisitor(v), m_component(c), m_count(c_count)
38 Пустое тело функции.
```

<a id="sym-1660564"></a>

## boost::detail::components_recorder::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 42 · function

```
void boost::detail::components_recorder::start_vertex(Vertex u,Graph & g)
```

AST · строки 42–46

```
44 Операция — ++m_count
45 Вызывает DFSVisitor::start_vertex(u, g)
```

<a id="sym-1660565"></a>

## boost::detail::components_recorder::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 48 · function

```
void boost::detail::components_recorder::discover_vertex(Vertex u,Graph & g)
```

AST · строки 48–52

```
50 Вызывает put(m_component, u, m_count)
51 Вызывает DFSVisitor::discover_vertex(u, g)
```

<a id="sym-1660566"></a>

## boost::detail::time_recorder::time_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 64 · function

```
boost::detail::time_recorder::time_recorder(DiscoverTimeMap d,FinishTimeMap f,TimeT & t,DFSVisitor v)
```

AST · строки 64–68

```
66 Инициализирует — : DFSVisitor(v), m_discover_time(d), m_finish_time(f), m_t(t)
67 Пустое тело функции.
```

<a id="sym-1660567"></a>

## boost::detail::time_recorder::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 71 · function

```
void boost::detail::time_recorder::discover_vertex(Vertex u,Graph & g)
```

AST · строки 71–75

```
73 Вызывает put(m_discover_time, u, ++m_t)
74 Вызывает DFSVisitor::discover_vertex(u, g)
```

<a id="sym-1660568"></a>

## boost::detail::time_recorder::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 77 · function

```
void boost::detail::time_recorder::finish_vertex(Vertex u,Graph & g)
```

AST · строки 77–81

```
79 Вызывает put(m_finish_time, u, ++m_t)
80 Вызывает DFSVisitor::discover_vertex(u, g)
```

<a id="sym-1660569"></a>

## boost::detail::record_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 91 · function

```
time_recorder<DiscoverTimeMap,FinishTimeMap,TimeT,DFSVisitor> boost::detail::record_times(DiscoverTimeMap d,FinishTimeMap f,TimeT & t,DFSVisitor vis)
```

AST · строки 91–95

```
93 Возвращает time_recorder< DiscoverTimeMap, FinishTimeMap, TimeT, DFSVisitor >(d, f, t, vis)
```

<a id="sym-1660570"></a>

## boost::detail::build_components_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 107 · function

```
void boost::detail::build_components_header(Parent p,OutputIterator header,Integer num_nodes)
```

AST · строки 107–118

```
110 Объявляет — Parent component = p;
111 Объявляет — Integer component_num = 0;
112 Цикл — for (Integer v = 0; v != num_nodes; ++v)
113   Если (p[v] == v)
115     Записывает в *header++ значение v
116     Записывает в component[v] значение component_num++
```

<a id="sym-1660571"></a>

## boost::detail::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 123 · function

```
void boost::detail::push_front(Next next,T & head,V x)
```

AST · строки 123–128

```
125 Объявляет — T tmp = head;
126 Записывает в head значение x
127 Записывает в next[x] значение tmp
```

<a id="sym-1660572"></a>

## boost::detail::link_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 133 · function

```
void boost::detail::link_components(Parent1 component,Parent2 header,Integer num_nodes,Integer num_components)
```

AST · строки 133–149

```
137 Объявляет — Parent1 representative = component;
138 Цикл — for (Integer v = 0; v != num_nodes; ++v)
139   Если (component[v] >= num_components || header[component[v]] != v)
140     Записывает в component[v] значение component[representative[v]]
143 Вызывает std::fill_n(header, num_components, num_nodes)
146 Объявляет — Parent1 next = component;
147 Цикл — for (Integer k = 0; k != num_nodes; ++k)
148   Вызывает push_front(next, header[component[k]], k)
```

<a id="sym-1660573"></a>

## boost::detail::construct_component_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 152 · function

```
void boost::detail::construct_component_index(IndexContainer & index,HeaderContainer & header)
```

AST · строки 152–160

```
155 Вызывает build_components_header(index.begin(), std::back_inserter(header), index.end() - index.begin())
158 Вызывает link_components(index.begin(), header.begin(), index.end() - index.begin(), header.end() - header.begin())
```

<a id="sym-1660574"></a>

## boost::detail::component_iterator::component_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 180 · function

```
boost::detail::component_iterator::component_iterator()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1660575"></a>

## boost::detail::component_iterator::component_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 181 · function

```
boost::detail::component_iterator::component_iterator(IndexIterator x,Integer i)
```

AST · строки 181–181

```
181 Инициализирует — : next(x), node(i)
181 Пустое тело функции.
```

<a id="sym-1660576"></a>

## boost::detail::component_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 182 · function

```
Integer boost::detail::component_iterator::operator *() const
```

AST · строки 182–182

```
182 Возвращает node
```

<a id="sym-1660577"></a>

## boost::detail::component_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 183 · function

```
self & boost::detail::component_iterator::operator ++()
```

Границы Ctags · строки 183–187

```
185 Записывает в node значение next[node]
186 Возвращает *this
```

<a id="sym-1660578"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/connected_components.hpp, строка 191 · function

```
bool boost::detail::operator ==(const component_iterator<IndexIterator,Integer,Distance> & x,const component_iterator<IndexIterator,Integer,Distance> & y)
```

Результат определяет оператор == для левого операнда x.node и правого операнда y.node.

AST · строки 191–196

```
195 Возвращает x.node == y.node
```

<a id="sym-1660579"></a>

## boost::property_map_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 34 · function

```
void boost::property_map_swap(PropMap prop_map,const typename boost::property_traits<PropMap>::key_type & ka,const typename boost::property_traits<PropMap>::key_type & kb)
```

AST · строки 34–42

```
38 Объявляет — typename boost::property_traits< PropMap >::value_type va = get(prop_map, ka);
40 Вызывает put(prop_map, ka, get(prop_map, kb))
41 Вызывает put(prop_map, kb, va)
```

<a id="sym-1660580"></a>

## boost::detail::fixed_max_size_vector::fixed_max_size_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 53 · function

```
boost::detail::fixed_max_size_vector::fixed_max_size_vector(std::size_t max_size)
```

AST · строки 53–56

```
54 Инициализирует — : m_data(new Value[max_size]), m_size(0)
55 Пустое тело функции.
```

<a id="sym-1660581"></a>

## boost::detail::fixed_max_size_vector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 57 · function

```
std::size_t boost::detail::fixed_max_size_vector::size() const
```

AST · строки 57–57

```
57 Возвращает m_size
```

<a id="sym-1660582"></a>

## boost::detail::fixed_max_size_vector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 58 · function

```
bool boost::detail::fixed_max_size_vector::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 58–58

```
58 Возвращает m_size == 0
```

<a id="sym-1660583"></a>

## boost::detail::fixed_max_size_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 59 · function

```
Value & boost::detail::fixed_max_size_vector::operator [](std::size_t i)
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 59–59

```
59 Возвращает m_data[i]
```

<a id="sym-1660584"></a>

## boost::detail::fixed_max_size_vector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 60 · function

```
const Value & boost::detail::fixed_max_size_vector::operator [](std::size_t i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 60–60

```
60 Возвращает m_data[i]
```

<a id="sym-1660585"></a>

## boost::detail::fixed_max_size_vector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 61 · function

```
void boost::detail::fixed_max_size_vector::push_back(Value v)
```

AST · строки 61–61

```
61 Записывает в m_data[m_size++] значение v
```

<a id="sym-1660586"></a>

## boost::detail::fixed_max_size_vector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 62 · function

```
void boost::detail::fixed_max_size_vector::pop_back()
```

AST · строки 62–62

```
62 Операция — --m_size
```

<a id="sym-1660587"></a>

## boost::detail::fixed_max_size_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 63 · function

```
Value & boost::detail::fixed_max_size_vector::back()
```

Границы Ctags · строки 63–63

```
63 Возвращает m_data[m_size - 1]
```

<a id="sym-1660588"></a>

## boost::detail::fixed_max_size_vector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 64 · function

```
const Value & boost::detail::fixed_max_size_vector::back() const
```

Границы Ctags · строки 64–64

```
64 Возвращает m_data[m_size - 1]
```

<a id="sym-1660589"></a>

## boost::d_ary_heap_indirect::d_ary_heap_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 106 · function

```
boost::d_ary_heap_indirect::d_ary_heap_indirect(DistanceMap distance,IndexInHeapPropertyMap index_in_heap,const Compare & compare=Compare (),const Container & data=Container ())
```

AST · строки 106–114

```
109 Инициализирует — : compare(compare) , data(data) , distance(distance) , index_in_heap(index_in_heap)
113 Пустое тело функции.
```

<a id="sym-1660590"></a>

## boost::d_ary_heap_indirect::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 118 · function

```
size_type boost::d_ary_heap_indirect::size() const
```

Возвращает результат data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает data.size()
```

<a id="sym-1660591"></a>

## boost::d_ary_heap_indirect::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 120 · function

```
bool boost::d_ary_heap_indirect::empty() const
```

Возвращает результат data.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает data.empty()
```

<a id="sym-1660592"></a>

## boost::d_ary_heap_indirect::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 122 · function

```
void boost::d_ary_heap_indirect::push(const Value & v)
```

AST · строки 122–129

```
124 Объявляет — size_type index = data.size();
125 Вызывает data.push_back(v)
126 Вызывает put(index_in_heap, v, index)
127 Вызывает preserve_heap_property_up(index)
128 Вызывает verify_heap()
```

<a id="sym-1660593"></a>

## boost::d_ary_heap_indirect::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 131 · function

```
Value & boost::d_ary_heap_indirect::top()
```

Границы Ctags · строки 131–135

```
133 Вызывает BOOST_ASSERT(!this->empty())
134 Возвращает data[0]
```

<a id="sym-1660594"></a>

## boost::d_ary_heap_indirect::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 137 · function

```
const Value & boost::d_ary_heap_indirect::top() const
```

Границы Ctags · строки 137–141

```
139 Вызывает BOOST_ASSERT(!this->empty())
140 Возвращает data[0]
```

<a id="sym-1660595"></a>

## boost::d_ary_heap_indirect::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 143 · function

```
void boost::d_ary_heap_indirect::pop()
```

AST · строки 143–159

```
145 Вызывает BOOST_ASSERT(!this->empty())
146 Вызывает put(index_in_heap, data[0], (size_type)(-1))
147 Если (data.size() != 1)
149   Записывает в data[0] значение data.back()
150   Вызывает put(index_in_heap, data[0], (size_type)(0))
151   Вызывает data.pop_back()
152   Вызывает preserve_heap_property_down()
153   Вызывает verify_heap()
155 Иначе
157   Вызывает data.pop_back()
```

<a id="sym-1660596"></a>

## boost::d_ary_heap_indirect::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 165 · function

```
void boost::d_ary_heap_indirect::update(const Value & v)
```

AST · строки 165–170

```
167 Объявляет — size_type index = get(index_in_heap, v);
168 Вызывает preserve_heap_property_up(index)
169 Вызывает verify_heap()
```

<a id="sym-1660597"></a>

## boost::d_ary_heap_indirect::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 172 · function

```
bool boost::d_ary_heap_indirect::contains(const Value & v) const
```

AST · строки 172–176

```
174 Объявляет — size_type index = get(index_in_heap, v);
175 Возвращает (index != (size_type)(-1))
```

<a id="sym-1660598"></a>

## boost::d_ary_heap_indirect::push_or_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 178 · function

```
void boost::d_ary_heap_indirect::push_or_update(const Value & v)
```

AST · строки 178–189

```
180 Объявляет — size_type index = get(index_in_heap, v);
181 Если (index == (size_type)(-1))
183   Записывает в index значение data.size()
184   Вызывает data.push_back(v)
185   Вызывает put(index_in_heap, v, index)
187 Вызывает preserve_heap_property_up(index)
188 Вызывает verify_heap()
```

<a id="sym-1660599"></a>

## boost::d_ary_heap_indirect::keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 191 · function

```
DistanceMap boost::d_ary_heap_indirect::keys() const
```

AST · строки 191–191

```
191 Возвращает distance
```

<a id="sym-1660600"></a>

## boost::d_ary_heap_indirect::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 205 · function

```
size_type boost::d_ary_heap_indirect::parent(size_type index)
```

AST · строки 205–205

```
205 Возвращает (index - 1) / Arity
```

<a id="sym-1660601"></a>

## boost::d_ary_heap_indirect::first_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 208 · function

```
size_type boost::d_ary_heap_indirect::first_child(size_type index)
```

AST · строки 208–211

```
210 Возвращает index * Arity + 1
```

<a id="sym-1660602"></a>

## boost::d_ary_heap_indirect::swap_heap_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 214 · function

```
void boost::d_ary_heap_indirect::swap_heap_elements(size_type index_a,size_type index_b)
```

AST · строки 214–223

```
216 Объявляет — using std::swap;
217 Объявляет — Value value_a = data[index_a];
218 Объявляет — Value value_b = data[index_b];
219 Записывает в data[index_a] значение value_b
220 Записывает в data[index_b] значение value_a
221 Вызывает put(index_in_heap, value_a, index_b)
222 Вызывает put(index_in_heap, value_b, index_a)
```

<a id="sym-1660603"></a>

## boost::d_ary_heap_indirect::compare_indirect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 226 · function

```
bool boost::d_ary_heap_indirect::compare_indirect(const Value & a,const Value & b) const
```

AST · строки 226–229

```
228 Возвращает compare(get(distance, a), get(distance, b))
```

<a id="sym-1660604"></a>

## boost::d_ary_heap_indirect::verify_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 232 · function

```
void boost::d_ary_heap_indirect::verify_heap() const
```

AST · строки 232–243

```
236 Ветка препроцессора — #if 0
237   Цикл — for (size_t i = 1; i < data.size(); ++i)
238     Если (compare_indirect(data[i], data[parent(i)]))
239       Вызывает BOOST_ASSERT (!"Element is smaller than its parent")
```

<a id="sym-1660605"></a>

## boost::d_ary_heap_indirect::preserve_heap_property_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 247 · function

```
void boost::d_ary_heap_indirect::preserve_heap_property_up(size_type index)
```

AST · строки 247–291

```
249 Объявляет — size_type orig_index = index;
250 Объявляет — size_type num_levels_moved = 0;
254 Если (index == 0)
255   Завершает вызов без значения
256 Объявляет — Value currently_being_moved = data[index];
257 Объявляет — distance_type currently_being_moved_dist = get(distance, currently_being_moved);
259 Цикл — for (;;)
261   Если (index == 0)
262     Выходит из ближайшего цикла или switch — break;
263   Объявляет — size_type parent_index = parent(index);
264   Объявляет — Value parent_value = data[parent_index];
265   Если (compare( currently_being_moved_dist, get(distance, parent_value)))
268     Операция — ++num_levels_moved
269     Записывает в index значение parent_index
270     Переходит к следующей итерации — continue;
272   Иначе
274     Выходит из ближайшего цикла или switch — break;
279 Записывает в index значение orig_index
280 Цикл — for (size_type i = 0; i < num_levels_moved; ++i)
282   Объявляет — size_type parent_index = parent(index);
283   Объявляет — Value parent_value = data[parent_index];
284   Вызывает put(index_in_heap, parent_value, index)
285   Записывает в data[index] значение parent_value
286   Записывает в index значение parent_index
288 Записывает в data[index] значение currently_being_moved
289 Вызывает put(index_in_heap, currently_being_moved, index)
290 Вызывает verify_heap()
```

<a id="sym-1660606"></a>

## boost::d_ary_heap_indirect::preserve_heap_property_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/d_ary_heap.hpp, строка 295 · function

```
void boost::d_ary_heap_indirect::preserve_heap_property_down()
```

AST · строки 295–353

```
297 Если (data.empty())
298   Завершает вызов без значения
299 Объявляет — size_type index = 0;
300 Объявляет — Value currently_being_moved = data[0];
301 Объявляет — distance_type currently_being_moved_dist = get(distance, currently_being_moved);
303 Объявляет — size_type heap_size = data.size();
304 Объявляет — Value* data_ptr = &data[0];
305 Цикл — for (;;)
307   Объявляет — size_type first_child_index = first_child(index);
308   Если (first_child_index >= heap_size)
309     Выходит из ближайшего цикла или switch — break;
310   Объявляет — Value* child_base_ptr = data_ptr + first_child_index;
311   Объявляет — size_type smallest_child_index = 0;
312   Объявляет — distance_type smallest_child_dist = get(distance, child_base_ptr[smallest_child_index]);
314   Если (first_child_index + Arity <= heap_size)
317     Цикл — for (size_t i = 1; i < Arity; ++i)
319       Объявляет — Value i_value = child_base_ptr[i];
320       Объявляет — distance_type i_dist = get(distance, i_value);
321       Если (compare(i_dist, smallest_child_dist))
323         Записывает в smallest_child_index значение i
324         Записывает в smallest_child_dist значение i_dist
328   Иначе
330     Цикл — for (size_t i = 1; i < heap_size - first_child_index; ++i)
332       Объявляет — distance_type i_dist = get(distance, child_base_ptr[i]);
333       Если (compare(i_dist, smallest_child_dist))
335         Записывает в smallest_child_index значение i
336         Записывает в smallest_child_dist значение i_dist
340   Если (compare(smallest_child_dist, currently_being_moved_dist))
342     Вызывает swap_heap_elements( smallest_child_index + first_child_index, index)
344     Записывает в index значение smallest_child_index + first_child_index
345     Переходит к следующей итерации — continue;
347   Иначе
349     Выходит из ближайшего цикла или switch — break;
352 Вызывает verify_heap()
```

<a id="sym-1660607"></a>

## boost::detail::edge_base::edge_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 26 · function

```
boost::detail::edge_base::edge_base()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1660608"></a>

## boost::detail::edge_base::edge_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 27 · function

```
boost::detail::edge_base::edge_base(Vertex s,Vertex d)
```

AST · строки 27–27

```
27 Инициализирует — : m_source(s), m_target(d)
27 Пустое тело функции.
```

<a id="sym-1660609"></a>

## boost::detail::edge_desc_impl::edge_desc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 41 · function

```
boost::detail::edge_desc_impl::edge_desc_impl()
```

AST · строки 41–41

```
41 Инициализирует — : m_eproperty(0)
41 Пустое тело функции.
```

<a id="sym-1660610"></a>

## boost::detail::edge_desc_impl::edge_desc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 43 · function

```
boost::detail::edge_desc_impl::edge_desc_impl(Vertex s,Vertex d,const property_type * eplug)
```

AST · строки 43–46

```
44 Инициализирует — : Base(s, d), m_eproperty(const_cast< property_type* >(eplug))
45 Пустое тело функции.
```

<a id="sym-1660611"></a>

## boost::detail::edge_desc_impl::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 48 · function

```
property_type * boost::detail::edge_desc_impl::get_property()
```

AST · строки 48–48

```
48 Возвращает m_eproperty
```

<a id="sym-1660612"></a>

## boost::detail::edge_desc_impl::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 49 · function

```
const property_type * boost::detail::edge_desc_impl::get_property() const
```

AST · строки 49–49

```
49 Возвращает m_eproperty
```

<a id="sym-1660613"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 56 · function

```
bool boost::detail::operator ==(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 56–60

```
59 Возвращает a.get_property() == b.get_property()
```

<a id="sym-1660614"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 62 · function

```
bool boost::detail::operator !=(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 62–66

```
65 Возвращает !(a.get_property() == b.get_property())
```

<a id="sym-1660615"></a>

## boost::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 70 · function

```
bool boost::detail::operator <(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 70–74

```
73 Возвращает a.get_property() < b.get_property()
```

<a id="sym-1660616"></a>

## boost::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 76 · function

```
bool boost::detail::operator <=(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 76–80

```
79 Возвращает a.get_property() <= b.get_property()
```

<a id="sym-1660617"></a>

## boost::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 82 · function

```
bool boost::detail::operator >(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 82–86

```
85 Возвращает a.get_property() > b.get_property()
```

<a id="sym-1660618"></a>

## boost::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 88 · function

```
bool boost::detail::operator >=(const detail::edge_desc_impl<D,V> & a,const detail::edge_desc_impl<D,V> & b)
```

AST · строки 88–92

```
91 Возвращает a.get_property() >= b.get_property()
```

<a id="sym-1660619"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 101 · function

```
std::basic_ostream<Char,Traits> & std::operator <<(std::basic_ostream<Char,Traits> & os,const boost::detail::edge_desc_impl<D,V> & e)
```

Границы Ctags · строки 101–106

```
105 Возвращает os << "(" << e.m_source << "," << e.m_target << ")"
```

<a id="sym-1660620"></a>

## boost::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/edge.hpp, строка 115 · function

```
std::size_t boost::hash::operator ()(const boost::detail::edge_desc_impl<D,V> & x) const
```

AST · строки 115–118

```
117 Возвращает hash_value(x.get_property())
```

<a id="sym-1660621"></a>

## boost::detail::combine_distances

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 48 · function

```
Distance boost::detail::combine_distances(const Graph & g,DistanceMap dist,Combinator combine,Distance init)
```

AST · строки 48–82

```
51 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
52 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
53 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
54 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< DistanceMap, Vertex >))
56 Вызывает BOOST_CONCEPT_ASSERT((NumericValueConcept< Distance >))
57 Операция — typedef numeric_values< Distance > DistanceNumbers;
66 Объявляет — Distance ret = init;
67 Объявляет — VertexIterator i, end;
68 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
70   Объявляет — Vertex v = *i;
71   Если (get(dist, v) != DistanceNumbers::infinity())
73     Записывает в ret значение combine(ret, get(dist, v))
75   Иначе
77     Записывает в ret значение DistanceNumbers::infinity()
78     Выходит из ближайшего цикла или switch — break;
81 Возвращает ret
```

<a id="sym-1660622"></a>

## boost::detail::maximize::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 91 · function

```
T boost::detail::maximize::operator ()(T x,T y) const
```

AST с фрагментами · строки 91–95

```
93 Вызывает BOOST_USING_STD_MAX()
94 Возвращает max BOOST_PREVENT_MACRO_SUBSTITUTION(x, y)
```

<a id="sym-1660623"></a>

## boost::detail::reciprocal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 106 · function

```
T boost::detail::reciprocal::operator ()(T t)
```

AST · строки 106–106

```
106 Возвращает T(1) / t
```

<a id="sym-1660624"></a>

## boost::geodesic_measure::infinite_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 123 · function

```
distance_type boost::geodesic_measure::infinite_distance()
```

Возвращает результат distance_values::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает distance_values::infinity()
```

<a id="sym-1660625"></a>

## boost::geodesic_measure::infinite_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 128 · function

```
result_type boost::geodesic_measure::infinite_result()
```

Возвращает результат result_values::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает result_values::infinity()
```

<a id="sym-1660626"></a>

## boost::geodesic_measure::zero_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/geodesic.hpp, строка 133 · function

```
result_type boost::geodesic_measure::zero_result()
```

Возвращает результат result_values::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает result_values::zero()
```

<a id="sym-1660627"></a>

## boost::graph::detail::reserve_count_for_single_pass_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 23 · function

```
size_t boost::graph::detail::reserve_count_for_single_pass_helper(InputIterator,InputIterator,std::input_iterator_tag)
```

AST · строки 23–28

```
27 Возвращает 0
```

<a id="sym-1660628"></a>

## boost::graph::detail::reserve_count_for_single_pass_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 31 · function

```
size_t boost::graph::detail::reserve_count_for_single_pass_helper(InputIterator first,InputIterator last,std::random_access_iterator_tag)
```

AST · строки 31–38

```
34 Объявляет — using std::distance;
35 Объявляет — typename std::iterator_traits< InputIterator >::difference_type n = distance(first, last);
37 Возвращает (size_t)n
```

<a id="sym-1660629"></a>

## boost::graph::detail::reserve_count_for_single_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 41 · function

```
size_t boost::graph::detail::reserve_count_for_single_pass(InputIterator first,InputIterator last)
```

AST · строки 41–48

```
44 Операция — typedef typename std::iterator_traits< InputIterator >::iterator_category category;
46 Возвращает reserve_count_for_single_pass_helper( first, last, category())
```

<a id="sym-1660630"></a>

## boost::graph::detail::count_starts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 52 · function

```
void boost::graph::detail::count_starts(KeyIterator begin,KeyIterator end,RowstartIterator starts,VerticesSize numkeys,KeyFilter key_filter,KeyTransform key_transform)
```

AST · строки 52–81

```
58 Операция — typedef typename std::iterator_traits< RowstartIterator >::value_type EdgeIndex;
63 Цикл — for (KeyIterator i = begin; i != end; ++i)
65   Если (key_filter(*i))
67     Вызывает BOOST_ASSERT(key_transform(*i) < numkeys)
68     Операция — ++starts[key_transform(*i) + 1]
74 Объявляет — EdgeIndex start_of_this_row = 0;
75 Записывает в starts[0] значение start_of_this_row
76 Цикл — for (VerticesSize i = 1; i < numkeys + 1; ++i)
78   Обновляет start_of_this_row операцией += с starts[i]
79   Записывает в starts[i] значение start_of_this_row
```

<a id="sym-1660631"></a>

## boost::graph::detail::histogram_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 87 · function

```
void boost::graph::detail::histogram_sort(KeyIterator key_begin,KeyIterator key_end,RowstartIterator rowstart,NumKeys numkeys,Value1InputIter values1_begin,Value1OutputIter values1_out,KeyFilter key_filter,KeyTransform key_transform)
```

AST · строки 87–116

```
95 Операция — typedef typename std::iterator_traits< RowstartIterator >::value_type EdgeIndex;
102 Объявляет — std::vector< EdgeIndex > current_insert_positions( rowstart, rowstart + numkeys);
104 Объявляет — Value1InputIter v1i = values1_begin;
105 Цикл — for (KeyIterator i = key_begin; i != key_end; ++i, ++v1i)
107   Если (key_filter(*i))
109     Объявляет — NumKeys source = key_transform(*i);
110     Вызывает BOOST_ASSERT(source < numkeys)
111     Объявляет — EdgeIndex insert_pos = current_insert_positions[source];
112     Операция — ++current_insert_positions[source]
113     Записывает в values1_out[insert_pos] значение *v1i
```

<a id="sym-1660632"></a>

## boost::graph::detail::histogram_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 123 · function

```
void boost::graph::detail::histogram_sort(KeyIterator key_begin,KeyIterator key_end,RowstartIterator rowstart,NumKeys numkeys,Value1InputIter values1_begin,Value1OutputIter values1_out,Value2InputIter values2_begin,Value2OutputIter values2_out,KeyFilter key_filter,KeyTransform key_transform)
```

AST · строки 123–155

```
132 Операция — typedef typename std::iterator_traits< RowstartIterator >::value_type EdgeIndex;
139 Объявляет — std::vector< EdgeIndex > current_insert_positions( rowstart, rowstart + numkeys);
141 Объявляет — Value1InputIter v1i = values1_begin;
142 Объявляет — Value2InputIter v2i = values2_begin;
143 Цикл — for (KeyIterator i = key_begin; i != key_end; ++i, ++v1i, ++v2i)
145   Если (key_filter(*i))
147     Объявляет — NumKeys source = key_transform(*i);
148     Вызывает BOOST_ASSERT(source < numkeys)
149     Объявляет — EdgeIndex insert_pos = current_insert_positions[source];
150     Операция — ++current_insert_positions[source]
151     Записывает в values1_out[insert_pos] значение *v1i
152     Записывает в values2_out[insert_pos] значение *v2i
```

<a id="sym-1660633"></a>

## boost::graph::detail::histogram_sort_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 159 · function

```
void boost::graph::detail::histogram_sort_inplace(KeyIterator key_begin,RowstartIterator rowstart,NumKeys numkeys,Value1Iter values1,KeyTransform key_transform)
```

AST · строки 159–193

```
165 Операция — typedef typename std::iterator_traits< RowstartIterator >::value_type EdgeIndex;
170 Объявляет — std::vector< EdgeIndex > insert_positions( rowstart, rowstart + numkeys);
173 Цикл — for (size_t i = 0; i < rowstart[numkeys]; ++i)
175   Вызывает BOOST_ASSERT(key_transform(key_begin[i]) < numkeys)
177   Цикл с условием — while (!(i >= rowstart[key_transform(key_begin[i])] && i < insert_positions[key_transform(key_begin[i])]))
181     Объявляет — size_t target_pos = insert_positions[key_transform(key_begin[i])]++;
183     Вызывает BOOST_ASSERT( target_pos < rowstart[key_transform(key_begin[i]) + 1])
185     Если (target_pos == i)
186       Переходит к следующей итерации — continue;
188     Объявляет — using std::swap;
189     Вызывает swap(key_begin[i], key_begin[target_pos])
190     Вызывает swap(values1[i], values1[target_pos])
```

<a id="sym-1660634"></a>

## boost::graph::detail::histogram_sort_inplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 198 · function

```
void boost::graph::detail::histogram_sort_inplace(KeyIterator key_begin,RowstartIterator rowstart,NumKeys numkeys,Value1Iter values1,Value2Iter values2,KeyTransform key_transform)
```

AST · строки 198–234

```
205 Операция — typedef typename std::iterator_traits< RowstartIterator >::value_type EdgeIndex;
210 Объявляет — std::vector< EdgeIndex > insert_positions( rowstart, rowstart + numkeys);
213 Цикл — for (size_t i = 0; i < rowstart[numkeys]; ++i)
215   Вызывает BOOST_ASSERT(key_transform(key_begin[i]) < numkeys)
217   Цикл с условием — while (!(i >= rowstart[key_transform(key_begin[i])] && i < insert_positions[key_transform(key_begin[i])]))
221     Объявляет — size_t target_pos = insert_positions[key_transform(key_begin[i])]++;
223     Вызывает BOOST_ASSERT( target_pos < rowstart[key_transform(key_begin[i]) + 1])
225     Если (target_pos == i)
226       Переходит к следующей итерации — continue;
228     Объявляет — using std::swap;
229     Вызывает swap(key_begin[i], key_begin[target_pos])
230     Вызывает swap(values1[i], values1[target_pos])
231     Вызывает swap(values2[i], values2[target_pos])
```

<a id="sym-1660635"></a>

## boost::graph::detail::split_into_separate_coords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 237 · function

```
void boost::graph::detail::split_into_separate_coords(InputIterator begin,InputIterator end,std::vector<VerticesSize> & firsts,std::vector<VerticesSize> & seconds)
```

AST · строки 237–253

```
241 Вызывает firsts.clear()
242 Вызывает seconds.clear()
243 Объявляет — size_t reserve_size = detail::reserve_count_for_single_pass(begin, end);
245 Вызывает firsts.reserve(reserve_size)
246 Вызывает seconds.reserve(reserve_size)
247 Цикл — for (; begin != end; ++begin)
249   Объявляет — std::pair< VerticesSize, VerticesSize > edge = *begin;
250   Вызывает firsts.push_back(edge.first)
251   Вызывает seconds.push_back(edge.second)
```

<a id="sym-1660636"></a>

## boost::graph::detail::split_into_separate_coords_filtered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 257 · function

```
void boost::graph::detail::split_into_separate_coords_filtered(InputIterator begin,InputIterator end,std::vector<VerticesSize> & firsts,std::vector<VerticesSize> & seconds,const SourceFilter & filter)
```

AST · строки 257–272

```
261 Вызывает firsts.clear()
262 Вызывает seconds.clear()
263 Цикл — for (; begin != end; ++begin)
265   Объявляет — std::pair< VerticesSize, VerticesSize > edge = *begin;
266   Если (filter(edge.first))
268     Вызывает firsts.push_back(edge.first)
269     Вызывает seconds.push_back(edge.second)
```

<a id="sym-1660637"></a>

## boost::graph::detail::split_into_separate_coords_filtered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 276 · function

```
void boost::graph::detail::split_into_separate_coords_filtered(InputIterator begin,InputIterator end,PropInputIterator props,std::vector<VerticesSize> & firsts,std::vector<VerticesSize> & seconds,std::vector<PropType> & props_out,const SourceFilter & filter)
```

AST · строки 276–296

```
282 Вызывает firsts.clear()
283 Вызывает seconds.clear()
284 Вызывает props_out.clear()
285 Цикл — for (; begin != end; ++begin)
287   Объявляет — std::pair< VerticesSize, VerticesSize > edge = *begin;
288   Если (filter(edge.first))
290     Вызывает firsts.push_back(edge.first)
291     Вызывает seconds.push_back(edge.second)
292     Вызывает props_out.push_back(*props)
294   Операция — ++props
```

<a id="sym-1660638"></a>

## boost::graph::detail::project1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 306 · function

```
result_type boost::graph::detail::project1st::operator ()(const Pair & p) const
```

AST · строки 306–306

```
306 Возвращает p.first
```

<a id="sym-1660639"></a>

## boost::graph::detail::project2nd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/histogram_sort.hpp, строка 312 · function

```
result_type boost::graph::detail::project2nd::operator ()(const Pair & p) const
```

AST · строки 312–312

```
312 Возвращает p.second
```

<a id="sym-1660640"></a>

## boost::detail::bidir_incidence_iterator::bidir_incidence_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 45 · function

```
boost::detail::bidir_incidence_iterator::bidir_incidence_iterator()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1660641"></a>

## boost::detail::bidir_incidence_iterator::bidir_incidence_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 46 · function

```
boost::detail::bidir_incidence_iterator::bidir_incidence_iterator(Iterator1D ii,Vertex src)
```

AST · строки 46–49

```
47 Инициализирует — : i(ii), _src(src)
48 Пустое тело функции.
```

<a id="sym-1660642"></a>

## boost::detail::bidir_incidence_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 51 · function

```
self & boost::detail::bidir_incidence_iterator::operator ++()
```

Границы Ctags · строки 51–55

```
53 Операция — ++i
54 Возвращает *this
```

<a id="sym-1660643"></a>

## boost::detail::bidir_incidence_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 56 · function

```
self boost::detail::bidir_incidence_iterator::operator ++(int)
```

AST · строки 56–61

```
58 Объявляет — self tmp = *this;
59 Операция — ++(*this)
60 Возвращает tmp
```

<a id="sym-1660644"></a>

## boost::detail::bidir_incidence_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 63 · function

```
reference boost::detail::bidir_incidence_iterator::operator *() const
```

AST · строки 63–63

```
63 Возвращает deref_helper(EdgeDir())
```

<a id="sym-1660645"></a>

## boost::detail::bidir_incidence_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 64 · function

```
self * boost::detail::bidir_incidence_iterator::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 64–64

```
64 Возвращает this
```

<a id="sym-1660646"></a>

## boost::detail::bidir_incidence_iterator::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 66 · function

```
Iterator1D & boost::detail::bidir_incidence_iterator::iter()
```

Границы Ctags · строки 66–66

```
66 Возвращает i
```

<a id="sym-1660647"></a>

## boost::detail::bidir_incidence_iterator::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 67 · function

```
const Iterator1D & boost::detail::bidir_incidence_iterator::iter() const
```

Границы Ctags · строки 67–67

```
67 Возвращает i
```

<a id="sym-1660648"></a>

## boost::detail::bidir_incidence_iterator::deref_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 73 · function

```
reference boost::detail::bidir_incidence_iterator::deref_helper(out_edge_tag) const
```

AST · строки 73–76

```
75 Возвращает edge_type(_src, (*i).get_target(), &(*i).get_property())
```

<a id="sym-1660649"></a>

## boost::detail::bidir_incidence_iterator::deref_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 77 · function

```
reference boost::detail::bidir_incidence_iterator::deref_helper(in_edge_tag) const
```

AST · строки 77–80

```
79 Возвращает edge_type((*i).get_target(), _src, &(*i).get_property())
```

<a id="sym-1660650"></a>

## boost::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 84 · function

```
bool boost::detail::operator ==(const bidir_incidence_iterator<V,E,Iter,Dir> & x,const bidir_incidence_iterator<V,E,Iter,Dir> & y)
```

Результат определяет оператор == для левого операнда x.i и правого операнда y.i.

AST · строки 84–88

```
87 Возвращает x.i == y.i
```

<a id="sym-1660651"></a>

## boost::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incidence_iterator.hpp, строка 90 · function

```
bool boost::detail::operator !=(const bidir_incidence_iterator<V,E,Iter,Dir> & x,const bidir_incidence_iterator<V,E,Iter,Dir> & y)
```

Результат определяет оператор != для левого операнда x.i и правого операнда y.i.

AST · строки 90–94

```
93 Возвращает x.i != y.i
```

<a id="sym-1660652"></a>

## boost::detail::component_index_iterator::component_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incremental_components.hpp, строка 55 · function

```
boost::detail::component_index_iterator::component_index_iterator(IndexRandomAccessIterator index_iterator,value_type begin_index)
```

AST · строки 55–59

```
57 Инициализирует — : m_index_iterator(index_iterator), m_current_index(begin_index)
58 Пустое тело функции.
```

<a id="sym-1660653"></a>

## boost::detail::component_index_iterator::component_index_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incremental_components.hpp, строка 63 · function

```
boost::detail::component_index_iterator::component_index_iterator(value_type end_index)
```

AST · строки 63–66

```
64 Инициализирует — : m_current_index(end_index)
65 Пустое тело функции.
```

<a id="sym-1660654"></a>

## boost::detail::component_index_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incremental_components.hpp, строка 68 · function

```
value_type boost::detail::component_index_iterator::operator *() const
```

AST · строки 68–68

```
68 Возвращает (m_current_index)
```

<a id="sym-1660655"></a>

## boost::detail::component_index_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incremental_components.hpp, строка 70 · function

```
self & boost::detail::component_index_iterator::operator ++()
```

Границы Ctags · строки 70–75

```
73 Записывает в m_current_index значение m_index_iterator[m_current_index]
74 Возвращает (*this)
```

<a id="sym-1660656"></a>

## boost::detail::component_index_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/incremental_components.hpp, строка 77 · function

```
bool boost::detail::component_index_iterator::operator ==(const self & other_iterator) const
```

AST · строки 77–80

```
79 Возвращает (m_current_index == *other_iterator)
```

<a id="sym-1660657"></a>

## boost::detail::vertex_indexer::index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 31 · function

```
const_map_type boost::detail::vertex_indexer::index_map(const Graph & g)
```

Возвращает результат get с аргументами vertex_index, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает get(vertex_index, g)
```

<a id="sym-1660658"></a>

## boost::detail::vertex_indexer::index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 36 · function

```
map_type boost::detail::vertex_indexer::index_map(Graph & g)
```

Возвращает результат get с аргументами vertex_index, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает get(vertex_index, g)
```

<a id="sym-1660659"></a>

## boost::detail::vertex_indexer::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 38 · function

```
value_type boost::detail::vertex_indexer::index(key_type k,const Graph & g)
```

Возвращает результат get с аргументами vertex_index, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает get(vertex_index, g, k)
```

<a id="sym-1660660"></a>

## boost::detail::edge_indexer::index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 53 · function

```
const_map_type boost::detail::edge_indexer::index_map(const Graph & g)
```

Возвращает результат get с аргументами edge_index, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает get(edge_index, g)
```

<a id="sym-1660661"></a>

## boost::detail::edge_indexer::index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 58 · function

```
map_type boost::detail::edge_indexer::index_map(Graph & g)
```

Возвращает результат get с аргументами edge_index, g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает get(edge_index, g)
```

<a id="sym-1660662"></a>

## boost::detail::edge_indexer::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/index.hpp, строка 60 · function

```
value_type boost::detail::edge_indexer::index(key_type k,const Graph & g)
```

Возвращает результат get с аргументами edge_index, g, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает get(edge_index, g, k)
```

<a id="sym-1660663"></a>

## boost::detail::indexed_vertex_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 49 · function

```
Property & boost::detail::indexed_vertex_properties::operator [](Descriptor v)
```

Границы Ctags · строки 49–52

```
51 Возвращает m_vertex_properties[get(vertex_index, derived(), v)]
```

<a id="sym-1660664"></a>

## boost::detail::indexed_vertex_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 54 · function

```
const Property & boost::detail::indexed_vertex_properties::operator [](Descriptor v) const
```

Границы Ctags · строки 54–57

```
56 Возвращает m_vertex_properties[get(vertex_index, derived(), v)]
```

<a id="sym-1660665"></a>

## boost::detail::indexed_vertex_properties::get_vertex_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 59 · function

```
vertex_map_type boost::detail::indexed_vertex_properties::get_vertex_bundle(const IndexMap & index_map=IndexMap ())
```

AST · строки 59–63

```
62 Возвращает vertex_map_type(m_vertex_properties.begin(), index_map)
```

<a id="sym-1660666"></a>

## boost::detail::indexed_vertex_properties::get_vertex_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 65 · function

```
const_vertex_map_type boost::detail::indexed_vertex_properties::get_vertex_bundle(const IndexMap & index_map=IndexMap ()) const
```

AST · строки 65–70

```
68 Возвращает const_vertex_map_type( m_vertex_properties.begin(), index_map)
```

<a id="sym-1660667"></a>

## boost::detail::indexed_vertex_properties::indexed_vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 74 · function

```
boost::detail::indexed_vertex_properties::indexed_vertex_properties()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1660668"></a>

## boost::detail::indexed_vertex_properties::indexed_vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 77 · function

```
boost::detail::indexed_vertex_properties::indexed_vertex_properties(std::size_t n)
```

AST · строки 77–77

```
77 Инициализирует — : m_vertex_properties(n)
77 Пустое тело функции.
```

<a id="sym-1660669"></a>

## boost::detail::indexed_vertex_properties::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 81 · function

```
void boost::detail::indexed_vertex_properties::clear()
```

Передаёт управление m_vertex_properties.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает m_vertex_properties.clear()
```

<a id="sym-1660670"></a>

## boost::detail::indexed_vertex_properties::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 84 · function

```
void boost::detail::indexed_vertex_properties::resize(std::size_t n)
```

Передаёт управление m_vertex_properties.resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает m_vertex_properties.resize(n)
```

<a id="sym-1660671"></a>

## boost::detail::indexed_vertex_properties::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 87 · function

```
void boost::detail::indexed_vertex_properties::reserve(std::size_t n)
```

Передаёт управление m_vertex_properties.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает m_vertex_properties.reserve(n)
```

<a id="sym-1660672"></a>

## boost::detail::indexed_vertex_properties::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 90 · function

```
void boost::detail::indexed_vertex_properties::push_back(const Property & prop)
```

Передаёт управление m_vertex_properties.push_back с аргументами prop. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает m_vertex_properties.push_back(prop)
```

<a id="sym-1660673"></a>

## boost::detail::indexed_vertex_properties::write_by_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 96 · function

```
void boost::detail::indexed_vertex_properties::write_by_index(std::size_t idx,const Property & prop)
```

AST · строки 96–99

```
98 Записывает в m_vertex_properties[idx] значение prop
```

<a id="sym-1660674"></a>

## boost::detail::indexed_vertex_properties::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 102 · function

```
Derived & boost::detail::indexed_vertex_properties::derived()
```

Границы Ctags · строки 102–102

```
102 Возвращает *static_cast< Derived* >(this)
```

<a id="sym-1660675"></a>

## boost::detail::indexed_vertex_properties::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 104 · function

```
const Derived & boost::detail::indexed_vertex_properties::derived() const
```

Границы Ctags · строки 104–107

```
106 Возвращает *static_cast< const Derived* >(this)
```

<a id="sym-1660676"></a>

## boost::detail::indexed_vertex_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 126 · function

```
secret boost::detail::indexed_vertex_properties::operator [](secret)
```

Возвращает результат secret без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает secret()
```

<a id="sym-1660677"></a>

## boost::detail::indexed_vertex_properties::get_vertex_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 128 · function

```
vertex_map_type boost::detail::indexed_vertex_properties::get_vertex_bundle() const
```

Возвращает результат vertex_map_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает vertex_map_type()
```

<a id="sym-1660678"></a>

## boost::detail::indexed_vertex_properties::indexed_vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 132 · function

```
boost::detail::indexed_vertex_properties::indexed_vertex_properties()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1660679"></a>

## boost::detail::indexed_vertex_properties::indexed_vertex_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 133 · function

```
boost::detail::indexed_vertex_properties::indexed_vertex_properties(std::size_t)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1660680"></a>

## boost::detail::indexed_vertex_properties::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 136 · function

```
void boost::detail::indexed_vertex_properties::clear()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1660681"></a>

## boost::detail::indexed_vertex_properties::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 137 · function

```
void boost::detail::indexed_vertex_properties::resize(std::size_t)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1660682"></a>

## boost::detail::indexed_vertex_properties::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 138 · function

```
void boost::detail::indexed_vertex_properties::reserve(std::size_t)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1660683"></a>

## boost::detail::indexed_edge_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 157 · function

```
Property & boost::detail::indexed_edge_properties::operator [](Descriptor v)
```

Границы Ctags · строки 157–160

```
159 Возвращает m_edge_properties[get(edge_index, derived(), v)]
```

<a id="sym-1660684"></a>

## boost::detail::indexed_edge_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 162 · function

```
const Property & boost::detail::indexed_edge_properties::operator [](Descriptor v) const
```

Границы Ctags · строки 162–165

```
164 Возвращает m_edge_properties[get(edge_index, derived(), v)]
```

<a id="sym-1660685"></a>

## boost::detail::indexed_edge_properties::get_edge_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 167 · function

```
edge_map_type boost::detail::indexed_edge_properties::get_edge_bundle(const IndexMap & index_map=IndexMap ())
```

AST · строки 167–170

```
169 Возвращает edge_map_type(m_edge_properties.begin(), index_map)
```

<a id="sym-1660686"></a>

## boost::detail::indexed_edge_properties::get_edge_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 172 · function

```
const_edge_map_type boost::detail::indexed_edge_properties::get_edge_bundle(const IndexMap & index_map=IndexMap ()) const
```

AST · строки 172–176

```
175 Возвращает const_edge_map_type(m_edge_properties.begin(), index_map)
```

<a id="sym-1660687"></a>

## boost::detail::indexed_edge_properties::indexed_edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 180 · function

```
boost::detail::indexed_edge_properties::indexed_edge_properties()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1660688"></a>

## boost::detail::indexed_edge_properties::indexed_edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 183 · function

```
boost::detail::indexed_edge_properties::indexed_edge_properties(std::size_t n)
```

AST · строки 183–183

```
183 Инициализирует — : m_edge_properties(n)
183 Пустое тело функции.
```

<a id="sym-1660689"></a>

## boost::detail::indexed_edge_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 186 · function

```
std::size_t boost::detail::indexed_edge_properties::size() const
```

Возвращает результат m_edge_properties.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает m_edge_properties.size()
```

<a id="sym-1660690"></a>

## boost::detail::indexed_edge_properties::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 189 · function

```
void boost::detail::indexed_edge_properties::clear()
```

Передаёт управление m_edge_properties.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–189

```
189 Вызывает m_edge_properties.clear()
```

<a id="sym-1660691"></a>

## boost::detail::indexed_edge_properties::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 192 · function

```
void boost::detail::indexed_edge_properties::resize(std::size_t n)
```

Передаёт управление m_edge_properties.resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает m_edge_properties.resize(n)
```

<a id="sym-1660692"></a>

## boost::detail::indexed_edge_properties::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 195 · function

```
void boost::detail::indexed_edge_properties::reserve(std::size_t n)
```

Передаёт управление m_edge_properties.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает m_edge_properties.reserve(n)
```

<a id="sym-1660693"></a>

## boost::detail::indexed_edge_properties::write_by_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 198 · function

```
void boost::detail::indexed_edge_properties::write_by_index(std::size_t idx,const Property & prop)
```

AST · строки 198–201

```
200 Записывает в m_edge_properties[idx] значение prop
```

<a id="sym-1660694"></a>

## boost::detail::indexed_edge_properties::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 205 · function

```
void boost::detail::indexed_edge_properties::push_back(const Property & prop)
```

Передаёт управление m_edge_properties.push_back с аргументами prop. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает m_edge_properties.push_back(prop)
```

<a id="sym-1660695"></a>

## boost::detail::indexed_edge_properties::move_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 211 · function

```
void boost::detail::indexed_edge_properties::move_range(std::size_t src_begin,std::size_t src_end,std::size_t dest_begin)
```

AST · строки 211–217

```
214 Вызывает std::copy_backward(m_edge_properties.begin() + src_begin, m_edge_properties.begin() + src_end, m_edge_properties.begin() + dest_begin + (src_end - src_begin))
```

<a id="sym-1660696"></a>

## boost::detail::indexed_edge_properties::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 220 · function

```
iterator boost::detail::indexed_edge_properties::begin()
```

Возвращает результат m_edge_properties.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает m_edge_properties.begin()
```

<a id="sym-1660697"></a>

## boost::detail::indexed_edge_properties::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 221 · function

```
iterator boost::detail::indexed_edge_properties::end()
```

Возвращает результат m_edge_properties.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает m_edge_properties.end()
```

<a id="sym-1660698"></a>

## boost::detail::indexed_edge_properties::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 225 · function

```
Derived & boost::detail::indexed_edge_properties::derived()
```

Границы Ctags · строки 225–225

```
225 Возвращает *static_cast< Derived* >(this)
```

<a id="sym-1660699"></a>

## boost::detail::indexed_edge_properties::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 227 · function

```
const Derived & boost::detail::indexed_edge_properties::derived() const
```

Границы Ctags · строки 227–230

```
229 Возвращает *static_cast< const Derived* >(this)
```

<a id="sym-1660700"></a>

## boost::detail::dummy_no_property_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 241 · function

```
no_property & boost::detail::dummy_no_property_iterator::dereference() const
```

Границы Ctags · строки 241–241

```
241 Возвращает prop
```

<a id="sym-1660701"></a>

## boost::detail::dummy_no_property_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 242 · function

```
bool boost::detail::dummy_no_property_iterator::equal(const dummy_no_property_iterator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 242–242

```
242 Возвращает true
```

<a id="sym-1660702"></a>

## boost::detail::dummy_no_property_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 243 · function

```
void boost::detail::dummy_no_property_iterator::increment()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1660703"></a>

## boost::detail::dummy_no_property_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 244 · function

```
void boost::detail::dummy_no_property_iterator::decrement()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1660704"></a>

## boost::detail::dummy_no_property_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 245 · function

```
void boost::detail::dummy_no_property_iterator::advance(std::ptrdiff_t)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1660705"></a>

## boost::detail::dummy_no_property_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 246 · function

```
std::ptrdiff_t boost::detail::dummy_no_property_iterator::distance_to(const dummy_no_property_iterator) const
```

AST · строки 246–249

```
248 Возвращает 0
```

<a id="sym-1660706"></a>

## boost::detail::indexed_edge_properties::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 266 · function

```
secret boost::detail::indexed_edge_properties::operator [](secret)
```

Возвращает результат secret без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает secret()
```

<a id="sym-1660707"></a>

## boost::detail::indexed_edge_properties::write_by_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 267 · function

```
void boost::detail::indexed_edge_properties::write_by_index(std::size_t,const no_property &)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1660708"></a>

## boost::detail::indexed_edge_properties::get_edge_bundle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 269 · function

```
edge_map_type boost::detail::indexed_edge_properties::get_edge_bundle(const IndexMap &=IndexMap ()) const
```

Возвращает результат edge_map_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает edge_map_type()
```

<a id="sym-1660709"></a>

## boost::detail::indexed_edge_properties::indexed_edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 276 · function

```
boost::detail::indexed_edge_properties::indexed_edge_properties()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1660710"></a>

## boost::detail::indexed_edge_properties::indexed_edge_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 277 · function

```
boost::detail::indexed_edge_properties::indexed_edge_properties(std::size_t)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1660711"></a>

## boost::detail::indexed_edge_properties::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 278 · function

```
std::size_t boost::detail::indexed_edge_properties::size() const
```

AST · строки 278–278

```
278 Возвращает 0
```

<a id="sym-1660712"></a>

## boost::detail::indexed_edge_properties::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 279 · function

```
void boost::detail::indexed_edge_properties::clear()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1660713"></a>

## boost::detail::indexed_edge_properties::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 280 · function

```
void boost::detail::indexed_edge_properties::resize(std::size_t)
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1660714"></a>

## boost::detail::indexed_edge_properties::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 281 · function

```
void boost::detail::indexed_edge_properties::reserve(std::size_t)
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-1660715"></a>

## boost::detail::indexed_edge_properties::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 284 · function

```
void boost::detail::indexed_edge_properties::push_back(const edge_push_back_type &)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1660716"></a>

## boost::detail::indexed_edge_properties::move_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 285 · function

```
void boost::detail::indexed_edge_properties::move_range(std::size_t,std::size_t,std::size_t)
```

AST · строки 285–288

```
287 Пустое тело функции.
```

<a id="sym-1660717"></a>

## boost::detail::indexed_edge_properties::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 291 · function

```
iterator boost::detail::indexed_edge_properties::begin()
```

Возвращает результат dummy_no_property_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает dummy_no_property_iterator()
```

<a id="sym-1660718"></a>

## boost::detail::indexed_edge_properties::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/indexed_properties.hpp, строка 292 · function

```
iterator boost::detail::indexed_edge_properties::end()
```

Возвращает результат dummy_no_property_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает dummy_no_property_iterator()
```

<a id="sym-1660719"></a>

## boost::detail::slist_insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 32 · function

```
Node boost::detail::slist_insert_after(Node pos,Node x,Next next)
```

AST · строки 32–37

```
34 Записывает в next(x) значение next(pos)
35 Записывает в next(pos) значение x
36 Возвращает x
```

<a id="sym-1660720"></a>

## boost::detail::slist_remove_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 41 · function

```
Node boost::detail::slist_remove_after(Node pos,Next next)
```

AST · строки 41–46

```
43 Объявляет — Node n = next(pos);
44 Записывает в next(pos) значение next(n)
45 Возвращает n
```

<a id="sym-1660721"></a>

## boost::detail::slist_remove_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 49 · function

```
Node boost::detail::slist_remove_range(Node before_first,Node last,Next next)
```

AST · строки 49–53

```
51 Записывает в next(before_first) значение last
52 Возвращает last
```

<a id="sym-1660722"></a>

## boost::detail::slist_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 56 · function

```
Node boost::detail::slist_previous(Node head,Node x,Node empty,Next next)
```

AST · строки 56–61

```
58 Цикл с условием — while (head != empty && next(head) != x)
59   Записывает в head значение next(head)
60 Возвращает head
```

<a id="sym-1660723"></a>

## boost::detail::slist_splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 64 · function

```
void boost::detail::slist_splice_after(Node pos,Node before_first,Node before_last,Next next)
```

AST · строки 64–75

```
67 Если (pos != before_first && pos != before_last)
69   Объявляет — Node first = next(before_first);
70   Объявляет — Node after = next(pos);
71   Записывает в next(before_first) значение next(before_last)
72   Записывает в next(pos) значение first
73   Записывает в next(before_last) значение after
```

<a id="sym-1660724"></a>

## boost::detail::slist_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 78 · function

```
Node boost::detail::slist_reverse(Node node,Node empty,Next next)
```

AST · строки 78–91

```
80 Объявляет — Node result = node;
81 Записывает в node значение next(node)
82 Записывает в next(result) значение empty
83 Цикл с условием — while (node)
85   Объявляет — Node next = next(node);
86   Записывает в next(node) значение result
87   Записывает в result значение node
88   Записывает в node значение next
90 Возвращает result
```

<a id="sym-1660725"></a>

## boost::detail::slist_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 94 · function

```
std::size_t boost::detail::slist_size(Node head,Node empty,Next next)
```

AST · строки 94–100

```
96 Объявляет — std::size_t s = 0;
97 Цикл — for (; head != empty; head = next(head))
98   Операция — ++s
99 Возвращает s
```

<a id="sym-1660726"></a>

## boost::detail::slist_iterator_policies::slist_iterator_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 105 · function

```
boost::detail::slist_iterator_policies::slist_iterator_policies(const Next & n,const Data & d)
```

AST · строки 105–108

```
106 Инициализирует — : m_next(n), m_data(d)
107 Пустое тело функции.
```

<a id="sym-1660727"></a>

## boost::detail::slist_iterator_policies::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 111 · function

```
Reference boost::detail::slist_iterator_policies::dereference(type<Reference>,const Node & x) const
```

Возвращает результат m_data с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает m_data(x)
```

<a id="sym-1660728"></a>

## boost::detail::slist_iterator_policies::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 116 · function

```
void boost::detail::slist_iterator_policies::increment(Node & x) const
```

AST · строки 116–116

```
116 Записывает в x значение m_next(x)
```

<a id="sym-1660729"></a>

## boost::detail::slist_iterator_policies::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 118 · function

```
bool boost::detail::slist_iterator_policies::equal(Node & x,Node & y) const
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 118–121

```
120 Возвращает x == y
```

<a id="sym-1660730"></a>

## boost::detail::dlist_insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 132 · function

```
void boost::detail::dlist_insert_before(Node pos,Node x,Next next,Prev prev)
```

AST · строки 132–138

```
134 Записывает в next(x) значение pos
135 Записывает в prev(x) значение prev(pos)
136 Записывает в next(prev(pos)) значение x
137 Записывает в prev(pos) значение x
```

<a id="sym-1660731"></a>

## boost::detail::dlist_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 141 · function

```
void boost::detail::dlist_remove(Node pos,Next next,Prev prev)
```

AST · строки 141–147

```
143 Объявляет — Node next_node = next(pos);
144 Объявляет — Node prev_node = prev(pos);
145 Записывает в next(prev_node) значение next_node
146 Записывает в prev(next_node) значение prev_node
```

<a id="sym-1660732"></a>

## boost::detail::dlist_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 152 · function

```
void boost::detail::dlist_clear(Node sentinel,Delete del)
```

AST · строки 152–162

```
154 Объявляет — Node i, tmp;
155 Записывает в i значение next(sentinel)
156 Цикл с условием — while (i != sentinel)
158   Записывает в tmp значение i
159   Записывает в i значение next(i)
160   Вызывает del(tmp)
```

<a id="sym-1660733"></a>

## boost::detail::dlist_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 164 · function

```
bool boost::detail::dlist_empty(Node dummy)
```

AST · строки 164–167

```
166 Возвращает next(dummy) == dummy
```

<a id="sym-1660734"></a>

## boost::detail::dlist_transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 170 · function

```
void boost::detail::dlist_transfer(Node pos,Node first,Node last,Next next,Prev prev)
```

AST · строки 170–185

```
172 Если (pos != last)
175   Записывает в next(prev(last)) значение pos
176   Записывает в next(prev(first)) значение last
177   Записывает в next(prev(pos)) значение first
180   Объявляет — Node tmp = prev(pos);
181   Записывает в prev(pos) значение prev(last)
182   Записывает в prev(last) значение prev(first)
183   Записывает в prev(first) значение tmp
```

<a id="sym-1660735"></a>

## boost::detail::dlist_iterator_policies::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 193 · function

```
void boost::detail::dlist_iterator_policies::decrement(Node & x) const
```

AST · строки 193–193

```
193 Записывает в x значение m_prev(x)
```

<a id="sym-1660736"></a>

## boost::detail::dlist_iterator_policies::dlist_iterator_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/list_base.hpp, строка 195 · function

```
boost::detail::dlist_iterator_policies::dlist_iterator_policies(Next n,Prev p,Data d)
```

AST · строки 195–197

```
195 Инициализирует — : Base(n, d), m_prev(p)
196 Пустое тело функции.
```

<a id="sym-1660737"></a>

## boost::permute_serial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 19 · function

```
void boost::permute_serial(Iter1 permuter,Iter1 last,Iter2 result)
```

AST с фрагментами · строки 19–35

```
21 Ветка препроцессора — #ifdef BOOST_NO_STD_ITERATOR_TRAITS
22   Фрагмент с неоднозначным синтаксисом — typedef std::ptrdiff_t D :
23   Ветка препроцессора — #else
24     Операция — typedef typename std::iterator_traits< Iter1 >::difference_type D;
27 Объявляет — D n = 0;
29 Цикл с условием — while (permuter != last)
31   Вызывает std::swap(result[n], result[*permuter])
32   Операция — ++n
33   Операция — ++permuter
```

<a id="sym-1660738"></a>

## boost::permute_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 38 · function

```
void boost::permute_copy(InIter first,InIter last,RandIterP p,RandIterR result)
```

AST с фрагментами · строки 38–47

```
40 Ветка препроцессора — #ifdef BOOST_NO_STD_ITERATOR_TRAITS
41   Операция — typedef std::ptrdiff_t i = 0;
42   Ветка препроцессора — #else
43     Объявляет — typename std::iterator_traits< RandIterP >::difference_type i = 0;
45 Цикл — for (; first != last; ++first, ++i)
46   Записывает в result[p[i]] значение *first
```

<a id="sym-1660739"></a>

## boost::detail::permute_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 53 · function

```
void boost::detail::permute_helper(RandIter first,RandIter last,RandIterPerm p,D,T)
```

AST · строки 53–76

```
55 Объявляет — D i = 0, pi, n = last - first, cycle_start;
56 Объявляет — T tmp;
57 Объявляет — std::vector< int > visited(n, false);
59 Цикл с условием — while (i != n)
61   Записывает в cycle_start значение i
62   Записывает в tmp значение first[i]
63   Тело цикла — do
65     Записывает в pi значение p[i]
66     Записывает в visited[pi] значение true
67     Вызывает std::swap(tmp, first[pi])
68     Записывает в i значение pi
63   Условие продолжения — (i != cycle_start)
72   Цикл — for (i = 0; i < n; ++i)
73     Если (visited[i] == false)
74       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1660740"></a>

## boost::permute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 81 · function

```
void boost::permute(RandIter first,RandIter last,RandIterPerm p)
```

Передаёт управление detail::permute_helper с аргументами first, last, p, last - first, *first. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает detail::permute_helper(first, last, p, last - first, *first)
```

<a id="sym-1660741"></a>

## boost::invert_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 91 · function

```
void boost::invert_permutation(PermIter X,PermIter Xend)
```

AST с фрагментами · строки 91–120

```
93 Ветка препроцессора — #ifdef BOOST_NO_STD_ITERATOR_TRAITS
94   Фрагмент с неоднозначным синтаксисом — typedef std::ptrdiff_t T :
95   Ветка препроцессора — #else
96     Операция — typedef typename std::iterator_traits< PermIter >::value_type T;
98 Объявляет — T n = Xend - X;
100 Объявляет — T m = n;
101 Объявляет — T j = -1;
103 Цикл с условием — while (m > 0)
105   Объявляет — T i = X[m - 1] + 1;
106   Если (i > 0)
108     Тело цикла — do
110       Записывает в X[m - 1] значение j - 1
111       Записывает в j значение -m
112       Записывает в m значение i
113       Записывает в i значение X[m - 1] + 1
108     Условие продолжения — (i > 0)
115     Записывает в i значение j
117   Записывает в X[m - 1] значение -i - 1
118   Операция — --m
```

<a id="sym-1660742"></a>

## boost::serialize_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 126 · function

```
void boost::serialize_permutation(Iter1 q,Iter1 q_end,Iter2 q_inv,Iter3 p)
```

AST · строки 126–146

```
128 Ветка препроцессора — #ifdef BOOST_NO_STD_ITERATOR_TRAITS
129   Операция — typedef std::ptrdiff_t P1;
130   Операция — typedef std::ptrdiff_t P2;
131   Операция — typedef std::ptrdiff_t D;
132   Ветка препроцессора — #else
133     Операция — typedef typename std::iterator_traits< Iter1 >::value_type P1;
134     Операция — typedef typename std::iterator_traits< Iter2 >::value_type P2;
135     Операция — typedef typename std::iterator_traits< Iter1 >::difference_type D;
137 Объявляет — D n = q_end - q;
138 Цикл — for (D i = 0; i < n; ++i)
140   Объявляет — P1 qi = q[i];
141   Объявляет — P2 qii = q_inv[i];
142   Записывает в *p++ значение qii
143   Вызывает std::swap(q[i], q[qii])
144   Вызывает std::swap(q_inv[i], q_inv[qi])
```

<a id="sym-1660743"></a>

## boost::merge_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 150 · function

```
void boost::merge_sort(Iter first,Iter last,Compare cmp)
```

AST · строки 150–159

```
152 Если (first + 1 < last)
154   Объявляет — Iter mid = first + (last - first) / 2;
155   Вызывает merge_sort(first, mid, cmp)
156   Вызывает merge_sort(mid, last, cmp)
157   Вызывает std::inplace_merge(first, mid, last, cmp)
```

<a id="sym-1660744"></a>

## boost::sortp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 164 · function

```
void boost::sortp(Iter first,Iter last,IterP p,Cmp cmp,Alloc alloc)
```

AST · строки 164–176

```
166 Операция — typedef typename std::iterator_traits< IterP >::value_type P;
167 Операция — typedef typename std::iterator_traits< IterP >::difference_type D;
168 Объявляет — D n = last - first;
169 Объявляет — std::vector< P, Alloc > q(n);
170 Цикл — for (D i = 0; i < n; ++i)
171   Записывает в q[i] значение i
172 Вызывает std::sort(make_shadow_iter(first, q.begin()), make_shadow_iter(last, q.end()), shadow_cmp< Cmp >(cmp))
174 Вызывает invert_permutation(q.begin(), q.end())
175 Вызывает std::copy(q.begin(), q.end(), p)
```

<a id="sym-1660745"></a>

## boost::sortp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 179 · function

```
void boost::sortp(Iter first,Iter last,IterP p,Cmp cmp)
```

AST · строки 179–183

```
181 Операция — typedef typename std::iterator_traits< IterP >::value_type P;
182 Вызывает sortp(first, last, p, cmp, std::allocator< P >())
```

<a id="sym-1660746"></a>

## boost::sortp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 186 · function

```
void boost::sortp(Iter first,Iter last,IterP p)
```

AST · строки 186–191

```
188 Операция — typedef typename std::iterator_traits< Iter >::value_type T;
189 Операция — typedef typename std::iterator_traits< IterP >::value_type P;
190 Вызывает sortp(first, last, p, std::less< T >(), std::allocator< P >())
```

<a id="sym-1660747"></a>

## boost::sortv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/permutation.hpp, строка 194 · function

```
void boost::sortv(Iter first,Iter last,IterP p,Cmp cmp,Alloc alloc)
```

AST · строки 194–207

```
196 Операция — typedef typename std::iterator_traits< IterP >::value_type P;
197 Операция — typedef typename std::iterator_traits< IterP >::difference_type D;
198 Объявляет — D n = last - first;
199 Объявляет — std::vector< P, Alloc > q(n), q_inv(n);
200 Цикл — for (D i = 0; i < n; ++i)
201   Записывает в q_inv[i] значение i
202 Вызывает std::sort(make_shadow_iter(first, q_inv.begin()), make_shadow_iter(last, q_inv.end()), shadow_cmp< Cmp >(cmp))
204 Вызывает std::copy(q_inv, q_inv.end(), q.begin())
205 Вызывает invert_permutation(q.begin(), q.end())
206 Вызывает serialize_permutation(q.begin(), q.end(), q_inv.end(), p)
```

<a id="sym-1660748"></a>

## boost::read_graphviz_detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 60 · function

```
bool boost::read_graphviz_detail::operator ==(const node_and_port & a,const node_and_port & b)
```

AST · строки 60–65

```
63 Возвращает a.name == b.name && a.angle == b.angle && a.location == b.location
```

<a id="sym-1660749"></a>

## boost::read_graphviz_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 67 · function

```
bool boost::read_graphviz_detail::operator <(const node_and_port & a,const node_and_port & b)
```

AST · строки 67–75

```
70 Если (a.name != b.name)
71   Возвращает a.name < b.name
72 Если (a.angle != b.angle)
73   Возвращает a.angle < b.angle
74 Возвращает a.location < b.location
```

<a id="sym-1660750"></a>

## boost::read_graphviz_detail::parse_graphviz_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 95 · prototype

```
void boost::read_graphviz_detail::parse_graphviz_from_string(const std::string & str,parser_result & result,bool want_directed)
```

Комментарий исходника

```
The actual parser, from libs/graph/src/read_graphviz_new.cpp
```

<a id="sym-1660751"></a>

## boost::read_graphviz_detail::translate_results_to_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 99 · prototype

```
void boost::read_graphviz_detail::translate_results_to_graph(const parser_result & r,::boost::detail::graph::mutate_graph * mg)
```

Комментарий исходника

```
Translate from those results to a graph
```

<a id="sym-1660752"></a>

## boost::detail::graph::read_graphviz_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 108 · prototype

```
BOOST_GRAPH_DECL bool boost::detail::graph::read_graphviz_new(const std::string & str,boost::detail::graph::mutate_graph * mg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1660753"></a>

## boost::read_graphviz_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_new.hpp, строка 114 · function

```
bool boost::read_graphviz_new(const std::string & str,MutableGraph & graph,boost::dynamic_properties & dp,std::string const & node_id="node_id")
```

AST · строки 114–120

```
117 Объявляет — boost::detail::graph::mutate_graph_impl< MutableGraph > mg( graph, dp, node_id);
119 Возвращает detail::graph::read_graphviz_new(str, &mg)
```

<a id="sym-1660754"></a>

## phoenix::binary_operator::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 66 · function

```
result_type phoenix::binary_operator::eval(std::map<TK,T0> & container,T1 const & index)
```

Возвращает результат индексирования container значением index. Проверка допустимости индекса внутри оператора [] зависит от типа container.

AST · строки 66–69

```
68 Возвращает container[index]
```

<a id="sym-1660755"></a>

## boost::detail::graph::dot_grammar::dot_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 153 · function

```
boost::detail::graph::dot_grammar::dot_grammar(mutate_graph & graph)
```

AST · строки 153–153

```
153 Инициализирует — : graph_(graph)
153 Пустое тело функции.
```

<a id="sym-1660756"></a>

## boost::detail::graph::dot_grammar::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 158 · function

```
boost::detail::graph::dot_grammar::definition::definition(dot_grammar const & self)
```

AST с фрагментами · строки 158–283

```
159 Инициализирует — : self(self), subgraph_depth(0), keyword_p("0-9a-zA-Z_")
161 Объявляет — using namespace boost::spirit::classic;
162 Объявляет — using namespace phoenix;
167 Записывает в ID значение (lexeme_d[( (alpha_p | ch_p('_')) >> *(alnum_p | ch_p('_')))] | real_p | lexeme_d[confix_p('"', *c_escape_ch_p, '"')] | comment_nest_p('<', '>'))[ID.name = construct_< std::string >(arg1, arg2)]
173 Записывает в a_list значение list_p( ID[((a_list.key = arg1), (a_list.value = "true"))] >> !( ch_p('=') >> ID[a_list.value = arg1])[phoenix::bind( &definition::call_prop_actor)( var(*this), a_list.key, a_list.value)], !ch_p(','))
180 Записывает в attr_list значение +(ch_p('[') >> !a_list >> ch_p(']'))
183 Записывает в port_location значение (ch_p(':') >> ID) | (ch_p(':') >> ch_p('(') >> ID >> ch_p(',') >> ID >> ch_p(')'))
187 Записывает в port_angle значение ch_p('@') >> ID
189 Записывает в port значение port_location >> (!port_angle) | port_angle >> (!port_location)
192 Записывает в node_id значение (ID[node_id.name = arg1] >> (!port))[phoenix::bind( &definition::memoize_node)(var(*this))]
196 Записывает в graph_stmt значение (ID[graph_stmt.key = arg1] >> ch_p('=') >> ID[graph_stmt.value = arg1])[phoenix::bind( &definition::call_graph_prop)(var(*this), graph_stmt.key, graph_stmt.value)]
201 Записывает в attr_stmt значение (as_lower_d[keyword_p("graph")] >> attr_list(actor_t( phoenix::bind(&definition::default_graph_prop)( var(*this), arg1, arg2)))) | (as_lower_d[keyword_p("node")] >> attr_list(actor_t( phoenix::bind(&definition::default_node_prop)( var(*this), arg1, arg2)))) | (as_lower_d[keyword_p("edge")] >> attr_list(actor_t( phoenix::bind(&definition::default_edge_prop)( var(*this), arg1, arg2))))
214 Записывает в edgeop значение ch_p('-') >> ch_p(boost::ref(edge_head))
216 Записывает в edgeRHS значение +(edgeop[((data_stmt.sources = data_stmt.dests), (data_stmt.dests = construct_< nodes_t >()))] >> (subgraph[data_stmt.dests = arg1] | node_id[phoenix::bind(&definition::insert_node)( var(*this), data_stmt.dests, arg1)]) [phoenix::bind(&definition::activate_edge)( var(*this), data_stmt.sources, data_stmt.dests, var(edges), var(default_edge_props))])
227 Записывает в data_stmt значение (subgraph[((data_stmt.dests = arg1), // will get moved in rhs (data_stmt.saw_node = false))] | node_id[((phoenix::bind( &definition::insert_node)( var(*this), data_stmt.dests, arg1)), (data_stmt.saw_node = true), #ifdef BOOST_GRAPH_DEBUG (std::cout << val("AcTive Node: ") << arg1 << "\n"), #endif // BOOST_GRAPH_DEBUG (data_stmt.active_node = arg1))]) >> if_p(edgeRHS)[!attr_list(actor_t(phoenix::bind( &definition::edge_prop)( var(*this), arg1, arg2)))] .else_p[if_p(data_stmt.saw_node)[!attr_list( actor_t(phoenix::bind( &definition::node_prop)(var(*this), arg1, arg2)))] // otherwise it's a subgraph, // nothing more to do. ]
250 Записывает в stmt значение graph_stmt | attr_stmt | data_stmt
252 Записывает в stmt_list значение *(stmt >> !ch_p(';'))
254 Записывает в subgraph значение !(as_lower_d[keyword_p("subgraph")] >> (!ID[((subgraph.name = arg1), (subgraph.nodes = (var(subgraph_nodes))[arg1]), (subgraph.edges = (var(subgraph_edges))[arg1]))])) >> ch_p('{')[++var(subgraph_depth)] >> stmt_list >> ch_p('}')[--var(subgraph_depth)] [(var(subgraph_nodes))[subgraph.name] = subgraph.nodes] [(var(subgraph_edges))[subgraph.name] = subgraph.edges] | as_lower_d[keyword_p("subgraph")] >> ID[((subgraph.nodes = (var(subgraph_nodes))[arg1]), (subgraph.edges = (var(subgraph_edges))[arg1]))]
272 Записывает в the_grammar значение (!as_lower_d[keyword_p("strict")]) >> (as_lower_d[keyword_p( "graph")][((var(edge_head) = '-'), (phoenix::bind(&definition::check_undirected)( var(*this))))] | as_lower_d[keyword_p( "digraph")][((var(edge_head) = '>'), (phoenix::bind(&definition::check_directed)( var(*this))))]) >> (!ID) >> ch_p('{') >> stmt_list >> ch_p('}')
```

<a id="sym-1660757"></a>

## boost::detail::graph::dot_grammar::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 287 · function

```
rule_t const & boost::detail::graph::dot_grammar::definition::start() const
```

Границы Ctags · строки 287–287

```
287 Возвращает the_grammar
```

<a id="sym-1660758"></a>

## boost::detail::graph::dot_grammar::definition::check_undirected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 293 · function

```
void boost::detail::graph::dot_grammar::definition::check_undirected()
```

AST · строки 293–297

```
295 Если (self.graph_.is_directed())
296   Вызывает boost::throw_exception(boost::undirected_graph_error())
```

<a id="sym-1660759"></a>

## boost::detail::graph::dot_grammar::definition::check_directed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 299 · function

```
void boost::detail::graph::dot_grammar::definition::check_directed()
```

AST · строки 299–303

```
301 Если (!self.graph_.is_directed())
302   Вызывает boost::throw_exception(boost::directed_graph_error())
```

<a id="sym-1660760"></a>

## boost::detail::graph::dot_grammar::definition::memoize_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 305 · function

```
void boost::detail::graph::dot_grammar::definition::memoize_node()
```

AST · строки 305–346

```
307 Объявляет — id_t const& node = node_id.name();
308 Объявляет — props_t& node_props = default_node_props;
310 Если (nodes.find(node) == nodes.end())
312   Вызывает nodes.insert(node)
313   Вызывает self.graph_.do_add_vertex(node)
315   Вызывает node_map.insert(std::make_pair(node, ids_t()))
317   Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
318     Операция — std::cout << "Add new node " << node << std::endl
322   Цикл — for (props_t::iterator i = node_props.begin(); i != node_props.end(); ++i)
325     Вызывает set_node_property(node, i->first, i->second)
327   Если (subgraph_depth > 0)
329     Вызывает subgraph.nodes().insert(node)
331     Объявляет — props_t& props = subgraph_node_props[subgraph.name()];
333     Цикл — for (props_t::iterator i = props.begin(); i != props.end(); ++i)
336       Вызывает set_node_property(node, i->first, i->second)
340 Иначе
342   Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
343     Операция — std::cout << "See node " << node << std::endl
```

<a id="sym-1660761"></a>

## boost::detail::graph::dot_grammar::definition::activate_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 348 · function

```
void boost::detail::graph::dot_grammar::definition::activate_edge(nodes_t & sources,nodes_t & dests,edges_t & edges,props_t & edge_props)
```

AST · строки 348–393

```
351 Объявляет — edge_stack_t& edge_stack = data_stmt.edge_stack();
352 Цикл — for (nodes_t::iterator i = sources.begin(); i != sources.end(); ++i)
355   Цикл — for (nodes_t::iterator j = dests.begin(); j != dests.end(); ++j)
359     Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
360       Операция — std::cout << "Edge " << *i << " to " << *j << std::endl
364     Объявляет — edge_t edge = edge_t::new_edge();
365     Вызывает edge_stack.push_back(edge)
366     Вызывает edges.insert(edge)
367     Вызывает edge_map.insert(std::make_pair(edge, ids_t()))
370     Вызывает self.graph_.do_add_edge(edge, *i, *j)
373     Цикл — for (props_t::iterator k = edge_props.begin(); k != edge_props.end(); ++k)
376       Вызывает set_edge_property(edge, k->first, k->second)
378     Если (subgraph_depth > 0)
380       Вызывает subgraph.edges().insert(edge)
382       Объявляет — props_t& props = subgraph_edge_props[subgraph.name()];
384       Цикл — for (props_t::iterator k = props.begin(); k != props.end(); ++k)
387         Вызывает set_edge_property( edge, k->first, k->second)
```

<a id="sym-1660762"></a>

## boost::detail::graph::dot_grammar::definition::node_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 396 · function

```
void boost::detail::graph::dot_grammar::definition::node_prop(id_t const & key,id_t const & value)
```

AST · строки 396–400

```
398 Объявляет — node_t& active_object = data_stmt.active_node();
399 Вызывает set_node_property(active_object, key, value)
```

<a id="sym-1660763"></a>

## boost::detail::graph::dot_grammar::definition::edge_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 403 · function

```
void boost::detail::graph::dot_grammar::definition::edge_prop(id_t const & key,id_t const & value)
```

AST · строки 403–411

```
405 Объявляет — edge_stack_t const& active_edges_ = data_stmt.edge_stack();
406 Цикл — for (edge_stack_t::const_iterator i = active_edges_.begin(); i != active_edges_.end(); ++i)
409   Вызывает set_edge_property(*i, key, value)
```

<a id="sym-1660764"></a>

## boost::detail::graph::dot_grammar::definition::default_graph_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 414 · function

```
void boost::detail::graph::dot_grammar::definition::default_graph_prop(id_t const & key,id_t const & value)
```

AST · строки 414–420

```
416 Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
417   Операция — std::cout << key << " = " << value << std::endl
419 Вызывает self.graph_.set_graph_property(key, value)
```

<a id="sym-1660765"></a>

## boost::detail::graph::dot_grammar::definition::default_node_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 424 · function

```
void boost::detail::graph::dot_grammar::definition::default_node_prop(id_t const & key,id_t const & value)
```

AST · строки 424–444

```
426 Объявляет — nodes_t& nodes_ = subgraph_depth == 0 ? nodes : subgraph.nodes();
428 Объявляет — props_t& node_props_ = subgraph_depth == 0 ? default_node_props : subgraph_node_props[subgraph.name()];
433 Записывает в node_props_[key] значение value
438 Цикл — for (nodes_t::iterator i = nodes_.begin(); i != nodes_.end(); ++i)
440   Если (node_map[*i].find(key) == node_map[*i].end())
442     Вызывает set_node_property(*i, key, id_t())
```

<a id="sym-1660766"></a>

## boost::detail::graph::dot_grammar::definition::default_edge_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 448 · function

```
void boost::detail::graph::dot_grammar::definition::default_edge_prop(id_t const & key,id_t const & value)
```

AST · строки 448–464

```
450 Объявляет — edges_t& edges_ = subgraph_depth == 0 ? edges : subgraph.edges();
452 Объявляет — props_t& edge_props_ = subgraph_depth == 0 ? default_edge_props : subgraph_edge_props[subgraph.name()];
457 Записывает в edge_props_[key] значение value
460 Цикл — for (edges_t::iterator i = edges_.begin(); i != edges_.end(); ++i)
462   Если (edge_map[*i].find(key) == edge_map[*i].end())
463     Вызывает set_edge_property(*i, key, id_t())
```

<a id="sym-1660767"></a>

## boost::detail::graph::dot_grammar::definition::insert_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 467 · function

```
void boost::detail::graph::dot_grammar::definition::insert_node(nodes_t & nodes,id_t const & name)
```

Передаёт управление nodes.insert с аргументами name. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает nodes.insert(name)
```

<a id="sym-1660768"></a>

## boost::detail::graph::dot_grammar::definition::call_prop_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 472 · function

```
void boost::detail::graph::dot_grammar::definition::call_prop_actor(std::string const & lhs,std::string const & rhs)
```

AST · строки 472–483

```
475 Объявляет — actor_t& actor = attr_list.prop_actor();
478 Если (!rhs.empty() && rhs[0] == '"' && rhs[rhs.size() - 1] == '"')
480   Вызывает actor(lhs, rhs.substr(1, rhs.size() - 2))
481 Иначе
482   Вызывает actor(lhs, rhs)
```

<a id="sym-1660769"></a>

## boost::detail::graph::dot_grammar::definition::call_graph_prop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 485 · function

```
void boost::detail::graph::dot_grammar::definition::call_graph_prop(std::string const & lhs,std::string const & rhs)
```

AST · строки 485–496

```
490 Если (!rhs.empty() && rhs[0] == '"' && rhs[rhs.size() - 1] == '"')
492   Вызывает this->default_graph_prop( lhs, rhs.substr(1, rhs.size() - 2))
494 Иначе
495   Вызывает this->default_graph_prop(lhs, rhs)
```

<a id="sym-1660770"></a>

## boost::detail::graph::dot_grammar::definition::set_node_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 498 · function

```
void boost::detail::graph::dot_grammar::definition::set_node_property(node_t const & node,id_t const & key,id_t const & value)
```

AST · строки 498–512

```
504 Вызывает node_map[node].insert(key)
506 Вызывает self.graph_.set_node_property(key, node, value)
507 Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
509   Операция — std::cout << node << ": " << key << " = " << value << std::endl
```

<a id="sym-1660771"></a>

## boost::detail::graph::dot_grammar::definition::set_edge_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 514 · function

```
void boost::detail::graph::dot_grammar::definition::set_edge_property(edge_t const & edge,id_t const & key,id_t const & value)
```

AST с фрагментами · строки 514–532

```
520 Вызывает edge_map[edge].insert(key)
522 Вызывает self.graph_.set_edge_property(key, edge, value)
523 Ветка препроцессора — #ifdef BOOST_GRAPH_DEBUG
525   Ветка препроцессора — #if 0 // RG - edge representation changed,
526     Операция — std::cout << "(" << edge.first << "," << edge.second << "): "
527     Ветка препроцессора — #else
528       Операция — std::cout << "an edge: " #endif // 0 << key << " = " << value << std::endl
```

<a id="sym-1660772"></a>

## boost::detail::graph::dot_skipper::dot_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 608 · function

```
boost::detail::graph::dot_skipper::dot_skipper()
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-1660773"></a>

## boost::detail::graph::dot_skipper::definition::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 612 · function

```
boost::detail::graph::dot_skipper::definition::definition(dot_skipper const &)
```

AST с фрагментами · строки 612–628

```
614 Объявляет — using namespace boost::spirit::classic;
615 Объявляет — using namespace phoenix;
617 Записывает в skip значение eol_p >> comment_p("#") | space_p | comment_p("//")
618 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, <= 1400)
619   Фрагмент с неоднозначным синтаксисом — | confix_p(str_p("/*"), *anychar_p, str_p("*/")) #else | confix_p("/*", *anychar_p, "*/")
623 Операция — ;
625 Ветка препроцессора — #ifdef BOOST_SPIRIT_DEBUG
626   Вызывает BOOST_SPIRIT_DEBUG_RULE(skip)
```

<a id="sym-1660774"></a>

## boost::detail::graph::dot_skipper::definition::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 631 · function

```
boost::spirit::classic::rule<ScannerT> const & boost::detail::graph::dot_skipper::definition::start() const
```

Границы Ctags · строки 631–634

```
633 Возвращает skip
```

<a id="sym-1660775"></a>

## boost::read_graphviz_spirit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/read_graphviz_spirit.hpp, строка 642 · function

```
bool boost::read_graphviz_spirit(MultiPassIterator begin,MultiPassIterator end,MutableGraph & graph,dynamic_properties & dp,std::string const & node_id="node_id")
```

AST · строки 642–669

```
646 Объявляет — using namespace boost;
647 Объявляет — using namespace boost::spirit::classic;
649 Операция — typedef MultiPassIterator iterator_t;
650 Операция — typedef skip_parser_iteration_policy< boost::detail::graph::dot_skipper > iter_policy_t;
652 Операция — typedef scanner_policies< iter_policy_t > scanner_policies_t;
653 Операция — typedef scanner< iterator_t, scanner_policies_t > scanner_t;
655 Объявляет — ::boost::detail::graph::mutate_graph_impl< MutableGraph > m_graph( graph, dp, node_id);
658 Объявляет — ::boost::detail::graph::dot_grammar p(m_graph);
659 Объявляет — ::boost::detail::graph::dot_skipper skip_p;
661 Объявляет — iter_policy_t iter_policy(skip_p);
662 Объявляет — scanner_policies_t policies(iter_policy);
664 Объявляет — scanner_t scan(begin, end, policies);
666 Объявляет — bool ok = p.parse(scan);
667 Вызывает m_graph.finish_building_graph()
668 Возвращает ok
```

<a id="sym-1660776"></a>

## boost::triple::triple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 44 · function

```
boost::triple::triple(const T1 & a,const T2 & b,const T3 & c)
```

AST · строки 44–47

```
45 Инициализирует — : first(a), second(b), third(c)
46 Пустое тело функции.
```

<a id="sym-1660777"></a>

## boost::triple::triple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 48 · function

```
boost::triple::triple()
```

AST · строки 48–48

```
48 Инициализирует — : first(SAW_SENTINAL), second(SAW_SENTINAL), third(SAW_SENTINAL)
48 Пустое тело функции.
```

<a id="sym-1660778"></a>

## boost::get_sharing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 81 · function

```
void boost::get_sharing(const Triangle & a,const Triangle & b,Line & l)
```

AST · строки 81–132

```
83 Записывает в l.first значение SAW_SENTINAL
84 Записывает в l.second значение SAW_SENTINAL
86 Если (a.first == b.first)
88   Записывает в l.first значение a.first
89   Если (a.second == b.second || a.second == b.third)
90     Записывает в l.second значение a.second
91   Иначе
91     Если (a.third == b.second || a.third == b.third)
92       Записывает в l.second значение a.third
94 Иначе
94   Если (a.first == b.second)
96     Записывает в l.first значение a.first
97     Если (a.second == b.third)
98       Записывает в l.second значение a.second
99     Иначе
99       Если (a.third == b.third)
100         Записывает в l.second значение a.third
102   Иначе
102     Если (a.first == b.third)
104       Записывает в l.first значение a.first
106     Иначе
106       Если (a.second == b.first)
108         Записывает в l.first значение a.second
109         Если (a.third == b.second || a.third == b.third)
110           Записывает в l.second значение a.third
112       Иначе
112         Если (a.second == b.second)
114           Записывает в l.first значение a.second
115           Если (a.third == b.third)
116             Записывает в l.second значение a.third
118         Иначе
118           Если (a.second == b.third)
120             Записывает в l.first значение a.second
122           Иначе
122             Если (a.third == b.first || a.third == b.second || a.third == b.third)
123               Записывает в l.first значение a.third
126 Если (l.first > l.second)
128   Объявляет — typename Line::first_type i = l.first;
129   Записывает в l.first значение l.second
130   Записывает в l.second значение i
```

<a id="sym-1660779"></a>

## boost::get_vertex_sharing::get_vertex_sharing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 138 · function

```
boost::get_vertex_sharing::get_vertex_sharing(const TriangleDecorator & _td)
```

AST · строки 138–138

```
138 Инициализирует — : td(_td)
138 Пустое тело функции.
```

<a id="sym-1660780"></a>

## boost::get_vertex_sharing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 139 · function

```
Line boost::get_vertex_sharing::operator ()(const Vertex & u,const Vertex & v) const
```

AST · строки 139–144

```
141 Объявляет — Line l;
142 Вызывает get_sharing(td[u], td[v], l)
143 Возвращает l
```

<a id="sym-1660781"></a>

## boost::get_vertex_sharing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 145 · function

```
Line boost::get_vertex_sharing::operator ()(const Pair & u,const Vertex & v) const
```

AST · строки 145–150

```
147 Объявляет — Line l;
148 Вызывает get_sharing(td[u.first], td[v], l)
149 Возвращает l
```

<a id="sym-1660782"></a>

## boost::get_vertex_sharing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 151 · function

```
Line boost::get_vertex_sharing::operator ()(const Pair & u,const Pair & v) const
```

AST · строки 151–156

```
153 Объявляет — Line l;
154 Вызывает get_sharing(td[u.first], td[v.first], l)
155 Возвращает l
```

<a id="sym-1660783"></a>

## boost::SAW_visitor::SAW_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 178 · function

```
boost::SAW_visitor::SAW_visitor(TriangleDecorator _td,HList _hlist,IteratorD ia)
```

AST · строки 178–181

```
179 Инициализирует — : td(_td), hlist(_hlist), iter_d(ia)
180 Пустое тело функции.
```

<a id="sym-1660784"></a>

## boost::SAW_visitor::start_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 184 · function

```
void boost::SAW_visitor::start_vertex(Vertex v,Graph &)
```

AST · строки 184–191

```
186 Объявляет — Line l1;
187 Записывает в l1.first значение SAW_SENTINAL
188 Записывает в l1.second значение SAW_SENTINAL
189 Вызывает hlist->push_front(std::make_pair(v, l1))
190 Записывает в iter_d[v] значение hlist->begin()
```

<a id="sym-1660785"></a>

## boost::SAW_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 200 · function

```
bool boost::SAW_visitor::tree_edge(Edge e,Graph & G)
```

AST · строки 200–444

```
202 Объявляет — using std::make_pair;
203 Операция — typedef typename boost::graph_traits< Graph >::vertex_descriptor Vertex;
204 Объявляет — Vertex tau = target(e, G);
205 Объявляет — Vertex i = source(e, G);
207 Объявляет — get_vertex_sharing< TriangleDecorator, Vertex, Line > get_sharing_line( td);
210 Объявляет — Line tau_i = get_sharing_line(tau, i);
212 Объявляет — iter w_end = hlist->end();
214 Объявляет — iter w_i = iter_d[i];
216 Объявляет — iter w_i_m_1 = w_i;
217 Объявляет — iter w_i_p_1 = w_i;
228 Объявляет — bool a = false, b = false;
230 Операция — --w_i_m_1
231 Операция — ++w_i_p_1
232 Записывает в b значение (w_i->second.first != SAW_SENTINAL)
234 Если (w_i_m_1 != w_end)
236   Записывает в a значение (w_i_m_1->second.first != SAW_SENTINAL)
239 Если (a)
242   Если (b)
248     Объявляет — Line l1 = get_sharing_line(*w_i_m_1, tau);
250     Объявляет — iter w_i_m_2 = w_i_m_1;
251     Операция — --w_i_m_2
253     Объявляет — bool c = true;
255     Если (w_i_m_2 != w_end)
257       Записывает в c значение w_i_m_2->second != l1
260     Если (c)
263       Записывает в w_i_m_1->second значение l1
265       Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
267     Иначе
271       Объявляет — bool d = true;
273       Объявляет — Line l3 = get_sharing_line(*w_i_p_1, tau);
274       Если (w_i_p_1 != w_end)
275         Записывает в d значение w_i_p_1->second != l3
276       Если (d)
279         Записывает в w_i->second значение tau_i
280         Записывает в iter_d[tau] значение hlist->insert(w_i_p_1, make_pair(tau, l3))
283       Иначе
286         Объявляет — Line l5 = get_sharing_line(*w_i_m_1, *w_i_p_1);
287         Если (l5 != w_i_p_1->second)
291           Записывает в w_i_m_2->second значение get_sharing_line(*w_i_m_2, tau)
292           Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
294           Записывает в w_i->second значение w_i_m_1->second
295           Записывает в w_i_m_1->second значение l5
296           Записывает в iter_d[w_i_m_1->first] значение hlist->insert(w_i_p_1, *w_i_m_1)
298           Вызывает hlist->erase(w_i_m_1)
300         Иначе
304           Операция — ;
309   Иначе
316     Если (w_i->second.second == tau_i.first || w_i->second.second == tau_i.second)
320       Записывает в w_i->second значение tau_i
321       Объявляет — Line l1 = get_sharing_line(*w_i_p_1, tau);
322       Записывает в iter_d[tau] значение hlist->insert(w_i_p_1, make_pair(tau, l1))
324     Иначе
326       Объявляет — Line l1 = get_sharing_line(*w_i_m_1, tau);
327       Объявляет — bool c = true;
328       Объявляет — iter w_i_m_2 = w_i_m_1;
329       Операция — --w_i_m_2
330       Если (w_i_m_2 != w_end)
331         Записывает в c значение l1 != w_i_m_2->second
332       Если (c)
335         Записывает в w_i_m_1->second значение l1
336         Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
338       Иначе
342         Записывает в w_i_m_2->second значение get_sharing_line(*w_i_m_2, tau)
343         Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
344         Записывает в w_i->second значение w_i_m_1->second
345         Записывает в w_i_m_1->second значение get_sharing_line(*w_i_m_1, *w_i_p_1)
346         Записывает в iter_d[w_i_m_1->first] значение hlist->insert(w_i_p_1, *w_i_m_1)
348         Вызывает hlist->erase(w_i_m_1)
353 Иначе
356   Если (b)
362     Объявляет — bool c = false;
363     Если (w_i_m_1 != w_end)
364       Записывает в c значение (w_i_m_1->second.second == tau_i.first) || (w_i_m_1->second.second == tau_i.second)
367     Если (c)
370       Если (w_i_m_1 != w_end)
371         Записывает в w_i_m_1->second значение get_sharing_line(*w_i_m_1, tau)
372       Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
374     Иначе
376       Объявляет — bool d = true;
377       Объявляет — Line l1;
378       Записывает в l1.first значение SAW_SENTINAL
379       Записывает в l1.second значение SAW_SENTINAL
380       Если (w_i_p_1 != w_end)
382         Записывает в l1 значение get_sharing_line(*w_i_p_1, tau)
383         Записывает в d значение l1 != w_i_p_1->second
385       Если (d)
388         Записывает в w_i->second значение tau_i
389         Записывает в iter_d[tau] значение hlist->insert(w_i_p_1, make_pair(tau, l1))
392       Иначе
397         Объявляет — iter w_i_p_2 = w_i_p_1;
398         Операция — ++w_i_p_2
400         Записывает в w_i_p_1->second значение w_i->second
401         Записывает в iter_d[i] значение hlist->insert(w_i_p_2, make_pair(i, tau_i))
402         Вызывает hlist->erase(w_i)
403         Объявляет — Line l2 = get_sharing_line(*w_i_p_2, tau);
404         Записывает в iter_d[tau] значение hlist->insert(w_i_p_2, make_pair(tau, l2))
409   Иначе
416     Объявляет — bool c = false;
417     Если (w_i_m_1 != w_end)
419       Записывает в c значение (w_i_m_1->second.second == tau_i.first) || (w_i_m_1->second.second == tau_i.second)
422     Если (c)
425       Если (w_i_m_1 != w_end)
426         Записывает в w_i_m_1->second значение get_sharing_line(*w_i_m_1, tau)
427       Записывает в iter_d[tau] значение hlist->insert(w_i, make_pair(tau, tau_i))
429     Иначе
432       Записывает в w_i->second значение tau_i
433       Объявляет — Line l1;
434       Записывает в l1.first значение SAW_SENTINAL
435       Записывает в l1.second значение SAW_SENTINAL
436       Если (w_i_p_1 != w_end)
437         Записывает в l1 значение get_sharing_line(*w_i_p_1, tau)
438       Записывает в iter_d[tau] значение hlist->insert(w_i_p_1, make_pair(tau, l1))
443 Возвращает true
```

<a id="sym-1660786"></a>

## boost::visit_SAW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 463 · function

```
SAW_visitor<Triangle,HList,Iterator> boost::visit_SAW(Triangle t,HList hl,Iterator i)
```

AST · строки 463–467

```
466 Возвращает SAW_visitor< Triangle, HList, Iterator >(t, hl, i)
```

<a id="sym-1660787"></a>

## boost::visit_SAW_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/self_avoiding_walk.hpp, строка 472 · function

```
SAW_visitor<random_access_iterator_property_map<Tri *,Tri,Tri &>,HList,random_access_iterator_property_map<Iter *,Iter,Iter &>> boost::visit_SAW_ptr(Tri * t,HList hl,Iter * i)
```

AST · строки 472–477

```
474 Операция — typedef random_access_iterator_property_map< Tri*, Tri, Tri& > TriD;
475 Операция — typedef random_access_iterator_property_map< Iter*, Iter, Iter& > IterD;
476 Возвращает SAW_visitor< TriD, HList, IterD >(t, hl, i)
```

<a id="sym-1660788"></a>

## boost::set_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 16 · function

```
bool boost::set_contains(const std::set<K,C,A> & s,const T & x)
```

AST · строки 16–19

```
18 Возвращает s.find(x) != s.end()
```

<a id="sym-1660789"></a>

## boost::set_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 22 · function

```
bool boost::set_contains(const boost::unordered_set<K,H,C,A> & s,const T & x)
```

AST · строки 22–25

```
24 Возвращает s.find(x) != s.end()
```

<a id="sym-1660790"></a>

## boost::set_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 28 · function

```
bool boost::set_equal(const std::set<K,C,A> & x,const std::set<K,C,A> & y)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 28–31

```
30 Возвращает x == y
```

<a id="sym-1660791"></a>

## boost::set_lex_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 36 · function

```
int boost::set_lex_order(const std::set<K,C,A> & x,const std::set<K,C,A> & y)
```

AST · строки 36–51

```
38 Объявляет — typename std::set< K, C, A >::iterator xi = x.begin(), yi = y.begin(), xend = x.end(), yend = y.end();
40 Цикл — for (; xi != xend && yi != yend; ++xi, ++yi)
42   Если (*xi < *yi)
43     Возвращает 1
44   Иначе
44     Если (*yi < *xi)
45       Возвращает -1
47 Если (xi == xend)
48   Возвращает (yi == yend) ? 0 : -1
49 Иначе
50   Возвращает 1
```

<a id="sym-1660792"></a>

## boost::set_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 53 · function

```
void boost::set_clear(std::set<K,C,A> & x)
```

Передаёт управление x.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает x.clear()
```

<a id="sym-1660793"></a>

## boost::set_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 59 · function

```
bool boost::set_empty(const std::set<K,C,A> & x)
```

Возвращает результат x.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает x.empty()
```

<a id="sym-1660794"></a>

## boost::set_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 65 · function

```
void boost::set_insert(std::set<K,C,A> & x,const T & a)
```

Передаёт управление x.insert с аргументами a. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает x.insert(a)
```

<a id="sym-1660795"></a>

## boost::set_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 71 · function

```
void boost::set_remove(std::set<K,C,A> & x,const T & a)
```

Передаёт управление x.erase с аргументами a. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает x.erase(a)
```

<a id="sym-1660796"></a>

## boost::set_intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 77 · function

```
void boost::set_intersect(const std::set<K,C,A> & x,const std::set<K,C,A> & y,std::set<K,C,A> & z)
```

AST · строки 77–83

```
80 Вызывает z.clear()
81 Вызывает std::set_intersection( x.begin(), x.end(), y.begin(), y.end(), std::inserter(z))
```

<a id="sym-1660797"></a>

## boost::set_union

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 86 · function

```
void boost::set_union(const std::set<K,C,A> & x,const std::set<K,C,A> & y,std::set<K,C,A> & z)
```

AST · строки 86–91

```
89 Вызывает z.clear()
90 Вызывает std::set_union(x.begin(), x.end(), y.begin(), y.end(), std::inserter(z))
```

<a id="sym-1660798"></a>

## boost::set_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 94 · function

```
void boost::set_difference(const std::set<K,C,A> & x,const std::set<K,C,A> & y,std::set<K,C,A> & z)
```

AST · строки 94–100

```
97 Вызывает z.clear()
98 Вызывает std::set_difference( x.begin(), x.end(), y.begin(), y.end(), std::inserter(z, z.begin()))
```

<a id="sym-1660799"></a>

## boost::set_subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 103 · function

```
bool boost::set_subset(const std::set<K,C,A> & x,const std::set<K,C,A> & y)
```

AST · строки 103–106

```
105 Возвращает std::includes(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1660800"></a>

## boost::set_compliment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/set_adaptor.hpp, строка 111 · function

```
void boost::set_compliment(const std::set<K,C,A> &,std::set<K,C,A> & z)
```

Передаёт управление z.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает z.clear()
```

<a id="sym-1660801"></a>

## boost::detail::shadow_proxy::shadow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 24 · function

```
boost::detail::shadow_proxy::shadow_proxy(A aa,B bb)
```

AST · строки 24–24

```
24 Инициализирует — : a(aa), b(bb)
24 Пустое тело функции.
```

<a id="sym-1660802"></a>

## boost::detail::shadow_proxy::shadow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 25 · function

```
boost::detail::shadow_proxy::shadow_proxy(const self & x)
```

AST · строки 25–25

```
25 Инициализирует — : a(x.a), b(x.b)
25 Пустое тело функции.
```

<a id="sym-1660803"></a>

## boost::detail::shadow_proxy::shadow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 26 · function

```
boost::detail::shadow_proxy::shadow_proxy(Self x)
```

AST · строки 26–26

```
26 Инициализирует — : a(x.a), b(x.b)
26 Пустое тело функции.
```

<a id="sym-1660804"></a>

## boost::detail::shadow_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 27 · function

```
self & boost::detail::shadow_proxy::operator =(const self & x)
```

Границы Ctags · строки 27–32

```
29 Записывает в a значение x.a
30 Записывает в b значение x.b
31 Возвращает *this
```

<a id="sym-1660805"></a>

## boost::detail::shadow_proxy::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 33 · function

```
self & boost::detail::shadow_proxy::operator ++()
```

Границы Ctags · строки 33–37

```
35 Операция — ++a
36 Возвращает *this
```

<a id="sym-1660806"></a>

## boost::detail::shadow_proxy::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 38 · function

```
self & boost::detail::shadow_proxy::operator --()
```

Границы Ctags · строки 38–42

```
40 Операция — --a
41 Возвращает *this
```

<a id="sym-1660807"></a>

## boost::detail::shadow_proxy::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 43 · function

```
self & boost::detail::shadow_proxy::operator +=(const self & x)
```

Границы Ctags · строки 43–47

```
45 Обновляет a операцией += с x.a
46 Возвращает *this
```

<a id="sym-1660808"></a>

## boost::detail::shadow_proxy::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 48 · function

```
self & boost::detail::shadow_proxy::operator -=(const self & x)
```

Границы Ctags · строки 48–52

```
50 Обновляет a операцией -= с x.a
51 Возвращает *this
```

<a id="sym-1660809"></a>

## boost::detail::shadow_proxy::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 53 · function

```
self & boost::detail::shadow_proxy::operator *=(const self & x)
```

Границы Ctags · строки 53–57

```
55 Обновляет a операцией *= с x.a
56 Возвращает *this
```

<a id="sym-1660810"></a>

## boost::detail::shadow_proxy::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 58 · function

```
self & boost::detail::shadow_proxy::operator /=(const self & x)
```

Границы Ctags · строки 58–62

```
60 Обновляет a операцией /= с x.a
61 Возвращает *this
```

<a id="sym-1660811"></a>

## boost::detail::shadow_proxy::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 63 · function

```
self & boost::detail::shadow_proxy::operator %=(const self & x)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 63–63

```
63 Возвращает *this
```

<a id="sym-1660812"></a>

## boost::detail::shadow_proxy::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 64 · function

```
self & boost::detail::shadow_proxy::operator &=(const self & x)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 64–64

```
64 Возвращает *this
```

<a id="sym-1660813"></a>

## boost::detail::shadow_proxy::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 65 · function

```
self & boost::detail::shadow_proxy::operator |=(const self & x)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–65

```
65 Возвращает *this
```

<a id="sym-1660814"></a>

## boost::detail::shadow_proxy::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 66 · function

```
self & boost::detail::shadow_proxy::operator ^=(const self & x)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 66–66

```
66 Возвращает *this
```

<a id="sym-1660815"></a>

## boost::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 67 · function

```
D boost::detail::operator -(const self & x,const self & y)
```

AST · строки 67–70

```
69 Возвращает x.a - y.a
```

<a id="sym-1660816"></a>

## boost::detail::shadow_proxy::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 71 · function

```
bool boost::detail::shadow_proxy::operator ==(const self & x) const
```

Результат определяет оператор == для левого операнда a и правого операнда x.a.

AST · строки 71–71

```
71 Возвращает a == x.a
```

<a id="sym-1660817"></a>

## boost::detail::shadow_proxy::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 72 · function

```
bool boost::detail::shadow_proxy::operator <(const self & x) const
```

Результат определяет оператор < для левого операнда a и правого операнда x.a.

AST · строки 72–72

```
72 Возвращает a < x.a
```

<a id="sym-1660818"></a>

## boost::detail::shadow_iterator_policies::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 80 · function

```
void boost::detail::shadow_iterator_policies::initialize(const iter_pair &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1660819"></a>

## boost::detail::shadow_iterator_policies::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 83 · function

```
Iter::reference boost::detail::shadow_iterator_policies::dereference(const Iter & i) const
```

AST · строки 83–87

```
85 Операция — typedef typename Iter::reference R;
86 Возвращает R(*i.base().first, *i.base().second)
```

<a id="sym-1660820"></a>

## boost::detail::shadow_iterator_policies::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 89 · function

```
bool boost::detail::shadow_iterator_policies::equal(const Iter & p1,const Iter & p2) const
```

AST · строки 89–92

```
91 Возвращает p1.base().first == p2.base().first
```

<a id="sym-1660821"></a>

## boost::detail::shadow_iterator_policies::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 93 · function

```
void boost::detail::shadow_iterator_policies::increment(Iter & i)
```

AST · строки 93–97

```
95 Операция — ++i.base().first
96 Операция — ++i.base().second
```

<a id="sym-1660822"></a>

## boost::detail::shadow_iterator_policies::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 99 · function

```
void boost::detail::shadow_iterator_policies::decrement(Iter & i)
```

AST · строки 99–103

```
101 Операция — --i.base().first
102 Операция — --i.base().second
```

<a id="sym-1660823"></a>

## boost::detail::shadow_iterator_policies::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 105 · function

```
bool boost::detail::shadow_iterator_policies::less(const Iter & x,const Iter & y) const
```

AST · строки 105–108

```
107 Возвращает x.base().first < y.base().first
```

<a id="sym-1660824"></a>

## boost::detail::shadow_iterator_policies::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 110 · function

```
Iter::difference_type boost::detail::shadow_iterator_policies::distance(const Iter & x,const Iter & y) const
```

AST · строки 110–114

```
113 Возвращает y.base().first - x.base().first
```

<a id="sym-1660825"></a>

## boost::detail::shadow_iterator_policies::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 115 · function

```
void boost::detail::shadow_iterator_policies::advance(Iter & p,D n)
```

AST · строки 115–119

```
117 Обновляет p.base().first операцией += с n
118 Обновляет p.base().second операцией += с n
```

<a id="sym-1660826"></a>

## boost::shadow_iterator_generator::shadow_iterator_tag::operator std::random_access_iterator_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 133 · function

```
boost::shadow_iterator_generator::shadow_iterator_tag::operator std::random_access_iterator_tag()
```

Возвращает результат std::random_access_iterator_tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–136

```
135 Возвращает std::random_access_iterator_tag()
```

<a id="sym-1660827"></a>

## boost::make_shadow_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 153 · function

```
shadow_iterator_generator<IterA,IterB>::type boost::make_shadow_iter(IterA a,IterB b)
```

AST · строки 153–157

```
155 Операция — typedef typename shadow_iterator_generator< IterA, IterB >::type Iter;
156 Возвращает Iter(std::make_pair(a, b))
```

<a id="sym-1660828"></a>

## boost::shadow_cmp::shadow_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 161 · function

```
boost::shadow_cmp::shadow_cmp(const Cmp & c)
```

AST · строки 161–161

```
161 Инициализирует — : cmp(c)
161 Пустое тело функции.
```

<a id="sym-1660829"></a>

## boost::shadow_cmp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 163 · function

```
bool boost::shadow_cmp::operator ()(const ShadowProxy1 & x,const ShadowProxy2 & y) const
```

Возвращает результат cmp с аргументами x.a, y.a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает cmp(x.a, y.a)
```

<a id="sym-1660830"></a>

## std::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/shadow_iterator.hpp, строка 175 · function

```
void std::swap(boost::detail::shadow_proxy<A1 &,B1 &,D1> x,boost::detail::shadow_proxy<A2 &,B2 &,D2> y)
```

AST · строки 175–180

```
178 Вызывает std::swap(x.a, y.a)
179 Вызывает std::swap(x.b, y.b)
```

<a id="sym-1660831"></a>

## boost::sparse::rcm_queue::rcm_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 56 · function

```
boost::sparse::rcm_queue::rcm_queue(DegreeMap deg)
```

AST · строки 56–59

```
57 Инициализирует — : _size(0), Qsize(1), eccen(-1), degree(deg)
58 Пустое тело функции.
```

<a id="sym-1660832"></a>

## boost::sparse::rcm_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 61 · function

```
void boost::sparse::rcm_queue::pop()
```

AST · строки 61–74

```
63 Если (!_size)
64   Записывает в Qsize значение base::size()
66 Вызывает base::pop()
67 Если (_size == Qsize - 1)
69   Записывает в _size значение 0
70   Операция — ++eccen
72 Иначе
73   Операция — ++_size
```

<a id="sym-1660833"></a>

## boost::sparse::rcm_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 76 · function

```
value_type & boost::sparse::rcm_queue::front()
```

Границы Ctags · строки 76–84

```
78 Объявляет — value_type& u = base::front();
79 Если (_size == 0)
80   Записывает в w значение u
81 Иначе
81   Если (get(degree, u) < get(degree, w))
82     Записывает в w значение u
83 Возвращает u
```

<a id="sym-1660834"></a>

## boost::sparse::rcm_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 86 · function

```
const value_type & boost::sparse::rcm_queue::front() const
```

Границы Ctags · строки 86–94

```
88 Объявляет — const value_type& u = base::front();
89 Если (_size == 0)
90   Записывает в w значение u
91 Иначе
91   Если (get(degree, u) < get(degree, w))
92     Записывает в w значение u
93 Возвращает u
```

<a id="sym-1660835"></a>

## boost::sparse::rcm_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 96 · function

```
value_type & boost::sparse::rcm_queue::top()
```

Возвращает результат front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–96

```
96 Возвращает front()
```

<a id="sym-1660836"></a>

## boost::sparse::rcm_queue::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 97 · function

```
const value_type & boost::sparse::rcm_queue::top() const
```

Возвращает результат front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает front()
```

<a id="sym-1660837"></a>

## boost::sparse::rcm_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 99 · function

```
size_type boost::sparse::rcm_queue::size() const
```

Возвращает результат base::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает base::size()
```

<a id="sym-1660838"></a>

## boost::sparse::rcm_queue::eccentricity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 101 · function

```
size_type boost::sparse::rcm_queue::eccentricity() const
```

AST · строки 101–101

```
101 Возвращает eccen
```

<a id="sym-1660839"></a>

## boost::sparse::rcm_queue::spouse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 102 · function

```
value_type boost::sparse::rcm_queue::spouse() const
```

AST · строки 102–102

```
102 Возвращает w
```

<a id="sym-1660840"></a>

## boost::sparse::sparse_ordering_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 121 · function

```
iterator boost::sparse::sparse_ordering_queue::begin()
```

Возвращает результат this->c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает this->c.begin()
```

<a id="sym-1660841"></a>

## boost::sparse::sparse_ordering_queue::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 122 · function

```
reverse_iterator boost::sparse::sparse_ordering_queue::rbegin()
```

Возвращает результат this->c.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает this->c.rbegin()
```

<a id="sym-1660842"></a>

## boost::sparse::sparse_ordering_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 123 · function

```
iterator boost::sparse::sparse_ordering_queue::end()
```

Возвращает результат this->c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает this->c.end()
```

<a id="sym-1660843"></a>

## boost::sparse::sparse_ordering_queue::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 124 · function

```
reverse_iterator boost::sparse::sparse_ordering_queue::rend()
```

Возвращает результат this->c.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает this->c.rend()
```

<a id="sym-1660844"></a>

## boost::sparse::sparse_ordering_queue::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 125 · function

```
Tp & boost::sparse::sparse_ordering_queue::operator [](int n)
```

Возвращает результат индексирования this->c значением n. Проверка допустимости индекса внутри оператора [] зависит от типа this->c.

Границы Ctags · строки 125–125

```
125 Возвращает this->c[n]
```

<a id="sym-1660845"></a>

## boost::sparse::sparse_ordering_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 126 · function

```
size_type boost::sparse::sparse_ordering_queue::size()
```

Возвращает результат this->c.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает this->c.size()
```

<a id="sym-1660846"></a>

## boost::pseudo_peripheral_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 140 · function

```
Vertex boost::pseudo_peripheral_pair(Graph const & G,const Vertex & u,int & ecc,ColorMap color,DegreeMap degree)
```

AST · строки 140–156

```
143 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
144 Операция — typedef color_traits< ColorValue > Color;
146 Объявляет — sparse::rcm_queue< Vertex, DegreeMap > Q(degree);
148 Объявляет — typename boost::graph_traits< Graph >::vertex_iterator ui, ui_end;
149 Цикл — for (boost::tie(ui, ui_end) = vertices(G); ui != ui_end; ++ui)
150   Если (get(color, *ui) != Color::red())
151     Вызывает put(color, *ui, Color::white())
152 Вызывает breadth_first_visit(G, u, buffer(Q).color_map(color))
154 Записывает в ecc значение Q.eccentricity()
155 Возвращает Q.spouse()
```

<a id="sym-1660847"></a>

## boost::find_starting_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 165 · function

```
Vertex boost::find_starting_node(Graph const & G,Vertex r,Color color,Degree degree)
```

AST · строки 165–181

```
167 Объявляет — Vertex x, y;
168 Объявляет — int eccen_r, eccen_x;
170 Записывает в x значение pseudo_peripheral_pair(G, r, eccen_r, color, degree)
171 Записывает в y значение pseudo_peripheral_pair(G, x, eccen_x, color, degree)
173 Цикл с условием — while (eccen_x > eccen_r)
175   Записывает в r значение x
176   Записывает в eccen_r значение eccen_x
177   Записывает в x значение y
178   Записывает в y значение pseudo_peripheral_pair(G, x, eccen_x, color, degree)
180 Возвращает x
```

<a id="sym-1660848"></a>

## boost::out_degree_property_map::out_degree_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 193 · function

```
boost::out_degree_property_map::out_degree_property_map(const Graph & g)
```

AST · строки 193–193

```
193 Инициализирует — : m_g(g)
193 Пустое тело функции.
```

<a id="sym-1660849"></a>

## boost::out_degree_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 194 · function

```
value_type boost::out_degree_property_map::operator [](const key_type & v) const
```

Возвращает результат out_degree с аргументами v, m_g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает out_degree(v, m_g)
```

<a id="sym-1660850"></a>

## boost::make_out_degree_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/detail/sparse_ordering.hpp, строка 203 · function

```
out_degree_property_map<Graph> boost::make_out_degree_map(const Graph & g)
```

AST · строки 203–206

```
205 Возвращает out_degree_property_map< Graph >(g)
```

<a id="sym-1660851"></a>

## boost::dijkstra_queue_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 57 · function

```
void boost::dijkstra_queue_update(Buffer & Q,Vertex vertex,DistanceType old_distance)
```

AST · строки 57–62

```
60 Операция — (void)old_distance
61 Вызывает Q.update(vertex)
```

<a id="sym-1660852"></a>

## boost::DijkstraVisitorConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 66 · function

```
void boost::DijkstraVisitorConcept::constraints()
```

AST · строки 66–76

```
68 Вызывает BOOST_CONCEPT_ASSERT((CopyConstructibleConcept< Visitor >))
69 Вызывает vis.initialize_vertex(u, g)
70 Вызывает vis.discover_vertex(u, g)
71 Вызывает vis.examine_vertex(u, g)
72 Вызывает vis.examine_edge(e, g)
73 Вызывает vis.edge_relaxed(e, g)
74 Вызывает vis.edge_not_relaxed(e, g)
75 Вызывает vis.finish_vertex(u, g)
```

<a id="sym-1660853"></a>

## boost::dijkstra_visitor::dijkstra_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 87 · function

```
boost::dijkstra_visitor::dijkstra_visitor()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1660854"></a>

## boost::dijkstra_visitor::dijkstra_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 88 · function

```
boost::dijkstra_visitor::dijkstra_visitor(Visitors vis)
```

AST · строки 88–88

```
88 Инициализирует — : bfs_visitor< Visitors >(vis)
88 Пустое тело функции.
```

<a id="sym-1660855"></a>

## boost::dijkstra_visitor::edge_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 90 · function

```
void boost::dijkstra_visitor::edge_relaxed(Edge e,Graph & g)
```

AST · строки 90–93

```
92 Вызывает invoke_visitors(this->m_vis, e, g, on_edge_relaxed())
```

<a id="sym-1660856"></a>

## boost::dijkstra_visitor::edge_not_relaxed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 94 · function

```
void boost::dijkstra_visitor::edge_not_relaxed(Edge e,Graph & g)
```

AST · строки 94–97

```
96 Вызывает invoke_visitors(this->m_vis, e, g, on_edge_not_relaxed())
```

<a id="sym-1660857"></a>

## boost::dijkstra_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 100 · function

```
void boost::dijkstra_visitor::tree_edge(Edge u,Graph & g)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1660858"></a>

## boost::make_dijkstra_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 103 · function

```
dijkstra_visitor<Visitors> boost::make_dijkstra_visitor(Visitors vis)
```

AST · строки 103–106

```
105 Возвращает dijkstra_visitor< Visitors >(vis)
```

<a id="sym-1660859"></a>

## boost::detail::dijkstra_bfs_visitor::dijkstra_bfs_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 120 · function

```
boost::detail::dijkstra_bfs_visitor::dijkstra_bfs_visitor(UniformCostVisitor vis,UpdatableQueue & Q,WeightMap w,PredecessorMap p,DistanceMap d,BinaryFunction combine,BinaryPredicate compare,D zero)
```

AST · строки 120–132

```
123 Инициализирует — : m_vis(vis) , m_Q(Q) , m_weight(w) , m_predecessor(p) , m_distance(d) , m_combine(combine) , m_compare(compare) , m_zero(zero)
131 Пустое тело функции.
```

<a id="sym-1660860"></a>

## boost::detail::dijkstra_bfs_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 134 · function

```
void boost::detail::dijkstra_bfs_visitor::tree_edge(Edge e,Graph & g)
```

AST · строки 134–142

```
136 Объявляет — bool decreased = relax_target(e, g, m_weight, m_predecessor, m_distance, m_combine, m_compare);
138 Если (decreased)
139   Вызывает m_vis.edge_relaxed(e, g)
140 Иначе
141   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1660861"></a>

## boost::detail::dijkstra_bfs_visitor::gray_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 143 · function

```
void boost::detail::dijkstra_bfs_visitor::gray_target(Edge e,Graph & g)
```

AST · строки 143–156

```
145 Объявляет — D old_distance = get(m_distance, target(e, g));
147 Объявляет — bool decreased = relax_target(e, g, m_weight, m_predecessor, m_distance, m_combine, m_compare);
149 Если (decreased)
151   Вызывает dijkstra_queue_update(m_Q, target(e, g), old_distance)
152   Вызывает m_vis.edge_relaxed(e, g)
154 Иначе
155   Вызывает m_vis.edge_not_relaxed(e, g)
```

<a id="sym-1660862"></a>

## boost::detail::dijkstra_bfs_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 159 · function

```
void boost::detail::dijkstra_bfs_visitor::initialize_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.initialize_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает m_vis.initialize_vertex(u, g)
```

<a id="sym-1660863"></a>

## boost::detail::dijkstra_bfs_visitor::non_tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 163 · function

```
void boost::detail::dijkstra_bfs_visitor::non_tree_edge(Edge,Graph &)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1660864"></a>

## boost::detail::dijkstra_bfs_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 165 · function

```
void boost::detail::dijkstra_bfs_visitor::discover_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.discover_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает m_vis.discover_vertex(u, g)
```

<a id="sym-1660865"></a>

## boost::detail::dijkstra_bfs_visitor::examine_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 170 · function

```
void boost::detail::dijkstra_bfs_visitor::examine_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.examine_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает m_vis.examine_vertex(u, g)
```

<a id="sym-1660866"></a>

## boost::detail::dijkstra_bfs_visitor::examine_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 174 · function

```
void boost::detail::dijkstra_bfs_visitor::examine_edge(Edge e,Graph & g)
```

AST · строки 174–208

```
203 Если (m_compare(m_combine(m_zero, get(m_weight, e)), m_zero))
204   Вызывает boost::throw_exception(negative_edge())
207 Вызывает m_vis.examine_edge(e, g)
```

<a id="sym-1660867"></a>

## boost::detail::dijkstra_bfs_visitor::black_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 209 · function

```
void boost::detail::dijkstra_bfs_visitor::black_target(Edge,Graph &)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1660868"></a>

## boost::detail::dijkstra_bfs_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 211 · function

```
void boost::detail::dijkstra_bfs_visitor::finish_vertex(Vertex u,Graph & g)
```

Передаёт управление m_vis.finish_vertex с аргументами u, g. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает m_vis.finish_vertex(u, g)
```

<a id="sym-1660869"></a>

## boost::detail::vertex_property_map_generator_helper::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 239 · function

```
type boost::detail::vertex_property_map_generator_helper::build(const Graph & g,const IndexMap & index,boost::scoped_array<Value> & array_holder)
```

AST · строки 239–246

```
242 Вызывает array_holder.reset(new Value[num_vertices(g)])
243 Вызывает std::fill(array_holder.get(), array_holder.get() + num_vertices(g), Value())
245 Возвращает make_iterator_property_map(array_holder.get(), index)
```

<a id="sym-1660870"></a>

## boost::detail::vertex_property_map_generator_helper::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 253 · function

```
type boost::detail::vertex_property_map_generator_helper::build(const Graph & g,const IndexMap & index,boost::scoped_array<Value> & array_holder)
```

AST · строки 253–257

```
256 Возвращает boost::make_vector_property_map< Value >(index)
```

<a id="sym-1660871"></a>

## boost::detail::vertex_property_map_generator::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 270 · function

```
type boost::detail::vertex_property_map_generator::build(const Graph & g,const IndexMap & index,boost::scoped_array<Value> & array_holder)
```

Возвращает результат helper::build с аргументами g, index, array_holder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–274

```
273 Возвращает helper::build(g, index, array_holder)
```

<a id="sym-1660872"></a>

## boost::detail::default_color_map_generator_helper::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 289 · function

```
type boost::detail::default_color_map_generator_helper::build(const Graph & g,const IndexMap & index)
```

AST · строки 289–293

```
291 Объявляет — size_t nv = num_vertices(g);
292 Возвращает boost::two_bit_color_map< IndexMap >(nv, index)
```

<a id="sym-1660873"></a>

## boost::detail::default_color_map_generator_helper::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 302 · function

```
type boost::detail::default_color_map_generator_helper::build(const Graph & g,const IndexMap & index)
```

AST · строки 302–306

```
304 Возвращает boost::make_vector_property_map< boost::two_bit_color_type >( index)
```

<a id="sym-1660874"></a>

## boost::detail::default_color_map_generator::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 318 · function

```
type boost::detail::default_color_map_generator::build(const Graph & g,const IndexMap & index)
```

Возвращает результат helper::build с аргументами g, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает helper::build(g, index)
```

<a id="sym-1660875"></a>

## boost::dijkstra_shortest_paths_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 329 · function

```
void boost::dijkstra_shortest_paths_no_init(const Graph & g,SourceInputIter s_begin,SourceInputIter s_end,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistZero zero,DijkstraVisitor vis)
```

AST · строки 329–340

```
334 Операция — typedef detail::default_color_map_generator< Graph, IndexMap > ColorMapHelper;
336 Операция — typedef typename ColorMapHelper::type ColorMap;
337 Объявляет — ColorMap color = ColorMapHelper::build(g, index_map);
338 Вызывает dijkstra_shortest_paths_no_init(g, s_begin, s_end, predecessor, distance, weight, index_map, compare, combine, zero, vis, color)
```

<a id="sym-1660876"></a>

## boost::dijkstra_shortest_paths_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 346 · function

```
void boost::dijkstra_shortest_paths_no_init(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistZero zero,DijkstraVisitor vis)
```

Передаёт управление dijkstra_shortest_paths_no_init с аргументами g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, zero, vis. Сам вызов записан как отдельная инструкция.

AST · строки 346–354

```
352 Вызывает dijkstra_shortest_paths_no_init(g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, zero, vis)
```

<a id="sym-1660877"></a>

## boost::dijkstra_shortest_paths_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 360 · function

```
void boost::dijkstra_shortest_paths_no_init(const Graph & g,SourceInputIter s_begin,SourceInputIter s_end,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistZero zero,DijkstraVisitor vis,ColorMap color)
```

AST · строки 360–388

```
365 Операция — typedef indirect_cmp< DistanceMap, Compare > IndirectCmp;
366 Объявляет — IndirectCmp icmp(distance, compare);
368 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
371 Объявляет — boost::scoped_array< std::size_t > index_in_heap_map_holder;
372 Операция — typedef detail::vertex_property_map_generator< Graph, IndexMap, std::size_t > IndexInHeapMapHelper;
375 Операция — typedef typename IndexInHeapMapHelper::type IndexInHeapMap;
376 Объявляет — IndexInHeapMap index_in_heap = IndexInHeapMapHelper::build(g, index_map, index_in_heap_map_holder);
378 Операция — typedef d_ary_heap_indirect< Vertex, 4, IndexInHeapMap, DistanceMap, Compare > MutableQueue;
381 Объявляет — MutableQueue Q(distance, index_in_heap, compare);
383 Объявляет — detail::dijkstra_bfs_visitor< DijkstraVisitor, MutableQueue, WeightMap, PredecessorMap, DistanceMap, Combine, Compare > bfs_vis(vis, Q, weight, predecessor, distance, combine, compare, zero);
387 Вызывает breadth_first_visit(g, s_begin, s_end, Q, bfs_vis, color)
```

<a id="sym-1660878"></a>

## boost::dijkstra_shortest_paths_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 394 · function

```
void boost::dijkstra_shortest_paths_no_init(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistZero zero,DijkstraVisitor vis,ColorMap color)
```

Передаёт управление dijkstra_shortest_paths_no_init с аргументами g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, zero, vis, color. Сам вызов записан как отдельная инструкция.

AST · строки 394–402

```
400 Вызывает dijkstra_shortest_paths_no_init(g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, zero, vis, color)
```

<a id="sym-1660879"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 409 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,SourceInputIter s_begin,SourceInputIter s_end,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis,const bgl_named_params<T,Tag,Base> & BOOST_GRAPH_ENABLE_IF_MODELS_PARM (VertexListGraph,vertex_list_graph_tag))
```

AST · строки 409–419

```
416 Объявляет — boost::two_bit_color_map< IndexMap > color(num_vertices(g), index_map);
417 Вызывает dijkstra_shortest_paths(g, s_begin, s_end, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis, color)
```

<a id="sym-1660880"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 426 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis,const bgl_named_params<T,Tag,Base> & BOOST_GRAPH_ENABLE_IF_MODELS_PARM (VertexListGraph,vertex_list_graph_tag))
```

Передаёт управление dijkstra_shortest_paths с аргументами g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis. Сам вызов записан как отдельная инструкция.

AST · строки 426–436

```
434 Вызывает dijkstra_shortest_paths(g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis)
```

<a id="sym-1660881"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 443 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,SourceInputIter s_begin,SourceInputIter s_end,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis,ColorMap color)
```

AST · строки 443–466

```
449 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
450 Операция — typedef color_traits< ColorValue > Color;
451 Объявляет — typename graph_traits< VertexListGraph >::vertex_iterator ui, ui_end;
452 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
454   Вызывает vis.initialize_vertex(*ui, g)
455   Вызывает put(distance, *ui, inf)
456   Вызывает put(predecessor, *ui, *ui)
457   Вызывает put(color, *ui, Color::white())
459 Цикл — for (SourceInputIter it = s_begin; it != s_end; ++it)
461   Вызывает put(distance, *it, zero)
464 Вызывает dijkstra_shortest_paths_no_init(g, s_begin, s_end, predecessor, distance, weight, index_map, compare, combine, zero, vis, color)
```

<a id="sym-1660882"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 472 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis,ColorMap color)
```

Передаёт управление dijkstra_shortest_paths с аргументами g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis, color. Сам вызов записан как отдельная инструкция.

AST · строки 472–480

```
478 Вызывает dijkstra_shortest_paths(g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis, color)
```

<a id="sym-1660883"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 486 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,SourceInputIter s_begin,SourceInputIter s_end,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

AST · строки 486–493

```
491 Вызывает dijkstra_shortest_paths(g, s_begin, s_end, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis, no_named_parameters())
```

<a id="sym-1660884"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 499 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,PredecessorMap predecessor,DistanceMap distance,WeightMap weight,IndexMap index_map,Compare compare,Combine combine,DistInf inf,DistZero zero,DijkstraVisitor vis)
```

Передаёт управление dijkstra_shortest_paths с аргументами g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis. Сам вызов записан как отдельная инструкция.

AST · строки 499–507

```
505 Вызывает dijkstra_shortest_paths(g, &s, &s + 1, predecessor, distance, weight, index_map, compare, combine, inf, zero, vis)
```

<a id="sym-1660885"></a>

## boost::detail::dijkstra_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 516 · function

```
void boost::detail::dijkstra_dispatch2(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,DistanceMap distance,WeightMap weight,IndexMap index_map,const Params & params)
```

AST · строки 516–539

```
522 Объявляет — dummy_property_map p_map;
524 Операция — typedef typename property_traits< DistanceMap >::value_type D;
525 Объявляет — D inf = choose_param(get_param(params, distance_inf_t()), (std::numeric_limits< D >::max)());
528 Вызывает dijkstra_shortest_paths(g, s, choose_param(get_param(params, vertex_predecessor), p_map), distance, weight, index_map, choose_param( get_param(params, distance_compare_t()), std::less< D >()), choose_param( get_param(params, distance_combine_t()), std::plus< D >()), inf, choose_param(get_param(params, distance_zero_t()), D()), choose_param(get_param(params, graph_visitor), make_dijkstra_visitor(null_visitor())), params)
```

<a id="sym-1660886"></a>

## boost::detail::dijkstra_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 543 · function

```
void boost::detail::dijkstra_dispatch1(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,DistanceMap distance,WeightMap weight,IndexMap index_map,const Params & params)
```

AST · строки 543–559

```
549 Операция — typedef typename property_traits< WeightMap >::value_type D;
550 Объявляет — typename std::vector< D >::size_type n = is_default_param(distance) ? num_vertices(g) : 1;
552 Объявляет — std::vector< D > distance_map(n);
554 Вызывает detail::dijkstra_dispatch2(g, s, choose_param(distance, make_iterator_property_map( distance_map.begin(), index_map, distance_map[0])), weight, index_map, params)
```

<a id="sym-1660887"></a>

## boost::dijkstra_shortest_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths.hpp, строка 564 · function

```
void boost::dijkstra_shortest_paths(const VertexListGraph & g,typename graph_traits<VertexListGraph>::vertex_descriptor s,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 564–574

```
570 Вызывает detail::dijkstra_dispatch1(g, s, get_param(params, vertex_distance), choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), params)
```

<a id="sym-1660888"></a>

## boost::dijkstra_shortest_paths_no_color_map_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths_no_color_map.hpp, строка 28 · function

```
void boost::dijkstra_shortest_paths_no_color_map_no_init(const Graph & graph,typename graph_traits<Graph>::vertex_descriptor start_vertex,PredecessorMap predecessor_map,DistanceMap distance_map,WeightMap weight_map,VertexIndexMap index_map,DistanceCompare distance_compare,DistanceWeightCombine distance_weight_combine,DistanceInfinity distance_infinity,DistanceZero distance_zero,DijkstraVisitor visitor)
```

AST · строки 28–126

```
37 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
38 Операция — typedef typename property_traits< DistanceMap >::value_type Distance;
40 Операция — typedef indirect_cmp< DistanceMap, DistanceCompare > DistanceIndirectCompare;
42 Объявляет — DistanceIndirectCompare distance_indirect_compare( distance_map, distance_compare);
46 Операция — typedef detail::vertex_property_map_generator< Graph, VertexIndexMap, std::size_t > IndexInHeapMapHelper;
49 Операция — typedef typename IndexInHeapMapHelper::type IndexInHeapMap;
50 Операция — typedef d_ary_heap_indirect< Vertex, 4, IndexInHeapMap, DistanceMap, DistanceCompare > VertexQueue;
54 Объявляет — boost::scoped_array< std::size_t > index_in_heap_map_holder;
55 Объявляет — IndexInHeapMap index_in_heap = IndexInHeapMapHelper::build( graph, index_map, index_in_heap_map_holder);
57 Объявляет — VertexQueue vertex_queue(distance_map, index_in_heap, distance_compare);
60 Вызывает vertex_queue.push(start_vertex)
63 Вызывает visitor.discover_vertex(start_vertex, graph)
65 Цикл с условием — while (!vertex_queue.empty())
67   Объявляет — Vertex min_vertex = vertex_queue.top();
68   Вызывает vertex_queue.pop()
70   Вызывает visitor.examine_vertex(min_vertex, graph)
73   Объявляет — Distance min_vertex_distance = get(distance_map, min_vertex);
75   Если (!distance_compare(min_vertex_distance, distance_infinity))
78     Завершает вызов без значения
82   Вложенное определение — BGL_FORALL_OUTEDGES_T(min_vertex, current_edge, graph, Graph)
124   Вызывает visitor.finish_vertex(min_vertex, graph)
```

<a id="sym-1660889"></a>

## boost::dijkstra_shortest_paths_no_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths_no_color_map.hpp, строка 133 · function

```
void boost::dijkstra_shortest_paths_no_color_map(const Graph & graph,typename graph_traits<Graph>::vertex_descriptor start_vertex,PredecessorMap predecessor_map,DistanceMap distance_map,WeightMap weight_map,VertexIndexMap index_map,DistanceCompare distance_compare,DistanceWeightCombine distance_weight_combine,DistanceInfinity distance_infinity,DistanceZero distance_zero,DijkstraVisitor visitor)
```

AST · строки 133–161

```
143 Вложенное определение — BGL_FORALL_VERTICES_T(current_vertex, graph, Graph)
155 Вызывает put(distance_map, start_vertex, distance_zero)
158 Вызывает dijkstra_shortest_paths_no_color_map_no_init(graph, start_vertex, predecessor_map, distance_map, weight_map, index_map, distance_compare, distance_weight_combine, distance_infinity, distance_zero, visitor)
```

<a id="sym-1660890"></a>

## boost::detail::dijkstra_no_color_map_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths_no_color_map.hpp, строка 170 · function

```
void boost::detail::dijkstra_no_color_map_dispatch2(const Graph & graph,typename graph_traits<Graph>::vertex_descriptor start_vertex,DistanceMap distance_map,WeightMap weight_map,VertexIndexMap index_map,const Params & params)
```

AST · строки 170–194

```
176 Объявляет — dummy_property_map predecessor_map;
178 Операция — typedef typename property_traits< DistanceMap >::value_type DistanceType;
180 Объявляет — DistanceType inf = choose_param(get_param(params, distance_inf_t()), (std::numeric_limits< DistanceType >::max)());
182 Вызывает dijkstra_shortest_paths_no_color_map(graph, start_vertex, choose_param( get_param(params, vertex_predecessor), predecessor_map), distance_map, weight_map, index_map, choose_param(get_param(params, distance_compare_t()), std::less< DistanceType >()), choose_param(get_param(params, distance_combine_t()), std::plus< DistanceType >()), inf, choose_param(get_param(params, distance_zero_t()), DistanceType()), choose_param(get_param(params, graph_visitor), make_dijkstra_visitor(null_visitor())))
```

<a id="sym-1660891"></a>

## boost::detail::dijkstra_no_color_map_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths_no_color_map.hpp, строка 198 · function

```
void boost::detail::dijkstra_no_color_map_dispatch1(const Graph & graph,typename graph_traits<Graph>::vertex_descriptor start_vertex,DistanceMap distance_map,WeightMap weight_map,IndexMap index_map,const Params & params)
```

AST · строки 198–215

```
204 Операция — typedef typename property_traits< WeightMap >::value_type DistanceType;
205 Объявляет — typename std::vector< DistanceType >::size_type vertex_count = is_default_param(distance_map) ? num_vertices(graph) : 1;
208 Объявляет — std::vector< DistanceType > default_distance_map(vertex_count);
210 Вызывает detail::dijkstra_no_color_map_dispatch2(graph, start_vertex, choose_param(distance_map, make_iterator_property_map(default_distance_map.begin(), index_map, default_distance_map[0])), weight_map, index_map, params)
```

<a id="sym-1660892"></a>

## boost::dijkstra_shortest_paths_no_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dijkstra_shortest_paths_no_color_map.hpp, строка 220 · function

```
void boost::dijkstra_shortest_paths_no_color_map(const Graph & graph,typename graph_traits<Graph>::vertex_descriptor start_vertex,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 220–231

```
226 Вызывает detail::dijkstra_no_color_map_dispatch1(graph, start_vertex, get_param(params, vertex_distance), choose_const_pmap(get_param(params, edge_weight), graph, edge_weight), choose_const_pmap(get_param(params, vertex_index), graph, vertex_index), params)
```

<a id="sym-1660893"></a>

## boost::graph::dimacs_basic_reader::dimacs_basic_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 46 · function

```
boost::graph::dimacs_basic_reader::dimacs_basic_reader(std::istream & in,bool want_weights=true)
```

AST · строки 46–63

```
47 Инициализирует — : inpt(in), seen_edges(0), want_weights(want_weights)
49 Цикл с условием — while (getline(inpt, buf) && !buf.empty() && buf[0] == 'c')
50   Операция — ;
52 Если (buf[0] != 'p')
54   Вызывает boost::throw_exception(dimacs_exception())
57 Объявляет — std::stringstream instr(buf);
58 Объявляет — std::string junk;
60 Операция — instr >> junk >> junk >> num_vertices >> num_edges
61 Вызывает read_edge_weights.push(-1)
62 Вызывает incr(edge_weight)
```

<a id="sym-1660894"></a>

## boost::graph::dimacs_basic_reader::dimacs_basic_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 66 · function

```
boost::graph::dimacs_basic_reader::dimacs_basic_reader()
```

AST · строки 66–73

```
67 Инициализирует — : inpt(std::cin) , num_vertices(0) , num_edges(0) , seen_edges(0) , want_weights(false)
72 Пустое тело функции.
```

<a id="sym-1660895"></a>

## boost::graph::dimacs_basic_reader::edge_deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 75 · function

```
edge_type boost::graph::dimacs_basic_reader::edge_deref()
```

AST · строки 75–79

```
77 Вызывает BOOST_ASSERT(!read_edges.empty())
78 Возвращает read_edges.front()
```

<a id="sym-1660896"></a>

## boost::graph::dimacs_basic_reader::edge_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 81 · function

```
edge_type * boost::graph::dimacs_basic_reader::edge_ref()
```

AST · строки 81–85

```
83 Вызывает BOOST_ASSERT(!read_edges.empty())
84 Возвращает &read_edges.front()
```

<a id="sym-1660897"></a>

## boost::graph::dimacs_basic_reader::edge_weight_deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 87 · function

```
edge_weight_type boost::graph::dimacs_basic_reader::edge_weight_deref()
```

AST · строки 87–91

```
89 Вызывает BOOST_ASSERT(!read_edge_weights.empty())
90 Возвращает read_edge_weights.front()
```

<a id="sym-1660898"></a>

## boost::graph::dimacs_basic_reader::incr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 93 · function

```
dimacs_basic_reader boost::graph::dimacs_basic_reader::incr(incr_mode mode)
```

AST · строки 93–145

```
95 Если (mode == edge)
97   Вызывает BOOST_ASSERT(!read_edges.empty())
98   Вызывает read_edges.pop()
100 Иначе
100   Если (mode == edge_weight)
102     Вызывает BOOST_ASSERT(!read_edge_weights.empty())
103     Вызывает read_edge_weights.pop()
106 Если ((mode == edge && read_edges.empty()) || (mode == edge_weight && read_edge_weights.empty()))
110   Если (seen_edges > num_edges)
112     Вызывает boost::throw_exception(dimacs_exception())
115   Цикл с условием — while (getline(inpt, buf) && !buf.empty() && buf[0] == 'c')
116     Операция — ;
118   Если (!inpt.eof())
120     Объявляет — int source, dest, weight;
121     Вызывает read_edge_line((char*)buf.c_str(), source, dest, weight)
123     Операция — seen_edges++
124     Операция — source--
125     Операция — dest--
127     Вызывает read_edges.push(edge_type(source, dest))
128     Если (want_weights)
130       Вызывает read_edge_weights.push(weight)
133   Вызывает BOOST_ASSERT(read_edges.size() < 100)
134   Вызывает BOOST_ASSERT(read_edge_weights.size() < 100)
144 Возвращает *this
```

<a id="sym-1660899"></a>

## boost::graph::dimacs_basic_reader::done_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 147 · function

```
bool boost::graph::dimacs_basic_reader::done_edges()
```

AST · строки 147–150

```
149 Возвращает inpt.eof() && read_edges.size() == 0
```

<a id="sym-1660900"></a>

## boost::graph::dimacs_basic_reader::done_edge_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 152 · function

```
bool boost::graph::dimacs_basic_reader::done_edge_weights()
```

AST · строки 152–155

```
154 Возвращает inpt.eof() && read_edge_weights.size() == 0
```

<a id="sym-1660901"></a>

## boost::graph::dimacs_basic_reader::n_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 157 · function

```
vertices_size_type boost::graph::dimacs_basic_reader::n_vertices()
```

AST · строки 157–157

```
157 Возвращает num_vertices
```

<a id="sym-1660902"></a>

## boost::graph::dimacs_basic_reader::processed_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 159 · function

```
vertices_size_type boost::graph::dimacs_basic_reader::processed_edges()
```

AST · строки 159–162

```
161 Возвращает seen_edges - read_edges.size()
```

<a id="sym-1660903"></a>

## boost::graph::dimacs_basic_reader::processed_edge_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 164 · function

```
vertices_size_type boost::graph::dimacs_basic_reader::processed_edge_weights()
```

AST · строки 164–167

```
166 Возвращает seen_edges - read_edge_weights.size()
```

<a id="sym-1660904"></a>

## boost::graph::dimacs_basic_reader::n_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 169 · function

```
vertices_size_type boost::graph::dimacs_basic_reader::n_edges()
```

AST · строки 169–169

```
169 Возвращает num_edges
```

<a id="sym-1660905"></a>

## boost::graph::dimacs_basic_reader::read_edge_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 172 · function

```
bool boost::graph::dimacs_basic_reader::read_edge_line(char * linebuf,int & from,int & to,int & weight)
```

AST · строки 172–237

```
174 Объявляет — char *fs = NULL, *ts = NULL, *ws = NULL;
175 Объявляет — char* tmp = linebuf + 2;
177 Записывает в fs значение tmp
178 Если ('e' == linebuf[0])
180   Цикл с условием — while (*tmp != '\n' && *tmp != '\0')
182     Если (*tmp == ' ')
184       Записывает в *tmp значение '\0'
185       Записывает в ts значение ++tmp
186       Выходит из ближайшего цикла или switch — break;
188     Операция — tmp++
190   Записывает в *tmp значение '\0'
191   Если (NULL == fs || NULL == ts)
192     Возвращает false
193   Записывает в from значение atoi(fs)
194   Записывает в to значение atoi(ts)
195   Записывает в weight значение 0
197 Иначе
197   Если ('a' == linebuf[0])
199     Цикл с условием — while (*tmp != '\n' && *tmp != '\0')
201       Если (*tmp == ' ')
203         Записывает в *tmp значение '\0'
204         Записывает в ts значение ++tmp
205         Выходит из ближайшего цикла или switch — break;
207       Операция — tmp++
209     Цикл с условием — while (*tmp != '\n' && *tmp != '\0')
211       Если (*tmp == ' ')
213         Записывает в *tmp значение '\0'
214         Записывает в ws значение ++tmp
215         Выходит из ближайшего цикла или switch — break;
217       Операция — tmp++
219     Цикл с условием — while (*tmp != '\n' && *tmp != '\0')
220       Операция — tmp++
221     Записывает в *tmp значение '\0'
222     Если (fs == NULL || ts == NULL || ws == NULL)
223       Возвращает false
224     Записывает в from значение atoi(fs)
225     Записывает в to значение atoi(ts)
226     Если (want_weights)
227       Записывает в weight значение atoi(ws)
228     Иначе
229       Записывает в weight значение 0
231   Иначе
233     Возвращает false
236 Возвращает true
```

<a id="sym-1660906"></a>

## boost::graph::dimacs_edge_iterator::dimacs_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 260 · function

```
boost::graph::dimacs_edge_iterator::dimacs_edge_iterator(T & reader)
```

AST · строки 260–260

```
260 Инициализирует — : reader(reader)
260 Пустое тело функции.
```

<a id="sym-1660907"></a>

## boost::graph::dimacs_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 262 · function

```
dimacs_edge_iterator & boost::graph::dimacs_edge_iterator::operator ++()
```

Границы Ctags · строки 262–266

```
264 Вызывает reader.incr(dimacs_basic_reader::edge)
265 Возвращает *this
```

<a id="sym-1660908"></a>

## boost::graph::dimacs_edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 268 · function

```
edge_type boost::graph::dimacs_edge_iterator::operator *()
```

Возвращает результат reader.edge_deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает reader.edge_deref()
```

<a id="sym-1660909"></a>

## boost::graph::dimacs_edge_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 270 · function

```
edge_type * boost::graph::dimacs_edge_iterator::operator ->()
```

Возвращает результат reader.edge_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает reader.edge_ref()
```

<a id="sym-1660910"></a>

## boost::graph::dimacs_edge_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 275 · function

```
bool boost::graph::dimacs_edge_iterator::operator ==(dimacs_edge_iterator arg)
```

AST · строки 275–290

```
277 Если (reader.n_vertices() == 0)
279   Возвращает arg.reader.done_edges()
281 Иначе
281   Если (arg.reader.n_vertices() == 0)
283     Возвращает reader.done_edges()
285   Иначе
287     Возвращает false
289 Возвращает false
```

<a id="sym-1660911"></a>

## boost::graph::dimacs_edge_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 292 · function

```
bool boost::graph::dimacs_edge_iterator::operator !=(dimacs_edge_iterator arg)
```

AST · строки 292–307

```
294 Если (reader.n_vertices() == 0)
296   Возвращает !arg.reader.done_edges()
298 Иначе
298   Если (arg.reader.n_vertices() == 0)
300     Возвращает !reader.done_edges()
302   Иначе
304     Возвращает true
306 Возвращает true
```

<a id="sym-1660912"></a>

## boost::graph::dimacs_edge_weight_iterator::dimacs_edge_weight_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 319 · function

```
boost::graph::dimacs_edge_weight_iterator::dimacs_edge_weight_iterator(T & reader)
```

AST · строки 319–319

```
319 Инициализирует — : reader(reader)
319 Пустое тело функции.
```

<a id="sym-1660913"></a>

## boost::graph::dimacs_edge_weight_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 321 · function

```
dimacs_edge_weight_iterator & boost::graph::dimacs_edge_weight_iterator::operator ++()
```

Границы Ctags · строки 321–325

```
323 Вызывает reader.incr(dimacs_basic_reader::edge_weight)
324 Возвращает *this
```

<a id="sym-1660914"></a>

## boost::graph::dimacs_edge_weight_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 327 · function

```
edge_weight_type boost::graph::dimacs_edge_weight_iterator::operator *()
```

Возвращает результат reader.edge_weight_deref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает reader.edge_weight_deref()
```

<a id="sym-1660915"></a>

## boost::graph::dimacs_edge_weight_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 335 · function

```
bool boost::graph::dimacs_edge_weight_iterator::operator ==(dimacs_edge_weight_iterator arg)
```

AST · строки 335–350

```
337 Если (reader.n_vertices() == 0)
339   Возвращает arg.reader.done_edge_weights()
341 Иначе
341   Если (arg.reader.n_vertices() == 0)
343     Возвращает reader.done_edge_weights()
345   Иначе
347     Возвращает false
349 Возвращает false
```

<a id="sym-1660916"></a>

## boost::graph::dimacs_edge_weight_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/dimacs.hpp, строка 352 · function

```
bool boost::graph::dimacs_edge_weight_iterator::operator !=(dimacs_edge_weight_iterator arg)
```

AST · строки 352–367

```
354 Если (reader.n_vertices() == 0)
356   Возвращает !arg.reader.done_edge_weights()
358 Иначе
358   Если (arg.reader.n_vertices() == 0)
360     Возвращает !reader.done_edge_weights()
362   Иначе
364     Возвращает true
366 Возвращает true
```

<a id="sym-1660917"></a>

## boost::directed_graph::directed_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 93 · function

```
boost::directed_graph::directed_graph(GraphProp const & p=GraphProp ())
```

AST · строки 93–100

```
94 Инициализирует — : m_graph(p) , m_num_vertices(0) , m_num_edges(0) , m_max_vertex_index(0) , m_max_edge_index(0)
99 Пустое тело функции.
```

<a id="sym-1660918"></a>

## boost::directed_graph::directed_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 102 · function

```
boost::directed_graph::directed_graph(directed_graph const & x)
```

AST · строки 102–109

```
103 Инициализирует — : m_graph(x.m_graph) , m_num_vertices(x.m_num_vertices) , m_num_edges(x.m_num_edges) , m_max_vertex_index(x.m_max_vertex_index) , m_max_edge_index(x.m_max_edge_index)
108 Пустое тело функции.
```

<a id="sym-1660919"></a>

## boost::directed_graph::directed_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 111 · function

```
boost::directed_graph::directed_graph(vertices_size_type n,GraphProp const & p=GraphProp ())
```

AST · строки 111–119

```
112 Инициализирует — : m_graph(n, p) , m_num_vertices(n) , m_num_edges(0) , m_max_vertex_index(n) , m_max_edge_index(0)
118 Вызывает renumber_vertex_indices()
```

<a id="sym-1660920"></a>

## boost::directed_graph::directed_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 122 · function

```
boost::directed_graph::directed_graph(EdgeIterator f,EdgeIterator l,vertices_size_type n,edges_size_type m=0,GraphProp const & p=GraphProp ())
```

AST · строки 122–136

```
124 Инициализирует — : m_graph(f, l, n, m, p) , m_num_vertices(n) , m_num_edges(0) , m_max_vertex_index(n) , m_max_edge_index(0)
131 Вызывает renumber_indices()
135 Записывает в m_num_edges значение m_max_edge_index = boost::num_edges(m_graph)
```

<a id="sym-1660921"></a>

## boost::directed_graph::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 138 · function

```
directed_graph & boost::directed_graph::operator =(directed_graph const & g)
```

Границы Ctags · строки 138–149

```
140 Если (&g != this)
142   Записывает в m_graph значение g.m_graph
143   Записывает в m_num_vertices значение g.m_num_vertices
144   Записывает в m_num_edges значение g.m_num_edges
145   Записывает в m_max_vertex_index значение g.m_max_vertex_index
146   Записывает в m_max_edge_index значение g.m_max_edge_index
148 Возвращает *this
```

<a id="sym-1660922"></a>

## boost::directed_graph::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 152 · function

```
graph_type & boost::directed_graph::impl()
```

Границы Ctags · строки 152–152

```
152 Возвращает m_graph
```

<a id="sym-1660923"></a>

## boost::directed_graph::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 154 · function

```
graph_type const & boost::directed_graph::impl() const
```

Границы Ctags · строки 154–154

```
154 Возвращает m_graph
```

<a id="sym-1660924"></a>

## boost::directed_graph::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 157 · function

```
vertices_size_type boost::directed_graph::num_vertices() const
```

AST · строки 157–157

```
157 Возвращает m_num_vertices
```

<a id="sym-1660925"></a>

## boost::directed_graph::make_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 161 · function

```
vertex_descriptor boost::directed_graph::make_index(vertex_descriptor v)
```

AST · строки 161–167

```
163 Вызывает boost::put(vertex_index, m_graph, v, m_max_vertex_index)
164 Операция — m_num_vertices++
165 Операция — m_max_vertex_index++
166 Возвращает v
```

<a id="sym-1660926"></a>

## boost::directed_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 170 · function

```
vertex_descriptor boost::directed_graph::add_vertex()
```

AST · строки 170–173

```
172 Возвращает make_index(boost::add_vertex(m_graph))
```

<a id="sym-1660927"></a>

## boost::directed_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 175 · function

```
vertex_descriptor boost::directed_graph::add_vertex(vertex_property_type const & p)
```

AST · строки 175–179

```
177 Возвращает make_index( boost::add_vertex(internal_vertex_property(0u, p), m_graph))
```

<a id="sym-1660928"></a>

## boost::directed_graph::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 181 · function

```
void boost::directed_graph::clear_vertex(vertex_descriptor v)
```

AST · строки 181–185

```
183 Обновляет m_num_edges операцией -= с boost::degree(v, m_graph)
184 Вызывает boost::clear_vertex(v, m_graph)
```

<a id="sym-1660929"></a>

## boost::directed_graph::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 187 · function

```
void boost::directed_graph::remove_vertex(vertex_descriptor v)
```

AST · строки 187–191

```
189 Вызывает boost::remove_vertex(v, m_graph)
190 Операция — --m_num_vertices
```

<a id="sym-1660930"></a>

## boost::directed_graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 193 · function

```
edges_size_type boost::directed_graph::num_edges() const
```

AST · строки 193–193

```
193 Возвращает m_num_edges
```

<a id="sym-1660931"></a>

## boost::directed_graph::make_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 197 · function

```
std::pair<edge_descriptor,bool> const & boost::directed_graph::make_index(std::pair<edge_descriptor,bool> const & x)
```

Границы Ctags · строки 197–207

```
200 Если (x.second)
202   Вызывает boost::put(edge_index, m_graph, x.first, m_max_edge_index)
203   Операция — ++m_num_edges
204   Операция — ++m_max_edge_index
206 Возвращает x
```

<a id="sym-1660932"></a>

## boost::directed_graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 210 · function

```
std::pair<edge_descriptor,bool> boost::directed_graph::add_edge(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 210–214

```
213 Возвращает make_index(boost::add_edge(u, v, m_graph))
```

<a id="sym-1660933"></a>

## boost::directed_graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 216 · function

```
std::pair<edge_descriptor,bool> boost::directed_graph::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & p)
```

AST · строки 216–221

```
219 Возвращает make_index( boost::add_edge(u, v, internal_edge_property(0u, p), m_graph))
```

<a id="sym-1660934"></a>

## boost::directed_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 223 · function

```
void boost::directed_graph::remove_edge(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 223–243

```
226 Объявляет — std::vector< edge_descriptor > edges;
227 Объявляет — out_edge_iterator i, i_end;
228 Цикл — for (boost::tie(i, i_end) = boost::out_edges(u, m_graph); i != i_end; ++i)
231   Если (boost::target(*i, m_graph) == v)
233     Вызывает edges.push_back(*i)
237 Объявляет — typename std::vector< edge_descriptor >::iterator j = edges.begin(), j_end = edges.end();
239 Цикл — for (; j != j_end; ++j)
241   Вызывает remove_edge(*j)
```

<a id="sym-1660935"></a>

## boost::directed_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 245 · function

```
void boost::directed_graph::remove_edge(edge_iterator i)
```

Передаёт управление remove_edge с аргументами *i. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает remove_edge(*i)
```

<a id="sym-1660936"></a>

## boost::directed_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 247 · function

```
void boost::directed_graph::remove_edge(edge_descriptor e)
```

AST · строки 247–251

```
249 Вызывает boost::remove_edge(e, m_graph)
250 Операция — --m_num_edges
```

<a id="sym-1660937"></a>

## boost::directed_graph::max_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 253 · function

```
vertex_index_type boost::directed_graph::max_vertex_index() const
```

AST · строки 253–253

```
253 Возвращает m_max_vertex_index
```

<a id="sym-1660938"></a>

## boost::directed_graph::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 255 · function

```
void boost::directed_graph::renumber_vertex_indices()
```

AST · строки 255–260

```
257 Объявляет — vertex_iterator i, end;
258 Записывает в boost::tie(i, end) значение vertices(m_graph)
259 Записывает в m_max_vertex_index значение renumber_vertex_indices(i, end, 0)
```

<a id="sym-1660939"></a>

## boost::directed_graph::remove_vertex_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 262 · function

```
void boost::directed_graph::remove_vertex_and_renumber_indices(vertex_iterator i)
```

AST · строки 262–270

```
264 Объявляет — vertex_iterator j = next(i), end = vertices(m_graph).second;
265 Объявляет — vertex_index_type n = get(vertex_index, m_graph, *i);
268 Вызывает remove_vertex(*i)
269 Записывает в m_max_vertex_index значение renumber_vertex_indices(j, end, n)
```

<a id="sym-1660940"></a>

## boost::directed_graph::max_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 272 · function

```
edge_index_type boost::directed_graph::max_edge_index() const
```

AST · строки 272–272

```
272 Возвращает m_max_edge_index
```

<a id="sym-1660941"></a>

## boost::directed_graph::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 274 · function

```
void boost::directed_graph::renumber_edge_indices()
```

AST · строки 274–279

```
276 Объявляет — edge_iterator i, end;
277 Записывает в boost::tie(i, end) значение edges(m_graph)
278 Записывает в m_max_edge_index значение renumber_edge_indices(i, end, 0)
```

<a id="sym-1660942"></a>

## boost::directed_graph::remove_edge_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 281 · function

```
void boost::directed_graph::remove_edge_and_renumber_indices(edge_iterator i)
```

AST · строки 281–289

```
283 Объявляет — edge_iterator j = next(i), end = edges(m_graph).second;
284 Объявляет — edge_index_type n = get(edge_index, m_graph, *i);
287 Вызывает remove_edge(*i)
288 Записывает в m_max_edge_index значение renumber_edge_indices(j, end, n)
```

<a id="sym-1660943"></a>

## boost::directed_graph::renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 291 · function

```
void boost::directed_graph::renumber_indices()
```

AST · строки 291–295

```
293 Вызывает renumber_vertex_indices()
294 Вызывает renumber_edge_indices()
```

<a id="sym-1660944"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 299 · function

```
vertex_bundled & boost::directed_graph::operator [](vertex_descriptor v)
```

Возвращает результат индексирования m_graph значением v. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 299–299

```
299 Возвращает m_graph[v]
```

<a id="sym-1660945"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 301 · function

```
vertex_bundled const & boost::directed_graph::operator [](vertex_descriptor v) const
```

Возвращает результат индексирования m_graph значением v. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 301–304

```
303 Возвращает m_graph[v]
```

<a id="sym-1660946"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 306 · function

```
edge_bundled & boost::directed_graph::operator [](edge_descriptor e)
```

Возвращает результат индексирования m_graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 306–306

```
306 Возвращает m_graph[e]
```

<a id="sym-1660947"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 308 · function

```
edge_bundled const & boost::directed_graph::operator [](edge_descriptor e) const
```

Возвращает результат индексирования m_graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 308–311

```
310 Возвращает m_graph[e]
```

<a id="sym-1660948"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 313 · function

```
graph_bundled & boost::directed_graph::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 313–313

```
313 Возвращает get_property(*this)
```

<a id="sym-1660949"></a>

## boost::directed_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 315 · function

```
graph_bundled const & boost::directed_graph::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–318

```
317 Возвращает get_property(*this)
```

<a id="sym-1660950"></a>

## boost::directed_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 322 · function

```
vertex_descriptor boost::directed_graph::null_vertex()
```

Возвращает результат graph_type::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает graph_type::null_vertex()
```

<a id="sym-1660951"></a>

## boost::directed_graph::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 324 · function

```
void boost::directed_graph::clear()
```

AST · строки 324–329

```
326 Вызывает m_graph.clear()
327 Записывает в m_num_vertices значение m_max_vertex_index = 0
328 Записывает в m_num_edges значение m_max_edge_index = 0
```

<a id="sym-1660952"></a>

## boost::directed_graph::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 331 · function

```
void boost::directed_graph::swap(directed_graph & g)
```

AST · строки 331–338

```
333 Вызывает m_graph.swap(g.m_graph)
334 Вызывает std::swap(m_num_vertices, g.m_num_vertices)
335 Вызывает std::swap(m_max_vertex_index, g.m_max_vertex_index)
336 Вызывает std::swap(m_num_edges, g.m_num_edges)
337 Вызывает std::swap(m_max_edge_index, g.m_max_edge_index)
```

<a id="sym-1660953"></a>

## boost::directed_graph::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 341 · function

```
vertices_size_type boost::directed_graph::renumber_vertex_indices(vertex_iterator i,vertex_iterator end,vertices_size_type n)
```

AST · строки 341–352

```
344 Операция — typedef typename property_map< graph_type, vertex_index_t >::type IndexMap;
346 Объявляет — IndexMap indices = get(vertex_index, m_graph);
347 Цикл — for (; i != end; ++i)
349   Записывает в indices[*i] значение n++
351 Возвращает n
```

<a id="sym-1660954"></a>

## boost::directed_graph::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 354 · function

```
vertices_size_type boost::directed_graph::renumber_edge_indices(edge_iterator i,edge_iterator end,vertices_size_type n)
```

AST · строки 354–365

```
357 Операция — typedef typename property_map< graph_type, edge_index_t >::type IndexMap;
359 Объявляет — IndexMap indices = get(edge_index, m_graph);
360 Цикл — for (; i != end; ++i)
362   Записывает в indices[*i] значение n++
364 Возвращает n
```

<a id="sym-1660955"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 379 · function

```
DIRECTED_GRAPH::vertex_descriptor boost::source(typename DIRECTED_GRAPH::edge_descriptor e,DIRECTED_GRAPH const & g)
```

AST · строки 379–383

```
382 Возвращает source(e, g.impl())
```

<a id="sym-1660956"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 386 · function

```
DIRECTED_GRAPH::vertex_descriptor boost::target(typename DIRECTED_GRAPH::edge_descriptor e,DIRECTED_GRAPH const & g)
```

AST · строки 386–390

```
389 Возвращает target(e, g.impl())
```

<a id="sym-1660957"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 393 · function

```
DIRECTED_GRAPH::degree_size_type boost::out_degree(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 393–397

```
396 Возвращает out_degree(v, g.impl())
```

<a id="sym-1660958"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 402 · function

```
std::pair<typename DIRECTED_GRAPH::out_edge_iterator,typename DIRECTED_GRAPH::out_edge_iterator> boost::out_edges(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 402–405

```
404 Возвращает out_edges(v, g.impl())
```

<a id="sym-1660959"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 409 · function

```
DIRECTED_GRAPH::degree_size_type boost::in_degree(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 409–413

```
412 Возвращает in_degree(v, g.impl())
```

<a id="sym-1660960"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 418 · function

```
std::pair<typename DIRECTED_GRAPH::in_edge_iterator,typename DIRECTED_GRAPH::in_edge_iterator> boost::in_edges(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 418–421

```
420 Возвращает in_edges(v, g.impl())
```

<a id="sym-1660961"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 424 · function

```
DIRECTED_GRAPH::degree_size_type boost::degree(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 424–428

```
427 Возвращает degree(v, g.impl())
```

<a id="sym-1660962"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 434 · function

```
std::pair<typename DIRECTED_GRAPH::adjacency_iterator,typename DIRECTED_GRAPH::adjacency_iterator> boost::adjacent_vertices(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 434–438

```
437 Возвращает adjacent_vertices(v, g.impl())
```

<a id="sym-1660963"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 441 · function

```
DIRECTED_GRAPH::vertex_descriptor boost::vertex(typename DIRECTED_GRAPH::vertices_size_type n,DIRECTED_GRAPH const & g)
```

AST · строки 441–445

```
444 Возвращает vertex(n, g.impl())
```

<a id="sym-1660964"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 448 · function

```
std::pair<typename DIRECTED_GRAPH::edge_descriptor,bool> boost::edge(typename DIRECTED_GRAPH::vertex_descriptor u,typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

AST · строки 448–453

```
452 Возвращает edge(u, v, g.impl())
```

<a id="sym-1660965"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 457 · function

```
DIRECTED_GRAPH::vertices_size_type boost::num_vertices(DIRECTED_GRAPH const & g)
```

Возвращает результат g.num_vertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–461

```
460 Возвращает g.num_vertices()
```

<a id="sym-1660966"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 466 · function

```
std::pair<typename DIRECTED_GRAPH::vertex_iterator,typename DIRECTED_GRAPH::vertex_iterator> boost::vertices(DIRECTED_GRAPH const & g)
```

AST · строки 466–469

```
468 Возвращает vertices(g.impl())
```

<a id="sym-1660967"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 473 · function

```
DIRECTED_GRAPH::edges_size_type boost::num_edges(DIRECTED_GRAPH const & g)
```

Возвращает результат g.num_edges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–477

```
476 Возвращает g.num_edges()
```

<a id="sym-1660968"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 482 · function

```
std::pair<typename DIRECTED_GRAPH::edge_iterator,typename DIRECTED_GRAPH::edge_iterator> boost::edges(DIRECTED_GRAPH const & g)
```

AST · строки 482–485

```
484 Возвращает edges(g.impl())
```

<a id="sym-1660969"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 489 · function

```
DIRECTED_GRAPH::vertex_descriptor boost::add_vertex(DIRECTED_GRAPH & g)
```

Возвращает результат g.add_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает g.add_vertex()
```

<a id="sym-1660970"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 495 · function

```
DIRECTED_GRAPH::vertex_descriptor boost::add_vertex(typename DIRECTED_GRAPH::vertex_property_type const & p,DIRECTED_GRAPH & g)
```

Возвращает результат g.add_vertex с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–499

```
498 Возвращает g.add_vertex(p)
```

<a id="sym-1660971"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 502 · function

```
void boost::clear_vertex(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH & g)
```

Возвращает результат g.clear_vertex с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–506

```
505 Возвращает g.clear_vertex(v)
```

<a id="sym-1660972"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 509 · function

```
void boost::remove_vertex(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH & g)
```

Возвращает результат g.remove_vertex с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–513

```
512 Возвращает g.remove_vertex(v)
```

<a id="sym-1660973"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 516 · function

```
std::pair<typename DIRECTED_GRAPH::edge_descriptor,bool> boost::add_edge(typename DIRECTED_GRAPH::vertex_descriptor u,typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH & g)
```

Возвращает результат g.add_edge с аргументами u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–521

```
520 Возвращает g.add_edge(u, v)
```

<a id="sym-1660974"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 524 · function

```
std::pair<typename DIRECTED_GRAPH::edge_descriptor,bool> boost::add_edge(typename DIRECTED_GRAPH::vertex_descriptor u,typename DIRECTED_GRAPH::vertex_descriptor v,typename DIRECTED_GRAPH::edge_property_type const & p,DIRECTED_GRAPH & g)
```

Возвращает результат g.add_edge с аргументами u, v, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–530

```
529 Возвращает g.add_edge(u, v, p)
```

<a id="sym-1660975"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 533 · function

```
void boost::remove_edge(typename DIRECTED_GRAPH::vertex_descriptor u,typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–537

```
536 Возвращает g.remove_edge(u, v)
```

<a id="sym-1660976"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 540 · function

```
void boost::remove_edge(typename DIRECTED_GRAPH::edge_descriptor e,DIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–544

```
543 Возвращает g.remove_edge(e)
```

<a id="sym-1660977"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 547 · function

```
void boost::remove_edge(typename DIRECTED_GRAPH::edge_iterator i,DIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–551

```
550 Возвращает g.remove_edge(i)
```

<a id="sym-1660978"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 554 · function

```
void boost::remove_edge_if(Predicate pred,DIRECTED_GRAPH & g)
```

AST · строки 554–557

```
556 Возвращает remove_edge_if(pred, g.impl())
```

<a id="sym-1660979"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 560 · function

```
void boost::remove_out_edge_if(typename DIRECTED_GRAPH::vertex_descriptor v,Predicate pred,DIRECTED_GRAPH & g)
```

AST · строки 560–564

```
563 Возвращает remove_out_edge_if(v, pred, g.impl())
```

<a id="sym-1660980"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 567 · function

```
void boost::remove_in_edge_if(typename DIRECTED_GRAPH::vertex_descriptor v,Predicate pred,DIRECTED_GRAPH & g)
```

AST · строки 567–571

```
570 Возвращает remove_in_edge_if(v, pred, g.impl())
```

<a id="sym-1660981"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 607 · function

```
property_map<DIRECTED_GRAPH,Property>::type boost::get(Property p,DIRECTED_GRAPH & g)
```

AST · строки 607–611

```
610 Возвращает get(p, g.impl())
```

<a id="sym-1660982"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 614 · function

```
property_map<DIRECTED_GRAPH,Property>::const_type boost::get(Property p,DIRECTED_GRAPH const & g)
```

AST · строки 614–618

```
617 Возвращает get(p, g.impl())
```

<a id="sym-1660983"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 621 · function

```
property_map<DIRECTED_GRAPH,vertex_all_t>::type boost::get(vertex_all_t,DIRECTED_GRAPH & g)
```

AST с фрагментами · строки 621–626

```
624 Возвращает typename property_map< DIRECTED_GRAPH, vertex_all_t >::type( detail::remove_first_property(), get(vertex_all, g.impl()))
```

<a id="sym-1660984"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 629 · function

```
property_map<DIRECTED_GRAPH,vertex_all_t>::const_type boost::get(vertex_all_t,DIRECTED_GRAPH const & g)
```

AST с фрагментами · строки 629–634

```
632 Возвращает typename property_map< DIRECTED_GRAPH, vertex_all_t >::const_type( detail::remove_first_property(), get(vertex_all, g.impl()))
```

<a id="sym-1660985"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 637 · function

```
property_map<DIRECTED_GRAPH,edge_all_t>::type boost::get(edge_all_t,DIRECTED_GRAPH & g)
```

AST с фрагментами · строки 637–642

```
640 Возвращает typename property_map< DIRECTED_GRAPH, edge_all_t >::type( detail::remove_first_property(), get(edge_all, g.impl()))
```

<a id="sym-1660986"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 645 · function

```
property_map<DIRECTED_GRAPH,edge_all_t>::const_type boost::get(edge_all_t,DIRECTED_GRAPH const & g)
```

AST с фрагментами · строки 645–650

```
648 Возвращает typename property_map< DIRECTED_GRAPH, edge_all_t >::const_type( detail::remove_first_property(), get(edge_all, g.impl()))
```

<a id="sym-1660987"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 655 · function

```
property_traits<typename property_map<typename DIRECTED_GRAPH::graph_type,Property>::const_type>::value_type boost::get(Property p,DIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 655–658

```
657 Возвращает get(p, g.impl(), k)
```

<a id="sym-1660988"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 664 · function

```
property_traits<typename property_map<typename DIRECTED_GRAPH::graph_type,vertex_all_t>::const_type>::value_type boost::get(vertex_all_t,DIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 664–667

```
666 Возвращает get(vertex_all, g.impl(), k).m_base
```

<a id="sym-1660989"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 672 · function

```
property_traits<typename property_map<typename DIRECTED_GRAPH::graph_type,edge_all_t>::const_type>::value_type boost::get(edge_all_t,DIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 672–675

```
674 Возвращает get(edge_all, g.impl(), k).m_base
```

<a id="sym-1660990"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 679 · function

```
void boost::put(Property p,DIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST · строки 679–682

```
681 Вызывает put(p, g.impl(), k, v)
```

<a id="sym-1660991"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 685 · function

```
void boost::put(vertex_all_t,DIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST с фрагментами · строки 685–690

```
687 Вызывает put(vertex_all, g.impl(), k, typename DIRECTED_GRAPH::internal_vertex_property( get(vertex_index, g.impl(), k), v))
```

<a id="sym-1660992"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 693 · function

```
void boost::put(edge_all_t,DIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST с фрагментами · строки 693–698

```
695 Вызывает put(edge_all, g.impl(), k, typename DIRECTED_GRAPH::internal_vertex_property( get(edge_index, g.impl(), k), v))
```

<a id="sym-1660993"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 701 · function

```
graph_property<DIRECTED_GRAPH,Property>::type & boost::get_property(DIRECTED_GRAPH & g,Property p)
```

Границы Ctags · строки 701–705

```
704 Возвращает get_property(g.impl(), p)
```

<a id="sym-1660994"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 708 · function

```
graph_property<DIRECTED_GRAPH,Property>::type const & boost::get_property(DIRECTED_GRAPH const & g,Property p)
```

Границы Ctags · строки 708–712

```
711 Возвращает get_property(g.impl(), p)
```

<a id="sym-1660995"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 715 · function

```
void boost::set_property(DIRECTED_GRAPH & g,Property p,Value v)
```

AST · строки 715–718

```
717 Возвращает set_property(g.impl(), p, v)
```

<a id="sym-1660996"></a>

## boost::get_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 723 · function

```
DIRECTED_GRAPH::vertex_index_type boost::get_vertex_index(typename DIRECTED_GRAPH::vertex_descriptor v,DIRECTED_GRAPH const & g)
```

Возвращает результат get с аргументами vertex_index, g, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–727

```
726 Возвращает get(vertex_index, g, v)
```

<a id="sym-1660997"></a>

## boost::max_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 730 · function

```
DIRECTED_GRAPH::vertex_index_type boost::max_vertex_index(DIRECTED_GRAPH const & g)
```

Возвращает результат g.max_vertex_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–734

```
733 Возвращает g.max_vertex_index()
```

<a id="sym-1660998"></a>

## boost::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 737 · function

```
void boost::renumber_vertex_indices(DIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_vertex_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает g.renumber_vertex_indices()
```

<a id="sym-1660999"></a>

## boost::remove_vertex_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 743 · function

```
void boost::remove_vertex_and_renumber_indices(typename DIRECTED_GRAPH::vertex_iterator i,DIRECTED_GRAPH & g)
```

Передаёт управление g.remove_vertex_and_renumber_indices с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 743–747

```
746 Вызывает g.remove_vertex_and_renumber_indices(i)
```

<a id="sym-1661000"></a>

## boost::get_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/directed_graph.hpp, строка 751 · function

```
DIRECTED_GRAPH::edge_index_type boost::get_edge_index(typename DIRECTED_GRAPH::edge_descriptor v,DIRECTED_GRAPH const & g)
```

Возвращает результат get с аргументами edge_index, g, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–755

```
754 Возвращает get(edge_index, g, v)
```

