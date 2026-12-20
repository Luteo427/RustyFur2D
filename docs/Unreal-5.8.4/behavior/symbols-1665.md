# Записи 1664001–1665000

[По модулям](README.md) · [Предыдущий том](symbols-1664.md) · [Следующий том](symbols-1666.md)

<a id="sym-1664001"></a>

## boost::smallest_last_vertex_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/smallest_last_ordering.hpp, строка 60 · function

```
void boost::smallest_last_vertex_ordering(const VertexListGraph & G,Order order,Degree degree,Marker marker,BucketSorter & degree_buckets)
```

AST с фрагментами · строки 60–123

```
63 Операция — typedef typename boost::graph_traits< VertexListGraph > GraphTraits;
64 Операция — typedef typename GraphTraits::vertex_descriptor Vertex;
66 Операция — typedef std::size_t size_type;
68 Объявляет — const size_type num = num_vertices(G);
70 Объявляет — typename GraphTraits::vertex_iterator v, vend;
71 Цикл — for (boost::tie(v, vend) = vertices(G); v != vend; ++v)
73   Вызывает put(marker, *v, num)
74   Вызывает put(degree, *v, out_degree(*v, G))
75   Вызывает degree_buckets.push(*v)
78 Объявляет — size_type minimum_degree = 0;
79 Объявляет — size_type current_order = num - 1;
81 Цикл с условием — while (1)
83   Операция — typedef typename BucketSorter::stack MDStack;
84   Объявляет — MDStack minimum_degree_stack = degree_buckets[minimum_degree];
85   Цикл с условием — while (minimum_degree_stack.empty())
86     Записывает в minimum_degree_stack значение degree_buckets[++minimum_degree]
88   Объявляет — Vertex node = minimum_degree_stack.top();
89   Вызывает put(order, current_order, node)
91   Если (current_order == 0)
92     Выходит из ближайшего цикла или switch — break;
94   Вызывает minimum_degree_stack.pop()
95   Вызывает put(marker, node, 0)
97   Объявляет — typename GraphTraits::adjacency_iterator v, vend;
98   Цикл — for (boost::tie(v, vend) = adjacent_vertices(node, G); v != vend; ++v)
100     Если (get(marker, *v) > current_order)
102       Вызывает put(marker, *v, current_order)
106       Вызывает degree_buckets.remove(*v)
110       Вызывает put(degree, *v, get(degree, *v) - 1)
111       Вызывает BOOST_USING_STD_MIN()
112       Обновляет minimum_degree операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( minimum_degree, get(degree, *v))
116       Вызывает degree_buckets.push(*v)
119   Операция — current_order--
```

<a id="sym-1664002"></a>

## boost::smallest_last_vertex_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/smallest_last_ordering.hpp, строка 126 · function

```
void boost::smallest_last_vertex_ordering(const VertexListGraph & G,Order order)
```

AST · строки 126–137

```
128 Операция — typedef typename graph_traits< VertexListGraph >::vertex_descriptor vertex_descriptor;
130 Операция — typedef typename graph_traits< VertexListGraph >::degree_size_type degree_size_type;
132 Вызывает smallest_last_vertex_ordering(G, order, make_shared_array_property_map( num_vertices(G), degree_size_type(0), get(vertex_index, G)), make_shared_array_property_map( num_vertices(G), (std::size_t)(0), get(vertex_index, G)))
```

<a id="sym-1664003"></a>

## boost::smallest_last_vertex_ordering

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/smallest_last_ordering.hpp, строка 141 · function

```
std::vector<typename graph_traits<VertexListGraph>::vertex_descriptor> boost::smallest_last_vertex_ordering(const VertexListGraph & G)
```

AST · строки 141–149

```
143 Объявляет — std::vector< typename graph_traits< VertexListGraph >::vertex_descriptor > o(num_vertices(G));
145 Вызывает smallest_last_vertex_ordering(G, make_iterator_property_map( o.begin(), typed_identity_property_map< std::size_t >()))
148 Возвращает o
```

<a id="sym-1664004"></a>

## boost::ssca_iterator::ssca_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 50 · function

```
boost::ssca_iterator::ssca_iterator()
```

AST · строки 50–50

```
50 Инициализирует — : gen(), verticesRemaining(0)
50 Пустое тело функции.
```

<a id="sym-1664005"></a>

## boost::ssca_iterator::ssca_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 53 · function

```
boost::ssca_iterator::ssca_iterator(RandomGenerator & gen,vertices_size_type totVertices,vertices_size_type maxCliqueSize,double probUnidirectional,int maxParallelEdges,double probIntercliqueEdges)
```

AST · строки 53–67

```
56 Инициализирует — : gen(&gen) , totVertices(totVertices) , maxCliqueSize(maxCliqueSize) , probUnidirectional(probUnidirectional) , maxParallelEdges(maxParallelEdges) , probIntercliqueEdges(probIntercliqueEdges) , currentClique(0) , verticesRemaining(totVertices)
65 Записывает в cliqueNum значение std::vector< int >(totVertices, -1)
66 Записывает в current значение std::make_pair(0, 0)
```

<a id="sym-1664006"></a>

## boost::ssca_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 69 · function

```
reference boost::ssca_iterator::operator *() const
```

AST · строки 69–69

```
69 Возвращает current
```

<a id="sym-1664007"></a>

## boost::ssca_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 70 · function

```
pointer boost::ssca_iterator::operator ->() const
```

Применяет унарный оператор & к current и возвращает результат.

AST · строки 70–70

```
70 Возвращает &current
```

<a id="sym-1664008"></a>

## boost::ssca_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 72 · function

```
ssca_iterator & boost::ssca_iterator::operator ++()
```

Границы Ctags с фрагментами · строки 72–158

```
74 Вызывает BOOST_USING_STD_MIN()
75 Цикл с условием — while (values.empty() && verticesRemaining > 0)
77   Объявляет — uniform_int< vertices_size_type > clique_size(1, maxCliqueSize);
78   Объявляет — uniform_int< vertices_size_type > rand_vertex(0, totVertices - 1);
79   Объявляет — uniform_int< int > num_parallel_edges(1, maxParallelEdges);
80   Объявляет — uniform_int< short > direction(0, 1);
81   Объявляет — uniform_01< RandomGenerator > prob(*gen);
82   Объявляет — std::vector< vertices_size_type > cliqueVertices;
84   Вызывает cliqueVertices.clear()
85   Объявляет — vertices_size_type size = min BOOST_PREVENT_MACRO_SUBSTITUTION( clique_size(*gen), verticesRemaining);
87   Цикл с условием — while (cliqueVertices.size() < size)
89     Объявляет — vertices_size_type v = rand_vertex(*gen);
90     Если (cliqueNum[v] == -1)
92       Записывает в cliqueNum[v] значение currentClique
93       Вызывает cliqueVertices.push_back(v)
94       Операция — verticesRemaining--
100   Объявляет — typename std::vector< vertices_size_type >::iterator first, second;
101   Цикл — for (first = cliqueVertices.begin(); first != cliqueVertices.end(); ++first)
103     Цикл — for (second = first + 1; second != cliqueVertices.end(); ++second)
106       Объявляет — Direction d;
107       Объявляет — int edges;
109       Записывает в d значение prob() < probUnidirectional ? (direction(*gen) == 0 ? FORWARD : BACKWARD) : BOTH
113       Если (d & FORWARD)
115         Записывает в edges значение num_parallel_edges(*gen)
116         Цикл — for (int i = 0; i < edges; ++i)
117           Вызывает values.push(std::make_pair(*first, *second))
120       Если (d & BACKWARD)
122         Записывает в edges значение num_parallel_edges(*gen)
123         Цикл — for (int i = 0; i < edges; ++i)
124           Вызывает values.push(std::make_pair(*second, *first))
128   Если (verticesRemaining == 0)
131     Цикл — for (vertices_size_type i = 0; i < totVertices; ++i)
133       Объявляет — double p = probIntercliqueEdges;
134       Цикл — for (vertices_size_type d = 2; d < totVertices / 2; d *= 2, p /= 2)
137         Объявляет — vertices_size_type j = (i + d) % totVertices;
138         Если (cliqueNum[j] != cliqueNum[i] && prob() < p)
140           Объявляет — int edges = num_parallel_edges(*gen);
141           Цикл — for (int i = 0; i < edges; ++i)
142             Вызывает values.push(std::make_pair(i, j))
148   Операция — currentClique++
151 Если (!values.empty())
153   Записывает в current значение values.front()
154   Вызывает values.pop()
157 Возвращает *this
```

<a id="sym-1664009"></a>

## boost::ssca_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 160 · function

```
ssca_iterator boost::ssca_iterator::operator ++(int)
```

AST · строки 160–165

```
162 Объявляет — ssca_iterator temp(*this);
163 Операция — ++(*this)
164 Возвращает temp
```

<a id="sym-1664010"></a>

## boost::ssca_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 167 · function

```
bool boost::ssca_iterator::operator ==(const ssca_iterator & other) const
```

AST · строки 167–171

```
169 Возвращает verticesRemaining == other.verticesRemaining && values.empty() && other.values.empty()
```

<a id="sym-1664011"></a>

## boost::ssca_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/ssca_graph_generator.hpp, строка 173 · function

```
bool boost::ssca_iterator::operator !=(const ssca_iterator & other) const
```

AST · строки 173–176

```
175 Возвращает !(*this == other)
```

<a id="sym-1664012"></a>

## boost::graph::st_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/st_connected.hpp, строка 23 · function

```
bool boost::graph::st_connected(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,ColorMap color)
```

AST с фрагментами · строки 23–75

```
27 Операция — typedef typename property_traits< ColorMap >::value_type Color;
28 Операция — typedef color_traits< Color > ColorTraits;
29 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
32 Вызывает BGL_FORALL_VERTICES_T(v, g, Graph)
33 Вызывает put(color, v, ColorTraits::white())
36 Вызывает put(color, s, ColorTraits::gray())
39 Вызывает put(color, t, ColorTraits::green())
40 Объявляет — queue< Vertex > Q;
41 Вызывает Q.push(s)
42 Вызывает Q.push(t)
44 Цикл с условием — while (!Q.empty())
46   Объявляет — Vertex u = Q.top();
47   Вызывает Q.pop()
48   Объявляет — Color u_color = get(color, u);
50   Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, Graph)
71   Вызывает put(color, u, ColorTraits::black())
74 Возвращает false
```

<a id="sym-1664013"></a>

## boost::graph::st_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/st_connected.hpp, строка 78 · function

```
bool boost::graph::st_connected(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t)
```

AST · строки 78–84

```
82 Возвращает st_connected(g, s, t, make_two_bit_color_map(num_vertices(g), get(vertex_index, g)))
```

<a id="sym-1664014"></a>

## empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 44 · function

```
Graph * empty(long n)
```

Возвращает результат board с аргументами n, 0L, 0L, 0L, 2L, 0L, 0L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает board(n, 0L, 0L, 0L, 2L, 0L, 0L)
```

<a id="sym-1664015"></a>

## boost::graph_traits::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 104 · function

```
vertex_descriptor boost::graph_traits::null_vertex()
```

AST · строки 104–104

```
104 Возвращает NULL
```

<a id="sym-1664016"></a>

## boost::graph_traits::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 122 · function

```
vertex_descriptor boost::graph_traits::null_vertex()
```

AST · строки 122–122

```
122 Возвращает NULL
```

<a id="sym-1664017"></a>

## boost::sgb_edge::sgb_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 142 · function

```
boost::sgb_edge::sgb_edge()
```

AST · строки 142–142

```
142 Инициализирует — : _arc(0), _src(0)
142 Пустое тело функции.
```

<a id="sym-1664018"></a>

## boost::sgb_edge::sgb_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 143 · function

```
boost::sgb_edge::sgb_edge(Arc * a,Vertex * s)
```

AST · строки 143–143

```
143 Инициализирует — : _arc(a), _src(s)
143 Пустое тело функции.
```

<a id="sym-1664019"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 144 · function

```
Vertex * boost::source(self e,sgb_const_graph_ptr)
```

AST · строки 144–144

```
144 Возвращает e._src
```

<a id="sym-1664020"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 145 · function

```
Vertex * boost::target(self e,sgb_const_graph_ptr)
```

AST · строки 145–145

```
145 Возвращает e._arc->tip
```

<a id="sym-1664021"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 146 · function

```
bool boost::operator ==(const self & a,const self & b)
```

Результат определяет оператор == для левого операнда a._arc и правого операнда b._arc.

AST · строки 146–149

```
148 Возвращает a._arc == b._arc
```

<a id="sym-1664022"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 150 · function

```
bool boost::operator !=(const self & a,const self & b)
```

Результат определяет оператор != для левого операнда a._arc и правого операнда b._arc.

AST · строки 150–153

```
152 Возвращает a._arc != b._arc
```

<a id="sym-1664023"></a>

## sgb_out_edge_iterator::sgb_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 177 · function

```
sgb_out_edge_iterator::sgb_out_edge_iterator()
```

AST · строки 177–177

```
177 Инициализирует — : _src(0), _arc(0)
177 Пустое тело функции.
```

<a id="sym-1664024"></a>

## sgb_out_edge_iterator::sgb_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 178 · function

```
sgb_out_edge_iterator::sgb_out_edge_iterator(Vertex * s,Arc * d)
```

AST · строки 178–178

```
178 Инициализирует — : _src(s), _arc(d)
178 Пустое тело функции.
```

<a id="sym-1664025"></a>

## sgb_out_edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 179 · function

```
boost::sgb_edge sgb_out_edge_iterator::operator *()
```

Возвращает результат boost::sgb_edge с аргументами _arc, _src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает boost::sgb_edge(_arc, _src)
```

<a id="sym-1664026"></a>

## sgb_out_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 180 · function

```
self & sgb_out_edge_iterator::operator ++()
```

Границы Ctags · строки 180–184

```
182 Записывает в _arc значение _arc->next
183 Возвращает *this
```

<a id="sym-1664027"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 185 · function

```
bool operator ==(const self & x,const self & y)
```

Результат определяет оператор == для левого операнда x._arc и правого операнда y._arc.

AST · строки 185–188

```
187 Возвращает x._arc == y._arc
```

<a id="sym-1664028"></a>

## sgb_adj_iterator::sgb_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 202 · function

```
sgb_adj_iterator::sgb_adj_iterator()
```

AST · строки 202–202

```
202 Инициализирует — : _arc(0)
202 Пустое тело функции.
```

<a id="sym-1664029"></a>

## sgb_adj_iterator::sgb_adj_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 203 · function

```
sgb_adj_iterator::sgb_adj_iterator(Arc * d)
```

AST · строки 203–203

```
203 Инициализирует — : _arc(d)
203 Пустое тело функции.
```

<a id="sym-1664030"></a>

## sgb_adj_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 204 · function

```
Vertex * sgb_adj_iterator::operator *()
```

AST · строки 204–204

```
204 Возвращает _arc->tip
```

<a id="sym-1664031"></a>

## sgb_adj_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 205 · function

```
self & sgb_adj_iterator::operator ++()
```

Границы Ctags · строки 205–209

```
207 Записывает в _arc значение _arc->next
208 Возвращает *this
```

<a id="sym-1664032"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 210 · function

```
bool operator ==(const self & x,const self & y)
```

Результат определяет оператор == для левого операнда x._arc и правого операнда y._arc.

AST · строки 210–213

```
212 Возвращает x._arc == y._arc
```

<a id="sym-1664033"></a>

## sgb_vertex_iterator::sgb_vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 230 · function

```
sgb_vertex_iterator::sgb_vertex_iterator()
```

AST · строки 230–230

```
230 Инициализирует — : _v(0)
230 Пустое тело функции.
```

<a id="sym-1664034"></a>

## sgb_vertex_iterator::sgb_vertex_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 231 · function

```
sgb_vertex_iterator::sgb_vertex_iterator(Vertex * v)
```

AST · строки 231–231

```
231 Инициализирует — : _v(v)
231 Пустое тело функции.
```

<a id="sym-1664035"></a>

## sgb_vertex_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 232 · function

```
Vertex * sgb_vertex_iterator::operator *()
```

AST · строки 232–232

```
232 Возвращает _v
```

<a id="sym-1664036"></a>

## sgb_vertex_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 233 · function

```
self & sgb_vertex_iterator::operator ++()
```

Границы Ctags · строки 233–237

```
235 Операция — ++_v
236 Возвращает *this
```

<a id="sym-1664037"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 238 · function

```
bool operator ==(const self & x,const self & y)
```

Результат определяет оператор == для левого операнда x._v и правого операнда y._v.

AST · строки 238–241

```
240 Возвращает x._v == y._v
```

<a id="sym-1664038"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 250 · function

```
std::pair<sgb_vertex_iterator,sgb_vertex_iterator> boost::vertices(sgb_const_graph_ptr g)
```

AST · строки 250–255

```
253 Возвращает std::make_pair(sgb_vertex_iterator(g->vertices), sgb_vertex_iterator(g->vertices + g->n))
```

<a id="sym-1664039"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 257 · function

```
std::pair<sgb_out_edge_iterator,sgb_out_edge_iterator> boost::out_edges(Vertex * u,sgb_const_graph_ptr)
```

AST · строки 257–262

```
260 Возвращает std::make_pair( sgb_out_edge_iterator(u, u->arcs), sgb_out_edge_iterator(u, 0))
```

<a id="sym-1664040"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 264 · function

```
boost::graph_traits<sgb_graph_ptr>::degree_size_type boost::out_degree(Vertex * u,sgb_const_graph_ptr g)
```

AST · строки 264–270

```
267 Объявляет — boost::graph_traits< sgb_graph_ptr >::out_edge_iterator i, i_end;
268 Записывает в boost::tie(i, i_end) значение out_edges(u, g)
269 Возвращает std::distance(i, i_end)
```

<a id="sym-1664041"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 274 · function

```
std::pair<sgb_adj_iterator,sgb_adj_iterator> boost::adjacent_vertices(Vertex * u,sgb_const_graph_ptr)
```

AST · строки 274–278

```
277 Возвращает std::make_pair(sgb_adj_iterator(u->arcs), sgb_adj_iterator(0))
```

<a id="sym-1664042"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 280 · function

```
long boost::num_vertices(sgb_const_graph_ptr g)
```

AST · строки 280–280

```
280 Возвращает g->n
```

<a id="sym-1664043"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 281 · function

```
long boost::num_edges(sgb_const_graph_ptr g)
```

AST · строки 281–281

```
281 Возвращает g->m
```

<a id="sym-1664044"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 283 · function

```
Vertex * boost::vertex(long v,sgb_const_graph_ptr g)
```

AST · строки 283–283

```
283 Возвращает g->vertices + v
```

<a id="sym-1664045"></a>

## boost::sgb_vertex_id_map::sgb_vertex_id_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 296 · function

```
boost::sgb_vertex_id_map::sgb_vertex_id_map()
```

AST · строки 296–296

```
296 Инициализирует — : _g(0)
296 Пустое тело функции.
```

<a id="sym-1664046"></a>

## boost::sgb_vertex_id_map::sgb_vertex_id_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 297 · function

```
boost::sgb_vertex_id_map::sgb_vertex_id_map(sgb_graph_ptr g)
```

AST · строки 297–297

```
297 Инициализирует — : _g(g)
297 Пустое тело функции.
```

<a id="sym-1664047"></a>

## boost::sgb_vertex_id_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 298 · function

```
long boost::sgb_vertex_id_map::operator [](Vertex * v) const
```

AST · строки 298–298

```
298 Возвращает v - _g->vertices
```

<a id="sym-1664048"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 303 · function

```
sgb_vertex_id_map boost::get(vertex_index_t,sgb_graph_ptr g)
```

Возвращает результат sgb_vertex_id_map с аргументами g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает sgb_vertex_id_map(g)
```

<a id="sym-1664049"></a>

## boost::sgb_vertex_name_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 317 · function

```
char * boost::sgb_vertex_name_map::operator [](Vertex * v) const
```

AST · строки 317–317

```
317 Возвращает v->name
```

<a id="sym-1664050"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 319 · function

```
sgb_vertex_name_map boost::get(vertex_name_t,sgb_graph_ptr)
```

Возвращает результат sgb_vertex_name_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает sgb_vertex_name_map()
```

<a id="sym-1664051"></a>

## boost::SGB_PROPERTY_TAG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 331 · function

```
boost::SGB_PROPERTY_TAG(vertex,u)
```

Границы Ctags · строки 331–345

```
345 Возвращает u.V
```

<a id="sym-1664052"></a>

## boost::get_util

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 346 · function

```
Arc * & boost::get_util(util & u,Arc *)
```

Границы Ctags · строки 346–346

```
346 Возвращает u.A
```

<a id="sym-1664053"></a>

## boost::get_util

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 347 · function

```
sgb_graph_ptr & boost::get_util(util & u,sgb_graph_ptr)
```

Границы Ctags · строки 347–347

```
347 Возвращает u.G
```

<a id="sym-1664054"></a>

## boost::get_util

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 348 · function

```
char * & boost::get_util(util & u,char *)
```

Границы Ctags · строки 348–348

```
348 Возвращает u.S
```

<a id="sym-1664055"></a>

## boost::get_util

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 349 · function

```
long & boost::get_util(util & u,long)
```

Границы Ctags · строки 349–349

```
349 Возвращает u.I
```

<a id="sym-1664056"></a>

## boost::sgb_vertex_util_map::sgb_vertex_util_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 375 · function

```
boost::sgb_vertex_util_map::sgb_vertex_util_map(Tag tag=Tag ())
```

AST · строки 375–375

```
375 Инициализирует — : tag(tag)
375 Пустое тело функции.
```

<a id="sym-1664057"></a>

## boost::sgb_vertex_util_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 380 · function

```
reference boost::sgb_vertex_util_map::operator [](Vertex * v) const
```

Возвращает результат get_util_field с аргументами v, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает get_util_field(v, tag)
```

<a id="sym-1664058"></a>

## boost::sgb_edge_util_map::sgb_edge_util_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 391 · function

```
boost::sgb_edge_util_map::sgb_edge_util_map(Tag tag=Tag ())
```

AST · строки 391–391

```
391 Инициализирует — : tag(tag)
391 Пустое тело функции.
```

<a id="sym-1664059"></a>

## boost::sgb_edge_util_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 396 · function

```
reference boost::sgb_edge_util_map::operator [](const sgb_edge & e) const
```

Возвращает результат get_util_field с аргументами e._arc, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает get_util_field(e._arc, tag)
```

<a id="sym-1664060"></a>

## boost::get_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 403 · function

```
sgb_vertex_util_map<Tag,const typename Tag::type &> boost::get_property_map(Tag,const sgb_graph_ptr & g,vertex_property_tag)
```

AST · строки 403–407

```
406 Возвращает sgb_vertex_util_map< Tag, const typename Tag::type& >()
```

<a id="sym-1664061"></a>

## boost::get_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 409 · function

```
sgb_vertex_util_map<Tag,typename Tag::type &> boost::get_property_map(Tag,sgb_graph_ptr & g,vertex_property_tag)
```

AST · строки 409–413

```
412 Возвращает sgb_vertex_util_map< Tag, typename Tag::type& >()
```

<a id="sym-1664062"></a>

## boost::get_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 416 · function

```
sgb_edge_util_map<Tag,const typename Tag::type &> boost::get_property_map(Tag,const sgb_graph_ptr & g,edge_property_tag)
```

AST · строки 416–420

```
419 Возвращает sgb_edge_util_map< Tag, const typename Tag::type& >()
```

<a id="sym-1664063"></a>

## boost::get_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 422 · function

```
sgb_edge_util_map<Tag,typename Tag::type &> boost::get_property_map(Tag,sgb_graph_ptr & g,edge_property_tag)
```

AST · строки 422–426

```
425 Возвращает sgb_edge_util_map< Tag, typename Tag::type& >()
```

<a id="sym-1664064"></a>

## boost::sgb_edge_length_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 438 · function

```
reference boost::sgb_edge_length_map::operator [](const sgb_edge & e) const
```

AST · строки 438–438

```
438 Возвращает e._arc->len
```

<a id="sym-1664065"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 441 · function

```
sgb_edge_length_map<const long &> boost::get(edge_length_t,const sgb_graph_ptr &)
```

AST · строки 441–445

```
444 Возвращает sgb_edge_length_map< const long& >()
```

<a id="sym-1664066"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 446 · function

```
sgb_edge_length_map<const long &> boost::get(edge_length_t,const sgb_const_graph_ptr &)
```

AST · строки 446–450

```
449 Возвращает sgb_edge_length_map< const long& >()
```

<a id="sym-1664067"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 451 · function

```
sgb_edge_length_map<long &> boost::get(edge_length_t,sgb_graph_ptr &)
```

AST · строки 451–454

```
453 Возвращает sgb_edge_length_map< long& >()
```

<a id="sym-1664068"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 455 · function

```
long boost::get(edge_length_t,const sgb_graph_ptr &,const sgb_edge & key)
```

AST · строки 455–458

```
457 Возвращает key._arc->len
```

<a id="sym-1664069"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 459 · function

```
long boost::get(edge_length_t,const sgb_const_graph_ptr &,const sgb_edge & key)
```

AST · строки 459–462

```
461 Возвращает key._arc->len
```

<a id="sym-1664070"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stanford_graph.hpp, строка 463 · function

```
void boost::put(edge_length_t,sgb_graph_ptr &,const sgb_edge & key,long value)
```

Выполняет присваивание key._arc->len из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в key._arc->len значение value
```

<a id="sym-1664071"></a>

## boost::detail::stoer_wagner_phase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stoer_wagner_min_cut.hpp, строка 71 · function

```
boost::detail::stoer_wagner_phase(const UndirectedGraph & g,VertexAssignmentMap assignments,const std::set<typename boost::graph_traits<UndirectedGraph>::vertex_descriptor> & assignedVertices,WeightMap weights,KeyedUpdatablePriorityQueue & pq)
```

AST · строки 71–155

```
77 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertex_descriptor vertex_descriptor;
80 Операция — typedef typename boost::property_traits< WeightMap >::value_type weight_type;
83 Вызывает BOOST_ASSERT(pq.empty())
84 Объявляет — typename KeyedUpdatablePriorityQueue::key_map keys = pq.keys();
86 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, UndirectedGraph)
96 Вызывает BOOST_ASSERT(pq.size() >= 2)
98 Объявляет — vertex_descriptor s = boost::graph_traits< UndirectedGraph >::null_vertex();
100 Объявляет — vertex_descriptor t = boost::graph_traits< UndirectedGraph >::null_vertex();
102 Объявляет — weight_type w;
103 Цикл с условием — while (!pq.empty())
105   Объявляет — const vertex_descriptor u = pq.top();
106   Записывает в w значение get(keys, u)
107   Вызывает pq.pop()
109   Записывает в s значение t
110   Записывает в t значение u
112   Вложенное определение — BGL_FORALL_OUTEDGES_T(u, e, g, UndirectedGraph)
126   Объявляет — typename std::set< vertex_descriptor >::const_iterator assignedVertexIt, assignedVertexEnd = assignedVertices.end();
129   Цикл — for (assignedVertexIt = assignedVertices.begin(); assignedVertexIt != assignedVertexEnd; ++assignedVertexIt)
132     Объявляет — const vertex_descriptor uPrime = *assignedVertexIt;
134     Если (get(assignments, uPrime) == u)
136       Вложенное определение — BGL_FORALL_OUTEDGES_T(uPrime, e, g, UndirectedGraph)
154 Возвращает boost::make_tuple(s, t, w)
```

<a id="sym-1664072"></a>

## boost::detail::stoer_wagner_min_cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stoer_wagner_min_cut.hpp, строка 186 · function

```
boost::property_traits<WeightMap>::value_type boost::detail::stoer_wagner_min_cut(const UndirectedGraph & g,WeightMap weights,ParityMap parities,VertexAssignmentMap assignments,KeyedUpdatablePriorityQueue & pq,IndexMap index_map)
```

AST · строки 186–262

```
190 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertex_descriptor vertex_descriptor;
193 Операция — typedef typename boost::property_traits< WeightMap >::value_type weight_type;
195 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertices_size_type vertices_size_type;
198 Операция — typedef typename boost::property_traits< ParityMap >::value_type parity_type;
201 Объявляет — vertices_size_type n = num_vertices(g);
203 Объявляет — std::set< vertex_descriptor > assignedVertices;
207 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, UndirectedGraph) { put(assignments, v, v); }
209 Объявляет — vertex_descriptor s, t;
210 Объявляет — weight_type bestW;
212 Записывает в boost::tie(s, t, bestW) значение boost::detail::stoer_wagner_phase( g, assignments, assignedVertices, weights, pq)
214 Вызывает BOOST_ASSERT(s != t)
215 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, UndirectedGraph)
219 Вызывает put(assignments, t, s)
220 Вызывает assignedVertices.insert(t)
221 Операция — --n
223 Цикл — for (; n >= 2; --n)
225   Объявляет — weight_type w;
226   Записывает в boost::tie(s, t, w) значение boost::detail::stoer_wagner_phase( g, assignments, assignedVertices, weights, pq)
228   Вызывает BOOST_ASSERT(s != t)
230   Если (w < bestW)
232     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, UndirectedGraph)
243     Записывает в bestW значение w
245   Иначе
247     Вложенное определение — BGL_FORALL_VERTICES_T(v, g, UndirectedGraph)
255   Вызывает put(assignments, t, s)
256   Вызывает assignedVertices.insert(t)
259 Вызывает BOOST_ASSERT(pq.empty())
261 Возвращает bestW
```

<a id="sym-1664073"></a>

## boost::stoer_wagner_min_cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stoer_wagner_min_cut.hpp, строка 268 · function

```
boost::property_traits<WeightMap>::value_type boost::stoer_wagner_min_cut(const UndirectedGraph & g,WeightMap weights,ParityMap parities,VertexAssignmentMap assignments,KeyedUpdatablePriorityQueue & pq,IndexMap index_map)
```

AST · строки 268–310

```
273 Вызывает BOOST_CONCEPT_ASSERT((boost::IncidenceGraphConcept< UndirectedGraph >))
274 Вызывает BOOST_CONCEPT_ASSERT((boost::VertexListGraphConcept< UndirectedGraph >))
275 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertex_descriptor vertex_descriptor;
277 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertices_size_type vertices_size_type;
279 Операция — typedef typename boost::graph_traits< UndirectedGraph >::edge_descriptor edge_descriptor;
281 Вызывает BOOST_CONCEPT_ASSERT((boost::Convertible< typename boost::graph_traits< UndirectedGraph >::directed_category, boost::undirected_tag >))
284 Вызывает BOOST_CONCEPT_ASSERT( (boost::ReadablePropertyMapConcept< WeightMap, edge_descriptor >))
288 Вызывает BOOST_CONCEPT_ASSERT( (boost::WritablePropertyMapConcept< ParityMap, vertex_descriptor >))
292 Вызывает BOOST_CONCEPT_ASSERT( (boost::ReadWritePropertyMapConcept< VertexAssignmentMap, vertex_descriptor >))
295 Вызывает BOOST_CONCEPT_ASSERT((boost::Convertible< vertex_descriptor, typename boost::property_traits< VertexAssignmentMap >::value_type >))
297 Вызывает BOOST_CONCEPT_ASSERT( (boost::KeyedUpdatableQueueConcept< KeyedUpdatablePriorityQueue >))
300 Объявляет — vertices_size_type n = num_vertices(g);
301 Если (n < 2)
302   Выбрасывает исключение — throw boost::bad_graph( "the input graph must have at least two vertices.");
304 Иначе
304   Если (!pq.empty())
305     Выбрасывает исключение — throw std::invalid_argument( "the max-priority queue must be empty initially.");
308 Возвращает detail::stoer_wagner_min_cut( g, weights, parities, assignments, pq, index_map)
```

<a id="sym-1664074"></a>

## boost::graph::detail::stoer_wagner_min_cut_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stoer_wagner_min_cut.hpp, строка 322 · function

```
result_type boost::graph::detail::stoer_wagner_min_cut_impl::operator ()(const UndirectedGraph & g,WeightMap weights,const ArgPack & arg_pack) const
```

AST · строки 322–354

```
325 Объявляет — using namespace boost::graph::keywords;
326 Операция — typedef typename boost::graph_traits< UndirectedGraph >::vertex_descriptor vertex_descriptor;
328 Операция — typedef typename boost::property_traits< WeightMap >::value_type weight_type;
331 Операция — typedef boost::detail::make_priority_queue_from_arg_pack_gen< boost::graph::keywords::tag::max_priority_queue, weight_type, vertex_descriptor, std::greater< weight_type > > gen_type;
337 Объявляет — gen_type gen( choose_param(get_param(arg_pack, boost::distance_zero_t()), weight_type(0)));
341 Объявляет — typename boost::result_of< gen_type( const UndirectedGraph&, const ArgPack&) >::type pq = gen(g, arg_pack);
345 Объявляет — boost::dummy_property_map dummy_prop;
346 Возвращает boost::stoer_wagner_min_cut(g, weights, arg_pack[_parity_map | dummy_prop], boost::detail::make_property_map_from_arg_pack_gen< tag::vertex_assignment_map, vertex_descriptor >( vertex_descriptor())(g, arg_pack), pq, boost::detail::override_const_property( arg_pack, _vertex_index_map, g, vertex_index))
```

<a id="sym-1664075"></a>

## boost::graph::stoer_wagner_min_cut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/stoer_wagner_min_cut.hpp, строка 370 · function

```
boost::property_traits<WeightMap>::value_type boost::graph::stoer_wagner_min_cut(const UndirectedGraph & g,WeightMap weights,ParityMap parities,VertexAssignmentMap assignments,KeyedUpdatablePriorityQueue & pq)
```

AST · строки 370–377

```
375 Возвращает stoer_wagner_min_cut( g, weights, parities, assignments, pq, get(vertex_index, g))
```

<a id="sym-1664076"></a>

## boost::detail::tarjan_scc_visitor::tarjan_scc_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 44 · function

```
boost::detail::tarjan_scc_visitor::tarjan_scc_visitor(ComponentMap comp_map,RootMap r,DiscoverTime d,comp_type & c_,Stack & s_)
```

AST · строки 44–53

```
46 Инициализирует — : c(c_) , comp(comp_map) , root(r) , discover_time(d) , dfs_time(time_type()) , s(s_)
52 Пустое тело функции.
```

<a id="sym-1664077"></a>

## boost::detail::tarjan_scc_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 56 · function

```
void boost::detail::tarjan_scc_visitor::discover_vertex(typename graph_traits<Graph>::vertex_descriptor v,const Graph &)
```

AST · строки 56–63

```
59 Вызывает put(root, v, v)
60 Вызывает put(comp, v, (std::numeric_limits< comp_type >::max)())
61 Вызывает put(discover_time, v, dfs_time++)
62 Вызывает s.push(v)
```

<a id="sym-1664078"></a>

## boost::detail::tarjan_scc_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 65 · function

```
void boost::detail::tarjan_scc_visitor::finish_vertex(typename graph_traits<Graph>::vertex_descriptor v,const Graph & g)
```

AST · строки 65–88

```
68 Объявляет — typename graph_traits< Graph >::vertex_descriptor w;
69 Объявляет — typename graph_traits< Graph >::out_edge_iterator ei, ei_end;
70 Цикл — for (boost::tie(ei, ei_end) = out_edges(v, g); ei != ei_end; ++ei)
72   Записывает в w значение target(*ei, g)
73   Если (get(comp, w) == (std::numeric_limits< comp_type >::max)())
74     Вызывает put(root, v, this->min_discover_time(get(root, v), get(root, w)))
77 Если (get(root, v) == v)
79   Тело цикла — do
81     Записывает в w значение s.top()
82     Вызывает s.pop()
83     Вызывает put(comp, w, c)
84     Вызывает put(root, w, v)
79   Условие продолжения — (w != v)
86   Операция — ++c
```

<a id="sym-1664079"></a>

## boost::detail::tarjan_scc_visitor::min_discover_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 92 · function

```
Vertex boost::detail::tarjan_scc_visitor::min_discover_time(Vertex u,Vertex v)
```

AST · строки 92–95

```
94 Возвращает get(discover_time, u) < get(discover_time, v) ? u : v
```

<a id="sym-1664080"></a>

## boost::detail::strong_components_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 107 · function

```
property_traits<ComponentMap>::value_type boost::detail::strong_components_impl(const Graph & g,ComponentMap comp,RootMap root,DiscoverTime discover_time,const bgl_named_params<P,T,R> & params)
```

AST · строки 107–131

```
114 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
115 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< ComponentMap, Vertex >))
117 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept< RootMap, Vertex >))
118 Операция — typedef typename property_traits< RootMap >::value_type RootV;
119 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept< RootV, Vertex >))
120 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< DiscoverTime, Vertex >))
123 Объявляет — typename property_traits< ComponentMap >::value_type total = 0;
125 Объявляет — std::stack< Vertex > s;
126 Объявляет — detail::tarjan_scc_visitor< ComponentMap, RootMap, DiscoverTime, std::stack< Vertex > > vis(comp, root, discover_time, total, s);
129 Вызывает depth_first_search(g, params.visitor(vis))
130 Возвращает total
```

<a id="sym-1664081"></a>

## boost::detail::strong_comp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 143 · function

```
property_traits<ComponentMap>::value_type boost::detail::strong_comp_dispatch2::apply(const Graph & g,ComponentMap comp,RootMap r_map,const bgl_named_params<P,T,R> & params,DiscoverTimeMap time_map)
```

Возвращает результат strong_components_impl с аргументами g, comp, r_map, time_map, params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–147

```
146 Возвращает strong_components_impl(g, comp, r_map, time_map, params)
```

<a id="sym-1664082"></a>

## boost::detail::strong_comp_dispatch2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 155 · function

```
property_traits<ComponentMap>::value_type boost::detail::strong_comp_dispatch2::apply(const Graph & g,ComponentMap comp,RootMap r_map,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 155–168

```
158 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
160 Объявляет — size_type n = num_vertices(g) > 0 ? num_vertices(g) : 1;
161 Объявляет — std::vector< size_type > time_vec(n);
162 Возвращает strong_components_impl(g, comp, r_map, make_iterator_property_map(time_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), time_vec[0]), params)
```

<a id="sym-1664083"></a>

## boost::detail::scc_helper2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 173 · function

```
property_traits<ComponentMap>::value_type boost::detail::scc_helper2(const Graph & g,ComponentMap comp,RootMap r_map,const bgl_named_params<P,T,R> & params,DiscoverTimeMap time_map)
```

AST · строки 173–179

```
177 Возвращает strong_comp_dispatch2< DiscoverTimeMap >::apply( g, comp, r_map, params, time_map)
```

<a id="sym-1664084"></a>

## boost::detail::strong_comp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 186 · function

```
property_traits<ComponentMap>::value_type boost::detail::strong_comp_dispatch1::apply(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & params,RootMap r_map)
```

AST · строки 186–191

```
189 Возвращает scc_helper2(g, comp, r_map, params, get_param(params, vertex_discover_time))
```

<a id="sym-1664085"></a>

## boost::detail::strong_comp_dispatch1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 198 · function

```
property_traits<ComponentMap>::value_type boost::detail::strong_comp_dispatch1::apply(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & params,param_not_found)
```

AST · строки 198–211

```
201 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
202 Объявляет — typename std::vector< Vertex >::size_type n = num_vertices(g) > 0 ? num_vertices(g) : 1;
204 Объявляет — std::vector< Vertex > root_vec(n);
205 Возвращает scc_helper2(g, comp, make_iterator_property_map(root_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), root_vec[0]), params, get_param(params, vertex_discover_time))
```

<a id="sym-1664086"></a>

## boost::detail::scc_helper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 216 · function

```
property_traits<ComponentMap>::value_type boost::detail::scc_helper1(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & params,RootMap r_map)
```

AST · строки 216–222

```
220 Возвращает detail::strong_comp_dispatch1< RootMap >::apply( g, comp, params, r_map)
```

<a id="sym-1664087"></a>

## boost::strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 227 · function

```
property_traits<ComponentMap>::value_type boost::strong_components(const Graph & g,ComponentMap comp,const bgl_named_params<P,T,R> & params BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 227–237

```
232 Операция — typedef typename graph_traits< Graph >::directed_category DirCat;
233 Вызывает BOOST_STATIC_ASSERT( (is_convertible< DirCat*, directed_tag* >::value == true))
235 Возвращает detail::scc_helper1( g, comp, params, get_param(params, vertex_root_t()))
```

<a id="sym-1664088"></a>

## boost::strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 240 · function

```
property_traits<ComponentMap>::value_type boost::strong_components(const Graph & g,ComponentMap comp BOOST_GRAPH_ENABLE_IF_MODELS_PARM (Graph,vertex_list_graph_tag))
```

AST · строки 240–250

```
245 Операция — typedef typename graph_traits< Graph >::directed_category DirCat;
246 Вызывает BOOST_STATIC_ASSERT( (is_convertible< DirCat*, directed_tag* >::value == true))
248 Объявляет — bgl_named_params< int, int > params(0);
249 Возвращает strong_components(g, comp, params)
```

<a id="sym-1664089"></a>

## boost::build_component_lists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 253 · function

```
void boost::build_component_lists(const Graph & g,typename graph_traits<Graph>::vertices_size_type num_scc,ComponentMap component_number,ComponentLists & components)
```

AST · строки 253–261

```
257 Вызывает components.resize(num_scc)
258 Объявляет — typename graph_traits< Graph >::vertex_iterator vi, vi_end;
259 Цикл — for (boost::tie(vi, vi_end) = vertices(g); vi != vi_end; ++vi)
260   Вызывает components[component_number[*vi]].push_back(*vi)
```

<a id="sym-1664090"></a>

## boost::kosaraju_strong_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/strong_components.hpp, строка 288 · function

```
property_traits<ComponentsMap>::value_type boost::kosaraju_strong_components(Graph & G,ComponentsMap c,FinishTime finish_time,ColorMap color)
```

AST · строки 288–341

```
291 Вызывает BOOST_CONCEPT_ASSERT((MutableGraphConcept< Graph >))
294 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
295 Операция — typedef typename property_traits< ColorMap >::value_type ColorValue;
296 Операция — typedef color_traits< ColorValue > Color;
297 Объявляет — typename property_traits< FinishTime >::value_type time = 0;
298 Вызывает depth_first_search(G, make_dfs_visitor(stamp_times(finish_time, time, on_finish_vertex())), color)
302 Объявляет — Graph G_T(num_vertices(G));
303 Вызывает transpose_graph(G, G_T)
305 Операция — typedef typename property_traits< ComponentsMap >::value_type count_type;
307 Объявляет — count_type c_count(0);
308 Объявляет — detail::components_recorder< ComponentsMap > vis(c, c_count);
311 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
312 Цикл — for (boost::tie(ui, ui_end) = vertices(G_T); ui != ui_end; ++ui)
313   Вызывает put(color, *ui, Color::white())
315 Операция — typedef typename property_traits< FinishTime >::value_type D;
316 Операция — typedef indirect_cmp< FinishTime, std::less< D > > Compare;
318 Объявляет — Compare fl(finish_time);
319 Объявляет — std::priority_queue< Vertex, std::vector< Vertex >, Compare > Q(fl);
321 Объявляет — typename graph_traits< Graph >::vertex_iterator i, j, iend, jend;
322 Записывает в boost::tie(i, iend) значение vertices(G_T)
323 Записывает в boost::tie(j, jend) значение vertices(G)
324 Цикл — for (; i != iend; ++i, ++j)
326   Вызывает put(finish_time, *i, get(finish_time, *j))
327   Вызывает Q.push(*i)
330 Цикл с условием — while (!Q.empty())
332   Объявляет — Vertex u = Q.top();
333   Вызывает Q.pop()
334   Если (get(color, u) == Color::white())
336     Вызывает depth_first_visit(G_T, u, vis, color)
337     Операция — ++c_count
340 Возвращает c_count
```

<a id="sym-1664091"></a>

## boost::local_property::local_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 48 · function

```
boost::local_property::local_property(T x)
```

AST · строки 48–48

```
48 Инициализирует — : value(x)
48 Пустое тело функции.
```

<a id="sym-1664092"></a>

## boost::local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 52 · function

```
local_property<T> boost::local(T x)
```

AST · строки 52–55

```
54 Возвращает local_property< T >(x)
```

<a id="sym-1664093"></a>

## boost::global_property::global_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 60 · function

```
boost::global_property::global_property(T x)
```

AST · строки 60–60

```
60 Инициализирует — : value(x)
60 Пустое тело функции.
```

<a id="sym-1664094"></a>

## boost::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 64 · function

```
global_property<T> boost::global(T x)
```

AST · строки 64–67

```
66 Возвращает global_property< T >(x)
```

<a id="sym-1664095"></a>

## boost::subgraph::subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 119 · function

```
boost::subgraph::subgraph()
```

AST · строки 119–119

```
119 Инициализирует — : m_parent(0), m_edge_counter(0)
119 Пустое тело функции.
```

<a id="sym-1664096"></a>

## boost::subgraph::subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 121 · function

```
boost::subgraph::subgraph(const graph_property_type & p)
```

AST · строки 121–124

```
122 Инициализирует — : m_graph(p), m_parent(0), m_edge_counter(0)
123 Пустое тело функции.
```

<a id="sym-1664097"></a>

## boost::subgraph::subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 126 · function

```
boost::subgraph::subgraph(vertices_size_type n,const graph_property_type & p=graph_property_type ())
```

AST · строки 126–134

```
128 Инициализирует — : m_graph(n, p), m_parent(0), m_edge_counter(0), m_global_vertex(n)
130 Объявляет — typename Graph::vertex_iterator v, v_end;
131 Объявляет — vertices_size_type i = 0;
132 Цикл — for (boost::tie(v, v_end) = vertices(m_graph); v != v_end; ++v)
133   Записывает в m_global_vertex[i++] значение *v
```

<a id="sym-1664098"></a>

## boost::subgraph::subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 137 · function

```
boost::subgraph::subgraph(const subgraph & x)
```

AST · строки 137–166

```
137 Инициализирует — : m_parent(x.m_parent), m_edge_counter(0)
139 Если (x.is_root())
141   Записывает в m_graph значение x.m_graph
142   Записывает в m_edge_counter значение x.m_edge_counter
143   Записывает в m_global_vertex значение x.m_global_vertex
144   Записывает в m_global_edge значение x.m_global_edge
146 Иначе
148   Записывает в get_property(*this) значение get_property(x)
149   Объявляет — typename subgraph< Graph >::vertex_iterator vi, vi_end;
150   Записывает в boost::tie(vi, vi_end) значение vertices(x)
151   Цикл — for (; vi != vi_end; ++vi)
153     Вызывает add_vertex(x.local_to_global(*vi), *this)
159 Объявляет — typename subgraph< Graph >::children_iterator i, i_end;
160 Записывает в boost::tie(i, i_end) значение x.children()
161 Цикл — for (; i != i_end; ++i)
163   Вызывает m_children.push_back(new subgraph< Graph >(*i))
164   Записывает в m_children.back()->m_parent значение this
```

<a id="sym-1664099"></a>

## boost::subgraph::~subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 168 · function

```
boost::subgraph::~subgraph()
```

AST · строки 168–175

```
170 Цикл — for (typename ChildrenList::iterator i = m_children.begin(); i != m_children.end(); ++i)
173   Операция — delete *i
```

<a id="sym-1664100"></a>

## boost::subgraph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 178 · function

```
vertex_descriptor boost::subgraph::null_vertex()
```

Возвращает результат Traits::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает Traits::null_vertex()
```

<a id="sym-1664101"></a>

## boost::subgraph::create_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 181 · function

```
subgraph<Graph> & boost::subgraph::create_subgraph()
```

Границы Ctags · строки 181–186

```
183 Вызывает m_children.push_back(new subgraph< Graph >())
184 Записывает в m_children.back()->m_parent значение this
185 Возвращает *m_children.back()
```

<a id="sym-1664102"></a>

## boost::subgraph::create_subgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 190 · function

```
subgraph<Graph> & boost::subgraph::create_subgraph(VertexIterator first,VertexIterator last)
```

Границы Ctags · строки 190–200

```
193 Вызывает m_children.push_back(new subgraph< Graph >())
194 Записывает в m_children.back()->m_parent значение this
195 Цикл — for (; first != last; ++first)
197   Вызывает add_vertex(*first, *m_children.back())
199 Возвращает *m_children.back()
```

<a id="sym-1664103"></a>

## boost::subgraph::local_to_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 203 · function

```
vertex_descriptor boost::subgraph::local_to_global(vertex_descriptor u_local) const
```

AST · строки 203–206

```
205 Возвращает is_root() ? u_local : m_global_vertex[u_local]
```

<a id="sym-1664104"></a>

## boost::subgraph::global_to_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 208 · function

```
vertex_descriptor boost::subgraph::global_to_local(vertex_descriptor u_global) const
```

AST · строки 208–217

```
210 Объявляет — vertex_descriptor u_local;
211 Объявляет — bool in_subgraph;
212 Если (is_root())
213   Возвращает u_global
214 Записывает в boost::tie(u_local, in_subgraph) значение this->find_vertex(u_global)
215 Вызывает BOOST_ASSERT(in_subgraph == true)
216 Возвращает u_local
```

<a id="sym-1664105"></a>

## boost::subgraph::local_to_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 219 · function

```
edge_descriptor boost::subgraph::local_to_global(edge_descriptor e_local) const
```

AST · строки 219–224

```
221 Возвращает is_root() ? e_local : m_global_edge[get(get(edge_index, m_graph), e_local)]
```

<a id="sym-1664106"></a>

## boost::subgraph::global_to_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 226 · function

```
edge_descriptor boost::subgraph::global_to_local(edge_descriptor e_global) const
```

AST · строки 226–232

```
228 Возвращает is_root() ? e_global : (*m_local_edge.find( get(get(edge_index, root().m_graph), e_global))) .second
```

<a id="sym-1664107"></a>

## boost::subgraph::find_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 236 · function

```
std::pair<vertex_descriptor,bool> boost::subgraph::find_vertex(vertex_descriptor u_global) const
```

AST · строки 236–245

```
239 Если (is_root())
240   Возвращает std::make_pair(u_global, true)
241 Объявляет — typename LocalVertexMap::const_iterator i = m_local_vertex.find(u_global);
243 Объявляет — bool valid = i != m_local_vertex.end();
244 Возвращает std::make_pair((valid ? (*i).second : null_vertex()), valid)
```

<a id="sym-1664108"></a>

## boost::subgraph::find_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 249 · function

```
std::pair<edge_descriptor,bool> boost::subgraph::find_edge(edge_descriptor e_global) const
```

AST · строки 249–257

```
251 Если (is_root())
252   Возвращает std::make_pair(e_global, true)
253 Объявляет — typename LocalEdgeMap::const_iterator i = m_local_edge.find(get(get(edge_index, root().m_graph), e_global));
255 Объявляет — bool valid = i != m_local_edge.end();
256 Возвращает std::make_pair((valid ? (*i).second : edge_descriptor()), valid)
```

<a id="sym-1664109"></a>

## boost::subgraph::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 260 · function

```
subgraph & boost::subgraph::parent()
```

Границы Ctags · строки 260–260

```
260 Возвращает *m_parent
```

<a id="sym-1664110"></a>

## boost::subgraph::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 261 · function

```
const subgraph & boost::subgraph::parent() const
```

Границы Ctags · строки 261–261

```
261 Возвращает *m_parent
```

<a id="sym-1664111"></a>

## boost::subgraph::is_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 264 · function

```
bool boost::subgraph::is_root() const
```

Результат определяет оператор == для левого операнда m_parent и правого операнда 0.

AST · строки 264–264

```
264 Возвращает m_parent == 0
```

<a id="sym-1664112"></a>

## boost::subgraph::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 267 · function

```
subgraph & boost::subgraph::root()
```

Границы Ctags · строки 267–267

```
267 Возвращает is_root() ? *this : m_parent->root()
```

<a id="sym-1664113"></a>

## boost::subgraph::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 269 · function

```
const subgraph & boost::subgraph::root() const
```

Границы Ctags · строки 269–272

```
271 Возвращает is_root() ? *this : m_parent->root()
```

<a id="sym-1664114"></a>

## boost::subgraph::children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 286 · function

```
std::pair<const_children_iterator,const_children_iterator> boost::subgraph::children() const
```

AST · строки 286–290

```
288 Возвращает std::make_pair(const_children_iterator(m_children.begin()), const_children_iterator(m_children.end()))
```

<a id="sym-1664115"></a>

## boost::subgraph::children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 292 · function

```
std::pair<children_iterator,children_iterator> boost::subgraph::children()
```

AST · строки 292–296

```
294 Возвращает std::make_pair(children_iterator(m_children.begin()), children_iterator(m_children.end()))
```

<a id="sym-1664116"></a>

## boost::subgraph::num_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 298 · function

```
std::size_t boost::subgraph::num_children() const
```

Возвращает результат m_children.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает m_children.size()
```

<a id="sym-1664117"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 304 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type & boost::subgraph::operator [](Descriptor x)
```

AST · строки 304–307

```
306 Возвращает is_root() ? m_graph[x] : root().m_graph[local_to_global(x)]
```

<a id="sym-1664118"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 311 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type const & boost::subgraph::operator [](Descriptor x) const
```

AST · строки 311–314

```
313 Возвращает is_root() ? m_graph[x] : root().m_graph[local_to_global(x)]
```

<a id="sym-1664119"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 319 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type & boost::subgraph::operator [](local_property<Descriptor> x)
```

Возвращает результат индексирования m_graph значением x.value. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

AST · строки 319–322

```
321 Возвращает m_graph[x.value]
```

<a id="sym-1664120"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 326 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type const & boost::subgraph::operator [](local_property<Descriptor> x) const
```

Возвращает результат индексирования m_graph значением x.value. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

AST · строки 326–329

```
328 Возвращает m_graph[x.value]
```

<a id="sym-1664121"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 336 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type & boost::subgraph::operator [](global_property<Descriptor> x)
```

AST · строки 336–339

```
338 Возвращает (*this)[x.value]
```

<a id="sym-1664122"></a>

## boost::subgraph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 343 · function

```
graph::detail::bundled_result<Graph,Descriptor>::type const & boost::subgraph::operator [](global_property<Descriptor> x) const
```

AST · строки 343–346

```
345 Возвращает (*this)[x.value]
```

<a id="sym-1664123"></a>

## boost::subgraph::local_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 377 · function

```
edge_descriptor boost::subgraph::local_add_edge(vertex_descriptor u_local,vertex_descriptor v_local,edge_descriptor e_global)
```

AST · строки 377–387

```
380 Объявляет — edge_descriptor e_local;
381 Объявляет — bool inserted;
382 Записывает в boost::tie(e_local, inserted) значение add_edge(u_local, v_local, m_graph)
383 Вызывает put(edge_index, m_graph, e_local, m_edge_counter++)
384 Вызывает m_global_edge.push_back(e_global)
385 Записывает в m_local_edge[get(get(edge_index, this->root()), e_global)] значение e_local
386 Возвращает e_local
```

<a id="sym-1664124"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 409 · function

```
subgraph<G>::vertex_descriptor boost::add_vertex(typename subgraph<G>::vertex_descriptor u_global,subgraph<G> & g)
```

AST · строки 409–469

```
412 Вызывает BOOST_ASSERT(!g.is_root())
413 Объявляет — typename subgraph< G >::vertex_descriptor u_local;
414 Объявляет — bool exists_local;
415 Записывает в boost::tie(u_local, exists_local) значение g.find_vertex(u_global)
417 Если (!exists_local)
419   Объявляет — typename subgraph< G >::vertex_descriptor v_global;
420   Объявляет — typename subgraph< G >::edge_descriptor e_global;
422   Если (!g.parent().is_root())
423     Вызывает add_vertex(u_global, g.parent())
425   Записывает в u_local значение add_vertex(g.m_graph)
426   Вызывает g.m_global_vertex.push_back(u_global)
427   Записывает в g.m_local_vertex[u_global] значение u_local
429   Объявляет — subgraph< G >& r = g.root();
433   Объявляет — typename subgraph< G >::out_edge_iterator ei, ei_end;
434   Цикл — for (boost::tie(ei, ei_end) = out_edges(u_global, r); ei != ei_end; ++ei)
437     Записывает в e_global значение *ei
438     Записывает в v_global значение target(e_global, r)
439     Если (g.find_vertex(v_global).second == true)
440       Вызывает g.local_add_edge( u_local, g.global_to_local(v_global), e_global)
444   Если (is_directed(g))
446     Объявляет — typename subgraph< G >::vertex_iterator vi, vi_end;
447     Объявляет — typename subgraph< G >::out_edge_iterator ei, ei_end;
448     Цикл — for (boost::tie(vi, vi_end) = vertices(r); vi != vi_end; ++vi)
450       Записывает в v_global значение *vi
451       Если (v_global == u_global)
452         Переходит к следующей итерации — continue;
453       Если (!g.find_vertex(v_global).second)
454         Переходит к следующей итерации — continue;
455       Цикл — for (boost::tie(ei, ei_end) = out_edges(*vi, r); ei != ei_end; ++ei)
458         Записывает в e_global значение *ei
459         Если (target(e_global, r) == u_global)
461           Вызывает g.local_add_edge( g.global_to_local(v_global), u_local, e_global)
468 Возвращает u_local
```

<a id="sym-1664125"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 479 · function

```
std::pair<typename graph_traits<G>::out_edge_iterator,typename graph_traits<G>::out_edge_iterator> boost::out_edges(typename graph_traits<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат out_edges с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–483

```
482 Возвращает out_edges(v, g.m_graph)
```

<a id="sym-1664126"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 486 · function

```
graph_traits<G>::degree_size_type boost::out_degree(typename graph_traits<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат out_degree с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–490

```
489 Возвращает out_degree(v, g.m_graph)
```

<a id="sym-1664127"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 493 · function

```
graph_traits<G>::vertex_descriptor boost::source(typename graph_traits<G>::edge_descriptor e,const subgraph<G> & g)
```

Возвращает результат source с аргументами e, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–497

```
496 Возвращает source(e, g.m_graph)
```

<a id="sym-1664128"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 500 · function

```
graph_traits<G>::vertex_descriptor boost::target(typename graph_traits<G>::edge_descriptor e,const subgraph<G> & g)
```

Возвращает результат target с аргументами e, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–504

```
503 Возвращает target(e, g.m_graph)
```

<a id="sym-1664129"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 512 · function

```
std::pair<typename graph_traits<G>::in_edge_iterator,typename graph_traits<G>::in_edge_iterator> boost::in_edges(typename graph_traits<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат in_edges с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–516

```
515 Возвращает in_edges(v, g.m_graph)
```

<a id="sym-1664130"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 519 · function

```
graph_traits<G>::degree_size_type boost::in_degree(typename graph_traits<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат in_degree с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–523

```
522 Возвращает in_degree(v, g.m_graph)
```

<a id="sym-1664131"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 526 · function

```
graph_traits<G>::degree_size_type boost::degree(typename graph_traits<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат degree с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–530

```
529 Возвращает degree(v, g.m_graph)
```

<a id="sym-1664132"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 538 · function

```
std::pair<typename subgraph<G>::adjacency_iterator,typename subgraph<G>::adjacency_iterator> boost::adjacent_vertices(typename subgraph<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат adjacent_vertices с аргументами v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–542

```
541 Возвращает adjacent_vertices(v, g.m_graph)
```

<a id="sym-1664133"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 550 · function

```
std::pair<typename subgraph<G>::vertex_iterator,typename subgraph<G>::vertex_iterator> boost::vertices(const subgraph<G> & g)
```

Возвращает результат vertices с аргументами g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает vertices(g.m_graph)
```

<a id="sym-1664134"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 556 · function

```
subgraph<G>::vertices_size_type boost::num_vertices(const subgraph<G> & g)
```

Возвращает результат num_vertices с аргументами g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает num_vertices(g.m_graph)
```

<a id="sym-1664135"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 567 · function

```
std::pair<typename subgraph<G>::edge_iterator,typename subgraph<G>::edge_iterator> boost::edges(const subgraph<G> & g)
```

Возвращает результат edges с аргументами g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает edges(g.m_graph)
```

<a id="sym-1664136"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 573 · function

```
subgraph<G>::edges_size_type boost::num_edges(const subgraph<G> & g)
```

Возвращает результат num_edges с аргументами g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает num_edges(g.m_graph)
```

<a id="sym-1664137"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 582 · function

```
std::pair<typename subgraph<G>::edge_descriptor,bool> boost::edge(typename subgraph<G>::vertex_descriptor u,typename subgraph<G>::vertex_descriptor v,const subgraph<G> & g)
```

Возвращает результат edge с аргументами u, v, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–587

```
586 Возвращает edge(u, v, g.m_graph)
```

<a id="sym-1664138"></a>

## boost::detail::add_edge_recur_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 596 · prototype

```
void boost::detail::add_edge_recur_down(Vertex u_global,Vertex v_global,Edge e_global,subgraph<Graph> & g)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 608](symbols-1665.md#sym-1664139)

<a id="sym-1664139"></a>

## boost::detail::children_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 600 · function

```
void boost::detail::children_add_edge(Vertex u_global,Vertex v_global,Edge e_global,Children & c,subgraph<G> * orig)
```

AST · строки 600–611

```
603 Цикл — for (typename Children::iterator i = c.begin(); i != c.end(); ++i)
605   Если ((*i)->find_vertex(u_global).second && (*i)->find_vertex(v_global).second)
608     Вызывает add_edge_recur_down(u_global, v_global, e_global, **i, orig)
```

<a id="sym-1664140"></a>

## boost::detail::add_edge_recur_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 614 · function

```
void boost::detail::add_edge_recur_down(Vertex u_global,Vertex v_global,Edge e_global,subgraph<Graph> & g,subgraph<Graph> * orig)
```

AST · строки 614–630

```
617 Если (&g != orig)
620   Объявляет — Vertex u_local, v_local;
621   Объявляет — bool u_in_subgraph, v_in_subgraph;
622   Записывает в boost::tie(u_local, u_in_subgraph) значение g.find_vertex(u_global)
623   Записывает в boost::tie(v_local, v_in_subgraph) значение g.find_vertex(v_global)
624   Если (u_in_subgraph && v_in_subgraph)
626     Вызывает g.local_add_edge(u_local, v_local, e_global)
629 Вызывает children_add_edge(u_global, v_global, e_global, g.m_children, orig)
```

<a id="sym-1664141"></a>

## boost::detail::add_edge_recur_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 634 · function

```
std::pair<typename subgraph<Graph>::edge_descriptor,bool> boost::detail::add_edge_recur_up(Vertex u_global,Vertex v_global,const typename Graph::edge_property_type & ep,subgraph<Graph> & g,subgraph<Graph> * orig)
```

AST · строки 634–653

```
638 Если (g.is_root())
640   Объявляет — typename subgraph< Graph >::edge_descriptor e_global;
641   Объявляет — bool inserted;
642   Записывает в boost::tie(e_global, inserted) значение add_edge(u_global, v_global, ep, g.m_graph)
644   Вызывает put(edge_index, g.m_graph, e_global, g.m_edge_counter++)
645   Вызывает g.m_global_edge.push_back(e_global)
646   Вызывает children_add_edge(u_global, v_global, e_global, g.m_children, orig)
647   Возвращает std::make_pair(e_global, inserted)
649 Иначе
651   Возвращает add_edge_recur_up(u_global, v_global, ep, *g.m_parent, orig)
```

<a id="sym-1664142"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 662 · function

```
std::pair<typename subgraph<G>::edge_descriptor,bool> boost::add_edge(typename subgraph<G>::vertex_descriptor u,typename subgraph<G>::vertex_descriptor v,const typename G::edge_property_type & ep,subgraph<G> & g)
```

AST · строки 662–681

```
667 Если (g.is_root())
670   Возвращает detail::add_edge_recur_up(u, v, ep, g, &g)
672 Иначе
674   Объявляет — typename subgraph< G >::edge_descriptor e_local, e_global;
675   Объявляет — bool inserted;
676   Записывает в boost::tie(e_global, inserted) значение detail::add_edge_recur_up( g.local_to_global(u), g.local_to_global(v), ep, g, &g)
678   Записывает в e_local значение g.local_add_edge(u, v, e_global)
679   Возвращает std::make_pair(e_local, inserted)
```

<a id="sym-1664143"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 684 · function

```
std::pair<typename subgraph<G>::edge_descriptor,bool> boost::add_edge(typename subgraph<G>::vertex_descriptor u,typename subgraph<G>::vertex_descriptor v,subgraph<G> & g)
```

AST с фрагментами · строки 684–689

```
688 Возвращает add_edge(u, v, typename G::edge_property_type(), g)
```

<a id="sym-1664144"></a>

## boost::detail::remove_edge_recur_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 696 · prototype

```
void boost::detail::remove_edge_recur_down(Vertex u_global,Vertex v_global,subgraph<Graph> & g)
```

[Разбор связанной реализации](symbols-1665.md#sym-1664146)

Комментарий исходника

```
-------------------------------------------------------------------------
implementation of remove_edge(u,v,g)
```

<a id="sym-1664145"></a>

## boost::detail::children_remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 700 · function

```
void boost::detail::children_remove_edge(Vertex u_global,Vertex v_global,Children & c)
```

AST · строки 700–710

```
702 Цикл — for (typename Children::iterator i = c.begin(); i != c.end(); ++i)
704   Если ((*i)->find_vertex(u_global).second && (*i)->find_vertex(v_global).second)
707     Вызывает remove_edge_recur_down(u_global, v_global, **i)
```

<a id="sym-1664146"></a>

## boost::detail::remove_edge_recur_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 713 · function

```
void boost::detail::remove_edge_recur_down(Vertex u_global,Vertex v_global,subgraph<Graph> & g)
```

AST · строки 713–721

```
716 Объявляет — Vertex u_local, v_local;
717 Записывает в u_local значение g.m_local_vertex[u_global]
718 Записывает в v_local значение g.m_local_vertex[v_global]
719 Вызывает remove_edge(u_local, v_local, g.m_graph)
720 Вызывает children_remove_edge(u_global, v_global, g.m_children)
```

<a id="sym-1664147"></a>

## boost::detail::remove_edge_recur_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 724 · function

```
void boost::detail::remove_edge_recur_up(Vertex u_global,Vertex v_global,subgraph<Graph> & g)
```

AST · строки 724–736

```
727 Если (g.is_root())
729   Вызывает remove_edge(u_global, v_global, g.m_graph)
730   Вызывает children_remove_edge(u_global, v_global, g.m_children)
732 Иначе
734   Вызывает remove_edge_recur_up(u_global, v_global, *g.m_parent)
```

<a id="sym-1664148"></a>

## boost::detail::children_remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 742 · function

```
void boost::detail::children_remove_edge(Edge e_global,Children & c)
```

AST · строки 742–755

```
744 Цикл — for (typename Children::iterator i = c.begin(); i != c.end(); ++i)
746   Объявляет — std::pair< typename subgraph< G >::edge_descriptor, bool > found = (*i)->find_edge(e_global);
748   Если (!found.second)
750     Переходит к следующей итерации — continue;
752   Вызывает children_remove_edge< G >(e_global, (*i)->m_children)
753   Вызывает remove_edge(found.first, (*i)->m_graph)
```

<a id="sym-1664149"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 760 · function

```
void boost::remove_edge(typename subgraph<G>::vertex_descriptor u,typename subgraph<G>::vertex_descriptor v,subgraph<G> & g)
```

AST · строки 760–772

```
763 Если (g.is_root())
765   Вызывает detail::remove_edge_recur_up(u, v, g)
767 Иначе
769   Вызывает detail::remove_edge_recur_up( g.local_to_global(u), g.local_to_global(v), g)
```

<a id="sym-1664150"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 775 · function

```
void boost::remove_edge(typename subgraph<G>::edge_descriptor e,subgraph<G> & g)
```

AST · строки 775–786

```
777 Объявляет — typename subgraph< G >::edge_descriptor e_global = g.local_to_global(e);
778 Ветка препроцессора — #ifndef NDEBUG
779   Объявляет — std::pair< typename subgraph< G >::edge_descriptor, bool > fe = g.find_edge(e_global);
781   Вызывает BOOST_ASSERT(fe.second && fe.first == e)
783 Объявляет — subgraph< G >& root = g.root();
784 Вызывает detail::children_remove_edge< G >(e_global, root.m_children)
785 Вызывает remove_edge(e_global, root.m_graph)
```

<a id="sym-1664151"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 790 · function

```
void boost::remove_edge_if(Predicate p,subgraph<G> & g)
```

AST · строки 790–809

```
792 Цикл с условием — while (true)
794   Объявляет — bool any_removed = false;
795   Операция — typedef typename subgraph< G >::edge_iterator ei_type;
796   Цикл — for (std::pair< ei_type, ei_type > ep = edges(g); ep.first != ep.second; ++ep.first)
799     Если (p(*ep.first))
801       Записывает в any_removed значение true
802       Вызывает remove_edge(*ep.first, g)
803       Выходит из ближайшего цикла или switch — break;
806   Если (!any_removed)
807     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1664152"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 812 · function

```
void boost::clear_vertex(typename subgraph<G>::vertex_descriptor v,subgraph<G> & g)
```

AST · строки 812–822

```
814 Цикл с условием — while (true)
816   Операция — typedef typename subgraph< G >::out_edge_iterator oei_type;
817   Объявляет — std::pair< oei_type, oei_type > p = out_edges(v, g);
818   Если (p.first == p.second)
819     Выходит из ближайшего цикла или switch — break;
820   Вызывает remove_edge(*p.first, g)
```

<a id="sym-1664153"></a>

## boost::detail::add_vertex_recur_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 827 · function

```
subgraph<G>::vertex_descriptor boost::detail::add_vertex_recur_up(subgraph<G> & g)
```

AST · строки 827–844

```
830 Объявляет — typename subgraph< G >::vertex_descriptor u_local, u_global;
831 Если (g.is_root())
833   Записывает в u_global значение add_vertex(g.m_graph)
834   Вызывает g.m_global_vertex.push_back(u_global)
836 Иначе
838   Записывает в u_global значение add_vertex_recur_up(*g.m_parent)
839   Записывает в u_local значение add_vertex(g.m_graph)
840   Вызывает g.m_global_vertex.push_back(u_global)
841   Записывает в g.m_local_vertex[u_global] значение u_local
843 Возвращает u_global
```

<a id="sym-1664154"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 848 · function

```
subgraph<G>::vertex_descriptor boost::add_vertex(subgraph<G> & g)
```

AST · строки 848–865

```
850 Объявляет — typename subgraph< G >::vertex_descriptor u_local, u_global;
851 Если (g.is_root())
853   Записывает в u_global значение add_vertex(g.m_graph)
854   Вызывает g.m_global_vertex.push_back(u_global)
855   Записывает в u_local значение u_global
857 Иначе
859   Записывает в u_global значение detail::add_vertex_recur_up(g.parent())
860   Записывает в u_local значение add_vertex(g.m_graph)
861   Вызывает g.m_global_vertex.push_back(u_global)
862   Записывает в g.m_local_vertex[u_global] значение u_local
864 Возвращает u_local
```

<a id="sym-1664155"></a>

## boost::subgraph_global_property_map::subgraph_global_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 896 · function

```
boost::subgraph_global_property_map::subgraph_global_property_map()
```

AST · строки 896–896

```
896 Пустое тело функции.
```

<a id="sym-1664156"></a>

## boost::subgraph_global_property_map::subgraph_global_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 898 · function

```
boost::subgraph_global_property_map::subgraph_global_property_map(GraphPtr g,Tag tag)
```

AST · строки 898–898

```
898 Инициализирует — : m_g(g), m_tag(tag)
898 Пустое тело функции.
```

<a id="sym-1664157"></a>

## boost::subgraph_global_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 900 · function

```
reference boost::subgraph_global_property_map::operator [](key_type e) const
```

AST · строки 900–904

```
902 Объявляет — PropertyMap pmap = get(m_tag, m_g->root().m_graph);
903 Возвращает m_g->is_root() ? pmap[e] : pmap[m_g->local_to_global(e)]
```

<a id="sym-1664158"></a>

## boost::subgraph_local_property_map::subgraph_local_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 932 · function

```
boost::subgraph_local_property_map::subgraph_local_property_map()
```

AST · строки 932–932

```
932 Пустое тело функции.
```

<a id="sym-1664159"></a>

## boost::subgraph_local_property_map::subgraph_local_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 934 · function

```
boost::subgraph_local_property_map::subgraph_local_property_map(GraphPtr g,Tag tag)
```

AST · строки 934–934

```
934 Инициализирует — : m_g(g), m_tag(tag)
934 Пустое тело функции.
```

<a id="sym-1664160"></a>

## boost::subgraph_local_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 936 · function

```
reference boost::subgraph_local_property_map::operator [](key_type e) const
```

AST · строки 936–941

```
939 Объявляет — PropertyMap pmap = get(m_tag, m_g->m_graph);
940 Возвращает pmap[e]
```

<a id="sym-1664161"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1085 · function

```
property_map<subgraph<G>,Property>::type boost::get(Property p,subgraph<G> & g)
```

AST · строки 1085–1090

```
1088 Операция — typedef typename property_map< subgraph< G >, Property >::type PMap;
1089 Возвращает PMap(&g, p)
```

<a id="sym-1664162"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1093 · function

```
property_map<subgraph<G>,Property>::const_type boost::get(Property p,const subgraph<G> & g)
```

AST · строки 1093–1098

```
1096 Операция — typedef typename property_map< subgraph< G >, Property >::const_type PMap;
1097 Возвращает PMap(&g, p)
```

<a id="sym-1664163"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1103 · function

```
property_traits<typename property_map<subgraph<G>,Property>::const_type>::value_type boost::get(Property p,const subgraph<G> & g,const Key & k)
```

AST · строки 1103–1108

```
1105 Операция — typedef typename property_map< subgraph< G >, Property >::const_type PMap;
1106 Объявляет — PMap pmap(&g, p);
1107 Возвращает pmap[k]
```

<a id="sym-1664164"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1111 · function

```
void boost::put(Property p,subgraph<G> & g,const Key & k,const Value & val)
```

AST · строки 1111–1116

```
1113 Операция — typedef typename property_map< subgraph< G >, Property >::type PMap;
1114 Объявляет — PMap pmap(&g, p);
1115 Записывает в pmap[k] значение val
```

<a id="sym-1664165"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1123 · function

```
property_map<subgraph<G>,global_property<Property>>::type boost::get(global_property<Property> p,subgraph<G> & g)
```

AST · строки 1123–1129

```
1126 Операция — typedef typename property_map< subgraph< G >, global_property< Property > >::type Map;
1128 Возвращает Map(&g, p.value)
```

<a id="sym-1664166"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1133 · function

```
property_map<subgraph<G>,global_property<Property>>::const_type boost::get(global_property<Property> p,const subgraph<G> & g)
```

AST · строки 1133–1138

```
1135 Операция — typedef typename property_map< subgraph< G >, global_property< Property > >::const_type Map;
1137 Возвращает Map(&g, p.value)
```

<a id="sym-1664167"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1145 · function

```
property_map<subgraph<G>,local_property<Property>>::type boost::get(local_property<Property> p,subgraph<G> & g)
```

AST · строки 1145–1152

```
1148 Операция — typedef typename property_map< subgraph< G >, local_property< Property > >::type Map;
1151 Возвращает Map(&g, p.value)
```

<a id="sym-1664168"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1156 · function

```
property_map<subgraph<G>,local_property<Property>>::const_type boost::get(local_property<Property> p,const subgraph<G> & g)
```

AST · строки 1156–1161

```
1158 Операция — typedef typename property_map< subgraph< G >, local_property< Property > >::const_type Map;
1160 Возвращает Map(&g, p.value)
```

<a id="sym-1664169"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1164 · function

```
graph_property<G,Tag>::type & boost::get_property(subgraph<G> & g,Tag tag)
```

Возвращает результат get_property с аргументами g.m_graph, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1164–1168

```
1167 Возвращает get_property(g.m_graph, tag)
```

<a id="sym-1664170"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1171 · function

```
const typename graph_property<G,Tag>::type & boost::get_property(const subgraph<G> & g,Tag tag)
```

Возвращает результат get_property с аргументами g.m_graph, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1171–1175

```
1174 Возвращает get_property(g.m_graph, tag)
```

<a id="sym-1664171"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/subgraph.hpp, строка 1181 · function

```
subgraph<G>::vertex_descriptor boost::vertex(typename subgraph<G>::vertices_size_type n,const subgraph<G> & g)
```

Возвращает результат vertex с аргументами n, g.m_graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1181–1185

```
1184 Возвращает vertex(n, g.m_graph)
```

<a id="sym-1664172"></a>

## boost::detail::MapReducedWeight::MapReducedWeight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 46 · function

```
boost::detail::MapReducedWeight::MapReducedWeight(const Graph & g,Weight w,Distance d,Reversed r)
```

AST · строки 46–49

```
47 Инициализирует — : g_(g), weight_(w), distance_(d), rev_(r)
48 Пустое тело функции.
```

<a id="sym-1664173"></a>

## boost::detail::MapReducedWeight::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 51 · function

```
reference boost::detail::MapReducedWeight::operator [](key_type v) const
```

AST · строки 51–55

```
53 Возвращает get(distance_, source(v, g_)) - get(distance_, target(v, g_)) + get(weight_, v)
```

<a id="sym-1664174"></a>

## boost::detail::make_mapReducedWeight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 65 · function

```
MapReducedWeight<Graph,Weight,Distance,Reversed> boost::detail::make_mapReducedWeight(const Graph & g,Weight w,Distance d,Reversed r)
```

AST · строки 65–70

```
68 Возвращает MapReducedWeight< Graph, Weight, Distance, Reversed >( g, w, d, r)
```

<a id="sym-1664175"></a>

## boost::successive_shortest_path_nonnegative_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 77 · function

```
void boost::successive_shortest_path_nonnegative_weights(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,Distance distance,Distance2 distance_prev)
```

AST · строки 77–117

```
83 Объявляет — filtered_graph< const Graph, is_residual_edge< ResidualCapacity > > gres = detail::residual_graph(g, residual_capacity);
85 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
87 Вложенное определение — BGL_FORALL_EDGES_T(e, g, Graph)
92 Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) { put(distance_prev, v, 0); }
94 Цикл с условием — while (true)
96   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph) { put(pred, v, edge_descriptor()); }
97   Вызывает dijkstra_shortest_paths(gres, s, weight_map( detail::make_mapReducedWeight(gres, weight, distance_prev, rev)) .distance_map(distance) .vertex_index_map(index) .visitor(make_dijkstra_visitor( record_edge_predecessors(pred, on_edge_relaxed()))))
105   Если (get(pred, t) == edge_descriptor())
107     Выходит из ближайшего цикла или switch — break;
110   Вложенное определение — BGL_FORALL_VERTICES_T(v, g, Graph)
115   Вызывает detail::augment(g, s, t, pred, residual_capacity, rev)
```

<a id="sym-1664176"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 126 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch3(const Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,Distance dist,Distance2 dist_pred)
```

Передаёт управление successive_shortest_path_nonnegative_weights с аргументами g, s, t, capacity, residual_capacity, weight, rev, index, pred, dist, dist_pred. Сам вызов записан как отдельная инструкция.

AST · строки 126–134

```
132 Вызывает successive_shortest_path_nonnegative_weights(g, s, t, capacity, residual_capacity, weight, rev, index, pred, dist, dist_pred)
```

<a id="sym-1664177"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 140 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch3(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,Distance dist,param_not_found)
```

AST · строки 140–153

```
146 Операция — typedef typename property_traits< Weight >::value_type D;
148 Объявляет — std::vector< D > d_map(num_vertices(g));
150 Вызывает successive_shortest_path_nonnegative_weights(g, s, t, capacity, residual_capacity, weight, rev, index, pred, dist, make_iterator_property_map(d_map.begin(), index))
```

<a id="sym-1664178"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 158 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch2(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,Distance dist,const bgl_named_params<P,T,R> & params)
```

AST · строки 158–168

```
165 Вызывает successive_shortest_path_nonnegative_weights_dispatch3(g, s, t, capacity, residual_capacity, weight, rev, index, pred, dist, get_param(params, vertex_distance2))
```

<a id="sym-1664179"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 174 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch2(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,param_not_found,const bgl_named_params<P,T,R> & params)
```

AST · строки 174–189

```
181 Операция — typedef typename property_traits< Weight >::value_type D;
183 Объявляет — std::vector< D > d_map(num_vertices(g));
185 Вызывает successive_shortest_path_nonnegative_weights_dispatch3(g, s, t, capacity, residual_capacity, weight, rev, index, pred, make_iterator_property_map(d_map.begin(), index), get_param(params, vertex_distance2))
```

<a id="sym-1664180"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 194 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch1(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,Pred pred,const bgl_named_params<P,T,R> & params)
```

AST · строки 194–203

```
200 Вызывает successive_shortest_path_nonnegative_weights_dispatch2(g, s, t, capacity, residual_capacity, weight, rev, index, pred, get_param(params, vertex_distance), params)
```

<a id="sym-1664181"></a>

## boost::detail::successive_shortest_path_nonnegative_weights_dispatch1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 209 · function

```
void boost::detail::successive_shortest_path_nonnegative_weights_dispatch1(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,Capacity capacity,ResidualCapacity residual_capacity,Weight weight,Reversed rev,VertexIndex index,param_not_found,const bgl_named_params<P,T,R> & params)
```

AST · строки 209–223

```
216 Операция — typedef typename graph_traits< Graph >::edge_descriptor edge_descriptor;
217 Объявляет — std::vector< edge_descriptor > pred_vec(num_vertices(g));
219 Вызывает successive_shortest_path_nonnegative_weights_dispatch2(g, s, t, capacity, residual_capacity, weight, rev, index, make_iterator_property_map(pred_vec.begin(), index), get_param(params, vertex_distance), params)
```

<a id="sym-1664182"></a>

## boost::successive_shortest_path_nonnegative_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 228 · function

```
void boost::successive_shortest_path_nonnegative_weights(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,const bgl_named_params<P,T,R> & params)
```

AST · строки 228–243

```
234 Возвращает detail::successive_shortest_path_nonnegative_weights_dispatch1(g, s, t, choose_const_pmap(get_param(params, edge_capacity), g, edge_capacity), choose_pmap(get_param(params, edge_residual_capacity), g, edge_residual_capacity), choose_const_pmap(get_param(params, edge_weight), g, edge_weight), choose_const_pmap(get_param(params, edge_reverse), g, edge_reverse), choose_const_pmap(get_param(params, vertex_index), g, vertex_index), get_param(params, vertex_predecessor), params)
```

<a id="sym-1664183"></a>

## boost::successive_shortest_path_nonnegative_weights

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/successive_shortest_path_nonnegative_weights.hpp, строка 246 · function

```
void boost::successive_shortest_path_nonnegative_weights(Graph & g,typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t)
```

AST · строки 246–252

```
250 Объявляет — bgl_named_params< int, buffer_param_t > params(0);
251 Вызывает successive_shortest_path_nonnegative_weights(g, s, t, params)
```

<a id="sym-1664184"></a>

## boost::concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 25 · function

```
boost::concepts::BOOST_CONCEPT_USAGE(CycleVisitor)
```

Передаёт управление vis.cycle с аргументами p, g. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает vis.cycle(p, g)
```

<a id="sym-1664185"></a>

## boost::cycle_visitor::cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 85 · function

```
void boost::cycle_visitor::cycle(const Path & p,const Graph & g)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1664186"></a>

## boost::min_max_cycle_visitor::min_max_cycle_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 96 · function

```
boost::min_max_cycle_visitor::min_max_cycle_visitor(std::size_t & min_,std::size_t & max_)
```

AST · строки 96–99

```
97 Инициализирует — : minimum(min_), maximum(max_)
98 Пустое тело функции.
```

<a id="sym-1664187"></a>

## boost::min_max_cycle_visitor::cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 102 · function

```
void boost::min_max_cycle_visitor::cycle(const Path & p,const Graph & g)
```

AST с фрагментами · строки 102–109

```
104 Вызывает BOOST_USING_STD_MIN()
105 Вызывает BOOST_USING_STD_MAX()
106 Объявляет — std::size_t len = p.size();
107 Обновляет minimum операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(minimum, len)
108 Обновляет maximum операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION(maximum, len)
```

<a id="sym-1664188"></a>

## boost::find_min_max_cycle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 114 · function

```
min_max_cycle_visitor boost::find_min_max_cycle(std::size_t & min_,std::size_t & max_)
```

Возвращает результат min_max_cycle_visitor с аргументами min_, max_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–118

```
117 Возвращает min_max_cycle_visitor(min_, max_)
```

<a id="sym-1664189"></a>

## boost::detail::is_vertex_in_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 123 · function

```
bool boost::detail::is_vertex_in_path(const Graph &,typename graph_traits<Graph>::vertex_descriptor v,const Path & p)
```

AST · строки 123–127

```
126 Возвращает (std::find(p.begin(), p.end(), v) != p.end())
```

<a id="sym-1664190"></a>

## boost::detail::is_path_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 130 · function

```
bool boost::detail::is_path_closed(const Graph & g,typename graph_traits<Graph>::vertex_descriptor u,typename graph_traits<Graph>::vertex_descriptor v,const ClosedMatrix & closed)
```

AST · строки 130–144

```
137 Операция — typedef typename ClosedMatrix::const_reference Row;
138 Объявляет — Row r = closed[get(vertex_index, g, u)];
139 Если (find(r.begin(), r.end(), v) != r.end())
141   Возвращает true
143 Возвращает false
```

<a id="sym-1664191"></a>

## boost::detail::can_extend_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 147 · function

```
bool boost::detail::can_extend_path(const Graph & g,typename graph_traits<Graph>::edge_descriptor e,const Path & p,const ClosedMatrix & m)
```

AST · строки 147–169

```
151 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
152 Вызывает BOOST_CONCEPT_ASSERT((VertexIndexGraphConcept< Graph >))
153 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
156 Объявляет — Vertex u = source(e, g), v = target(e, g);
164 Объявляет — bool indices = get(vertex_index, g, p.front()) < get(vertex_index, g, v);
166 Объявляет — bool path = !is_vertex_in_path(g, v, p);
167 Объявляет — bool closed = !is_path_closed(g, u, v, m);
168 Возвращает indices && path && closed
```

<a id="sym-1664192"></a>

## boost::detail::can_wrap_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 172 · function

```
bool boost::detail::can_wrap_path(const Graph & g,const Path & p)
```

AST · строки 172–192

```
174 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
175 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
176 Операция — typedef typename graph_traits< Graph >::out_edge_iterator OutIterator;
182 Объявляет — Vertex u = p.back(), v = p.front();
183 Объявляет — OutIterator i, end;
184 Цикл — for (boost::tie(i, end) = out_edges(u, g); i != end; ++i)
186   Если ((target(*i, g) == v))
188     Возвращает true
191 Возвращает false
```

<a id="sym-1664193"></a>

## boost::detail::extend_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 195 · function

```
graph_traits<Graph>::vertex_descriptor boost::detail::extend_path(const Graph & g,Path & p,ClosedMatrix & closed)
```

AST · строки 195–222

```
198 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< Graph >))
199 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
200 Операция — typedef typename graph_traits< Graph >::out_edge_iterator OutIterator;
203 Объявляет — Vertex u = p.back();
204 Объявляет — Vertex ret = graph_traits< Graph >::null_vertex();
207 Объявляет — OutIterator i, end;
208 Цикл — for (boost::tie(i, end) = out_edges(u, g); i != end; ++i)
210   Объявляет — Vertex v = target(*i, g);
214   Если (can_extend_path(g, *i, p, closed))
216     Вызывает p.push_back(v)
217     Записывает в ret значение v
218     Выходит из ближайшего цикла или switch — break;
221 Возвращает ret
```

<a id="sym-1664194"></a>

## boost::detail::exhaust_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 225 · function

```
bool boost::detail::exhaust_paths(const Graph & g,Path & p,ClosedMatrix & closed)
```

AST · строки 225–253

```
227 Вызывает BOOST_CONCEPT_ASSERT((GraphConcept< Graph >))
228 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
233 Если (p.size() > 1)
237   Объявляет — Vertex last, prev;
238   Записывает в last значение p.back()
239   Вызывает p.pop_back()
240   Записывает в prev значение p.back()
245   Вызывает closed[get(vertex_index, g, last)].clear()
246   Вызывает closed[get(vertex_index, g, prev)].push_back(last)
247   Возвращает true
249 Иначе
251   Возвращает false
```

<a id="sym-1664195"></a>

## boost::detail::all_cycles_from_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 256 · function

```
void boost::detail::all_cycles_from_vertex(const Graph & g,typename graph_traits<Graph>::vertex_descriptor v,Visitor vis,std::size_t minlen,std::size_t maxlen)
```

AST · строки 256–296

```
260 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
261 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
262 Операция — typedef std::vector< Vertex > Path;
263 Вызывает BOOST_CONCEPT_ASSERT((CycleVisitorConcept< Visitor, Path, Graph >))
264 Операция — typedef std::vector< Vertex > VertexList;
265 Операция — typedef std::vector< VertexList > ClosedMatrix;
267 Объявляет — Path p;
268 Объявляет — ClosedMatrix closed(num_vertices(g), VertexList());
269 Объявляет — Vertex null = graph_traits< Graph >::null_vertex();
272 Вызывает p.push_back(v)
274 Цикл с условием — while (1)
278   Объявляет — Vertex j = null;
279   Цикл с условием — while (((j = detail::extend_path(g, p, closed)) != null) && (p.size() < maxlen))
281     Операция — ;
286   Если (detail::can_wrap_path(g, p) && p.size() >= minlen)
288     Вызывает vis.cycle(p, g)
291   Если (!detail::exhaust_paths(g, p, closed))
293     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1664196"></a>

## boost::tiernan_all_cycles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 317 · function

```
void boost::tiernan_all_cycles(const Graph & g,Visitor vis,std::size_t minlen,std::size_t maxlen)
```

AST · строки 317–328

```
320 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
321 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
323 Объявляет — VertexIterator i, end;
324 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
326   Вызывает detail::all_cycles_from_vertex(g, *i, vis, minlen, maxlen)
```

<a id="sym-1664197"></a>

## boost::tiernan_all_cycles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 331 · function

```
void boost::tiernan_all_cycles(const Graph & g,Visitor vis,std::size_t maxlen)
```

AST · строки 331–335

```
333 Операция — typedef typename graph_traits< Graph >::directed_category Dir;
334 Вызывает tiernan_all_cycles(g, vis, detail::min_cycles< Dir >::value, maxlen)
```

<a id="sym-1664198"></a>

## boost::tiernan_all_cycles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 338 · function

```
void boost::tiernan_all_cycles(const Graph & g,Visitor vis)
```

AST · строки 338–343

```
340 Операция — typedef typename graph_traits< Graph >::directed_category Dir;
341 Вызывает tiernan_all_cycles(g, vis, detail::min_cycles< Dir >::value, (std::numeric_limits< std::size_t >::max)())
```

<a id="sym-1664199"></a>

## boost::tiernan_girth_and_circumference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 346 · function

```
std::pair<std::size_t,std::size_t> boost::tiernan_girth_and_circumference(const Graph & g)
```

AST · строки 346–357

```
349 Объявляет — std::size_t min_ = (std::numeric_limits< std::size_t >::max)(), max_ = 0;
350 Вызывает tiernan_all_cycles(g, find_min_max_cycle(min_, max_))
353 Если (max_ == 0)
354   Записывает в max_ значение min_
356 Возвращает std::make_pair(min_, max_)
```

<a id="sym-1664200"></a>

## boost::tiernan_girth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 359 · function

```
std::size_t boost::tiernan_girth(const Graph & g)
```

AST · строки 359–362

```
361 Возвращает tiernan_girth_and_circumference(g).first
```

<a id="sym-1664201"></a>

## boost::tiernan_circumference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tiernan_all_cycles.hpp, строка 365 · function

```
std::size_t boost::tiernan_circumference(const Graph & g)
```

AST · строки 365–368

```
367 Возвращает tiernan_girth_and_circumference(g).second
```

<a id="sym-1664202"></a>

## boost::topo_sort_visitor::topo_sort_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topological_sort.hpp, строка 37 · function

```
boost::topo_sort_visitor::topo_sort_visitor(OutputIterator _iter)
```

AST · строки 37–37

```
37 Инициализирует — : m_iter(_iter)
37 Пустое тело функции.
```

<a id="sym-1664203"></a>

## boost::topo_sort_visitor::back_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topological_sort.hpp, строка 40 · function

```
void boost::topo_sort_visitor::back_edge(const Edge &,Graph &)
```

AST · строки 40–43

```
42 Вызывает BOOST_THROW_EXCEPTION(not_a_dag())
```

<a id="sym-1664204"></a>

## boost::topo_sort_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topological_sort.hpp, строка 46 · function

```
void boost::topo_sort_visitor::finish_vertex(const Vertex & u,Graph &)
```

AST · строки 46–49

```
48 Записывает в *m_iter++ значение u
```

<a id="sym-1664205"></a>

## boost::topological_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topological_sort.hpp, строка 65 · function

```
void boost::topological_sort(VertexListGraph & g,OutputIterator result,const bgl_named_params<P,T,R> & params)
```

AST · строки 65–70

```
68 Операция — typedef topo_sort_visitor< OutputIterator > TopoVisitor;
69 Вызывает depth_first_search(g, params.visitor(TopoVisitor(result)))
```

<a id="sym-1664206"></a>

## boost::topological_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topological_sort.hpp, строка 73 · function

```
void boost::topological_sort(VertexListGraph & g,OutputIterator result)
```

AST · строки 73–77

```
75 Вызывает topological_sort( g, result, bgl_named_params< int, buffer_param_t >(0))
```

<a id="sym-1664207"></a>

## boost::convex_topology::point::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 39 · prototype

```
boost::convex_topology::point::BOOST_STATIC_CONSTANT(std::size_t,dimensions=Dims)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1664208"></a>

## boost::convex_topology::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 40 · function

```
boost::convex_topology::point::point()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1664209"></a>

## boost::convex_topology::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 41 · function

```
double & boost::convex_topology::point::operator [](std::size_t i)
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 41–41

```
41 Возвращает values[i]
```

<a id="sym-1664210"></a>

## boost::convex_topology::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 42 · function

```
const double & boost::convex_topology::point::operator [](std::size_t i) const
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 42–42

```
42 Возвращает values[i]
```

<a id="sym-1664211"></a>

## boost::convex_topology::point_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 51 · prototype

```
boost::convex_topology::point_difference::BOOST_STATIC_CONSTANT(std::size_t,dimensions=Dims)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1664212"></a>

## boost::convex_topology::point_difference::point_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 52 · function

```
boost::convex_topology::point_difference::point_difference()
```

AST · строки 52–56

```
54 Цикл — for (std::size_t i = 0; i < Dims; ++i)
55   Записывает в values[i] значение 0.
```

<a id="sym-1664213"></a>

## boost::convex_topology::point_difference::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 57 · function

```
double & boost::convex_topology::point_difference::operator [](std::size_t i)
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 57–57

```
57 Возвращает values[i]
```

<a id="sym-1664214"></a>

## boost::convex_topology::point_difference::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 58 · function

```
const double & boost::convex_topology::point_difference::operator [](std::size_t i) const
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 58–58

```
58 Возвращает values[i]
```

<a id="sym-1664215"></a>

## boost::convex_topology::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 60 · function

```
point_difference boost::convex_topology::operator +(const point_difference & a,const point_difference & b)
```

AST · строки 60–67

```
63 Объявляет — point_difference result;
64 Цикл — for (std::size_t i = 0; i < Dims; ++i)
65   Записывает в result[i] значение a[i] + b[i]
66 Возвращает result
```

<a id="sym-1664216"></a>

## boost::convex_topology::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 69 · function

```
point_difference & boost::convex_topology::operator +=(point_difference & a,const point_difference & b)
```

Границы Ctags · строки 69–75

```
72 Цикл — for (std::size_t i = 0; i < Dims; ++i)
73   Обновляет a[i] операцией += с b[i]
74 Возвращает a
```

<a id="sym-1664217"></a>

## boost::convex_topology::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 77 · function

```
point_difference boost::convex_topology::operator -(const point_difference & a)
```

AST · строки 77–83

```
79 Объявляет — point_difference result;
80 Цикл — for (std::size_t i = 0; i < Dims; ++i)
81   Записывает в result[i] значение -a[i]
82 Возвращает result
```

<a id="sym-1664218"></a>

## boost::convex_topology::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 85 · function

```
point_difference boost::convex_topology::operator -(const point_difference & a,const point_difference & b)
```

AST · строки 85–92

```
88 Объявляет — point_difference result;
89 Цикл — for (std::size_t i = 0; i < Dims; ++i)
90   Записывает в result[i] значение a[i] - b[i]
91 Возвращает result
```

<a id="sym-1664219"></a>

## boost::convex_topology::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 94 · function

```
point_difference & boost::convex_topology::operator -=(point_difference & a,const point_difference & b)
```

Границы Ctags · строки 94–100

```
97 Цикл — for (std::size_t i = 0; i < Dims; ++i)
98   Обновляет a[i] операцией -= с b[i]
99 Возвращает a
```

<a id="sym-1664220"></a>

## boost::convex_topology::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 102 · function

```
point_difference boost::convex_topology::operator *(const point_difference & a,const point_difference & b)
```

AST · строки 102–109

```
105 Объявляет — point_difference result;
106 Цикл — for (std::size_t i = 0; i < Dims; ++i)
107   Записывает в result[i] значение a[i] * b[i]
108 Возвращает result
```

<a id="sym-1664221"></a>

## boost::convex_topology::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 111 · function

```
point_difference boost::convex_topology::operator *(const point_difference & a,double b)
```

AST · строки 111–117

```
113 Объявляет — point_difference result;
114 Цикл — for (std::size_t i = 0; i < Dims; ++i)
115   Записывает в result[i] значение a[i] * b
116 Возвращает result
```

<a id="sym-1664222"></a>

## boost::convex_topology::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 119 · function

```
point_difference boost::convex_topology::operator *(double a,const point_difference & b)
```

AST · строки 119–125

```
121 Объявляет — point_difference result;
122 Цикл — for (std::size_t i = 0; i < Dims; ++i)
123   Записывает в result[i] значение a * b[i]
124 Возвращает result
```

<a id="sym-1664223"></a>

## boost::convex_topology::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 127 · function

```
point_difference boost::convex_topology::operator /(const point_difference & a,const point_difference & b)
```

AST · строки 127–134

```
130 Объявляет — point_difference result;
131 Цикл — for (std::size_t i = 0; i < Dims; ++i)
132   Записывает в result[i] значение (b[i] == 0.) ? 0. : a[i] / b[i]
133 Возвращает result
```

<a id="sym-1664224"></a>

## boost::convex_topology::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 136 · function

```
double boost::convex_topology::dot(const point_difference & a,const point_difference & b)
```

AST · строки 136–142

```
138 Объявляет — double result = 0;
139 Цикл — for (std::size_t i = 0; i < Dims; ++i)
140   Обновляет result операцией += с a[i] * b[i]
141 Возвращает result
```

<a id="sym-1664225"></a>

## boost::convex_topology::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 152 · function

```
double boost::convex_topology::distance(point a,point b) const
```

AST · строки 152–164

```
154 Объявляет — double dist = 0.;
155 Цикл — for (std::size_t i = 0; i < Dims; ++i)
157   Объявляет — double diff = b[i] - a[i];
158   Записывает в dist значение boost::math::hypot(dist, diff)
163 Возвращает dist
```

<a id="sym-1664226"></a>

## boost::convex_topology::move_position_toward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 166 · function

```
point boost::convex_topology::move_position_toward(point a,double fraction,point b) const
```

AST · строки 166–172

```
168 Объявляет — point result;
169 Цикл — for (std::size_t i = 0; i < Dims; ++i)
170   Записывает в result[i] значение a[i] + (b[i] - a[i]) * fraction
171 Возвращает result
```

<a id="sym-1664227"></a>

## boost::convex_topology::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 174 · function

```
point_difference boost::convex_topology::difference(point a,point b) const
```

AST · строки 174–180

```
176 Объявляет — point_difference result;
177 Цикл — for (std::size_t i = 0; i < Dims; ++i)
178   Записывает в result[i] значение a[i] - b[i]
179 Возвращает result
```

<a id="sym-1664228"></a>

## boost::convex_topology::adjust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 182 · function

```
point boost::convex_topology::adjust(point a,point_difference delta) const
```

AST · строки 182–188

```
184 Объявляет — point result;
185 Цикл — for (std::size_t i = 0; i < Dims; ++i)
186   Записывает в result[i] значение a[i] + delta[i]
187 Возвращает result
```

<a id="sym-1664229"></a>

## boost::convex_topology::pointwise_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 190 · function

```
point boost::convex_topology::pointwise_min(point a,point b) const
```

AST с фрагментами · строки 190–197

```
192 Вызывает BOOST_USING_STD_MIN()
193 Объявляет — point result;
194 Цикл — for (std::size_t i = 0; i < Dims; ++i)
195   Обновляет result[i] операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(a[i], b[i])
196 Возвращает result
```

<a id="sym-1664230"></a>

## boost::convex_topology::pointwise_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 199 · function

```
point boost::convex_topology::pointwise_max(point a,point b) const
```

AST с фрагментами · строки 199–206

```
201 Вызывает BOOST_USING_STD_MAX()
202 Объявляет — point result;
203 Цикл — for (std::size_t i = 0; i < Dims; ++i)
204   Обновляет result[i] операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION(a[i], b[i])
205 Возвращает result
```

<a id="sym-1664231"></a>

## boost::convex_topology::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 208 · function

```
double boost::convex_topology::norm(point_difference delta) const
```

AST · строки 208–214

```
210 Объявляет — double n = 0.;
211 Цикл — for (std::size_t i = 0; i < Dims; ++i)
212   Записывает в n значение boost::math::hypot(n, delta[i])
213 Возвращает n
```

<a id="sym-1664232"></a>

## boost::convex_topology::volume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 216 · function

```
double boost::convex_topology::volume(point_difference delta) const
```

AST · строки 216–222

```
218 Объявляет — double n = 1.;
219 Цикл — for (std::size_t i = 0; i < Dims; ++i)
220   Обновляет n операцией *= с delta[i]
221 Возвращает n
```

<a id="sym-1664233"></a>

## boost::hypercube_topology::hypercube_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 235 · function

```
boost::hypercube_topology::hypercube_topology(double scaling=1.0)
```

AST · строки 235–240

```
236 Инициализирует — : gen_ptr(new RandomNumberGenerator) , rand(new rand_t(*gen_ptr)) , scaling(scaling)
239 Пустое тело функции.
```

<a id="sym-1664234"></a>

## boost::hypercube_topology::hypercube_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 242 · function

```
boost::hypercube_topology::hypercube_topology(RandomNumberGenerator & gen,double scaling=1.0)
```

AST · строки 242–245

```
243 Инициализирует — : gen_ptr(), rand(new rand_t(gen)), scaling(scaling)
244 Пустое тело функции.
```

<a id="sym-1664235"></a>

## boost::hypercube_topology::random_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 247 · function

```
point_type boost::hypercube_topology::random_point() const
```

AST · строки 247–253

```
249 Объявляет — point_type p;
250 Цикл — for (std::size_t i = 0; i < Dims; ++i)
251   Записывает в p[i] значение (*rand)() * scaling
252 Возвращает p
```

<a id="sym-1664236"></a>

## boost::hypercube_topology::bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 255 · function

```
point_type boost::hypercube_topology::bound(point_type a) const
```

AST с фрагментами · строки 255–264

```
257 Вызывает BOOST_USING_STD_MIN()
258 Вызывает BOOST_USING_STD_MAX()
259 Объявляет — point_type p;
260 Цикл — for (std::size_t i = 0; i < Dims; ++i)
261   Обновляет p[i] операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( scaling, max BOOST_PREVENT_MACRO_SUBSTITUTION(-scaling, a[i]))
263 Возвращает p
```

<a id="sym-1664237"></a>

## boost::hypercube_topology::distance_from_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 266 · function

```
double boost::hypercube_topology::distance_from_boundary(point_type a) const
```

AST с фрагментами · строки 266–279

```
268 Вызывает BOOST_USING_STD_MIN()
269 Вызывает BOOST_USING_STD_MAX()
270 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
271   Объявляет — using std::abs;
273 Вызывает BOOST_STATIC_ASSERT(Dims >= 1)
274 Объявляет — double dist = abs(scaling - a[0]);
275 Цикл — for (std::size_t i = 1; i < Dims; ++i)
276   Обновляет dist операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( dist, abs(scaling - a[i]))
278 Возвращает dist
```

<a id="sym-1664238"></a>

## boost::hypercube_topology::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 281 · function

```
point_type boost::hypercube_topology::center() const
```

AST · строки 281–287

```
283 Объявляет — point_type result;
284 Цикл — for (std::size_t i = 0; i < Dims; ++i)
285   Записывает в result[i] значение scaling * .5
286 Возвращает result
```

<a id="sym-1664239"></a>

## boost::hypercube_topology::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 289 · function

```
point_type boost::hypercube_topology::origin() const
```

AST · строки 289–295

```
291 Объявляет — point_type result;
292 Цикл — for (std::size_t i = 0; i < Dims; ++i)
293   Записывает в result[i] значение 0
294 Возвращает result
```

<a id="sym-1664240"></a>

## boost::hypercube_topology::extent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 297 · function

```
point_difference_type boost::hypercube_topology::extent() const
```

AST · строки 297–303

```
299 Объявляет — point_difference_type result;
300 Цикл — for (std::size_t i = 0; i < Dims; ++i)
301   Записывает в result[i] значение scaling
302 Возвращает result
```

<a id="sym-1664241"></a>

## boost::square_topology::square_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 317 · function

```
boost::square_topology::square_topology(double scaling=1.0)
```

AST · строки 317–317

```
317 Инициализирует — : inherited(scaling)
317 Пустое тело функции.
```

<a id="sym-1664242"></a>

## boost::square_topology::square_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 319 · function

```
boost::square_topology::square_topology(RandomNumberGenerator & gen,double scaling=1.0)
```

AST · строки 319–322

```
320 Инициализирует — : inherited(gen, scaling)
321 Пустое тело функции.
```

<a id="sym-1664243"></a>

## boost::rectangle_topology::rectangle_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 331 · function

```
boost::rectangle_topology::rectangle_topology(double left,double top,double right,double bottom)
```

AST · строки 331–339

```
332 Инициализирует — : gen_ptr(new RandomNumberGenerator) , rand(new rand_t(*gen_ptr)) , left(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(left, right)) , top(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(top, bottom)) , right(std::max BOOST_PREVENT_MACRO_SUBSTITUTION(left, right)) , bottom(std::max BOOST_PREVENT_MACRO_SUBSTITUTION(top, bottom))
338 Пустое тело функции.
```

<a id="sym-1664244"></a>

## boost::rectangle_topology::rectangle_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 341 · function

```
boost::rectangle_topology::rectangle_topology(RandomNumberGenerator & gen,double left,double top,double right,double bottom)
```

AST · строки 341–350

```
343 Инициализирует — : gen_ptr() , rand(new rand_t(gen)) , left(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(left, right)) , top(std::min BOOST_PREVENT_MACRO_SUBSTITUTION(top, bottom)) , right(std::max BOOST_PREVENT_MACRO_SUBSTITUTION(left, right)) , bottom(std::max BOOST_PREVENT_MACRO_SUBSTITUTION(top, bottom))
349 Пустое тело функции.
```

<a id="sym-1664245"></a>

## boost::rectangle_topology::random_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 356 · function

```
point_type boost::rectangle_topology::random_point() const
```

AST · строки 356–362

```
358 Объявляет — point_type p;
359 Записывает в p[0] значение (*rand)() * (right - left) + left
360 Записывает в p[1] значение (*rand)() * (bottom - top) + top
361 Возвращает p
```

<a id="sym-1664246"></a>

## boost::rectangle_topology::bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 364 · function

```
point_type boost::rectangle_topology::bound(point_type a) const
```

AST с фрагментами · строки 364–374

```
366 Вызывает BOOST_USING_STD_MIN()
367 Вызывает BOOST_USING_STD_MAX()
368 Объявляет — point_type p;
369 Обновляет p[0] операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( right, max BOOST_PREVENT_MACRO_SUBSTITUTION(left, a[0]))
371 Обновляет p[1] операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION( bottom, max BOOST_PREVENT_MACRO_SUBSTITUTION(top, a[1]))
373 Возвращает p
```

<a id="sym-1664247"></a>

## boost::rectangle_topology::distance_from_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 376 · function

```
double boost::rectangle_topology::distance_from_boundary(point_type a) const
```

AST с фрагментами · строки 376–388

```
378 Вызывает BOOST_USING_STD_MIN()
379 Вызывает BOOST_USING_STD_MAX()
380 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
381   Объявляет — using std::abs;
383 Объявляет — double dist = abs(left - a[0]);
384 Обновляет dist операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(dist, abs(right - a[0]))
385 Обновляет dist операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(dist, abs(top - a[1]))
386 Обновляет dist операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(dist, abs(bottom - a[1]))
387 Возвращает dist
```

<a id="sym-1664248"></a>

## boost::rectangle_topology::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 390 · function

```
point_type boost::rectangle_topology::center() const
```

AST · строки 390–396

```
392 Объявляет — point_type result;
393 Записывает в result[0] значение (left + right) / 2.
394 Записывает в result[1] значение (top + bottom) / 2.
395 Возвращает result
```

<a id="sym-1664249"></a>

## boost::rectangle_topology::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 398 · function

```
point_type boost::rectangle_topology::origin() const
```

AST · строки 398–404

```
400 Объявляет — point_type result;
401 Записывает в result[0] значение left
402 Записывает в result[1] значение top
403 Возвращает result
```

<a id="sym-1664250"></a>

## boost::rectangle_topology::extent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 406 · function

```
point_difference_type boost::rectangle_topology::extent() const
```

AST · строки 406–412

```
408 Объявляет — point_difference_type result;
409 Записывает в result[0] значение right - left
410 Записывает в result[1] значение bottom - top
411 Возвращает result
```

<a id="sym-1664251"></a>

## boost::cube_topology::cube_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 426 · function

```
boost::cube_topology::cube_topology(double scaling=1.0)
```

AST · строки 426–426

```
426 Инициализирует — : inherited(scaling)
426 Пустое тело функции.
```

<a id="sym-1664252"></a>

## boost::cube_topology::cube_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 428 · function

```
boost::cube_topology::cube_topology(RandomNumberGenerator & gen,double scaling=1.0)
```

AST · строки 428–431

```
429 Инициализирует — : inherited(gen, scaling)
430 Пустое тело функции.
```

<a id="sym-1664253"></a>

## boost::ball_topology::ball_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 444 · function

```
boost::ball_topology::ball_topology(double radius=1.0)
```

AST · строки 444–449

```
445 Инициализирует — : gen_ptr(new RandomNumberGenerator) , rand(new rand_t(*gen_ptr)) , radius(radius)
448 Пустое тело функции.
```

<a id="sym-1664254"></a>

## boost::ball_topology::ball_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 451 · function

```
boost::ball_topology::ball_topology(RandomNumberGenerator & gen,double radius=1.0)
```

AST · строки 451–454

```
452 Инициализирует — : gen_ptr(), rand(new rand_t(gen)), radius(radius)
453 Пустое тело функции.
```

<a id="sym-1664255"></a>

## boost::ball_topology::random_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 456 · function

```
point_type boost::ball_topology::random_point() const
```

AST · строки 456–471

```
458 Объявляет — point_type p;
459 Объявляет — double dist_sum;
460 Тело цикла — do
462   Записывает в dist_sum значение 0.0
463   Цикл — for (std::size_t i = 0; i < Dims; ++i)
465     Объявляет — double x = (*rand)() * 2 * radius - radius;
466     Записывает в p[i] значение x
467     Обновляет dist_sum операцией += с x * x
460 Условие продолжения — (dist_sum > radius * radius)
470 Возвращает p
```

<a id="sym-1664256"></a>

## boost::ball_topology::bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 473 · function

```
point_type boost::ball_topology::bound(point_type a) const
```

AST · строки 473–487

```
475 Вызывает BOOST_USING_STD_MIN()
476 Вызывает BOOST_USING_STD_MAX()
477 Объявляет — double r = 0.;
478 Цикл — for (std::size_t i = 0; i < Dims; ++i)
479   Записывает в r значение boost::math::hypot(r, a[i])
480 Если (r <= radius)
481   Возвращает a
482 Объявляет — double scaling_factor = radius / r;
483 Объявляет — point_type p;
484 Цикл — for (std::size_t i = 0; i < Dims; ++i)
485   Записывает в p[i] значение a[i] * scaling_factor
486 Возвращает p
```

<a id="sym-1664257"></a>

## boost::ball_topology::distance_from_boundary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 489 · function

```
double boost::ball_topology::distance_from_boundary(point_type a) const
```

AST · строки 489–495

```
491 Объявляет — double r = 0.;
492 Цикл — for (std::size_t i = 0; i < Dims; ++i)
493   Записывает в r значение boost::math::hypot(r, a[i])
494 Возвращает radius - r
```

<a id="sym-1664258"></a>

## boost::ball_topology::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 497 · function

```
point_type boost::ball_topology::center() const
```

AST · строки 497–503

```
499 Объявляет — point_type result;
500 Цикл — for (std::size_t i = 0; i < Dims; ++i)
501   Записывает в result[i] значение 0
502 Возвращает result
```

<a id="sym-1664259"></a>

## boost::ball_topology::origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 505 · function

```
point_type boost::ball_topology::origin() const
```

AST · строки 505–511

```
507 Объявляет — point_type result;
508 Цикл — for (std::size_t i = 0; i < Dims; ++i)
509   Записывает в result[i] значение -radius
510 Возвращает result
```

<a id="sym-1664260"></a>

## boost::ball_topology::extent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 513 · function

```
point_difference_type boost::ball_topology::extent() const
```

AST · строки 513–519

```
515 Объявляет — point_difference_type result;
516 Цикл — for (std::size_t i = 0; i < Dims; ++i)
517   Записывает в result[i] значение 2. * radius
518 Возвращает result
```

<a id="sym-1664261"></a>

## boost::circle_topology::circle_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 533 · function

```
boost::circle_topology::circle_topology(double radius=1.0)
```

AST · строки 533–533

```
533 Инициализирует — : inherited(radius)
533 Пустое тело функции.
```

<a id="sym-1664262"></a>

## boost::circle_topology::circle_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 535 · function

```
boost::circle_topology::circle_topology(RandomNumberGenerator & gen,double radius=1.0)
```

AST · строки 535–538

```
536 Инициализирует — : inherited(gen, radius)
537 Пустое тело функции.
```

<a id="sym-1664263"></a>

## boost::sphere_topology::sphere_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 547 · function

```
boost::sphere_topology::sphere_topology(double radius=1.0)
```

AST · строки 547–547

```
547 Инициализирует — : inherited(radius)
547 Пустое тело функции.
```

<a id="sym-1664264"></a>

## boost::sphere_topology::sphere_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 549 · function

```
boost::sphere_topology::sphere_topology(RandomNumberGenerator & gen,double radius=1.0)
```

AST · строки 549–552

```
550 Инициализирует — : inherited(gen, radius)
551 Пустое тело функции.
```

<a id="sym-1664265"></a>

## boost::heart_topology::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 565 · function

```
boost::heart_topology::point::point()
```

AST · строки 565–569

```
567 Записывает в values[0] значение 0.0
568 Записывает в values[1] значение 0.0
```

<a id="sym-1664266"></a>

## boost::heart_topology::point::point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 570 · function

```
boost::heart_topology::point::point(double x,double y)
```

AST · строки 570–574

```
572 Записывает в values[0] значение x
573 Записывает в values[1] значение y
```

<a id="sym-1664267"></a>

## boost::heart_topology::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 576 · function

```
double & boost::heart_topology::point::operator [](std::size_t i)
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

Границы Ctags · строки 576–576

```
576 Возвращает values[i]
```

<a id="sym-1664268"></a>

## boost::heart_topology::point::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 577 · function

```
double boost::heart_topology::point::operator [](std::size_t i) const
```

Возвращает результат индексирования values значением i. Проверка допустимости индекса внутри оператора [] зависит от типа values.

AST · строки 577–577

```
577 Возвращает values[i]
```

<a id="sym-1664269"></a>

## boost::heart_topology::in_heart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 583 · function

```
bool boost::heart_topology::in_heart(point p) const
```

AST · строки 583–600

```
585 Ветка препроцессора — #ifndef BOOST_NO_STDC_NAMESPACE
586   Объявляет — using std::abs;
589 Если (p[1] < abs(p[0]) - 2000)
590   Возвращает false
591 Если (p[1] <= -1000)
592   Возвращает true
593 Если (boost::math::hypot(p[0] - -500, p[1] - -500) <= 500. * boost::math::constants::root_two< double >())
595   Возвращает true
596 Если (boost::math::hypot(p[0] - 500, p[1] - -500) <= 500. * boost::math::constants::root_two< double >())
598   Возвращает true
599 Возвращает false
```

<a id="sym-1664270"></a>

## boost::heart_topology::segment_within_heart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 602 · function

```
bool boost::heart_topology::segment_within_heart(point p1,point p2) const
```

AST · строки 602–614

```
605 Если ((p1[0] < 0) == (p2[0] < 0))
606   Возвращает true
607 Если (p1[0] == p2[0])
608   Возвращает true
609 Объявляет — double slope = (p2[1] - p1[1]) / (p2[0] - p1[0]);
610 Объявляет — double intercept = p1[1] - p1[0] * slope;
611 Если (intercept > 0)
612   Возвращает false
613 Возвращает true
```

<a id="sym-1664271"></a>

## boost::heart_topology::heart_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 621 · function

```
boost::heart_topology::heart_topology()
```

AST · строки 621–624

```
622 Инициализирует — : gen_ptr(new RandomNumberGenerator), rand(new rand_t(*gen_ptr))
623 Пустое тело функции.
```

<a id="sym-1664272"></a>

## boost::heart_topology::heart_topology

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 626 · function

```
boost::heart_topology::heart_topology(RandomNumberGenerator & gen)
```

AST · строки 626–629

```
627 Инициализирует — : gen_ptr(), rand(new rand_t(gen))
628 Пустое тело функции.
```

<a id="sym-1664273"></a>

## boost::heart_topology::random_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 631 · function

```
point boost::heart_topology::random_point() const
```

AST · строки 631–648

```
633 Объявляет — point result;
634 Тело цикла — do
636   Записывает в result[0] значение (*rand)() * (1000 + 1000 * boost::math::constants::root_two< double >()) - (500 + 500 * boost::math::constants::root_two< double >())
640   Записывает в result[1] значение (*rand)() * (2000 + 500 * (boost::math::constants::root_two< double >() - 1)) - 2000
634 Условие продолжения — (!in_heart(result))
647 Возвращает result
```

<a id="sym-1664274"></a>

## boost::heart_topology::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 653 · function

```
double boost::heart_topology::distance(point a,point b) const
```

AST · строки 653–666

```
655 Если (segment_within_heart(a, b))
658   Возвращает boost::math::hypot(b[0] - a[0], b[1] - a[1])
660 Иначе
663   Возвращает boost::math::hypot(a[0], a[1]) + boost::math::hypot(b[0], b[1])
```

<a id="sym-1664275"></a>

## boost::heart_topology::move_position_toward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/topology.hpp, строка 668 · function

```
point boost::heart_topology::move_position_toward(point a,double fraction,point b) const
```

AST · строки 668–693

```
670 Если (segment_within_heart(a, b))
673   Возвращает point(a[0] + (b[0] - a[0]) * fraction, a[1] + (b[1] - a[1]) * fraction)
676 Иначе
678   Объявляет — double distance_to_point_a = boost::math::hypot(a[0], a[1]);
679   Объявляет — double distance_to_point_b = boost::math::hypot(b[0], b[1]);
680   Объявляет — double location_of_point = distance_to_point_a / (distance_to_point_a + distance_to_point_b);
682   Если (fraction < location_of_point)
683     Возвращает point(a[0] * (1 - fraction / location_of_point), a[1] * (1 - fraction / location_of_point))
685   Иначе
686     Возвращает point(b[0] * ((fraction - location_of_point) / (1 - location_of_point)), b[1] * ((fraction - location_of_point) / (1 - location_of_point)))
```

<a id="sym-1664276"></a>

## boost::detail::union_successor_sets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 29 · function

```
void boost::detail::union_successor_sets(const std::vector<std::size_t> & s1,const std::vector<std::size_t> & s2,std::vector<std::size_t> & s3)
```

AST с фрагментами · строки 29–35

```
32 Вызывает BOOST_USING_STD_MIN()
33 Цикл — for (std::size_t k = 0; k < s1.size(); ++k)
34   Обновляет s3[k] операцией = min с BOOST_PREVENT_MACRO_SUBSTITUTION(s1[k], s2[k])
```

<a id="sym-1664277"></a>

## boost::detail::subscript_t::subscript_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 47 · function

```
boost::detail::subscript_t::subscript_t(TheContainer & c)
```

AST · строки 47–47

```
47 Инициализирует — : container(&c)
47 Пустое тело функции.
```

<a id="sym-1664278"></a>

## boost::detail::subscript_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 48 · function

```
VT & boost::detail::subscript_t::operator ()(const ST & i) const
```

Границы Ctags · строки 48–48

```
48 Возвращает (*container)[i]
```

<a id="sym-1664279"></a>

## boost::detail::subscript

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 54 · function

```
subscript_t<TheContainer> boost::detail::subscript(TheContainer & c)
```

AST · строки 54–57

```
56 Возвращает subscript_t< TheContainer >(c)
```

<a id="sym-1664280"></a>

## boost::transitive_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 62 · function

```
void boost::transitive_closure(const Graph & g,GraphTC & tc,G_to_TC_VertexMap g_to_tc_map,VertexIndexMap index_map)
```

AST с фрагментами · строки 62–272

```
65 Если (num_vertices(g) == 0)
66   Завершает вызов без значения
67 Операция — typedef typename graph_traits< Graph >::vertex_descriptor vertex;
68 Операция — typedef typename graph_traits< Graph >::vertex_iterator vertex_iterator;
69 Операция — typedef typename property_traits< VertexIndexMap >::value_type size_type;
70 Операция — typedef typename graph_traits< Graph >::adjacency_iterator adjacency_iterator;
73 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph >))
74 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyGraphConcept< Graph >))
75 Вызывает BOOST_CONCEPT_ASSERT((VertexMutableGraphConcept< GraphTC >))
76 Вызывает BOOST_CONCEPT_ASSERT((EdgeMutableGraphConcept< GraphTC >))
77 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< VertexIndexMap, vertex >))
80 Операция — typedef size_type cg_vertex;
81 Объявляет — std::vector< cg_vertex > component_number_vec(num_vertices(g));
82 Объявляет — iterator_property_map< cg_vertex*, VertexIndexMap, cg_vertex, cg_vertex& > component_number(&component_number_vec[0], index_map);
85 Объявляет — const cg_vertex num_scc = strong_components(g, component_number, vertex_index_map(index_map));
88 Объявляет — std::vector< std::vector< vertex > > components;
89 Вызывает build_component_lists(g, num_scc, component_number, components)
91 Операция — typedef boost::adjacency_list< boost::vecS, boost::vecS, boost::directedS > CG_t;
93 Объявляет — CG_t CG(num_scc);
94 Цикл — for (cg_vertex s = 0; s < components.size(); ++s)
96   Объявляет — std::vector< cg_vertex > adj;
97   Цикл — for (size_type i = 0; i < components[s].size(); ++i)
99     Объявляет — vertex u = components[s][i];
100     Объявляет — adjacency_iterator v, v_end;
101     Цикл — for (boost::tie(v, v_end) = adjacent_vertices(u, g); v != v_end; ++v)
104       Объявляет — cg_vertex t = component_number[*v];
105       Если (s != t)
106         Вызывает adj.push_back(t)
109   Вызывает std::sort(adj.begin(), adj.end())
110   Объявляет — const typename std::vector< cg_vertex >::iterator di = std::unique(adj.begin(), adj.end());
113   Цикл — for (typename std::vector< cg_vertex >::const_iterator i = adj.begin(); i != di; ++i)
116     Вызывает add_edge(s, *i, CG)
120 Объявляет — std::vector< cg_vertex > topo_order;
121 Объявляет — std::vector< cg_vertex > topo_number(num_vertices(CG));
122 Вызывает topological_sort(CG, std::back_inserter(topo_order), vertex_index_map(identity_property_map()))
124 Вызывает std::reverse(topo_order.begin(), topo_order.end())
125 Объявляет — size_type n = 0;
126 Цикл — for (typename std::vector< cg_vertex >::iterator iter = topo_order.begin(); iter != topo_order.end(); ++iter)
128   Записывает в topo_number[*iter] значение n++
130 Объявляет — std::vector< std::vector< cg_vertex > > CG_vec(num_vertices(CG));
131 Цикл — for (size_type i = 0; i < num_vertices(CG); ++i)
133   Объявляет — using namespace boost::placeholders;
135   Операция — typedef typename boost::graph_traits< CG_t >::adjacency_iterator cg_adj_iter;
137   Объявляет — std::pair< cg_adj_iter, cg_adj_iter > pr = adjacent_vertices(i, CG);
138   Вызывает CG_vec[i].assign(pr.first, pr.second)
139   Вызывает std::sort(CG_vec[i].begin(), CG_vec[i].end(), boost::bind(std::less< cg_vertex >(), boost::bind(detail::subscript(topo_number), _1), boost::bind(detail::subscript(topo_number), _2)))
145 Объявляет — std::vector< std::vector< cg_vertex > > chains;
147 Объявляет — std::vector< cg_vertex > in_a_chain(CG_vec.size());
148 Цикл — for (typename std::vector< cg_vertex >::iterator i = topo_order.begin(); i != topo_order.end(); ++i)
151   Объявляет — cg_vertex v = *i;
152   Если (!in_a_chain[v])
154     Вызывает chains.emplace_back()
155     Объявляет — std::vector< cg_vertex >& chain = chains.back();
156     Цикл — for (;;)
158       Вызывает chain.push_back(v)
159       Записывает в in_a_chain[v] значение true
161       Объявляет — typename std::vector< cg_vertex >::const_iterator next #ifdef __cpp_lib_not_fn = std::find_if(CG_vec[v].begin(), CG_vec[v].end(), std::not_fn(detail::subscript(in_a_chain)));
165       Операция — #else
166       Фрагмент с неоднозначным синтаксисом — =
166       Вызывает std::find_if(CG_vec[v].begin(), CG_vec[v].end(), std::not1(detail::subscript(in_a_chain)))
168       Операция — #endif
170       Если (next != CG_vec[v].end())
171         Записывает в v значение *next
172       Иначе
173         Выходит из ближайшего цикла или switch — break;
178 Объявляет — std::vector< size_type > chain_number(CG_vec.size());
179 Объявляет — std::vector< size_type > pos_in_chain(CG_vec.size());
180 Цикл — for (size_type i = 0; i < chains.size(); ++i)
181   Цикл — for (size_type j = 0; j < chains[i].size(); ++j)
183     Объявляет — cg_vertex v = chains[i][j];
184     Записывает в chain_number[v] значение i
185     Записывает в pos_in_chain[v] значение j
188 Объявляет — cg_vertex inf = (std::numeric_limits< cg_vertex >::max)();
189 Объявляет — std::vector< std::vector< cg_vertex > > successors( CG_vec.size(), std::vector< cg_vertex >(chains.size(), inf));
191 Цикл — for (typename std::vector< cg_vertex >::reverse_iterator i = topo_order.rbegin(); i != topo_order.rend(); ++i)
195   Объявляет — cg_vertex u = *i;
196   Объявляет — typename std::vector< cg_vertex >::const_iterator adj, adj_last;
197   Цикл — for (adj = CG_vec[u].begin(), adj_last = CG_vec[u].end(); adj != adj_last; ++adj)
200     Объявляет — cg_vertex v = *adj;
201     Если (topo_number[v] < successors[u][chain_number[v]])
204       Вызывает detail::union_successor_sets( successors[u], successors[v], successors[u])
207       Записывает в successors[u][chain_number[v]] значение topo_number[v]
212 Цикл — for (size_type i = 0; i < CG_vec.size(); ++i)
213   Вызывает CG_vec[i].clear()
214 Цикл — for (size_type i = 0; i < CG_vec.size(); ++i)
215   Цикл — for (size_type j = 0; j < chains.size(); ++j)
217     Объявляет — size_type topo_num = successors[i][j];
218     Если (topo_num < inf)
220       Объявляет — cg_vertex v = topo_order[topo_num];
221       Цикл — for (size_type k = pos_in_chain[v]; k < chains[j].size(); ++k)
222         Вызывает CG_vec[i].push_back(chains[j][k])
228 Объявляет — vertex_iterator i, i_end;
229 Цикл — for (boost::tie(i, i_end) = vertices(g); i != i_end; ++i)
230   Записывает в g_to_tc_map[*i] значение add_vertex(tc)
233 Объявляет — typename std::vector< std::vector< cg_vertex > >::const_iterator si, si_end;
234 Цикл — for (si = CG_vec.begin(), si_end = CG_vec.end(); si != si_end; ++si)
236   Объявляет — cg_vertex s = si - CG_vec.begin();
237   Объявляет — typename std::vector< cg_vertex >::const_iterator i, i_end;
238   Цикл — for (i = CG_vec[s].begin(), i_end = CG_vec[s].end(); i != i_end; ++i)
240     Объявляет — cg_vertex t = *i;
241     Цикл — for (size_type k = 0; k < components[s].size(); ++k)
242       Цикл — for (size_type l = 0; l < components[t].size(); ++l)
243         Вызывает add_edge(g_to_tc_map[components[s][k]], g_to_tc_map[components[t][l]], tc)
248 Цикл — for (size_type i = 0; i < components.size(); ++i)
249   Если (components[i].size() > 1)
250     Цикл — for (size_type k = 0; k < components[i].size(); ++k)
251       Цикл — for (size_type l = 0; l < components[i].size(); ++l)
253         Объявляет — vertex u = components[i][k], v = components[i][l];
254         Вызывает add_edge(g_to_tc_map[u], g_to_tc_map[v], tc)
260 Объявляет — vertex_iterator i, i_end;
261 Цикл — for (boost::tie(i, i_end) = vertices(g); i != i_end; ++i)
263   Объявляет — adjacency_iterator ab, ae;
264   Цикл — for (boost::tie(ab, ae) = adjacent_vertices(*i, g); ab != ae; ++ab)
266     Если (*ab == *i)
267       Если (components[component_number[*i]].size() == 1)
268         Вызывает add_edge(g_to_tc_map[*i], g_to_tc_map[*i], tc)
```

<a id="sym-1664281"></a>

## boost::transitive_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 275 · function

```
void boost::transitive_closure(const Graph & g,GraphTC & tc)
```

AST · строки 275–289

```
277 Если (num_vertices(g) == 0)
278   Завершает вызов без значения
279 Операция — typedef typename property_map< Graph, vertex_index_t >::const_type VertexIndexMap;
281 Объявляет — VertexIndexMap index_map = get(vertex_index, g);
283 Операция — typedef typename graph_traits< GraphTC >::vertex_descriptor tc_vertex;
284 Объявляет — std::vector< tc_vertex > to_tc_vec(num_vertices(g));
285 Объявляет — iterator_property_map< tc_vertex*, VertexIndexMap, tc_vertex, tc_vertex& > g_to_tc_map(&to_tc_vec[0], index_map);
288 Вызывает transitive_closure(g, tc, g_to_tc_map, index_map)
```

<a id="sym-1664282"></a>

## boost::detail::transitive_closure_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 295 · function

```
void boost::detail::transitive_closure_dispatch(const Graph & g,GraphTC & tc,G_to_TC_VertexMap g_to_tc_map,VertexIndexMap index_map)
```

AST · строки 295–308

```
298 Операция — typedef typename graph_traits< GraphTC >::vertex_descriptor tc_vertex;
299 Объявляет — typename std::vector< tc_vertex >::size_type n = is_default_param(g_to_tc_map) ? num_vertices(g) : 1;
301 Объявляет — std::vector< tc_vertex > to_tc_vec(n);
303 Вызывает transitive_closure(g, tc, choose_param(g_to_tc_map, make_iterator_property_map( to_tc_vec.begin(), index_map, to_tc_vec[0])), index_map)
```

<a id="sym-1664283"></a>

## boost::transitive_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 313 · function

```
void boost::transitive_closure(const Graph & g,GraphTC & tc,const bgl_named_params<P,T,R> & params)
```

AST · строки 313–321

```
316 Если (num_vertices(g) == 0)
317   Завершает вызов без значения
318 Вызывает detail::transitive_closure_dispatch(g, tc, get_param(params, orig_to_copy_t()), choose_const_pmap(get_param(params, vertex_index), g, vertex_index))
```

<a id="sym-1664284"></a>

## boost::warshall_transitive_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 323 · function

```
void boost::warshall_transitive_closure(G & g)
```

AST · строки 323–345

```
325 Операция — typedef typename graph_traits< G >::vertex_iterator vertex_iterator;
327 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< G >))
328 Вызывает BOOST_CONCEPT_ASSERT((EdgeMutableGraphConcept< G >))
336 Объявляет — vertex_iterator ki, ke, ii, ie, ji, je;
337 Цикл — for (boost::tie(ki, ke) = vertices(g); ki != ke; ++ki)
338   Цикл — for (boost::tie(ii, ie) = vertices(g); ii != ie; ++ii)
339     Если (edge(*ii, *ki, g).second)
340       Цикл — for (boost::tie(ji, je) = vertices(g); ji != je; ++ji)
341         Если (!edge(*ii, *ji, g).second && edge(*ki, *ji, g).second)
343           Вызывает add_edge(*ii, *ji, g)
```

<a id="sym-1664285"></a>

## boost::warren_transitive_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_closure.hpp, строка 347 · function

```
void boost::warren_transitive_closure(G & g)
```

AST · строки 347–388

```
349 Объявляет — using namespace boost;
350 Операция — typedef typename graph_traits< G >::vertex_iterator vertex_iterator;
352 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< G >))
353 Вызывает BOOST_CONCEPT_ASSERT((EdgeMutableGraphConcept< G >))
356 Если (num_vertices(g) == 0)
357   Завершает вызов без значения
365 Объявляет — vertex_iterator ic, ie, jc, je, kc, ke;
366 Цикл — for (boost::tie(ic, ie) = vertices(g), ++ic; ic != ie; ++ic)
367   Цикл — for (boost::tie(kc, ke) = vertices(g); *kc != *ic; ++kc)
368     Если (edge(*ic, *kc, g).second)
369       Цикл — for (boost::tie(jc, je) = vertices(g); jc != je; ++jc)
370         Если (!edge(*ic, *jc, g).second && edge(*kc, *jc, g).second)
372           Вызывает add_edge(*ic, *jc, g)
380 Цикл — for (boost::tie(ic, ie) = vertices(g), --ie; ic != ie; ++ic)
381   Цикл — for (kc = ic, ke = ie, ++kc; kc != ke; ++kc)
382     Если (edge(*ic, *kc, g).second)
383       Цикл — for (boost::tie(jc, je) = vertices(g); jc != je; ++jc)
384         Если (!edge(*ic, *jc, g).second && edge(*kc, *jc, g).second)
386           Вызывает add_edge(*ic, *jc, g)
```

<a id="sym-1664286"></a>

## boost::transitive_reduction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transitive_reduction.hpp, строка 45 · function

```
boost::transitive_reduction(const Graph & g,GraphTR & tr,G_to_TR_VertexMap g_to_tr_map,VertexIndexMap g_index_map)
```

AST · строки 45–133

```
48 Операция — typedef typename graph_traits< Graph >::vertex_descriptor Vertex;
49 Операция — typedef typename graph_traits< Graph >::vertex_iterator VertexIterator;
50 Операция — typedef typename std::vector< Vertex >::size_type size_type;
52 Объявляет — std::vector< Vertex > topo_order;
53 Вызывает topological_sort(g, std::back_inserter(topo_order))
55 Объявляет — std::vector< size_type > topo_number_storage(num_vertices(g));
57 Объявляет — iterator_property_map< size_type*, VertexIndexMap, size_type, size_type& > topo_number(&topo_number_storage[0], g_index_map);
61 Объявляет — typename std::vector< Vertex >::reverse_iterator it = topo_order.rbegin();
63 Объявляет — size_type n = 0;
64 Цикл — for (; it != topo_order.rend(); ++it, ++n)
66   Записывает в topo_number[*it] значение n
70 Объявляет — std::vector< std::vector< bool > > edge_in_closure( num_vertices(g), std::vector< bool >(num_vertices(g), false));
73 Объявляет — typename std::vector< Vertex >::reverse_iterator it = topo_order.rbegin();
75 Цикл — for (; it != topo_order.rend(); ++it)
77   Записывает в g_to_tr_map[*it] значение add_vertex(tr)
81 Объявляет — typename std::vector< Vertex >::iterator it = topo_order.begin(), end = topo_order.end();
83 Цикл — for (; it != end; ++it)
85   Объявляет — size_type i = topo_number[*it];
86   Записывает в edge_in_closure[i][i] значение true
87   Объявляет — std::vector< Vertex > neighbors;
93   Объявляет — typename Graph::out_edge_iterator oi, oi_end;
94   Цикл — for (boost::tie(oi, oi_end) = out_edges(*it, g); oi != oi_end; ++oi)
96     Вызывает neighbors.push_back(target(*oi, g))
102   Объявляет — typename std::vector< Vertex >::reverse_iterator rit = topo_order.rbegin(), rend = topo_order.rend();
105   Цикл — for (; rit != rend; ++rit)
108     Если (std::find(neighbors.begin(), neighbors.end(), *rit) != neighbors.end())
111       Объявляет — size_type j = topo_number[*rit];
112       Если (not edge_in_closure[i][j])
114         Цикл — for (size_type k = j; k < num_vertices(g); ++k)
116           Если (not edge_in_closure[i][k])
120             Записывает в edge_in_closure[i][k] значение edge_in_closure[j][k]
125         Вызывает add_edge(g_to_tr_map[*it], g_to_tr_map[*rit], tr)
```

<a id="sym-1664287"></a>

## boost::transpose_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transpose_graph.hpp, строка 23 · function

```
void boost::transpose_graph(const VertexListGraph & G,MutableGraph & G_T)
```

AST · строки 23–27

```
25 Объявляет — reverse_graph< VertexListGraph > R(G);
26 Вызывает copy_graph(R, G_T)
```

<a id="sym-1664288"></a>

## boost::transpose_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/transpose_graph.hpp, строка 31 · function

```
void boost::transpose_graph(const VertexListGraph & G,MutableGraph & G_T,const bgl_named_params<P,T,R> & params)
```

AST · строки 31–36

```
34 Объявляет — reverse_graph< VertexListGraph > Rev(G);
35 Вызывает copy_graph(Rev, G_T, params)
```

<a id="sym-1664289"></a>

## boost::traverse_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tree_traits.hpp, строка 21 · function

```
void boost::traverse_tree(typename tree_traits<Tree>::node_descriptor v,Tree & t,TreeVisitor visitor)
```

AST · строки 21–37

```
24 Вызывает visitor.preorder(v, t)
25 Объявляет — typename tree_traits< Tree >::children_iterator i, end;
26 Записывает в boost::tie(i, end) значение children(v, t)
27 Если (i != end)
29   Вызывает traverse_tree(*i++, t, visitor)
30   Вызывает visitor.inorder(v, t)
31   Цикл с условием — while (i != end)
32     Вызывает traverse_tree(*i++, t, visitor)
34 Иначе
35   Вызывает visitor.inorder(v, t)
36 Вызывает visitor.postorder(v, t)
```

<a id="sym-1664290"></a>

## boost::null_tree_visitor::preorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tree_traits.hpp, строка 41 · function

```
void boost::null_tree_visitor::preorder(Node,Tree &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1664291"></a>

## boost::null_tree_visitor::inorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tree_traits.hpp, строка 42 · function

```
void boost::null_tree_visitor::inorder(Node,Tree &)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1664292"></a>

## boost::null_tree_visitor::postorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/tree_traits.hpp, строка 43 · function

```
void boost::null_tree_visitor::postorder(Node,Tree &)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1664293"></a>

## boost::color_traits::white

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 38 · function

```
two_bit_color_type boost::color_traits::white()
```

AST · строки 38–38

```
38 Возвращает two_bit_white
```

<a id="sym-1664294"></a>

## boost::color_traits::gray

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 39 · function

```
two_bit_color_type boost::color_traits::gray()
```

AST · строки 39–39

```
39 Возвращает two_bit_gray
```

<a id="sym-1664295"></a>

## boost::color_traits::green

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 40 · function

```
two_bit_color_type boost::color_traits::green()
```

AST · строки 40–40

```
40 Возвращает two_bit_green
```

<a id="sym-1664296"></a>

## boost::color_traits::black

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 41 · function

```
two_bit_color_type boost::color_traits::black()
```

AST · строки 41–41

```
41 Возвращает two_bit_black
```

<a id="sym-1664297"></a>

## boost::two_bit_color_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 50 · prototype

```
boost::two_bit_color_map::BOOST_STATIC_CONSTANT(int,bits_per_char=std::numeric_limits<unsigned char>::digits)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1664298"></a>

## boost::two_bit_color_map::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 52 · prototype

```
boost::two_bit_color_map::BOOST_STATIC_CONSTANT(int,elements_per_char=bits_per_char/2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1664299"></a>

## boost::two_bit_color_map::two_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 58 · function

```
boost::two_bit_color_map::two_bit_color_map(std::size_t n,const IndexMap & index=IndexMap ())
```

AST · строки 58–64

```
60 Инициализирует — : n(n) , index(index) , data(new unsigned char[(n + elements_per_char - 1) / elements_per_char]())
63 Пустое тело функции.
```

<a id="sym-1664300"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 68 · function

```
two_bit_color_type boost::get(const two_bit_color_map<IndexMap> & pm,typename property_traits<IndexMap>::key_type key)
```

AST с фрагментами · строки 68–78

```
71 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, elements_per_char = two_bit_color_map< IndexMap >::elements_per_char)
72 Операция — ;
73 Объявляет — typename property_traits< IndexMap >::value_type i = get(pm.index, key);
74 Вызывает BOOST_ASSERT((std::size_t)i < pm.n)
75 Объявляет — std::size_t byte_num = i / elements_per_char;
76 Объявляет — std::size_t bit_position = ((i % elements_per_char) * 2);
77 Возвращает two_bit_color_type((pm.data.get()[byte_num] >> bit_position) & 3)
```

<a id="sym-1664301"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 81 · function

```
void boost::put(const two_bit_color_map<IndexMap> & pm,typename property_traits<IndexMap>::key_type key,two_bit_color_type value)
```

AST с фрагментами · строки 81–95

```
85 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, elements_per_char = two_bit_color_map< IndexMap >::elements_per_char)
86 Операция — ;
87 Объявляет — typename property_traits< IndexMap >::value_type i = get(pm.index, key);
88 Вызывает BOOST_ASSERT((std::size_t)i < pm.n)
89 Вызывает BOOST_ASSERT(value >= 0 && value < 4)
90 Объявляет — std::size_t byte_num = i / elements_per_char;
91 Объявляет — std::size_t bit_position = ((i % elements_per_char) * 2);
92 Записывает в pm.data.get()[byte_num] значение (unsigned char)((pm.data.get()[byte_num] & ~(3 << bit_position)) | (value << bit_position))
```

<a id="sym-1664302"></a>

## boost::make_two_bit_color_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_bit_color_map.hpp, строка 98 · function

```
two_bit_color_map<IndexMap> boost::make_two_bit_color_map(std::size_t n,const IndexMap & index_map)
```

AST · строки 98–102

```
101 Возвращает two_bit_color_map< IndexMap >(n, index_map)
```

<a id="sym-1664303"></a>

## boost::detail::bridges_visitor::bridges_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 37 · function

```
boost::detail::bridges_visitor::bridges_visitor(TreeMap tree,PredMap pred,DistMap dist,LowMap low,Buffer & buffer)
```

AST · строки 37–42

```
39 Инициализирует — : mTree(tree), mPred(pred), mDist(dist), mLow(low), mBuffer(buffer)
41 Записывает в mNum значение -1
```

<a id="sym-1664304"></a>

## boost::detail::bridges_visitor::initialize_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 45 · function

```
void boost::detail::bridges_visitor::initialize_vertex(const Vertex & u,const Graph & g)
```

AST · строки 45–49

```
47 Вызывает put(mPred, u, u)
48 Вызывает put(mDist, u, -1)
```

<a id="sym-1664305"></a>

## boost::detail::bridges_visitor::discover_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 52 · function

```
void boost::detail::bridges_visitor::discover_vertex(const Vertex & u,const Graph & g)
```

AST · строки 52–56

```
54 Вызывает put(mDist, u, ++mNum)
55 Вызывает put(mLow, u, get(mDist, u))
```

<a id="sym-1664306"></a>

## boost::detail::bridges_visitor::tree_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 59 · function

```
void boost::detail::bridges_visitor::tree_edge(const Edge & e,const Graph & g)
```

AST · строки 59–63

```
61 Вызывает put(mPred, target(e, g), source(e, g))
62 Вызывает put(mTree, target(e, g), e)
```

<a id="sym-1664307"></a>

## boost::detail::bridges_visitor::back_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 66 · function

```
void boost::detail::bridges_visitor::back_edge(const Edge & e,const Graph & g)
```

AST · строки 66–70

```
68 Вызывает put(mLow, source(e, g), (std::min)(get(mLow, source(e, g)), get(mDist, target(e, g))))
```

<a id="sym-1664308"></a>

## boost::detail::bridges_visitor::finish_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 73 · function

```
void boost::detail::bridges_visitor::finish_vertex(const Vertex & u,const Graph & g)
```

AST · строки 73–79

```
75 Объявляет — Vertex parent = get(mPred, u);
76 Если (get(mLow, u) > get(mDist, parent))
77   Вызывает mBuffer.push(get(mTree, u))
78 Вызывает put(mLow, parent, (std::min)(get(mLow, parent), get(mLow, u)))
```

<a id="sym-1664309"></a>

## boost::detail::cycle_finder::cycle_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 93 · function

```
boost::detail::cycle_finder::cycle_finder()
```

AST · строки 93–93

```
93 Инициализирует — : mBuffer(0)
93 Пустое тело функции.
```

<a id="sym-1664310"></a>

## boost::detail::cycle_finder::cycle_finder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 94 · function

```
boost::detail::cycle_finder::cycle_finder(Buffer * buffer)
```

AST · строки 94–94

```
94 Инициализирует — : mBuffer(buffer)
94 Пустое тело функции.
```

<a id="sym-1664311"></a>

## boost::detail::cycle_finder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 96 · function

```
void boost::detail::cycle_finder::operator ()(const Edge & e,const Graph & g)
```

AST · строки 96–100

```
98 Если (mBuffer)
99   Вызывает mBuffer->push(e)
```

<a id="sym-1664312"></a>

## boost::detail::deleted_edge_status::deleted_edge_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 106 · function

```
boost::detail::deleted_edge_status::deleted_edge_status()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1664313"></a>

## boost::detail::deleted_edge_status::deleted_edge_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 107 · function

```
boost::detail::deleted_edge_status::deleted_edge_status(DeletedMap map)
```

AST · строки 107–107

```
107 Инициализирует — : mMap(map)
107 Пустое тело функции.
```

<a id="sym-1664314"></a>

## boost::detail::deleted_edge_status::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 108 · function

```
bool boost::detail::deleted_edge_status::operator ()(const Edge & e) const
```

AST · строки 108–111

```
110 Возвращает (!get(mMap, e))
```

<a id="sym-1664315"></a>

## boost::detail::inL_edge_status::inL_edge_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 117 · function

```
boost::detail::inL_edge_status::inL_edge_status()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1664316"></a>

## boost::detail::inL_edge_status::inL_edge_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 118 · function

```
boost::detail::inL_edge_status::inL_edge_status(InLMap map)
```

AST · строки 118–118

```
118 Инициализирует — : mMap(map)
118 Пустое тело функции.
```

<a id="sym-1664317"></a>

## boost::detail::inL_edge_status::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 119 · function

```
bool boost::detail::inL_edge_status::operator ()(const Edge & e) const
```

Возвращает результат get с аргументами mMap, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает get(mMap, e)
```

<a id="sym-1664318"></a>

## boost::detail::rec_two_graphs_common_spanning_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 127 · function

```
void boost::detail::rec_two_graphs_common_spanning_trees(const Graph & iG,bimap<bimaps::set_of<int>,bimaps::set_of<typename graph_traits<Graph>::edge_descriptor>> iG_bimap,Map aiG_inL,Map diG,const Graph & vG,bimap<bimaps::set_of<int>,bimaps::set_of<typename graph_traits<Graph>::edge_descriptor>> vG_bimap,Map avG_inL,Map dvG,Func func,Seq inL)
```

AST · строки 127–547

```
137 Операция — typedef graph_traits< Graph > GraphTraits;
139 Операция — typedef typename GraphTraits::vertex_descriptor vertex_descriptor;
140 Операция — typedef typename GraphTraits::edge_descriptor edge_descriptor;
142 Операция — typedef typename Seq::size_type seq_size_type;
144 Объявляет — int edges = num_vertices(iG) - 1;
158 Цикл — for (seq_size_type i = 0; i < inL.size(); ++i)
159   Если (inL[i])
160     Операция — --edges
162 Если (edges < 0)
163   Завершает вызов без значения
166 Объявляет — bool is_tree = (edges == 0);
167 Если (is_tree)
169   Вызывает func(inL)
171 Иначе
173   Объявляет — std::map< vertex_descriptor, default_color_type > vertex_color;
174   Объявляет — std::map< edge_descriptor, default_color_type > edge_color;
176   Объявляет — std::stack< edge_descriptor > iG_buf, vG_buf;
177   Объявляет — bool found = false;
179   Объявляет — seq_size_type m;
180   Цикл — for (seq_size_type j = 0; j < inL.size() && !found; ++j)
182     Если (!inL[j] && !get(diG, iG_bimap.left.at(j)) && !get(dvG, vG_bimap.left.at(j)))
185       Вызывает put(aiG_inL, iG_bimap.left.at(j), true)
186       Вызывает put(avG_inL, vG_bimap.left.at(j), true)
188       Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(aiG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&iG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
200       Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(avG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&vG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
213       Если (iG_buf.empty() && vG_buf.empty())
215         Записывает в inL[j] значение true
216         Записывает в found значение true
217         Записывает в m значение j
219       Иначе
221         Цикл с условием — while (!iG_buf.empty())
222           Вызывает iG_buf.pop()
223         Цикл с условием — while (!vG_buf.empty())
224           Вызывает vG_buf.pop()
225         Вызывает put(aiG_inL, iG_bimap.left.at(j), false)
226         Вызывает put(avG_inL, vG_bimap.left.at(j), false)
231   Если (found)
234     Объявляет — std::stack< edge_descriptor > iG_buf_copy, vG_buf_copy;
235     Цикл — for (seq_size_type j = 0; j < inL.size(); ++j)
237       Если (!inL[j] && !get(diG, iG_bimap.left.at(j)) && !get(dvG, vG_bimap.left.at(j)))
241         Вызывает put(aiG_inL, iG_bimap.left.at(j), true)
242         Вызывает put(avG_inL, vG_bimap.left.at(j), true)
244         Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( aiG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&iG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
257         Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( avG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&vG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
271         Если (!iG_buf.empty() || !vG_buf.empty())
273           Цикл с условием — while (!iG_buf.empty())
274             Вызывает iG_buf.pop()
275           Цикл с условием — while (!vG_buf.empty())
276             Вызывает vG_buf.pop()
277           Вызывает put(diG, iG_bimap.left.at(j), true)
278           Вызывает put(dvG, vG_bimap.left.at(j), true)
279           Вызывает iG_buf_copy.push(iG_bimap.left.at(j))
280           Вызывает vG_buf_copy.push(vG_bimap.left.at(j))
283         Вызывает put(aiG_inL, iG_bimap.left.at(j), false)
284         Вызывает put(avG_inL, vG_bimap.left.at(j), false)
289     Вызывает detail::rec_two_graphs_common_spanning_trees< Graph, Func, Seq, Map >(iG, iG_bimap, aiG_inL, diG, vG, vG_bimap, aiG_inL, dvG, func, inL)
293     Цикл с условием — while (!iG_buf_copy.empty())
295       Вызывает put(diG, iG_buf_copy.top(), false)
296       Вызывает put(dvG, vG_bimap.left.at(iG_bimap.right.at(iG_buf_copy.top())), false)
299       Вызывает iG_buf_copy.pop()
301     Цикл с условием — while (!vG_buf_copy.empty())
303       Вызывает put(dvG, vG_buf_copy.top(), false)
304       Вызывает put(diG, iG_bimap.left.at(vG_bimap.right.at(vG_buf_copy.top())), false)
307       Вызывает vG_buf_copy.pop()
310     Записывает в inL[m] значение false
311     Вызывает put(aiG_inL, iG_bimap.left.at(m), false)
312     Вызывает put(avG_inL, vG_bimap.left.at(m), false)
314     Вызывает put(diG, iG_bimap.left.at(m), true)
315     Вызывает put(dvG, vG_bimap.left.at(m), true)
317     Объявляет — std::map< vertex_descriptor, edge_descriptor > tree_map;
318     Объявляет — std::map< vertex_descriptor, vertex_descriptor > pred_map;
319     Объявляет — std::map< vertex_descriptor, int > dist_map, low_map;
321     Объявляет — detail::bridges_visitor< associative_property_map< std::map< vertex_descriptor, edge_descriptor > >, associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >, associative_property_map< std::map< vertex_descriptor, int > >, associative_property_map< std::map< vertex_descriptor, int > >, std::stack< edge_descriptor > > iG_vis(associative_property_map< std::map< vertex_descriptor, edge_descriptor > >( tree_map), associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >( pred_map), associative_property_map< std::map< vertex_descriptor, int > >(dist_map), associative_property_map< std::map< vertex_descriptor, int > >(low_map), iG_buf), vG_vis(associative_property_map< std::map< vertex_descriptor, edge_descriptor > >( tree_map), associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >( pred_map), associative_property_map< std::map< vertex_descriptor, int > >(dist_map), associative_property_map< std::map< vertex_descriptor, int > >(low_map), vG_buf);
354     Вызывает undirected_dfs( make_filtered_graph(iG, detail::deleted_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(diG)), iG_vis, associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
365     Вызывает undirected_dfs( make_filtered_graph(vG, detail::deleted_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(dvG)), vG_vis, associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
377     Записывает в found значение false
378     Объявляет — std::stack< edge_descriptor > iG_buf_tmp, vG_buf_tmp;
379     Цикл с условием — while (!iG_buf.empty() && !found)
381       Если (!inL[iG_bimap.right.at(iG_buf.top())])
383         Вызывает put(aiG_inL, iG_buf.top(), true)
384         Вызывает put(avG_inL, vG_bimap.left.at(iG_bimap.right.at(iG_buf.top())), true)
388         Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( aiG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&iG_buf_tmp)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
401         Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( avG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&vG_buf_tmp)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
415         Если (!iG_buf_tmp.empty() || !vG_buf_tmp.empty())
417           Записывает в found значение true
419         Иначе
421           Цикл с условием — while (!iG_buf_tmp.empty())
422             Вызывает iG_buf_tmp.pop()
423           Цикл с условием — while (!vG_buf_tmp.empty())
424             Вызывает vG_buf_tmp.pop()
425           Вызывает iG_buf_copy.push(iG_buf.top())
428         Вызывает put(aiG_inL, iG_buf.top(), false)
429         Вызывает put(avG_inL, vG_bimap.left.at(iG_bimap.right.at(iG_buf.top())), false)
433       Вызывает iG_buf.pop()
435     Цикл с условием — while (!vG_buf.empty() && !found)
437       Если (!inL[vG_bimap.right.at(vG_buf.top())])
439         Вызывает put(avG_inL, vG_buf.top(), true)
440         Вызывает put(aiG_inL, iG_bimap.left.at(vG_bimap.right.at(vG_buf.top())), true)
444         Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( aiG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&iG_buf_tmp)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
457         Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( avG_inL)), make_dfs_visitor(detail::cycle_finder< std::stack< edge_descriptor > >(&vG_buf_tmp)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
471         Если (!iG_buf_tmp.empty() || !vG_buf_tmp.empty())
473           Записывает в found значение true
475         Иначе
477           Цикл с условием — while (!iG_buf_tmp.empty())
478             Вызывает iG_buf_tmp.pop()
479           Цикл с условием — while (!vG_buf_tmp.empty())
480             Вызывает vG_buf_tmp.pop()
481           Вызывает vG_buf_copy.push(vG_buf.top())
484         Вызывает put(avG_inL, vG_buf.top(), false)
485         Вызывает put(aiG_inL, iG_bimap.left.at(vG_bimap.right.at(vG_buf.top())), false)
489       Вызывает vG_buf.pop()
492     Если (!found)
495       Цикл с условием — while (!iG_buf_copy.empty())
497         Записывает в inL[iG_bimap.right.at(iG_buf_copy.top())] значение true
498         Вызывает put(aiG_inL, iG_buf_copy.top(), true)
499         Вызывает put(avG_inL, vG_bimap.left.at( iG_bimap.right.at(iG_buf_copy.top())), true)
503         Вызывает iG_buf.push(iG_buf_copy.top())
504         Вызывает iG_buf_copy.pop()
506       Цикл с условием — while (!vG_buf_copy.empty())
508         Записывает в inL[vG_bimap.right.at(vG_buf_copy.top())] значение true
509         Вызывает put(avG_inL, vG_buf_copy.top(), true)
510         Вызывает put(aiG_inL, iG_bimap.left.at( vG_bimap.right.at(vG_buf_copy.top())), true)
514         Вызывает vG_buf.push(vG_buf_copy.top())
515         Вызывает vG_buf_copy.pop()
519       Вызывает detail::rec_two_graphs_common_spanning_trees< Graph, Func, Seq, Map >(iG, iG_bimap, aiG_inL, diG, vG, vG_bimap, aiG_inL, dvG, func, inL)
523       Цикл с условием — while (!iG_buf.empty())
525         Записывает в inL[iG_bimap.right.at(iG_buf.top())] значение false
526         Вызывает put(aiG_inL, iG_buf.top(), false)
527         Вызывает put(avG_inL, vG_bimap.left.at(iG_bimap.right.at(iG_buf.top())), false)
530         Вызывает iG_buf.pop()
532       Цикл с условием — while (!vG_buf.empty())
534         Записывает в inL[vG_bimap.right.at(vG_buf.top())] значение false
535         Вызывает put(avG_inL, vG_buf.top(), false)
536         Вызывает put(aiG_inL, iG_bimap.left.at(vG_bimap.right.at(vG_buf.top())), false)
539         Вызывает vG_buf.pop()
543     Вызывает put(diG, iG_bimap.left.at(m), false)
544     Вызывает put(dvG, vG_bimap.left.at(m), false)
```

<a id="sym-1664319"></a>

## boost::tree_collector::tree_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 565 · function

```
boost::tree_collector::tree_collector(Coll & seqs)
```

AST · строки 565–565

```
565 Инициализирует — : mSeqs(seqs)
565 Пустое тело функции.
```

<a id="sym-1664320"></a>

## boost::tree_collector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 567 · function

```
void boost::tree_collector::operator ()(Seq seq)
```

Передаёт управление mSeqs.push_back с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 567–567

```
567 Вызывает mSeqs.push_back(seq)
```

<a id="sym-1664321"></a>

## boost::two_graphs_common_spanning_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 580 · function

```
boost::two_graphs_common_spanning_trees(const Graph & iG,Order iG_map,const Graph & vG,Order vG_map,Func func,Seq inL)
```

AST · строки 580–823

```
583 Операция — typedef graph_traits< Graph > GraphTraits;
585 Операция — typedef typename GraphTraits::directed_category directed_category;
586 Операция — typedef typename GraphTraits::vertex_descriptor vertex_descriptor;
587 Операция — typedef typename GraphTraits::edge_descriptor edge_descriptor;
589 Операция — typedef typename GraphTraits::edges_size_type edges_size_type;
590 Операция — typedef typename GraphTraits::edge_iterator edge_iterator;
592 Операция — typedef typename Seq::value_type seq_value_type;
593 Операция — typedef typename Seq::size_type seq_size_type;
595 Операция — typedef typename Order::value_type order_value_type;
596 Операция — typedef typename Order::size_type order_size_type;
598 Вызывает BOOST_STATIC_ASSERT((is_same< order_value_type, edge_descriptor >::value))
599 Вызывает BOOST_CONCEPT_ASSERT((Convertible< order_size_type, edges_size_type >))
601 Вызывает BOOST_CONCEPT_ASSERT((Convertible< seq_size_type, edges_size_type >))
602 Вызывает BOOST_STATIC_ASSERT((is_same< seq_value_type, bool >::value))
604 Вызывает BOOST_STATIC_ASSERT((is_same< directed_category, undirected_tag >::value))
606 Если (num_vertices(iG) != num_vertices(vG))
607   Завершает вызов без значения
609 Если (inL.size() != num_edges(iG) || inL.size() != num_edges(vG))
610   Завершает вызов без значения
612 Если (iG_map.size() != num_edges(iG) || vG_map.size() != num_edges(vG))
613   Завершает вызов без значения
615 Операция — typedef bimaps::bimap< bimaps::set_of< int >, bimaps::set_of< order_value_type > > bimap_type;
618 Операция — typedef typename bimap_type::value_type bimap_value;
620 Объявляет — bimap_type iG_bimap, vG_bimap;
621 Цикл — for (order_size_type i = 0; i < iG_map.size(); ++i)
622   Вызывает iG_bimap.insert(bimap_value(i, iG_map[i]))
623 Цикл — for (order_size_type i = 0; i < vG_map.size(); ++i)
624   Вызывает vG_bimap.insert(bimap_value(i, vG_map[i]))
626 Объявляет — edge_iterator current, last;
627 Записывает в boost::tuples::tie(current, last) значение edges(iG)
628 Цикл — for (; current != last; ++current)
629   Если (iG_bimap.right.find(*current) == iG_bimap.right.end())
630     Завершает вызов без значения
631 Записывает в boost::tuples::tie(current, last) значение edges(vG)
632 Цикл — for (; current != last; ++current)
633   Если (vG_bimap.right.find(*current) == vG_bimap.right.end())
634     Завершает вызов без значения
636 Объявляет — std::stack< edge_descriptor > iG_buf, vG_buf;
638 Объявляет — std::map< vertex_descriptor, edge_descriptor > tree_map;
639 Объявляет — std::map< vertex_descriptor, vertex_descriptor > pred_map;
640 Объявляет — std::map< vertex_descriptor, int > dist_map, low_map;
642 Объявляет — detail::bridges_visitor< associative_property_map< std::map< vertex_descriptor, edge_descriptor > >, associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >, associative_property_map< std::map< vertex_descriptor, int > >, associative_property_map< std::map< vertex_descriptor, int > >, std::stack< edge_descriptor > > iG_vis(associative_property_map< std::map< vertex_descriptor, edge_descriptor > >(tree_map), associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >(pred_map), associative_property_map< std::map< vertex_descriptor, int > >( dist_map), associative_property_map< std::map< vertex_descriptor, int > >(low_map), iG_buf), vG_vis(associative_property_map< std::map< vertex_descriptor, edge_descriptor > >(tree_map), associative_property_map< std::map< vertex_descriptor, vertex_descriptor > >(pred_map), associative_property_map< std::map< vertex_descriptor, int > >( dist_map), associative_property_map< std::map< vertex_descriptor, int > >( low_map), vG_buf);
667 Объявляет — std::map< vertex_descriptor, default_color_type > vertex_color;
668 Объявляет — std::map< edge_descriptor, default_color_type > edge_color;
670 Вызывает undirected_dfs(iG, iG_vis, associative_property_map< std::map< vertex_descriptor, default_color_type > >(vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
675 Вызывает undirected_dfs(vG, vG_vis, associative_property_map< std::map< vertex_descriptor, default_color_type > >(vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
681 Цикл с условием — while (!iG_buf.empty())
683   Записывает в inL[iG_bimap.right.at(iG_buf.top())] значение true
684   Вызывает iG_buf.pop()
686 Цикл с условием — while (!vG_buf.empty())
688   Записывает в inL[vG_bimap.right.at(vG_buf.top())] значение true
689   Вызывает vG_buf.pop()
692 Объявляет — std::map< edge_descriptor, bool > iG_inL, vG_inL;
693 Объявляет — associative_property_map< std::map< edge_descriptor, bool > > aiG_inL( iG_inL), avG_inL(vG_inL);
697 Цикл — for (seq_size_type i = 0; i < inL.size(); ++i)
699   Если (inL[i])
701     Вызывает put(aiG_inL, iG_bimap.left.at(i), true)
702     Вызывает put(avG_inL, vG_bimap.left.at(i), true)
704   Иначе
706     Вызывает put(aiG_inL, iG_bimap.left.at(i), false)
707     Вызывает put(avG_inL, vG_bimap.left.at(i), false)
711 Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( aiG_inL)), make_dfs_visitor( detail::cycle_finder< std::stack< edge_descriptor > >(&iG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >(vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
722 Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >( avG_inL)), make_dfs_visitor( detail::cycle_finder< std::stack< edge_descriptor > >(&vG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >(vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >(edge_color))
734 Если (iG_buf.empty() && vG_buf.empty())
737   Объявляет — std::map< edge_descriptor, bool > iG_deleted, vG_deleted;
738   Объявляет — associative_property_map< std::map< edge_descriptor, bool > > diG( iG_deleted);
740   Объявляет — associative_property_map< std::map< edge_descriptor, bool > > dvG( vG_deleted);
743   Записывает в boost::tuples::tie(current, last) значение edges(iG)
744   Цикл — for (; current != last; ++current)
745     Вызывает put(diG, *current, false)
746   Записывает в boost::tuples::tie(current, last) значение edges(vG)
747   Цикл — for (; current != last; ++current)
748     Вызывает put(dvG, *current, false)
750   Цикл — for (seq_size_type j = 0; j < inL.size(); ++j)
752     Если (!inL[j])
754       Вызывает put(aiG_inL, iG_bimap.left.at(j), true)
755       Вызывает put(avG_inL, vG_bimap.left.at(j), true)
757       Вызывает undirected_dfs( make_filtered_graph(iG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(aiG_inL)), make_dfs_visitor( detail::cycle_finder< std::stack< edge_descriptor > >( &iG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
770       Вызывает undirected_dfs( make_filtered_graph(vG, detail::inL_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(avG_inL)), make_dfs_visitor( detail::cycle_finder< std::stack< edge_descriptor > >( &vG_buf)), associative_property_map< std::map< vertex_descriptor, default_color_type > >( vertex_color), associative_property_map< std::map< edge_descriptor, default_color_type > >( edge_color))
784       Если (!iG_buf.empty() || !vG_buf.empty())
786         Цикл с условием — while (!iG_buf.empty())
787           Вызывает iG_buf.pop()
788         Цикл с условием — while (!vG_buf.empty())
789           Вызывает vG_buf.pop()
790         Вызывает put(diG, iG_bimap.left.at(j), true)
791         Вызывает put(dvG, vG_bimap.left.at(j), true)
794       Вызывает put(aiG_inL, iG_bimap.left.at(j), false)
795       Вызывает put(avG_inL, vG_bimap.left.at(j), false)
799   Объявляет — int cc = 0;
801   Объявляет — std::map< vertex_descriptor, int > com_map;
802   Обновляет cc операцией += с connected_components( make_filtered_graph(iG, detail::deleted_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(diG)), associative_property_map< std::map< vertex_descriptor, int > >( com_map))
808   Обновляет cc операцией += с connected_components( make_filtered_graph(vG, detail::deleted_edge_status< associative_property_map< std::map< edge_descriptor, bool > > >(dvG)), associative_property_map< std::map< vertex_descriptor, int > >( com_map))
815   Если (cc != 2)
816     Завершает вызов без значения
819   Вызывает detail::rec_two_graphs_common_spanning_trees< Graph, Func, Seq, associative_property_map< std::map< edge_descriptor, bool > > >( iG, iG_bimap, aiG_inL, diG, vG, vG_bimap, aiG_inL, dvG, func, inL)
```

<a id="sym-1664322"></a>

## boost::two_graphs_common_spanning_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/two_graphs_common_spanning_trees.hpp, строка 828 · function

```
boost::two_graphs_common_spanning_trees(const Graph & iG,const Graph & vG,Func func,Seq inL)
```

AST · строки 828–848

```
831 Операция — typedef graph_traits< Graph > GraphTraits;
833 Операция — typedef typename GraphTraits::edge_descriptor edge_descriptor;
834 Операция — typedef typename GraphTraits::edge_iterator edge_iterator;
836 Объявляет — std::vector< edge_descriptor > iGO, vGO;
837 Объявляет — edge_iterator curr, last;
839 Записывает в boost::tuples::tie(curr, last) значение edges(iG)
840 Цикл — for (; curr != last; ++curr)
841   Вызывает iGO.push_back(*curr)
843 Записывает в boost::tuples::tie(curr, last) значение edges(vG)
844 Цикл — for (; curr != last; ++curr)
845   Вызывает vGO.push_back(*curr)
847 Вызывает two_graphs_common_spanning_trees(iG, iGO, vG, vGO, func, inL)
```

<a id="sym-1664323"></a>

## boost::detail::undir_dfv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 31 · function

```
void boost::detail::undir_dfv_impl(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor & vis,VertexColorMap vertex_color,EdgeColorMap edge_color)
```

AST · строки 31–107

```
35 Вызывает BOOST_CONCEPT_ASSERT((IncidenceGraphConcept< IncidenceGraph >))
36 Вызывает BOOST_CONCEPT_ASSERT((DFSVisitorConcept< DFSVisitor, IncidenceGraph >))
37 Операция — typedef typename graph_traits< IncidenceGraph >::vertex_descriptor Vertex;
39 Операция — typedef typename graph_traits< IncidenceGraph >::edge_descriptor Edge;
40 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< VertexColorMap, Vertex >))
42 Вызывает BOOST_CONCEPT_ASSERT( (ReadWritePropertyMapConcept< EdgeColorMap, Edge >))
44 Операция — typedef typename property_traits< VertexColorMap >::value_type ColorValue;
46 Операция — typedef typename property_traits< EdgeColorMap >::value_type EColorValue;
48 Вызывает BOOST_CONCEPT_ASSERT((ColorValueConcept< ColorValue >))
49 Вызывает BOOST_CONCEPT_ASSERT((ColorValueConcept< EColorValue >))
50 Операция — typedef color_traits< ColorValue > Color;
51 Операция — typedef color_traits< EColorValue > EColor;
52 Операция — typedef typename graph_traits< IncidenceGraph >::out_edge_iterator Iter;
53 Операция — typedef std::pair< Vertex, std::pair< boost::optional< Edge >, std::pair< Iter, Iter > > > VertexInfo;
57 Объявляет — std::vector< VertexInfo > stack;
59 Вызывает put(vertex_color, u, Color::gray())
60 Вызывает vis.discover_vertex(u, g)
61 Вызывает stack.push_back(std::make_pair( u, std::make_pair(boost::optional< Edge >(), out_edges(u, g))))
63 Цикл с условием — while (!stack.empty())
65   Объявляет — VertexInfo& back = stack.back();
66   Записывает в u значение back.first
67   Объявляет — boost::optional< Edge > src_e = back.second.first;
68   Объявляет — Iter ei = back.second.second.first, ei_end = back.second.second.second;
70   Вызывает stack.pop_back()
71   Цикл с условием — while (ei != ei_end)
73     Объявляет — Vertex v = target(*ei, g);
74     Вызывает vis.examine_edge(*ei, g)
75     Объявляет — ColorValue v_color = get(vertex_color, v);
76     Объявляет — EColorValue uv_color = get(edge_color, *ei);
77     Вызывает put(edge_color, *ei, EColor::black())
78     Если (v_color == Color::white())
80       Вызывает vis.tree_edge(*ei, g)
81       Вызывает stack.push_back(std::make_pair(u, std::make_pair(src_e, std::make_pair(std::next(ei), ei_end))))
83       Записывает в u значение v
84       Записывает в src_e значение *ei
85       Вызывает put(vertex_color, u, Color::gray())
86       Вызывает vis.discover_vertex(u, g)
87       Записывает в boost::tie(ei, ei_end) значение out_edges(u, g)
89     Иначе
89       Если (v_color == Color::gray())
91         Если (uv_color == EColor::white())
92           Вызывает vis.back_edge(*ei, g)
93         Вызывает call_finish_edge(vis, *ei, g)
94         Операция — ++ei
96       Иначе
98         Вызывает call_finish_edge(vis, *ei, g)
99         Операция — ++ei
102   Вызывает put(vertex_color, u, Color::black())
103   Вызывает vis.finish_vertex(u, g)
104   Если (src_e)
105     Вызывает call_finish_edge(vis, src_e.get(), g)
```

<a id="sym-1664324"></a>

## boost::undirected_dfs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 165 · function

```
void boost::undirected_dfs(const Graph & g,DFSVisitor vis,VertexColorMap vertex_color,EdgeColorMap edge_color,Vertex start_vertex)
```

AST · строки 165–199

```
168 Вызывает BOOST_CONCEPT_ASSERT((DFSVisitorConcept< DFSVisitor, Graph >))
169 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph >))
171 Операция — typedef typename property_traits< VertexColorMap >::value_type ColorValue;
172 Операция — typedef color_traits< ColorValue > Color;
174 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
175 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
177   Вызывает put(vertex_color, *ui, Color::white())
178   Вызывает vis.initialize_vertex(*ui, g)
180 Объявляет — typename graph_traits< Graph >::edge_iterator ei, ei_end;
181 Цикл — for (boost::tie(ei, ei_end) = edges(g); ei != ei_end; ++ei)
182   Вызывает put(edge_color, *ei, Color::white())
184 Если (start_vertex != *vertices(g).first)
186   Вызывает vis.start_vertex(start_vertex, g)
187   Вызывает detail::undir_dfv_impl(g, start_vertex, vis, vertex_color, edge_color)
190 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
192   Объявляет — ColorValue u_color = get(vertex_color, *ui);
193   Если (u_color == Color::white())
195     Вызывает vis.start_vertex(*ui, g)
196     Вызывает detail::undir_dfv_impl(g, *ui, vis, vertex_color, edge_color)
```

<a id="sym-1664325"></a>

## boost::undirected_dfs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 203 · function

```
void boost::undirected_dfs(const Graph & g,DFSVisitor vis,VertexColorMap vertex_color,EdgeColorMap edge_color)
```

AST · строки 203–207

```
206 Вызывает undirected_dfs(g, vis, vertex_color, edge_color, *vertices(g).first)
```

<a id="sym-1664326"></a>

## boost::detail::udfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 216 · function

```
void boost::detail::udfs_dispatch::apply(const Graph & g,DFSVisitor vis,Vertex start_vertex,const bgl_named_params<P,T,R> &,EdgeColorMap edge_color,VertexColorMap vertex_color)
```

Передаёт управление undirected_dfs с аргументами g, vis, vertex_color, edge_color, start_vertex. Сам вызов записан как отдельная инструкция.

AST · строки 216–221

```
220 Вызывает undirected_dfs(g, vis, vertex_color, edge_color, start_vertex)
```

<a id="sym-1664327"></a>

## boost::detail::udfs_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 228 · function

```
void boost::detail::udfs_dispatch::apply(const Graph & g,DFSVisitor vis,Vertex start_vertex,const bgl_named_params<P,T,R> & params,EdgeColorMap edge_color,param_not_found)
```

AST · строки 228–240

```
232 Объявляет — std::vector< default_color_type > color_vec(num_vertices(g));
233 Объявляет — default_color_type c = white_color;
234 Вызывает undirected_dfs(g, vis, make_iterator_property_map(color_vec.begin(), choose_const_pmap( get_param(params, vertex_index), g, vertex_index), c), edge_color, start_vertex)
```

<a id="sym-1664328"></a>

## boost::undirected_dfs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 247 · function

```
void boost::undirected_dfs(const Graph & g,const bgl_named_params<P,T,R> & params)
```

AST · строки 247–256

```
249 Операция — typedef typename get_param_type< vertex_color_t, bgl_named_params< P, T, R > >::type C;
251 Вызывает detail::udfs_dispatch< C >::apply(g, choose_param( get_param(params, graph_visitor), make_dfs_visitor(null_visitor())), choose_param(get_param(params, root_vertex_t()), *vertices(g).first), params, get_param(params, edge_color), get_param(params, vertex_color))
```

<a id="sym-1664329"></a>

## boost::undirected_depth_first_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_dfs.hpp, строка 260 · function

```
void boost::undirected_depth_first_visit(const IncidenceGraph & g,typename graph_traits<IncidenceGraph>::vertex_descriptor u,DFSVisitor vis,VertexColorMap vertex_color,EdgeColorMap edge_color)
```

Передаёт управление detail::undir_dfv_impl с аргументами g, u, vis, vertex_color, edge_color. Сам вызов записан как отдельная инструкция.

AST · строки 260–265

```
264 Вызывает detail::undir_dfv_impl(g, u, vis, vertex_color, edge_color)
```

<a id="sym-1664330"></a>

## boost::undirected_graph::undirected_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 93 · function

```
boost::undirected_graph::undirected_graph(GraphProp const & p=GraphProp ())
```

AST · строки 93–100

```
94 Инициализирует — : m_graph(p) , m_num_vertices(0) , m_num_edges(0) , m_max_vertex_index(0) , m_max_edge_index(0)
99 Пустое тело функции.
```

<a id="sym-1664331"></a>

## boost::undirected_graph::undirected_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 102 · function

```
boost::undirected_graph::undirected_graph(undirected_graph const & x)
```

AST · строки 102–109

```
103 Инициализирует — : m_graph(x.m_graph) , m_num_vertices(x.m_num_vertices) , m_num_edges(x.m_num_edges) , m_max_vertex_index(x.m_max_vertex_index) , m_max_edge_index(x.m_max_edge_index)
108 Пустое тело функции.
```

<a id="sym-1664332"></a>

## boost::undirected_graph::undirected_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 111 · function

```
boost::undirected_graph::undirected_graph(vertices_size_type n,GraphProp const & p=GraphProp ())
```

AST · строки 111–120

```
113 Инициализирует — : m_graph(n, p) , m_num_vertices(n) , m_num_edges(0) , m_max_vertex_index(n) , m_max_edge_index(0)
119 Вызывает renumber_vertex_indices()
```

<a id="sym-1664333"></a>

## boost::undirected_graph::undirected_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 123 · function

```
boost::undirected_graph::undirected_graph(EdgeIterator f,EdgeIterator l,vertices_size_type n,edges_size_type m=0,GraphProp const & p=GraphProp ())
```

AST · строки 123–138

```
126 Инициализирует — : m_graph(f, l, n, m, p) , m_num_vertices(n) , m_num_edges(0) , m_max_vertex_index(n) , m_max_edge_index(0)
133 Вызывает renumber_indices()
137 Записывает в m_num_edges значение m_max_edge_index = boost::num_edges(m_graph)
```

<a id="sym-1664334"></a>

## boost::undirected_graph::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 140 · function

```
undirected_graph & boost::undirected_graph::operator =(undirected_graph const & g)
```

Границы Ctags · строки 140–150

```
142 Если (&g != this)
144   Записывает в m_graph значение g.m_graph
145   Записывает в m_num_vertices значение g.m_num_vertices
146   Записывает в m_num_edges значение g.m_num_edges
147   Записывает в m_max_vertex_index значение g.m_max_vertex_index
149 Возвращает *this
```

<a id="sym-1664335"></a>

## boost::undirected_graph::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 153 · function

```
graph_type & boost::undirected_graph::impl()
```

Границы Ctags · строки 153–153

```
153 Возвращает m_graph
```

<a id="sym-1664336"></a>

## boost::undirected_graph::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 155 · function

```
graph_type const & boost::undirected_graph::impl() const
```

Границы Ctags · строки 155–155

```
155 Возвращает m_graph
```

<a id="sym-1664337"></a>

## boost::undirected_graph::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 158 · function

```
vertices_size_type boost::undirected_graph::num_vertices() const
```

AST · строки 158–158

```
158 Возвращает m_num_vertices
```

<a id="sym-1664338"></a>

## boost::undirected_graph::make_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 162 · function

```
vertex_descriptor boost::undirected_graph::make_index(vertex_descriptor v)
```

AST · строки 162–168

```
164 Вызывает boost::put(vertex_index, m_graph, v, m_max_vertex_index)
165 Операция — m_num_vertices++
166 Операция — m_max_vertex_index++
167 Возвращает v
```

<a id="sym-1664339"></a>

## boost::undirected_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 171 · function

```
vertex_descriptor boost::undirected_graph::add_vertex()
```

AST · строки 171–174

```
173 Возвращает make_index(boost::add_vertex(m_graph))
```

<a id="sym-1664340"></a>

## boost::undirected_graph::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 176 · function

```
vertex_descriptor boost::undirected_graph::add_vertex(vertex_property_type const & p)
```

AST · строки 176–180

```
178 Возвращает make_index( boost::add_vertex(internal_vertex_property(0u, p), m_graph))
```

<a id="sym-1664341"></a>

## boost::undirected_graph::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 182 · function

```
void boost::undirected_graph::clear_vertex(vertex_descriptor v)
```

AST · строки 182–188

```
184 Объявляет — std::pair< out_edge_iterator, out_edge_iterator > p = boost::out_edges(v, m_graph);
186 Обновляет m_num_edges операцией -= с std::distance(p.first, p.second)
187 Вызывает boost::clear_vertex(v, m_graph)
```

<a id="sym-1664342"></a>

## boost::undirected_graph::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 190 · function

```
void boost::undirected_graph::remove_vertex(vertex_descriptor v)
```

AST · строки 190–194

```
192 Вызывает boost::remove_vertex(v, m_graph)
193 Операция — --m_num_vertices
```

<a id="sym-1664343"></a>

## boost::undirected_graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 196 · function

```
edges_size_type boost::undirected_graph::num_edges() const
```

AST · строки 196–196

```
196 Возвращает m_num_edges
```

<a id="sym-1664344"></a>

## boost::undirected_graph::make_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 200 · function

```
std::pair<edge_descriptor,bool> const & boost::undirected_graph::make_index(std::pair<edge_descriptor,bool> const & x)
```

Границы Ctags · строки 200–210

```
203 Если (x.second)
205   Вызывает boost::put(edge_index, m_graph, x.first, m_max_edge_index)
206   Операция — ++m_num_edges
207   Операция — ++m_max_edge_index
209 Возвращает x
```

<a id="sym-1664345"></a>

## boost::undirected_graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 213 · function

```
std::pair<edge_descriptor,bool> boost::undirected_graph::add_edge(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 213–217

```
216 Возвращает make_index(boost::add_edge(u, v, m_graph))
```

<a id="sym-1664346"></a>

## boost::undirected_graph::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 219 · function

```
std::pair<edge_descriptor,bool> boost::undirected_graph::add_edge(vertex_descriptor u,vertex_descriptor v,edge_property_type const & p)
```

AST · строки 219–224

```
222 Возвращает make_index( boost::add_edge(u, v, internal_edge_property(0u, p), m_graph))
```

<a id="sym-1664347"></a>

## boost::undirected_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 226 · function

```
void boost::undirected_graph::remove_edge(vertex_descriptor u,vertex_descriptor v)
```

AST · строки 226–246

```
229 Объявляет — std::vector< edge_descriptor > edges;
230 Объявляет — out_edge_iterator i, i_end;
231 Цикл — for (boost::tie(i, i_end) = boost::out_edges(u, m_graph); i != i_end; ++i)
234   Если (boost::target(*i, m_graph) == v)
236     Вызывает edges.push_back(*i)
240 Объявляет — typename std::vector< edge_descriptor >::iterator j = edges.begin(), j_end = edges.end();
242 Цикл — for (; j != j_end; ++j)
244   Вызывает remove_edge(*j)
```

<a id="sym-1664348"></a>

## boost::undirected_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 248 · function

```
void boost::undirected_graph::remove_edge(edge_iterator i)
```

Передаёт управление remove_edge с аргументами *i. Сам вызов записан как отдельная инструкция.

AST · строки 248–248

```
248 Вызывает remove_edge(*i)
```

<a id="sym-1664349"></a>

## boost::undirected_graph::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 250 · function

```
void boost::undirected_graph::remove_edge(edge_descriptor e)
```

AST · строки 250–254

```
252 Вызывает boost::remove_edge(e, m_graph)
253 Операция — --m_num_edges
```

<a id="sym-1664350"></a>

## boost::undirected_graph::max_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 256 · function

```
vertex_index_type boost::undirected_graph::max_vertex_index() const
```

AST · строки 256–256

```
256 Возвращает m_max_vertex_index
```

<a id="sym-1664351"></a>

## boost::undirected_graph::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 258 · function

```
void boost::undirected_graph::renumber_vertex_indices()
```

AST · строки 258–263

```
260 Объявляет — vertex_iterator i, i_end;
261 Записывает в boost::tie(i, i_end) значение vertices(m_graph)
262 Записывает в m_max_vertex_index значение renumber_vertex_indices(i, i_end, 0)
```

<a id="sym-1664352"></a>

## boost::undirected_graph::remove_vertex_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 265 · function

```
void boost::undirected_graph::remove_vertex_and_renumber_indices(vertex_iterator i)
```

AST · строки 265–273

```
267 Объявляет — vertex_iterator j = next(i), end = vertices(m_graph).second;
268 Объявляет — vertex_index_type n = get(vertex_index, m_graph, *i);
271 Вызывает remove_vertex(*i)
272 Записывает в m_max_vertex_index значение renumber_vertex_indices(j, end, n)
```

<a id="sym-1664353"></a>

## boost::undirected_graph::max_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 275 · function

```
edge_index_type boost::undirected_graph::max_edge_index() const
```

AST · строки 275–275

```
275 Возвращает m_max_edge_index
```

<a id="sym-1664354"></a>

## boost::undirected_graph::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 277 · function

```
void boost::undirected_graph::renumber_edge_indices()
```

AST · строки 277–282

```
279 Объявляет — edge_iterator i, end;
280 Записывает в boost::tie(i, end) значение edges(m_graph)
281 Записывает в m_max_edge_index значение renumber_edge_indices(i, end, 0)
```

<a id="sym-1664355"></a>

## boost::undirected_graph::remove_edge_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 284 · function

```
void boost::undirected_graph::remove_edge_and_renumber_indices(edge_iterator i)
```

AST · строки 284–292

```
286 Объявляет — edge_iterator j = next(i), end = edges(m_graph.second);
287 Объявляет — edge_index_type n = get(edge_index, m_graph, *i);
290 Вызывает remove_edge(*i)
291 Записывает в m_max_edge_index значение renumber_edge_indices(j, end, n)
```

<a id="sym-1664356"></a>

## boost::undirected_graph::renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 294 · function

```
void boost::undirected_graph::renumber_indices()
```

AST · строки 294–298

```
296 Вызывает renumber_vertex_indices()
297 Вызывает renumber_edge_indices()
```

<a id="sym-1664357"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 302 · function

```
vertex_bundled & boost::undirected_graph::operator [](vertex_descriptor v)
```

Возвращает результат индексирования m_graph значением v. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 302–302

```
302 Возвращает m_graph[v]
```

<a id="sym-1664358"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 304 · function

```
vertex_bundled const & boost::undirected_graph::operator [](vertex_descriptor v) const
```

Возвращает результат индексирования m_graph значением v. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 304–307

```
306 Возвращает m_graph[v]
```

<a id="sym-1664359"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 309 · function

```
edge_bundled & boost::undirected_graph::operator [](edge_descriptor e)
```

Возвращает результат индексирования m_graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 309–309

```
309 Возвращает m_graph[e]
```

<a id="sym-1664360"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 311 · function

```
edge_bundled const & boost::undirected_graph::operator [](edge_descriptor e) const
```

Возвращает результат индексирования m_graph значением e. Проверка допустимости индекса внутри оператора [] зависит от типа m_graph.

Границы Ctags · строки 311–314

```
313 Возвращает m_graph[e]
```

<a id="sym-1664361"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 316 · function

```
graph_bundled & boost::undirected_graph::operator [](graph_bundle_t)
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–316

```
316 Возвращает get_property(*this)
```

<a id="sym-1664362"></a>

## boost::undirected_graph::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 318 · function

```
graph_bundled const & boost::undirected_graph::operator [](graph_bundle_t) const
```

Возвращает результат get_property с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–321

```
320 Возвращает get_property(*this)
```

<a id="sym-1664363"></a>

## boost::undirected_graph::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 325 · function

```
vertex_descriptor boost::undirected_graph::null_vertex()
```

Возвращает результат graph_type::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает graph_type::null_vertex()
```

<a id="sym-1664364"></a>

## boost::undirected_graph::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 327 · function

```
void boost::undirected_graph::clear()
```

AST · строки 327–332

```
329 Вызывает m_graph.clear()
330 Записывает в m_num_vertices значение m_max_vertex_index = 0
331 Записывает в m_num_edges значение m_max_edge_index = 0
```

<a id="sym-1664365"></a>

## boost::undirected_graph::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 334 · function

```
void boost::undirected_graph::swap(undirected_graph & g)
```

AST · строки 334–341

```
336 Вызывает m_graph.swap(g.m_graph)
337 Вызывает std::swap(m_num_vertices, g.m_num_vertices)
338 Вызывает std::swap(m_max_vertex_index, g.m_max_vertex_index)
339 Вызывает std::swap(m_num_edges, g.m_num_edges)
340 Вызывает std::swap(m_max_edge_index, g.m_max_edge_index)
```

<a id="sym-1664366"></a>

## boost::undirected_graph::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 344 · function

```
vertices_size_type boost::undirected_graph::renumber_vertex_indices(vertex_iterator i,vertex_iterator end,vertices_size_type n)
```

AST · строки 344–355

```
347 Операция — typedef typename property_map< graph_type, vertex_index_t >::type IndexMap;
349 Объявляет — IndexMap indices = get(vertex_index, m_graph);
350 Цикл — for (; i != end; ++i)
352   Записывает в indices[*i] значение n++
354 Возвращает n
```

<a id="sym-1664367"></a>

## boost::undirected_graph::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 357 · function

```
edges_size_type boost::undirected_graph::renumber_edge_indices(edge_iterator i,edge_iterator end,edges_size_type n)
```

AST · строки 357–368

```
360 Операция — typedef typename property_map< graph_type, edge_index_t >::type IndexMap;
362 Объявляет — IndexMap indices = get(edge_index, m_graph);
363 Цикл — for (; i != end; ++i)
365   Записывает в indices[*i] значение n++
367 Возвращает n
```

<a id="sym-1664368"></a>

## boost::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 382 · function

```
UNDIRECTED_GRAPH::vertex_descriptor boost::source(typename UNDIRECTED_GRAPH::edge_descriptor e,UNDIRECTED_GRAPH const & g)
```

AST · строки 382–386

```
385 Возвращает source(e, g.impl())
```

<a id="sym-1664369"></a>

## boost::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 389 · function

```
UNDIRECTED_GRAPH::vertex_descriptor boost::target(typename UNDIRECTED_GRAPH::edge_descriptor e,UNDIRECTED_GRAPH const & g)
```

AST · строки 389–393

```
392 Возвращает target(e, g.impl())
```

<a id="sym-1664370"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 396 · function

```
UNDIRECTED_GRAPH::degree_size_type boost::out_degree(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 396–400

```
399 Возвращает out_degree(v, g.impl())
```

<a id="sym-1664371"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 405 · function

```
std::pair<typename UNDIRECTED_GRAPH::out_edge_iterator,typename UNDIRECTED_GRAPH::out_edge_iterator> boost::out_edges(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 405–409

```
408 Возвращает out_edges(v, g.impl())
```

<a id="sym-1664372"></a>

## boost::in_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 413 · function

```
UNDIRECTED_GRAPH::degree_size_type boost::in_degree(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 413–417

```
416 Возвращает in_degree(v, g.impl())
```

<a id="sym-1664373"></a>

## boost::in_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 422 · function

```
std::pair<typename UNDIRECTED_GRAPH::in_edge_iterator,typename UNDIRECTED_GRAPH::in_edge_iterator> boost::in_edges(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 422–426

```
425 Возвращает in_edges(v, g.impl())
```

<a id="sym-1664374"></a>

## boost::incident_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 431 · function

```
std::pair<typename UNDIRECTED_GRAPH::out_edge_iterator,typename UNDIRECTED_GRAPH::out_edge_iterator> boost::incident_edges(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 431–435

```
434 Возвращает out_edges(v, g.impl())
```

<a id="sym-1664375"></a>

## boost::degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 438 · function

```
UNDIRECTED_GRAPH::degree_size_type boost::degree(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 438–442

```
441 Возвращает degree(v, g.impl())
```

<a id="sym-1664376"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 448 · function

```
std::pair<typename UNDIRECTED_GRAPH::adjacency_iterator,typename UNDIRECTED_GRAPH::adjacency_iterator> boost::adjacent_vertices(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 448–452

```
451 Возвращает adjacent_vertices(v, g.impl())
```

<a id="sym-1664377"></a>

## boost::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 455 · function

```
UNDIRECTED_GRAPH::vertex_descriptor boost::vertex(typename UNDIRECTED_GRAPH::vertices_size_type n,UNDIRECTED_GRAPH const & g)
```

AST · строки 455–459

```
458 Возвращает vertex(n, g.impl())
```

<a id="sym-1664378"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 462 · function

```
std::pair<typename UNDIRECTED_GRAPH::edge_descriptor,bool> boost::edge(typename UNDIRECTED_GRAPH::vertex_descriptor u,typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

AST · строки 462–467

```
466 Возвращает edge(u, v, g.impl())
```

<a id="sym-1664379"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 471 · function

```
UNDIRECTED_GRAPH::vertices_size_type boost::num_vertices(UNDIRECTED_GRAPH const & g)
```

Возвращает результат g.num_vertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–475

```
474 Возвращает g.num_vertices()
```

<a id="sym-1664380"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 480 · function

```
std::pair<typename UNDIRECTED_GRAPH::vertex_iterator,typename UNDIRECTED_GRAPH::vertex_iterator> boost::vertices(UNDIRECTED_GRAPH const & g)
```

AST · строки 480–483

```
482 Возвращает vertices(g.impl())
```

<a id="sym-1664381"></a>

## boost::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 487 · function

```
UNDIRECTED_GRAPH::edges_size_type boost::num_edges(UNDIRECTED_GRAPH const & g)
```

Возвращает результат g.num_edges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–491

```
490 Возвращает g.num_edges()
```

<a id="sym-1664382"></a>

## boost::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 496 · function

```
std::pair<typename UNDIRECTED_GRAPH::edge_iterator,typename UNDIRECTED_GRAPH::edge_iterator> boost::edges(UNDIRECTED_GRAPH const & g)
```

AST · строки 496–499

```
498 Возвращает edges(g.impl())
```

<a id="sym-1664383"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 503 · function

```
UNDIRECTED_GRAPH::vertex_descriptor boost::add_vertex(UNDIRECTED_GRAPH & g)
```

Возвращает результат g.add_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–507

```
506 Возвращает g.add_vertex()
```

<a id="sym-1664384"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 510 · function

```
UNDIRECTED_GRAPH::vertex_descriptor boost::add_vertex(typename UNDIRECTED_GRAPH::vertex_property_type const & p,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.add_vertex с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–515

```
514 Возвращает g.add_vertex(p)
```

<a id="sym-1664385"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 518 · function

```
void boost::clear_vertex(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.clear_vertex с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–522

```
521 Возвращает g.clear_vertex(v)
```

<a id="sym-1664386"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 525 · function

```
void boost::remove_vertex(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.remove_vertex с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–529

```
528 Возвращает g.remove_vertex(v)
```

<a id="sym-1664387"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 532 · function

```
std::pair<typename UNDIRECTED_GRAPH::edge_descriptor,bool> boost::add_edge(typename UNDIRECTED_GRAPH::vertex_descriptor u,typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.add_edge с аргументами u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–537

```
536 Возвращает g.add_edge(u, v)
```

<a id="sym-1664388"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 540 · function

```
std::pair<typename UNDIRECTED_GRAPH::edge_descriptor,bool> boost::add_edge(typename UNDIRECTED_GRAPH::vertex_descriptor u,typename UNDIRECTED_GRAPH::vertex_descriptor v,typename UNDIRECTED_GRAPH::edge_property_type const & p,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.add_edge с аргументами u, v, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–546

```
545 Возвращает g.add_edge(u, v, p)
```

<a id="sym-1664389"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 549 · function

```
void boost::remove_edge(typename UNDIRECTED_GRAPH::vertex_descriptor u,typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–553

```
552 Возвращает g.remove_edge(u, v)
```

<a id="sym-1664390"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 556 · function

```
void boost::remove_edge(typename UNDIRECTED_GRAPH::edge_descriptor e,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–560

```
559 Возвращает g.remove_edge(e)
```

<a id="sym-1664391"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 563 · function

```
void boost::remove_edge(typename UNDIRECTED_GRAPH::edge_iterator i,UNDIRECTED_GRAPH & g)
```

Возвращает результат g.remove_edge с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–567

```
566 Возвращает g.remove_edge(i)
```

<a id="sym-1664392"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 570 · function

```
void boost::remove_edge_if(Predicate pred,UNDIRECTED_GRAPH & g)
```

AST · строки 570–573

```
572 Возвращает remove_edge_if(pred, g.impl())
```

<a id="sym-1664393"></a>

## boost::remove_incident_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 576 · function

```
void boost::remove_incident_edge_if(typename UNDIRECTED_GRAPH::vertex_descriptor v,Predicate pred,UNDIRECTED_GRAPH & g)
```

AST · строки 576–581

```
580 Возвращает remove_out_edge_if(v, pred, g.impl())
```

<a id="sym-1664394"></a>

## boost::remove_out_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 584 · function

```
void boost::remove_out_edge_if(typename UNDIRECTED_GRAPH::vertex_descriptor v,Predicate pred,UNDIRECTED_GRAPH & g)
```

AST · строки 584–588

```
587 Возвращает remove_out_edge_if(v, pred, g.impl())
```

<a id="sym-1664395"></a>

## boost::remove_in_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 591 · function

```
void boost::remove_in_edge_if(typename UNDIRECTED_GRAPH::vertex_descriptor v,Predicate pred,UNDIRECTED_GRAPH & g)
```

AST · строки 591–595

```
594 Возвращает remove_in_edge_if(v, pred, g.impl())
```

<a id="sym-1664396"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 631 · function

```
property_map<UNDIRECTED_GRAPH,Property>::type boost::get(Property p,UNDIRECTED_GRAPH & g)
```

AST · строки 631–635

```
634 Возвращает get(p, g.impl())
```

<a id="sym-1664397"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 638 · function

```
property_map<UNDIRECTED_GRAPH,Property>::const_type boost::get(Property p,UNDIRECTED_GRAPH const & g)
```

AST · строки 638–642

```
641 Возвращает get(p, g.impl())
```

<a id="sym-1664398"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 645 · function

```
property_map<UNDIRECTED_GRAPH,vertex_all_t>::type boost::get(vertex_all_t,UNDIRECTED_GRAPH & g)
```

AST с фрагментами · строки 645–650

```
648 Возвращает typename property_map< UNDIRECTED_GRAPH, vertex_all_t >::type( detail::remove_first_property(), get(vertex_all, g.impl()))
```

<a id="sym-1664399"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 653 · function

```
property_map<UNDIRECTED_GRAPH,vertex_all_t>::const_type boost::get(vertex_all_t,UNDIRECTED_GRAPH const & g)
```

AST с фрагментами · строки 653–658

```
656 Возвращает typename property_map< UNDIRECTED_GRAPH, vertex_all_t >::const_type( detail::remove_first_property(), get(vertex_all, g.impl()))
```

<a id="sym-1664400"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 661 · function

```
property_map<UNDIRECTED_GRAPH,edge_all_t>::type boost::get(edge_all_t,UNDIRECTED_GRAPH & g)
```

AST с фрагментами · строки 661–666

```
664 Возвращает typename property_map< UNDIRECTED_GRAPH, edge_all_t >::type( detail::remove_first_property(), get(edge_all, g.impl()))
```

<a id="sym-1664401"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 669 · function

```
property_map<UNDIRECTED_GRAPH,edge_all_t>::const_type boost::get(edge_all_t,UNDIRECTED_GRAPH const & g)
```

AST с фрагментами · строки 669–674

```
672 Возвращает typename property_map< UNDIRECTED_GRAPH, edge_all_t >::const_type( detail::remove_first_property(), get(edge_all, g.impl()))
```

<a id="sym-1664402"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 679 · function

```
property_traits<typename property_map<typename UNDIRECTED_GRAPH::graph_type,Property>::const_type>::value_type boost::get(Property p,UNDIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 679–682

```
681 Возвращает get(p, g.impl(), k)
```

<a id="sym-1664403"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 688 · function

```
property_traits<typename property_map<typename UNDIRECTED_GRAPH::graph_type,vertex_all_t>::const_type>::value_type boost::get(vertex_all_t,UNDIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 688–691

```
690 Возвращает get(vertex_all, g.impl(), k).m_base
```

<a id="sym-1664404"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 697 · function

```
property_traits<typename property_map<typename UNDIRECTED_GRAPH::graph_type,edge_all_t>::const_type>::value_type boost::get(edge_all_t,UNDIRECTED_GRAPH const & g,Key const & k)
```

AST · строки 697–700

```
699 Возвращает get(edge_all, g.impl(), k).m_base
```

<a id="sym-1664405"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 704 · function

```
void boost::put(Property p,UNDIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST · строки 704–707

```
706 Вызывает put(p, g.impl(), k, v)
```

<a id="sym-1664406"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 710 · function

```
void boost::put(vertex_all_t,UNDIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST с фрагментами · строки 710–715

```
712 Вызывает put(vertex_all, g.impl(), k, typename UNDIRECTED_GRAPH::internal_vertex_property( get(vertex_index, g.impl(), k), v))
```

<a id="sym-1664407"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 718 · function

```
void boost::put(edge_all_t,UNDIRECTED_GRAPH & g,Key const & k,Value const & v)
```

AST с фрагментами · строки 718–723

```
720 Вызывает put(edge_all, g.impl(), k, typename UNDIRECTED_GRAPH::internal_vertex_property( get(edge_index, g.impl(), k), v))
```

<a id="sym-1664408"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 727 · function

```
graph_property<UNDIRECTED_GRAPH,Property>::type & boost::get_property(UNDIRECTED_GRAPH & g,Property p)
```

AST · строки 727–730

```
729 Возвращает get_property(g.impl(), p)
```

<a id="sym-1664409"></a>

## boost::get_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 734 · function

```
graph_property<UNDIRECTED_GRAPH,Property>::type const & boost::get_property(UNDIRECTED_GRAPH const & g,Property p)
```

AST · строки 734–737

```
736 Возвращает get_property(g.impl(), p)
```

<a id="sym-1664410"></a>

## boost::set_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 740 · function

```
void boost::set_property(UNDIRECTED_GRAPH & g,Property p,Value v)
```

AST · строки 740–743

```
742 Возвращает set_property(g.impl(), p, v)
```

<a id="sym-1664411"></a>

## boost::get_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 748 · function

```
UNDIRECTED_GRAPH::vertex_index_type boost::get_vertex_index(typename UNDIRECTED_GRAPH::vertex_descriptor v,UNDIRECTED_GRAPH const & g)
```

Возвращает результат get с аргументами vertex_index, g, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–752

```
751 Возвращает get(vertex_index, g, v)
```

<a id="sym-1664412"></a>

## boost::max_vertex_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 755 · function

```
UNDIRECTED_GRAPH::vertex_index_type boost::max_vertex_index(UNDIRECTED_GRAPH const & g)
```

Возвращает результат g.max_vertex_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–759

```
758 Возвращает g.max_vertex_index()
```

<a id="sym-1664413"></a>

## boost::renumber_vertex_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 762 · function

```
void boost::renumber_vertex_indices(UNDIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_vertex_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 762–765

```
764 Вызывает g.renumber_vertex_indices()
```

<a id="sym-1664414"></a>

## boost::remove_vertex_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 768 · function

```
void boost::remove_vertex_and_renumber_indices(typename UNDIRECTED_GRAPH::vertex_iterator i,UNDIRECTED_GRAPH & g)
```

Передаёт управление g.remove_vertex_and_renumber_indices с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 768–772

```
771 Вызывает g.remove_vertex_and_renumber_indices(i)
```

<a id="sym-1664415"></a>

## boost::get_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 777 · function

```
UNDIRECTED_GRAPH::edge_index_type boost::get_edge_index(typename UNDIRECTED_GRAPH::edge_descriptor v,UNDIRECTED_GRAPH const & g)
```

Возвращает результат get с аргументами edge_index, g, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–781

```
780 Возвращает get(edge_index, g, v)
```

<a id="sym-1664416"></a>

## boost::max_edge_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 784 · function

```
UNDIRECTED_GRAPH::edge_index_type boost::max_edge_index(UNDIRECTED_GRAPH const & g)
```

Возвращает результат g.max_edge_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–788

```
787 Возвращает g.max_edge_index()
```

<a id="sym-1664417"></a>

## boost::renumber_edge_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 791 · function

```
void boost::renumber_edge_indices(UNDIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_edge_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает g.renumber_edge_indices()
```

<a id="sym-1664418"></a>

## boost::remove_edge_and_renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 797 · function

```
void boost::remove_edge_and_renumber_indices(typename UNDIRECTED_GRAPH::edge_iterator i,UNDIRECTED_GRAPH & g)
```

Передаёт управление g.remove_edge_and_renumber_indices с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 797–801

```
800 Вызывает g.remove_edge_and_renumber_indices(i)
```

<a id="sym-1664419"></a>

## boost::renumber_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/undirected_graph.hpp, строка 805 · function

```
void boost::renumber_indices(UNDIRECTED_GRAPH & g)
```

Передаёт управление g.renumber_indices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 805–808

```
807 Вызывает g.renumber_indices()
```

<a id="sym-1664420"></a>

## boost::graph_traits::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 79 · function

```
V boost::graph_traits::null_vertex()
```

Возвращает результат V с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает V(-1)
```

<a id="sym-1664421"></a>

## boost::detail::val_out_edge_iterator::val_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 123 · function

```
boost::detail::val_out_edge_iterator::val_out_edge_iterator()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1664422"></a>

## boost::detail::val_out_edge_iterator::val_out_edge_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 124 · function

```
boost::detail::val_out_edge_iterator::val_out_edge_iterator(V s,Iter i)
```

AST · строки 124–124

```
124 Инициализирует — : _source(s), _iter(i)
124 Пустое тело функции.
```

<a id="sym-1664423"></a>

## boost::detail::val_out_edge_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 125 · function

```
Edge boost::detail::val_out_edge_iterator::operator *() const
```

Возвращает результат Edge с аргументами _source, *_iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает Edge(_source, *_iter)
```

<a id="sym-1664424"></a>

## boost::detail::val_out_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 126 · function

```
self & boost::detail::val_out_edge_iterator::operator ++()
```

Границы Ctags · строки 126–130

```
128 Операция — ++_iter
129 Возвращает *this
```

<a id="sym-1664425"></a>

## boost::detail::val_out_edge_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 131 · function

```
self boost::detail::val_out_edge_iterator::operator ++(int)
```

AST · строки 131–136

```
133 Объявляет — self t = *this;
134 Операция — ++_iter
135 Возвращает t
```

<a id="sym-1664426"></a>

## boost::detail::val_out_edge_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 137 · function

```
bool boost::detail::val_out_edge_iterator::operator ==(const self & x) const
```

Результат определяет оператор == для левого операнда _iter и правого операнда x._iter.

AST · строки 137–137

```
137 Возвращает _iter == x._iter
```

<a id="sym-1664427"></a>

## boost::detail::val_out_edge_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 138 · function

```
bool boost::detail::val_out_edge_iterator::operator !=(const self & x) const
```

Результат определяет оператор != для левого операнда _iter и правого операнда x._iter.

AST · строки 138–138

```
138 Возвращает _iter != x._iter
```

<a id="sym-1664428"></a>

## boost::out_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 161 · function

```
detail::val_out_edge_ret<EdgeList>::type boost::out_edges(typename EdgeList::value_type v,const std::vector<EdgeList,Alloc> & g)
```

AST · строки 161–167

```
164 Операция — typedef typename detail::val_out_edge_iter< EdgeList >::type Iter;
165 Операция — typedef typename detail::val_out_edge_ret< EdgeList >::type return_type;
166 Возвращает return_type(Iter(v, g[v].begin()), Iter(v, g[v].end()))
```

<a id="sym-1664429"></a>

## boost::out_degree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 170 · function

```
EdgeList::size_type boost::out_degree(typename EdgeList::value_type v,const std::vector<EdgeList,Alloc> & g)
```

AST · строки 170–174

```
173 Возвращает g[v].size()
```

<a id="sym-1664430"></a>

## boost::adjacent_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 179 · function

```
std::pair<typename EdgeList::const_iterator,typename EdgeList::const_iterator> boost::adjacent_vertices(typename EdgeList::value_type v,const std::vector<EdgeList,Alloc> & g)
```

AST · строки 179–183

```
182 Возвращает std::make_pair(g[v].begin(), g[v].end())
```

<a id="sym-1664431"></a>

## boost::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 190 · function

```
std::pair<boost::counting_iterator<typename EdgeList::value_type>,boost::counting_iterator<typename EdgeList::value_type>> boost::vertices(const std::vector<EdgeList,Alloc> & v)
```

AST · строки 190–194

```
192 Операция — typedef boost::counting_iterator< typename EdgeList::value_type > Iter;
193 Возвращает std::make_pair(Iter(0), Iter(v.size()))
```

<a id="sym-1664432"></a>

## boost::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 197 · function

```
std::vector<EdgeList,Alloc>::size_type boost::num_vertices(const std::vector<EdgeList,Alloc> & v)
```

Возвращает результат v.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–201

```
200 Возвращает v.size()
```

<a id="sym-1664433"></a>

## boost::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 205 · function

```
std::pair<typename detail::val_edge<EdgeList>::type,bool> boost::add_edge(typename EdgeList::value_type u,typename EdgeList::value_type v,std::vector<EdgeList,Allocator> & g)
```

AST · строки 205–211

```
208 Операция — typedef typename detail::val_edge< EdgeList >::type edge_type;
209 Вызывает g[u].insert(g[u].end(), v)
210 Возвращает std::make_pair(edge_type(u, v), true)
```

<a id="sym-1664434"></a>

## boost::edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 214 · function

```
std::pair<typename detail::val_edge<EdgeList>::type,bool> boost::edge(typename EdgeList::value_type u,typename EdgeList::value_type v,std::vector<EdgeList,Allocator> & g)
```

AST · строки 214–224

```
218 Операция — typedef typename detail::val_edge< EdgeList >::type edge_type;
219 Объявляет — typename EdgeList::iterator i = g[u].begin(), end = g[u].end();
220 Цикл — for (; i != end; ++i)
221   Если (*i == v)
222     Возвращает std::make_pair(edge_type(u, v), true)
223 Возвращает std::make_pair(edge_type(), false)
```

<a id="sym-1664435"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 227 · function

```
void boost::remove_edge(typename EdgeList::value_type u,typename EdgeList::value_type v,std::vector<EdgeList,Allocator> & g)
```

AST · строки 227–233

```
230 Объявляет — typename EdgeList::iterator i = std::remove(g[u].begin(), g[u].end(), v);
231 Если (i != g[u].end())
232   Вызывает g[u].erase(i, g[u].end())
```

<a id="sym-1664436"></a>

## boost::remove_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 236 · function

```
void boost::remove_edge(typename detail::val_edge<EdgeList>::type e,std::vector<EdgeList,Allocator> & g)
```

AST · строки 236–246

```
239 Объявляет — typename EdgeList::value_type u, v;
240 Записывает в u значение e.first
241 Записывает в v значение e.second
243 Объявляет — typename EdgeList::iterator i = std::remove(g[u].begin(), g[u].end(), v);
244 Если (i != g[u].end())
245   Вызывает g[u].erase(i, g[u].end())
```

<a id="sym-1664437"></a>

## boost::remove_edge_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 249 · function

```
void boost::remove_edge_if(Predicate p,std::vector<EdgeList,Allocator> & g)
```

AST · строки 249–281

```
251 Цикл — for (std::size_t u = 0; u < g.size(); ++u)
255   Операция — typedef typename EdgeList::iterator iterator;
256   Объявляет — iterator b = g[u].begin(), e = g[u].end();
258   Если (!g[u].empty())
261     Цикл — for (; b != e;)
263       Если (p(std::make_pair(u, *b)))
265         Операция — --e
266         Если (b == e)
267           Выходит из ближайшего цикла или switch — break;
268         Иначе
269           Вызывает iter_swap(b, e)
271       Иначе
273         Операция — ++b
278   Если (e != g[u].end())
279     Вызывает g[u].erase(e, g[u].end())
```

<a id="sym-1664438"></a>

## boost::add_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 284 · function

```
EdgeList::value_type boost::add_vertex(std::vector<EdgeList,Allocator> & g)
```

AST · строки 284–288

```
286 Вызывает g.emplace_back()
287 Возвращает g.size() - 1
```

<a id="sym-1664439"></a>

## boost::clear_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 291 · function

```
void boost::clear_vertex(typename EdgeList::value_type u,std::vector<EdgeList,Allocator> & g)
```

AST · строки 291–297

```
294 Вызывает g[u].clear()
295 Цикл — for (std::size_t i = 0; i < g.size(); ++i)
296   Вызывает remove_edge(i, u, g)
```

<a id="sym-1664440"></a>

## boost::remove_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 300 · function

```
void boost::remove_vertex(typename EdgeList::value_type u,std::vector<EdgeList,Allocator> & g)
```

AST · строки 300–311

```
303 Операция — typedef typename EdgeList::iterator iterator;
304 Вызывает clear_vertex(u, g)
305 Вызывает g.erase(g.begin() + u)
306 Цикл — for (std::size_t i = 0; i < g.size(); ++i)
307   Цикл — for (iterator it = g[i].begin(); it != g[i].end(); ++it) // after clear_vertex *it is never equal to u
309     Если (*it > u)
310       Операция — --*it
```

<a id="sym-1664441"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 321 · function

```
identity_property_map boost::get(vertex_index_t,const std::vector<EdgeList,Allocator> &)
```

Возвращает результат identity_property_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–325

```
324 Возвращает identity_property_map()
```

<a id="sym-1664442"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vector_as_graph.hpp, строка 328 · function

```
identity_property_map boost::get(vertex_index_t,std::vector<EdgeList,Allocator> &)
```

Возвращает результат identity_property_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает identity_property_map()
```

<a id="sym-1664443"></a>

## boost::graph::vertex_and_edge_range::null_vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 51 · function

```
vertex_descriptor boost::graph::vertex_and_edge_range::null_vertex()
```

Возвращает результат traits_type::null_vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает traits_type::null_vertex()
```

<a id="sym-1664444"></a>

## boost::graph::vertex_and_edge_range::vertex_and_edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 56 · function

```
boost::graph::vertex_and_edge_range::vertex_and_edge_range(const Graph & g,VertexIterator first_v,VertexIterator last_v,vertices_size_type n,EdgeIterator first_e,EdgeIterator last_e,edges_size_type m)
```

AST · строки 56–67

```
59 Инициализирует — : g(&g) , first_vertex(first_v) , last_vertex(last_v) , m_num_vertices(n) , first_edge(first_e) , last_edge(last_e) , m_num_edges(m)
66 Пустое тело функции.
```

<a id="sym-1664445"></a>

## boost::graph::vertex_and_edge_range::vertex_and_edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 69 · function

```
boost::graph::vertex_and_edge_range::vertex_and_edge_range(const Graph & g,VertexIterator first_v,VertexIterator last_v,EdgeIterator first_e,EdgeIterator last_e)
```

AST · строки 69–79

```
71 Инициализирует — : g(&g) , first_vertex(first_v) , last_vertex(last_v) , first_edge(first_e) , last_edge(last_e)
77 Записывает в m_num_vertices значение std::distance(first_v, last_v)
78 Записывает в m_num_edges значение std::distance(first_e, last_e)
```

<a id="sym-1664446"></a>

## boost::graph::vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 91 · function

```
std::pair<VertexIterator,VertexIterator> boost::graph::vertices(const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

Возвращает результат std::make_pair с аргументами g.first_vertex, g.last_vertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–95

```
94 Возвращает std::make_pair(g.first_vertex, g.last_vertex)
```

<a id="sym-1664447"></a>

## boost::graph::num_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 100 · function

```
vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::vertices_size_type boost::graph::num_vertices(const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

AST · строки 100–104

```
103 Возвращает g.m_num_vertices
```

<a id="sym-1664448"></a>

## boost::graph::edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 107 · function

```
std::pair<EdgeIterator,EdgeIterator> boost::graph::edges(const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

Возвращает результат std::make_pair с аргументами g.first_edge, g.last_edge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–111

```
110 Возвращает std::make_pair(g.first_edge, g.last_edge)
```

<a id="sym-1664449"></a>

## boost::graph::num_edges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 116 · function

```
vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::edges_size_type boost::graph::num_edges(const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

AST · строки 116–120

```
119 Возвращает g.m_num_edges
```

<a id="sym-1664450"></a>

## boost::graph::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 125 · function

```
vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::vertex_descriptor boost::graph::source(typename vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::edge_descriptor e,const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

Возвращает результат source с аргументами e, *g.g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–130

```
129 Возвращает source(e, *g.g)
```

<a id="sym-1664451"></a>

## boost::graph::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 135 · function

```
vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::vertex_descriptor boost::graph::target(typename vertex_and_edge_range<Graph,VertexIterator,EdgeIterator>::edge_descriptor e,const vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> & g)
```

Возвращает результат target с аргументами e, *g.g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–140

```
139 Возвращает target(e, *g.g)
```

<a id="sym-1664452"></a>

## boost::graph::make_vertex_and_edge_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vertex_and_edge_range.hpp, строка 144 · function

```
vertex_and_edge_range<Graph,VertexIterator,EdgeIterator> boost::graph::make_vertex_and_edge_range(const Graph & g,VertexIterator first_v,VertexIterator last_v,EdgeIterator first_e,EdgeIterator last_e)
```

AST · строки 144–150

```
147 Операция — typedef vertex_and_edge_range< Graph, VertexIterator, EdgeIterator > result_type;
149 Возвращает result_type(g, first_v, last_v, first_e, last_e)
```

<a id="sym-1664453"></a>

## boost::vf2_print_callback::vf2_print_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 52 · function

```
boost::vf2_print_callback::vf2_print_callback(const Graph1 & graph1,const Graph2 & graph2)
```

AST · строки 52–55

```
53 Инициализирует — : graph1_(graph1), graph2_(graph2)
54 Пустое тело функции.
```

<a id="sym-1664454"></a>

## boost::vf2_print_callback::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 58 · function

```
bool boost::vf2_print_callback::operator ()(CorrespondenceMap1To2 f,CorrespondenceMap2To1) const
```

AST с фрагментами · строки 58–69

```
62 Вызывает BGL_FORALL_VERTICES_T(v, graph1_, Graph1)
63 Операция — std::cout << '(' << get(vertex_index_t(), graph1_, v) << ", " << get(vertex_index_t(), graph2_, get(f, v)) << ") "
66 Операция — std::cout << std::endl
68 Возвращает true
```

<a id="sym-1664455"></a>

## boost::detail::base_state::base_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 117 · prototype

```
boost::detail::base_state::base_state(const base_state &)
```

Комментарий исходника

```
Forbidden
```

<a id="sym-1664456"></a>

## boost::detail::base_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 118 · prototype

```
base_state & boost::detail::base_state::operator =(const base_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664457"></a>

## boost::detail::base_state::base_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 121 · function

```
boost::detail::base_state::base_state(const GraphThis & graph_this,const GraphOther & graph_other,IndexMapThis index_map_this,IndexMapOther index_map_other)
```

AST · строки 121–139

```
123 Инициализирует — : graph_this_(graph_this) , graph_other_(graph_other) , index_map_this_(index_map_this) , index_map_other_(index_map_other) , core_vec_(num_vertices(graph_this_), graph_traits< GraphOther >::null_vertex()) , core_(core_vec_.begin(), index_map_this_) , in_vec_(num_vertices(graph_this_), 0) , out_vec_(num_vertices(graph_this_), 0) , in_(in_vec_.begin(), index_map_this_) , out_(out_vec_.begin(), index_map_this_) , term_in_count_(0) , term_out_count_(0) , term_both_count_(0) , core_count_(0)
138 Пустое тело функции.
```

<a id="sym-1664458"></a>

## boost::detail::base_state::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 142 · function

```
void boost::detail::base_state::push(const vertex_this_type & v_this,const vertex_other_type & v_other)
```

AST · строки 142–189

```
146 Операция — ++core_count_
148 Вызывает put(core_, v_this, v_other)
150 Если (!get(in_, v_this))
152   Вызывает put(in_, v_this, core_count_)
153   Операция — ++term_in_count_
154   Если (get(out_, v_this))
155     Операция — ++term_both_count_
158 Если (!get(out_, v_this))
160   Вызывает put(out_, v_this, core_count_)
161   Операция — ++term_out_count_
162   Если (get(in_, v_this))
163     Операция — ++term_both_count_
166 Вложенное определение — BGL_FORALL_INEDGES_T(v_this, e, graph_this_, GraphThis)
178 Вложенное определение — BGL_FORALL_OUTEDGES_T(v_this, e, graph_this_, GraphThis)
```

<a id="sym-1664459"></a>

## boost::detail::base_state::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 192 · function

```
void boost::detail::base_state::pop(const vertex_this_type & v_this,const vertex_other_type &)
```

AST · строки 192–240

```
195 Если (!core_count_)
196   Завершает вызов без значения
198 Если (get(in_, v_this) == core_count_)
200   Вызывает put(in_, v_this, 0)
201   Операция — --term_in_count_
202   Если (get(out_, v_this))
203     Операция — --term_both_count_
206 Вложенное определение — BGL_FORALL_INEDGES_T(v_this, e, graph_this_, GraphThis)
218 Если (get(out_, v_this) == core_count_)
220   Вызывает put(out_, v_this, 0)
221   Операция — --term_out_count_
222   Если (get(in_, v_this))
223     Операция — --term_both_count_
226 Вложенное определение — BGL_FORALL_OUTEDGES_T(v_this, e, graph_this_, GraphThis)
237 Вызывает put(core_, v_this, graph_traits< GraphOther >::null_vertex())
239 Операция — --core_count_
```

<a id="sym-1664460"></a>

## boost::detail::base_state::term_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 243 · function

```
bool boost::detail::base_state::term_in() const
```

Результат определяет оператор < для левого операнда core_count_ и правого операнда term_in_count_.

AST · строки 243–243

```
243 Возвращает core_count_ < term_in_count_
```

<a id="sym-1664461"></a>

## boost::detail::base_state::term_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 246 · function

```
bool boost::detail::base_state::term_in(const vertex_this_type & v) const
```

AST · строки 246–250

```
248 Возвращает (get(in_, v) > 0) && (get(core_, v) == graph_traits< GraphOther >::null_vertex())
```

<a id="sym-1664462"></a>

## boost::detail::base_state::term_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 253 · function

```
bool boost::detail::base_state::term_out() const
```

Результат определяет оператор < для левого операнда core_count_ и правого операнда term_out_count_.

AST · строки 253–253

```
253 Возвращает core_count_ < term_out_count_
```

<a id="sym-1664463"></a>

## boost::detail::base_state::term_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 256 · function

```
bool boost::detail::base_state::term_out(const vertex_this_type & v) const
```

AST · строки 256–260

```
258 Возвращает (get(out_, v) > 0) && (get(core_, v) == graph_traits< GraphOther >::null_vertex())
```

<a id="sym-1664464"></a>

## boost::detail::base_state::term_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 263 · function

```
bool boost::detail::base_state::term_both() const
```

Результат определяет оператор < для левого операнда core_count_ и правого операнда term_both_count_.

AST · строки 263–263

```
263 Возвращает core_count_ < term_both_count_
```

<a id="sym-1664465"></a>

## boost::detail::base_state::term_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 266 · function

```
bool boost::detail::base_state::term_both(const vertex_this_type & v) const
```

AST · строки 266–270

```
268 Возвращает (get(in_, v) > 0) && (get(out_, v) > 0) && (get(core_, v) == graph_traits< GraphOther >::null_vertex())
```

<a id="sym-1664466"></a>

## boost::detail::base_state::in_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 274 · function

```
bool boost::detail::base_state::in_core(const vertex_this_type & v) const
```

AST · строки 274–277

```
276 Возвращает get(core_, v) != graph_traits< GraphOther >::null_vertex()
```

<a id="sym-1664467"></a>

## boost::detail::base_state::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 280 · function

```
size_type boost::detail::base_state::count() const
```

AST · строки 280–280

```
280 Возвращает core_count_
```

<a id="sym-1664468"></a>

## boost::detail::base_state::core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 283 · function

```
vertex_other_type boost::detail::base_state::core(const vertex_this_type & v) const
```

Возвращает результат get с аргументами core_, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает get(core_, v)
```

<a id="sym-1664469"></a>

## boost::detail::base_state::get_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 289 · function

```
core_map_type boost::detail::base_state::get_map() const
```

AST · строки 289–289

```
289 Возвращает core_
```

<a id="sym-1664470"></a>

## boost::detail::base_state::in_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 293 · function

```
size_type boost::detail::base_state::in_depth(const vertex_this_type & v) const
```

Возвращает результат get с аргументами in_, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает get(in_, v)
```

<a id="sym-1664471"></a>

## boost::detail::base_state::out_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 300 · function

```
size_type boost::detail::base_state::out_depth(const vertex_this_type & v) const
```

Возвращает результат get с аргументами out_, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает get(out_, v)
```

<a id="sym-1664472"></a>

## boost::detail::base_state::term_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 306 · function

```
boost::tuple<size_type,size_type,size_type> boost::detail::base_state::term_set() const
```

Возвращает результат boost::make_tuple с аргументами  term_in_count_, term_out_count_, term_both_count_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–310

```
308 Возвращает boost::make_tuple( term_in_count_, term_out_count_, term_both_count_)
```

<a id="sym-1664473"></a>

## boost::detail::equivalent_edge_exists::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 324 · function

```
bool boost::detail::equivalent_edge_exists::operator ()(typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,EdgePredicate is_valid_edge,const Graph & g)
```

AST · строки 324–340

```
329 Вложенное определение — BGL_FORALL_OUTEDGES_T(s, e, g, Graph)
339 Возвращает false
```

<a id="sym-1664474"></a>

## boost::detail::equivalent_edge_exists::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 351 · function

```
bool boost::detail::equivalent_edge_exists::operator ()(typename graph_traits<Graph>::vertex_descriptor s,typename graph_traits<Graph>::vertex_descriptor t,EdgePredicate is_valid_edge,const Graph & g)
```

AST · строки 351–365

```
356 Объявляет — typename graph_traits< Graph >::edge_descriptor e;
357 Объявляет — bool found;
358 Записывает в boost::tie(e, found) значение edge(s, t, g)
359 Если (!found)
360   Возвращает false
361 Иначе
361   Если (is_valid_edge(e))
362     Возвращает true
364 Возвращает false
```

<a id="sym-1664475"></a>

## boost::detail::edge1_predicate::edge1_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 375 · function

```
boost::detail::edge1_predicate::edge1_predicate(EdgeEquivalencePredicate edge_comp,typename graph_traits<Graph2>::edge_descriptor e2)
```

AST · строки 375–379

```
377 Инициализирует — : edge_comp_(edge_comp), e2_(e2)
378 Пустое тело функции.
```

<a id="sym-1664476"></a>

## boost::detail::edge1_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 381 · function

```
bool boost::detail::edge1_predicate::operator ()(typename graph_traits<Graph1>::edge_descriptor e1)
```

Возвращает результат edge_comp_ с аргументами e1, e2_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает edge_comp_(e1, e2_)
```

<a id="sym-1664477"></a>

## boost::detail::edge2_predicate::edge2_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 397 · function

```
boost::detail::edge2_predicate::edge2_predicate(EdgeEquivalencePredicate edge_comp,typename graph_traits<Graph1>::edge_descriptor e1)
```

AST · строки 397–401

```
399 Инициализирует — : edge_comp_(edge_comp), e1_(e1)
400 Пустое тело функции.
```

<a id="sym-1664478"></a>

## boost::detail::edge2_predicate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 403 · function

```
bool boost::detail::edge2_predicate::operator ()(typename graph_traits<Graph2>::edge_descriptor e2)
```

Возвращает результат edge_comp_ с аргументами e1_, e2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает edge_comp_(e1_, e2)
```

<a id="sym-1664479"></a>

## boost::detail::state::comp_term_sets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 452 · function

```
bool boost::detail::state::comp_term_sets(graph1_size_type a,graph2_size_type b,boost::mpl::int_<subgraph_mono>) const
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 452–456

```
455 Возвращает a <= b
```

<a id="sym-1664480"></a>

## boost::detail::state::comp_term_sets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 459 · function

```
bool boost::detail::state::comp_term_sets(graph1_size_type a,graph2_size_type b,boost::mpl::int_<subgraph_iso>) const
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 459–463

```
462 Возвращает a <= b
```

<a id="sym-1664481"></a>

## boost::detail::state::comp_term_sets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 466 · function

```
bool boost::detail::state::comp_term_sets(graph1_size_type a,graph2_size_type b,boost::mpl::int_<isomorphism>) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 466–470

```
469 Возвращает a == b
```

<a id="sym-1664482"></a>

## boost::detail::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 473 · prototype

```
boost::detail::state::state(const state &)
```

Комментарий исходника

```
Forbidden
```

<a id="sym-1664483"></a>

## boost::detail::state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 474 · prototype

```
state & boost::detail::state::operator =(const state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664484"></a>

## boost::detail::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 477 · function

```
boost::detail::state::state(const Graph1 & graph1,const Graph2 & graph2,IndexMap1 index_map1,IndexMap2 index_map2,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 477–488

```
480 Инициализирует — : graph1_(graph1) , graph2_(graph2) , index_map1_(index_map1) , edge_comp_(edge_comp) , vertex_comp_(vertex_comp) , state1_(graph1, graph2, index_map1, index_map2) , state2_(graph2, graph1, index_map2, index_map1)
487 Пустое тело функции.
```

<a id="sym-1664485"></a>

## boost::detail::state::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 491 · function

```
void boost::detail::state::push(const vertex1_type & v,const vertex2_type & w)
```

AST · строки 491–495

```
493 Вызывает state1_.push(v, w)
494 Вызывает state2_.push(w, v)
```

<a id="sym-1664486"></a>

## boost::detail::state::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 498 · function

```
void boost::detail::state::pop(const vertex1_type & v,const vertex2_type &)
```

AST · строки 498–503

```
500 Объявляет — vertex2_type w = state1_.core(v);
501 Вызывает state1_.pop(v, w)
502 Вызывает state2_.pop(w, v)
```

<a id="sym-1664487"></a>

## boost::detail::state::feasible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 506 · function

```
bool boost::detail::state::feasible(const vertex1_type & v_new,const vertex2_type & w_new)
```

AST · строки 506–672

```
509 Если (!vertex_comp_(v_new, w_new))
510   Возвращает false
513 Объявляет — graph1_size_type term_in1_count = 0, term_out1_count = 0, rest1_count = 0;
517 Объявляет — equivalent_edge_exists< Graph2 > edge2_exists;
519 Вложенное определение — BGL_FORALL_INEDGES_T(v_new, e1, graph1_, Graph1)
548 Объявляет — equivalent_edge_exists< Graph2 > edge2_exists;
550 Вложенное определение — BGL_FORALL_OUTEDGES_T(v_new, e1, graph1_, Graph1)
579 Объявляет — graph2_size_type term_out2_count = 0, term_in2_count = 0, rest2_count = 0;
583 Объявляет — equivalent_edge_exists< Graph1 > edge1_exists;
585 Вложенное определение — BGL_FORALL_INEDGES_T(w_new, e2, graph2_, Graph2)
618 Объявляет — equivalent_edge_exists< Graph1 > edge1_exists;
620 Вложенное определение — BGL_FORALL_OUTEDGES_T(w_new, e2, graph2_, Graph2)
652 Если (problem_selection != subgraph_mono)
654   Возвращает comp_term_sets(term_in1_count, term_in2_count, boost::mpl::int_< problem_selection >()) && comp_term_sets(term_out1_count, term_out2_count, boost::mpl::int_< problem_selection >()) && comp_term_sets(rest1_count, rest2_count, boost::mpl::int_< problem_selection >())
661 Иначе
663   Возвращает comp_term_sets(term_in1_count, term_in2_count, boost::mpl::int_< problem_selection >()) && comp_term_sets(term_out1_count, term_out2_count, boost::mpl::int_< problem_selection >()) && comp_term_sets( term_in1_count + term_out1_count + rest1_count, term_in2_count + term_out2_count + rest2_count, boost::mpl::int_< problem_selection >())
```

<a id="sym-1664488"></a>

## boost::detail::state::possible_candidate1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 676 · function

```
bool boost::detail::state::possible_candidate1(const vertex1_type & v) const
```

AST · строки 676–686

```
678 Если (state1_.term_both() && state2_.term_both())
679   Возвращает state1_.term_both(v)
680 Иначе
680   Если (state1_.term_out() && state2_.term_out())
681     Возвращает state1_.term_out(v)
682   Иначе
682     Если (state1_.term_in() && state2_.term_in())
683       Возвращает state1_.term_in(v)
684     Иначе
685       Возвращает !state1_.in_core(v)
```

<a id="sym-1664489"></a>

## boost::detail::state::possible_candidate2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 690 · function

```
bool boost::detail::state::possible_candidate2(const vertex2_type & w) const
```

AST · строки 690–700

```
692 Если (state1_.term_both() && state2_.term_both())
693   Возвращает state2_.term_both(w)
694 Иначе
694   Если (state1_.term_out() && state2_.term_out())
695     Возвращает state2_.term_out(w)
696   Иначе
696     Если (state1_.term_in() && state2_.term_in())
697       Возвращает state2_.term_in(w)
698     Иначе
699       Возвращает !state2_.in_core(w)
```

<a id="sym-1664490"></a>

## boost::detail::state::success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 703 · function

```
bool boost::detail::state::success() const
```

AST · строки 703–706

```
705 Возвращает state1_.count() == num_vertices(graph1_)
```

<a id="sym-1664491"></a>

## boost::detail::state::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 709 · function

```
bool boost::detail::state::valid() const
```

AST · строки 709–728

```
711 Объявляет — boost::tuple< graph1_size_type, graph1_size_type, graph1_size_type > term1;
713 Объявляет — boost::tuple< graph2_size_type, graph2_size_type, graph2_size_type > term2;
716 Записывает в term1 значение state1_.term_set()
717 Записывает в term2 значение state2_.term_set()
719 Возвращает comp_term_sets(boost::get< 0 >(term1), boost::get< 0 >(term2), boost::mpl::int_< problem_selection >()) && comp_term_sets(boost::get< 1 >(term1), boost::get< 1 >(term2), boost::mpl::int_< problem_selection >()) && comp_term_sets(boost::get< 2 >(term1), boost::get< 2 >(term2), boost::mpl::int_< problem_selection >())
```

<a id="sym-1664492"></a>

## boost::detail::state::call_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 731 · function

```
bool boost::detail::state::call_back(SubGraphIsoMapCallback user_callback) const
```

AST · строки 731–734

```
733 Возвращает user_callback(state1_.get_map(), state2_.get_map())
```

<a id="sym-1664493"></a>

## boost::detail::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 757 · function

```
bool boost::detail::match(const Graph1 & graph1,const Graph2 & graph2,SubGraphIsoMapCallback user_callback,const VertexOrder1 & vertex_order1,state<Graph1,Graph2,IndexMap1,IndexMap2,EdgeEquivalencePredicate,VertexEquivalencePredicate,SubGraphIsoMapCallback,problem_selection> & s)
```

AST · строки 757–827

```
764 Объявляет — typename VertexOrder1::const_iterator graph1_verts_iter;
766 Операция — typedef typename graph_traits< Graph2 >::vertex_iterator vertex2_iterator_type;
768 Объявляет — vertex2_iterator_type graph2_verts_iter, graph2_verts_iter_end;
770 Операция — typedef vf2_match_continuation< Graph1, Graph2, VertexOrder1 > match_continuation_type;
772 Объявляет — std::vector< match_continuation_type > k;
773 Объявляет — bool found_match = false;
775 Операция — recur: if (s.success()) { if (!s.call_back(user_callback)) return true; found_match = true; goto back_track; }
785 Если (!s.valid())
786   Переходит к метке — goto back_track;
788 Записывает в graph1_verts_iter значение vertex_order1.begin()
789 Цикл с условием — while (graph1_verts_iter != vertex_order1.end() && !s.possible_candidate1(*graph1_verts_iter))
792   Операция — ++graph1_verts_iter
795 Записывает в boost::tie(graph2_verts_iter, graph2_verts_iter_end) значение vertices(graph2)
796 Цикл с условием — while (graph2_verts_iter != graph2_verts_iter_end)
798   Если (s.possible_candidate2(*graph2_verts_iter))
800     Если (s.feasible(*graph1_verts_iter, *graph2_verts_iter))
802       Объявляет — match_continuation_type kk;
803       Записывает в kk.graph1_verts_iter значение graph1_verts_iter
804       Записывает в kk.graph2_verts_iter значение graph2_verts_iter
805       Вызывает k.push_back(kk)
807       Вызывает s.push(*graph1_verts_iter, *graph2_verts_iter)
808       Переходит к метке — goto recur;
811   Операция — graph2_loop: ++graph2_verts_iter;
815 Операция — back_track: if (k.empty()) return found_match;
819 Объявляет — const match_continuation_type kk = k.back();
820 Записывает в graph1_verts_iter значение kk.graph1_verts_iter
821 Записывает в graph2_verts_iter значение kk.graph2_verts_iter
822 Вызывает k.pop_back()
824 Вызывает s.pop(*graph1_verts_iter, *graph2_verts_iter)
826 Переходит к метке — goto graph2_loop;
```

<a id="sym-1664494"></a>

## boost::detail::vertex_in_out_degree_cmp::vertex_in_out_degree_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 834 · function

```
boost::detail::vertex_in_out_degree_cmp::vertex_in_out_degree_cmp(const Graph & graph)
```

AST · строки 834–834

```
834 Инициализирует — : graph_(graph)
834 Пустое тело функции.
```

<a id="sym-1664495"></a>

## boost::detail::vertex_in_out_degree_cmp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 836 · function

```
bool boost::detail::vertex_in_out_degree_cmp::operator ()(const vertex_type & v,const vertex_type & w) const
```

AST · строки 836–841

```
839 Возвращает std::make_pair(in_degree(v, graph_), out_degree(v, graph_)) < std::make_pair(in_degree(w, graph_), out_degree(w, graph_))
```

<a id="sym-1664496"></a>

## boost::detail::vertex_frequency_degree_cmp::vertex_frequency_degree_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 852 · function

```
boost::detail::vertex_frequency_degree_cmp::vertex_frequency_degree_cmp(const Graph & graph,FrequencyMap freq)
```

AST · строки 852–855

```
853 Инициализирует — : graph_(graph), freq_(freq)
854 Пустое тело функции.
```

<a id="sym-1664497"></a>

## boost::detail::vertex_frequency_degree_cmp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 857 · function

```
bool boost::detail::vertex_frequency_degree_cmp::operator ()(const vertex_type & v,const vertex_type & w) const
```

AST · строки 857–864

```
860 Возвращает std::make_pair( freq_[v], in_degree(v, graph_) + out_degree(v, graph_)) < std::make_pair( freq_[w], in_degree(w, graph_) + out_degree(w, graph_))
```

<a id="sym-1664498"></a>

## boost::detail::sort_vertices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 872 · function

```
void boost::detail::sort_vertices(const Graph & graph,IndexMap index_map,VertexOrder & order)
```

AST · строки 872–913

```
875 Операция — typedef typename graph_traits< Graph >::vertices_size_type size_type;
877 Вызывает boost::range::sort(order, vertex_in_out_degree_cmp< Graph >(graph))
879 Объявляет — std::vector< size_type > freq_vec(num_vertices(graph), 0);
880 Операция — typedef iterator_property_map< typename std::vector< size_type >::iterator, IndexMap, size_type, size_type& > frequency_map_type;
885 Объявляет — frequency_map_type freq = make_iterator_property_map(freq_vec.begin(), index_map);
888 Операция — typedef typename VertexOrder::iterator order_iterator;
890 Цикл — for (order_iterator order_iter = order.begin(); order_iter != order.end();)
893   Объявляет — size_type count = 0;
894   Цикл — for (order_iterator count_iter = order_iter; (count_iter != order.end()) && (in_degree(*order_iter, graph) == in_degree(*count_iter, graph)) && (out_degree(*order_iter, graph) == out_degree(*count_iter, graph)); ++count_iter)
901     Операция — ++count
903   Цикл — for (size_type i = 0; i < count; ++i)
905     Записывает в freq[*order_iter] значение count
906     Операция — ++order_iter
910 Вызывает boost::range::sort(order, vertex_frequency_degree_cmp< Graph, frequency_map_type >( graph, freq))
```

<a id="sym-1664499"></a>

## boost::detail::vf2_subgraph_morphism

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 922 · function

```
bool boost::detail::vf2_subgraph_morphism(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback,IndexMapSmall index_map_small,IndexMapLarge index_map_large,const VertexOrderSmall & vertex_order_small,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 922–1011

```
931 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< GraphSmall >))
932 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< GraphSmall >))
933 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< GraphSmall >))
934 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< GraphSmall >))
936 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< GraphLarge >))
937 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< GraphLarge >))
938 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< GraphLarge >))
939 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< GraphLarge >))
941 Операция — typedef typename graph_traits< GraphSmall >::vertex_descriptor vertex_small_type;
943 Операция — typedef typename graph_traits< GraphLarge >::vertex_descriptor vertex_large_type;
946 Операция — typedef typename graph_traits< GraphSmall >::vertices_size_type size_type_small;
948 Операция — typedef typename graph_traits< GraphLarge >::vertices_size_type size_type_large;
952 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< IndexMapSmall, vertex_small_type >))
954 Операция — typedef typename property_traits< IndexMapSmall >::value_type IndexMapSmallValue;
956 Вызывает BOOST_STATIC_ASSERT( (is_convertible< IndexMapSmallValue, size_type_small >::value))
959 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< IndexMapLarge, vertex_large_type >))
961 Операция — typedef typename property_traits< IndexMapLarge >::value_type IndexMapLargeValue;
963 Вызывает BOOST_STATIC_ASSERT( (is_convertible< IndexMapLargeValue, size_type_large >::value))
967 Операция — typedef typename graph_traits< GraphSmall >::edge_descriptor edge_small_type;
969 Операция — typedef typename graph_traits< GraphLarge >::edge_descriptor edge_large_type;
972 Вызывает BOOST_CONCEPT_ASSERT((BinaryPredicateConcept< EdgeEquivalencePredicate, edge_small_type, edge_large_type >))
975 Вызывает BOOST_CONCEPT_ASSERT( (BinaryPredicateConcept< VertexEquivalencePredicate, vertex_small_type, vertex_large_type >))
980 Вызывает BOOST_CONCEPT_ASSERT((ContainerConcept< VertexOrderSmall >))
981 Операция — typedef typename VertexOrderSmall::value_type order_value_type;
982 Вызывает BOOST_STATIC_ASSERT( (is_same< vertex_small_type, order_value_type >::value))
984 Вызывает BOOST_ASSERT(num_vertices(graph_small) == vertex_order_small.size())
986 Если (num_vertices(graph_small) > num_vertices(graph_large))
987   Возвращает false
989 Объявляет — typename graph_traits< GraphSmall >::edges_size_type num_edges_small = num_edges(graph_small);
991 Объявляет — typename graph_traits< GraphLarge >::edges_size_type num_edges_large = num_edges(graph_large);
996 Если (is_undirected(graph_small))
997   Обновляет num_edges_small операцией *= с 2
998 Если (is_undirected(graph_large))
999   Обновляет num_edges_large операцией *= с 2
1000 Если (num_edges_small > num_edges_large)
1001   Возвращает false
1003 Объявляет — detail::state< GraphSmall, GraphLarge, IndexMapSmall, IndexMapLarge, EdgeEquivalencePredicate, VertexEquivalencePredicate, SubGraphIsoMapCallback, problem_selection > s(graph_small, graph_large, index_map_small, index_map_large, edge_comp, vertex_comp);
1009 Возвращает detail::match( graph_small, graph_large, user_callback, vertex_order_small, s)
```

<a id="sym-1664500"></a>

## boost::vertex_order_by_mult

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1018 · function

```
std::vector<typename graph_traits<Graph>::vertex_descriptor> boost::vertex_order_by_mult(const Graph & graph)
```

AST · строки 1018–1028

```
1021 Объявляет — std::vector< typename graph_traits< Graph >::vertex_descriptor > vertex_order;
1023 Вызывает std::copy(vertices(graph).first, vertices(graph).second, std::back_inserter(vertex_order))
1026 Вызывает detail::sort_vertices(graph, get(vertex_index, graph), vertex_order)
1027 Возвращает vertex_order
```

<a id="sym-1664501"></a>

## boost::vf2_subgraph_mono

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1037 · function

```
bool boost::vf2_subgraph_mono(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback,IndexMapSmall index_map_small,IndexMapLarge index_map_large,const VertexOrderSmall & vertex_order_small,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 1037–1046

```
1043 Возвращает detail::vf2_subgraph_morphism< detail::subgraph_mono >(graph_small, graph_large, user_callback, index_map_small, index_map_large, vertex_order_small, edge_comp, vertex_comp)
```

<a id="sym-1664502"></a>

## boost::vf2_subgraph_mono

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1051 · function

```
bool boost::vf2_subgraph_mono(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback)
```

AST · строки 1051–1058

```
1054 Возвращает vf2_subgraph_mono(graph_small, graph_large, user_callback, get(vertex_index, graph_small), get(vertex_index, graph_large), vertex_order_by_mult(graph_small), always_equivalent(), always_equivalent())
```

<a id="sym-1664503"></a>

## boost::vf2_subgraph_mono

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1064 · function

```
bool boost::vf2_subgraph_mono(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback,const VertexOrderSmall & vertex_order_small,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 1064–1079

```
1069 Возвращает vf2_subgraph_mono(graph_small, graph_large, user_callback, choose_const_pmap( get_param(params, vertex_index1), graph_small, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph_large, vertex_index), vertex_order_small, choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()))
```

<a id="sym-1664504"></a>

## boost::vf2_subgraph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1088 · function

```
bool boost::vf2_subgraph_iso(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback,IndexMapSmall index_map_small,IndexMapLarge index_map_large,const VertexOrderSmall & vertex_order_small,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 1088–1097

```
1094 Возвращает detail::vf2_subgraph_morphism< detail::subgraph_iso >(graph_small, graph_large, user_callback, index_map_small, index_map_large, vertex_order_small, edge_comp, vertex_comp)
```

<a id="sym-1664505"></a>

## boost::vf2_subgraph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1102 · function

```
bool boost::vf2_subgraph_iso(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback)
```

AST · строки 1102–1110

```
1106 Возвращает vf2_subgraph_iso(graph_small, graph_large, user_callback, get(vertex_index, graph_small), get(vertex_index, graph_large), vertex_order_by_mult(graph_small), always_equivalent(), always_equivalent())
```

<a id="sym-1664506"></a>

## boost::vf2_subgraph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1116 · function

```
bool boost::vf2_subgraph_iso(const GraphSmall & graph_small,const GraphLarge & graph_large,SubGraphIsoMapCallback user_callback,const VertexOrderSmall & vertex_order_small,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 1116–1132

```
1122 Возвращает vf2_subgraph_iso(graph_small, graph_large, user_callback, choose_const_pmap( get_param(params, vertex_index1), graph_small, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph_large, vertex_index), vertex_order_small, choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()))
```

<a id="sym-1664507"></a>

## boost::vf2_graph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1141 · function

```
bool boost::vf2_graph_iso(const Graph1 & graph1,const Graph2 & graph2,GraphIsoMapCallback user_callback,IndexMap1 index_map1,IndexMap2 index_map2,const VertexOrder1 & vertex_order1,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 1141–1214

```
1148 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph1 >))
1149 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph1 >))
1150 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph1 >))
1151 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< Graph1 >))
1153 Вызывает BOOST_CONCEPT_ASSERT((BidirectionalGraphConcept< Graph2 >))
1154 Вызывает BOOST_CONCEPT_ASSERT((VertexListGraphConcept< Graph2 >))
1155 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph2 >))
1156 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< Graph2 >))
1158 Операция — typedef typename graph_traits< Graph1 >::vertex_descriptor vertex1_type;
1159 Операция — typedef typename graph_traits< Graph2 >::vertex_descriptor vertex2_type;
1161 Операция — typedef typename graph_traits< Graph1 >::vertices_size_type size_type1;
1162 Операция — typedef typename graph_traits< Graph2 >::vertices_size_type size_type2;
1165 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< IndexMap1, vertex1_type >))
1167 Операция — typedef typename property_traits< IndexMap1 >::value_type IndexMap1Value;
1168 Вызывает BOOST_STATIC_ASSERT((is_convertible< IndexMap1Value, size_type1 >::value))
1170 Вызывает BOOST_CONCEPT_ASSERT( (ReadablePropertyMapConcept< IndexMap2, vertex2_type >))
1172 Операция — typedef typename property_traits< IndexMap2 >::value_type IndexMap2Value;
1173 Вызывает BOOST_STATIC_ASSERT((is_convertible< IndexMap2Value, size_type2 >::value))
1176 Операция — typedef typename graph_traits< Graph1 >::edge_descriptor edge1_type;
1177 Операция — typedef typename graph_traits< Graph2 >::edge_descriptor edge2_type;
1179 Вызывает BOOST_CONCEPT_ASSERT((BinaryPredicateConcept< EdgeEquivalencePredicate, edge1_type, edge2_type >))
1182 Вызывает BOOST_CONCEPT_ASSERT((BinaryPredicateConcept< VertexEquivalencePredicate, vertex1_type, vertex2_type >))
1186 Вызывает BOOST_CONCEPT_ASSERT((ContainerConcept< VertexOrder1 >))
1187 Операция — typedef typename VertexOrder1::value_type order_value_type;
1188 Вызывает BOOST_STATIC_ASSERT((is_same< vertex1_type, order_value_type >::value))
1189 Вызывает BOOST_ASSERT(num_vertices(graph1) == vertex_order1.size())
1191 Если (num_vertices(graph1) != num_vertices(graph2))
1192   Возвращает false
1194 Объявляет — typename graph_traits< Graph1 >::edges_size_type num_edges1 = num_edges(graph1);
1196 Объявляет — typename graph_traits< Graph2 >::edges_size_type num_edges2 = num_edges(graph2);
1201 Если (is_undirected(graph1))
1202   Обновляет num_edges1 операцией *= с 2
1203 Если (is_undirected(graph2))
1204   Обновляет num_edges2 операцией *= с 2
1205 Если (num_edges1 != num_edges2)
1206   Возвращает false
1208 Объявляет — detail::state< Graph1, Graph2, IndexMap1, IndexMap2, EdgeEquivalencePredicate, VertexEquivalencePredicate, GraphIsoMapCallback, detail::isomorphism > s(graph1, graph2, index_map1, index_map2, edge_comp, vertex_comp);
1213 Возвращает detail::match(graph1, graph2, user_callback, vertex_order1, s)
```

<a id="sym-1664508"></a>

## boost::vf2_graph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1218 · function

```
bool boost::vf2_graph_iso(const Graph1 & graph1,const Graph2 & graph2,GraphIsoMapCallback user_callback)
```

AST · строки 1218–1225

```
1222 Возвращает vf2_graph_iso(graph1, graph2, user_callback, get(vertex_index, graph1), get(vertex_index, graph2), vertex_order_by_mult(graph1), always_equivalent(), always_equivalent())
```

<a id="sym-1664509"></a>

## boost::vf2_graph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1230 · function

```
bool boost::vf2_graph_iso(const Graph1 & graph1,const Graph2 & graph2,GraphIsoMapCallback user_callback,const VertexOrder1 & vertex_order1,const bgl_named_params<Param,Tag,Rest> & params)
```

AST · строки 1230–1245

```
1235 Возвращает vf2_graph_iso(graph1, graph2, user_callback, choose_const_pmap( get_param(params, vertex_index1), graph1, vertex_index), choose_const_pmap( get_param(params, vertex_index2), graph2, vertex_index), vertex_order1, choose_param( get_param(params, edges_equivalent_t()), always_equivalent()), choose_param( get_param(params, vertices_equivalent_t()), always_equivalent()))
```

<a id="sym-1664510"></a>

## boost::verify_vf2_subgraph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1250 · function

```
bool boost::verify_vf2_subgraph_iso(const Graph1 & graph1,const Graph2 & graph2,const CorresponenceMap1To2 f,EdgeEquivalencePredicate edge_comp,VertexEquivalencePredicate vertex_comp)
```

AST · строки 1250–1283

```
1255 Вызывает BOOST_CONCEPT_ASSERT((EdgeListGraphConcept< Graph1 >))
1256 Вызывает BOOST_CONCEPT_ASSERT((AdjacencyMatrixConcept< Graph2 >))
1258 Объявляет — detail::equivalent_edge_exists< Graph2 > edge2_exists;
1260 Вложенное определение — BGL_FORALL_EDGES_T(e1, graph1, Graph1)
1282 Возвращает true
```

<a id="sym-1664511"></a>

## boost::verify_vf2_subgraph_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/vf2_sub_graph_iso.hpp, строка 1287 · function

```
bool boost::verify_vf2_subgraph_iso(const Graph1 & graph1,const Graph2 & graph2,const CorresponenceMap1To2 f)
```

AST · строки 1287–1292

```
1290 Возвращает verify_vf2_subgraph_iso( graph1, graph2, f, always_equivalent(), always_equivalent())
```

<a id="sym-1664512"></a>

## boost::numeric_limits_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 29 · function

```
T boost::numeric_limits_max(T)
```

AST · строки 29–32

```
31 Возвращает (std::numeric_limits< T >::max)()
```

<a id="sym-1664513"></a>

## boost::detail::functor_to_visitor::functor_to_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 66 · function

```
boost::detail::functor_to_visitor::functor_to_visitor(const Visitor & visitor)
```

AST · строки 66–66

```
66 Инициализирует — : Visitor(visitor)
66 Пустое тело функции.
```

<a id="sym-1664514"></a>

## boost::base_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 208 · function

```
void boost::base_visitor::operator ()(T,Graph &)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1664515"></a>

## boost::null_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 214 · function

```
void boost::null_visitor::operator ()(T,Graph &)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1664516"></a>

## boost::detail::invoke_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 223 · function

```
void boost::detail::invoke_dispatch(Visitor & v,T x,Graph & g,mpl::true_)
```

Передаёт управление v с аргументами x, g. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает v(x, g)
```

<a id="sym-1664517"></a>

## boost::detail::invoke_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 229 · function

```
void boost::detail::invoke_dispatch(Visitor &,T,Graph &,mpl::false_)
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-1664518"></a>

## boost::invoke_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 235 · function

```
void boost::invoke_visitors(std::pair<Visitor,Rest> & vlist,T x,Graph & g,Tag tag)
```

AST · строки 235–242

```
238 Операция — typedef typename Visitor::event_filter Category;
239 Операция — typedef typename is_same< Category, Tag >::type IsSameTag;
240 Вызывает detail::invoke_dispatch(vlist.first, x, g, IsSameTag())
241 Вызывает invoke_visitors(vlist.second, x, g, tag)
```

<a id="sym-1664519"></a>

## boost::invoke_visitors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 244 · function

```
void boost::invoke_visitors(Visitor & v,T x,Graph & g,Tag)
```

AST · строки 244–249

```
246 Операция — typedef typename Visitor::event_filter Category;
247 Операция — typedef typename is_same< Category, Tag >::type IsSameTag;
248 Вызывает detail::invoke_dispatch(v, x, g, IsSameTag())
```

<a id="sym-1664520"></a>

## boost::predecessor_recorder::predecessor_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 259 · function

```
boost::predecessor_recorder::predecessor_recorder(PredecessorMap pa)
```

AST · строки 259–259

```
259 Инициализирует — : m_predecessor(pa)
259 Пустое тело функции.
```

<a id="sym-1664521"></a>

## boost::predecessor_recorder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 260 · function

```
void boost::predecessor_recorder::operator ()(Edge e,const Graph & g)
```

AST · строки 260–263

```
262 Вызывает put(m_predecessor, target(e, g), source(e, g))
```

<a id="sym-1664522"></a>

## boost::record_predecessors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 267 · function

```
predecessor_recorder<PredecessorMap,Tag> boost::record_predecessors(PredecessorMap pa,Tag)
```

AST · строки 267–271

```
270 Возвращает predecessor_recorder< PredecessorMap, Tag >(pa)
```

<a id="sym-1664523"></a>

## boost::edge_predecessor_recorder::edge_predecessor_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 281 · function

```
boost::edge_predecessor_recorder::edge_predecessor_recorder(PredEdgeMap pa)
```

AST · строки 281–281

```
281 Инициализирует — : m_predecessor(pa)
281 Пустое тело функции.
```

<a id="sym-1664524"></a>

## boost::edge_predecessor_recorder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 282 · function

```
void boost::edge_predecessor_recorder::operator ()(Edge e,const Graph & g)
```

AST · строки 282–285

```
284 Вызывает put(m_predecessor, target(e, g), e)
```

<a id="sym-1664525"></a>

## boost::record_edge_predecessors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 289 · function

```
edge_predecessor_recorder<PredEdgeMap,Tag> boost::record_edge_predecessors(PredEdgeMap pa,Tag)
```

AST · строки 289–293

```
292 Возвращает edge_predecessor_recorder< PredEdgeMap, Tag >(pa)
```

<a id="sym-1664526"></a>

## boost::distance_recorder::distance_recorder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 303 · function

```
boost::distance_recorder::distance_recorder(DistanceMap pa)
```

AST · строки 303–303

```
303 Инициализирует — : m_distance(pa)
303 Пустое тело функции.
```

<a id="sym-1664527"></a>

## boost::distance_recorder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 304 · function

```
void boost::distance_recorder::operator ()(Edge e,const Graph & g)
```

AST · строки 304–309

```
306 Объявляет — typename graph_traits< Graph >::vertex_descriptor u = source(e, g), v = target(e, g);
308 Вызывает put(m_distance, v, get(m_distance, u) + 1)
```

<a id="sym-1664528"></a>

## boost::record_distances

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 313 · function

```
distance_recorder<DistanceMap,Tag> boost::record_distances(DistanceMap pa,Tag)
```

AST · строки 313–316

```
315 Возвращает distance_recorder< DistanceMap, Tag >(pa)
```

<a id="sym-1664529"></a>

## boost::time_stamper::time_stamper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 325 · function

```
boost::time_stamper::time_stamper(TimeMap pa,TimeT & t)
```

AST · строки 325–325

```
325 Инициализирует — : m_time_pa(pa), m_time(t)
325 Пустое тело функции.
```

<a id="sym-1664530"></a>

## boost::time_stamper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 327 · function

```
void boost::time_stamper::operator ()(Vertex u,const Graph &)
```

Передаёт управление put с аргументами m_time_pa, u, ++m_time. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает put(m_time_pa, u, ++m_time)
```

<a id="sym-1664531"></a>

## boost::stamp_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 335 · function

```
time_stamper<TimeMap,TimeT,Tag> boost::stamp_times(TimeMap pa,TimeT & time_counter,Tag)
```

AST · строки 335–339

```
338 Возвращает time_stamper< TimeMap, TimeT, Tag >(pa, time_counter)
```

<a id="sym-1664532"></a>

## boost::property_writer::property_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 350 · function

```
boost::property_writer::property_writer(PA pa,OutputIterator out)
```

AST · строки 350–350

```
350 Инициализирует — : m_pa(pa), m_out(out)
350 Пустое тело функции.
```

<a id="sym-1664533"></a>

## boost::property_writer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 352 · function

```
void boost::property_writer::operator ()(T x,Graph &)
```

AST · строки 352–355

```
354 Записывает в *m_out++ значение get(m_pa, x)
```

<a id="sym-1664534"></a>

## boost::write_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 360 · function

```
property_writer<PA,OutputIterator,Tag> boost::write_property(PA pa,OutputIterator out,Tag)
```

AST · строки 360–364

```
363 Возвращает property_writer< PA, OutputIterator, Tag >(pa, out)
```

<a id="sym-1664535"></a>

## boost::property_put::property_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 377 · function

```
boost::property_put::property_put(PropertyMap property_map,typename property_traits<PropertyMap>::value_type value)
```

AST · строки 377–381

```
379 Инициализирует — : property_map_(property_map), value_(value)
380 Пустое тело функции.
```

<a id="sym-1664536"></a>

## boost::property_put::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 384 · function

```
void boost::property_put::operator ()(VertexOrEdge v,const Graph &)
```

Передаёт управление put с аргументами property_map_, v, value_. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает put(property_map_, v, value_)
```

<a id="sym-1664537"></a>

## boost::put_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/visitors.hpp, строка 405 · function

```
property_put<PropertyMap,EventTag> boost::put_property(PropertyMap property_map,typename property_traits<PropertyMap>::value_type value,EventTag)
```

AST · строки 405–410

```
409 Возвращает property_put< PropertyMap, EventTag >(property_map, value)
```

<a id="sym-1664538"></a>

## boost::ith_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 28 · function

```
graph_traits<Graph>::vertices_size_type boost::ith_wavefront(typename graph_traits<Graph>::vertex_descriptor i,const Graph & g,VertexIndexMap index)
```

AST · строки 28–60

```
32 Объявляет — typename graph_traits< Graph >::vertex_descriptor v, w;
33 Объявляет — typename graph_traits< Graph >::vertices_size_type b = 1;
34 Объявляет — typename graph_traits< Graph >::out_edge_iterator edge_it2, edge_it2_end;
35 Объявляет — typename graph_traits< Graph >::vertices_size_type index_i = index[i];
36 Объявляет — std::vector< bool > rows_active(num_vertices(g), false);
38 Записывает в rows_active[index_i] значение true
40 Объявляет — typename graph_traits< Graph >::vertex_iterator ui, ui_end;
41 Цикл — for (boost::tie(ui, ui_end) = vertices(g); ui != ui_end; ++ui)
43   Записывает в v значение *ui
44   Если (index[v] <= index_i)
46     Цикл — for (boost::tie(edge_it2, edge_it2_end) = out_edges(v, g); edge_it2 != edge_it2_end; ++edge_it2)
49       Записывает в w значение target(*edge_it2, g)
50       Если ((index[w] >= index_i) && (!rows_active[index[w]]))
52         Операция — b++
53         Записывает в rows_active[index[w]] значение true
59 Возвращает b
```

<a id="sym-1664539"></a>

## boost::ith_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 63 · function

```
graph_traits<Graph>::vertices_size_type boost::ith_wavefront(typename graph_traits<Graph>::vertex_descriptor i,const Graph & g)
```

AST · строки 63–67

```
66 Возвращает ith_wavefront(i, g, get(vertex_index, g))
```

<a id="sym-1664540"></a>

## boost::max_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 70 · function

```
graph_traits<Graph>::vertices_size_type boost::max_wavefront(const Graph & g,VertexIndexMap index)
```

AST с фрагментами · строки 70–80

```
73 Вызывает BOOST_USING_STD_MAX()
74 Объявляет — typename graph_traits< Graph >::vertices_size_type b = 0;
75 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
76 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
77   Обновляет b операцией = max с BOOST_PREVENT_MACRO_SUBSTITUTION( b, ith_wavefront(*i, g, index))
79 Возвращает b
```

<a id="sym-1664541"></a>

## boost::max_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 83 · function

```
graph_traits<Graph>::vertices_size_type boost::max_wavefront(const Graph & g)
```

AST · строки 83–86

```
85 Возвращает max_wavefront(g, get(vertex_index, g))
```

<a id="sym-1664542"></a>

## boost::aver_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 89 · function

```
double boost::aver_wavefront(const Graph & g,VertexIndexMap index)
```

AST · строки 89–98

```
91 Объявляет — double b = 0;
92 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
93 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
94   Обновляет b операцией += с ith_wavefront(*i, g, index)
96 Обновляет b операцией /= с num_vertices(g)
97 Возвращает b
```

<a id="sym-1664543"></a>

## boost::aver_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 100 · function

```
double boost::aver_wavefront(const Graph & g)
```

AST · строки 100–103

```
102 Возвращает aver_wavefront(g, get(vertex_index, g))
```

<a id="sym-1664544"></a>

## boost::rms_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 106 · function

```
double boost::rms_wavefront(const Graph & g,VertexIndexMap index)
```

AST · строки 106–116

```
108 Объявляет — double b = 0;
109 Объявляет — typename graph_traits< Graph >::vertex_iterator i, end;
110 Цикл — for (boost::tie(i, end) = vertices(g); i != end; ++i)
111   Обновляет b операцией += с std::pow(double(ith_wavefront(*i, g, index)), 2.0)
113 Обновляет b операцией /= с num_vertices(g)
115 Возвращает std::sqrt(b)
```

<a id="sym-1664545"></a>

## boost::rms_wavefront

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/wavefront.hpp, строка 118 · function

```
double boost::rms_wavefront(const Graph & g)
```

AST · строки 118–121

```
120 Возвращает rms_wavefront(g, get(vertex_index, g))
```

<a id="sym-1664546"></a>

## boost::write_dimacs_max_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/graph/write_dimacs.hpp, строка 50 · function

```
void boost::write_dimacs_max_flow(const Graph & g,CapacityMap capacity,IndexMap idx,typename graph_traits<Graph>::vertex_descriptor src,typename graph_traits<Graph>::vertex_descriptor sink,std::ostream & out)
```

AST · строки 50–73

```
54 Операция — typedef typename graph_traits< Graph >::edge_iterator edge_iterator;
56 Операция — out << "c DIMACS max-flow file generated from boost::write_dimacs_max_flow" << std::endl
58 Операция — out << "p max " << num_vertices(g) << " " << num_edges(g) << std::endl
61 Операция — out << "n " << get(idx, src) + 1 << " s" << std::endl
62 Операция — ;
63 Операция — out << "n " << get(idx, sink) + 1 << " t" << std::endl
67 Объявляет — edge_iterator ei, e_end;
68 Цикл — for (boost::tie(ei, e_end) = edges(g); ei != e_end; ++ei)
70   Операция — out << "a " << idx[source(*ei, g)] + 1 << " " << idx[target(*ei, g)] + 1 << " " << get(capacity, *ei) << std::endl
```

<a id="sym-1664547"></a>

## boost::hana::accessors_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/accessors.hpp, строка 28 · function

```
decltype(auto) boost::hana::accessors_t::operator ()() const
```

AST · строки 28–34

```
29 Операция — using Accessors = BOOST_HANA_DISPATCH_IF(accessors_impl<S>, hana::Struct<S>::value );
33 Возвращает Accessors::apply()
```

<a id="sym-1664548"></a>

## boost::hana::accessors_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/accessors.hpp, строка 40 · prototype

```
auto boost::hana::accessors_impl::apply(Args &&...)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664549"></a>

## boost::hana::adjust_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust.hpp, строка 25 · function

```
auto boost::hana::adjust_t::operator ()(Xs && xs,Value && value,F && f) const
```

AST · строки 25–39

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Adjust = BOOST_HANA_DISPATCH_IF(adjust_impl<S>, hana::Functor<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Functor<S>::value, "hana::adjust(xs, value, f) requires 'xs' to be a Functor");
36 Возвращает Adjust::apply(static_cast<Xs&&>(xs), static_cast<Value&&>(value), static_cast<F&&>(f))
```

<a id="sym-1664550"></a>

## boost::hana::adjust_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust.hpp, строка 45 · function

```
auto boost::hana::adjust_impl::apply(Xs && xs,Value && value,F && f)
```

AST · строки 45–51

```
46 Возвращает hana::adjust_if( static_cast<Xs&&>(xs), hana::equal.to(static_cast<Value&&>(value)), static_cast<F&&>(f) )
```

<a id="sym-1664551"></a>

## boost::hana::adjust_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 26 · function

```
auto boost::hana::adjust_if_t::operator ()(Xs && xs,Pred const & pred,F const & f) const
```

AST · строки 26–38

```
27 Операция — using S = typename hana::tag_of<Xs>::type;
28 Операция — using AdjustIf = BOOST_HANA_DISPATCH_IF(adjust_if_impl<S>, hana::Functor<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Functor<S>::value, "hana::adjust_if(xs, pred, f) requires 'xs' to be a Functor");
37 Возвращает AdjustIf::apply(static_cast<Xs&&>(xs), pred, f)
```

<a id="sym-1664552"></a>

## boost::hana::detail::apply_if::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 48 · function

```
decltype(auto) boost::hana::detail::apply_if::helper(bool cond,X && x) const
```

AST · строки 48–49

```
49 Возвращает cond ? f(static_cast<X&&>(x)) : static_cast<X&&>(x)
```

<a id="sym-1664553"></a>

## boost::hana::detail::apply_if::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 52 · function

```
decltype(auto) boost::hana::detail::apply_if::helper(hana::true_,X && x) const
```

AST · строки 52–53

```
53 Возвращает f(static_cast<X&&>(x))
```

<a id="sym-1664554"></a>

## boost::hana::detail::apply_if::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 56 · function

```
decltype(auto) boost::hana::detail::apply_if::helper(hana::false_,X && x) const
```

AST · строки 56–57

```
57 Возвращает static_cast<X&&>(x)
```

<a id="sym-1664555"></a>

## boost::hana::detail::apply_if::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 61 · function

```
decltype(auto) boost::hana::detail::apply_if::operator ()(X && x) const
```

AST · строки 61–64

```
62 Объявляет — auto cond = hana::if_(pred(x), hana::true_c, hana::false_c);
63 Возвращает this->helper(cond, static_cast<X&&>(x))
```

<a id="sym-1664556"></a>

## boost::hana::adjust_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/adjust_if.hpp, строка 71 · function

```
auto boost::hana::adjust_if_impl::apply(Xs && xs,Pred const & pred,F const & f)
```

AST · строки 71–74

```
72 Возвращает hana::transform(static_cast<Xs&&>(xs), detail::apply_if<Pred, F>{pred, f})
```

<a id="sym-1664557"></a>

## boost::hana::all_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/all.hpp, строка 25 · function

```
auto boost::hana::all_t::operator ()(Xs && xs) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using All = BOOST_HANA_DISPATCH_IF(all_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::all(xs) requires 'xs' to be a Searchable");
36 Возвращает All::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1664558"></a>

## boost::hana::all_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/all.hpp, строка 43 · function

```
auto boost::hana::all_impl::apply(Xs && xs)
```

AST · строки 43–44

```
44 Возвращает hana::all_of(static_cast<Xs&&>(xs), hana::id)
```

<a id="sym-1664559"></a>

## boost::hana::all_of_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/all_of.hpp, строка 26 · function

```
auto boost::hana::all_of_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 26–38

```
27 Операция — using S = typename hana::tag_of<Xs>::type;
28 Операция — using AllOf = BOOST_HANA_DISPATCH_IF(all_of_impl<S>, hana::Searchable<S>::value );
32 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
33   Операция — static_assert(hana::Searchable<S>::value, "hana::all_of(xs, pred) requires 'xs' to be a Searchable");
37 Возвращает AllOf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664560"></a>

## boost::hana::all_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/all_of.hpp, строка 44 · function

```
auto boost::hana::all_of_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 44–47

```
45 Возвращает hana::not_(hana::any_of(static_cast<Xs&&>(xs), hana::compose(hana::not_, static_cast<Pred&&>(pred))))
```

<a id="sym-1664561"></a>

## boost::hana::and_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/and.hpp, строка 25 · function

```
decltype(auto) boost::hana::and_t::operator ()(X && x,Y && y) const
```

AST · строки 25–37

```
26 Операция — using Bool = typename hana::tag_of<X>::type;
27 Операция — using And = BOOST_HANA_DISPATCH_IF(and_impl<Bool>, hana::Logical<Bool>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Logical<Bool>::value, "hana::and_(x, y) requires 'x' to be a Logical");
36 Возвращает And::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664562"></a>

## boost::hana::and_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/and.hpp, строка 40 · function

```
decltype(auto) boost::hana::and_t::operator ()(X && x,Y &&...y) const
```

AST · строки 40–46

```
41 Возвращает detail::variadic::foldl1( *this, static_cast<X&&>(x), static_cast<Y&&>(y)... )
```

<a id="sym-1664563"></a>

## boost::hana::and_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/and.hpp, строка 52 · function

```
decltype(auto) boost::hana::and_impl::apply(X && x,Y && y)
```

AST · строки 52–54

```
53 Возвращает hana::if_(x, static_cast<Y&&>(y), x)
```

<a id="sym-1664564"></a>

## boost::hana::any_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any.hpp, строка 25 · function

```
auto boost::hana::any_t::operator ()(Xs && xs) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Any = BOOST_HANA_DISPATCH_IF(any_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::any(xs) requires 'xs' to be a Searchable");
36 Возвращает Any::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1664565"></a>

## boost::hana::any_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any.hpp, строка 43 · function

```
auto boost::hana::any_impl::apply(Xs && xs)
```

AST · строки 43–44

```
44 Возвращает hana::any_of(static_cast<Xs&&>(xs), hana::id)
```

<a id="sym-1664566"></a>

## boost::hana::any_of_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 37 · function

```
auto boost::hana::any_of_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 37–49

```
38 Операция — using S = typename hana::tag_of<Xs>::type;
39 Операция — using AnyOf = BOOST_HANA_DISPATCH_IF(any_of_impl<S>, hana::Searchable<S>::value );
43 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
44   Операция — static_assert(hana::Searchable<S>::value, "hana::any_of(xs, pred) requires 'xs' to be a Searchable");
48 Возвращает AnyOf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664567"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 55 · prototype

```
auto boost::hana::any_of_impl::apply(Args &&...)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664568"></a>

## boost::hana::any_of_impl::any_of_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 64 · function

```
auto boost::hana::any_of_impl::any_of_helper::apply(bool prev_cond,Xs && xs,Pred && pred)
```

AST · строки 64–71

```
65 Возвращает prev_cond ? hana::true_c : any_of_impl::any_of_helper<k + 1, Len>::apply( hana::if_(pred(hana::at_c<k>(xs)), hana::true_c, hana::false_c), static_cast<Xs&&>(xs), static_cast<Pred&&>(pred) )
```

<a id="sym-1664569"></a>

## boost::hana::any_of_impl::any_of_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 74 · function

```
auto boost::hana::any_of_impl::any_of_helper::apply(hana::true_,Xs &&,Pred &&)
```

AST · строки 74–75

```
75 Возвращает hana::true_c
```

<a id="sym-1664570"></a>

## boost::hana::any_of_impl::any_of_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 78 · function

```
auto boost::hana::any_of_impl::any_of_helper::apply(hana::false_,Xs && xs,Pred && pred)
```

AST · строки 78–84

```
79 Объявляет — auto cond = hana::if_(pred(hana::at_c<k>(xs)), hana::true_c, hana::false_c);
81 Возвращает any_of_impl::any_of_helper<k + 1, Len>::apply(cond, static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664571"></a>

## boost::hana::any_of_impl::any_of_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 90 · function

```
auto boost::hana::any_of_impl::any_of_helper::apply(Cond cond,Xs &&,Pred &&)
```

AST · строки 90–91

```
91 Возвращает cond
```

<a id="sym-1664572"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 95 · function

```
auto boost::hana::any_of_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 95–100

```
96 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
97 Возвращает any_of_impl::any_of_helper<0, len>::apply(hana::false_c, static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664573"></a>

## boost::hana::any_of_impl::lazy_any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 110 · function

```
auto boost::hana::any_of_impl::lazy_any_of_helper(hana::false_,bool prev_cond,Xs && xs,Pred && pred)
```

AST · строки 110–119

```
111 Объявляет — decltype(auto) tail = hana::drop_front(static_cast<Xs&&>(xs));
112 Объявляет — constexpr bool done = decltype(hana::is_empty(tail))::value;
113 Возвращает prev_cond ? hana::true_c : lazy_any_of_helper(hana::bool_<done>{}, hana::if_(pred(hana::front(xs)), hana::true_{}, hana::false_{}), static_cast<decltype(tail)&&>(tail), static_cast<Pred&&>(pred) )
```

<a id="sym-1664574"></a>

## boost::hana::any_of_impl::lazy_any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 122 · function

```
auto boost::hana::any_of_impl::lazy_any_of_helper(hana::false_,hana::true_,Xs &&,Pred &&)
```

AST · строки 122–123

```
123 Возвращает hana::true_c
```

<a id="sym-1664575"></a>

## boost::hana::any_of_impl::lazy_any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 126 · function

```
auto boost::hana::any_of_impl::lazy_any_of_helper(hana::false_,hana::false_,Xs && xs,Pred && pred)
```

AST · строки 126–133

```
127 Объявляет — constexpr bool done = decltype(hana::is_empty(hana::drop_front(xs)))::value;
128 Возвращает lazy_any_of_helper(hana::bool_c<done>, hana::if_(pred(hana::front(xs)), hana::true_c, hana::false_c), hana::drop_front(static_cast<Xs&&>(xs)), static_cast<Pred&&>(pred) )
```

<a id="sym-1664576"></a>

## boost::hana::any_of_impl::lazy_any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 136 · function

```
auto boost::hana::any_of_impl::lazy_any_of_helper(hana::true_,Cond cond,Xs &&,Pred &&)
```

AST · строки 136–137

```
137 Возвращает cond
```

<a id="sym-1664577"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 140 · function

```
auto boost::hana::any_of_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 140–145

```
141 Объявляет — constexpr bool done = decltype(hana::is_empty(xs))::value;
142 Возвращает lazy_any_of_helper(hana::bool_c<done>, hana::false_c, static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664578"></a>

## boost::hana::any_of_impl::any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 151 · function

```
bool boost::hana::any_of_impl::any_of_helper(bool cond,Xs && xs,Pred && pred)
```

AST · строки 151–157

```
152 Если (cond)
152   Возвращает true
153 Цикл — for (std::size_t i = 1; i < N; ++i)
154   Если (pred(static_cast<Xs&&>(xs)[i]))
155     Возвращает true
156 Возвращает false
```

<a id="sym-1664579"></a>

## boost::hana::any_of_impl::any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 165 · function

```
auto boost::hana::any_of_impl::any_of_helper(hana::true_,Xs &&,Pred &&)
```

AST · строки 165–166

```
166 Возвращает hana::true_c
```

<a id="sym-1664580"></a>

## boost::hana::any_of_impl::any_of_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 170 · function

```
auto boost::hana::any_of_impl::any_of_helper(hana::false_,Xs &&,Pred &&)
```

AST · строки 170–171

```
171 Возвращает hana::false_c
```

<a id="sym-1664581"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 174 · function

```
auto boost::hana::any_of_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 174–179

```
175 Объявляет — auto cond = hana::if_(pred(static_cast<Xs&&>(xs)[0]), hana::true_c, hana::false_c);
177 Возвращает any_of_helper(cond, static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664582"></a>

## boost::hana::any_of_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/any_of.hpp, строка 185 · function

```
decltype(auto) boost::hana::any_of_impl::apply(X const &,Pred && pred)
```

AST · строки 185–188

```
186 Возвращает hana::any_of(hana::accessors<S>(), hana::compose(static_cast<Pred&&>(pred), hana::first))
```

<a id="sym-1664583"></a>

## boost::hana::ap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ap.hpp, строка 30 · prototype

```
auto boost::hana::ap_impl::apply(Args &&...args)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664584"></a>

## boost::hana::ap_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ap.hpp, строка 35 · function

```
decltype(auto) boost::hana::ap_t::operator ()(F && f,X && x) const
```

AST · строки 35–51

```
36 Операция — using Function = typename hana::tag_of<F>::type;
37 Операция — using Value = typename hana::tag_of<X>::type;
38 Операция — using Ap = BOOST_HANA_DISPATCH_IF(ap_impl<Function>, hana::Applicative<Function>::value && hana::Applicative<Value>::value );
42 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
43   Операция — static_assert(hana::Applicative<Function>::value, "hana::ap(f, x) requires 'f' to be an Applicative");
46   Операция — static_assert(hana::Applicative<Value>::value, "hana::ap(f, x) requires 'x' to be an Applicative");
50 Возвращает Ap::apply(static_cast<F&&>(f), static_cast<X&&>(x))
```

<a id="sym-1664585"></a>

## boost::hana::ap_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ap.hpp, строка 54 · function

```
decltype(auto) boost::hana::ap_t::operator ()(F && f,Xs &&...xs) const
```

AST · строки 54–63

```
55 Операция — static_assert(sizeof...(xs) >= 1, "hana::ap must be called with at least two arguments");
58 Возвращает detail::variadic::foldl1( *this, hana::transform(static_cast<F&&>(f), hana::curry<sizeof...(xs)>), static_cast<Xs&&>(xs)... )
```

<a id="sym-1664586"></a>

## boost::hana::ap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ap.hpp, строка 69 · function

```
decltype(auto) boost::hana::ap_impl::apply(F && f,X && x)
```

AST · строки 69–74

```
70 Возвращает hana::chain( static_cast<F&&>(f), hana::partial(hana::transform, static_cast<X&&>(x)) )
```

<a id="sym-1664587"></a>

## boost::hana::append_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/append.hpp, строка 32 · function

```
auto boost::hana::append_t::operator ()(Xs && xs,X && x) const
```

AST · строки 32–44

```
33 Операция — using M = typename hana::tag_of<Xs>::type;
34 Операция — using Append = BOOST_HANA_DISPATCH_IF(append_impl<M>, hana::MonadPlus<M>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::MonadPlus<M>::value, "hana::append(xs, x) requires 'xs' to be a MonadPlus");
43 Возвращает Append::apply(static_cast<Xs&&>(xs), static_cast<X&&>(x))
```

<a id="sym-1664588"></a>

## boost::hana::append_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/append.hpp, строка 50 · function

```
auto boost::hana::append_impl::apply(Xs && xs,X && x)
```

AST · строки 50–53

```
51 Возвращает hana::concat(static_cast<Xs&&>(xs), hana::lift<M>(static_cast<X&&>(x)))
```

<a id="sym-1664589"></a>

## boost::hana::append_impl::append_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/append.hpp, строка 59 · function

```
auto boost::hana::append_impl::append_helper(Xs && xs,X && x,std::index_sequence<i...>)
```

AST · строки 59–63

```
60 Возвращает hana::make<S>( hana::at_c<i>(static_cast<Xs&&>(xs))..., static_cast<X&&>(x) )
```

<a id="sym-1664590"></a>

## boost::hana::append_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/append.hpp, строка 66 · function

```
auto boost::hana::append_impl::apply(Xs && xs,X && x)
```

AST · строки 66–70

```
67 Объявляет — constexpr std::size_t N = decltype(hana::length(xs))::value;
68 Возвращает append_helper(static_cast<Xs&&>(xs), static_cast<X&&>(x), std::make_index_sequence<N>{})
```

<a id="sym-1664591"></a>

## boost::hana::at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at.hpp, строка 27 · function

```
decltype(auto) boost::hana::at_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 27–42

```
28 Операция — using It = typename hana::tag_of<Xs>::type;
29 Операция — using At = BOOST_HANA_DISPATCH_IF(at_impl<It>, hana::Iterable<It>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Iterable<It>::value, "hana::at(xs, n) requires 'xs' to be an Iterable");
37   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::at(xs, n) requires 'n' to be an IntegralConstant");
41 Возвращает At::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1664592"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at.hpp, строка 48 · prototype

```
auto boost::hana::at_impl::apply(Args &&...)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664593"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at.hpp, строка 52 · function

```
decltype(auto) boost::hana::at_c(Xs && xs)
```

AST · строки 52–54

```
53 Возвращает hana::at(static_cast<Xs&&>(xs), hana::size_t<n>{})
```

<a id="sym-1664594"></a>

## boost::hana::at_key_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at_key.hpp, строка 40 · function

```
decltype(auto) boost::hana::at_key_t::operator ()(Xs && xs,Key const & key) const
```

AST · строки 40–52

```
41 Операция — using S = typename hana::tag_of<Xs>::type;
42 Операция — using AtKey = BOOST_HANA_DISPATCH_IF(at_key_impl<S>, hana::Searchable<S>::value );
46 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
47   Операция — static_assert(hana::Searchable<S>::value, "hana::at_key(xs, key) requires 'xs' to be Searchable");
51 Возвращает AtKey::apply(static_cast<Xs&&>(xs), key)
```

<a id="sym-1664595"></a>

## boost::hana::at_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at_key.hpp, строка 58 · function

```
auto boost::hana::at_key_impl::apply(Xs && xs,Key const & key)
```

AST · строки 58–60

```
59 Возвращает hana::find(static_cast<Xs&&>(xs), key).value()
```

<a id="sym-1664596"></a>

## boost::hana::at_key_detail::equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at_key.hpp, строка 68 · function

```
auto boost::hana::at_key_detail::equal_to::operator ()(U const & u) const
```

Возвращает результат hana::equal с аргументами t, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает hana::equal(t, u)
```

<a id="sym-1664597"></a>

## boost::hana::at_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at_key.hpp, строка 77 · function

```
decltype(auto) boost::hana::at_key_impl::apply(Xs && xs,Key const & key)
```

AST · строки 77–82

```
78 Операция — using Result = decltype(hana::index_if( static_cast<Xs&&>(xs), at_key_detail::equal_to<Key>{key}));
81 Возвращает hana::at(static_cast<Xs&&>(xs), Result{}.value())
```

<a id="sym-1664598"></a>

## boost::hana::at_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/at_key.hpp, строка 88 · function

```
decltype(auto) boost::hana::at_key_impl::apply(X && x,Key const & key)
```

AST · строки 88–93

```
89 Объявляет — auto accessor = hana::second(*hana::find_if(hana::accessors<S>(), hana::equal.to(key) ^hana::on^ hana::first ));
92 Возвращает accessor(static_cast<X&&>(x))
```

<a id="sym-1664599"></a>

## boost::hana::back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/back.hpp, строка 27 · function

```
decltype(auto) boost::hana::back_t::operator ()(Xs && xs) const
```

AST · строки 27–39

```
28 Операция — using It = typename hana::tag_of<Xs>::type;
29 Операция — using Back = BOOST_HANA_DISPATCH_IF(back_impl<It>, hana::Iterable<It>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Iterable<It>::value, "hana::back(xs) requires 'xs' to be an Iterable");
38 Возвращает Back::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1664600"></a>

## boost::hana::back_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/back.hpp, строка 45 · function

```
decltype(auto) boost::hana::back_impl::apply(Xs && xs)
```

AST · строки 45–49

```
46 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
47 Операция — static_assert(len > 0, "hana::back(xs) requires 'xs' to be non-empty");
48 Возвращает hana::at_c<len - 1>(static_cast<Xs&&>(xs))
```

<a id="sym-1664601"></a>

## boost::hana::detail::basic_tuple_impl::basic_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 61 · prototype

```
boost::hana::detail::basic_tuple_impl::basic_tuple_impl()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1664602"></a>

## boost::hana::detail::basic_tuple_impl::basic_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 64 · function

```
boost::hana::detail::basic_tuple_impl::basic_tuple_impl(detail::from_other,Other && other)
```

AST · строки 64–66

```
65 Инициализирует — : detail::ebo<bti<n>, Xn>(detail::ebo_get<bti<n>>(static_cast<Other&&>(other)))...
66 Пустое тело функции.
```

<a id="sym-1664603"></a>

## boost::hana::detail::basic_tuple_impl::basic_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 69 · function

```
boost::hana::detail::basic_tuple_impl::basic_tuple_impl(Yn &&...yn)
```

AST · строки 69–71

```
70 Инициализирует — : detail::ebo<bti<n>, Xn>(static_cast<Yn&&>(yn))...
71 Пустое тело функции.
```

<a id="sym-1664604"></a>

## boost::hana::basic_tuple::basic_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 85 · prototype

```
boost::hana::basic_tuple::basic_tuple()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1664605"></a>

## boost::hana::basic_tuple::basic_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 91 · function

```
boost::hana::basic_tuple::basic_tuple(Other && other)
```

AST · строки 91–93

```
92 Инициализирует — : Base(detail::from_other{}, static_cast<Other&&>(other))
93 Пустое тело функции.
```

<a id="sym-1664606"></a>

## boost::hana::basic_tuple::basic_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 96 · function

```
boost::hana::basic_tuple::basic_tuple(Yn &&...yn)
```

AST · строки 96–98

```
97 Инициализирует — : Base(static_cast<Yn&&>(yn)...)
98 Пустое тело функции.
```

<a id="sym-1664607"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 114 · function

```
decltype(auto) boost::hana::unpack_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> const & xs,F && f)
```

AST · строки 114–120

```
115 Возвращает static_cast<F&&>(f)( detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn> const&>(xs) )... )
```

<a id="sym-1664608"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 124 · function

```
decltype(auto) boost::hana::unpack_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> & xs,F && f)
```

AST · строки 124–130

```
125 Возвращает static_cast<F&&>(f)( detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn>&>(xs) )... )
```

<a id="sym-1664609"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 134 · function

```
decltype(auto) boost::hana::unpack_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> && xs,F && f)
```

AST · строки 134–140

```
135 Возвращает static_cast<F&&>(f)( detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn>&&>(xs) )... )
```

<a id="sym-1664610"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 150 · function

```
auto boost::hana::transform_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> const & xs,F const & f)
```

AST · строки 150–156

```
151 Возвращает hana::make_basic_tuple( f(detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn> const&>(xs) ))... )
```

<a id="sym-1664611"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 160 · function

```
auto boost::hana::transform_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> & xs,F const & f)
```

AST · строки 160–166

```
161 Возвращает hana::make_basic_tuple( f(detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn>&>(xs) ))... )
```

<a id="sym-1664612"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 170 · function

```
auto boost::hana::transform_impl::apply(detail::basic_tuple_impl<std::index_sequence<i...>,Xn...> && xs,F const & f)
```

AST · строки 170–176

```
171 Возвращает hana::make_basic_tuple( f(detail::ebo_get<detail::bti<i>>( static_cast<detail::ebo<detail::bti<i>, Xn>&&>(xs) ))... )
```

<a id="sym-1664613"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 185 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 185–188

```
186 Объявляет — constexpr std::size_t index = N::value;
187 Возвращает detail::ebo_get<detail::bti<index>>(static_cast<Xs&&>(xs))
```

<a id="sym-1664614"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 194 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 194–198

```
195 Возвращает hana::make_basic_tuple( detail::ebo_get<detail::bti<i+N>>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1664615"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 201 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 201–206

```
202 Объявляет — constexpr std::size_t len = detail::decay<Xs>::type::size_;
203 Возвращает drop_front_helper<N::value>(static_cast<Xs&&>(xs), std::make_index_sequence< (N::value < len) ? len - N::value : 0 >{})
```

<a id="sym-1664616"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 213 · function

```
hana::bool_<sizeof...(Xs)==0> boost::hana::is_empty_impl::apply(basic_tuple<Xs...> const &)
```

AST · строки 213–214

```
214 Возвращает {}
```

<a id="sym-1664617"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 219 · function

```
decltype(auto) boost::hana::at_c(basic_tuple<Xs...> const & xs)
```

AST · строки 219–221

```
220 Возвращает detail::ebo_get<detail::bti<n>>(xs)
```

<a id="sym-1664618"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 224 · function

```
decltype(auto) boost::hana::at_c(basic_tuple<Xs...> & xs)
```

AST · строки 224–226

```
225 Возвращает detail::ebo_get<detail::bti<n>>(xs)
```

<a id="sym-1664619"></a>

## boost::hana::at_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 229 · function

```
decltype(auto) boost::hana::at_c(basic_tuple<Xs...> && xs)
```

AST · строки 229–231

```
230 Возвращает detail::ebo_get<detail::bti<n>>(static_cast<basic_tuple<Xs...>&&>(xs))
```

<a id="sym-1664620"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 245 · function

```
basic_tuple<typename detail::decay<Xn>::type...> boost::hana::make_impl::apply(Xn &&...xn)
```

AST · строки 245–249

```
246 Возвращает basic_tuple<typename detail::decay<Xn>::type...>{ static_cast<Xn&&>(xn)... }
```

<a id="sym-1664621"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/basic_tuple.hpp, строка 258 · function

```
auto boost::hana::length_impl::apply(basic_tuple<Xn...> const &)
```

AST · строки 258–260

```
259 Возвращает hana::size_t<sizeof...(Xn)>{}
```

<a id="sym-1664622"></a>

## boost::hana::ic_detail::go::with_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 48 · function

```
void boost::hana::ic_detail::go::with_index(F && f)
```

AST · строки 48–49

```
49 Операция — (void)swallow{T{}, ((void)f(integral_constant<T, i>{}), i)...}
```

<a id="sym-1664623"></a>

## boost::hana::ic_detail::go::without_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 52 · function

```
void boost::hana::ic_detail::go::without_index(F && f)
```

AST · строки 52–53

```
53 Операция — (void)swallow{T{}, ((void)f(), i)...}
```

<a id="sym-1664624"></a>

## boost::hana::ic_detail::with_index_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 58 · function

```
void boost::hana::ic_detail::with_index_t::operator ()(F && f) const
```

AST · строки 58–59

```
59 Вызывает go<T, ((void)sizeof(&f), v)>::with_index(static_cast<F&&>(f))
```

<a id="sym-1664625"></a>

## boost::hana::ic_detail::times_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 63 · function

```
void boost::hana::ic_detail::times_t::operator ()(F && f) const
```

AST · строки 63–64

```
64 Вызывает go<T, ((void)sizeof(&f), v)>::without_index(static_cast<F&&>(f))
```

<a id="sym-1664626"></a>

## boost::hana::ic_detail::to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 137 · function

```
int boost::hana::ic_detail::to_int(char c)
```

AST · строки 137–151

```
138 Объявляет — int result = 0;
140 Если (c >= 'A' && c <= 'F')
141   Записывает в result значение static_cast<int>(c) - static_cast<int>('A') + 10
143 Иначе
143   Если (c >= 'a' && c <= 'f')
144     Записывает в result значение static_cast<int>(c) - static_cast<int>('a') + 10
146   Иначе
147     Записывает в result значение static_cast<int>(c) - static_cast<int>('0')
150 Возвращает result
```

<a id="sym-1664627"></a>

## boost::hana::ic_detail::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 154 · function

```
long long boost::hana::ic_detail::parse(const char (& arr)[N])
```

AST · строки 154–193

```
155 Объявляет — long long base = 10;
156 Объявляет — std::size_t offset = 0;
158 Если (N > 2)
159   Объявляет — bool starts_with_zero = arr[0] == '0';
160   Объявляет — bool is_hex = starts_with_zero && (arr[1] == 'x' || arr[1] == 'X');
162   Объявляет — bool is_binary = starts_with_zero && arr[1] == 'b';
164   Если (is_hex)
166     Записывает в base значение 16
167     Записывает в offset значение 2
169   Иначе
169     Если (is_binary)
171       Записывает в base значение 2
172       Записывает в offset значение 2
174     Иначе
174       Если (starts_with_zero)
176         Записывает в base значение 8
177         Записывает в offset значение 1
181 Объявляет — long long number = 0;
182 Объявляет — long long multiplier = 1;
184 Цикл — for (std::size_t i = 0; i < N - offset; ++i)
185   Объявляет — char c = arr[N - 1 - i];
186   Если (c != '\'')
187     Обновляет number операцией += с to_int(c) * multiplier
188     Обновляет multiplier операцией *= с base
192 Возвращает number
```

<a id="sym-1664628"></a>

## boost::hana::literals::operator ""_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 198 · function

```
auto boost::hana::literals::operator ""_c()
```

AST · строки 198–200

```
199 Возвращает hana::llong<ic_detail::parse<sizeof...(c)>({c...})>{}
```

<a id="sym-1664629"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 216 · function

```
auto boost::hana::to_impl::apply(N const &)
```

AST · строки 216–217

```
217 Возвращает integral_constant<T, N::value>{}
```

<a id="sym-1664630"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 227 · function

```
decltype(auto) boost::hana::eval_if_impl::apply(Cond const &,Then && t,Else && e)
```

AST · строки 227–232

```
228 Объявляет — constexpr bool cond = static_cast<bool>(Cond::value);
229 Возвращает eval_if_impl::apply(hana::bool_<cond>{}, static_cast<Then&&>(t), static_cast<Else&&>(e))
```

<a id="sym-1664631"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 236 · function

```
decltype(auto) boost::hana::eval_if_impl::apply(hana::true_ const &,Then && t,Else &&)
```

AST · строки 236–237

```
237 Возвращает hana::eval(static_cast<Then&&>(t))
```

<a id="sym-1664632"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 241 · function

```
decltype(auto) boost::hana::eval_if_impl::apply(hana::false_ const &,Then &&,Else && e)
```

AST · строки 241–242

```
242 Возвращает hana::eval(static_cast<Else&&>(e))
```

<a id="sym-1664633"></a>

## boost::hana::if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 249 · function

```
decltype(auto) boost::hana::if_impl::apply(Cond const &,Then && t,Else && e)
```

AST · строки 249–254

```
250 Объявляет — constexpr bool cond = static_cast<bool>(Cond::value);
251 Возвращает if_impl::apply(hana::bool_<cond>{}, static_cast<Then&&>(t), static_cast<Else&&>(e))
```

<a id="sym-1664634"></a>

## boost::hana::if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 262 · function

```
auto boost::hana::if_impl::apply(hana::true_ const &,Then && t,Else &&)
```

AST · строки 262–263

```
263 Возвращает static_cast<Then&&>(t)
```

<a id="sym-1664635"></a>

## boost::hana::if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/bool.hpp, строка 267 · function

```
auto boost::hana::if_impl::apply(hana::false_ const &,Then &&,Else && e)
```

AST · строки 267–268

```
268 Возвращает static_cast<Else&&>(e)
```

<a id="sym-1664636"></a>

## boost::hana::cartesian_product_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 32 · function

```
auto boost::hana::cartesian_product_t::operator ()(Xs && xs) const
```

AST · строки 32–45

```
33 Операция — using S = typename hana::tag_of<Xs>::type;
34 Операция — using CartesianProduct = BOOST_HANA_DISPATCH_IF( cartesian_product_impl<S>, hana::Sequence<S>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::Sequence<S>::value, "hana::cartesian_product(xs) requires 'xs' to be a Sequence");
44 Возвращает CartesianProduct::apply(static_cast<Xs&&>(xs))
```

<a id="sym-1664637"></a>

## boost::hana::detail::cartesian_product_indices::total_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 51 · function

```
std::size_t boost::hana::detail::cartesian_product_indices::total_length()
```

AST · строки 51–57

```
52 Объявляет — std::size_t lengths[sizeof...(Lengths)] = {Lengths...};
53 Объявляет — std::size_t r = 1;
54 Перебор — for (std::size_t len: lengths)
55   Обновляет r операцией *= с len
56 Возвращает r
```

<a id="sym-1664638"></a>

## boost::hana::detail::cartesian_product_indices::indices_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 61 · function

```
auto boost::hana::detail::cartesian_product_indices::indices_of(std::size_t i)
```

AST · строки 61–70

```
62 Объявляет — constexpr std::size_t lengths[sizeof...(Lengths)] = {Lengths...};
63 Объявляет — constexpr std::size_t n = sizeof...(Lengths);
64 Объявляет — detail::array<std::size_t, n> result{};
65 Цикл — for (std::size_t j = n; j--;)
66   Записывает в result[j] значение i % lengths[j]
67   Обновляет i операцией /= с lengths[j]
69 Возвращает result
```

<a id="sym-1664639"></a>

## boost::hana::detail::cartesian_product_indices::product_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 74 · function

```
auto boost::hana::detail::cartesian_product_indices::product_element(std::index_sequence<k...>,Xs &&...xs)
```

AST · строки 74–77

```
75 Объявляет — constexpr auto indices = indices_of(n);
76 Возвращает hana::make<S>(hana::at_c<indices[k]>(xs)...)
```

<a id="sym-1664640"></a>

## boost::hana::detail::cartesian_product_indices::create_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 81 · function

```
auto boost::hana::detail::cartesian_product_indices::create_product(std::index_sequence<n...>,Xs &&...xs)
```

AST · строки 81–85

```
82 Возвращает hana::make<S>(product_element<S, n>( std::make_index_sequence<sizeof...(Xs)>{}, xs... )...)
```

<a id="sym-1664641"></a>

## boost::hana::cartesian_product_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 93 · function

```
auto boost::hana::cartesian_product_impl::apply(Xs && xs)
```

AST · строки 93–95

```
94 Возвращает hana::unpack(static_cast<Xs&&>(xs), cartesian_product_impl{})
```

<a id="sym-1664642"></a>

## boost::hana::cartesian_product_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 98 · function

```
auto boost::hana::cartesian_product_impl::operator ()(Xs &&...xs) const
```

AST · строки 98–105

```
99 Операция — using indices = detail::cartesian_product_indices< decltype(hana::length(xs))::value... >;
102 Возвращает indices::template create_product<S>( std::make_index_sequence<indices::length>{}, static_cast<Xs&&>(xs)...)
```

<a id="sym-1664643"></a>

## boost::hana::cartesian_product_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cartesian_product.hpp, строка 107 · function

```
auto boost::hana::cartesian_product_impl::operator ()() const
```

AST · строки 107–109

```
108 Возвращает hana::make<S>()
```

<a id="sym-1664644"></a>

## boost::hana::chain_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/chain.hpp, строка 25 · function

```
decltype(auto) boost::hana::chain_t::operator ()(Xs && xs,F && f) const
```

AST · строки 25–37

```
26 Операция — using M = typename hana::tag_of<Xs>::type;
27 Операция — using Chain = BOOST_HANA_DISPATCH_IF(chain_impl<M>, hana::Monad<M>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Monad<M>::value, "hana::chain(xs, f) requires 'xs' to be a Monad");
36 Возвращает Chain::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1664645"></a>

## boost::hana::chain_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/chain.hpp, строка 43 · function

```
auto boost::hana::chain_impl::apply(Xs && xs,F && f)
```

AST · строки 43–46

```
44 Возвращает hana::flatten(hana::transform(static_cast<Xs&&>(xs), static_cast<F&&>(f)))
```

<a id="sym-1664646"></a>

## boost::hana::detail::equal_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/comparing.hpp, строка 27 · function

```
auto boost::hana::detail::equal_by::operator ()(X && x,Y && y) const
```

AST · строки 27–28

```
28 Возвращает hana::equal(f(static_cast<X&&>(x)), f(static_cast<Y&&>(y)))
```

<a id="sym-1664647"></a>

## boost::hana::detail::equal_by::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/comparing.hpp, строка 31 · function

```
auto boost::hana::detail::equal_by::operator ()(X && x,Y && y)
```

AST · строки 31–32

```
32 Возвращает hana::equal(f(static_cast<X&&>(x)), f(static_cast<Y&&>(y)))
```

<a id="sym-1664648"></a>

## boost::hana::comparing_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/comparing.hpp, строка 38 · function

```
auto boost::hana::comparing_t::operator ()(F && f) const
```

AST · строки 38–40

```
39 Возвращает detail::equal_by<typename detail::decay<F>::type>{static_cast<F&&>(f)}
```

<a id="sym-1664649"></a>

## boost::hana::concat_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/concat.hpp, строка 31 · function

```
auto boost::hana::concat_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 31–47

```
32 Операция — using M = typename hana::tag_of<Xs>::type;
33 Операция — using Concat = BOOST_HANA_DISPATCH_IF(concat_impl<M>, hana::MonadPlus<M>::value && std::is_same<typename hana::tag_of<Ys>::type, M>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(std::is_same<typename hana::tag_of<Ys>::type, M>::value, "hana::concat(xs, ys) requires 'xs' and 'ys' to have the same tag");
42   Операция — static_assert(hana::MonadPlus<M>::value, "hana::concat(xs, ys) requires 'xs' and 'ys' to be MonadPlus");
46 Возвращает Concat::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1664650"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/concat.hpp, строка 53 · prototype

```
auto boost::hana::concat_impl::apply(Args &&...)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664651"></a>

## boost::hana::concat_impl::concat_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/concat.hpp, строка 60 · function

```
auto boost::hana::concat_impl::concat_helper(Xs && xs,Ys && ys,std::index_sequence<xi...>,std::index_sequence<yi...>)
```

AST · строки 60–67

```
63 Возвращает hana::make<S>( hana::at_c<xi>(static_cast<Xs&&>(xs))..., hana::at_c<yi>(static_cast<Ys&&>(ys))... )
```

<a id="sym-1664652"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/concat.hpp, строка 70 · function

```
auto boost::hana::concat_impl::apply(Xs && xs,Ys && ys)
```

AST · строки 70–76

```
71 Объявляет — constexpr std::size_t xi = decltype(hana::length(xs))::value;
72 Объявляет — constexpr std::size_t yi = decltype(hana::length(ys))::value;
73 Возвращает concat_helper(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys), std::make_index_sequence<xi>{}, std::make_index_sequence<yi>{})
```

<a id="sym-1664653"></a>

## boost::hana::contains_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/contains.hpp, строка 25 · function

```
auto boost::hana::contains_t::operator ()(Xs && xs,Key && key) const
```

AST · строки 25–38

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Contains = BOOST_HANA_DISPATCH_IF(contains_impl<S>, hana::Searchable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Searchable<S>::value, "hana::contains(xs, key) requires 'xs' to be a Searchable");
36 Возвращает Contains::apply(static_cast<Xs&&>(xs), static_cast<Key&&>(key))
```

<a id="sym-1664654"></a>

## boost::hana::contains_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/contains.hpp, строка 44 · function

```
auto boost::hana::contains_impl::apply(Xs && xs,X && x)
```

AST · строки 44–47

```
45 Возвращает hana::any_of(static_cast<Xs&&>(xs), hana::equal.to(static_cast<X&&>(x)))
```

<a id="sym-1664655"></a>

## boost::hana::is_a_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/is_a.hpp, строка 36 · function

```
auto boost::hana::is_a_t::operator ()(T const &) const
```

AST · строки 36–37

```
37 Возвращает hana::is_a<DataType, T>
```

<a id="sym-1664656"></a>

## boost::hana::make_impl::make_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/make.hpp, строка 29 · function

```
decltype(Datatype (static_cast<X &&> (x)...)) boost::hana::make_impl::make_helper(int,X &&...x)
```

AST · строки 29–31

```
31 Возвращает Datatype(static_cast<X&&>(x)...)
```

<a id="sym-1664657"></a>

## boost::hana::make_impl::make_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/make.hpp, строка 34 · function

```
auto boost::hana::make_impl::make_helper(long,X &&...)
```

AST · строки 34–37

```
35 Операция — static_assert(((void) sizeof...(X), false), "there exists no constructor for the given data type");
```

<a id="sym-1664658"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/make.hpp, строка 40 · function

```
decltype(auto) boost::hana::make_impl::apply(X &&...x)
```

AST · строки 40–41

```
41 Возвращает make_helper(int{}, static_cast<X&&>(x)...)
```

<a id="sym-1664659"></a>

## boost::hana::convert_detail::maybe_static_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 45 · function

```
auto boost::hana::convert_detail::maybe_static_cast::apply(X const &)
```

AST · строки 45–48

```
46 Операция — static_assert(detail::wrong<to_impl<To, From>, X>{}, "no conversion is available between the provided types");
```

<a id="sym-1664660"></a>

## boost::hana::convert_detail::maybe_static_cast::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 56 · function

```
To boost::hana::convert_detail::maybe_static_cast::apply(X && x)
```

AST · строки 56–57

```
57 Возвращает static_cast<To>(static_cast<X&&>(x))
```

<a id="sym-1664661"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 69 · function

```
X boost::hana::to_impl::apply(X && x)
```

AST · строки 69–70

```
70 Возвращает static_cast<X&&>(x)
```

<a id="sym-1664662"></a>

## boost::hana::to_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 76 · function

```
decltype(auto) boost::hana::to_t::operator ()(X && x) const
```

AST · строки 76–79

```
77 Операция — using From = typename hana::tag_of<X>::type;
78 Возвращает to_impl<To, From>::apply(static_cast<X&&>(x))
```

<a id="sym-1664663"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 87 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(long double,double)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664664"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 88 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(long double,float)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664665"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 89 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(double,float)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664666"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 91 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long long,signed long)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664667"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 92 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long long,signed int)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664668"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 93 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long long,signed short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664669"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 94 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long long,signed char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664670"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 95 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long,signed int)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664671"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 96 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long,signed short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664672"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 97 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed long,signed char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664673"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 98 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed int,signed short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664674"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 99 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed int,signed char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664675"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 100 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(signed short,signed char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664676"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 102 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long long,unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664677"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 103 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long long,unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664678"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 104 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long long,unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664679"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 105 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long long,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664680"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 106 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long,unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664681"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 107 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long,unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664682"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 108 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned long,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664683"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 109 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned int,unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664684"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 110 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned int,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664685"></a>

## boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 111 · prototype

```
boost::hana::BOOST_HANA_DEFINE_EMBEDDING_IMPL(unsigned short,unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-80)

<a id="sym-1664686"></a>

## boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 136 · prototype

```
boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL(long long)
```

[Одноимённые определения макроса](macros.md#macro-79)

<a id="sym-1664687"></a>

## boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 137 · prototype

```
boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL(long)
```

[Одноимённые определения макроса](macros.md#macro-79)

<a id="sym-1664688"></a>

## boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 138 · prototype

```
boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL(int)
```

[Одноимённые определения макроса](macros.md#macro-79)

<a id="sym-1664689"></a>

## boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 139 · prototype

```
boost::hana::BOOST_HANA_DEFINE_CHAR_EMBEDDING_IMPL(short)
```

[Одноимённые определения макроса](macros.md#macro-79)

<a id="sym-1664690"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 144 · function

```
T * boost::hana::to_impl::apply(decltype(nullptr) )
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 144–144

```
144 Возвращает nullptr
```

<a id="sym-1664691"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 178 · function

```
decltype(auto) boost::hana::to_impl::apply(X const &)
```

AST · строки 178–179

```
179 Возвращает hana::to<To>(hana::value<X>())
```

<a id="sym-1664692"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/core/to.hpp, строка 191 · function

```
decltype(auto) boost::hana::to_impl::apply(Xs && xs)
```

AST · строки 191–192

```
192 Возвращает hana::unpack(static_cast<Xs&&>(xs), hana::make<S>)
```

<a id="sym-1664693"></a>

## boost::hana::count_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count.hpp, строка 25 · function

```
auto boost::hana::count_t::operator ()(Xs && xs,Value && value) const
```

AST · строки 25–37

```
26 Операция — using S = typename hana::tag_of<Xs>::type;
27 Операция — using Count = BOOST_HANA_DISPATCH_IF(count_impl<S>, hana::Foldable<S>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Foldable<S>::value, "hana::count(xs, value) requires 'xs' to be Foldable");
36 Возвращает Count::apply(static_cast<Xs&&>(xs), static_cast<Value&&>(value))
```

<a id="sym-1664694"></a>

## boost::hana::count_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count.hpp, строка 43 · function

```
auto boost::hana::count_impl::apply(Xs && xs,Value && value)
```

AST · строки 43–46

```
44 Возвращает hana::count_if(static_cast<Xs&&>(xs), hana::equal.to(static_cast<Value&&>(value)))
```

<a id="sym-1664695"></a>

## boost::hana::count_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count_if.hpp, строка 31 · function

```
auto boost::hana::count_if_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 31–44

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using CountIf = BOOST_HANA_DISPATCH_IF(count_if_impl<S>, hana::Foldable<S>::value );
37 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
38   Операция — static_assert(hana::Foldable<S>::value, "hana::count_if(xs, pred) requires 'xs' to be Foldable");
42 Возвращает CountIf::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664696"></a>

## boost::hana::detail::count_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count_if.hpp, строка 56 · function

```
auto boost::hana::detail::count_pred::operator ()(Xs &&...xs) const
```

AST · строки 56–64

```
57 Объявляет — constexpr bool results[] = {false, // <-- avoid empty array static_cast<bool>(hana::value<decltype((*pred)(static_cast<Xs&&>(xs)))>())... };
60 Объявляет — constexpr std::size_t total = detail::count( results, results + sizeof(results), true );
63 Возвращает hana::size_c<total>
```

<a id="sym-1664697"></a>

## boost::hana::detail::count_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count_if.hpp, строка 71 · function

```
auto boost::hana::detail::count_pred::operator ()(Xs &&...xs) const
```

AST · строки 71–76

```
72 Объявляет — std::size_t total = 0;
73 Операция — using Swallow = std::size_t[];
74 Операция — (void)Swallow{0, ((*pred)(static_cast<Xs&&>(xs)) ? ++total : 0)...}
75 Возвращает total
```

<a id="sym-1664698"></a>

## boost::hana::count_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/count_if.hpp, строка 83 · function

```
decltype(auto) boost::hana::count_if_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 83–88

```
85 Возвращает hana::unpack(static_cast<Xs&&>(xs), detail::count_pred<decltype(&pred)>{&pred} )
```

<a id="sym-1664699"></a>

## boost::hana::cycle_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 34 · function

```
auto boost::hana::cycle_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 34–52

```
35 Операция — using M = typename hana::tag_of<Xs>::type;
36 Операция — using Cycle = BOOST_HANA_DISPATCH_IF(cycle_impl<M>, hana::MonadPlus<M>::value );
40 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
41   Операция — static_assert(hana::MonadPlus<M>::value, "hana::cycle(xs, n) requires 'xs' to be a MonadPlus");
44   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::cycle(xs, n) requires 'n' to be an IntegralConstant");
48 Операция — static_assert(N::value >= 0, "hana::cycle(xs, n) requires 'n' to be non-negative");
51 Возвращает Cycle::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1664700"></a>

## boost::hana::detail::cycle_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 62 · function

```
auto boost::hana::detail::cycle_helper::apply(Xs const &)
```

AST · строки 62–63

```
63 Возвращает hana::empty<M>()
```

<a id="sym-1664701"></a>

## boost::hana::detail::cycle_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 69 · function

```
auto boost::hana::detail::cycle_helper::apply(Xs const & xs)
```

AST · строки 69–70

```
70 Возвращает cycle_helper<M, n/2>::apply(hana::concat(xs, xs))
```

<a id="sym-1664702"></a>

## boost::hana::detail::cycle_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 76 · function

```
auto boost::hana::detail::cycle_helper::apply(Xs const & xs)
```

AST · строки 76–77

```
77 Возвращает hana::concat(xs, cycle_helper<M, n-1>::apply(xs))
```

<a id="sym-1664703"></a>

## boost::hana::cycle_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 84 · function

```
auto boost::hana::cycle_impl::apply(Xs const & xs,N const &)
```

AST · строки 84–87

```
85 Объявляет — constexpr std::size_t n = N::value;
86 Возвращает detail::cycle_helper<M, n>::apply(xs)
```

<a id="sym-1664704"></a>

## boost::hana::detail::cycle_indices::compute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 93 · function

```
auto boost::hana::detail::cycle_indices::compute_value()
```

AST · строки 93–101

```
94 Объявляет — detail::array<std::size_t, N * Len> indices{};
97 Объявляет — std::size_t len = Len;
98 Цикл — for (std::size_t i = 0; i < N * Len; ++i)
99   Записывает в indices[i] значение i % len
100 Возвращает indices
```

<a id="sym-1664705"></a>

## boost::hana::cycle_impl::cycle_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 110 · function

```
auto boost::hana::cycle_impl::cycle_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 110–114

```
111 Объявляет — constexpr auto indices = Indices::value;
112 Операция — (void)indices
113 Возвращает hana::make<S>(hana::at_c<indices[i]>(xs)...)
```

<a id="sym-1664706"></a>

## boost::hana::cycle_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/cycle.hpp, строка 117 · function

```
auto boost::hana::cycle_impl::apply(Xs && xs,N const &)
```

AST · строки 117–123

```
118 Объявляет — constexpr std::size_t n = N::value;
119 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
120 Операция — using Indices = detail::cycle_indices<n, len>;
121 Возвращает cycle_helper<Indices>(static_cast<Xs&&>(xs), std::make_index_sequence<n * len>{})
```

<a id="sym-1664707"></a>

## boost::hana::detail::constexpr_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 25 · function

```
void boost::hana::detail::constexpr_swap(T & x,T & y)
```

AST · строки 25–29

```
26 Объявляет — auto tmp = x;
27 Записывает в x значение y
28 Записывает в y значение std::move(tmp)
```

<a id="sym-1664708"></a>

## boost::hana::detail::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 32 · function

```
void boost::hana::detail::reverse(BidirIter first,BidirIter last)
```

AST · строки 32–39

```
33 Цикл с условием — while (first != last)
34   Если (first == --last)
35     Выходит из ближайшего цикла или switch — break;
36   Вызывает detail::constexpr_swap(*first, *last)
37   Операция — ++first
```

<a id="sym-1664709"></a>

## boost::hana::detail::next_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 42 · function

```
bool boost::hana::detail::next_permutation(BidirIter first,BidirIter last,BinaryPred pred)
```

AST · строки 42–63

```
45 Объявляет — BidirIter i = last;
46 Если (first == last || first == --i)
47   Возвращает false
48 Цикл с условием — while (true)
49   Объявляет — BidirIter ip1 = i;
50   Если (pred(*--i, *ip1))
51     Объявляет — BidirIter j = last;
52     Цикл с условием — while (!pred(*i, *--j))
53       Операция — ;
54     Вызывает detail::constexpr_swap(*i, *j)
55     Вызывает detail::reverse(ip1, last)
56     Возвращает true
58   Если (i == first)
59     Вызывает detail::reverse(first, last)
60     Возвращает false
```

<a id="sym-1664710"></a>

## boost::hana::detail::next_permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 66 · function

```
bool boost::hana::detail::next_permutation(BidirIter first,BidirIter last)
```

Возвращает результат detail::next_permutation с аргументами first, last, hana::_ < hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–67

```
67 Возвращает detail::next_permutation(first, last, hana::_ < hana::_)
```

<a id="sym-1664711"></a>

## boost::hana::detail::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 71 · function

```
bool boost::hana::detail::lexicographical_compare(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,BinaryPred pred)
```

AST · строки 71–82

```
75 Цикл — for (; first2 != last2; ++first1, ++first2)
76   Если (first1 == last1 || pred(*first1, *first2))
77     Возвращает true
78   Иначе
78     Если (pred(*first2, *first1))
79       Возвращает false
81 Возвращает false
```

<a id="sym-1664712"></a>

## boost::hana::detail::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 85 · function

```
bool boost::hana::detail::lexicographical_compare(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2)
```

Возвращает результат detail::lexicographical_compare с аргументами first1, last1, first2, last2, hana::_ < hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
87 Возвращает detail::lexicographical_compare(first1, last1, first2, last2, hana::_ < hana::_)
```

<a id="sym-1664713"></a>

## boost::hana::detail::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 91 · function

```
bool boost::hana::detail::equal(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2,BinaryPred pred)
```

AST · строки 91–99

```
95 Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
96   Если (!pred(*first1, *first2))
97     Возвращает false
98 Возвращает first1 == last1 && first2 == last2
```

<a id="sym-1664714"></a>

## boost::hana::detail::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 102 · function

```
bool boost::hana::detail::equal(InputIter1 first1,InputIter1 last1,InputIter2 first2,InputIter2 last2)
```

Возвращает результат detail::equal с аргументами first1, last1, first2, last2, hana::_ == hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
104 Возвращает detail::equal(first1, last1, first2, last2, hana::_ == hana::_)
```

<a id="sym-1664715"></a>

## boost::hana::detail::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 108 · function

```
void boost::hana::detail::sort(BidirIter first,BidirIter last,BinaryPred pred)
```

AST · строки 108–119

```
109 Если (first == last)
109   Завершает вызов без значения
111 Объявляет — BidirIter i = first;
112 Цикл — for (++i; i != last; ++i)
113   Объявляет — BidirIter j = i;
114   Объявляет — auto t = *j;
115   Цикл — for (BidirIter k = i; k != first && pred(t, *--k); --j)
116     Записывает в *j значение *k
117   Записывает в *j значение t
```

<a id="sym-1664716"></a>

## boost::hana::detail::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 122 · function

```
void boost::hana::detail::sort(BidirIter first,BidirIter last)
```

Передаёт управление detail::sort с аргументами first, last, hana::_ < hana::_. Сам вызов записан как отдельная инструкция.

AST · строки 122–123

```
123 Вызывает detail::sort(first, last, hana::_ < hana::_)
```

<a id="sym-1664717"></a>

## boost::hana::detail::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 127 · function

```
InputIter boost::hana::detail::find(InputIter first,InputIter last,T const & value)
```

AST · строки 127–132

```
128 Цикл — for (; first != last; ++first)
129   Если (*first == value)
130     Возвращает first
131 Возвращает last
```

<a id="sym-1664718"></a>

## boost::hana::detail::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 135 · function

```
InputIter boost::hana::detail::find_if(InputIter first,InputIter last,UnaryPred pred)
```

AST · строки 135–140

```
136 Цикл — for (; first != last; ++first)
137   Если (pred(*first))
138     Возвращает first
139 Возвращает last
```

<a id="sym-1664719"></a>

## boost::hana::detail::iota

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 143 · function

```
void boost::hana::detail::iota(ForwardIter first,ForwardIter last,T value)
```

AST · строки 143–148

```
144 Цикл с условием — while (first != last)
145   Записывает в *first++ значение value
146   Операция — ++value
```

<a id="sym-1664720"></a>

## boost::hana::detail::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 152 · function

```
std::size_t boost::hana::detail::count(InputIt first,InputIt last,T const & value)
```

AST · строки 152–158

```
153 Объявляет — std::size_t n = 0;
154 Цикл — for (; first != last; ++first)
155   Если (*first == value)
156     Операция — ++n
157 Возвращает n
```

<a id="sym-1664721"></a>

## boost::hana::detail::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 161 · function

```
T boost::hana::detail::accumulate(InputIt first,InputIt last,T init,F f)
```

AST · строки 161–165

```
162 Цикл — for (; first != last; ++first)
163   Записывает в init значение f(init, *first)
164 Возвращает init
```

<a id="sym-1664722"></a>

## boost::hana::detail::accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 168 · function

```
T boost::hana::detail::accumulate(InputIt first,InputIt last,T init)
```

Возвращает результат detail::accumulate с аргументами first, last, init, hana::_ + hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–170

```
169 Возвращает detail::accumulate(first, last, init, hana::_ + hana::_)
```

<a id="sym-1664723"></a>

## boost::hana::detail::min_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/algorithm.hpp, строка 173 · function

```
ForwardIt boost::hana::detail::min_element(ForwardIt first,ForwardIt last)
```

AST · строки 173–183

```
174 Если (first == last)
175   Возвращает last
177 Объявляет — ForwardIt smallest = first;
178 Операция — ++first
179 Цикл — for (; first != last; ++first)
180   Если (*first < *smallest)
181     Записывает в smallest значение first
182 Возвращает smallest
```

<a id="sym-1664724"></a>

## boost::hana::detail::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/any_of.hpp, строка 20 · prototype

```
std::false_type boost::hana::detail::expand(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664725"></a>

## boost::hana::detail::expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/any_of.hpp, строка 23 · prototype

```
decltype() any_of_impl (int) boost::hana::detail::expand(typename std::enable_if<!Predicate<T>::value,void * >::type{}...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664726"></a>

## boost::hana::detail::any_of_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/any_of.hpp, строка 28 · prototype

```
std::true_type boost::hana::detail::any_of_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664727"></a>

## boost::hana::detail::factorial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 22 · function

```
N boost::hana::detail::factorial(N n)
```

AST · строки 22–27

```
23 Объявляет — N result = 1;
24 Цикл с условием — while (n != 0)
25   Обновляет result операцией *= с n--
26 Возвращает result
```

<a id="sym-1664728"></a>

## boost::hana::detail::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 39 · function

```
T & boost::hana::detail::array::operator [](std::size_t n)
```

Возвращает результат индексирования elems_ значением n. Проверка допустимости индекса внутри оператора [] зависит от типа elems_.

Границы Ctags · строки 39–40

```
40 Возвращает elems_[n]
```

<a id="sym-1664729"></a>

## boost::hana::detail::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 42 · function

```
T const & boost::hana::detail::array::operator [](std::size_t n) const
```

Возвращает результат индексирования elems_ значением n. Проверка допустимости индекса внутри оператора [] зависит от типа elems_.

Границы Ctags · строки 42–43

```
43 Возвращает elems_[n]
```

<a id="sym-1664730"></a>

## boost::hana::detail::array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 45 · function

```
std::size_t boost::hana::detail::array::size() const
```

AST · строки 45–46

```
46 Возвращает Size
```

<a id="sym-1664731"></a>

## boost::hana::detail::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 48 · function

```
T * boost::hana::detail::array::begin()
```

AST · строки 48–48

```
48 Возвращает elems_
```

<a id="sym-1664732"></a>

## boost::hana::detail::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 49 · function

```
T const * boost::hana::detail::array::begin() const
```

AST · строки 49–49

```
49 Возвращает elems_
```

<a id="sym-1664733"></a>

## boost::hana::detail::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 50 · function

```
T * boost::hana::detail::array::end()
```

AST · строки 50–50

```
50 Возвращает elems_ + Size
```

<a id="sym-1664734"></a>

## boost::hana::detail::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 51 · function

```
T const * boost::hana::detail::array::end() const
```

AST · строки 51–51

```
51 Возвращает elems_ + Size
```

<a id="sym-1664735"></a>

## boost::hana::detail::array::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 54 · function

```
array boost::hana::detail::array::reverse() const
```

AST · строки 54–58

```
55 Объявляет — array result = *this;
56 Вызывает detail::reverse(result.begin(), result.end())
57 Возвращает result
```

<a id="sym-1664736"></a>

## boost::hana::detail::array::permutations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 61 · function

```
auto boost::hana::detail::array::permutations(BinaryPred pred) const
```

AST · строки 61–70

```
62 Объявляет — array<array<T, Size>, detail::factorial(Size)> result{};
63 Объявляет — auto out = result.begin();
64 Объявляет — array copy = *this;
66 Тело цикла — do
66   Записывает в *out++ значение copy
66 Условие продолжения — (detail::next_permutation(copy.begin(), copy.end(), pred))
69 Возвращает result
```

<a id="sym-1664737"></a>

## boost::hana::detail::array::permutations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 72 · function

```
auto boost::hana::detail::array::permutations() const
```

Возвращает результат this->permutations с аргументами hana::_ < hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает this->permutations(hana::_ < hana::_)
```

<a id="sym-1664738"></a>

## boost::hana::detail::array::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 77 · function

```
auto boost::hana::detail::array::sort(BinaryPred pred) const
```

AST · строки 77–81

```
78 Объявляет — array result = *this;
79 Вызывает detail::sort(result.begin(), result.end(), pred)
80 Возвращает result
```

<a id="sym-1664739"></a>

## boost::hana::detail::array::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 83 · function

```
auto boost::hana::detail::array::sort() const
```

Возвращает результат this->sort с аргументами hana::_ < hana::_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–84

```
84 Возвращает this->sort(hana::_ < hana::_)
```

<a id="sym-1664740"></a>

## boost::hana::detail::array::iota

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 87 · function

```
auto boost::hana::detail::array::iota(U value) const
```

AST · строки 87–91

```
88 Объявляет — array result = *this;
89 Вызывает detail::iota(result.begin(), result.end(), value)
90 Возвращает result
```

<a id="sym-1664741"></a>

## boost::hana::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 95 · function

```
bool boost::hana::detail::operator ==(array<T,M> a,array<U,N> b)
```

AST · строки 95–96

```
96 Возвращает M == N && detail::equal(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-1664742"></a>

## boost::hana::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/array.hpp, строка 99 · function

```
bool boost::hana::detail::operator <(array<T,M> a,array<U,N> b)
```

AST · строки 99–101

```
100 Возвращает M < N || detail::lexicographical_compare(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-1664743"></a>

## boost::hana::value_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/canonical_constant.hpp, строка 47 · function

```
decltype(auto) boost::hana::value_impl::apply()
```

AST · строки 47–48

```
48 Возвращает X::value
```

<a id="sym-1664744"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/canonical_constant.hpp, строка 67 · function

```
detail::canonical_constant<T,X> boost::hana::to_impl::apply(X const &)
```

AST · строки 67–68

```
68 Возвращает {}
```

<a id="sym-1664745"></a>

## boost::hana::detail::create::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/create.hpp, строка 25 · function

```
T<typename detail::decay<X>::type...> boost::hana::detail::create::operator ()(X &&...x) const
```

AST · строки 25–29

```
26 Возвращает T<typename detail::decay<X>::type...>{ static_cast<X&&>(x)... }
```

<a id="sym-1664746"></a>

## boost::hana::deleted_implementation::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/dispatch_if.hpp, строка 21 · prototype

```
auto boost::hana::deleted_implementation::apply(T &&...)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664747"></a>

## _hana::ebo::ebo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 58 · function

```
_hana::ebo::ebo()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1664748"></a>

## _hana::ebo::ebo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 61 · function

```
_hana::ebo::ebo(T && t)
```

AST · строки 61–63

```
62 Инициализирует — : V(static_cast<T&&>(t))
63 Пустое тело функции.
```

<a id="sym-1664749"></a>

## _hana::ebo::ebo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 69 · function

```
_hana::ebo::ebo()
```

AST · строки 69–69

```
69 Инициализирует — : data_()
69 Пустое тело функции.
```

<a id="sym-1664750"></a>

## _hana::ebo::ebo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 72 · function

```
_hana::ebo::ebo(T && t)
```

AST · строки 72–74

```
73 Инициализирует — : data_(static_cast<T&&>(t))
74 Пустое тело функции.
```

<a id="sym-1664751"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 83 · function

```
V const & _hana::ebo_get(ebo<K,V,true> const & x)
```

Границы Ctags · строки 83–84

```
84 Возвращает x
```

<a id="sym-1664752"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 87 · function

```
V & _hana::ebo_get(ebo<K,V,true> & x)
```

Границы Ctags · строки 87–88

```
88 Возвращает x
```

<a id="sym-1664753"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 91 · function

```
V && _hana::ebo_get(ebo<K,V,true> && x)
```

Границы Ctags · строки 91–92

```
92 Возвращает static_cast<V&&>(x)
```

<a id="sym-1664754"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 96 · function

```
V const & _hana::ebo_get(ebo<K,V,false> const & x)
```

Границы Ctags · строки 96–97

```
97 Возвращает x.data_
```

<a id="sym-1664755"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 100 · function

```
V & _hana::ebo_get(ebo<K,V,false> & x)
```

Границы Ctags · строки 100–101

```
101 Возвращает x.data_
```

<a id="sym-1664756"></a>

## _hana::ebo_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/ebo.hpp, строка 104 · function

```
V && _hana::ebo_get(ebo<K,V,false> && x)
```

Границы Ctags · строки 104–105

```
105 Возвращает static_cast<V&&>(x.data_)
```

<a id="sym-1664757"></a>

## boost::hana::detail::first_unsatisfied_index::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/first_unsatisfied_index.hpp, строка 48 · function

```
auto boost::hana::detail::first_unsatisfied_index::operator ()(Xs &&...) const
```

AST · строки 48–52

```
49 Возвращает hana::size_c< sizeof...(Xs) - 1 - find_tail_size<true, Pred, Xs&&...>::value >
```

<a id="sym-1664758"></a>

## boost::hana::detail::pack_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/has_duplicates.hpp, строка 23 · function

```
std::size_t boost::hana::detail::pack_count()
```

AST · строки 23–33

```
24 Объявляет — std::size_t c = 0;
25 Объявляет — std::size_t expand[] = {0, // avoid empty array (decltype(hana::equal(std::declval<T>(), std::declval<U>()))::value ? ++c : c)... };
30 Операция — (void)expand
32 Возвращает c
```

<a id="sym-1664759"></a>

## boost::hana::detail::find_indices_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/hash_table.hpp, строка 43 · prototype

```
std::index_sequence<i...> boost::hana::detail::find_indices_impl(bucket<Hash,i...> const &)
```

Комментарий исходника

```
find_indices:
Returns an `index_sequence` containing possible indices for the given
`Key` in the `Map`.
```

<a id="sym-1664760"></a>

## boost::hana::detail::find_indices_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/hash_table.hpp, строка 46 · prototype

```
std::index_sequence<> boost::hana::detail::find_indices_impl(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664761"></a>

## boost::hana::detail::find_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/hash_table.hpp, строка 62 · prototype

```
decltype(hana::equal (std::declval<KeyAtIndex<Index::value>> (),std::declval<Key> ())) boost::hana::detail::find_pred::operator ()(Index const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1664762"></a>

## boost::hana::ic_detail::with_index_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/integral_constant.hpp, строка 32 · prototype

```
void boost::hana::ic_detail::with_index_t::operator ()(F && f) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664624)

<a id="sym-1664763"></a>

## boost::hana::ic_detail::times_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/integral_constant.hpp, строка 40 · prototype

```
void boost::hana::ic_detail::times_t::operator ()(F && f) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664625)

<a id="sym-1664764"></a>

## boost::hana::integral_constant::times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/integral_constant.hpp, строка 168 · function

```
void boost::hana::integral_constant::times(F && f)
```

AST с фрагментами · строки 168–170

```
169 Вызывает f()
169 Вызывает f()
169 Фрагмент с неоднозначным синтаксисом — ...
169 Вызывает f()
```

<a id="sym-1664765"></a>

## boost::hana::detail::nested_by_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_by.hpp, строка 25 · function

```
decltype(auto) boost::hana::detail::nested_by_t::operator ()(Predicate && predicate,Object && object) const
```

AST · строки 25–28

```
26 Возвращает Algorithm{}(static_cast<Object&&>(object), static_cast<Predicate&&>(predicate))
```

<a id="sym-1664766"></a>

## boost::hana::detail::nested_by_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_by.hpp, строка 33 · function

```
decltype(auto) boost::hana::detail::nested_by_t::operator ()(Predicate && predicate) const
```

AST · строки 33–36

```
34 Возвращает hana::partial(hana::flip(Algorithm{}), static_cast<Predicate&&>(predicate))
```

<a id="sym-1664767"></a>

## boost::hana::detail::nested_by_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_by_fwd.hpp, строка 21 · prototype

```
decltype(auto) boost::hana::detail::nested_by_t::operator ()(Predicate && predicate,Object && object) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664765)

<a id="sym-1664768"></a>

## boost::hana::detail::nested_by_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_by_fwd.hpp, строка 24 · prototype

```
decltype(auto) boost::hana::detail::nested_by_t::operator ()(Predicate && predicate) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664766)

<a id="sym-1664769"></a>

## boost::hana::detail::nested_than_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_than.hpp, строка 24 · function

```
decltype(auto) boost::hana::detail::nested_than_t::operator ()(X && x) const
```

AST · строки 24–25

```
25 Возвращает hana::partial(hana::flip(Algorithm{}), static_cast<X&&>(x))
```

<a id="sym-1664770"></a>

## boost::hana::detail::nested_than_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_than_fwd.hpp, строка 20 · prototype

```
decltype(auto) boost::hana::detail::nested_than_t::operator ()(X && x) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664769)

<a id="sym-1664771"></a>

## boost::hana::detail::nested_to_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_to.hpp, строка 23 · function

```
decltype(auto) boost::hana::detail::nested_to_t::operator ()(X && x) const
```

AST · строки 23–24

```
24 Возвращает hana::partial(Algorithm{}, static_cast<X&&>(x))
```

<a id="sym-1664772"></a>

## boost::hana::detail::nested_to_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/nested_to_fwd.hpp, строка 20 · prototype

```
decltype(auto) boost::hana::detail::nested_to_t::operator ()(X && x) const
```

[Разбор связанной реализации](symbols-1665.md#sym-1664771)

<a id="sym-1664773"></a>

## boost::hana::detail::operators::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 36 · function

```
auto boost::hana::detail::operators::operator +(X && x,Y && y)
```

AST · строки 36–37

```
37 Возвращает hana::plus(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664774"></a>

## boost::hana::detail::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 44 · function

```
auto boost::hana::detail::operators::operator -(X && x,Y && y)
```

AST · строки 44–45

```
45 Возвращает hana::minus(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664775"></a>

## boost::hana::detail::operators::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 50 · function

```
auto boost::hana::detail::operators::operator -(X && x)
```

AST · строки 50–51

```
51 Возвращает hana::negate(static_cast<X&&>(x))
```

<a id="sym-1664776"></a>

## boost::hana::detail::operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 58 · function

```
auto boost::hana::detail::operators::operator *(X && x,Y && y)
```

AST · строки 58–59

```
59 Возвращает hana::mult(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664777"></a>

## boost::hana::detail::operators::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 66 · function

```
auto boost::hana::detail::operators::operator /(X && x,Y && y)
```

AST · строки 66–67

```
67 Возвращает hana::div(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664778"></a>

## boost::hana::detail::operators::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/arithmetic.hpp, строка 73 · function

```
auto boost::hana::detail::operators::operator %(X && x,Y && y)
```

AST · строки 73–74

```
74 Возвращает hana::mod(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664779"></a>

## boost::hana::detail::operators::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/comparable.hpp, строка 36 · function

```
auto boost::hana::detail::operators::operator ==(X && x,Y && y)
```

AST · строки 36–37

```
37 Возвращает hana::equal(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664780"></a>

## boost::hana::detail::operators::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/comparable.hpp, строка 47 · function

```
auto boost::hana::detail::operators::operator !=(X && x,Y && y)
```

AST · строки 47–48

```
48 Возвращает hana::not_equal(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664781"></a>

## boost::hana::detail::iterable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/iterable.hpp, строка 21 · function

```
decltype(auto) boost::hana::detail::iterable_operators::operator [](N && n)
```

AST · строки 21–24

```
22 Возвращает hana::at(static_cast<Derived&>(*this), static_cast<N&&>(n))
```

<a id="sym-1664782"></a>

## boost::hana::detail::iterable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/iterable.hpp, строка 27 · function

```
decltype(auto) boost::hana::detail::iterable_operators::operator [](N && n) const
```

AST · строки 27–30

```
28 Возвращает hana::at(static_cast<Derived const&>(*this), static_cast<N&&>(n))
```

<a id="sym-1664783"></a>

## boost::hana::detail::iterable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/iterable.hpp, строка 33 · function

```
decltype(auto) boost::hana::detail::iterable_operators::operator [](N && n)
```

AST · строки 33–36

```
34 Возвращает hana::at(static_cast<Derived&&>(*this), static_cast<N&&>(n))
```

<a id="sym-1664784"></a>

## boost::hana::detail::operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/logical.hpp, строка 33 · function

```
auto boost::hana::detail::operators::operator ||(X && x,Y && y)
```

AST · строки 33–34

```
34 Возвращает hana::or_(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664785"></a>

## boost::hana::detail::operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/logical.hpp, строка 40 · function

```
auto boost::hana::detail::operators::operator &&(X && x,Y && y)
```

AST · строки 40–41

```
41 Возвращает hana::and_(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664786"></a>

## boost::hana::detail::operators::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/logical.hpp, строка 46 · function

```
auto boost::hana::detail::operators::operator !(X && x)
```

AST · строки 46–47

```
47 Возвращает hana::not_(static_cast<X&&>(x))
```

<a id="sym-1664787"></a>

## boost::hana::detail::operators::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/monad.hpp, строка 30 · function

```
auto boost::hana::detail::operators::operator |(Xs && xs,F && f)
```

AST · строки 30–31

```
31 Возвращает hana::chain(static_cast<Xs&&>(xs), static_cast<F&&>(f))
```

<a id="sym-1664788"></a>

## boost::hana::detail::operators::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/orderable.hpp, строка 34 · function

```
auto boost::hana::detail::operators::operator <(X && x,Y && y)
```

AST · строки 34–35

```
35 Возвращает hana::less(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664789"></a>

## boost::hana::detail::operators::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/orderable.hpp, строка 41 · function

```
auto boost::hana::detail::operators::operator >(X && x,Y && y)
```

AST · строки 41–42

```
42 Возвращает hana::greater(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664790"></a>

## boost::hana::detail::operators::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/orderable.hpp, строка 48 · function

```
auto boost::hana::detail::operators::operator <=(X && x,Y && y)
```

AST · строки 48–49

```
49 Возвращает hana::less_equal(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664791"></a>

## boost::hana::detail::operators::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/orderable.hpp, строка 55 · function

```
auto boost::hana::detail::operators::operator >=(X && x,Y && y)
```

AST · строки 55–56

```
56 Возвращает hana::greater_equal(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664792"></a>

## boost::hana::detail::searchable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/searchable.hpp, строка 21 · function

```
decltype(auto) boost::hana::detail::searchable_operators::operator [](Key && key)
```

AST · строки 21–24

```
22 Возвращает hana::at_key(static_cast<Derived&>(*this), static_cast<Key&&>(key))
```

<a id="sym-1664793"></a>

## boost::hana::detail::searchable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/searchable.hpp, строка 27 · function

```
decltype(auto) boost::hana::detail::searchable_operators::operator [](Key && key)
```

AST · строки 27–30

```
28 Возвращает hana::at_key(static_cast<Derived&&>(*this), static_cast<Key&&>(key))
```

<a id="sym-1664794"></a>

## boost::hana::detail::searchable_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/operators/searchable.hpp, строка 33 · function

```
decltype(auto) boost::hana::detail::searchable_operators::operator [](Key && key) const
```

AST · строки 33–36

```
34 Возвращает hana::at_key(static_cast<Derived const&>(*this), static_cast<Key&&>(key))
```

<a id="sym-1664795"></a>

## boost::hana::struct_detail::member_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/struct_macros.hpp, строка 39 · function

```
decltype(auto) boost::hana::struct_detail::member_ptr::operator ()(T && t) const
```

AST · строки 39–40

```
40 Возвращает static_cast<T&&>(t).*ptr
```

<a id="sym-1664796"></a>

## boost::hana::struct_detail::strlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/struct_macros.hpp, строка 43 · function

```
std::size_t boost::hana::struct_detail::strlen(char const * s)
```

AST · строки 43–48

```
44 Объявляет — std::size_t n = 0;
45 Цикл с условием — while (*s++ != '\0')
46   Операция — ++n
47 Возвращает n
```

<a id="sym-1664797"></a>

## boost::hana::struct_detail::prepare_member_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/struct_macros.hpp, строка 51 · function

```
auto boost::hana::struct_detail::prepare_member_name_impl(std::index_sequence<i...>)
```

AST · строки 51–53

```
52 Возвращает hana::string_c<hana::at_c<n>(Names::get())[i]...>
```

<a id="sym-1664798"></a>

## boost::hana::struct_detail::prepare_member_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/struct_macros.hpp, строка 56 · function

```
auto boost::hana::struct_detail::prepare_member_name()
```

AST · строки 56–59

```
57 Объявляет — constexpr std::size_t len = strlen(hana::at_c<n>(Names::get()));
58 Возвращает prepare_member_name_impl<n, Names>(std::make_index_sequence<len>{})
```

<a id="sym-1664799"></a>

## boost::hana::detail::td::get_elt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/type_at.hpp, строка 40 · prototype

```
elt<I,T> boost::hana::detail::td::get_elt(elt<I,T> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664800"></a>

## boost::hana::detail::flatten_indices::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/unpack_flatten.hpp, строка 33 · function

```
auto boost::hana::detail::flatten_indices::compute()
```

AST · строки 33–39

```
34 Объявляет — detail::array<std::size_t, flat_length> indices{};
35 Цикл — for (std::size_t index = 0, i = 0; i < sizeof...(Lengths); ++i)
36   Цикл — for (std::size_t j = 0; j < lengths[i]; ++j, ++index)
37     Записывает в indices[index] значение (Inner ? i : j)
38 Возвращает indices
```

<a id="sym-1664801"></a>

## boost::hana::detail::flatten_indices::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/unpack_flatten.hpp, строка 46 · function

```
decltype(auto) boost::hana::detail::flatten_indices::apply(Xs && xs,F && f,std::index_sequence<i...>)
```

AST · строки 46–52

```
47 Возвращает static_cast<F&&>(f)( hana::at_c<outer[i]>(hana::at_c<inner[i]>( static_cast<Xs&&>(xs) ))... )
```

<a id="sym-1664802"></a>

## boost::hana::detail::make_flatten_indices::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/unpack_flatten.hpp, строка 57 · prototype

```
detail::flatten_indices<decltype(hana::length (xs)) ::value...> boost::hana::detail::make_flatten_indices::operator ()(Xs const &...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1664803"></a>

## boost::hana::detail::unpack_flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/unpack_flatten.hpp, строка 63 · function

```
decltype(auto) boost::hana::detail::unpack_flatten(Xs && xs,F && f)
```

AST · строки 63–67

```
64 Операция — using Indices = decltype(hana::unpack(xs, make_flatten_indices{}));
65 Возвращает Indices::apply(static_cast<Xs&&>(xs), static_cast<F&&>(f), std::make_index_sequence<Indices::flat_length>{})
```

<a id="sym-1664804"></a>

## boost::hana::detail::variadic::at_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/at.hpp, строка 32 · function

```
auto boost::hana::detail::variadic::at_type::operator ()(Xs...xs) const
```

AST · строки 32–33

```
33 Возвращает *go(&xs...)
```

<a id="sym-1664805"></a>

## boost::hana::detail::variadic::dropper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/drop_into.hpp, строка 32 · function

```
auto boost::hana::detail::variadic::dropper::operator ()(Xs...xs) const
```

Возвращает результат go с аргументами &xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–33

```
33 Возвращает go(&xs...)
```

<a id="sym-1664806"></a>

## boost::hana::detail::variadic::make_dropper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/drop_into.hpp, строка 39 · function

```
auto boost::hana::detail::variadic::make_dropper::operator ()(F f) const
```

AST · строки 39–40

```
40 Возвращает dropper<n, decltype(f)>{f}
```

<a id="sym-1664807"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 25 · function

```
X1 boost::hana::detail::variadic::foldl1_impl::apply(F &&,X1 && x1)
```

AST · строки 25–26

```
26 Возвращает static_cast<X1&&>(x1)
```

<a id="sym-1664808"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 32 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2)
```

AST · строки 32–35

```
33 Возвращает static_cast<F&&>(f)(static_cast<X1&&>(x1), static_cast<X2&&>(x2))
```

<a id="sym-1664809"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 41 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3)
```

AST · строки 41–45

```
42 Возвращает f(f(static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3))
```

<a id="sym-1664810"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 51 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4)
```

AST · строки 51–56

```
52 Возвращает f(f(f(static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4))
```

<a id="sym-1664811"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 62 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5)
```

AST · строки 62–68

```
63 Возвращает f(f(f(f(static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5))
```

<a id="sym-1664812"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 74 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6)
```

AST · строки 74–81

```
75 Возвращает f(f(f(f(f(static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5)), static_cast<X6&&>(x6))
```

<a id="sym-1664813"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 88 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,Xn &&...xn)
```

AST · строки 88–103

```
92 Возвращает foldl1_impl<sizeof...(xn) + 1>::apply( f, f(f(f(f(f(f(static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5)), static_cast<X6&&>(x6)), static_cast<X7&&>(x7)), static_cast<Xn&&>(xn)... )
```

<a id="sym-1664814"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 115 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,Xn &&...xn)
```

AST · строки 115–127

```
120 Возвращает foldl1_impl<sizeof...(xn) + 1>::apply( f, f(f(f(f(f(f(f(f(f(f(f(f(f( static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5)), static_cast<X6&&>(x6)), static_cast<X7&&>(x7)), static_cast<X8&&>(x8)), static_cast<X9&&>(x9)), static_cast<X10&&>(x10)), static_cast<X11&&>(x11)), static_cast<X12&&>(x12)), static_cast<X13&&>(x13)), static_cast<X14&&>(x14)) , static_cast<Xn&&>(xn)...)
```

<a id="sym-1664815"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 141 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,X15 && x15,X16 && x16,X17 && x17,X18 && x18,X19 && x19,X20 && x20,X21 && x21,X22 && x22,X23 && x23,X24 && x24,X25 && x25,X26 && x26,X27 && x27,X28 && x28,Xn &&...xn)
```

AST · строки 141–156

```
148 Возвращает foldl1_impl<sizeof...(xn) + 1>::apply( f, f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f( static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5)), static_cast<X6&&>(x6)), static_cast<X7&&>(x7)), static_cast<X8&&>(x8)), static_cast<X9&&>(x9)), static_cast<X10&&>(x10)), static_cast<X11&&>(x11)), static_cast<X12&&>(x12)), static_cast<X13&&>(x13)), static_cast<X14&&>(x14)), static_cast<X15&&>(x15)), static_cast<X16&&>(x16)), static_cast<X17&&>(x17)), static_cast<X18&&>(x18)), static_cast<X19&&>(x19)), static_cast<X20&&>(x20)), static_cast<X21&&>(x21)), static_cast<X22&&>(x22)), static_cast<X23&&>(x23)), static_cast<X24&&>(x24)), static_cast<X25&&>(x25)), static_cast<X26&&>(x26)), static_cast<X27&&>(x27)), static_cast<X28&&>(x28)) , static_cast<Xn&&>(xn)...)
```

<a id="sym-1664816"></a>

## boost::hana::detail::variadic::foldl1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 174 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,X15 && x15,X16 && x16,X17 && x17,X18 && x18,X19 && x19,X20 && x20,X21 && x21,X22 && x22,X23 && x23,X24 && x24,X25 && x25,X26 && x26,X27 && x27,X28 && x28,X29 && x29,X30 && x30,X31 && x31,X32 && x32,X33 && x33,X34 && x34,X35 && x35,X36 && x36,X37 && x37,X38 && x38,X39 && x39,X40 && x40,X41 && x41,X42 && x42,X43 && x43,X44 && x44,X45 && x45,X46 && x46,X47 && x47,X48 && x48,X49 && x49,X50 && x50,X51 && x51,X52 && x52,X53 && x53,X54 && x54,X55 && x55,X56 && x56,Xn &&...xn)
```

AST · строки 174–197

```
185 Возвращает foldl1_impl<sizeof...(xn) + 1>::apply( f, f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f( static_cast<X1&&>(x1), static_cast<X2&&>(x2)), static_cast<X3&&>(x3)), static_cast<X4&&>(x4)), static_cast<X5&&>(x5)), static_cast<X6&&>(x6)), static_cast<X7&&>(x7)), static_cast<X8&&>(x8)), static_cast<X9&&>(x9)), static_cast<X10&&>(x10)), static_cast<X11&&>(x11)), static_cast<X12&&>(x12)), static_cast<X13&&>(x13)), static_cast<X14&&>(x14)), static_cast<X15&&>(x15)), static_cast<X16&&>(x16)), static_cast<X17&&>(x17)), static_cast<X18&&>(x18)), static_cast<X19&&>(x19)), static_cast<X20&&>(x20)), static_cast<X21&&>(x21)), static_cast<X22&&>(x22)), static_cast<X23&&>(x23)), static_cast<X24&&>(x24)), static_cast<X25&&>(x25)), static_cast<X26&&>(x26)), static_cast<X27&&>(x27)), static_cast<X28&&>(x28)), static_cast<X29&&>(x29)), static_cast<X30&&>(x30)), static_cast<X31&&>(x31)), static_cast<X32&&>(x32)), static_cast<X33&&>(x33)), static_cast<X34&&>(x34)), static_cast<X35&&>(x35)), static_cast<X36&&>(x36)), static_cast<X37&&>(x37)), static_cast<X38&&>(x38)), static_cast<X39&&>(x39)), static_cast<X40&&>(x40)), static_cast<X41&&>(x41)), static_cast<X42&&>(x42)), static_cast<X43&&>(x43)), static_cast<X44&&>(x44)), static_cast<X45&&>(x45)), static_cast<X46&&>(x46)), static_cast<X47&&>(x47)), static_cast<X48&&>(x48)), static_cast<X49&&>(x49)), static_cast<X50&&>(x50)), static_cast<X51&&>(x51)), static_cast<X52&&>(x52)), static_cast<X53&&>(x53)), static_cast<X54&&>(x54)), static_cast<X55&&>(x55)), static_cast<X56&&>(x56)) , static_cast<Xn&&>(xn)...)
```

<a id="sym-1664817"></a>

## boost::hana::detail::variadic::foldl1_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldl1.hpp, строка 203 · function

```
decltype(auto) boost::hana::detail::variadic::foldl1_t::operator ()(F && f,X1 && x1,Xn &&...xn) const
```

AST · строки 203–207

```
204 Возвращает foldl1_impl<sizeof...(xn) + 1>::apply( static_cast<F&&>(f), static_cast<X1&&>(x1), static_cast<Xn&&>(xn)... )
```

<a id="sym-1664818"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 25 · function

```
X1 boost::hana::detail::variadic::foldr1_impl::apply(F &&,X1 && x1)
```

AST · строки 25–26

```
26 Возвращает static_cast<X1&&>(x1)
```

<a id="sym-1664819"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 32 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2)
```

AST · строки 32–35

```
33 Возвращает static_cast<F&&>(f)(static_cast<X1&&>(x1), static_cast<X2&&>(x2))
```

<a id="sym-1664820"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 41 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3)
```

AST · строки 41–45

```
42 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), static_cast<X3&&>(x3)))
```

<a id="sym-1664821"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 51 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4)
```

AST · строки 51–56

```
52 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), static_cast<X4&&>(x4))))
```

<a id="sym-1664822"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 62 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5)
```

AST · строки 62–68

```
63 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), static_cast<X5&&>(x5)))))
```

<a id="sym-1664823"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 74 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6)
```

AST · строки 74–81

```
75 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), f(static_cast<X5&&>(x5), static_cast<X6&&>(x6))))))
```

<a id="sym-1664824"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 88 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,Xn &&...xn)
```

AST · строки 88–99

```
92 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), f(static_cast<X5&&>(x5), f(static_cast<X6&&>(x6), foldr1_impl<sizeof...(xn) + 1>::apply(f, static_cast<X7&&>(x7), static_cast<Xn&&>(xn)...)))))))
```

<a id="sym-1664825"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 111 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,Xn &&...xn)
```

AST · строки 111–119

```
116 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), f(static_cast<X5&&>(x5), f(static_cast<X6&&>(x6), f(static_cast<X7&&>(x7), f(static_cast<X8&&>(x8), f(static_cast<X9&&>(x9), f(static_cast<X10&&>(x10), f(static_cast<X11&&>(x11), f(static_cast<X12&&>(x12), f(static_cast<X13&&>(x13), foldr1_impl<sizeof...(xn) + 1>::apply(f, static_cast<X14&&>(x14), static_cast<Xn&&>(xn)...))))))))))))))
```

<a id="sym-1664826"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 133 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,X15 && x15,X16 && x16,X17 && x17,X18 && x18,X19 && x19,X20 && x20,X21 && x21,X22 && x22,X23 && x23,X24 && x24,X25 && x25,X26 && x26,X27 && x27,X28 && x28,Xn &&...xn)
```

AST · строки 133–145

```
140 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), f(static_cast<X5&&>(x5), f(static_cast<X6&&>(x6), f(static_cast<X7&&>(x7), f(static_cast<X8&&>(x8), f(static_cast<X9&&>(x9), f(static_cast<X10&&>(x10), f(static_cast<X11&&>(x11), f(static_cast<X12&&>(x12), f(static_cast<X13&&>(x13), f(static_cast<X14&&>(x14), f(static_cast<X15&&>(x15), f(static_cast<X16&&>(x16), f(static_cast<X17&&>(x17), f(static_cast<X18&&>(x18), f(static_cast<X19&&>(x19), f(static_cast<X20&&>(x20), f(static_cast<X21&&>(x21), f(static_cast<X22&&>(x22), f(static_cast<X23&&>(x23), f(static_cast<X24&&>(x24), f(static_cast<X25&&>(x25), f(static_cast<X26&&>(x26), f(static_cast<X27&&>(x27), foldr1_impl<sizeof...(xn) + 1>::apply(f, static_cast<X28&&>(x28), static_cast<Xn&&>(xn)...))))))))))))))))))))))))))))
```

<a id="sym-1664827"></a>

## boost::hana::detail::variadic::foldr1_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 163 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_impl::apply(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,X9 && x9,X10 && x10,X11 && x11,X12 && x12,X13 && x13,X14 && x14,X15 && x15,X16 && x16,X17 && x17,X18 && x18,X19 && x19,X20 && x20,X21 && x21,X22 && x22,X23 && x23,X24 && x24,X25 && x25,X26 && x26,X27 && x27,X28 && x28,X29 && x29,X30 && x30,X31 && x31,X32 && x32,X33 && x33,X34 && x34,X35 && x35,X36 && x36,X37 && x37,X38 && x38,X39 && x39,X40 && x40,X41 && x41,X42 && x42,X43 && x43,X44 && x44,X45 && x45,X46 && x46,X47 && x47,X48 && x48,X49 && x49,X50 && x50,X51 && x51,X52 && x52,X53 && x53,X54 && x54,X55 && x55,X56 && x56,Xn &&...xn)
```

AST · строки 163–183

```
174 Возвращает f(static_cast<X1&&>(x1), f(static_cast<X2&&>(x2), f(static_cast<X3&&>(x3), f(static_cast<X4&&>(x4), f(static_cast<X5&&>(x5), f(static_cast<X6&&>(x6), f(static_cast<X7&&>(x7), f(static_cast<X8&&>(x8), f(static_cast<X9&&>(x9), f(static_cast<X10&&>(x10), f(static_cast<X11&&>(x11), f(static_cast<X12&&>(x12), f(static_cast<X13&&>(x13), f(static_cast<X14&&>(x14), f(static_cast<X15&&>(x15), f(static_cast<X16&&>(x16), f(static_cast<X17&&>(x17), f(static_cast<X18&&>(x18), f(static_cast<X19&&>(x19), f(static_cast<X20&&>(x20), f(static_cast<X21&&>(x21), f(static_cast<X22&&>(x22), f(static_cast<X23&&>(x23), f(static_cast<X24&&>(x24), f(static_cast<X25&&>(x25), f(static_cast<X26&&>(x26), f(static_cast<X27&&>(x27), f(static_cast<X28&&>(x28), f(static_cast<X29&&>(x29), f(static_cast<X30&&>(x30), f(static_cast<X31&&>(x31), f(static_cast<X32&&>(x32), f(static_cast<X33&&>(x33), f(static_cast<X34&&>(x34), f(static_cast<X35&&>(x35), f(static_cast<X36&&>(x36), f(static_cast<X37&&>(x37), f(static_cast<X38&&>(x38), f(static_cast<X39&&>(x39), f(static_cast<X40&&>(x40), f(static_cast<X41&&>(x41), f(static_cast<X42&&>(x42), f(static_cast<X43&&>(x43), f(static_cast<X44&&>(x44), f(static_cast<X45&&>(x45), f(static_cast<X46&&>(x46), f(static_cast<X47&&>(x47), f(static_cast<X48&&>(x48), f(static_cast<X49&&>(x49), f(static_cast<X50&&>(x50), f(static_cast<X51&&>(x51), f(static_cast<X52&&>(x52), f(static_cast<X53&&>(x53), f(static_cast<X54&&>(x54), f(static_cast<X55&&>(x55), foldr1_impl<sizeof...(xn) + 1>::apply(f, static_cast<X56&&>(x56), static_cast<Xn&&>(xn)...))))))))))))))))))))))))))))))))))))))))))))))))))))))))
```

<a id="sym-1664828"></a>

## boost::hana::detail::variadic::foldr1_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 189 · function

```
decltype(auto) boost::hana::detail::variadic::foldr1_t::operator ()(F && f,X1 && x1,Xn &&...xn) const
```

AST · строки 189–193

```
190 Возвращает foldr1_impl<sizeof...(xn) + 1>::apply( static_cast<F&&>(f), static_cast<X1&&>(x1), static_cast<Xn&&>(xn)... )
```

<a id="sym-1664829"></a>

## boost::hana::detail::variadic::foldr_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/foldr1.hpp, строка 200 · function

```
decltype(auto) boost::hana::detail::variadic::foldr_t::operator ()(F && f,State && state,Xn &&...xn) const
```

AST · строки 200–204

```
201 Возвращает foldr1_impl<sizeof...(xn) + 1>::apply( static_cast<F&&>(f), static_cast<Xn&&>(xn)..., static_cast<State&&>(state) )
```

<a id="sym-1664830"></a>

## boost::hana::detail::variadic::reverse_apply_flat_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/flat.hpp, строка 22 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_flat_helper(std::integer_sequence<int,i...>,F && f,X &&...x)
```

AST · строки 22–29

```
24 Возвращает static_cast<F&&>(f)( detail::variadic::at<sizeof...(x) - i - 1>( static_cast<X&&>(x)... )... )
```

<a id="sym-1664831"></a>

## boost::hana::detail::variadic::reverse_apply_flat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/flat.hpp, строка 32 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_flat(F && f,X &&...x)
```

AST · строки 32–38

```
33 Возвращает reverse_apply_flat_helper( std::make_integer_sequence<int, sizeof...(x)>{}, static_cast<F&&>(f), static_cast<X&&>(x)... )
```

<a id="sym-1664832"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 20 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f) const
```

AST · строки 20–22

```
21 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1664833"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 25 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1) const
```

AST · строки 25–29

```
26 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1) )
```

<a id="sym-1664834"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 32 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1,X2 && x2) const
```

AST · строки 32–37

```
33 Возвращает static_cast<F&&>(f)( static_cast<X2&&>(x2), static_cast<X1&&>(x1) )
```

<a id="sym-1664835"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 40 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3) const
```

AST · строки 40–46

```
41 Возвращает static_cast<F&&>(f)( static_cast<X3&&>(x3), static_cast<X2&&>(x2), static_cast<X1&&>(x1) )
```

<a id="sym-1664836"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 49 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4) const
```

AST · строки 49–56

```
50 Возвращает static_cast<F&&>(f)( static_cast<X4&&>(x4), static_cast<X3&&>(x3), static_cast<X2&&>(x2), static_cast<X1&&>(x1) )
```

<a id="sym-1664837"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 59 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5) const
```

AST · строки 59–67

```
60 Возвращает static_cast<F&&>(f)( static_cast<X5&&>(x5), static_cast<X4&&>(x4), static_cast<X3&&>(x3), static_cast<X2&&>(x2), static_cast<X1&&>(x1) )
```

<a id="sym-1664838"></a>

## boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/reverse_apply/unrolled.hpp, строка 70 · function

```
decltype(auto) boost::hana::detail::variadic::reverse_apply_unrolled_impl::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,Xn &&...xn) const
```

AST · строки 70–80

```
71 Возвращает (*this)(hana::reverse_partial( static_cast<F&&>(f) , static_cast<X6&&>(x6) , static_cast<X5&&>(x5) , static_cast<X4&&>(x4) , static_cast<X3&&>(x3) , static_cast<X2&&>(x2) , static_cast<X1&&>(x1) ), static_cast<Xn&&>(xn)...)
```

<a id="sym-1664839"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 24 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,X8 && x8,Xs &&...xs) const
```

AST · строки 24–38

```
25 Возвращает split_at_t<n - 8>{}( hana::partial(static_cast<F&&>(f), static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3), static_cast<X4&&>(x4), static_cast<X5&&>(x5), static_cast<X6&&>(x6), static_cast<X7&&>(x7), static_cast<X8&&>(x8) ), static_cast<Xs&&>(xs)... )
```

<a id="sym-1664840"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 44 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,Xs &&...xs) const
```

AST · строки 44–46

```
45 Возвращает static_cast<F&&>(f)()(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664841"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 52 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,Xs &&...xs) const
```

AST · строки 52–56

```
53 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664842"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 62 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,Xs &&...xs) const
```

AST · строки 62–67

```
63 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664843"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 73 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,Xs &&...xs) const
```

AST · строки 73–79

```
74 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664844"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 85 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,Xs &&...xs) const
```

AST · строки 85–92

```
86 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3), static_cast<X4&&>(x4) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664845"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 98 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,Xs &&...xs) const
```

AST · строки 98–106

```
99 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3), static_cast<X4&&>(x4), static_cast<X5&&>(x5) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664846"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 112 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,Xs &&...xs) const
```

AST · строки 112–121

```
113 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3), static_cast<X4&&>(x4), static_cast<X5&&>(x5), static_cast<X6&&>(x6) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664847"></a>

## boost::hana::detail::variadic::split_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 127 · function

```
decltype(auto) boost::hana::detail::variadic::split_at_t::operator ()(F && f,X1 && x1,X2 && x2,X3 && x3,X4 && x4,X5 && x5,X6 && x6,X7 && x7,Xs &&...xs) const
```

AST · строки 127–137

```
128 Возвращает static_cast<F&&>(f)( static_cast<X1&&>(x1), static_cast<X2&&>(x2), static_cast<X3&&>(x3), static_cast<X4&&>(x4), static_cast<X5&&>(x5), static_cast<X6&&>(x6), static_cast<X7&&>(x7) )(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664848"></a>

## boost::hana::detail::variadic::_makesplit_at_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/split_at.hpp, строка 143 · function

```
decltype(auto) boost::hana::detail::variadic::_makesplit_at_t::operator ()(Xs &&...xs) const
```

AST · строки 143–146

```
144 Возвращает hana::reverse_partial(split_at_t<n>{}, static_cast<Xs&&>(xs)...)
```

<a id="sym-1664849"></a>

## boost::hana::detail::variadic::take_impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/take.hpp, строка 24 · function

```
decltype(auto) boost::hana::detail::variadic::take_impl2::operator ()(F && f,Xs &&...xs) const
```

AST · строки 24–26

```
25 Возвращает static_cast<F&&>(f)(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664850"></a>

## boost::hana::detail::variadic::take_impl1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/take.hpp, строка 31 · function

```
auto boost::hana::detail::variadic::take_impl1::operator ()(Xs &&...xs) const
```

AST · строки 31–36

```
32 Возвращает hana::always( reverse_partial(take_impl2{}, static_cast<Xs&&>(xs)...) )
```

<a id="sym-1664851"></a>

## boost::hana::detail::variadic::take_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/detail/variadic/take.hpp, строка 42 · function

```
decltype(auto) boost::hana::detail::variadic::take_t::operator ()(Xs &&...xs) const
```

AST · строки 42–44

```
43 Возвращает variadic::split_at<n>(static_cast<Xs&&>(xs)...)(take_impl1{})
```

<a id="sym-1664852"></a>

## boost::hana::difference_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/difference.hpp, строка 23 · function

```
auto boost::hana::difference_t::operator ()(Xs && xs,Ys && ys) const
```

AST · строки 23–30

```
24 Операция — using S = typename hana::tag_of<Xs>::type;
25 Операция — using Difference = BOOST_HANA_DISPATCH_IF(difference_impl<S>, true );
29 Возвращает Difference::apply(static_cast<Xs&&>(xs), static_cast<Ys&&>(ys))
```

<a id="sym-1664853"></a>

## boost::hana::difference_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/difference.hpp, строка 36 · prototype

```
auto boost::hana::difference_impl::apply(Args &&...)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664854"></a>

## boost::hana::div_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/div.hpp, строка 30 · function

```
decltype(auto) boost::hana::div_t::operator ()(X && x,Y && y) const
```

AST с фрагментами · строки 30–52

```
31 Операция — using T = typename hana::tag_of<X>::type;
32 Операция — using U = typename hana::tag_of<Y>::type;
33 Операция — using Div = BOOST_HANA_DISPATCH_IF(decltype(div_impl<T, U>{}), hana::EuclideanRing<T>::value && hana::EuclideanRing<U>::value && !is_default<div_impl<T, U>>::value );
39 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
40   Операция — static_assert(hana::EuclideanRing<T>::value, "hana::div(x, y) requires 'x' to be an EuclideanRing");
43   Операция — static_assert(hana::EuclideanRing<U>::value, "hana::div(x, y) requires 'y' to be an EuclideanRing");
46   Операция — static_assert(!is_default<div_impl<T, U>>::value, "hana::div(x, y) requires 'x' and 'y' to be embeddable " "in a common EuclideanRing");
51 Возвращает Div::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664855"></a>

## boost::hana::div_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/div.hpp, строка 58 · prototype

```
auto boost::hana::div_impl::apply(Args &&...)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664856"></a>

## boost::hana::div_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/div.hpp, строка 68 · function

```
decltype(auto) boost::hana::div_impl::apply(X && x,Y && y)
```

AST · строки 68–71

```
69 Возвращает hana::div(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1664857"></a>

## boost::hana::div_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/div.hpp, строка 81 · function

```
decltype(auto) boost::hana::div_impl::apply(X && x,Y && y)
```

AST · строки 81–82

```
82 Возвращает static_cast<X&&>(x) / static_cast<Y&&>(y)
```

<a id="sym-1664858"></a>

## boost::hana::div_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/div.hpp, строка 102 · function

```
decltype(auto) boost::hana::div_impl::apply(X const &,Y const &)
```

AST · строки 102–103

```
103 Возвращает hana::to<C>(detail::constant_from_div<C, X, Y>{})
```

<a id="sym-1664859"></a>

## boost::hana::drop_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_back.hpp, строка 31 · function

```
auto boost::hana::drop_back_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 31–50

```
32 Операция — using S = typename hana::tag_of<Xs>::type;
33 Операция — using DropBack = BOOST_HANA_DISPATCH_IF(drop_back_impl<S>, hana::Sequence<S>::value && hana::IntegralConstant<N>::value );
38 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
39   Операция — static_assert(hana::Sequence<S>::value, "hana::drop_back(xs, n) requires 'xs' to be a Sequence");
42   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::drop_back(xs, n) requires 'n' to be an IntegralConstant");
46 Операция — static_assert(N::value >= 0, "hana::drop_back(xs, n) requires 'n' to be non-negative");
49 Возвращает DropBack::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1664860"></a>

## boost::hana::drop_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_back.hpp, строка 53 · function

```
auto boost::hana::drop_back_t::operator ()(Xs && xs) const
```

AST · строки 53–55

```
54 Возвращает (*this)(static_cast<Xs&&>(xs), hana::size_c<1>)
```

<a id="sym-1664861"></a>

## boost::hana::drop_back_impl::drop_back_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_back.hpp, строка 61 · function

```
auto boost::hana::drop_back_impl::drop_back_helper(Xs && xs,std::index_sequence<n...>)
```

AST · строки 61–63

```
62 Возвращает hana::make<S>(hana::at_c<n>(static_cast<Xs&&>(xs))...)
```

<a id="sym-1664862"></a>

## boost::hana::drop_back_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_back.hpp, строка 66 · function

```
auto boost::hana::drop_back_impl::apply(Xs && xs,N const &)
```

AST · строки 66–71

```
67 Объявляет — constexpr std::size_t n = N::value;
68 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
69 Возвращает drop_back_helper(static_cast<Xs&&>(xs), std::make_index_sequence<(n > len ? 0 : len - n)>{})
```

<a id="sym-1664863"></a>

## boost::hana::drop_front_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front.hpp, строка 26 · function

```
auto boost::hana::drop_front_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 26–42

```
27 Операция — using It = typename hana::tag_of<Xs>::type;
28 Операция — using DropFront = BOOST_HANA_DISPATCH_IF(drop_front_impl<It>, hana::Iterable<It>::value && hana::IntegralConstant<N>::value );
33 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
34   Операция — static_assert(hana::Iterable<It>::value, "hana::drop_front(xs, n) requires 'xs' to be an Iterable");
37   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::drop_front(xs, n) requires 'n' to be an IntegralConstant");
41 Возвращает DropFront::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1664864"></a>

## boost::hana::drop_front_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front.hpp, строка 45 · function

```
auto boost::hana::drop_front_t::operator ()(Xs && xs) const
```

AST · строки 45–47

```
46 Возвращает (*this)(static_cast<Xs&&>(xs), hana::size_t<1>{})
```

<a id="sym-1664865"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front.hpp, строка 53 · prototype

```
auto boost::hana::drop_front_impl::apply(Xs &&,N const &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664866"></a>

## boost::hana::drop_front_exactly_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front_exactly.hpp, строка 28 · function

```
auto boost::hana::drop_front_exactly_t::operator ()(Xs && xs,N const & n) const
```

AST · строки 28–47

```
29 Операция — using It = typename hana::tag_of<Xs>::type;
30 Операция — using DropFrontExactly = BOOST_HANA_DISPATCH_IF(drop_front_exactly_impl<It>, hana::Iterable<It>::value && hana::IntegralConstant<N>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Iterable<It>::value, "hana::drop_front_exactly(xs, n) requires 'xs' to be an Iterable");
39   Операция — static_assert(hana::IntegralConstant<N>::value, "hana::drop_front_exactly(xs, n) requires 'n' to be an IntegralConstant");
43 Операция — static_assert(N::value >= 0, "hana::drop_front_exactly(xs, n) requires 'n' to be non-negative");
46 Возвращает DropFrontExactly::apply(static_cast<Xs&&>(xs), n)
```

<a id="sym-1664867"></a>

## boost::hana::drop_front_exactly_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front_exactly.hpp, строка 50 · function

```
auto boost::hana::drop_front_exactly_t::operator ()(Xs && xs) const
```

AST · строки 50–52

```
51 Возвращает (*this)(static_cast<Xs&&>(xs), hana::size_c<1>)
```

<a id="sym-1664868"></a>

## boost::hana::detail::check_dfe_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front_exactly.hpp, строка 57 · function

```
void boost::hana::detail::check_dfe_overflow(Xs const & xs,N const &,hana::true_)
```

AST · строки 57–64

```
58 Объявляет — constexpr bool n_overflew_length = decltype( hana::is_empty(hana::drop_front(xs, hana::size_c<N::value - 1>)) )::value;
61 Операция — static_assert(!n_overflew_length, "hana::drop_front_exactly(xs, n) requires 'n' to be less than or " "equal to the number of elements in 'xs'");
```

<a id="sym-1664869"></a>

## boost::hana::detail::check_dfe_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front_exactly.hpp, строка 67 · function

```
void boost::hana::detail::check_dfe_overflow(Xs const &,N const &,hana::false_)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1664870"></a>

## boost::hana::drop_front_exactly_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_front_exactly.hpp, строка 73 · function

```
auto boost::hana::drop_front_exactly_impl::apply(Xs && xs,N const & n)
```

AST · строки 73–81

```
74 Объявляет — auto result = hana::drop_front(static_cast<Xs&&>(xs), n);
75 Объявляет — constexpr bool check_for_overflow = decltype(hana::is_empty(result))::value && N::value != 0;
78 Вызывает detail::check_dfe_overflow(xs, n, hana::bool_c<check_for_overflow>)
80 Возвращает result
```

<a id="sym-1664871"></a>

## boost::hana::drop_while_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_while.hpp, строка 30 · function

```
auto boost::hana::drop_while_t::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 30–42

```
31 Операция — using It = typename hana::tag_of<Xs>::type;
32 Операция — using DropWhile = BOOST_HANA_DISPATCH_IF(drop_while_impl<It>, hana::Iterable<It>::value );
36 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
37   Операция — static_assert(hana::Iterable<It>::value, "hana::drop_while(xs, pred) requires 'xs' to be an Iterable");
41 Возвращает DropWhile::apply(static_cast<Xs&&>(xs), static_cast<Pred&&>(pred))
```

<a id="sym-1664872"></a>

## boost::hana::iterable_detail::drop_while_helper::next::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_while.hpp, строка 49 · function

```
decltype(auto) boost::hana::iterable_detail::drop_while_helper::next::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 49–54

```
50 Возвращает hana::drop_while( hana::drop_front(static_cast<Xs&&>(xs)), static_cast<Pred&&>(pred) )
```

<a id="sym-1664873"></a>

## boost::hana::iterable_detail::drop_while_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_while.hpp, строка 58 · function

```
decltype(auto) boost::hana::iterable_detail::drop_while_helper::operator ()(Xs && xs,Pred && pred) const
```

AST · строки 58–63

```
59 Возвращает hana::eval_if(pred(hana::front(xs)), hana::make_lazy(next{})(xs, pred), hana::make_lazy(xs) )
```

<a id="sym-1664874"></a>

## boost::hana::drop_while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_while.hpp, строка 70 · function

```
auto boost::hana::drop_while_impl::apply(Xs && xs,Pred && pred)
```

AST · строки 70–76

```
71 Возвращает hana::eval_if(hana::is_empty(xs), hana::make_lazy(xs), hana::make_lazy(iterable_detail::drop_while_helper{})( xs, static_cast<Pred&&>(pred)) )
```

<a id="sym-1664875"></a>

## boost::hana::drop_while_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/drop_while.hpp, строка 82 · function

```
auto boost::hana::drop_while_impl::apply(Xs && xs,Pred &&)
```

AST · строки 82–89

```
83 Операция — using FirstUnsatisfied = decltype( hana::unpack(static_cast<Xs&&>(xs), detail::first_unsatisfied_index<Pred&&>{}) );
87 Возвращает hana::drop_front(static_cast<Xs&&>(xs), FirstUnsatisfied{})
```

<a id="sym-1664876"></a>

## boost::hana::duplicate_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/duplicate.hpp, строка 25 · function

```
decltype(auto) boost::hana::duplicate_t::operator ()(W_ && w) const
```

AST · строки 25–37

```
26 Операция — using W = typename hana::tag_of<W_>::type;
27 Операция — using Duplicate = BOOST_HANA_DISPATCH_IF(duplicate_impl<W>, hana::Comonad<W>::value );
31 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
32   Операция — static_assert(hana::Comonad<W>::value, "hana::duplicate(w) requires 'w' to be a Comonad");
36 Возвращает Duplicate::apply(static_cast<W_&&>(w))
```

<a id="sym-1664877"></a>

## boost::hana::duplicate_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/duplicate.hpp, строка 43 · function

```
decltype(auto) boost::hana::duplicate_impl::apply(X && x)
```

AST · строки 43–44

```
44 Возвращает hana::extend(static_cast<X&&>(x), hana::id)
```

<a id="sym-1664878"></a>

## boost::hana::empty_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/empty.hpp, строка 25 · function

```
auto boost::hana::empty_t::operator ()() const
```

AST · строки 25–36

```
26 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
27   Операция — static_assert(hana::MonadPlus<M>::value, "hana::empty<M>() requires 'M' to be a MonadPlus");
31 Операция — using Empty = BOOST_HANA_DISPATCH_IF(empty_impl<M>, hana::MonadPlus<M>::value );
35 Возвращает Empty::apply()
```

<a id="sym-1664879"></a>

## boost::hana::empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/empty.hpp, строка 42 · prototype

```
auto boost::hana::empty_impl::apply(Args &&...)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664880"></a>

## boost::hana::empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/empty.hpp, строка 47 · function

```
auto boost::hana::empty_impl::apply()
```

AST · строки 47–49

```
48 Возвращает hana::make<S>()
```

<a id="sym-1664881"></a>

## boost::hana::equal_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 46 · function

```
auto boost::hana::equal_t::operator ()(X && x,Y && y) const
```

AST · строки 46–51

```
47 Операция — using T = typename hana::tag_of<X>::type;
48 Операция — using U = typename hana::tag_of<Y>::type;
49 Операция — using Equal = equal_impl<T, U>;
50 Возвращает Equal::apply(static_cast<X&&>(x), static_cast<Y&&>(y))
```

<a id="sym-1664882"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 57 · function

```
auto boost::hana::equal_impl::apply(X const &,Y const &)
```

AST · строки 57–73

```
59 Операция — using T_ = typename hana::tag_of<X>::type;
60 Операция — static_assert(!hana::is_convertible<T_, U>::value && !hana::is_convertible<U, T_>::value, "No default implementation of hana::equal is provided for related " "types that can't be safely embedded into a common type, because " "those are most likely programming errors. If this is really what " "you want, you can manually convert both objects to a common " "Comparable type before performing the comparison. If you think " "you have made your types Comparable but you see this, perhaps you " "forgot to define some of the necessary methods for an automatic " "model of Comparable to kick in. A possible culprit is defining " "'operator==' but not 'operator!='.");
72 Возвращает hana::false_c
```

<a id="sym-1664883"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 84 · function

```
auto boost::hana::equal_impl::apply(X && x,Y && y)
```

AST · строки 84–87

```
85 Возвращает hana::equal(hana::to<C>(static_cast<X&&>(x)), hana::to<C>(static_cast<Y&&>(y)))
```

<a id="sym-1664884"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 96 · function

```
auto boost::hana::equal_impl::apply(X && x,Y && y)
```

AST · строки 96–97

```
97 Возвращает static_cast<X&&>(x) == static_cast<Y&&>(y)
```

<a id="sym-1664885"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 109 · function

```
auto boost::hana::equal_impl::apply(X const &,Y const &)
```

AST · строки 109–113

```
110 Объявляет — constexpr auto eq = hana::equal(hana::value<X>(), hana::value<Y>());
111 Объявляет — constexpr bool truth_value = hana::if_(eq, true, false);
112 Возвращает hana::bool_<truth_value>{}
```

<a id="sym-1664886"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 122 · function

```
auto boost::hana::equal_impl::apply(X const & x,Y const & y)
```

AST · строки 122–127

```
123 Возвращает hana::and_( hana::equal(hana::first(x), hana::first(y)), hana::equal(hana::second(x), hana::second(y)) )
```

<a id="sym-1664887"></a>

## boost::hana::detail::compare_finite_sequences::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 140 · function

```
auto boost::hana::detail::compare_finite_sequences::apply(hana::false_,hana::true_) const
```

AST · строки 140–146

```
141 Возвращает compare_finite_sequences::apply<i+1>( hana::bool_<i+1 == Length>{}, hana::if_(hana::equal(hana::at_c<i>(xs), hana::at_c<i>(ys)), hana::true_c, hana::false_c) )
```

<a id="sym-1664888"></a>

## boost::hana::detail::compare_finite_sequences::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 149 · function

```
auto boost::hana::detail::compare_finite_sequences::apply(hana::false_,hana::false_) const
```

AST · строки 149–150

```
150 Возвращает hana::false_c
```

<a id="sym-1664889"></a>

## boost::hana::detail::compare_finite_sequences::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 153 · function

```
auto boost::hana::detail::compare_finite_sequences::apply(hana::true_,Result r) const
```

AST · строки 153–154

```
154 Возвращает r
```

<a id="sym-1664890"></a>

## boost::hana::detail::compare_finite_sequences::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 157 · function

```
bool boost::hana::detail::compare_finite_sequences::apply(hana::false_,bool b) const
```

AST · строки 157–163

```
158 Возвращает b && compare_finite_sequences::apply<i+1>( hana::bool_<i+1 == Length>{}, hana::if_(hana::equal(hana::at_c<i>(xs), hana::at_c<i>(ys)), hana::true_c, hana::false_c) )
```

<a id="sym-1664891"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 170 · function

```
auto boost::hana::equal_impl::apply(Xs const & xs,Ys const & ys)
```

AST · строки 170–176

```
171 Объявляет — constexpr std::size_t xs_size = decltype(hana::length(xs))::value;
172 Объявляет — constexpr std::size_t ys_size = decltype(hana::length(ys))::value;
173 Объявляет — detail::compare_finite_sequences<Xs, Ys, xs_size> comp{xs, ys};
174 Возвращает comp.template apply<0>(hana::bool_<xs_size == 0>{}, hana::bool_<xs_size == ys_size>{})
```

<a id="sym-1664892"></a>

## boost::hana::detail::compare_struct_members::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 186 · function

```
auto boost::hana::detail::compare_struct_members::operator ()(Member && member) const
```

AST · строки 186–189

```
187 Объявляет — auto accessor = hana::second(static_cast<Member&&>(member));
188 Возвращает hana::equal(accessor(x), accessor(y))
```

<a id="sym-1664893"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/equal.hpp, строка 199 · function

```
auto boost::hana::equal_impl::apply(X const & x,Y const & y)
```

AST · строки 199–202

```
200 Возвращает hana::all_of(hana::accessors<S>(), detail::compare_struct_members<X, Y>{x, y})
```

<a id="sym-1664894"></a>

## boost::hana::erase_key_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/erase_key.hpp, строка 22 · function

```
decltype(auto) boost::hana::erase_key_t::operator ()(Set && set,Args &&...args) const
```

AST · строки 22–27

```
23 Возвращает erase_key_impl<typename hana::tag_of<Set>::type>::apply( static_cast<Set&&>(set), static_cast<Args&&>(args)... )
```

<a id="sym-1664895"></a>

## boost::hana::erase_key_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/erase_key.hpp, строка 33 · prototype

```
auto boost::hana::erase_key_impl::apply(Args &&...)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664896"></a>

## boost::hana::eval_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval.hpp, строка 24 · function

```
decltype(auto) boost::hana::eval_t::operator ()(Expr && expr) const
```

AST · строки 24–28

```
25 Возвращает eval_impl<typename hana::tag_of<Expr>::type>::apply( static_cast<Expr&&>(expr) )
```

<a id="sym-1664897"></a>

## boost::hana::eval_impl::eval_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval.hpp, строка 34 · function

```
decltype(static_cast<Expr &&> (expr)()) boost::hana::eval_impl::eval_helper(Expr && expr,int)
```

AST · строки 34–36

```
36 Возвращает static_cast<Expr&&>(expr)()
```

<a id="sym-1664898"></a>

## boost::hana::eval_impl::eval_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval.hpp, строка 39 · function

```
decltype(static_cast<Expr &&> (expr)(hana::id)) boost::hana::eval_impl::eval_helper(Expr && expr,long)
```

AST · строки 39–41

```
41 Возвращает static_cast<Expr&&>(expr)(hana::id)
```

<a id="sym-1664899"></a>

## boost::hana::eval_impl::eval_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval.hpp, строка 44 · function

```
auto boost::hana::eval_impl::eval_helper(Expr &&,...)
```

AST · строки 44–49

```
45 Операция — static_assert(detail::wrong<Expr>{}, "hana::eval(expr) requires the expression to be a hana::lazy, " "a nullary Callable or a unary Callable that may be " "called with hana::id");
```

<a id="sym-1664900"></a>

## boost::hana::eval_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval.hpp, строка 52 · function

```
decltype(auto) boost::hana::eval_impl::apply(Expr && expr)
```

AST · строки 52–53

```
53 Возвращает eval_helper(static_cast<Expr&&>(expr), int{})
```

<a id="sym-1664901"></a>

## boost::hana::eval_if_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 29 · function

```
decltype(auto) boost::hana::eval_if_t::operator ()(Cond && cond,Then && then_,Else && else_) const
```

AST · строки 29–43

```
30 Операция — using Bool = typename hana::tag_of<Cond>::type;
31 Операция — using EvalIf = BOOST_HANA_DISPATCH_IF(eval_if_impl<Bool>, hana::Logical<Bool>::value );
35 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
36   Операция — static_assert(hana::Logical<Bool>::value, "hana::eval_if(cond, then, else) requires 'cond' to be a Logical");
40 Возвращает EvalIf::apply(static_cast<Cond&&>(cond), static_cast<Then&&>(then_), static_cast<Else&&>(else_))
```

<a id="sym-1664902"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 49 · prototype

```
auto boost::hana::eval_if_impl::apply(Args &&...)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664903"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 58 · function

```
auto boost::hana::eval_if_impl::apply(Cond const & cond,T && t,E && e)
```

AST · строки 58–61

```
59 Возвращает cond ? hana::eval(static_cast<T&&>(t)) : hana::eval(static_cast<E&&>(e))
```

<a id="sym-1664904"></a>

## boost::hana::eval_if_impl::eval_if_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 74 · function

```
decltype(auto) boost::hana::eval_if_impl::eval_if_helper(hana::true_,Then && t,Else &&)
```

AST · строки 74–75

```
75 Возвращает hana::eval(static_cast<Then&&>(t))
```

<a id="sym-1664905"></a>

## boost::hana::eval_if_impl::eval_if_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 79 · function

```
decltype(auto) boost::hana::eval_if_impl::eval_if_helper(hana::false_,Then &&,Else && e)
```

AST · строки 79–80

```
80 Возвращает hana::eval(static_cast<Else&&>(e))
```

<a id="sym-1664906"></a>

## boost::hana::eval_if_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/eval_if.hpp, строка 83 · function

```
decltype(auto) boost::hana::eval_if_impl::apply(Cond const &,Then && t,Else && e)
```

AST · строки 83–89

```
84 Объявляет — constexpr auto cond = hana::value<Cond>();
85 Объявляет — constexpr bool truth_value = hana::if_(cond, true, false);
86 Возвращает eval_if_helper(hana::bool_<truth_value>{}, static_cast<Then&&>(t), static_cast<Else&&>(e))
```

<a id="sym-1664907"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 54 · prototype

```
auto boost::hana::experimental::print_impl::apply(Args &&...)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664908"></a>

## boost::hana::experimental::__anon868a06a50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 69 · function

```
std::string boost::hana::experimental::__anon868a06a50102(auto const& x)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — []
70 Возвращает tag-dispatched
```

<a id="sym-1664909"></a>

## boost::hana::experimental::print_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 75 · function

```
std::string boost::hana::experimental::print_t::operator ()(T const & t) const
```

AST · строки 75–87

```
76 Операция — using Tag = typename hana::tag_of<T>::type;
77 Операция — using Print = BOOST_HANA_DISPATCH_IF(print_impl<Tag>, hana::experimental::Printable<Tag>::value );
81 Ветка препроцессора — #ifndef BOOST_HANA_CONFIG_DISABLE_CONCEPT_CHECKS
82   Операция — static_assert(hana::experimental::Printable<Tag>::value, "hana::experimental::print(t) requires 't' to be Printable");
86 Возвращает Print::apply(t)
```

<a id="sym-1664910"></a>

## boost::hana::experimental::print_detail::strip_type_junk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 101 · function

```
std::string boost::hana::experimental::print_detail::strip_type_junk(std::string const & str)
```

AST · строки 101–103

```
102 Возвращает std::regex_replace(str, std::regex("(?:struct )?([a-z_]+::)*([a-z_]*)_t<((?:struct )?[a-z:<>_]*)>"), "$2<$3>")
```

<a id="sym-1664911"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 110 · function

```
std::string boost::hana::experimental::print_impl::apply(Xs const & xs)
```

AST · строки 110–118

```
111 Объявляет — std::string result = "(";
112 Объявляет — auto comma_separated = hana::intersperse(xs, ", ");
113 Вызывает hana::for_each(comma_separated, [&result](auto const& x) { result += hana::experimental::print(x); })
116 Обновляет result операцией += с ")"
117 Возвращает result
```

<a id="sym-1664912"></a>

## boost::hana::experimental::print_impl::apply::__anon868a06a50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 113 · function

```
boost::hana::experimental::print_impl::apply::__anon868a06a50202(auto const& x)
```

Лямбда AST · строки 113–115

```
113 Захват лямбды — [&result]
114 Обновляет result операцией += с hana::experimental::print(x)
```

<a id="sym-1664913"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 128 · function

```
std::string boost::hana::experimental::print_impl::apply(T const & t)
```

AST · строки 128–132

```
129 Объявляет — std::ostringstream os;
130 Операция — os << t
131 Возвращает os.str()
```

<a id="sym-1664914"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 140 · function

```
std::string boost::hana::experimental::print_impl::apply(O const & optional)
```

AST · строки 140–145

```
141 Возвращает hana::maybe("nothing", [](auto const& x) { return "just(" + hana::experimental::print(x) + ")"; }, optional)
```

<a id="sym-1664915"></a>

## boost::hana::experimental::print_impl::apply::__anon868a06a50302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 142 · function

```
boost::hana::experimental::print_impl::apply::__anon868a06a50302(auto const& x)
```

Лямбда AST · строки 142–144

```
142 Захват лямбды — []
143 Возвращает "just(" + hana::experimental::print(x) + ")"
```

<a id="sym-1664916"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 152 · function

```
std::string boost::hana::experimental::print_impl::apply(M const & map)
```

AST · строки 152–166

```
153 Объявляет — std::string result = "{";
154 Объявляет — auto pairs = hana::transform(hana::to_tuple(map), [](auto const& pair) { return hana::experimental::print(hana::first(pair)) + " => " + hana::experimental::print(hana::second(pair)); });
160 Объявляет — auto comma_separated = hana::intersperse(pairs, ", ");
161 Вызывает hana::for_each(comma_separated, [&result](auto const& element) { result += element; })
164 Обновляет result операцией += с "}"
165 Возвращает result
```

<a id="sym-1664917"></a>

## boost::hana::experimental::print_impl::apply::__anon868a06a50402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 155 · function

```
boost::hana::experimental::print_impl::apply::__anon868a06a50402(auto const& pair)
```

Лямбда AST · строки 155–159

```
155 Захват лямбды — []
156 Возвращает hana::experimental::print(hana::first(pair)) + " => " + hana::experimental::print(hana::second(pair))
```

<a id="sym-1664918"></a>

## boost::hana::experimental::print_impl::apply::__anon868a06a50502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 161 · function

```
boost::hana::experimental::print_impl::apply::__anon868a06a50502(auto const& element)
```

Лямбда AST · строки 161–163

```
161 Захват лямбды — [&result]
162 Обновляет result операцией += с element
```

<a id="sym-1664919"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 173 · function

```
std::string boost::hana::experimental::print_impl::apply(T const &)
```

AST · строки 173–175

```
174 Возвращает print_detail::strip_type_junk(boost::core::demangle(typeid(T).name()))
```

<a id="sym-1664920"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 182 · function

```
std::string boost::hana::experimental::print_impl::apply(T const &)
```

AST · строки 182–184

```
183 Возвращает print_detail::strip_type_junk(boost::core::demangle(typeid(T).name()))
```

<a id="sym-1664921"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 194 · function

```
std::string boost::hana::experimental::print_impl::apply(T const &)
```

AST · строки 194–197

```
195 Объявляет — constexpr auto value = hana::value<T>();
196 Возвращает hana::experimental::print(value)
```

<a id="sym-1664922"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 204 · function

```
std::string boost::hana::experimental::print_impl::apply(T const & t)
```

AST · строки 204–208

```
205 Возвращает '(' + hana::experimental::print(hana::first(t)) + ", " + hana::experimental::print(hana::second(t)) + ')'
```

<a id="sym-1664923"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 215 · function

```
std::string boost::hana::experimental::print_impl::apply(S const & s)
```

AST · строки 215–217

```
216 Возвращает '"' + std::string{hana::to<char const*>(s)} + '"'
```

<a id="sym-1664924"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 224 · function

```
std::string boost::hana::experimental::print_impl::apply(S const & set)
```

AST · строки 224–234

```
225 Объявляет — std::string result = "{";
226 Объявляет — auto as_tuple = hana::transform(hana::to_tuple(set), hana::experimental::print);
228 Объявляет — auto comma_separated = hana::intersperse(as_tuple, ", ");
229 Вызывает hana::for_each(comma_separated, [&result](auto const& element) { result += element; })
232 Обновляет result операцией += с "}"
233 Возвращает result
```

<a id="sym-1664925"></a>

## boost::hana::experimental::print_impl::apply::__anon868a06a50602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 229 · function

```
boost::hana::experimental::print_impl::apply::__anon868a06a50602(auto const& element)
```

Лямбда AST · строки 229–231

```
229 Захват лямбды — [&result]
230 Обновляет result операцией += с element
```

<a id="sym-1664926"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 241 · function

```
std::string boost::hana::experimental::print_impl::apply(T const &)
```

AST · строки 241–243

```
242 Возвращает print_detail::strip_type_junk(boost::core::demangle(typeid(T).name()))
```

<a id="sym-1664927"></a>

## boost::hana::experimental::print_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/printable.hpp, строка 250 · function

```
std::string boost::hana::experimental::print_impl::apply(T const &)
```

AST · строки 250–253

```
251 Операция — using Type = typename T::type;
252 Возвращает "type<" + boost::core::demangle(typeid(Type).name()) + '>'
```

<a id="sym-1664928"></a>

## boost::hana::experimental::detail::type_name_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/type_name.hpp, строка 29 · function

```
auto boost::hana::experimental::detail::type_name_impl2()
```

AST · строки 29–46

```
30 Ветка препроцессора — #if defined(BOOST_HANA_CONFIG_CLANG)
31   Объявляет — constexpr char const* pretty_function = __PRETTY_FUNCTION__;
32   Объявляет — constexpr std::size_t total_size = sizeof(__PRETTY_FUNCTION__) - 1;
33   Объявляет — constexpr std::size_t prefix_size = sizeof("auto boost::hana::experimental::detail::type_name_impl2() [T = ") - 1;
34   Объявляет — constexpr std::size_t suffix_size = sizeof("]") - 1;
35   Ветка препроцессора — #elif defined(BOOST_HANA_CONFIG_GCC)
36     Объявляет — constexpr char const* pretty_function = __PRETTY_FUNCTION__;
37     Объявляет — constexpr std::size_t total_size = sizeof(__PRETTY_FUNCTION__) - 1;
38     Объявляет — constexpr std::size_t prefix_size = sizeof("constexpr auto boost::hana::experimental::detail::type_name_impl2() [with T = ") - 1;
39     Объявляет — constexpr std::size_t suffix_size = sizeof("]") - 1;
40     Ветка препроцессора — #else
41       Операция — #error "No support for this compiler."
44 Объявляет — cstring s{pretty_function + prefix_size, total_size - prefix_size - suffix_size};
45 Возвращает s
```

<a id="sym-1664929"></a>

## boost::hana::experimental::detail::type_name_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/type_name.hpp, строка 49 · function

```
auto boost::hana::experimental::detail::type_name_impl1(std::index_sequence<i...>)
```

AST · строки 49–52

```
50 Объявляет — constexpr auto name = detail::type_name_impl2<T>();
51 Возвращает hana::string<*(name.ptr + i)...>{}
```

<a id="sym-1664930"></a>

## boost::hana::experimental::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/type_name.hpp, строка 63 · function

```
auto boost::hana::experimental::type_name()
```

AST · строки 63–66

```
64 Объявляет — constexpr auto name = detail::type_name_impl2<T>();
65 Возвращает detail::type_name_impl1<T>(std::make_index_sequence<name.length>{})
```

<a id="sym-1664931"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 62 · function

```
decltype(auto) boost::hana::unpack_impl::apply(hana::experimental::types<T...> const &,F && f)
```

AST · строки 62–64

```
63 Возвращает static_cast<F&&>(f)(hana::type<T>{}...)
```

<a id="sym-1664932"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 70 · function

```
hana::type<typename F::apply::type> boost::hana::unpack_impl::apply(hana::experimental::types<T...> const &,F const &)
```

AST · строки 70–70

```
70 Возвращает {}
```

<a id="sym-1664933"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 79 · function

```
hana::experimental::types<typename decltype(+f (hana::type<T>{})) ::type...> boost::hana::transform_impl::apply(hana::experimental::types<T...> const &,F && f)
```

AST · строки 79–81

```
81 Возвращает {}
```

<a id="sym-1664934"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 87 · function

```
hana::experimental::types<typename F::apply::type...> boost::hana::transform_impl::apply(hana::experimental::types<T...> const &,F const &)
```

AST · строки 87–87

```
87 Возвращает {}
```

<a id="sym-1664935"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 95 · function

```
auto boost::hana::at_impl::apply(hana::experimental::types<T...> const &,N const &)
```

AST · строки 95–98

```
96 Операция — using Nth = typename detail::type_at<N::value, T...>::type;
97 Возвращает hana::type<Nth>{}
```

<a id="sym-1664936"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 105 · function

```
hana::bool_<sizeof...(T)==0> boost::hana::is_empty_impl::apply(hana::experimental::types<T...> const &)
```

AST · строки 105–106

```
106 Возвращает {}
```

<a id="sym-1664937"></a>

## boost::hana::drop_front_impl::helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 113 · prototype

```
hana::experimental::types<typename detail::type_at<i+n,T...>::type...> boost::hana::drop_front_impl::helper(std::index_sequence<i...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1664938"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/types.hpp, строка 117 · function

```
auto boost::hana::drop_front_impl::apply(hana::experimental::types<T...> const &,N const &)
```

AST с фрагментами · строки 117–121

```
118 Объявляет — constexpr std::size_t n = N::value > sizeof...(T) ? sizeof...(T) : N::value;
119 Операция — using Indices = std::make_index_sequence<sizeof...(T) - n>;
120 Возвращает decltype(helper<n, T...>(Indices{})){}
```

<a id="sym-1664939"></a>

## boost::hana::experimental::sliced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 86 · function

```
auto boost::hana::experimental::sliced(Sequence & sequence,Indices const & indices)
```

AST · строки 86–90

```
87 Возвращает hana::unpack(indices, [&](auto ...i) { return sliced_view_t<Sequence, decltype(i)::value...>{sequence}; })
```

<a id="sym-1664940"></a>

## boost::hana::experimental::sliced::__anon8289dc5f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 87 · function

```
boost::hana::experimental::sliced::__anon8289dc5f0102(auto ...i)
```

Лямбда AST · строки 87–89

```
87 Захват лямбды — [&]
88 Возвращает sliced_view_t<Sequence, decltype(i)::value...>{sequence}
```

<a id="sym-1664941"></a>

## boost::hana::experimental::transformed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 111 · function

```
transformed_view_t<Sequence,typename hana::detail::decay<F>::type> boost::hana::experimental::transformed(Sequence & sequence,F && f)
```

AST · строки 111–113

```
112 Возвращает {sequence, static_cast<F&&>(f)}
```

<a id="sym-1664942"></a>

## boost::hana::experimental::make_joined_view_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 147 · function

```
joined_view_t<Sequence1,Sequence2> boost::hana::experimental::make_joined_view_t::operator ()(Sequence1 & s1,Sequence2 & s2) const
```

AST · строки 147–149

```
148 Возвращает {s1, s2}
```

<a id="sym-1664943"></a>

## boost::hana::experimental::single_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 170 · function

```
single_view_t<typename hana::detail::decay<T>::type> boost::hana::experimental::single_view(T && t)
```

AST · строки 170–172

```
171 Возвращает {static_cast<T&&>(t)}
```

<a id="sym-1664944"></a>

## boost::hana::experimental::empty_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 188 · function

```
empty_view_t boost::hana::experimental::empty_view()
```

AST · строки 188–190

```
189 Возвращает {}
```

<a id="sym-1664945"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 208 · function

```
decltype(auto) boost::hana::unpack_impl::apply(experimental::sliced_view_t<Sequence,i...> view,F && f)
```

AST · строки 208–211

```
209 Операция — (void)view
210 Возвращает static_cast<F&&>(f)(hana::at_c<i>(view.sequence_)...)
```

<a id="sym-1664946"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 216 · function

```
decltype(auto) boost::hana::unpack_impl::apply(experimental::transformed_view_t<Sequence,F> view,G && g)
```

AST · строки 216–218

```
217 Возвращает hana::unpack(view.sequence_, hana::on(static_cast<G&&>(g), view.f_))
```

<a id="sym-1664947"></a>

## boost::hana::unpack_impl::unpack_joined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 223 · function

```
decltype(auto) boost::hana::unpack_impl::unpack_joined(View view,F && f,std::index_sequence<i1...>,std::index_sequence<i2...>)
```

AST · строки 223–229

```
226 Операция — (void)view
227 Возвращает static_cast<F&&>(f)(hana::at_c<i1>(view.sequence1_)..., hana::at_c<i2>(view.sequence2_)...)
```

<a id="sym-1664948"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 233 · function

```
decltype(auto) boost::hana::unpack_impl::apply(experimental::joined_view_t<S1,S2> view,F && f)
```

AST · строки 233–239

```
234 Объявляет — constexpr auto N1 = decltype(hana::length(view.sequence1_))::value;
235 Объявляет — constexpr auto N2 = decltype(hana::length(view.sequence2_))::value;
236 Возвращает unpack_joined(view, static_cast<F&&>(f), std::make_index_sequence<N1>{}, std::make_index_sequence<N2>{})
```

<a id="sym-1664949"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 243 · function

```
decltype(auto) boost::hana::unpack_impl::apply(experimental::single_view_t<T> view,F && f)
```

AST · строки 243–245

```
244 Возвращает static_cast<F&&>(f)(view.value_)
```

<a id="sym-1664950"></a>

## boost::hana::unpack_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 249 · function

```
decltype(auto) boost::hana::unpack_impl::apply(experimental::empty_view_t,F && f)
```

AST · строки 249–251

```
250 Возвращает static_cast<F&&>(f)()
```

<a id="sym-1664951"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 262 · function

```
decltype(auto) boost::hana::at_impl::apply(experimental::sliced_view_t<Sequence,i...> view,N const &)
```

AST · строки 262–266

```
263 Объявляет — constexpr std::size_t indices[] = {i...};
264 Объявляет — constexpr std::size_t n = indices[N::value];
265 Возвращает hana::at_c<n>(view.sequence_)
```

<a id="sym-1664952"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 271 · function

```
decltype(auto) boost::hana::at_impl::apply(experimental::transformed_view_t<Sequence,F> view,N const & n)
```

AST · строки 271–273

```
272 Возвращает view.f_(hana::at(view.sequence_, n))
```

<a id="sym-1664953"></a>

## boost::hana::at_impl::at_joined_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 277 · function

```
decltype(auto) boost::hana::at_impl::at_joined_view(View view,N const &,hana::true_)
```

AST · строки 277–279

```
278 Возвращает hana::at_c<N::value>(view.sequence1_)
```

<a id="sym-1664954"></a>

## boost::hana::at_impl::at_joined_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 282 · function

```
decltype(auto) boost::hana::at_impl::at_joined_view(View view,N const &,hana::false_)
```

AST · строки 282–284

```
283 Возвращает hana::at_c<N::value - Left>(view.sequence2_)
```

<a id="sym-1664955"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 288 · function

```
decltype(auto) boost::hana::at_impl::apply(experimental::joined_view_t<S1,S2> view,N const & n)
```

AST · строки 288–291

```
289 Объявляет — constexpr auto Left = decltype(hana::length(view.sequence1_))::value;
290 Возвращает at_joined_view<Left>(view, n, hana::bool_c<(N::value < Left)>)
```

<a id="sym-1664956"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 295 · function

```
decltype(auto) boost::hana::at_impl::apply(experimental::single_view_t<T> view,N const &)
```

AST · строки 295–299

```
296 Операция — static_assert(N::value == 0, "trying to fetch an out-of-bounds element in a hana::single_view");
298 Возвращает view.value_
```

<a id="sym-1664957"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 303 · prototype

```
decltype(auto) boost::hana::at_impl::apply(experimental::empty_view_t,N const &)
```

Явное объявление · строки 303–303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1664958"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 311 · function

```
auto boost::hana::length_impl::apply(experimental::sliced_view_t<Sequence,i...>)
```

AST · строки 311–313

```
312 Возвращает hana::size_c<sizeof...(i)>
```

<a id="sym-1664959"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 317 · function

```
auto boost::hana::length_impl::apply(experimental::transformed_view_t<Sequence,F> view)
```

Возвращает результат hana::length с аргументами view.sequence_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает hana::length(view.sequence_)
```

<a id="sym-1664960"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 323 · function

```
auto boost::hana::length_impl::apply(experimental::joined_view_t<S1,S2> view)
```

AST · строки 323–328

```
324 Возвращает hana::size_c< decltype(hana::length(view.sequence1_))::value + decltype(hana::length(view.sequence2_))::value >
```

<a id="sym-1664961"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 332 · function

```
auto boost::hana::length_impl::apply(experimental::single_view_t<T>)
```

AST · строки 332–334

```
333 Возвращает hana::size_c<1>
```

<a id="sym-1664962"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 337 · function

```
auto boost::hana::length_impl::apply(experimental::empty_view_t)
```

AST · строки 337–339

```
338 Возвращает hana::size_c<0>
```

<a id="sym-1664963"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 347 · function

```
auto boost::hana::is_empty_impl::apply(experimental::sliced_view_t<Sequence,i...>)
```

AST · строки 347–349

```
348 Возвращает hana::bool_c<sizeof...(i) == 0>
```

<a id="sym-1664964"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 353 · function

```
auto boost::hana::is_empty_impl::apply(experimental::transformed_view_t<Sequence,F> view)
```

Возвращает результат hana::is_empty с аргументами view.sequence_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–355

```
354 Возвращает hana::is_empty(view.sequence_)
```

<a id="sym-1664965"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 359 · function

```
auto boost::hana::is_empty_impl::apply(experimental::joined_view_t<S1,S2> view)
```

AST · строки 359–362

```
360 Возвращает hana::and_(hana::is_empty(view.sequence1_), hana::is_empty(view.sequence2_))
```

<a id="sym-1664966"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 366 · function

```
auto boost::hana::is_empty_impl::apply(experimental::single_view_t<T>)
```

AST · строки 366–368

```
367 Возвращает hana::false_c
```

<a id="sym-1664967"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 371 · function

```
auto boost::hana::is_empty_impl::apply(experimental::empty_view_t)
```

AST · строки 371–373

```
372 Возвращает hana::true_c
```

<a id="sym-1664968"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 379 · function

```
auto boost::hana::drop_front_impl::apply(View view,N const &)
```

AST · строки 379–383

```
380 Объявляет — constexpr auto n = N::value;
381 Объявляет — constexpr auto Length = decltype(hana::length(view))::value;
382 Возвращает experimental::sliced(view, hana::range_c<std::size_t, n, Length>)
```

<a id="sym-1664969"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 393 · function

```
auto boost::hana::transform_impl::apply(experimental::transformed_view_t<Sequence,F> view,G && g)
```

AST · строки 393–396

```
394 Возвращает experimental::transformed(view.sequence_, hana::compose(static_cast<G&&>(g), view.f_))
```

<a id="sym-1664970"></a>

## boost::hana::transform_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 399 · function

```
auto boost::hana::transform_impl::apply(View view,F && f)
```

AST · строки 399–401

```
400 Возвращает experimental::transformed(view, static_cast<F&&>(f))
```

<a id="sym-1664971"></a>

## boost::hana::lift_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 410 · function

```
auto boost::hana::lift_impl::apply(T && t)
```

AST · строки 410–412

```
411 Возвращает experimental::single_view(static_cast<T&&>(t))
```

<a id="sym-1664972"></a>

## boost::hana::ap_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 418 · function

```
auto boost::hana::ap_impl::apply(F && f,X && x)
```

AST · строки 418–422

```
421 Возвращает hana::ap(hana::to_tuple(f), hana::to_tuple(x))
```

<a id="sym-1664973"></a>

## boost::hana::flatten_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 431 · function

```
auto boost::hana::flatten_impl::apply(View view)
```

AST · строки 431–435

```
433 Возвращает hana::fold_left(view, experimental::empty_view(), experimental::joined)
```

<a id="sym-1664974"></a>

## boost::hana::concat_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 444 · function

```
auto boost::hana::concat_impl::apply(View1 view1,View2 view2)
```

Возвращает результат experimental::joined с аргументами view1, view2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–446

```
445 Возвращает experimental::joined(view1, view2)
```

<a id="sym-1664975"></a>

## boost::hana::empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 451 · function

```
auto boost::hana::empty_impl::apply()
```

Возвращает результат experimental::empty_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–453

```
452 Возвращает experimental::empty_view()
```

<a id="sym-1664976"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 462 · function

```
auto boost::hana::equal_impl::apply(View1 v1,View2 v2)
```

AST · строки 462–465

```
464 Возвращает hana::equal(hana::to_tuple(v1), hana::to_tuple(v2))
```

<a id="sym-1664977"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 471 · function

```
auto boost::hana::equal_impl::apply(View1 v1,Seq const & s)
```

AST · строки 471–474

```
473 Возвращает hana::equal(hana::to_tuple(v1), hana::to_tuple(s))
```

<a id="sym-1664978"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 480 · function

```
auto boost::hana::equal_impl::apply(Seq const & s,View2 v2)
```

AST · строки 480–483

```
482 Возвращает hana::equal(hana::to_tuple(s), hana::to_tuple(v2))
```

<a id="sym-1664979"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 492 · function

```
auto boost::hana::less_impl::apply(View1 v1,View2 v2)
```

Возвращает результат hana::lexicographical_compare с аргументами v1, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–494

```
493 Возвращает hana::lexicographical_compare(v1, v2)
```

<a id="sym-1664980"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 500 · function

```
auto boost::hana::less_impl::apply(View1 v1,Seq const & s)
```

Возвращает результат hana::lexicographical_compare с аргументами v1, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–502

```
501 Возвращает hana::lexicographical_compare(v1, s)
```

<a id="sym-1664981"></a>

## boost::hana::less_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/experimental/view.hpp, строка 508 · function

```
auto boost::hana::less_impl::apply(Seq const & s,View2 v2)
```

Возвращает результат hana::lexicographical_compare с аргументами s, v2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–510

```
509 Возвращает hana::lexicographical_compare(s, v2)
```

<a id="sym-1664982"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/deque.hpp, строка 81 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 81–85

```
82 Возвращает hana::make<ext::boost::fusion::deque_tag>( hana::at_c<n + i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1664983"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/deque.hpp, строка 88 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 88–93

```
89 Объявляет — constexpr std::size_t n = N::value;
90 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
91 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1664984"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/deque.hpp, строка 102 · function

```
auto boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 102–104

```
103 Возвращает ::boost::fusion::make_deque(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664985"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/detail/common.hpp, строка 43 · function

```
decltype(auto) boost::hana::at_impl::apply(Xs && xs,N const &)
```

AST · строки 43–46

```
44 Объявляет — constexpr std::size_t n = N::value;
45 Возвращает boost::fusion::at_c<n>(static_cast<Xs&&>(xs))
```

<a id="sym-1664986"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/detail/common.hpp, строка 52 · function

```
auto boost::hana::is_empty_impl::apply(Xs && xs)
```

AST · строки 52–55

```
53 Операция — using Empty = decltype(boost::fusion::empty(xs));
54 Возвращает hana::bool_c<Empty::value>
```

<a id="sym-1664987"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/detail/common.hpp, строка 64 · function

```
auto boost::hana::length_impl::apply(Xs const &)
```

AST · строки 64–67

```
65 Операция — using Size = typename boost::fusion::result_of::size<Xs>::type;
66 Возвращает hana::size_c<Size::value>
```

<a id="sym-1664988"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/list.hpp, строка 84 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 84–88

```
85 Возвращает hana::make<ext::boost::fusion::list_tag>( hana::at_c<n + i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1664989"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/list.hpp, строка 91 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 91–96

```
92 Объявляет — constexpr std::size_t n = N::value;
93 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
94 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1664990"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/list.hpp, строка 105 · function

```
auto boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 105–107

```
106 Возвращает ::boost::fusion::make_list(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664991"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/vector.hpp, строка 83 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs && xs,std::index_sequence<i...>)
```

AST · строки 83–87

```
84 Возвращает hana::make<ext::boost::fusion::vector_tag>( hana::at_c<n + i>(static_cast<Xs&&>(xs))... )
```

<a id="sym-1664992"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/vector.hpp, строка 90 · function

```
auto boost::hana::drop_front_impl::apply(Xs && xs,N const &)
```

AST · строки 90–95

```
91 Объявляет — constexpr std::size_t n = N::value;
92 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
93 Возвращает drop_front_helper<n>(static_cast<Xs&&>(xs), std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1664993"></a>

## boost::hana::make_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/fusion/vector.hpp, строка 104 · function

```
auto boost::hana::make_impl::apply(Xs &&...xs)
```

AST · строки 104–106

```
105 Возвращает ::boost::fusion::make_vector(static_cast<Xs&&>(xs)...)
```

<a id="sym-1664994"></a>

## boost::hana::to_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/integral_c.hpp, строка 75 · function

```
auto boost::hana::to_impl::apply(N const &)
```

AST · строки 75–77

```
76 Возвращает ::boost::mpl::integral_c<T, N::value>{}
```

<a id="sym-1664995"></a>

## boost::hana::equal_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 118 · function

```
auto boost::hana::equal_impl::apply(Xs const &,Ys const &)
```

AST · строки 118–120

```
119 Возвращает typename ::boost::mpl::equal<Xs, Ys>::type{}
```

<a id="sym-1664996"></a>

## boost::hana::length_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 129 · function

```
auto boost::hana::length_impl::apply(Xs const &)
```

AST · строки 129–131

```
130 Возвращает hana::size_c< ::boost::mpl::size<Xs>::type::value>
```

<a id="sym-1664997"></a>

## boost::hana::at_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 140 · function

```
auto boost::hana::at_impl::apply(Ts const &,N const &)
```

AST · строки 140–144

```
141 Объявляет — constexpr std::size_t n = N::value;
142 Операция — using T = typename ::boost::mpl::at_c<Ts, n>::type;
143 Возвращает hana::type_c<T>
```

<a id="sym-1664998"></a>

## boost::hana::drop_front_impl::drop_front_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 150 · function

```
auto boost::hana::drop_front_impl::drop_front_helper(Xs const &,std::index_sequence<i...>)
```

AST · строки 150–154

```
151 Возвращает boost::mpl::list< typename boost::mpl::at_c<Xs, n + i>::type... >{}
```

<a id="sym-1664999"></a>

## boost::hana::drop_front_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 157 · function

```
auto boost::hana::drop_front_impl::apply(Xs const & xs,N const &)
```

AST · строки 157–162

```
158 Объявляет — constexpr std::size_t n = N::value;
159 Объявляет — constexpr std::size_t len = decltype(hana::length(xs))::value;
160 Возвращает drop_front_helper<n>(xs, std::make_index_sequence<(n < len ? len - n : 0)>{})
```

<a id="sym-1665000"></a>

## boost::hana::is_empty_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hana/ext/boost/mpl/list.hpp, строка 168 · function

```
auto boost::hana::is_empty_impl::apply(Xs const &)
```

AST · строки 168–169

```
169 Возвращает typename ::boost::mpl::empty<Xs>::type{}
```

